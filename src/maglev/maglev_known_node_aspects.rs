// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-known-node-aspects.cc, src/maglev/maglev-known-node-aspects.h

use crate::imports::cout;
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::tuple;
use crate::lib::algorithm::any_of;
use crate::lib::array::{array, array_0_2};
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{dec, hex};
use crate::lib::memory::unique_ptr;
use crate::lib::optional::{OptionalDestructBaseTrue, __optional_storage_base, optional_2};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::set::set;
use crate::lib::tree::{__tree_2, __tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::tuple::{
    eq_tuple, forward_as_tuple, forward_as_tuple_9, tuple_0, tuple_1, tuple_1_2, tuple_1_5, tuple_2, tuple_6,
};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::utility::pair;
use crate::src::base::logging::{check, check_not_null, unreachable};
use crate::src::common::globals::{ExternalArrayType, HeapObjectReferenceType, MaybeAssignedFlag};
use crate::src::compiler::operator::PrintOpcode;
use crate::src::maglev::maglev_kna_map;
use crate::src::maglev::maglev_kna_map::{
    CallI32, CallWithK, CallWithKAndLhs, DefaultMergeFunc, KnaMapIterator, NeverKeepLhsOnly,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    ne_const_iterator, raw_hash_set_const_iterator,
};
#[cfg(feature = "v8")]
use crate::builtin_definitions::builtin;
#[cfg(feature = "v8")]
use crate::lib::optional::{
    OptionalLoopInvariantPropertyFilter, OptionalMoveBaseValueNodeTuple, OptionalStorageBaseValueNodeTuple,
};
#[cfg(feature = "v8")]
use crate::lib::set::{SetPropertyKey, SetValueNodeTuple, SetValueNodeZoneAllocator};
#[cfg(feature = "v8")]
use crate::lib::tuple::{TupleCompareEqualI32, TupleI32NodeType, eq_register, get_value_node};
#[cfg(feature = "v8")]
use crate::src::base::functional::function_ref::FunctionRef;
#[cfg(feature = "v8")]
use crate::src::base::logging::check_3;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::SmallVectorZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::UpdateTypeOnContradiction;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, ObjectRef, OptionalMapRef, OptionalScopeInfoRef};
#[cfg(feature = "v8")]
use crate::src::compiler::js_heap_broker::JSHeapBroker;
#[cfg(feature = "v8")]
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
#[cfg(feature = "v8")]
use crate::src::copies::lib::algorithm::find_map_ref;
#[cfg(feature = "v8")]
use crate::src::copies::lib::array::eq;
#[cfg(feature = "v8")]
use crate::src::copies::lib::ostream::endl;
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::{TupleValueNode, get_copy_value_node_0};
#[cfg(feature = "v8")]
use crate::src::copies::maglev::maglev_known_node_aspects;
#[cfg(feature = "v8")]
use crate::src::copies::maglev::maglev_known_node_aspects::{
    FIND_EXPRESSION_OP_LOAD_TAGGED_FIELD, RemapPropertyAndContextNodesClosure, maybe_empty_aspect_includes,
    maybe_null_aspect_includes,
};
#[cfg(feature = "v8")]
use crate::src::execution::local_isolate::LocalIsolate;
#[cfg(feature = "v8")]
use crate::src::flags::flags::V8_FLAGS;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register::Register;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_cse::Options;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph::Graph;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::{PrintNode, PrintNodeLabel, print_print_node, print_print_node_label};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::{LoopEffects, MergePointInterpreterFrameState};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    CheckInstanceType, CheckType, InitialValue, Input, IsArrayLength, LoadContextSlotNoCells, LoadFixedArrayElement,
    LoadTaggedField, Node, NodeBase, Opcode, Phi, PropertyKey, RootConstant, StoreMap, UseRepresentation, ValueNode,
    VirtualObjectList, print_property_key,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_map::{
    Call, CallWithKey, CallWithObj, KnaMap, KnaMapConstIteratorAvailableExpression, KnaMapConstIteratorNodeInfo,
    KnaMapConstIteratorValueNode, KnaMapConstIteratorValueNodeKnaMap, KnaMapConstIteratorValueNodePair,
    KnaMapConstIteratorValueNodeTuple, KnaMapPoolAvailableExpression, KnaMapPoolNodeInfo, KnaMapPoolValueNode,
    KnaMapPoolValueNodeKnaMap, KnaMapPoolValueNodePair, KnaMapPoolValueNodeTuple, KnaMapPropertyKey, KnaMapValueNode,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIsVariant, empty_node_type, intersect_type, is_empty_node_type, is_instance_of_node_type,
    node_type, node_type_can_be, node_type_is, node_type_is_smi, node_type_may_be_null_or_undefined, print_node_type,
    static_type_for_map, union_type,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{FindExpression, FindExpressionWithArgs};
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Brief, print_brief};
#[cfg(feature = "v8")]
use crate::src::objects::property_details::PropertyConstness;
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneAbslFlatHashMapPhi, ZoneSet, ZoneVector};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorPhiFlatHashMapPolicyPhi, RawHashSetPhiFlatHashMapPolicy,
};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnsureTypeResult {
    AlreadyHadType,
    TypeUpdated,
    Contradiction,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeInfo {
    pub type_: NodeType,
    pub any_map_is_unstable: bool,
    pub maps_are_stale: bool,
    /// Maps for a node. Sets of maps that only contain stable maps are valid
    /// across side-effecting calls, as long as we install a dependency, otherwise
    /// they are cleared on side-effects.
    /// TODO(v8:7700): Investigate a better data structure to use than ZoneMap.
    pub possible_maps_are_known: bool,
    pub possible_maps: ZoneCompactSet<MapRef>,
    pub alternative: AlternativeNodes,
}

/// Optional alternative nodes with the equivalent value but a different
/// representation.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlternativeNodes {
    /// TODO(leszeks): At least one of these is redundant for every node,
    /// consider a more compressed form or even linked list.
    pub store: array<*mut ValueNode, 6>,
}

#[cfg(feature = "v8")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlternativeNodesKind {
    Tagged,
    Int32,
    TruncatedInt32ToNumber,
    Float64,
    HoleyFloat64,
    CheckedValue,
    NumberOfAlternatives,
}

#[cfg(feature = "v8")]
impl AlternativeNodes {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { store: rt::room!(array<*mut ValueNode, 6>) };
        array::<*mut ValueNode, 6>::fill(&raw mut this.store, &std::ptr::null_mut::<ValueNode>());
        this
    }

    #[inline]
    pub unsafe fn d_check_alternative_overwrite(
        kind: AlternativeNodesKind,
        old_alt: *mut ValueNode,
        new_alt: *mut ValueNode,
    ) {
    }

    #[inline]
    pub unsafe fn checked_value(this: *const Self) -> *mut ValueNode {
        if (*array::<*mut ValueNode, 6>::index(&raw const (*this).store, AlternativeNodesKind::CheckedValue as usize))
            .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities_mut(*array::<*mut ValueNode, 6>::index(
            &raw const (*this).store,
            AlternativeNodesKind::CheckedValue as usize,
        ))
    }

    #[inline]
    pub unsafe fn float64(this: *const Self) -> *mut ValueNode {
        if (*array::<*mut ValueNode, 6>::index(&raw const (*this).store, AlternativeNodesKind::Float64 as usize))
            .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities_mut(*array::<*mut ValueNode, 6>::index(
            &raw const (*this).store,
            AlternativeNodesKind::Float64 as usize,
        ))
    }

    #[inline]
    pub unsafe fn get_or_set_int32(this: *mut Self, create: impl Fn() -> *mut ValueNode + Copy) -> *mut ValueNode {
        let existing_alt = Self::int32(this);
        if !existing_alt.is_null() {
            return existing_alt;
        }
        let new_alt: *mut ValueNode = create();
        if !new_alt.is_null() {
            return Self::set_int32(this, new_alt);
        }
        std::ptr::null_mut::<ValueNode>()
    }

    #[inline]
    pub unsafe fn holey_float64(this: *const Self) -> *mut ValueNode {
        if (*array::<*mut ValueNode, 6>::index(&raw const (*this).store, AlternativeNodesKind::HoleyFloat64 as usize))
            .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities_mut(*array::<*mut ValueNode, 6>::index(
            &raw const (*this).store,
            AlternativeNodesKind::HoleyFloat64 as usize,
        ))
    }

    #[inline]
    pub unsafe fn int32(this: *const Self) -> *mut ValueNode {
        if (*array::<*mut ValueNode, 6>::index(&raw const (*this).store, AlternativeNodesKind::Int32 as usize))
            .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities_mut(*array::<*mut ValueNode, 6>::index(
            &raw const (*this).store,
            AlternativeNodesKind::Int32 as usize,
        ))
    }

    #[inline]
    pub unsafe fn set_checked_value(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::d_check_alternative_overwrite(AlternativeNodesKind::CheckedValue, Self::checked_value(this), val);
        let p =
            array::<*mut ValueNode, 6>::index_mut(&raw mut (*this).store, AlternativeNodesKind::CheckedValue as usize);
        *p = val;
        *p
    }

    #[inline]
    pub unsafe fn set_float64(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::d_check_alternative_overwrite(AlternativeNodesKind::Float64, Self::float64(this), val);
        let p = array::<*mut ValueNode, 6>::index_mut(&raw mut (*this).store, AlternativeNodesKind::Float64 as usize);
        *p = val;
        *p
    }

    #[inline]
    pub unsafe fn set_holey_float64(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::d_check_alternative_overwrite(AlternativeNodesKind::HoleyFloat64, Self::holey_float64(this), val);
        let p =
            array::<*mut ValueNode, 6>::index_mut(&raw mut (*this).store, AlternativeNodesKind::HoleyFloat64 as usize);
        *p = val;
        *p
    }

    #[inline]
    pub unsafe fn set_int32(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::d_check_alternative_overwrite(AlternativeNodesKind::Int32, Self::int32(this), val);
        let p = array::<*mut ValueNode, 6>::index_mut(&raw mut (*this).store, AlternativeNodesKind::Int32 as usize);
        *p = val;
        *p
    }

    #[inline]
    pub unsafe fn set_tagged(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::d_check_alternative_overwrite(AlternativeNodesKind::Tagged, Self::tagged(this), val);
        let p = array::<*mut ValueNode, 6>::index_mut(&raw mut (*this).store, AlternativeNodesKind::Tagged as usize);
        *p = val;
        *p
    }

    #[inline]
    pub unsafe fn set_truncated_int32_to_number(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::d_check_alternative_overwrite(
            AlternativeNodesKind::TruncatedInt32ToNumber,
            Self::truncated_int32_to_number(this),
            val,
        );
        let p = array::<*mut ValueNode, 6>::index_mut(
            &raw mut (*this).store,
            AlternativeNodesKind::TruncatedInt32ToNumber as usize,
        );
        *p = val;
        *p
    }

    #[inline]
    pub unsafe fn tagged(this: *const Self) -> *mut ValueNode {
        if (*array::<*mut ValueNode, 6>::index(&raw const (*this).store, AlternativeNodesKind::Tagged as usize))
            .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities_mut(*array::<*mut ValueNode, 6>::index(
            &raw const (*this).store,
            AlternativeNodesKind::Tagged as usize,
        ))
    }

    #[inline]
    pub unsafe fn truncated_int32_to_number(this: *const Self) -> *mut ValueNode {
        if (*array::<*mut ValueNode, 6>::index(
            &raw const (*this).store,
            AlternativeNodesKind::TruncatedInt32ToNumber as usize,
        ))
        .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities_mut(*array::<*mut ValueNode, 6>::index(
            &raw const (*this).store,
            AlternativeNodesKind::TruncatedInt32ToNumber as usize,
        ))
    }

    #[inline]
    pub unsafe fn get(this: *const Self, repr: UseRepresentation) -> *mut ValueNode {
        match repr {
            UseRepresentation::Tagged | UseRepresentation::TaggedForNumberToString => Self::tagged(this),
            UseRepresentation::Int32 => Self::int32(this),
            UseRepresentation::TruncatedInt32 => Self::truncated_int32_to_number(this),
            UseRepresentation::Float64 => Self::float64(this),
            UseRepresentation::HoleyFloat64 => Self::holey_float64(this),
            UseRepresentation::Uint32 | UseRepresentation::NonTruncated => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_none(this: *const Self) -> bool { eq(&raw const (*this).store, &Self::new().store) }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        eq(&raw const (*this).store, &raw const (*other).store)
    }

    #[inline]
    pub unsafe fn merge_with(this: *mut Self, other: *const Self) {
        for i in 0..AlternativeNodesKind::NumberOfAlternatives as usize {
            if !(*array::<*mut ValueNode, 6>::index_mut(&raw mut (*this).store, i)).is_null()
                && *array::<*mut ValueNode, 6>::index_mut(&raw mut (*this).store, i)
                    != *array::<*mut ValueNode, 6>::index(&raw const (*other).store, i)
            {
                *array::<*mut ValueNode, 6>::index_mut(&raw mut (*this).store, i) = std::ptr::null_mut::<ValueNode>();
            }
        }
    }

    /// Fills in alternatives we don't have from `other`. Only valid when both
    /// alternative sets describe the same underlying value.
    #[inline]
    pub unsafe fn fill_missing_from(this: *mut Self, other: *const Self) {
        for i in 0..AlternativeNodesKind::NumberOfAlternatives as usize {
            if (*array::<*mut ValueNode, 6>::index_mut(&raw mut (*this).store, i)).is_null() {
                *array::<*mut ValueNode, 6>::index_mut(&raw mut (*this).store, i) =
                    *array::<*mut ValueNode, 6>::index(&raw const (*other).store, i);
            }
        }
    }
}

#[cfg(feature = "v8")]
impl NodeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: node_type::UNKNOWN,
            any_map_is_unstable: false,
            maps_are_stale: false,
            possible_maps_are_known: false,
            possible_maps: ZoneCompactSet::<MapRef>::new(),
            alternative: AlternativeNodes::new(),
        }
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> NodeType { (*this).type_ }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: NodeType) { (*this).type_ = type_; }

    #[inline]
    pub unsafe fn intersect_type(this: *mut Self, other: NodeType) -> NodeType {
        (*this).type_ = intersect_type((*this).type_, other);
        (*this).type_
    }

    #[inline]
    pub unsafe fn union_type(this: *mut Self, other: NodeType) -> NodeType {
        (*this).type_ = union_type((*this).type_, other);
        (*this).type_
    }

    #[inline]
    pub unsafe fn alternative(this: *const Self) -> *const AlternativeNodes { &raw const (*this).alternative }

    #[inline]
    pub unsafe fn alternative_mut(this: *mut Self) -> *mut AlternativeNodes { &raw mut (*this).alternative }

    #[inline]
    pub unsafe fn no_info_available(this: *const Self) -> bool {
        (*this).type_ == node_type::UNKNOWN
            && AlternativeNodes::has_none(&raw const (*this).alternative)
            && !(*this).possible_maps_are_known
    }

    #[inline]
    pub unsafe fn is_smi(this: *const Self) -> bool { node_type_is_smi((*this).type_, NodeTypeIsVariant::AllowNone) }

    /// Mutate this node info by merging in another node info, with the result
    /// being a node info that is the subset of information valid in both inputs.
    #[inline]
    pub unsafe fn merge_with(
        this: *mut Self,
        other: *const Self,
        zone: *mut Zone,
        side_effects_require_invalidation: *mut bool,
    ) {
        AlternativeNodes::merge_with(&raw mut (*this).alternative, &raw const (*other).alternative);
        Self::merge_type_and_maps(this, other, zone, side_effects_require_invalidation);
    }

    #[inline]
    pub unsafe fn merge_type_and_maps(
        this: *mut Self,
        other: *const Self,
        zone: *mut Zone,
        side_effects_require_invalidation: *mut bool,
    ) {
        Self::union_type(this, (*other).type_);
        if (*this).possible_maps_are_known {
            if (*other).possible_maps_are_known {
                // Map sets are the set of _possible_ maps, so on a merge we need to
                // _union_ them together (i.e. intersect the set of impossible maps).
                ZoneCompactSet::<MapRef>::union_(
                    &raw mut (*this).possible_maps,
                    &raw const (*other).possible_maps,
                    zone,
                );
                // If either path is stale, the result is stale.
                (*this).maps_are_stale = (*this).maps_are_stale || (*other).maps_are_stale;
            } else {
                ZoneCompactSet::<MapRef>::clear(&raw mut (*this).possible_maps);
                (*this).possible_maps_are_known = false;
                (*this).maps_are_stale = false;
            }
        }
        (*this).any_map_is_unstable =
            (*this).possible_maps_are_known && ((*this).any_map_is_unstable || (*other).any_map_is_unstable);
        if (*this).any_map_is_unstable && !(*this).maps_are_stale {
            *side_effects_require_invalidation = true;
        }
    }

    /// Combines info from `other`, which (after key-normalization) describes the
    /// same underlying value as `this`. Every fact in either entry is valid, so we
    /// keep the most precise type and the union of conversion alternatives.
    /// TODO(victorgomes): also union possible_maps on collision (needs a zone).
    #[inline]
    pub unsafe fn combine_same_value_from(this: *mut Self, other: *const Self) {
        Self::intersect_type(this, (*other).type_);
        AlternativeNodes::fill_missing_from(&raw mut (*this).alternative, &raw const (*other).alternative);
    }

    #[inline]
    pub unsafe fn on_side_effect(this: *mut Self) {
        if (*this).any_map_is_unstable {
            (*this).maps_are_stale = true;
        }
    }

    #[inline]
    pub unsafe fn possible_maps_are_known(this: *const Self) -> bool { (*this).possible_maps_are_known }

    #[inline]
    pub unsafe fn possible_maps(this: *const Self) -> *const ZoneCompactSet<MapRef> {
        // If !possible_maps_are_known then every map is possible and using the
        // (probably empty) possible_maps set is definitely wrong.
        check!((*this).possible_maps_are_known, c"possible_maps_are_known_");
        &raw const (*this).possible_maps
    }

    #[inline]
    pub unsafe fn set_possible_maps(
        this: *mut Self,
        possible_maps: *const ZoneCompactSet<MapRef>,
        any_map_is_unstable: bool,
        possible_type: NodeType,
        broker: *mut JSHeapBroker,
        known_node_aspects: *const KnownNodeAspects,
    ) -> bool {
        if V8_FLAGS.trace_maglev_kna.to_bool() {
            Self::trace_set_possible_maps(known_node_aspects, this, possible_maps);
        }
        (*this).possible_maps = *possible_maps;
        (*this).possible_maps_are_known = true;
        (*this).any_map_is_unstable = any_map_is_unstable;
        (*this).maps_are_stale = false;
        Self::intersect_type(this, possible_type);
        !is_empty_node_type((*this).type_)
    }

    /// "Stale" means that 1. we've seen unstable maps, and 2. a side effect may
    /// have occurred in the meantime.
    #[inline]
    pub unsafe fn mark_fresh(this: *mut Self) { (*this).maps_are_stale = false; }

    #[inline]
    pub unsafe fn maps_are_stale(this: *const Self) -> bool { (*this).maps_are_stale }

    /// Objects with "unstable" maps may transition and thus need protection with
    /// map checks. (Objects with "stable" maps invalidate compilation
    /// dependencies when transitioning.)
    #[inline]
    pub unsafe fn any_map_is_unstable(this: *const Self) -> bool { (*this).any_map_is_unstable }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).type_ == (*other).type_
            && ((*this).any_map_is_unstable == (*other).any_map_is_unstable
                && ((*this).maps_are_stale == (*other).maps_are_stale
                    && ((*this).possible_maps_are_known == (*other).possible_maps_are_known
                        && (zone_compact_set::eq((*this).possible_maps, (*other).possible_maps)
                            && AlternativeNodes::eq(&raw const (*this).alternative, &raw const (*other).alternative)))))
    }
}

#[cfg(feature = "v8")]
rt::forward!(NodeInfo as New: new() -> Self = Self::new);

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects {
    pub pool: *mut KNAPool,
    /// Valid across side-effecting calls, as long as we install a dependency.
    pub loaded_constant_properties: KnaMapPropertyKey,
    /// Flushed after side-effecting calls.
    pub loaded_properties: KnaMapPropertyKey,
    pub loaded_tagged_keyed_properties: KnaMapValueNode,
    /// Unconditionally valid across side-effecting calls.
    pub loaded_context_constants: KnaMap<TupleValueNode, *mut ValueNode, 8, 9>,
    /// Flushed after side-effecting calls.
    pub loaded_context_slots: KnaMap<TupleValueNode, *mut ValueNode, 8, 9>,
    /// For CSE.
    pub available_expressions: KnaMap<u32, AvailableExpression, 8, 9>,
    /// This is an optimization. We track whether any NodeInfos require work on
    /// side effects. If not, we don't even iterate over NodeInfos.
    pub side_effects_require_invalidation: bool,
    /// This field indicates if the current state of loaded_context_slots might
    /// contain contexts aliases. If that is the case, then we need to be more
    /// conservative about updating the state on stores.
    pub may_have_aliasing_contexts: ContextSlotLoadsAlias,
    pub effect_epoch: u32,
    pub node_infos: KnaMap<*mut ValueNode, NodeInfo, 8, 9>,
    pub virtual_objects: VirtualObjectList,
}

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::destroy(&raw mut (*this).node_infos);
        KnaMap::<u32, AvailableExpression, 8, 9>::destroy(&raw mut (*this).available_expressions);
        KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::destroy(&raw mut (*this).loaded_context_slots);
        KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::destroy(&raw mut (*this).loaded_context_constants);
        KnaMapValueNode::destroy(&raw mut (*this).loaded_tagged_keyed_properties);
        KnaMapPropertyKey::destroy(&raw mut (*this).loaded_properties);
        KnaMapPropertyKey::destroy(&raw mut (*this).loaded_constant_properties);
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableExpression {
    pub node: *mut NodeBase,
    pub effect_epoch: u32,
}

#[cfg(feature = "v8")]
impl AvailableExpression {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.node == other.node && self.effect_epoch == other.effect_epoch }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsDeleter {
    pub _empty: u8,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContextSlotLoadsAlias {
    Never,
    OnlyLoadsRelativeToCurrentContext,
    OnlyLoadsRelativeToConstant,
    Always,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextStoreResult {
    pub type_: ContextStoreResultType,
    pub aliased_slots: SmallZoneVector<TupleValueNode, 8>,
}

#[cfg(feature = "v8")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContextStoreResultType {
    None,
    UpdatedValue,
    SetNewValue,
}

/// Shared per-compilation pool container for KnownNodeAspects and its KnaMap
/// instances, allowing destroyed or merged KnownNodeAspects to recycle storage
/// across basic blocks.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KNAPool {
    pub zone: *mut Zone,
    pub free_kna: *mut FreeKna,
    pub node_infos_pool: KnaMapPoolNodeInfo,
    pub property_object_pool: KnaMapPoolValueNode,
    pub loaded_property_pool: KnaMapPoolValueNodeKnaMap,
    pub tagged_keyed_pool: KnaMapPoolValueNodePair,
    pub context_slots_pool: KnaMapPoolValueNodeTuple,
    pub available_expressions_pool: KnaMapPoolAvailableExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeKna {
    pub next: *mut FreeKna,
}

#[cfg(feature = "v8")]
impl KNAPool {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).zone = zone;
        (*this).free_kna = std::ptr::null_mut::<FreeKna>();
        (*this).node_infos_pool = KnaMapPoolNodeInfo::new(zone);
        (*this).property_object_pool = KnaMapPoolValueNode::new(zone);
        (*this).loaded_property_pool = KnaMapPoolValueNodeKnaMap::new(zone);
        (*this).tagged_keyed_pool = KnaMapPoolValueNodePair::new(zone);
        (*this).context_slots_pool = KnaMapPoolValueNodeTuple::new(zone);
        (*this).available_expressions_pool = KnaMapPoolAvailableExpression::new(zone);
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, kna: *mut KnownNodeAspects) {
        const { assert!(size_of::<KnownNodeAspects>() >= size_of::<FreeKna>()) };
        const { assert!(align_of::<KnownNodeAspects>() >= align_of::<FreeKna>()) };
        const { assert!(align_of::<KnownNodeAspects>() <= 8) };
        (*this).free_kna = rt::new_at(kna as *mut FreeKna, FreeKna { next: (*this).free_kna });
    }
}

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    #[inline]
    pub unsafe fn on_side_effect(this: *mut Self) {
        // A side effect could change existing objects' maps. For stable maps we
        // know this hasn't happened (because we added a dependency on the maps
        // staying stable and therefore not possible to transition away from), but
        // we can no longer assume that objects with unstable maps still have the
        // same map. Unstable maps can also transition to stable ones, so we have to
        // clear _all_ maps for a node if it had _any_ unstable map.
        if !(*this).side_effects_require_invalidation {
            return;
        }
        KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::mutate_values_closure(
            &raw mut (*this).node_infos,
            |_: *mut ValueNode, info: *mut NodeInfo| {
                NodeInfo::on_side_effect(info);
            },
        );
        (*this).side_effects_require_invalidation = false;
    }

    #[inline]
    pub unsafe fn clear_available_expressions(this: *mut Self) {
        KnaMap::<u32, AvailableExpression, 8, 9>::clear(&raw mut (*this).available_expressions);
    }

    /// Returned `NodeInfo*` pointers (from `try_get_info_for`,
    /// `try_get_mutable_info_for`, and `get_or_create_info_for`) point directly into
    /// `node_infos` storage and are invalidated by any subsequent insertion,
    /// erasure, merge, or `Clone()` on this `KnownNodeAspects` (including emitted
    /// IR nodes that trigger `MarkPossibleSideEffect`).
    #[inline]
    pub unsafe fn try_get_info_for(this: *const Self, node: *mut ValueNode) -> *const NodeInfo {
        let mut info_it = Self::find_info(this, node);
        if !Self::is_valid_const_iterator(this, &raw mut info_it) {
            return std::ptr::null::<NodeInfo>();
        }
        &raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const info_it)).second
    }

    #[inline]
    pub unsafe fn try_get_mutable_info_for(this: *mut Self, node: *mut ValueNode) -> *mut NodeInfo {
        let info_it = Self::find_info_mut(this, node);
        if !Self::is_valid(this, info_it) {
            return std::ptr::null_mut::<NodeInfo>();
        }
        &raw mut (*info_it.arrow()).second
    }

    /// Slow linear lookup, for debug code only.
    #[inline]
    pub unsafe fn find_node(this: *const Self, info: *const NodeInfo) -> *mut ValueNode {
        let mut begin = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::begin(&raw const (*this).node_infos);
        let end = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::end(&raw const (*this).node_infos);
        while KnaMapConstIteratorNodeInfo::ne(&raw const begin, &raw const end) {
            let pair = KnaMapConstIteratorNodeInfo::deref(&raw const begin);
            if &raw const (*pair).second == info {
                return (*pair).first;
            }
            KnaMapConstIteratorNodeInfo::inc(&raw mut begin);
        }
        std::ptr::null_mut::<ValueNode>()
    }

    /// Note: the returned `NodeInfo*` is invalidated by subsequent insertions,
    /// erasures, merges, or `Clone()` on `KnownNodeAspects`.
    #[inline]
    pub unsafe fn get_or_create_info_for(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        mut node: *mut ValueNode,
    ) -> *mut NodeInfo {
        node = Self::get_canonical(node);
        let pair { first: info_it, second: inserted } =
            KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::try_emplace_value_node(
                &raw mut (*this).node_infos,
                &raw const node,
            );
        let res = &raw mut (*info_it.arrow()).second;
        if inserted {
            NodeInfo::intersect_type(res, ValueNode::get_static_type(node, broker));
        }
        res
    }

    #[inline]
    pub unsafe fn try_get_alternative_for(
        this: *const Self,
        node: *mut ValueNode,
        repr: UseRepresentation,
    ) -> *mut ValueNode {
        let mut info_it = Self::find_info(this, node);
        if !Self::is_valid_const_iterator(this, &raw mut info_it) {
            return std::ptr::null_mut::<ValueNode>();
        }
        AlternativeNodes::get(
            NodeInfo::alternative(&raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const info_it)).second),
            repr,
        )
    }

    #[inline]
    pub unsafe fn check_type(
        this: *const Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        type_: NodeType,
        current_type: *mut NodeType,
    ) -> bool {
        if current_type.is_null() && ValueNode::static_type_is(node, broker, type_) {
            return true;
        }
        let known_type = Self::get_type_unchecked(this, broker, node);
        if !current_type.is_null() {
            *current_type = known_type;
        }
        node_type_is(known_type, type_, NodeTypeIsVariant::AllowNone)
    }

    #[inline]
    pub unsafe fn check_types(
        this: *const Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        types: initializer_list<u32>,
    ) -> NodeType {
        let known_type = Self::get_type_unchecked(this, broker, node);
        for type_ in rt::values(types.begin(), types.end()) {
            if node_type_is(known_type, type_, NodeTypeIsVariant::AllowNone) {
                return type_;
            }
        }
        node_type::UNKNOWN
    }

    #[inline]
    pub unsafe fn may_be_null_or_undefined(this: *const Self, broker: *mut JSHeapBroker, node: *mut ValueNode) -> bool {
        if !node_type_may_be_null_or_undefined(ValueNode::get_static_type(node, broker)) {
            return false;
        }
        node_type_may_be_null_or_undefined(Self::get_type_unchecked(this, broker, node))
    }

    #[inline]
    pub unsafe fn is_empty_node_type(this: *const Self, type_: NodeType) -> bool { is_empty_node_type(type_) }

    #[inline]
    pub unsafe fn ensure_type(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        type_: NodeType,
        old_type: *mut NodeType,
    ) -> EnsureTypeResult {
        Self::ensure_type_helper(this, broker, node, type_, old_type, UpdateTypeOnContradiction::new(true))
    }

    #[inline]
    pub unsafe fn try_ensure_type(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        type_: NodeType,
        old_type: *mut NodeType,
    ) -> EnsureTypeResult {
        Self::ensure_type_helper(this, broker, node, type_, old_type, UpdateTypeOnContradiction::new(false))
    }

    /// Side effects can require invalidation e.g. if unstable maps or node types
    /// (which are two different conceps) have been recorded.
    #[inline]
    pub unsafe fn mark_side_effects_require_invalidation(this: *mut Self) {
        (*this).side_effects_require_invalidation = true;
    }

    #[inline]
    pub unsafe fn virtual_objects_mut(this: *mut Self) -> *mut VirtualObjectList { &raw mut (*this).virtual_objects }

    #[inline]
    pub unsafe fn virtual_objects(this: *const Self) -> *const VirtualObjectList { &raw const (*this).virtual_objects }

    #[inline]
    pub unsafe fn try_find_loaded_property(
        this: *const Self,
        lookup_start_object: *mut ValueNode,
        name: PropertyKey,
    ) -> *mut ValueNode {
        Self::try_find_loaded_property_property_key(
            this,
            &raw const (*this).loaded_properties,
            lookup_start_object,
            name,
        )
    }

    #[inline]
    pub unsafe fn try_find_loaded_constant_property(
        this: *const Self,
        lookup_start_object: *mut ValueNode,
        name: PropertyKey,
    ) -> *mut ValueNode {
        Self::try_find_loaded_property_property_key(
            this,
            &raw const (*this).loaded_constant_properties,
            lookup_start_object,
            name,
        )
    }

    #[inline]
    pub unsafe fn try_find_loaded_property_with_constness(
        this: *const Self,
        lookup_start_object: *mut ValueNode,
        name: PropertyKey,
        constness: PropertyConstness,
    ) -> *mut ValueNode {
        match constness {
            PropertyConstness::Const => Self::try_find_loaded_constant_property(this, lookup_start_object, name),
            PropertyConstness::Mutable => Self::try_find_loaded_property(this, lookup_start_object, name),
        }
    }

    /// Note: the returned `PropertyObjectMap&` reference is invalidated by
    /// subsequent insertions, erasures, merges, or `Clone()` on the outer
    /// `LoadedPropertyMap`.
    #[inline]
    pub unsafe fn get_loaded_properties_for_key(
        this: *mut Self,
        constness: PropertyConstness,
        key: PropertyKey,
    ) -> *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9> {
        let properties: *mut KnaMapPropertyKey = if matches!(constness, PropertyConstness::Const) {
            &raw mut (*this).loaded_constant_properties
        } else {
            &raw mut (*this).loaded_properties
        };
        // Try to get loaded_properties[key] if it already exists, otherwise
        // construct loaded_properties[key] = PropertyObjectMap{pool}.
        &raw mut (*KnaMapPropertyKey::try_emplace::<*mut *mut KnaMapPoolValueNode, *mut KnaMapPoolValueNode, ()>(
            properties,
            &raw const key,
            &mut &raw mut (*(*this).pool).property_object_pool,
        )
        .first
        .arrow())
        .second
    }

    #[inline]
    pub unsafe fn clear_loaded_properties_for_key(this: *mut Self, key: PropertyKey) -> bool {
        let it = KnaMapPropertyKey::find(&raw const (*this).loaded_properties, &raw const key);
        if KnaMapConstIteratorValueNodeKnaMap::ne(
            &raw const it,
            &KnaMapPropertyKey::end(&raw const (*this).loaded_properties),
        ) {
            if !KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::empty(
                &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const it)).second,
            ) {
                KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::clear(
                    &raw mut (*KnaMapPropertyKey::find_mut(&raw mut (*this).loaded_properties, &raw const key).arrow())
                        .second,
                );
            }
            return true;
        }
        false
    }

    /// Cache of LoadFixedArrayElement results keyed by (elements, index). Any
    /// write that does not pass PreservesTaggedKeyedProperties clears it.
    #[inline]
    pub unsafe fn try_find_tagged_keyed_property(
        this: *const Self,
        elements: *mut ValueNode,
        index: *mut ValueNode,
    ) -> *mut LoadFixedArrayElement {
        let it = KnaMapValueNode::find(
            &raw const (*this).loaded_tagged_keyed_properties,
            &pair::<*mut ValueNode, *mut ValueNode>::with_u1(
                ValueNode::unwrap_identities_mut(elements),
                ValueNode::unwrap_identities_mut(index),
            ),
        );
        if KnaMapConstIteratorValueNodePair::eq(
            &raw const it,
            &KnaMapValueNode::end(&raw const (*this).loaded_tagged_keyed_properties),
        ) {
            return std::ptr::null_mut::<LoadFixedArrayElement>();
        }
        NodeBase::try_cast_mut::<LoadFixedArrayElement, { NodeBase::OPCODE_OF_LOAD_FIXED_ARRAY_ELEMENT as u16 }>(
            &raw mut (*ValueNode::unwrap_identities_mut(
                (*KnaMapConstIteratorValueNodePair::arrow(&raw const it)).second,
            ))
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn record_tagged_keyed_property(
        this: *mut Self,
        elements: *mut ValueNode,
        index: *mut ValueNode,
        mut load: *mut LoadFixedArrayElement,
    ) {
        let key = pair::<*mut ValueNode, *mut ValueNode>::with_u1(
            ValueNode::unwrap_identities_mut(elements),
            ValueNode::unwrap_identities_mut(index),
        );
        let it = KnaMapValueNode::find_mut(&raw mut (*this).loaded_tagged_keyed_properties, &raw const key);
        if it.ne::<9>(&KnaMapValueNode::end(&raw const (*this).loaded_tagged_keyed_properties)) {
            (*it.arrow()).second = &raw mut (*load).base.base.base.base;
            return;
        }
        if KnaMapValueNode::size(&raw const (*this).loaded_tagged_keyed_properties) >= Self::MAX_TAGGED_KEYED_PROPERTIES
        {
            return;
        }
        KnaMapValueNode::emplace_k::<*mut LoadFixedArrayElement, *mut *mut LoadFixedArrayElement, ()>(
            &raw mut (*this).loaded_tagged_keyed_properties,
            &raw const key,
            &raw mut load,
        );
    }

    #[inline]
    pub unsafe fn clear_tagged_keyed_properties(this: *mut Self) {
        KnaMapValueNode::clear(&raw mut (*this).loaded_tagged_keyed_properties);
    }

    #[inline]
    pub unsafe fn increment_effect_epoch(this: *mut Self) {
        if (*this).effect_epoch < Self::EFFECT_EPOCH_OVERFLOW {
            (*this).effect_epoch = (*this).effect_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn find_expression_u32_5<NodeT: Copy, const N: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array_0_2<*mut ValueNode>,
    ) -> *mut NodeT {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<N>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_0, tuple_0, 0, tuple_0, tuple_0, (), (), ()>(
                NodeBase::options(candidate),
                forward_as_tuple(),
            ) {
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
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression<const N: usize, NodeT: Copy, const M: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, N>,
    ) -> *mut NodeT {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<M>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_0, tuple_0, 0, tuple_0, tuple_0, (), (), ()>(
                NodeBase::options(candidate),
                forward_as_tuple(),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    array::<*mut ValueNode, N>::begin_mut(inputs).__i,
                    array::<*mut ValueNode, N>::end_mut(inputs).__i,
                ) {
                    if ValueNode::unwrap_identities_mut(*inp)
                        != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_2<
        const N: usize,
        T: Copy,
        U: Copy,
        NodeT: Copy,
        const M: u16,
        V: Copy,
        W: Copy,
        Args0: Copy,
        Args1: Copy,
    >(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, N>,
        args: T,
        args_2: U,
    ) -> *mut NodeT
    where
        *const V: maglev_ir::Eq<*const W, ()>,
        NodeT: Options<V>,
        T: ForwardAsTuple<U, W, Args0, Args1>,
    {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<M>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if <*const V as maglev_ir::Eq<*const W, ()>>::eq(
                &<NodeT as Options<V>>::options(candidate as *const NodeT),
                &<T as ForwardAsTuple<U, W, Args0, Args1>>::forward_as_tuple(args, args_2),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    array::<*mut ValueNode, N>::begin_mut(inputs).__i,
                    array::<*mut ValueNode, N>::end_mut(inputs).__i,
                ) {
                    if ValueNode::unwrap_identities_mut(*inp)
                        != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_u32_3<T: Copy, NodeT: Copy, const N: u16, U: Copy, V: Copy, Args0: Copy>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array_0_2<*mut ValueNode>,
        args: T,
    ) -> *mut NodeT
    where
        *const U: maglev_ir::Eq<*const V, ()>,
        NodeT: Options<U>,
        T: maglev_kna_map::ForwardAsTuple<V, Args0>,
    {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<N>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if <*const U as maglev_ir::Eq<*const V, ()>>::eq(
                &<NodeT as Options<U>>::options(candidate as *const NodeT),
                &<T as maglev_kna_map::ForwardAsTuple<V, Args0>>::forward_as_tuple(args),
            ) {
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
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_u32_2<
        const N: usize,
        T: Copy,
        NodeT: Copy,
        const M: u16,
        const K: u16,
        U: Copy,
        V: Copy,
        Args0: Copy,
    >(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, N>,
        args: T,
    ) -> *mut NodeT
    where
        *const U: maglev_ir::Eq<*const V, ()>,
        NodeT: Options<U>,
        T: maglev_kna_map::ForwardAsTuple<V, Args0>,
    {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<M>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(Opcode::from_raw(K))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if <*const U as maglev_ir::Eq<*const V, ()>>::eq(
                &<NodeT as Options<U>>::options(candidate as *const NodeT),
                &<T as maglev_kna_map::ForwardAsTuple<V, Args0>>::forward_as_tuple(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    array::<*mut ValueNode, N>::begin_mut(inputs).__i,
                    array::<*mut ValueNode, N>::end_mut(inputs).__i,
                ) {
                    if ValueNode::unwrap_identities_mut(*inp)
                        != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_u32<
        const N: usize,
        T: Copy,
        NodeT: Copy,
        const M: u16,
        U: Copy,
        V: Copy,
        W: Copy,
        Args0: Copy,
    >(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, N>,
        args: T,
    ) -> *mut NodeT
    where
        *const U: maglev_ir::Eq<*const V, W>,
        NodeT: Options<U>,
        T: maglev_kna_map::ForwardAsTuple<V, Args0>,
    {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<M>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if <*const U as maglev_ir::Eq<*const V, W>>::eq(
                &<NodeT as Options<U>>::options(candidate as *const NodeT),
                &<T as maglev_kna_map::ForwardAsTuple<V, Args0>>::forward_as_tuple(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    array::<*mut ValueNode, N>::begin_mut(inputs).__i,
                    array::<*mut ValueNode, N>::end_mut(inputs).__i,
                ) {
                    if ValueNode::unwrap_identities_mut(*inp)
                        != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_u32_4<const N: usize, NodeT: Copy, const M: u16, const K: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, N>,
    ) -> *mut NodeT {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<M>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(Opcode::from_raw(K))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_0, tuple_0, 0, tuple_0, tuple_0, (), (), ()>(
                NodeBase::options(candidate),
                forward_as_tuple(),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    array::<*mut ValueNode, N>::begin_mut(inputs).__i,
                    array::<*mut ValueNode, N>::end_mut(inputs).__i,
                ) {
                    if ValueNode::unwrap_identities_mut(*inp)
                        != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_check_instance_type<T: Copy, Args1: Copy, Args0: Copy>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 1>,
        args: T,
        args_2: Args1,
        args_3: Args1,
    ) -> *mut CheckInstanceType
    where
        *const tuple::tuple<CheckType, InstanceType, InstanceType>: EqCheckType<T, Args1>,
        T: ForwardAsTupleWord32<Args1, Args1, Args0, Args1, Args1>,
    {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<CheckInstanceType>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<CheckInstanceType>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_CHECK_INSTANCE_TYPE as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if <*const tuple::tuple<CheckType, InstanceType, InstanceType> as EqCheckType<T, Args1>>::eq(
                &CheckInstanceType::options(candidate as *const CheckInstanceType),
                &<T as ForwardAsTupleWord32<Args1, Args1, Args0, Args1, Args1>>::forward_as_tuple(args, args_2, args_3),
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
                    return candidate as *mut CheckInstanceType;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<CheckInstanceType>()
    }

    #[inline]
    pub unsafe fn find_expression_initial_value<Args0: Copy, Args1: Copy>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array_0_2<*mut ValueNode>,
        args: *mut Register,
        args_2: *mut NodeType,
    ) -> *mut InitialValue
    where
        *mut Register: ForwardAsTuple<*mut NodeType, tuple_2<*mut Register, *mut u32>, Args0, Args1>,
    {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<InitialValue>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<InitialValue>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_INITIAL_VALUE as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if eq_register(&InitialValue::options(candidate as *const InitialValue), &<*mut Register as ForwardAsTuple<*mut NodeType, tuple_2<*mut Register, *mut u32>, Args0, Args1>>::forward_as_tuple(args, args_2)) {
                let mut i: i32 = 0;
                for inp in rt::each(array_0_2::<*mut ValueNode>::begin(inputs).__i, array_0_2::<*mut ValueNode>::end(inputs).__i) {
                    if ValueNode::unwrap_identities_mut(*inp) != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node()) {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut InitialValue;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<InitialValue>()
    }

    #[inline]
    pub unsafe fn find_expression_ref<T: Copy, U: Copy, NodeT: Copy, const N: u16, const M: u16, V: Copy, Args1: Copy>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 1>,
        args: *mut T,
        args_2: *mut U,
    ) -> *mut NodeT
    where
        *const V: Eq<T, U>,
        NodeT: Options<V>,
        *mut T: ForwardAsTuple<*mut U, tuple_2<*mut T, *mut U>, *mut T, Args1>,
    {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<N>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(Opcode::from_raw(M))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if <*const V as Eq<T, U>>::eq(
                &<NodeT as Options<V>>::options(candidate as *const NodeT),
                &<*mut T as ForwardAsTuple<*mut U, tuple_2<*mut T, *mut U>, *mut T, Args1>>::forward_as_tuple(
                    args, args_2,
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
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_u32_6<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 1>,
    ) -> *mut NodeT
    where
        NodeT: maglev_ir::Options,
    {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<N>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(Opcode::from_raw(M))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_0, tuple_0, 0, tuple_0, tuple_0, (), (), ()>(
                <NodeT as maglev_ir::Options>::options(candidate as *const NodeT),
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
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_external_array_type<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 4>,
        args: *mut ExternalArrayType,
    ) -> *mut NodeT
    where
        NodeT: Options<tuple_1_5>,
    {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check = NodeBase::is::<N>(candidate)
            && NodeBase::input_count(candidate) as usize == array::<*mut ValueNode, 4>::size_2(inputs);
        let epoch_check = !Node::needs_epoch_check(Opcode::from_raw(M))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if eq_tuple(
                &<NodeT as Options<tuple_1_5>>::options(candidate as *const NodeT),
                &forward_as_tuple_9::<*mut ExternalArrayType, tuple_1_2<*mut u32>>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    array::<*mut ValueNode, 4>::begin_mut(inputs).__i,
                    array::<*mut ValueNode, 4>::end_mut(inputs).__i,
                ) {
                    if ValueNode::unwrap_identities_mut(*inp)
                        != ValueNode::unwrap_identities_mut(NodeBase::input_mut(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == array::<*mut ValueNode, 4>::size_2(inputs) {
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_load_tagged_field<
        T: Copy,
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        Args5: Copy,
    >(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 1>,
        args: *mut T,
        args_2: *mut NodeType,
        args_3: *mut PropertyConstness,
        args_4: *mut PropertyKey,
        args_5: *mut IsArrayLength,
        args_6: *mut OptionalMapRef,
    ) -> *mut LoadTaggedField
    where
        *const TupleI32NodeType: TupleCompareEqualI32<
                T,
                tuple_6<
                    *mut T,
                    *mut NodeType,
                    *mut PropertyConstness,
                    *mut PropertyKey,
                    *mut IsArrayLength,
                    *mut OptionalMapRef,
                >,
            >,
        *mut T: ForwardAsTupleI32<
                NodeType,
                PropertyConstness,
                PropertyKey,
                IsArrayLength,
                OptionalMapRef,
                Args0,
                Args1,
                Args2,
                Args3,
                Args4,
                Args5,
            >,
    {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<LoadTaggedField>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<LoadTaggedField>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_LOAD_TAGGED_FIELD as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_TAGGED_FIELD)
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<
                *const TupleI32NodeType,
                *const tuple_6<
                    *mut T,
                    *mut NodeType,
                    *mut PropertyConstness,
                    *mut PropertyKey,
                    *mut IsArrayLength,
                    *mut OptionalMapRef,
                >,
                6,
                TupleI32NodeType,
                tuple_6<
                    *mut T,
                    *mut NodeType,
                    *mut PropertyConstness,
                    *mut PropertyKey,
                    *mut IsArrayLength,
                    *mut OptionalMapRef,
                >,
                (),
                (),
                (),
            >(
                &LoadTaggedField::options(candidate as *const LoadTaggedField),
                &<*mut T as ForwardAsTupleI32<
                    NodeType,
                    PropertyConstness,
                    PropertyKey,
                    IsArrayLength,
                    OptionalMapRef,
                    Args0,
                    Args1,
                    Args2,
                    Args3,
                    Args4,
                    Args5,
                >>::forward_as_tuple(args, args_2, args_3, args_4, args_5, args_6),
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
                    return candidate as *mut LoadTaggedField;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<LoadTaggedField>()
    }

    #[inline]
    pub unsafe fn find_expression_u32_7<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 3>,
    ) -> *mut NodeT {
        let it =
            KnaMap::<u32, AvailableExpression, 8, 9>::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check = NodeBase::is::<N>(candidate)
            && NodeBase::input_count(candidate) as usize == array::<*mut ValueNode, 3>::size_2(inputs);
        let epoch_check = !Node::needs_epoch_check(Opcode::from_raw(M))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_0, tuple_0, 0, tuple_0, tuple_0, (), (), ()>(
                NodeBase::options(candidate),
                forward_as_tuple(),
            ) {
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
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            KnaMap::<u32, AvailableExpression, 8, 9>::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn add_expression<NodeT: Copy, const N: u16>(this: *mut Self, hash: u32, node: *mut NodeT) {
        let epoch: u32 = if Node::needs_epoch_check(Opcode::from_raw(N)) {
            (*this).effect_epoch
        } else {
            Self::EFFECT_EPOCH_FOR_PURE_INSTRUCTIONS
        };
        if epoch == Self::EFFECT_EPOCH_OVERFLOW {
            return;
        }
        KnaMap::<u32, AvailableExpression, 8, 9>::emplace_k::<
            AvailableExpression,
            AvailableExpression,
            tuple_1_2<*mut AvailableExpression>,
        >(
            &raw mut (*this).available_expressions,
            &raw const hash,
            &mut AvailableExpression { node: node as *mut NodeBase, effect_epoch: epoch },
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_6<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMapValueNode::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        // Don't change known node aspects for simple field stores. The only
        // relevant side effect on these is writes to objects which invalidate
        // loaded properties and context slots, and we invalidate these already as
        // part of emitting the store.
        Self::clear_unstable_node_aspects(this, is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_3<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) where
        NodeT: ReceiverInput,
    {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMapValueNode::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        Self::clear_unstable_node_aspects_for_migration(
            this,
            <NodeT as ReceiverInput>::receiver_input(node).node(),
            is_tracing_enabled,
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_2<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMapValueNode::clear(&raw mut (*this).loaded_tagged_keyed_properties);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_4<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_5<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) where
        NodeT: TransitionSources,
    {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        Self::clear_unstable_node_aspects_for_elements_transition(
            this,
            <NodeT as TransitionSources>::transition_sources(node),
            is_tracing_enabled,
        );
    }

    #[inline]
    pub unsafe fn may_have_aliasing_contexts(this: *const Self) -> ContextSlotLoadsAlias {
        (*this).may_have_aliasing_contexts
    }

    #[inline]
    pub unsafe fn context_slot_loads_alias_merge(
        m1: ContextSlotLoadsAlias,
        m2: ContextSlotLoadsAlias,
    ) -> ContextSlotLoadsAlias {
        if m1 == m2 {
            return m1;
        }
        if matches!(m1, ContextSlotLoadsAlias::Never) {
            return m2;
        }
        if matches!(m2, ContextSlotLoadsAlias::Never) {
            return m1;
        }
        ContextSlotLoadsAlias::Always
    }

    /// Returns the value in the cache if exists without adding a new cache entry.
    #[inline]
    pub unsafe fn try_get_context_cached_value(
        this: *mut Self,
        context: *mut ValueNode,
        offset: i32,
        assigned: MaybeAssignedFlag,
    ) -> *mut ValueNode {
        let map: *mut KnaMap<TupleValueNode, *mut ValueNode, 8, 9> =
            if matches!(assigned, MaybeAssignedFlag::MaybeAssigned) {
                &raw mut (*this).loaded_context_slots
            } else {
                &raw mut (*this).loaded_context_constants
            };
        let it = KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::find(map, &TupleValueNode::new(context, offset));
        if KnaMapConstIteratorValueNodeTuple::eq(
            &raw const it,
            &KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::end(map),
        ) {
            return std::ptr::null_mut::<ValueNode>();
        }
        let value = (*KnaMapConstIteratorValueNodeTuple::arrow(&raw const it)).second;
        if !value.is_null() {
            let unwrapped = ValueNode::unwrap_identities_mut(value);
            if unwrapped != value {
                (*KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::find_mut(
                    map,
                    &TupleValueNode::new(context, offset),
                )
                .arrow())
                .second = unwrapped;
                return unwrapped;
            }
        }
        value
    }

    /// Returns a reference to the cached value, inserting a default entry if not
    /// present. The returned `ValueNode*&` reference is invalidated by subsequent
    /// insertions, erasures, merges, or `Clone()` on the context cache map.
    #[inline]
    pub unsafe fn get_context_cached_value(
        this: *mut Self,
        context: *mut ValueNode,
        offset: i32,
        assigned: MaybeAssignedFlag,
    ) -> *mut *mut ValueNode {
        let cached_value: *mut *mut ValueNode = if matches!(assigned, MaybeAssignedFlag::MaybeAssigned) {
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::index(
                &raw mut (*this).loaded_context_slots,
                &TupleValueNode::new(context, offset),
            )
        } else {
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::index(
                &raw mut (*this).loaded_context_constants,
                &TupleValueNode::new(context, offset),
            )
        };
        if !(*cached_value).is_null() {
            *cached_value = ValueNode::unwrap_identities_mut(*cached_value);
        }
        cached_value
    }

    #[inline]
    pub unsafe fn builtin_invalidates_kna(builtin: Builtin) -> bool {
        match builtin {
            // TODO(victorgomes): Add more builtins to the list!
            builtin::CloneFastJSArray => false,
            _ => true,
        }
    }

    #[inline]
    pub unsafe fn ensure_type_helper(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        type_: NodeType,
        old_type: *mut NodeType,
        update_type_on_contradiction: UpdateTypeOnContradiction,
    ) -> EnsureTypeResult {
        let current_type = Self::get_type_unchecked(this, broker, node);
        if !old_type.is_null() {
            *old_type = current_type;
        }
        let new_type = intersect_type(current_type, type_);
        if Self::is_empty_node_type(this, new_type) {
            if *UpdateTypeOnContradiction::to_bool(&raw const update_type_on_contradiction) {
                NodeInfo::set_type(Self::get_or_create_info_for(this, broker, node), node_type::NONE);
            }
            return EnsureTypeResult::Contradiction;
        }
        if node_type_is(current_type, type_, NodeTypeIsVariant::AllowNone) {
            return EnsureTypeResult::AlreadyHadType;
        }
        NodeInfo::intersect_type(Self::get_or_create_info_for(this, broker, node), new_type);
        EnsureTypeResult::TypeUpdated
    }

    pub const EFFECT_EPOCH_FOR_PURE_INSTRUCTIONS: u32 = u32::MAX;

    pub const EFFECT_EPOCH_OVERFLOW: u32 = Self::EFFECT_EPOCH_FOR_PURE_INSTRUCTIONS - 1;

    #[inline]
    pub unsafe fn get_type_unchecked(this: *const Self, broker: *mut JSHeapBroker, node: *mut ValueNode) -> NodeType {
        // We first check the KnownNodeAspects in order to return the most precise
        // type possible.
        let info = Self::try_get_info_for(this, node);
        if info.is_null() {
            // If this node has no NodeInfo (or not known type in its NodeInfo), we
            // fall back to its static type.
            return ValueNode::get_static_type(node, broker);
        }
        let mut actual_type = intersect_type(NodeInfo::type_(info), ValueNode::get_static_type(node, broker));
        if NodeBase::is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>(&raw const (*node).base.base) {
            // The returned value might be more precise than the one stored in the
            // node info.
            actual_type = intersect_type(
                actual_type,
                Self::get_type_unchecked(this, broker, NodeBase::input_node_mut(&raw mut (*node).base.base, 0)),
            );
        }
        actual_type
    }

    /// (elements, index) -> LoadFixedArrayElement. Flushed by any write that
    /// does not pass PreservesTaggedKeyedProperties. Bounded by
    /// MAX_TAGGED_KEYED_PROPERTIES, since the map is copied at every clone.
    pub const MAX_TAGGED_KEYED_PROPERTIES: usize = 100;

    #[inline]
    pub unsafe fn construct(this: *mut Self, pool: *mut KNAPool) {
        (*this).pool = pool;
        (*this).loaded_constant_properties = KnaMapPropertyKey::new(&raw mut (*(*this).pool).loaded_property_pool);
        (*this).loaded_properties = KnaMapPropertyKey::new(&raw mut (*(*this).pool).loaded_property_pool);
        (*this).loaded_tagged_keyed_properties = KnaMapValueNode::new(&raw mut (*(*this).pool).tagged_keyed_pool);
        (*this).loaded_context_constants =
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::new(&raw mut (*(*this).pool).context_slots_pool);
        (*this).loaded_context_slots =
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::new(&raw mut (*(*this).pool).context_slots_pool);
        (*this).available_expressions =
            KnaMap::<u32, AvailableExpression, 8, 9>::new(&raw mut (*(*this).pool).available_expressions_pool);
        (*this).side_effects_require_invalidation = false;
        (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Never;
        (*this).effect_epoch = 0;
        (*this).node_infos = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::new(&raw mut (*(*this).pool).node_infos_pool);
        (*this).virtual_objects = VirtualObjectList::new();
    }

    /// Copy constructor is defaulted but private so that we explicitly call the
    /// Clone method.
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).pool = (*other).pool;
        (*this).loaded_constant_properties =
            KnaMapPropertyKey::new_copy(&raw const (*other).loaded_constant_properties);
        (*this).loaded_properties = KnaMapPropertyKey::new_copy(&raw const (*other).loaded_properties);
        (*this).loaded_tagged_keyed_properties =
            KnaMapValueNode::new_copy(&raw const (*other).loaded_tagged_keyed_properties);
        (*this).loaded_context_constants =
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::new_copy(&raw const (*other).loaded_context_constants);
        (*this).loaded_context_slots =
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::new_copy(&raw const (*other).loaded_context_slots);
        (*this).available_expressions =
            KnaMap::<u32, AvailableExpression, 8, 9>::new_copy(&raw const (*other).available_expressions);
        (*this).side_effects_require_invalidation = (*other).side_effects_require_invalidation;
        (*this).may_have_aliasing_contexts = (*other).may_have_aliasing_contexts;
        (*this).effect_epoch = (*other).effect_epoch;
        (*this).node_infos = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::new_copy(&raw const (*other).node_infos);
        (*this).virtual_objects = (*other).virtual_objects;
    }

    #[inline]
    pub unsafe fn try_find_loaded_property_property_key(
        this: *const Self,
        properties: *const KnaMapPropertyKey,
        lookup_start_object: *mut ValueNode,
        name: PropertyKey,
    ) -> *mut ValueNode {
        let props_for_name = KnaMapPropertyKey::find(properties, &raw const name);
        if KnaMapConstIteratorValueNodeKnaMap::eq(&raw const props_for_name, &KnaMapPropertyKey::end(properties)) {
            return std::ptr::null_mut::<ValueNode>();
        }
        let it = KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::find(
            &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const props_for_name)).second,
            &raw const lookup_start_object,
        );
        if KnaMapConstIteratorValueNode::eq(
            &raw const it,
            &KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::end(
                &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const props_for_name)).second,
            ),
        ) {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities_mut((*KnaMapConstIteratorValueNode::arrow(&raw const it)).second)
    }

    /// get_canonical is used to ensure that nodes in the same conversion chain (eg,
    /// a `number_to_int32` flowing into a `Int32ToFloat64` for instance) share the
    /// same NodeInfo. To do so, get_canonical Unwraps identities and conversions.
    /// There is a subteltly though: get_canonical doesn't Unwrap through Tagged
    /// nodes, because information about one tagged node at the end of a
    /// conversion/identity-chain doesn't necessarily apply to tagged nodes at the
    /// beginning of the chain. For instance, consider:
    ///
    ///   n1: Param
    ///   n2: number_to_int32(n1)
    ///   n3: CheckedSmiTagInt32(n2)
    ///
    /// Here, n3 has NodeType::SMI, but propagating to n1 would be wrong, since n1
    /// could be a smi-ranged HeapNumber.
    /// TODO(496266449): Simply use `Unwrap` once `kTagged` is split into
    /// `kTaggedSigned` and `kTaggedPointer` representations.
    #[inline]
    pub unsafe fn get_canonical(mut node: *mut ValueNode) -> *mut ValueNode {
        node = ValueNode::unwrap_identities_and_returned_values(node);
        if ValueNode::is_tagged(node) {
            return node;
        }
        while NodeBase::is_conversion(&raw const (*node).base.base) {
            let input = ValueNode::unwrap_identities_and_returned_values(NodeBase::input_node_mut(
                &raw mut (*node).base.base,
                0,
            ));
            if ValueNode::is_tagged(input) {
                break;
            }
            node = input;
        }
        node
    }

    #[inline]
    pub unsafe fn find_info_mut(this: *mut Self, mut node: *mut ValueNode) -> KnaMapIterator<*mut ValueNode, NodeInfo> {
        node = Self::get_canonical(node);
        KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::find_mut(&raw mut (*this).node_infos, &raw const node)
    }

    #[inline]
    pub unsafe fn find_info(this: *const Self, mut node: *mut ValueNode) -> KnaMapConstIteratorNodeInfo {
        node = Self::get_canonical(node);
        KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::find(&raw const (*this).node_infos, &raw const node)
    }

    #[inline]
    pub unsafe fn is_valid(this: *mut Self, it: KnaMapIterator<*mut ValueNode, NodeInfo>) -> bool {
        it.ne::<9>(&KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::end(&raw const (*this).node_infos))
    }

    #[inline]
    pub unsafe fn is_valid_const_iterator(this: *const Self, it: *mut KnaMapConstIteratorNodeInfo) -> bool {
        KnaMapConstIteratorNodeInfo::ne(
            it,
            &KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::end(&raw const (*this).node_infos),
        )
    }
}

pub trait ForwardAsTuple<T, U, _Tp0, _Tp1>: Sized {
    unsafe fn forward_as_tuple(__t: Self, __t_2: T) -> U;
}

pub trait ForwardAsTupleWord32<T, U, _Tp0, _Tp1, _Tp2>: Sized {
    unsafe fn forward_as_tuple(__t: Self, __t_2: T, __t_3: U) -> tuple::tuple<Self, T, U>;
}

pub trait ForwardAsTupleI32<T, U, V, W, X, _Tp0, _Tp1, _Tp2, _Tp3, _Tp4, _Tp5>: Sized {
    unsafe fn forward_as_tuple(
        __t: Self,
        __t_2: *mut T,
        __t_3: *mut U,
        __t_4: *mut V,
        __t_5: *mut W,
        __t_6: *mut X,
    ) -> tuple_6<Self, *mut T, *mut U, *mut V, *mut W, *mut X>;
}

pub trait Eq<_Tp0, _Tp1>: Sized {
    unsafe fn eq(__x: Self, __y: *const tuple_2<*mut _Tp0, *mut _Tp1>) -> bool;
}

#[cfg(feature = "v8")]
pub trait EqCheckType<_Up0, _Up1>: Sized {
    unsafe fn eq(
        __x: *const tuple::tuple<CheckType, InstanceType, InstanceType>,
        __y: *const tuple::tuple<_Up0, _Up1, _Up1>,
    ) -> bool;
}

#[cfg(feature = "v8")]
impl<NodeT: Copy, const N: u16> FindExpression<array_0_2<*mut ValueNode>, NodeT, N> for KnownNodeAspects {
    #[inline(always)]
    unsafe fn find_expression(this: *mut Self, hash: u32, inputs: *mut array_0_2<*mut ValueNode>) -> *mut NodeT {
        KnownNodeAspects::find_expression_u32_5::<NodeT, N>(this, hash, inputs)
    }
}

#[cfg(feature = "v8")]
impl<const N: usize, NodeT: Copy, const M: u16> FindExpression<array<*mut ValueNode, N>, NodeT, M>
    for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(this: *mut Self, hash: u32, inputs: *mut array<*mut ValueNode, N>) -> *mut NodeT {
        KnownNodeAspects::find_expression::<N, NodeT, M>(this, hash, inputs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, NodeT: Copy, Args0: Copy, const N: u16, U: Copy, V: Copy>
    FindExpressionWithArgs<array_0_2<*mut ValueNode>, T, NodeT, Args0, N, U, V, ()> for KnownNodeAspects
where
    *const U: maglev_ir::Eq<*const V, ()>,
    NodeT: Options<U>,
    T: maglev_kna_map::ForwardAsTuple<V, Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        this: *mut Self,
        hash: u32,
        inputs: *mut array_0_2<*mut ValueNode>,
        args: T,
    ) -> *mut NodeT {
        KnownNodeAspects::find_expression_u32_3::<T, NodeT, N, U, V, Args0>(this, hash, inputs, args)
    }
}

#[cfg(feature = "v8")]
impl<const N: usize, T: Copy, NodeT: Copy, Args0: Copy, const M: u16, U: Copy, V: Copy, W: Copy>
    FindExpressionWithArgs<array<*mut ValueNode, N>, T, NodeT, Args0, M, U, V, W> for KnownNodeAspects
where
    *const U: maglev_ir::Eq<*const V, W>,
    NodeT: Options<U>,
    T: maglev_kna_map::ForwardAsTuple<V, Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, N>,
        args: T,
    ) -> *mut NodeT {
        KnownNodeAspects::find_expression_u32::<N, T, NodeT, M, U, V, W, Args0>(this, hash, inputs, args)
    }
}

#[cfg(feature = "v8")]
pub trait ReceiverInput: Sized {
    unsafe fn receiver_input(this: *mut Self) -> Input;
}

#[cfg(feature = "v8")]
pub trait TransitionSources: Sized {
    unsafe fn transition_sources(this: *const Self) -> *const ZoneVector<MapRef>;
}

impl KnownNodeAspectsDeleter {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(self, kna: *mut KnownNodeAspects) {
        let pool = (*kna).pool;
        KnownNodeAspects::destroy(kna);
        KNAPool::free(pool, kna);
    }
}

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    #[inline]
    pub unsafe fn make(mut pool: *mut KNAPool) -> unique_ptr<Self, KnownNodeAspectsDeleter> {
        KNAPool::make_kna_pool(pool, &raw mut pool)
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Self, KnownNodeAspectsDeleter> {
        KNAPool::make_known_node_aspects((*this).pool, this)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownMapsMerger<MapContainer> {
    pub broker: *mut JSHeapBroker,
    pub zone: *mut Zone,
    pub requested_maps: *const MapContainer,
    pub intersect_set: ZoneCompactSet<MapRef>,
    pub known_maps_are_subset_of_requested_maps: bool,
    pub existing_known_maps_found: bool,
    pub emit_check_with_migration: bool,
    pub any_map_is_unstable: bool,
    pub node_type: NodeType,
}

#[cfg(feature = "v8")]
impl<MapContainer: Copy> KnownMapsMerger<MapContainer> {
    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, zone: *mut Zone, requested_maps: *const MapContainer) -> Self {
        Self {
            broker,
            zone,
            requested_maps,
            intersect_set: ZoneCompactSet::<MapRef>::new(),
            known_maps_are_subset_of_requested_maps: true,
            existing_known_maps_found: true,
            emit_check_with_migration: false,
            any_map_is_unstable: false,
            node_type: empty_node_type(),
        }
    }

    #[inline]
    pub unsafe fn intersect_with_known_node_aspects(
        this: *mut Self,
        object: *mut ValueNode,
        known_node_aspects: *const KnownNodeAspects,
    ) where
        MapContainer: Begin<*const MapContainer, *const MapRef> + End<*const MapContainer, *const MapRef>,
    {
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
                    <MapContainer as Begin<*const MapContainer, *const MapRef>>::begin((*this).requested_maps),
                    <MapContainer as End<*const MapContainer, *const MapRef>>::end((*this).requested_maps),
                    &raw const possible_map,
                ) != <MapContainer as End<*const MapContainer, *const MapRef>>::end((*this).requested_maps)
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
            for map in rt::values(
                <MapContainer as Begin<*const MapContainer, *const MapRef>>::begin((*this).requested_maps),
                <MapContainer as End<*const MapContainer, *const MapRef>>::end((*this).requested_maps),
            ) {
                Self::insert_map(this, map);
            }
        }
    }

    /// Returns false if the object now has the empty type, true otherwise.
    #[inline]
    pub unsafe fn update_known_node_aspects(
        this: *mut Self,
        object: *mut ValueNode,
        known_node_aspects: *mut KnownNodeAspects,
    ) -> bool {
        // Update known maps.
        let node_info = KnownNodeAspects::get_or_create_info_for(known_node_aspects, (*this).broker, object);
        if !NodeInfo::set_possible_maps(
            node_info,
            &raw const (*this).intersect_set,
            (*this).any_map_is_unstable,
            (*this).node_type,
            (*this).broker,
            known_node_aspects,
        ) {
            return false;
        }
        // Make sure known_node_aspects.side_effects_require_invalidation is updated
        // in case any_map_is_unstable changed to true for this object
        // -- this can happen if this was an intersection with the universal set
        // which added new possible unstable maps.
        if (*this).any_map_is_unstable {
            KnownNodeAspects::mark_side_effects_require_invalidation(known_node_aspects);
        }
        // At this point, known_node_aspects.side_effects_require_invalidation may
        // be true despite there no longer being any unstable maps for any nodes (if
        // this was the only node with unstable maps and this intersection removed
        // those). This is ok, because that's at worst just an overestimate -- we
        // could track whether this node's any_map_is_unstable flipped
        // from true to false, but this is likely overkill. Insert stable map
        // dependencies which weren't inserted yet. This is only needed if our set
        // of known maps was empty and we created it anew based on maps we checked.
        if !(*this).existing_known_maps_found {
            let mut begin = ZoneCompactSet::<MapRef>::begin(&raw const (*this).intersect_set);
            let end = ZoneCompactSet::<MapRef>::end(&raw const (*this).intersect_set);
            while begin.ne(end) {
                let map = begin.deref();
                if MapRef::is_stable(&raw const map) {
                    CompilationDependencies::depend_on_stable_map(JSHeapBroker::dependencies((*this).broker), map);
                }
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
        } else {
            // TODO(victorgomes): Add a DCHECK_SLOW that checks if the maps already
            // exist in the CompilationDependencySet.
        }
        true
    }

    #[inline]
    pub unsafe fn known_maps_are_subset_of_requested_maps(this: *const Self) -> bool {
        (*this).known_maps_are_subset_of_requested_maps
    }

    #[inline]
    pub unsafe fn intersect_set(this: *const Self) -> *const ZoneCompactSet<MapRef> { &raw const (*this).intersect_set }

    #[inline]
    pub unsafe fn node_type(this: *const Self) -> NodeType { (*this).node_type }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn insert_map(this: *mut Self, map: MapRef) {
        if MapRef::is_migration_target(&raw const map) {
            (*this).emit_check_with_migration = true;
        }
        let mut new_type = static_type_for_map(map, (*this).broker);
        if new_type == node_type::HEAP_NUMBER {
            new_type = union_type(new_type, node_type::SMI);
        }
        (*this).node_type = union_type((*this).node_type, new_type);
        if !MapRef::is_stable(&raw const map) {
            (*this).any_map_is_unstable = true;
        }
        ZoneCompactSet::<MapRef>::insert(&raw mut (*this).intersect_set, map, Self::zone(this));
    }
}

pub trait Begin<T, U>: Sized {
    unsafe fn begin(this: T) -> U;
}

pub trait End<T, U>: Sized {
    unsafe fn end(this: T) -> U;
}

pub static RED: rt::Global<*const i8> = rt::Global::new(c"\x1b[31m".as_ptr());

pub static GREEN: rt::Global<*const i8> = rt::Global::new(c"\x1b[32m".as_ptr());

pub static YELLOW: rt::Global<*const i8> = rt::Global::new(c"\x1b[33m".as_ptr());

pub static CYAN: rt::Global<*const i8> = rt::Global::new(c"\x1b[36m".as_ptr());

pub static RESET: rt::Global<*const i8> = rt::Global::new(c"\x1b[0m".as_ptr());

pub static BOLD: rt::Global<*const i8> = rt::Global::new(c"\x1b[1m".as_ptr());

#[cfg(feature = "v8")]
pub unsafe fn print_possible_maps(os: *mut ostream, maps: *const ZoneCompactSet<MapRef>) {
    print_str(os, c"{ ".as_ptr());
    let mut first = true;
    let mut begin = ZoneCompactSet::<MapRef>::begin(maps);
    let end = ZoneCompactSet::<MapRef>::end(maps);
    while begin.ne(end) {
        let map = begin.deref();
        if !first {
            print_str(os, c", ".as_ptr());
        }
        first = false;
        print_brief(
            os,
            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(MapRef::object(&raw const map).deref().base.base),
        );
        ZoneCompactSetConstIterator::inc(&raw mut begin);
    }
    print_str(os, c" }".as_ptr());
}

#[cfg(feature = "v8")]
pub unsafe fn trace_merge(node: *mut ValueNode, lhs: *mut NodeInfo, rhs: *const NodeInfo) {
    // Only print if there is something interesting to merge.
    if !NodeInfo::possible_maps_are_known(lhs) && !NodeInfo::possible_maps_are_known(rhs) {
        return;
    }
    print_str(
        print_str(
            print_print_node_label(
                print_str(print_str(cout.p(), *YELLOW.p()), c"[KNA] Merge: ".as_ptr()),
                &PrintNodeLabel::new(&raw const (*node).base.base),
            ),
            c" ".as_ptr(),
        ),
        *RESET.p(),
    );
    if NodeInfo::possible_maps_are_known(lhs) {
        print_possible_maps(cout.p(), NodeInfo::possible_maps(lhs));
    } else {
        print_str(cout.p(), c"<unknown>".as_ptr());
    }
    print_str(
        ostream::shl_bool(print_str(cout.p(), c" (stale=".as_ptr()), NodeInfo::maps_are_stale(lhs)),
        c") U ".as_ptr(),
    );
    if NodeInfo::possible_maps_are_known(rhs) {
        print_possible_maps(cout.p(), NodeInfo::possible_maps(rhs));
    } else {
        print_str(cout.p(), c"<unknown>".as_ptr());
    }
    ostream::shl(
        print_str(
            ostream::shl_bool(print_str(cout.p(), c" (stale=".as_ptr()), NodeInfo::maps_are_stale(rhs)),
            c")".as_ptr(),
        ),
        Some(endl),
    );
}

pub trait DestructivelyMergeWith<T, U, MergeFunc, KeepLhsOnlyFunc>: Sized {
    unsafe fn destructively_merge_with(this: *mut Self, rhs: *const Self, merge: *mut T, keep_lhs_only: *mut U);
}

/// Destructively merges the right map into the left map, such that the left
/// map is mutated to become the result. Values that are in both maps are
/// passed to `merge` to be merged with each other -- the LHS here is expected
/// to be mutated. Entries only in the left map are passed to `keep_lhs_only`,
/// which may also mutate the value and decides whether the entry survives;
/// entries only in the right map are dropped. Both functors see keys in
/// ascending order.
#[cfg(feature = "v8")]
pub unsafe fn destructively_merge<Key: Copy, Value: Copy, T: Copy, U: Copy, MergeFunc: Copy, KeepLhsOnlyFunc: Copy>(
    lhs_map: *mut KnaMap<Key, Value, 8, 9>,
    rhs_map: *const KnaMap<Key, Value, 8, 9>,
    merge: *mut T,
    keep_lhs_only: *mut U,
) where
    KnaMap<Key, Value, 8, 9>: DestructivelyMergeWith<T, U, MergeFunc, KeepLhsOnlyFunc>,
{
    <KnaMap<Key, Value, 8, 9> as DestructivelyMergeWith<T, U, MergeFunc, KeepLhsOnlyFunc>>::destructively_merge_with(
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
#[cfg(feature = "v8")]
pub unsafe fn destructively_intersect<Key: Copy, Value: Copy, T: Copy, MergeFunc: Copy>(
    lhs_map: *mut KnaMap<Key, Value, 8, 9>,
    rhs_map: *const KnaMap<Key, Value, 8, 9>,
    func: *mut T,
) where
    KnaMap<Key, Value, 8, 9>: DestructivelyMergeWith<T, NeverKeepLhsOnly, MergeFunc, NeverKeepLhsOnly>,
{
    destructively_merge::<Key, Value, T, NeverKeepLhsOnly, MergeFunc, NeverKeepLhsOnly>(
        lhs_map,
        rhs_map,
        func,
        &mut rt::zeroed!(NeverKeepLhsOnly),
    );
}

// LINT.IfChange(LoopInvariantFacts)

/// Membership queries against a sorted ZoneSet, advanced in lock step with a
/// caller iterating its own sorted container: between Resets, keys must be
/// queried in ascending order.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IgnoreListCursor<Key> {
    pub set: *const ZoneSet<Key>,
    pub it: __tree_const_iterator<Key, *mut __tree_node<Key, Key>>,
    pub _of: std::marker::PhantomData<Key>,
}

#[cfg(feature = "v8")]
impl<Key: Copy> IgnoreListCursor<Key> {
    #[inline]
    pub unsafe fn new(set: *const ZoneSet<Key>) -> Self {
        Self {
            set,
            it: set::<
                Key,
                less<Key>,
                ZoneAllocator<Key>,
                __tree_2<Key, less<Key>, ZoneAllocator<Key>, ZoneAllocator<__tree_node<Key, Key>>>,
            >::begin(
                set as *const set<
                    Key,
                    less<Key>,
                    ZoneAllocator<Key>,
                    __tree_2<Key, less<Key>, ZoneAllocator<Key>, ZoneAllocator<__tree_node<Key, Key>>>,
                >,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl<Key: Copy> NewWithZone<*const ZoneSet<Key>, (), false, (), (), false> for IgnoreListCursor<Key> {
    #[inline(always)]
    unsafe fn new(set: *const ZoneSet<Key>) -> Self { IgnoreListCursor::<Key>::new(set) }
}

/// Decides whether a cached property fact provably survives a loop whose
/// writes are summarized by `loop_effects`. start_key must be called with
/// ascending keys, and object_invariant with ascending objects per key.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopInvariantPropertyFilter {
    pub loop_effects: *const LoopEffects,
    pub keys_cleared: IgnoreListCursor<PropertyKey>,
    pub objects_written: IgnoreListCursor<*mut ValueNode>,
    pub aspects: *const KnownNodeAspects,
    pub key_cleared: bool,
    pub check_elements_transition: bool,
}

#[cfg(feature = "v8")]
impl LoopInvariantPropertyFilter {
    #[inline]
    pub unsafe fn new(
        loop_effects: *const LoopEffects,
        objects_written: *const ZoneSet<*mut ValueNode>,
        aspects: *const KnownNodeAspects,
    ) -> Self {
        Self {
            loop_effects,
            keys_cleared: IgnoreListCursor::<PropertyKey>::new(&raw const (*loop_effects).keys_cleared),
            objects_written: IgnoreListCursor::<*mut ValueNode>::new(objects_written),
            aspects,
            key_cleared: false,
            check_elements_transition: false,
        }
    }

    #[inline]
    pub unsafe fn start_key(this: *mut Self, key: PropertyKey) -> bool {
        (*this).key_cleared = IgnoreListCursor::<PropertyKey>::contains(&raw mut (*this).keys_cleared, &raw const key);
        (*this).check_elements_transition =
            (*(*this).loop_effects).elements_kind_transitioned && key.eq(PropertyKey::elements());
        IgnoreListCursor::<*mut ValueNode>::reset(&raw mut (*this).objects_written);
        !(*this).key_cleared
    }

    #[inline]
    pub unsafe fn object_invariant(this: *mut Self, obj: *mut ValueNode) -> bool {
        if (*this).key_cleared {
            return false;
        }
        if IgnoreListCursor::<*mut ValueNode>::contains(&raw mut (*this).objects_written, &raw const obj) {
            return false;
        }
        if (*this).check_elements_transition
            && KnownNodeAspects::try_get_info_with_fresh_maps((*this).aspects, obj).is_null()
        {
            return false;
        }
        true
    }
}

pub trait Includes<T, IsEmptyFunction>: Sized {
    unsafe fn includes(
        this: *const Self,
        bs: *const Self,
        compare: Option<unsafe fn(T, T) -> bool>,
        is_empty: IsEmptyFunction,
    ) -> bool;
}

// LINT.ThenChange(:is_compatible_with_loop_header)

/// Takes two ordered maps and ensures that every element in `as` is
///  * also present in `bs` and
///  * `Compare(a, b)` holds for each value.
#[cfg(feature = "v8")]
pub unsafe fn aspect_includes<T: Copy, U: Copy, V: Copy, IsEmptyFunction: Copy>(
    as_: *const KnaMap<T, U, 8, 9>,
    bs: *const KnaMap<T, U, 8, 9>,
    compare: Option<unsafe fn(V, V) -> bool>,
    is_empty: IsEmptyFunction,
) -> bool
where
    KnaMap<T, U, 8, 9>: Includes<V, IsEmptyFunction>,
{
    <KnaMap<T, U, 8, 9> as Includes<V, IsEmptyFunction>>::includes(as_, bs, compare, is_empty)
}

#[cfg(feature = "v8")]
pub unsafe fn loop_header_compatible_with_back_edge(loop_header: *const NodeInfo, backedge: *const NodeInfo) -> bool {
    // TODO(428667907): Ideally we should bail out early for the kNone type.
    if !node_type_is(NodeInfo::type_(backedge), NodeInfo::type_(loop_header), NodeTypeIsVariant::AllowNone) {
        return false;
    }
    if NodeInfo::possible_maps_are_known(loop_header) && NodeInfo::any_map_is_unstable(loop_header) {
        if !NodeInfo::possible_maps_are_known(backedge) {
            return false;
        }
        if !NodeInfo::maps_are_stale(loop_header) && NodeInfo::maps_are_stale(backedge) {
            return false;
        }
        if !(*NodeInfo::possible_maps(loop_header)).contains(*NodeInfo::possible_maps(backedge)) {
            return false;
        }
    }
    true
}

#[cfg(feature = "v8")]
pub unsafe fn node_info_is_empty(info: *const NodeInfo) -> bool {
    NodeInfo::type_(info) == node_type::UNKNOWN && !NodeInfo::possible_maps_are_known(info)
}

#[cfg(feature = "v8")]
pub unsafe fn node_info_type_is(before: *const NodeInfo, after: *const NodeInfo) -> bool {
    // TODO(428667907): Ideally we should bail out early for the kNone type.
    node_type_is(NodeInfo::type_(after), NodeInfo::type_(before), NodeTypeIsVariant::AllowNone)
}

#[cfg(feature = "v8")]
pub unsafe fn same_value(before: *mut ValueNode, after: *mut ValueNode) -> bool {
    // Nodes from loop headers can contain identities since the KnownNodeAspects
    // constructor used in clone_for_loop_header does not unwrap them.
    before == after || (!before.is_null() && ValueNode::unwrap_identities_mut(before) == after)
}

#[cfg(feature = "v8")]
impl NodeInfo {
    pub unsafe fn trace_set_possible_maps(
        known_node_aspects: *const KnownNodeAspects,
        node_info: *const Self,
        possible_maps: *const ZoneCompactSet<MapRef>,
    ) {
        check_3!(V8_FLAGS.trace_maglev_kna, c"v8_flags.trace_maglev_kna");
        let node = KnownNodeAspects::find_node(known_node_aspects, node_info);
        check_not_null!(node, c"(node) != nullptr");
        print_str(
            print_str(
                print_print_node_label(
                    print_str(print_str(cout.p(), *GREEN.p()), c"[KNA] Set maps: ".as_ptr()),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c" ".as_ptr(),
            ),
            *RESET.p(),
        );
        print_possible_maps(cout.p(), possible_maps);
        ostream::shl(cout.p(), Some(endl));
    }
}

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    /// Note: `KnaMap::can_skip_shared_range` skips shared roots and leaves during
    /// `destructively_intersect` based on the survival and side-effect invariants of
    /// the merge callbacks below; keep `can_skip_shared_range` in sync if these
    /// callbacks change.
    /// LINT.IfChange(KnaMergeSkipShared)
    pub unsafe fn merge(this: *mut Self, other: *const Self, mut zone: *mut Zone) {
        let mut side_effects_require_invalidation = false;
        destructively_intersect::<*mut ValueNode, NodeInfo, KnownNodeAspectsMergeClosure, KnownNodeAspectsMergeClosure>(
            &raw mut (*this).node_infos,
            &raw const (*other).node_infos,
            &mut KnownNodeAspectsMergeClosure {
                zone: &raw mut zone,
                side_effects_require_invalidation: &raw mut side_effects_require_invalidation,
            },
        );
        if (*this).effect_epoch != (*other).effect_epoch {
            (*this).effect_epoch = (*this).effect_epoch.max((*other).effect_epoch).wrapping_add(1);
        }
        destructively_intersect::<
            u32,
            AvailableExpression,
            KnownNodeAspectsMergeClosure_2,
            KnownNodeAspectsMergeClosure_2,
        >(
            &raw mut (*this).available_expressions,
            &raw const (*other).available_expressions,
            &mut KnownNodeAspectsMergeClosure_2 { this_: this },
        );
        (*this).side_effects_require_invalidation = side_effects_require_invalidation;
        let mut merge_loaded_properties = KnownNodeAspectsMergeClosure_3 { _empty: 0 };
        destructively_intersect::<
            PropertyKey,
            KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
            KnownNodeAspectsMergeClosure_3,
            *mut KnownNodeAspectsMergeClosure_3,
        >(
            &raw mut (*this).loaded_constant_properties,
            &raw const (*other).loaded_constant_properties,
            &raw mut merge_loaded_properties,
        );
        destructively_intersect::<
            PropertyKey,
            KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
            KnownNodeAspectsMergeClosure_3,
            *mut KnownNodeAspectsMergeClosure_3,
        >(
            &raw mut (*this).loaded_properties, &raw const (*other).loaded_properties, &raw mut merge_loaded_properties
        );
        destructively_intersect::<
            pair<*mut ValueNode, *mut ValueNode>,
            *mut ValueNode,
            DefaultMergeFunc,
            DefaultMergeFunc,
        >(
            &raw mut (*this).loaded_tagged_keyed_properties,
            &raw const (*other).loaded_tagged_keyed_properties,
            &mut rt::zeroed!(DefaultMergeFunc),
        );
        maglev_known_node_aspects::destructively_intersect(
            &raw mut (*this).loaded_context_constants,
            &raw const (*other).loaded_context_constants,
            &mut rt::zeroed!(DefaultMergeFunc),
        );
        (*this).may_have_aliasing_contexts = Self::context_slot_loads_alias_merge(
            (*this).may_have_aliasing_contexts,
            Self::may_have_aliasing_contexts(other),
        );
        maglev_known_node_aspects::destructively_intersect(
            &raw mut (*this).loaded_context_slots,
            &raw const (*other).loaded_context_slots,
            &mut rt::zeroed!(DefaultMergeFunc),
        );
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeClosure {
    pub zone: *mut *mut Zone,
    pub side_effects_require_invalidation: *mut bool,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsMergeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode, lhs: *mut NodeInfo, rhs: *const NodeInfo) -> bool {
        if V8_FLAGS.trace_maglev_kna.to_bool() {
            trace_merge(node, lhs, rhs);
        }
        NodeInfo::merge_with(lhs, rhs, *(*this).zone, (*this).side_effects_require_invalidation);
        !NodeInfo::no_info_available(lhs)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeClosure_2 {
    pub this_: *mut KnownNodeAspects,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsMergeClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        hash: u32,
        lhs: AvailableExpression,
        rhs: *const AvailableExpression,
    ) -> bool {
        !NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(lhs.node)
            && lhs.node == (*rhs).node
            && lhs.effect_epoch >= (*(*this).this_).effect_epoch
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeClosure_3 {
    pub _empty: u8,
}

impl KnownNodeAspectsMergeClosure_3 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        rhs: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    ) -> bool {
        // Loaded properties are maps of maps, so just do the destructive
        // intersection recursively.
        destructively_intersect::<*mut ValueNode, *mut ValueNode, DefaultMergeFunc, DefaultMergeFunc>(
            lhs,
            rhs,
            &mut rt::zeroed!(DefaultMergeFunc),
        );
        !KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::empty(lhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsMergeClosure as CallI32<*mut ValueNode, *mut NodeInfo, *const NodeInfo>: call(this: *const Self, node: *mut ValueNode, lhs: *mut NodeInfo, rhs: *const NodeInfo) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsMergeClosure_2 as CallI32<u32, AvailableExpression, *const AvailableExpression>: call(this: *const Self, hash: u32, lhs: AvailableExpression, rhs: *const AvailableExpression) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsMergeClosure_3 as CallI32<PropertyKey, *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>: call(this: *const Self, key: PropertyKey, lhs: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, rhs: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>) -> bool = Self::call);

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    // LINT.ThenChange(maglev-kna-map.h:KnaMergeSkipShared)

    /// Loop-header variant of Merge. The forward (LHS) predecessor dominates the
    /// loop body, so its facts hold throughout the loop: keep them instead of
    /// intersecting with the backedge by pointer equality (which drops the
    /// loop-invariant values the peeler cloned), invalidating only what the loop
    /// body can change.
    pub unsafe fn merge_for_loop(
        this: *mut Self,
        backedge: *const Self,
        zone: *mut Zone,
        mut loop_effects: *const LoopEffects,
        mut loop_has_effects: bool,
    ) {
        if (*this).side_effects_require_invalidation
            && (loop_effects.is_null()
                || (*loop_effects).unstable_aspects_cleared
                || (*loop_effects).elements_kind_transitioned)
        {
            Self::on_side_effect(this);
        }
        // TODO(jgruber): Recompute loop effects after lazy inlining, which can
        // replace effectful calls with pure operations.
        if loop_has_effects {
            Self::increment_effect_epoch(this);
        }
        KnaMap::<u32, AvailableExpression, 8, 9>::erase_if_merge_for_loop_closure(
            &raw mut (*this).available_expressions,
            &mut KnownNodeAspectsMergeForLoopClosure_10 { loop_has_effects: &raw mut loop_has_effects, this_: this },
        );
        let keep_invariant_loads = !loop_effects.is_null() && !(*loop_effects).unstable_aspects_cleared;
        let mut same_load = KnownNodeAspectsMergeForLoopClosure_7 { _empty: 0 };
        let mut merge_constant_properties = KnownNodeAspectsMergeForLoopClosure_6 { same_load: &raw mut same_load };
        rt::object!(ZoneSet<*mut ValueNode>, objects_written = <ZoneSet<*mut ValueNode>>::construct(zone));
        if keep_invariant_loads {
            let mut begin = SetValueNodeZoneAllocator::begin(&raw const (*loop_effects).objects_written.base);
            let end = SetValueNodeZoneAllocator::end(&raw const (*loop_effects).objects_written.base);
            while ne_tree_const_iterator::<*mut ValueNode, __tree_node<*mut ValueNode, *mut ValueNode>>(begin, end) {
                let obj =
                    *__tree_const_iterator::<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>::deref::<
                        *mut ValueNode,
                    >(&raw const begin);
                SetValueNodeZoneAllocator::insert(
                    objects_written as *mut SetValueNodeZoneAllocator,
                    &mut ValueNode::unwrap_identities_mut(obj),
                );
                __tree_const_iterator::<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>::inc(
                    &raw mut begin,
                );
            }
        }
        let mut filter = OptionalLoopInvariantPropertyFilter::new();
        if keep_invariant_loads {
            OptionalLoopInvariantPropertyFilter::emplace_loop_effects(
                &raw mut filter,
                &raw mut loop_effects,
                objects_written,
                &mut { this },
            );
        }
        let mut entry_invariant = KnownNodeAspectsMergeForLoopClosure_12 { filter: &raw mut filter };
        let mut keep_forward_fact = KnownNodeAspectsMergeForLoopClosure { entry_invariant: &raw mut entry_invariant };
        let mut merge_object_fact = KnownNodeAspectsMergeForLoopClosure_2 {
            entry_invariant: &raw mut entry_invariant,
            same_load: &raw mut same_load,
        };
        let mut merge_properties_of_key = KnownNodeAspectsMergeForLoopClosure_3 {
            filter: &raw mut filter,
            merge_object_fact: &raw mut merge_object_fact,
            keep_forward_fact: &raw mut keep_forward_fact,
        };
        let mut keep_forward_properties_of_key = KnownNodeAspectsMergeForLoopClosure_5 {
            filter: &raw mut filter,
            keep_forward_fact: &raw mut keep_forward_fact,
        };
        destructively_intersect::<
            PropertyKey,
            KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
            KnownNodeAspectsMergeForLoopClosure_6,
            *mut KnownNodeAspectsMergeForLoopClosure_6,
        >(
            &raw mut (*this).loaded_constant_properties,
            &raw const (*backedge).loaded_constant_properties,
            &raw mut merge_constant_properties,
        );
        // The forward predecessor dominates the loop body and the loop effects
        // summarize every write in the body, so a forward fact provably untouched
        // by the loop is kept even without a matching backedge entry.
        destructively_merge::<
            PropertyKey,
            KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
            KnownNodeAspectsMergeForLoopClosure_3,
            KnownNodeAspectsMergeForLoopClosure_5,
            *mut KnownNodeAspectsMergeForLoopClosure_3,
            *mut KnownNodeAspectsMergeForLoopClosure_5,
        >(
            &raw mut (*this).loaded_properties,
            &raw const (*backedge).loaded_properties,
            &raw mut merge_properties_of_key,
            &raw mut keep_forward_properties_of_key,
        );
        destructively_intersect::<
            pair<*mut ValueNode, *mut ValueNode>,
            *mut ValueNode,
            DefaultMergeFunc,
            DefaultMergeFunc,
        >(
            &raw mut (*this).loaded_tagged_keyed_properties,
            &raw const (*backedge).loaded_tagged_keyed_properties,
            &mut rt::zeroed!(DefaultMergeFunc),
        );
        destructively_intersect::<
            TupleValueNode,
            *mut ValueNode,
            KnownNodeAspectsMergeForLoopClosure_8,
            KnownNodeAspectsMergeForLoopClosure_8,
        >(
            &raw mut (*this).loaded_context_constants,
            &raw const (*backedge).loaded_context_constants,
            &mut KnownNodeAspectsMergeForLoopClosure_8 { same_load: &raw mut same_load },
        );
        (*this).may_have_aliasing_contexts = Self::context_slot_loads_alias_merge(
            (*this).may_have_aliasing_contexts,
            Self::may_have_aliasing_contexts(backedge),
        );
        let context_stores_may_alias = !matches!((*this).may_have_aliasing_contexts, ContextSlotLoadsAlias::Never);
        let mut slot_written = optional_2::<IgnoreListCursor<TupleValueNode>, OptionalMoveBaseValueNodeTuple>::new();
        if keep_invariant_loads && !(*loop_effects).may_have_aliasing_contexts {
            optional_2::<IgnoreListCursor<TupleValueNode>, OptionalMoveBaseValueNodeTuple>::emplace_value_node(
                &raw mut slot_written,
                &raw const (*loop_effects).context_slot_written,
            );
        }
        let mut context_slot_invariant = KnownNodeAspectsMergeForLoopClosure_13 {
            slot_written: &raw mut slot_written,
            context_stores_may_alias: &raw const context_stores_may_alias,
            loop_effects: &raw mut loop_effects,
        };
        // TODO(victorgomes): Like loaded_properties above, an invariant forward
        // context slot could be kept without a backedge witness.
        destructively_intersect::<
            TupleValueNode,
            *mut ValueNode,
            KnownNodeAspectsMergeForLoopClosure_9,
            KnownNodeAspectsMergeForLoopClosure_9,
        >(
            &raw mut (*this).loaded_context_slots,
            &raw const (*backedge).loaded_context_slots,
            &mut KnownNodeAspectsMergeForLoopClosure_9 {
                context_slot_invariant: &raw mut context_slot_invariant,
                same_load: &raw mut same_load,
            },
        );
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_10 {
    pub loop_has_effects: *mut bool,
    pub this_: *mut KnownNodeAspects,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsMergeForLoopClosure_10 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: u32, expr: AvailableExpression) -> bool {
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(expr.node) {
            return true;
        }
        if expr.effect_epoch == KnownNodeAspects::EFFECT_EPOCH_FOR_PURE_INSTRUCTIONS {
            return false;
        }
        // The graph builder's backedge epoch is not comparable with the recomputed
        // forward epoch. loop_has_effects was determined during graph building.
        if *(*this).loop_has_effects {
            return true;
        }
        expr.effect_epoch < (*(*this).this_).effect_epoch
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_7 {
    pub _empty: u8,
}

impl KnownNodeAspectsMergeForLoopClosure_7 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: *mut ValueNode, rhs: *mut ValueNode) -> bool {
        !lhs.is_null()
            && !rhs.is_null()
            && NodeBase::is_structurally_equal_to(
                &raw const (*ValueNode::unwrap_identities_mut(lhs)).base.base,
                &raw const (*ValueNode::unwrap_identities_mut(rhs)).base.base,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_6 {
    pub same_load: *mut KnownNodeAspectsMergeForLoopClosure_7,
}

impl KnownNodeAspectsMergeForLoopClosure_6 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        rhs: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    ) -> bool {
        destructively_intersect::<
            *mut ValueNode,
            *mut ValueNode,
            KnownNodeAspectsMergeForLoopClosure_4,
            KnownNodeAspectsMergeForLoopClosure_4,
        >(lhs, rhs, &mut KnownNodeAspectsMergeForLoopClosure_4 { same_load: (*this).same_load });
        !KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::empty(lhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_4 {
    pub same_load: *mut KnownNodeAspectsMergeForLoopClosure_7,
}

impl KnownNodeAspectsMergeForLoopClosure_4 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, l: *mut ValueNode, r: *mut ValueNode) -> bool {
        l == r || KnownNodeAspectsMergeForLoopClosure_7::call((*this).same_load, l, r)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_12 {
    pub filter: *mut OptionalLoopInvariantPropertyFilter,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsMergeForLoopClosure_12 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode) -> bool {
        __optional_storage_base::<LoopInvariantPropertyFilter, OptionalDestructBaseTrue<LoopInvariantPropertyFilter>>::has_value_2(&raw const (*(*this).filter).base.base.base.base.base) && LoopInvariantPropertyFilter::object_invariant(OptionalLoopInvariantPropertyFilter::arrow_mut((*this).filter), obj)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure {
    pub entry_invariant: *mut KnownNodeAspectsMergeForLoopClosure_12,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsMergeForLoopClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, l: *mut *mut ValueNode) -> bool {
        if !(*l).is_null() {
            *l = ValueNode::unwrap_identities_mut(*l);
        }
        !(*l).is_null() && KnownNodeAspectsMergeForLoopClosure_12::call((*this).entry_invariant, obj)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_2 {
    pub entry_invariant: *mut KnownNodeAspectsMergeForLoopClosure_12,
    pub same_load: *mut KnownNodeAspectsMergeForLoopClosure_7,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsMergeForLoopClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, l: *mut *mut ValueNode, mut r: *mut ValueNode) -> bool {
        if !(*l).is_null() {
            *l = ValueNode::unwrap_identities_mut(*l);
        }
        if !r.is_null() {
            r = ValueNode::unwrap_identities_mut(r);
        }
        if r.is_null() {
            return !(*l).is_null() && KnownNodeAspectsMergeForLoopClosure_12::call((*this).entry_invariant, obj);
        }
        *l == r
            || (KnownNodeAspectsMergeForLoopClosure_12::call((*this).entry_invariant, obj)
                && KnownNodeAspectsMergeForLoopClosure_7::call((*this).same_load, *l, r))
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_3 {
    pub filter: *mut OptionalLoopInvariantPropertyFilter,
    pub merge_object_fact: *mut KnownNodeAspectsMergeForLoopClosure_2,
    pub keep_forward_fact: *mut KnownNodeAspectsMergeForLoopClosure,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsMergeForLoopClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
        rhs: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    ) -> bool {
        if OptionalLoopInvariantPropertyFilter::to_bool((*this).filter) {
            LoopInvariantPropertyFilter::start_key(OptionalLoopInvariantPropertyFilter::arrow_mut((*this).filter), key);
        }
        destructively_merge::<
            *mut ValueNode,
            *mut ValueNode,
            KnownNodeAspectsMergeForLoopClosure_2,
            KnownNodeAspectsMergeForLoopClosure,
            *mut KnownNodeAspectsMergeForLoopClosure_2,
            *mut KnownNodeAspectsMergeForLoopClosure,
        >(lhs, rhs, (*this).merge_object_fact, (*this).keep_forward_fact);
        !KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::empty(lhs)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_5 {
    pub filter: *mut OptionalLoopInvariantPropertyFilter,
    pub keep_forward_fact: *mut KnownNodeAspectsMergeForLoopClosure,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsMergeForLoopClosure_5 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    ) -> bool {
        if !OptionalLoopInvariantPropertyFilter::to_bool((*this).filter)
            || !LoopInvariantPropertyFilter::start_key(
                OptionalLoopInvariantPropertyFilter::arrow_mut((*this).filter),
                key,
            )
        {
            return false;
        }
        KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::erase_if::<KnownNodeAspectsMergeForLoopClosure_11>(
            lhs,
            &mut KnownNodeAspectsMergeForLoopClosure_11 { keep_forward_fact: (*this).keep_forward_fact },
        );
        !KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::empty(lhs)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_11 {
    pub keep_forward_fact: *mut KnownNodeAspectsMergeForLoopClosure,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsMergeForLoopClosure_11 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut *mut ValueNode) -> bool {
        !KnownNodeAspectsMergeForLoopClosure::call((*this).keep_forward_fact, obj, val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_8 {
    pub same_load: *mut KnownNodeAspectsMergeForLoopClosure_7,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_13 {
    pub slot_written: *mut optional_2<IgnoreListCursor<TupleValueNode>, OptionalMoveBaseValueNodeTuple>,
    pub context_stores_may_alias: *const bool,
    pub loop_effects: *mut *const LoopEffects,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsMergeForLoopClosure_13 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const TupleValueNode) -> bool {
        if !OptionalStorageBaseValueNodeTuple::has_value_2(&raw const (*(*this).slot_written).base.base.base.base.base)
        {
            return false;
        }
        if IgnoreListCursor::<TupleValueNode>::contains(
            optional_2::<IgnoreListCursor<TupleValueNode>, OptionalMoveBaseValueNodeTuple>::arrow_mut(
                (*this).slot_written,
            ),
            key,
        ) {
            return false;
        }
        if *(*this).context_stores_may_alias
            && LoopEffects::writes_context_slot_offset(*(*this).loop_effects, *get_value_node::<i32, 1>(key))
        {
            return false;
        }
        true
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_9 {
    pub context_slot_invariant: *mut KnownNodeAspectsMergeForLoopClosure_13,
    pub same_load: *mut KnownNodeAspectsMergeForLoopClosure_7,
}

#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsMergeForLoopClosure_6 as CallI32<PropertyKey, *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>: call(this: *const Self, key: PropertyKey, lhs: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, rhs: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsMergeForLoopClosure as CallWithKAndLhs<*mut ValueNode, *mut ValueNode>: call(this: *const Self, obj: *mut ValueNode, l: *mut *mut ValueNode) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsMergeForLoopClosure_3 as CallI32<PropertyKey, *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>: call(this: *const Self, key: PropertyKey, lhs: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>, rhs: *const KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsMergeForLoopClosure_5 as CallWithKAndLhs<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>: call(this: *const Self, key: PropertyKey, lhs: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsMergeForLoopClosure_11 as CallWithK<*mut ValueNode, *mut ValueNode>: call(this: *const Self, obj: *mut ValueNode, val: *mut *mut ValueNode) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsMergeForLoopClosure_8 as CallWithKey: call(this: *const Self, key: TupleValueNode, l: *mut ValueNode, r: *mut ValueNode) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsMergeForLoopClosure_9 as CallWithKey: call(this: *const Self, key: TupleValueNode, l: *mut ValueNode, r: *mut ValueNode) -> bool = Self::call);

#[cfg(feature = "v8")]
impl RemapPropertyAndContextNodesClosure {
    #[inline]
    pub unsafe fn call<auto_1: Copy>(this: *const Self, p1: *const auto_1, value: *mut *mut ValueNode) {
        *value = RemapLoopHeaderPhisClosure::call((*this).remap, *value);
    }
}

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    /// Unwraps identities and single-input phis in the node-valued keys of the
    /// aspect maps (node_infos keys, loaded-property object keys and context-slot
    /// context keys), rebuilding them and combining node_infos entries whose keys
    /// collide afterwards. Used at loop headers to normalize the cached backedge
    /// KNA before merging it into the forward KNA.
    pub unsafe fn unwrap_identities_and_phis_in_keys(this: *mut Self) {
        let mut unwrap = UnwrapIdentitiesAndPhisInKeysClosure { _empty: 0 };
        // node_infos is keyed by value node.
        // TODO(victorgomes): merge_for_loop no longer reads backedge node_infos.
        // Remove this in a follow-up along with an invariant check (e.g. drop
        // node_infos and available_expressions from the saved backedge KNA and
        // DCHECK it in merge_for_loop).
        KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::remap_keys_with_combine(
            &raw mut (*this).node_infos,
            &raw mut unwrap,
            |dst: *mut NodeInfo, src: *const NodeInfo| {
                // A phi and its single input normalize to the same node; both entries
                // then describe the same value, so combine their facts.
                NodeInfo::combine_same_value_from(dst, src);
            },
        );
        // Values are left as-is (the merge already unwraps identities on value
        // comparison, and available_expressions is not remapped at all).
        // kRemapValues=
        Self::remap_property_and_context_nodes_no_remap_values(this, &raw mut unwrap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwrapIdentitiesAndPhisInKeysClosure {
    pub _empty: u8,
}

impl UnwrapIdentitiesAndPhisInKeysClosure {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode {
        if node.is_null() { std::ptr::null_mut::<ValueNode>() } else { ValueNode::unwrap_identities_and_phis(node) }
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnwrapIdentitiesAndPhisInKeysClosure as Call: call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode = Self::call);

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    /// Rewrites references to replaced loop-header phis (keys and cached values)
    /// in a peeled loop's saved backedge KNA before the old phis are overwritten
    /// with identities to the peel-exit-merge phis.
    pub unsafe fn remap_loop_header_phis(this: *mut Self, replacements: *const ZoneAbslFlatHashMapPhi) {
        if RawHashSetPhiFlatHashMapPolicy::empty(&raw const (*replacements).base.base.base) {
            return;
        }
        let mut remap = RemapLoopHeaderPhisClosure { replacements };
        // merge_for_loop only reads the property and context maps from the saved
        // backedge KNA (not node_infos or available_expressions).
        // kRemapValues=
        Self::remap_property_and_context_nodes_remap_values(this, &raw mut remap);
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemapLoopHeaderPhisClosure {
    pub replacements: *const ZoneAbslFlatHashMapPhi,
}

#[cfg(feature = "v8")]
impl RemapLoopHeaderPhisClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode {
        if node.is_null() {
            return std::ptr::null_mut::<ValueNode>();
        }
        let unwrapped = ValueNode::unwrap_identities_and_phis(node);
        let phi = NodeBase::try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*unwrapped).base.base);
        if !phi.is_null() {
            let it = RawHashSetPhiFlatHashMapPolicy::find::<
                *mut Phi,
                map_slot_type<*mut Phi, *mut Phi>,
                FlatHashMapPolicyBase,
            >(&raw const (*(*this).replacements).base.base.base, &raw const phi);
            if ne_const_iterator::<RawHashSetIteratorPhiFlatHashMapPolicyPhi>(
                &raw const it,
                &RawHashSetPhiFlatHashMapPolicy::end::<map_slot_type<*mut Phi, *mut Phi>>(
                    &raw const (*(*this).replacements).base.base.base,
                ),
            ) {
                return (*raw_hash_set_const_iterator::<RawHashSetIteratorPhiFlatHashMapPolicyPhi>::arrow::<
                    *mut Phi,
                    *mut Phi,
                >(&raw const it))
                .second as *mut ValueNode;
            }
        }
        node
    }
}

#[cfg(feature = "v8")]
rt::forward!(RemapLoopHeaderPhisClosure as Call: call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode = Self::call);

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    /// Removes entries from a saved backedge KNA that reference any node matching
    /// `should_remove_node` (directly or along `Unwrap()` chains).
    pub unsafe fn remove_backedge_nodes_if(
        this: *mut Self,
        mut should_remove_node: FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool>,
    ) {
        let mut is_wrapper = KnownNodeAspectsRemoveBackedgeNodesIfClosure_5 { _empty: 0 };
        let mut should_remove_slow = KnownNodeAspectsRemoveBackedgeNodesIfClosure_7 {
            should_remove_node: &raw mut should_remove_node,
            is_wrapper: &raw mut is_wrapper,
        };
        let mut should_remove = KnownNodeAspectsRemoveBackedgeNodesIfClosure {
            is_wrapper: &raw mut is_wrapper,
            should_remove_slow: &raw mut should_remove_slow,
            should_remove_node: &raw mut should_remove_node,
        };
        let erase_loaded_properties = {
            let should_remove = &raw mut should_remove;
            move |map: *mut KnaMapPropertyKey| {
                KnaMapPropertyKey::erase_if::<KnownNodeAspectsRemoveBackedgeNodesIfClosure_3>(
                    map,
                    &mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_3 { should_remove },
                );
            }
        };
        erase_loaded_properties(&raw mut (*this).loaded_properties);
        erase_loaded_properties(&raw mut (*this).loaded_constant_properties);
        KnaMapValueNode::erase_if(
            &raw mut (*this).loaded_tagged_keyed_properties,
            &mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_6 { should_remove: &raw mut should_remove },
        );
        let should_remove = &raw mut should_remove;
        let erase_context_slots = move |map: *mut KnaMap<TupleValueNode, *mut ValueNode, 8, 9>| {
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::erase_if_remove_backedge_nodes_if_closure(
                map,
                &mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_2 { should_remove },
            );
        };
        erase_context_slots(&raw mut (*this).loaded_context_constants);
        erase_context_slots(&raw mut (*this).loaded_context_slots);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_5 {
    pub _empty: u8,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_5 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> bool {
        if NodeBase::is_conversion(&raw const (*node).base.base)
            || NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(&raw const (*node).base.base)
            || NodeBase::is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>(&raw const (*node).base.base)
        {
            return true;
        }
        if NodeBase::is::<{ NodeBase::OPCODE_OF_PHI as u16 }>(&raw const (*node).base.base)
            && NodeBase::input_count(&raw const (*node).base.base) == 1
        {
            let phi = NodeBase::cast_mut::<Phi>(&raw mut (*node).base.base);
            return !Phi::is_exception_phi(phi)
                && !(Phi::is_loop_phi(phi)
                    && MergePointInterpreterFrameState::is_resumable_loop(Phi::merge_state_mut(phi)));
        }
        false
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_7 {
    pub should_remove_node: *mut FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool>,
    pub is_wrapper: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_5,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut node: *mut ValueNode) -> bool {
        while !node.is_null() {
            if (*(*this).should_remove_node).call_2(node) {
                return true;
            }
            if KnownNodeAspectsRemoveBackedgeNodesIfClosure_5::call((*this).is_wrapper, node) {
                node = NodeBase::input_node_mut(&raw mut (*node).base.base, 0);
            } else {
                return false;
            }
        }
        false
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure {
    pub is_wrapper: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_5,
    pub should_remove_slow: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_7,
    pub should_remove_node: *mut FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool>,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsRemoveBackedgeNodesIfClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> bool {
        if node.is_null() {
            return false;
        }
        if KnownNodeAspectsRemoveBackedgeNodesIfClosure_5::call((*this).is_wrapper, node) {
            return KnownNodeAspectsRemoveBackedgeNodesIfClosure_7::call((*this).should_remove_slow, node);
        }
        (*(*this).should_remove_node).call_2(node)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_3 {
    pub should_remove: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: PropertyKey,
        objects: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    ) -> bool {
        KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::erase_if_2::<KnownNodeAspectsRemoveBackedgeNodesIfClosure_4>(
            objects,
            &mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_4 { should_remove: (*this).should_remove },
        );
        KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::empty(objects)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_4 {
    pub should_remove: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool {
        KnownNodeAspectsRemoveBackedgeNodesIfClosure::call((*this).should_remove, obj)
            || KnownNodeAspectsRemoveBackedgeNodesIfClosure::call((*this).should_remove, val)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_6 {
    pub should_remove: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_6 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: *const pair<*mut ValueNode, *mut ValueNode>,
        val: *mut ValueNode,
    ) -> bool {
        KnownNodeAspectsRemoveBackedgeNodesIfClosure::call((*this).should_remove, (*key).first)
            || KnownNodeAspectsRemoveBackedgeNodesIfClosure::call((*this).should_remove, (*key).second)
            || KnownNodeAspectsRemoveBackedgeNodesIfClosure::call((*this).should_remove, val)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_2 {
    pub should_remove: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const TupleValueNode, val: *mut ValueNode) -> bool {
        KnownNodeAspectsRemoveBackedgeNodesIfClosure::call((*this).should_remove, *get_copy_value_node_0(key))
            || KnownNodeAspectsRemoveBackedgeNodesIfClosure::call((*this).should_remove, val)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsRemoveBackedgeNodesIfClosure_3 as CallWithK<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>: call(this: *const Self, p1: PropertyKey, objects: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsRemoveBackedgeNodesIfClosure_4 as CallWithObj: call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool = Self::call);

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    pub unsafe fn update_may_have_aliasing_contexts(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        local_isolate: *mut LocalIsolate,
        mut context: *mut ValueNode,
    ) {
        if matches!((*this).may_have_aliasing_contexts, ContextSlotLoadsAlias::Always) {
            return;
        }
        let on = NodeBase::opcode(&raw const (*context).base.base);
        match on {
            Opcode::LoadContextSlotNoCells | Opcode::InitialValue => 'switch: {
                if on == Opcode::LoadContextSlotNoCells {
                    loop {
                        let load_prev_ctxt =
                            NodeBase::cast_mut::<LoadContextSlotNoCells>(&raw mut (*context).base.base);
                        context = NodeBase::input_mut(&raw mut (*load_prev_ctxt).base.base, 0).node();
                        if !NodeBase::is::<{ NodeBase::OPCODE_OF_LOAD_CONTEXT_SLOT_NO_CELLS as u16 }>(
                            &raw const (*context).base.base,
                        ) {
                            break;
                        }
                    }
                    // Walking PREVIOUS_INDEX loads is only non-aliasing if rooted at the
                    // incoming context InitialValue, since any other root (such as an
                    // allocated context or a HeapConstant) can have its parent context
                    // represented directly by a distinct ValueNode in the graph.
                    if !NodeBase::is::<{ NodeBase::OPCODE_OF_INITIAL_VALUE as u16 }>(&raw const (*context).base.base) {
                        (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
                        break 'switch;
                    }
                }
                // In OSR, local registers also start as InitialValues and may hold outer
                // contexts saved by push_context, which can alias PREVIOUS_INDEX loads
                // from the incoming context.
                if InitialValue::source(NodeBase::cast_mut::<InitialValue>(&raw mut (*context).base.base))
                    .eq(Register::current_context())
                {
                    (*this).may_have_aliasing_contexts = Self::context_slot_loads_alias_merge(
                        (*this).may_have_aliasing_contexts,
                        ContextSlotLoadsAlias::OnlyLoadsRelativeToCurrentContext,
                    );
                } else {
                    (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
                }
            }
            Opcode::HeapConstant => {
                (*this).may_have_aliasing_contexts = Self::context_slot_loads_alias_merge(
                    (*this).may_have_aliasing_contexts,
                    ContextSlotLoadsAlias::OnlyLoadsRelativeToConstant,
                );
            }
            Opcode::CreateFunctionContext | Opcode::InlinedAllocation => {
                // These can be precisely tracked.
            }
            Opcode::LoadTaggedField => {
                // Currently, the only way to leak a context via load tagged field is with
                // JSFunction or JSGeneratorObject.
                (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
            }
            Opcode::CallRuntime => {
                (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
            }
            Opcode::GeneratorRestoreRegister => {
                (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
            }
            Opcode::Phi => {
                (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
            }
            _ => {
                // This DCHECK only shows which kind of nodes can be a context, even if
                // this DCHECK fails, it is always safe to set aliasing context mode to
                // Always.
                (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
            }
        }
    }

    pub unsafe fn clear_unstable_node_aspects_for_store_map(
        this: *mut Self,
        node: *mut StoreMap,
        is_tracing_enabled: bool,
    ) {
        if !StoreMap::is_transitioning(node) {
            return;
        }
        if Self::mark_single_map_as_stale(this, StoreMap::value_input_mut(node).node(), is_tracing_enabled) {
            return;
        }
        // TODO(olivf): Only invalidate nodes with the same type.
        Self::on_side_effect(this);
        if V8_FLAGS.trace_maglev_kna.to_bool() && is_tracing_enabled {
            ostream::shl(
                print_str(
                    print_str(print_str(cout.p(), *RED.p()), c"[KNA] StoreMap: Invalidate all unstable maps".as_ptr()),
                    *RESET.p(),
                ),
                Some(endl),
            );
        }
    }

    pub unsafe fn clear_unstable_node_aspects_for_migration(
        this: *mut Self,
        object: *mut ValueNode,
        is_tracing_enabled: bool,
    ) {
        if Self::mark_single_map_as_stale(this, object, is_tracing_enabled) {
            return;
        }
        // TODO(olivf): Only invalidate nodes with the same type.
        Self::on_side_effect(this);
        if V8_FLAGS.trace_maglev_kna.to_bool() && is_tracing_enabled {
            ostream::shl(
                print_str(
                    print_str(print_str(cout.p(), *RED.p()), c"[KNA] StoreMap: Invalidate all unstable maps".as_ptr()),
                    *RESET.p(),
                ),
                Some(endl),
            );
        }
    }

    pub unsafe fn clear_unstable_node_aspects_for_elements_transition(
        this: *mut Self,
        transition_sources: *const ZoneVector<MapRef>,
        is_tracing_enabled: bool,
    ) {
        // The transition only fires on objects whose current map is one of the
        // sources, so only facts about nodes that may hold such an object can go
        // stale; everything else survives.
        let mut maybe_aliases =
            KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure { transition_sources };
        if Self::mark_maps_stale_if_any_clear_unstable_node_aspects_for_elements_transition_closure(
            this,
            &raw const maybe_aliases,
        ) {
            if V8_FLAGS.trace_maglev_kna.to_bool() && is_tracing_enabled {
                ostream::shl(
                    print_str(
                        print_str(
                            print_str(cout.p(), *RED.p()),
                            c"[KNA] ElementsTransition: Invalidate source-map aliases".as_ptr(),
                        ),
                        *RESET.p(),
                    ),
                    Some(endl),
                );
            }
        }
        // A transitioning object's elements store may be reallocated; drop cached
        // elements for any node that may alias a source-mapped object (including
        // nodes whose map is unknown or already stale).
        let const_it = KnaMapPropertyKey::find(&raw const (*this).loaded_properties, &PropertyKey::elements());
        if KnaMapConstIteratorValueNodeKnaMap::eq(
            &raw const const_it,
            &KnaMapPropertyKey::end(&raw const (*this).loaded_properties),
        ) || KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::empty(
            &raw const (*KnaMapConstIteratorValueNodeKnaMap::arrow(&raw const const_it)).second,
        ) {
            return;
        }
        let it = KnaMapPropertyKey::find_mut(&raw mut (*this).loaded_properties, &PropertyKey::elements());
        let dropped_any = KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::erase_if_clear_unstable_node_aspects_for_elements_transition_closure(&raw mut (*it.arrow()).second, &mut KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2 { this_: this, maybe_aliases: &raw mut maybe_aliases }) > 0;
        if dropped_any && (V8_FLAGS.trace_maglev_kna.to_bool() && is_tracing_enabled) {
            ostream::shl(
                print_str(
                    print_str(
                        print_str(cout.p(), *RED.p()),
                        c"[KNA] ElementsTransition: Drop aliased [Elements]".as_ptr(),
                    ),
                    *RESET.p(),
                ),
                Some(endl),
            );
        }
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure {
    pub transition_sources: *const ZoneVector<MapRef>,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        for source in rt::values(
            ZoneVector::<MapRef>::begin((*this).transition_sources),
            ZoneVector::<MapRef>::end((*this).transition_sources),
        ) {
            if ObjectRef::equals(&raw const source.base.base, map.base.base) {
                return true;
            }
        }
        false
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2 {
    pub this_: *mut KnownNodeAspects,
    pub maybe_aliases: *mut KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, p2: *const *mut ValueNode) -> bool {
        let info = KnownNodeAspects::try_get_info_with_fresh_maps((*this).this_, obj);
        if info.is_null() {
            return true;
        }
        let maps = NodeInfo::possible_maps(info);
        any_of::<ZoneCompactSetConstIterator, KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure>(
            ZoneCompactSet::<MapRef>::begin(maps),
            ZoneCompactSet::<MapRef>::end(maps),
            *(*this).maybe_aliases,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure as CallWithSeed<MapRef, bool, 0, 0>: call(this: *const Self, map: MapRef) -> bool = Self::call);

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    /// Returns the node info for `object` if its possible maps are known and not
    /// stale, otherwise nullptr. Cached [Elements] facts survive an elements-kind
    /// transition only for such objects: stale or unknown maps mean the object
    /// may alias a transition source, whose elements store can be reallocated.
    pub unsafe fn try_get_info_with_fresh_maps(this: *const Self, object: *mut ValueNode) -> *const NodeInfo {
        let info = Self::try_get_info_for(this, object);
        if info.is_null() || !NodeInfo::possible_maps_are_known(info) || NodeInfo::maps_are_stale(info) {
            return std::ptr::null::<NodeInfo>();
        }
        info
    }

    pub unsafe fn clear_unstable_node_aspects(this: *mut Self, is_tracing_enabled: bool) {
        if V8_FLAGS.trace_maglev_kna.to_bool() {
            ostream::shl(
                print_str(
                    print_str(print_str(cout.p(), *RED.p()), c"[KNA] Invalidate: all unstable aspects".as_ptr()),
                    *RESET.p(),
                ),
                Some(endl),
            );
        }
        Self::on_side_effect(this);
        // Side-effects can change object contents, so we have to clear
        // our known loaded properties -- however, constant properties are known
        // to not change (and we added a dependency on this), so we don't have to
        // clear those.
        KnaMapPropertyKey::clear(&raw mut (*this).loaded_properties);
        KnaMapValueNode::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::clear(&raw mut (*this).loaded_context_slots);
        (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Never;
    }

    /// Loop headers can safely clone the node types, since those won't be
    /// invalidated in the loop body, and similarly stable maps will have
    /// dependencies installed. Unstable maps however might be invalidated by
    /// calls, and we don't know about these until it's too late.
    pub unsafe fn clone_for_loop_header(
        this: *const Self,
        mut optimistic: bool,
        mut loop_effects: *mut LoopEffects,
    ) -> unique_ptr<Self, KnownNodeAspectsDeleter> {
        KNAPool::make_bool((*this).pool, this, &raw mut optimistic, &raw mut loop_effects)
    }

    /// Copy constructor for clone_for_loop_header.
    pub unsafe fn construct_with_other(
        this: *mut Self,
        other: *const Self,
        optimistic_initial_state: bool,
        loop_effects: *mut LoopEffects,
    ) {
        (*this).pool = (*other).pool;
        (*this).loaded_constant_properties =
            KnaMapPropertyKey::new_copy(&raw const (*other).loaded_constant_properties);
        (*this).loaded_properties = KnaMapPropertyKey::new(&raw mut (*(*this).pool).loaded_property_pool);
        (*this).loaded_tagged_keyed_properties = KnaMapValueNode::new(&raw mut (*(*this).pool).tagged_keyed_pool);
        (*this).loaded_context_constants =
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::new_copy(&raw const (*other).loaded_context_constants);
        (*this).loaded_context_slots =
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::new(&raw mut (*(*this).pool).context_slots_pool);
        (*this).available_expressions =
            KnaMap::<u32, AvailableExpression, 8, 9>::new(&raw mut (*(*this).pool).available_expressions_pool);
        (*this).side_effects_require_invalidation = false;
        (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Never;
        (*this).effect_epoch = (*other).effect_epoch;
        (*this).node_infos = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::new(&raw mut (*(*this).pool).node_infos_pool);
        (*this).virtual_objects = (*other).virtual_objects;
        if !(*other).side_effects_require_invalidation {
            KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::assign(
                &raw mut (*this).node_infos,
                &raw const (*other).node_infos,
            );
        } else if optimistic_initial_state
            && !(*loop_effects).unstable_aspects_cleared
            && !(*loop_effects).elements_kind_transitioned
        {
            KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::assign(
                &raw mut (*this).node_infos,
                &raw const (*other).node_infos,
            );
            (*this).side_effects_require_invalidation = (*other).side_effects_require_invalidation;
        } else {
            {
                let mut t = rt::room!(KnownNodeAspectsClosure);
                rt::temp!(t_2, KnaMap<*mut ValueNode, NodeInfo, 8, 9>);
                KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::construct(t_2.p(), &raw const (*other).node_infos, {
                    t = KnownNodeAspectsClosure { _empty: 0 };
                    &raw mut t
                });
                KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::assign_move(&raw mut (*this).node_infos, t_2.live());
            }
        }
        // LINT.IfChange(clone_for_loop_header)
        if optimistic_initial_state && !(*loop_effects).unstable_aspects_cleared {
            // IMPORTANT: Whatever we clone here needs to be checked for consistency
            // in when we try to terminate the loop in `is_compatible_with_loop_header`.
            if SetValueNodeZoneAllocator::empty(&raw const (*loop_effects).objects_written.base)
                && SetPropertyKey::empty(&raw const (*loop_effects).keys_cleared.base)
                && !(*loop_effects).elements_kind_transitioned
            {
                KnaMapPropertyKey::assign(&raw mut (*this).loaded_properties, &raw const (*other).loaded_properties);
            } else {
                let mut filter =
                    LoopInvariantPropertyFilter::new(loop_effects, &raw const (*loop_effects).objects_written, this);
                KnaMapPropertyKey::assign(&raw mut (*this).loaded_properties, &raw const (*other).loaded_properties);
                KnaMapPropertyKey::erase_if::<KnownNodeAspectsClosure_2>(
                    &raw mut (*this).loaded_properties,
                    &mut KnownNodeAspectsClosure_2 { filter: &raw mut filter },
                );
            }
            if SetValueNodeTuple::empty(&raw const (*loop_effects).context_slot_written.base) {
                KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::assign(
                    &raw mut (*this).loaded_context_slots,
                    &raw const (*other).loaded_context_slots,
                );
            } else {
                let mut slot_written =
                    IgnoreListCursor::<TupleValueNode>::new(&raw const (*loop_effects).context_slot_written);
                let mut begin =
                    KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::begin(&raw const (*other).loaded_context_slots);
                let end = KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::end(&raw const (*other).loaded_context_slots);
                while KnaMapConstIteratorValueNodeTuple::ne(&raw const begin, &raw const end) {
                    'next: {
                        let mut loaded = *KnaMapConstIteratorValueNodeTuple::deref(&raw const begin);
                        if loaded.second.is_null() {
                            break 'next;
                        }
                        loaded.second = ValueNode::unwrap_identities_mut(loaded.second);
                        if !IgnoreListCursor::<TupleValueNode>::contains(&raw mut slot_written, &raw const loaded.first)
                        {
                            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::emplace::<()>(
                                &raw mut (*this).loaded_context_slots,
                                &raw const loaded,
                            );
                        }
                    }
                    KnaMapConstIteratorValueNodeTuple::inc(&raw mut begin);
                }
            }
            if !KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::empty(&raw const (*this).loaded_context_slots) {
                if (*loop_effects).may_have_aliasing_contexts {
                    (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
                } else {
                    (*this).may_have_aliasing_contexts = Self::may_have_aliasing_contexts(other);
                }
            }
        }
        // LINT.ThenChange(:is_compatible_with_loop_header)

        // To account for the back-jump we must not allow effects to be reshuffled
        // across loop headers.
        // TODO(olivf): Only do this if the loop contains write effects.
        Self::increment_effect_epoch(this);
        let mut begin = KnaMap::<u32, AvailableExpression, 8, 9>::begin(&raw const (*other).available_expressions);
        let end = KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*other).available_expressions);
        while KnaMapConstIteratorAvailableExpression::ne(&raw const begin, &raw const end) {
            let e = KnaMapConstIteratorAvailableExpression::deref(&raw const begin);
            if (*e).second.effect_epoch >= (*this).effect_epoch {
                KnaMap::<u32, AvailableExpression, 8, 9>::emplace::<tuple_1<*const AvailableExpression>>(
                    &raw mut (*this).available_expressions,
                    e,
                );
            }
            KnaMapConstIteratorAvailableExpression::inc(&raw mut begin);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClosure {
    pub _empty: u8,
}

impl KnownNodeAspectsClosure {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ValueNode, info: *mut NodeInfo) { NodeInfo::on_side_effect(info); }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClosure_2 {
    pub filter: *mut LoopInvariantPropertyFilter,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        props_for_key: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>,
    ) -> bool {
        if !LoopInvariantPropertyFilter::start_key((*this).filter, key) {
            return true;
        }
        KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::erase_if_2::<KnownNodeAspectsClosure_3>(
            props_for_key,
            &mut KnownNodeAspectsClosure_3 { filter: (*this).filter },
        );
        false
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClosure_3 {
    pub filter: *mut LoopInvariantPropertyFilter,
}

#[cfg(feature = "v8")]
impl KnownNodeAspectsClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool {
        !LoopInvariantPropertyFilter::object_invariant((*this).filter, obj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsClosure_2 as CallWithK<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>: call(this: *const Self, key: PropertyKey, props_for_key: *mut KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(KnownNodeAspectsClosure_3 as CallWithObj: call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool = Self::call);

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    /// If is_compatible_with_loop_header(other) returns true, it means that
    /// Merge(other) would not remove any information from `this`.
    /// LINT.IfChange(is_compatible_with_loop_header)
    pub unsafe fn is_compatible_with_loop_header(this: *const Self, loop_header: *const Self) -> bool {
        // Analysis state can change with loads.
        if !KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::empty(&raw const (*loop_header).loaded_context_slots)
            && !matches!(Self::may_have_aliasing_contexts(loop_header), ContextSlotLoadsAlias::Always)
            && Self::may_have_aliasing_contexts(loop_header) != Self::may_have_aliasing_contexts(this)
            && !matches!(Self::may_have_aliasing_contexts(this), ContextSlotLoadsAlias::Never)
        {
            if V8_FLAGS.trace_maglev_loop_speeling.to_bool() {
                print_str(
                    cout.p(),
                    c"KNA after loop has incompatible loop_header.may_have_aliasing_contexts\n".as_ptr(),
                );
            }
            return false;
        }
        let had_effects = (*this).effect_epoch != (*loop_header).effect_epoch;
        if !had_effects {
            if !aspect_includes::<*mut ValueNode, NodeInfo, *const NodeInfo, Option<unsafe fn(*const NodeInfo) -> bool>>(
                &raw const (*loop_header).node_infos,
                &raw const (*this).node_infos,
                Some(node_info_type_is),
                Some(node_info_is_empty),
            ) {
                if V8_FLAGS.trace_maglev_loop_speeling.to_bool() {
                    print_str(cout.p(), c"KNA after effectless loop has incompatible node_infos\n".as_ptr());
                }
                return false;
            }
            // In debug builds we do a full comparison to ensure that without an effect
            // epoch change all unstable properties still hold.

            return true;
        }
        if !aspect_includes::<*mut ValueNode, NodeInfo, *const NodeInfo, Option<unsafe fn(*const NodeInfo) -> bool>>(
            &raw const (*loop_header).node_infos,
            &raw const (*this).node_infos,
            Some(loop_header_compatible_with_back_edge),
            Some(node_info_is_empty),
        ) {
            if V8_FLAGS.trace_maglev_loop_speeling.to_bool() {
                print_str(cout.p(), c"KNA after loop has incompatible node_infos\n".as_ptr());
            }
            // When `!had_effects`, loop_header_compatible_with_back_edge only runs as
            // debug-mode verification of effect_epoch maintenance. However, there are
            // semantic differences between the epoch and NodeInfo, which means that the
            // two can occasionally disagree and *both are correct*.
            //
            // * The maps in NodeInfo are collected by lower tiers and reflect all
            // knowledge for a bytecode position.
            // * The epoch is maintained by maglev compilation; in particular, this
            // means that due to things like loop peeling and deopts, semantics may
            // differ from NodeInfo.
            //   * Loop peeling: the peeled iteration may generate specialized code and
            //   thus contain no side effects whereas the actual loop code does.
            //   * Deopts: Maglev may emit unconditional deopts, marking all successors
            //   of the deopts dead from the Maglev perspective while they are not
            //   actually dead in lower tiers. Side effects in such zombie blocks will
            //   not be considered in the epoch, but are considered in NodeInfo.
            //
            // That means the following check, which we originally had here, does not
            // hold in general wrt the expectation that `!had_effects ->
            // loop_header_compatible_with_back_edge`. It *is* possible for the latter to be
            // `false`, while the epoch says "no side effects occurred".
            //
            // Disable this check for now, BUT come back soon and find a better
            // solution.
            //
            // Note that when `had_effects == true`, loop_header_compatible_with_back_edge
            // is NOT just for verification. Instead, it detects when node_infos
            // indicate relevant side effects.
            //
            // TODO(jgruber,olivf): Investigate further what an appropriate check could
            // look like here.
            //
            // DCHECK(had_effects);
            return false;
        }
        if !maybe_empty_aspect_includes(
            &raw const (*loop_header).loaded_properties,
            &raw const (*this).loaded_properties,
            &IsCompatibleWithLoopHeaderClosure { _empty: 0 },
        ) {
            if V8_FLAGS.trace_maglev_loop_speeling.to_bool() {
                print_str(cout.p(), c"KNA after loop has incompatible loaded_properties\n".as_ptr());
            }
            return false;
        }
        if !maybe_null_aspect_includes(
            &raw const (*loop_header).loaded_context_slots,
            &raw const (*this).loaded_context_slots,
            Some(same_value),
        ) {
            if V8_FLAGS.trace_maglev_loop_speeling.to_bool() {
                print_str(cout.p(), c"KNA after loop has incompatible loaded_context_slots\n".as_ptr());
            }
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCompatibleWithLoopHeaderClosure {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
impl KnownNodeAspects {
    // LINT.ThenChange(:LoopInvariantFacts, :clone_for_loop_header)

    pub unsafe fn clear_aliased_context_slots_for(
        ret: *mut SmallZoneVector<TupleValueNode, 8>,
        this: *mut Self,
        graph: *mut Graph,
        context: *mut ValueNode,
        offset: i32,
        value: *mut ValueNode,
    ) {
        SmallZoneVector::<TupleValueNode, 8>::construct::<{ INLINE_SIZE_8 }>(ret, Graph::zone(graph));
        Self::update_may_have_aliasing_contexts(
            this,
            Graph::broker(graph),
            JSHeapBroker::local_isolate(Graph::broker(graph)),
            context,
        );
        if matches!(Self::may_have_aliasing_contexts(this), ContextSlotLoadsAlias::Always) {
            KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::mutate_values_value_node(
                &raw mut (*this).loaded_context_slots,
                move |key: *const TupleValueNode, cached_val: *mut *mut ValueNode| {
                    let cached_offset = *get_value_node::<i32, 1>(key);
                    let cached_context = *get_value_node::<*mut ValueNode, 0>(key);
                    if cached_offset == offset
                        && cached_context != context
                        && *cached_val != value
                        && Graph::context_may_alias(graph, cached_context, OptionalScopeInfoRef::new())
                    {
                        if V8_FLAGS.trace_maglev_kna.to_bool() {
                            ostream::shl(
                                print_str(
                                    print_print_node(
                                        print_str(
                                            ostream::shl_i32(
                                                print_str(
                                                    print_print_node_label(
                                                        print_str(
                                                            print_str(cout.p(), *RED.p()),
                                                            c"[KNA] Clear context slot: ".as_ptr(),
                                                        ),
                                                        &PrintNodeLabel::new(&raw const (*cached_context).base.base),
                                                    ),
                                                    c"[".as_ptr(),
                                                ),
                                                offset,
                                            ),
                                            c"] alias ".as_ptr(),
                                        ),
                                        &PrintNode::new(&raw const (*value).base.base, false, false),
                                    ),
                                    *RESET.p(),
                                ),
                                Some(endl),
                            );
                        }
                        *cached_val = std::ptr::null_mut::<ValueNode>();
                        SmallVectorZoneAllocator::<TupleValueNode, 8>::push_back(
                            ret as *mut SmallVectorZoneAllocator<TupleValueNode, 8>,
                            *key,
                        );
                    }
                },
            );
        }
    }

    pub unsafe fn set_context_cached_value(
        this: *mut Self,
        context: *mut ValueNode,
        offset: i32,
        mut value: *mut ValueNode,
        assigned: MaybeAssignedFlag,
    ) -> bool {
        value = ValueNode::unwrap_identities_mut(value);
        if matches!(assigned, MaybeAssignedFlag::NotAssigned) {
            let root_const = NodeBase::try_cast_mut::<RootConstant, { NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>(
                &raw mut (*value).base.base,
            );
            if !root_const.is_null() {
                if matches!(RootConstant::index(root_const), RootIndex::TdzHoleValue) {
                    KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::erase(
                        &raw mut (*this).loaded_context_constants,
                        &TupleValueNode::new(context, offset),
                    );
                    return false;
                }
            }
        }
        let target_map: *mut KnaMap<TupleValueNode, *mut ValueNode, 8, 9> =
            if matches!(assigned, MaybeAssignedFlag::MaybeAssigned) {
                &raw mut (*this).loaded_context_slots
            } else {
                &raw mut (*this).loaded_context_constants
            };
        let pair { first: it, second: inserted } = KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::insert(
            target_map,
            &pair::<TupleValueNode, *mut ValueNode>::with_t1(TupleValueNode::new(context, offset), value),
        );
        if !inserted {
            (*it.arrow()).second = value;
            return false;
        }
        true
    }

    pub unsafe fn record_context_slot_store(
        ret: *mut ContextStoreResult,
        this: *mut Self,
        graph: *mut Graph,
        context: *mut ValueNode,
        offset: i32,
        value: *mut ValueNode,
        assigned: MaybeAssignedFlag,
    ) {
        rt::local!(SmallZoneVector<TupleValueNode, 8>, aliased_slots = Self::clear_aliased_context_slots_for(this, graph, context, offset, value));
        let inserted_or_updated = Self::set_context_cached_value(this, context, offset, value, assigned);
        if !inserted_or_updated {
            (*ret).type_ = ContextStoreResultType::None;
            SmallZoneVector::<TupleValueNode, 8>::construct_move::<{ INLINE_SIZE_8 }>(
                &raw mut (*ret).aliased_slots,
                aliased_slots,
            );
            return;
        }
        (*ret).type_ = ContextStoreResultType::SetNewValue;
        SmallZoneVector::<TupleValueNode, 8>::construct_move::<{ INLINE_SIZE_8 }>(
            &raw mut (*ret).aliased_slots,
            aliased_slots,
        );
    }

    pub unsafe fn mark_single_map_as_stale(this: *mut Self, node: *mut ValueNode, is_tracing_enabled: bool) -> bool {
        let node_info = Self::try_get_info_for(this, node);
        if !node_info.is_null() {
            if NodeInfo::possible_maps_are_known(node_info)
                && !NodeInfo::maps_are_stale(node_info)
                && (*NodeInfo::possible_maps(node_info)).size() == 1
            {
                let old_map = (*NodeInfo::possible_maps(node_info)).at(0);
                let maybe_aliases = {
                    let old_map = &raw const old_map;
                    move |map: MapRef| ObjectRef::equals(&raw const map.base.base, (*old_map).base.base)
                };
                // Mark aliasing maps as stale.
                if Self::mark_maps_stale_if_any_closure(this, maybe_aliases) {
                    if V8_FLAGS.trace_maglev_kna.to_bool() && is_tracing_enabled {
                        ostream::shl(
                            print_str(
                                print_brief(
                                    print_str(
                                        print_str(cout.p(), *RED.p()),
                                        c"[KNA]: MarkSingleMapAsStale: Invalidate alias ".as_ptr(),
                                    ),
                                    &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                                        MapRef::object(&raw const old_map).deref().base.base,
                                    ),
                                ),
                                *RESET.p(),
                            ),
                            Some(endl),
                        );
                    }
                }
                return true;
            }
        }
        false
    }

    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        print_str(
            print_str(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            ostream::shl_bool(
                                print_str(
                                    ostream::shl_u32(
                                        print_str(
                                            print_str(print_str(os, *BOLD.p()), *CYAN.p()),
                                            c"=== KnownNodeAspects (epoch: ".as_ptr(),
                                        ),
                                        (*this).effect_epoch,
                                    ),
                                    c", side_effects_require_invalidation: ".as_ptr(),
                                ),
                                (*this).side_effects_require_invalidation,
                            ),
                            c", aliasing_contexts: ".as_ptr(),
                        ),
                        (*this).may_have_aliasing_contexts as i32,
                    ),
                    c") ===".as_ptr(),
                ),
                *RESET.p(),
            ),
            c"\n".as_ptr(),
        );
        if !KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::empty(&raw const (*this).node_infos) {
            print_str(
                print_str(print_str(print_str(os, *BOLD.p()), c"Node Infos:".as_ptr()), *RESET.p()),
                c"\n".as_ptr(),
            );
            let mut begin = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::begin(&raw const (*this).node_infos);
            let end = KnaMap::<*mut ValueNode, NodeInfo, 8, 9>::end(&raw const (*this).node_infos);
            while KnaMapConstIteratorNodeInfo::ne(&raw const begin, &raw const end) {
                let parts = KnaMapConstIteratorNodeInfo::deref(&raw const begin);
                let node = &raw const (*parts).first;
                let info = &raw const (*parts).second;
                print_str(
                    print_node_type(
                        print_str(
                            print_str(
                                print_str(
                                    print_print_node_label(
                                        print_str(print_str(os, c"  - ".as_ptr()), *GREEN.p()),
                                        &PrintNodeLabel::new(&raw const (**node).base.base),
                                    ),
                                    *RESET.p(),
                                ),
                                c": type=".as_ptr(),
                            ),
                            *YELLOW.p(),
                        ),
                        &NodeInfo::type_(info),
                    ),
                    *RESET.p(),
                );
                if NodeInfo::possible_maps_are_known(info) {
                    print_str(os, c", maps=".as_ptr());
                    print_possible_maps(os, NodeInfo::possible_maps(info));
                    if NodeInfo::maps_are_stale(info) {
                        print_str(
                            print_str(print_str(print_str(os, c" ".as_ptr()), *RED.p()), c"[stale]".as_ptr()),
                            *RESET.p(),
                        );
                    }
                }
                if NodeInfo::any_map_is_unstable(info) {
                    print_str(
                        print_str(print_str(print_str(os, c" ".as_ptr()), *RED.p()), c"[unstable]".as_ptr()),
                        *RESET.p(),
                    );
                }
                if !AlternativeNodes::has_none(NodeInfo::alternative(info)) {
                    print_str(os, c", alternatives={".as_ptr());
                    let mut first_alt = true;
                    let first_alt = &raw mut first_alt;
                    let print_alt = move |name: *const i8, alt_node: *mut ValueNode| {
                        if !alt_node.is_null() {
                            if !*first_alt {
                                print_str(os, c", ".as_ptr());
                            }
                            *first_alt = false;
                            print_str(
                                print_print_node_label(
                                    print_str(print_str(print_str(os, name), c": ".as_ptr()), *GREEN.p()),
                                    &PrintNodeLabel::new(&raw const (*alt_node).base.base),
                                ),
                                *RESET.p(),
                            );
                        }
                    };
                    print_alt(c"tagged".as_ptr(), AlternativeNodes::tagged(NodeInfo::alternative(info)));
                    print_alt(c"int32".as_ptr(), AlternativeNodes::int32(NodeInfo::alternative(info)));
                    print_alt(
                        c"truncated_int32_to_number".as_ptr(),
                        AlternativeNodes::truncated_int32_to_number(NodeInfo::alternative(info)),
                    );
                    print_alt(c"float64".as_ptr(), AlternativeNodes::float64(NodeInfo::alternative(info)));
                    print_alt(c"holey_float64".as_ptr(), AlternativeNodes::holey_float64(NodeInfo::alternative(info)));
                    print_alt(c"checked_value".as_ptr(), AlternativeNodes::checked_value(NodeInfo::alternative(info)));
                    print_str(os, c"}".as_ptr());
                }
                print_str(os, c"\n".as_ptr());
                KnaMapConstIteratorNodeInfo::inc(&raw mut begin);
            }
        }
        let print_properties = move |label: *const i8, properties: *const KnaMapPropertyKey| {
            if KnaMapPropertyKey::empty(properties) {
                return;
            }
            print_str(
                print_str(print_str(print_str(print_str(os, *BOLD.p()), label), c":".as_ptr()), *RESET.p()),
                c"\n".as_ptr(),
            );
            let mut begin = KnaMapPropertyKey::begin(properties);
            let end = KnaMapPropertyKey::end(properties);
            while KnaMapConstIteratorValueNodeKnaMap::ne(&raw const begin, &raw const end) {
                let parts = KnaMapConstIteratorValueNodeKnaMap::deref(&raw const begin);
                let key = &raw const (*parts).first;
                let map = &raw const (*parts).second;
                print_str(
                    print_str(
                        print_property_key(print_str(print_str(os, c"  - ".as_ptr()), *YELLOW.p()), *key),
                        *RESET.p(),
                    ),
                    c": { ".as_ptr(),
                );
                let mut is_first = true;
                let mut begin_2 = KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::begin(map);
                let end_2 = KnaMap::<*mut ValueNode, *mut ValueNode, 8, 9>::end(map);
                while KnaMapConstIteratorValueNode::ne(&raw const begin_2, &raw const end_2) {
                    let parts_2 = KnaMapConstIteratorValueNode::deref(&raw const begin_2);
                    let object = &raw const (*parts_2).first;
                    let value = &raw const (*parts_2).second;
                    if !is_first {
                        print_str(os, c", ".as_ptr());
                    }
                    is_first = false;
                    print_str(
                        print_print_node_label(
                            print_str(
                                print_str(
                                    print_str(
                                        print_print_node_label(
                                            print_str(os, *GREEN.p()),
                                            &PrintNodeLabel::new(&raw const (**object).base.base),
                                        ),
                                        *RESET.p(),
                                    ),
                                    c" => ".as_ptr(),
                                ),
                                *GREEN.p(),
                            ),
                            &PrintNodeLabel::new(&raw const (**value).base.base),
                        ),
                        *RESET.p(),
                    );
                    KnaMapConstIteratorValueNode::inc(&raw mut begin_2);
                }
                print_str(os, c" }\n".as_ptr());
                KnaMapConstIteratorValueNodeKnaMap::inc(&raw mut begin);
            }
        };
        print_properties(c"Loaded Constant Properties".as_ptr(), &raw const (*this).loaded_constant_properties);
        print_properties(c"Loaded Properties".as_ptr(), &raw const (*this).loaded_properties);
        let print_context_slots =
            move |label: *const i8, slots: *const KnaMap<TupleValueNode, *mut ValueNode, 8, 9>| {
                if KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::empty(slots) {
                    return;
                }
                print_str(
                    print_str(print_str(print_str(print_str(os, *BOLD.p()), label), c":".as_ptr()), *RESET.p()),
                    c"\n".as_ptr(),
                );
                let mut begin = KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::begin(slots);
                let end = KnaMap::<TupleValueNode, *mut ValueNode, 8, 9>::end(slots);
                while KnaMapConstIteratorValueNodeTuple::ne(&raw const begin, &raw const end) {
                    'next: {
                        let parts = KnaMapConstIteratorValueNodeTuple::deref(&raw const begin);
                        let key = &raw const (*parts).first;
                        let object = &raw const (*parts).second;
                        if (*object).is_null() {
                            break 'next;
                        }
                        print_str(
                            print_str(
                                print_print_node_label(
                                    print_str(
                                        print_str(
                                            ostream::shl_i32(
                                                print_str(
                                                    print_str(
                                                        print_print_node_label(
                                                            print_str(print_str(os, c"  - ".as_ptr()), *GREEN.p()),
                                                            &PrintNodeLabel::new(
                                                                &raw const (**get_value_node::<*mut ValueNode, 0>(key))
                                                                    .base
                                                                    .base,
                                                            ),
                                                        ),
                                                        *RESET.p(),
                                                    ),
                                                    c"@".as_ptr(),
                                                ),
                                                *get_value_node::<i32, 1>(key),
                                            ),
                                            c" => ".as_ptr(),
                                        ),
                                        *GREEN.p(),
                                    ),
                                    &PrintNodeLabel::new(&raw const (**object).base.base),
                                ),
                                *RESET.p(),
                            ),
                            c"\n".as_ptr(),
                        );
                    }
                    KnaMapConstIteratorValueNodeTuple::inc(&raw mut begin);
                }
            };
        print_context_slots(c"Loaded Context Constants".as_ptr(), &raw const (*this).loaded_context_constants);
        print_context_slots(c"Loaded Context Slots".as_ptr(), &raw const (*this).loaded_context_slots);
        if !KnaMap::<u32, AvailableExpression, 8, 9>::empty(&raw const (*this).available_expressions) {
            print_str(
                print_str(print_str(print_str(os, *BOLD.p()), c"Available Expressions:".as_ptr()), *RESET.p()),
                c"\n".as_ptr(),
            );
            let mut begin = KnaMap::<u32, AvailableExpression, 8, 9>::begin(&raw const (*this).available_expressions);
            let end = KnaMap::<u32, AvailableExpression, 8, 9>::end(&raw const (*this).available_expressions);
            while KnaMapConstIteratorAvailableExpression::ne(&raw const begin, &raw const end) {
                let parts = KnaMapConstIteratorAvailableExpression::deref(&raw const begin);
                let hash = &raw const (*parts).first;
                let expr = &raw const (*parts).second;
                print_str(
                    ostream::shl_u32(
                        print_str(
                            print_str(
                                print_print_node_label(
                                    print_str(
                                        print_str(
                                            print_str(
                                                ostream::shl_2(
                                                    ostream::shl_u32(
                                                        ostream::shl_2(
                                                            print_str(
                                                                print_str(print_str(os, c"  - ".as_ptr()), *YELLOW.p()),
                                                                c"0x".as_ptr(),
                                                            ),
                                                            Some(hex),
                                                        ),
                                                        *hash,
                                                    ),
                                                    Some(dec),
                                                ),
                                                *RESET.p(),
                                            ),
                                            c": ".as_ptr(),
                                        ),
                                        *GREEN.p(),
                                    ),
                                    &PrintNodeLabel::new((*expr).node),
                                ),
                                *RESET.p(),
                            ),
                            c" (epoch: ".as_ptr(),
                        ),
                        (*expr).effect_epoch,
                    ),
                    c")\n".as_ptr(),
                );
                KnaMapConstIteratorAvailableExpression::inc(&raw mut begin);
            }
        }
        if !(*this).virtual_objects.is_empty() {
            print_str(
                print_str(print_str(print_str(os, *BOLD.p()), c"Virtual Objects:".as_ptr()), *RESET.p()),
                c"\n".as_ptr(),
            );
            VirtualObjectList::print(&raw const (*this).virtual_objects, os, c"  ".as_ptr());
        }
    }
}

#[cfg(feature = "v8")]
pub unsafe fn print_known_node_aspects(os: *mut ostream, aspects: *const KnownNodeAspects) -> *mut ostream {
    KnownNodeAspects::print(aspects, os);
    os
}

#[cfg(feature = "v8")]
rt::forward!(*mut ostream as PrintOpcode<*const KnownNodeAspects>: print_opcode(os: Self, aspects: *const KnownNodeAspects) -> Self = print_known_node_aspects);
