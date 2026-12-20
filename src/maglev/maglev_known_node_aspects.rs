// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-known-node-aspects.cc, src/maglev/maglev-known-node-aspects.h

use crate::builtin_definitions::builtin;
use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::experimental::redline::commands::minimize_command;
use crate::imports::cout;
use crate::lib::tuple;
use crate::lib::algorithm::{any_of_const_iterator, any_of_ptr};
use crate::lib::array::{Array0_2, array};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::functional::{LessVoid, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{dec, hex};
use crate::lib::memory::unique_ptr;
use crate::lib::optional::{
    OptionalMoveBaseLoopInvariantPropertyFilter, OptionalMoveBaseValueNodePtrTupleIgnoreListCursor,
    OptionalStorageBaseLoopInvariantPropertyFilter, OptionalStorageBaseValueNodePtrTupleIgnoreListCursor, optional_2,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::set::{SetPropertyKey, SetValueNodePtrTupleZoneAllocator, SetValueNodePtrZoneAllocator, set};
use crate::lib::tree::{
    TreeConstIteratorPropertyKey, TreeConstIteratorValueNodePtr, TreeConstIteratorValueNodePtrTuple,
    TreeNodeI32ValueNode, __tree_2, __tree_const_iterator, __tree_node, ne_tree_const_iterator,
};
use crate::lib::tuple::{
    Eq, Eq_2, ForwardAsTuple, ForwardAsTuple_2, ForwardAsTuple_3, ForwardAsTuple_4, TupleCompareEqual,
    TupleCompareEqual_2, TupleImpl1_2, TupleInstanceTypeCheckType_2, TupleNodeType,
    TupleWeakHomomorphicFixedArrayRefCheckType, TupleWeakHomomorphicFixedArrayRefMove, eq_tuple, forward_as_tuple_10,
    forward_as_tuple_2, forward_as_tuple_7, get_t_0_tuple_2, get_t_1_tuple_2, get_value_node, tuple_2, tuple_5,
    tuple_9,
};
use crate::lib::utility::{PairKnaMapIterator_4, PairValueNodePtrTuple, __lazy_synth_three_way_comparator, make_pair, pair};
use crate::opaque::UpdateTypeOnContradictionTag;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::functional::function_ref::FunctionRef_2;
use crate::src::base::logging::{check, check_3, check_not_null, unreachable};
use crate::src::base::small_vector::{Begin, Construct_2, End, SmallVector, SmallVectorValueNodePtrTupleZoneAllocator};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::Builtin;
use crate::src::common::globals::{ExternalArrayType, HeapObjectReferenceType, MaybeAssignedFlag};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::heap_refs::{MapRef, NameRef, ObjectRef, OptionalRef, ScopeInfoRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::algorithm::{find_const_iterator, find_map_ref};
use crate::src::copies::lib::array::eq;
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::lib::tuple::{cmp_value_node, eq_i32};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::{maglev_graph_builder, maglev_kna_map};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::{GetDeoptFrameForEagerDeopt, IsTracing, MarkPossibleSideEffect};
use crate::src::maglev::maglev_graph_labeller::{PrintNode, PrintNodeLabel, print_print_node, print_print_node_label};
use crate::src::maglev::maglev_interpreter_frame_state::{LoopEffects, MergePointInterpreterFrameState};
use crate::src::maglev::maglev_ir::{
    CallBuiltin, CheckHomomorphicMap, CheckInstanceType, CheckType, CheckedSmiUntag, EnsureWritableFastElements,
    Float64ToSilencedFloat64, Float64ToTagged, GetContinuationPreservedEmbedderData, HoleyFloat64ToTagged,
    InitialValue, Int32ToNumber, IntPtrToNumber, IsArrayLength, LoadContextSlotNoCells, LoadFixedArrayElement,
    LoadTaggedField, MaybeGrowFastElements, NewConsString, Node, NodeBase, Opcode, Options, Options_2, Phi,
    PropertyKey, ReceiverInput, RootConstant, StoreMap, TransitionSources, Uint32ToNumber, UnsafeSmiTagFloat64,
    UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag,
    UseRepresentation, ValueNode, VirtualObjectList, print_property_key,
};
use crate::src::maglev::maglev_kna_map::{
    Call_10, DefaultMergeFunc, DestructivelyMergeWith, Includes, KnaMap, KnaMapAvailableExpression,
    KnaMapConstIteratorAvailableExpression, KnaMapConstIteratorNodeInfo, KnaMapConstIteratorValueNodePtrKnaMap,
    KnaMapConstIteratorValueNodePtrValueNodePtr, KnaMapConstIteratorValueNodePtrValueNodePtrPair,
    KnaMapConstIteratorValueNodePtrValueNodePtrTuple, KnaMapIterator, KnaMapIteratorValueNodePtrTuple, KnaMapNodeInfo,
    KnaMapPoolAvailableExpression, KnaMapPoolNodeInfo, KnaMapPoolValueNodePtrKnaMap,
    KnaMapPoolValueNodePtrValueNodePtr, KnaMapPoolValueNodePtrValueNodePtrPair,
    KnaMapPoolValueNodePtrValueNodePtrTuple, KnaMapValueNodePtrKnaMap, KnaMapValueNodePtrValueNodePtr,
    KnaMapValueNodePtrValueNodePtrPair, KnaMapValueNodePtrValueNodePtrTuple, NeverKeepLhsOnly,
};
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIsVariant, empty_node_type, intersect_type, is_empty_node_type, is_instance_of_node_type,
    node_type, node_type_can_be, node_type_is, node_type_is_smi, node_type_may_be_null_or_undefined, print_node_type,
    static_type_for_map, union_type,
};
use crate::src::maglev::maglev_reducer::{
    AddNewNodeNoInputConversion, AttachExtraInfoAndAddToGraph, EmitUnconditionalDeopt, GetFloat64ForToNumber,
    GetHoleyFloat64ForToNumber, GetInt32, GetInt32ElementIndexClosure, MaglevReducer,
    MaglevReducerEagerDeoptFrameScope, MaglevReducerLazyDeoptFrameScope,
};
use crate::src::objects::objects::{Brief, print_brief};
use crate::src::objects::property_details::PropertyConstness;
use crate::src::roots::roots::RootIndex;
use crate::src::zone::zone_compact_set;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::src::zone::zone_containers::{SmallZoneVectorValueNodePtrTuple, ZoneAbslFlatHashMapPhiPtr, ZoneSet, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetConstIteratorPhiPtrFlatHashMapPolicyPhi, RawHashSetPhiPtrPairZoneAllocatorPhi, ne_const_iterator,
};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnsureTypeResult {
    AlreadyHadType,
    TypeUpdated,
    Contradiction,
}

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlternativeNodes {
    /// TODO(leszeks): At least one of these is redundant for every node,
    /// consider a more compressed form or even linked list.
    pub store: array<*mut ValueNode, 6>,
}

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

impl AlternativeNodes {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        array::<*mut ValueNode, 6>::fill(&raw mut (*this).store, &std::ptr::null_mut::<ValueNode>());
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
        if (*array::<*mut ValueNode, 6>::index_const(
            &raw const (*this).store,
            AlternativeNodesKind::CheckedValue as usize,
        ))
        .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities(*array::<*mut ValueNode, 6>::index_const(
            &raw const (*this).store,
            AlternativeNodesKind::CheckedValue as usize,
        ))
    }

    #[inline]
    pub unsafe fn float64(this: *const Self) -> *mut ValueNode {
        if (*array::<*mut ValueNode, 6>::index_const(&raw const (*this).store, AlternativeNodesKind::Float64 as usize))
            .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities(*array::<*mut ValueNode, 6>::index_const(
            &raw const (*this).store,
            AlternativeNodesKind::Float64 as usize,
        ))
    }

    #[inline]
    pub unsafe fn get_or_set_int32<T: Copy, U: Copy>(
        this: *mut Self,
        create: GetInt32ElementIndexClosure<T, U>,
    ) -> *mut ValueNode
    where
        T: maglev_graph_builder::KnownNodeAspects
            + GetDeoptFrameForEagerDeopt
            + IsTracing
            + MarkPossibleSideEffect<CheckedSmiUntag>,
        MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
            EmitUnconditionalDeopt
                + AddNewNodeNoInputConversion<UnsafeSmiUntag>
                + AddNewNodeNoInputConversion<UnsafeSmiTagInt32>
                + AttachExtraInfoAndAddToGraph<Int32ToNumber>
                + AddNewNodeNoInputConversion<UnsafeSmiTagUint32>
                + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
                + AddNewNodeNoInputConversion<UnsafeSmiTagFloat64>
                + AttachExtraInfoAndAddToGraph<Float64ToTagged>
                + AddNewNodeNoInputConversion<UnsafeSmiTagHoleyFloat64>
                + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
                + AddNewNodeNoInputConversion<UnsafeSmiTagIntPtr>
                + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
                + GetInt32
                + GetFloat64ForToNumber
                + GetHoleyFloat64ForToNumber,
    {
        let existing_alt = Self::int32(this);
        if !existing_alt.is_null() {
            return existing_alt;
        }
        let new_alt = GetInt32ElementIndexClosure::<T, U>::call(&raw const create);
        if !new_alt.is_null() {
            return Self::set_int32(this, new_alt);
        }
        std::ptr::null_mut::<ValueNode>()
    }

    #[inline]
    pub unsafe fn holey_float64(this: *const Self) -> *mut ValueNode {
        if (*array::<*mut ValueNode, 6>::index_const(
            &raw const (*this).store,
            AlternativeNodesKind::HoleyFloat64 as usize,
        ))
        .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities(*array::<*mut ValueNode, 6>::index_const(
            &raw const (*this).store,
            AlternativeNodesKind::HoleyFloat64 as usize,
        ))
    }

    #[inline]
    pub unsafe fn int32(this: *const Self) -> *mut ValueNode {
        if (*array::<*mut ValueNode, 6>::index_const(&raw const (*this).store, AlternativeNodesKind::Int32 as usize))
            .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities(*array::<*mut ValueNode, 6>::index_const(
            &raw const (*this).store,
            AlternativeNodesKind::Int32 as usize,
        ))
    }

    #[inline]
    pub unsafe fn set_checked_value(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::d_check_alternative_overwrite(AlternativeNodesKind::CheckedValue, Self::checked_value(this), val);
        let p = array::<*mut ValueNode, 6>::index(&raw mut (*this).store, AlternativeNodesKind::CheckedValue as usize);
        *p = val;
        *p
    }

    #[inline]
    pub unsafe fn set_float64(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::d_check_alternative_overwrite(AlternativeNodesKind::Float64, Self::float64(this), val);
        let p = array::<*mut ValueNode, 6>::index(&raw mut (*this).store, AlternativeNodesKind::Float64 as usize);
        *p = val;
        *p
    }

    #[inline]
    pub unsafe fn set_holey_float64(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::d_check_alternative_overwrite(AlternativeNodesKind::HoleyFloat64, Self::holey_float64(this), val);
        let p = array::<*mut ValueNode, 6>::index(&raw mut (*this).store, AlternativeNodesKind::HoleyFloat64 as usize);
        *p = val;
        *p
    }

    #[inline]
    pub unsafe fn set_int32(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::d_check_alternative_overwrite(AlternativeNodesKind::Int32, Self::int32(this), val);
        let p = array::<*mut ValueNode, 6>::index(&raw mut (*this).store, AlternativeNodesKind::Int32 as usize);
        *p = val;
        *p
    }

    #[inline]
    pub unsafe fn set_tagged(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::d_check_alternative_overwrite(AlternativeNodesKind::Tagged, Self::tagged(this), val);
        let p = array::<*mut ValueNode, 6>::index(&raw mut (*this).store, AlternativeNodesKind::Tagged as usize);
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
        let p = array::<*mut ValueNode, 6>::index(
            &raw mut (*this).store,
            AlternativeNodesKind::TruncatedInt32ToNumber as usize,
        );
        *p = val;
        *p
    }

    #[inline]
    pub unsafe fn tagged(this: *const Self) -> *mut ValueNode {
        if (*array::<*mut ValueNode, 6>::index_const(&raw const (*this).store, AlternativeNodesKind::Tagged as usize))
            .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities(*array::<*mut ValueNode, 6>::index_const(
            &raw const (*this).store,
            AlternativeNodesKind::Tagged as usize,
        ))
    }

    #[inline]
    pub unsafe fn truncated_int32_to_number(this: *const Self) -> *mut ValueNode {
        if (*array::<*mut ValueNode, 6>::index_const(
            &raw const (*this).store,
            AlternativeNodesKind::TruncatedInt32ToNumber as usize,
        ))
        .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities(*array::<*mut ValueNode, 6>::index_const(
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
    pub unsafe fn has_none(this: *const Self) -> bool {
        rt::local!(t = Self::construct());
        eq(&raw const (*this).store, &raw const (*t).store)
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, p1: *const Self) -> bool {
        eq(&raw const (*this).store, &raw const (*p1).store)
    }

    #[inline]
    pub unsafe fn merge_with(this: *mut Self, other: *const Self) {
        for i in 0..AlternativeNodesKind::NumberOfAlternatives as usize {
            if !(*array::<*mut ValueNode, 6>::index(&raw mut (*this).store, i)).is_null()
                && *array::<*mut ValueNode, 6>::index(&raw mut (*this).store, i)
                    != *array::<*mut ValueNode, 6>::index_const(&raw const (*other).store, i)
            {
                *array::<*mut ValueNode, 6>::index(&raw mut (*this).store, i) = std::ptr::null_mut::<ValueNode>();
            }
        }
    }

    /// Fills in alternatives we don't have from `other`. Only valid when both
    /// alternative sets describe the same underlying value.
    #[inline]
    pub unsafe fn fill_missing_from(this: *mut Self, other: *const Self) {
        for i in 0..AlternativeNodesKind::NumberOfAlternatives as usize {
            if (*array::<*mut ValueNode, 6>::index(&raw mut (*this).store, i)).is_null() {
                *array::<*mut ValueNode, 6>::index(&raw mut (*this).store, i) =
                    *array::<*mut ValueNode, 6>::index_const(&raw const (*other).store, i);
            }
        }
    }
}

impl NodeInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).type_ = node_type::UNKNOWN;
        (*this).any_map_is_unstable = false;
        (*this).maps_are_stale = false;
        (*this).possible_maps_are_known = false;
        (*this).possible_maps = ZoneCompactSet::<MapRef>::new();
        AlternativeNodes::construct(&raw mut (*this).alternative);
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
    pub unsafe fn mark_maps_stale_if_any<Function: Copy>(this: *mut Self, condition: *const Function) -> bool
    where
        Function: minimize_command::Call<MapRef, bool, 0, (), 0>,
    {
        if !(*this).any_map_is_unstable {
            return false;
        }
        let mut begin = ZoneCompactSet::<MapRef>::begin(&raw const (*this).possible_maps);
        let end = ZoneCompactSet::<MapRef>::end(&raw const (*this).possible_maps);
        while begin.ne(end) {
            let map = begin.deref();
            if <Function as minimize_command::Call<MapRef, bool, 0, (), 0>>::call(condition, map) {
                (*this).maps_are_stale = true;
                return true;
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        false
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
        if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() {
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
    pub unsafe fn eq(this: *const Self, p1: *const Self) -> bool {
        (*this).type_ == (*p1).type_
            && ((*this).any_map_is_unstable == (*p1).any_map_is_unstable
                && ((*this).maps_are_stale == (*p1).maps_are_stale
                    && ((*this).possible_maps_are_known == (*p1).possible_maps_are_known
                        && (zone_compact_set::eq((*this).possible_maps, (*p1).possible_maps)
                            && AlternativeNodes::eq(&raw const (*this).alternative, &raw const (*p1).alternative)))))
    }
}

impl Construct_2 for NodeInfo {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { NodeInfo::construct(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects {
    pub pool: *mut KNAPool,
    /// Valid across side-effecting calls, as long as we install a dependency.
    pub loaded_constant_properties: KnaMapValueNodePtrKnaMap,
    /// Flushed after side-effecting calls.
    pub loaded_properties: KnaMapValueNodePtrKnaMap,
    pub loaded_tagged_keyed_properties: KnaMapValueNodePtrValueNodePtrPair,
    /// Unconditionally valid across side-effecting calls.
    pub loaded_context_constants: KnaMapValueNodePtrValueNodePtrTuple,
    /// Flushed after side-effecting calls.
    pub loaded_context_slots: KnaMapValueNodePtrValueNodePtrTuple,
    /// For CSE.
    pub available_expressions: KnaMapAvailableExpression,
    /// This is an optimization. We track whether any NodeInfos require work on
    /// side effects. If not, we don't even iterate over NodeInfos.
    pub side_effects_require_invalidation: bool,
    /// This field indicates if the current state of loaded_context_slots might
    /// contain contexts aliases. If that is the case, then we need to be more
    /// conservative about updating the state on stores.
    pub may_have_aliasing_contexts: ContextSlotLoadsAlias,
    pub effect_epoch: u32,
    pub node_infos: KnaMapNodeInfo,
    pub virtual_objects: VirtualObjectList,
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        KnaMapNodeInfo::destroy(&raw mut (*this).node_infos);
        KnaMapAvailableExpression::destroy(&raw mut (*this).available_expressions);
        KnaMapValueNodePtrValueNodePtrTuple::destroy(&raw mut (*this).loaded_context_slots);
        KnaMapValueNodePtrValueNodePtrTuple::destroy(&raw mut (*this).loaded_context_constants);
        KnaMapValueNodePtrValueNodePtrPair::destroy(&raw mut (*this).loaded_tagged_keyed_properties);
        KnaMapValueNodePtrKnaMap::destroy(&raw mut (*this).loaded_properties);
        KnaMapValueNodePtrKnaMap::destroy(&raw mut (*this).loaded_constant_properties);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableExpression {
    pub node: *mut NodeBase,
    pub effect_epoch: u32,
}

impl AvailableExpression {
    #[inline]
    pub unsafe fn eq(self, p1: Self) -> bool { self.node == p1.node && self.effect_epoch == p1.effect_epoch }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextStoreResult {
    pub type_: ContextStoreResultType,
    pub aliased_slots: SmallZoneVectorValueNodePtrTuple,
}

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KNAPool {
    pub zone: *mut Zone,
    pub free_kna: *mut FreeKna,
    pub node_infos_pool: KnaMapPoolNodeInfo,
    pub property_object_pool: KnaMapPoolValueNodePtrValueNodePtr,
    pub loaded_property_pool: KnaMapPoolValueNodePtrKnaMap,
    pub tagged_keyed_pool: KnaMapPoolValueNodePtrValueNodePtrPair,
    pub context_slots_pool: KnaMapPoolValueNodePtrValueNodePtrTuple,
    pub available_expressions_pool: KnaMapPoolAvailableExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeKna {
    pub next: *mut FreeKna,
}

impl KNAPool {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).zone = zone;
        (*this).free_kna = std::ptr::null_mut::<FreeKna>();
        (*this).node_infos_pool = KnaMapPoolNodeInfo::new(zone);
        (*this).property_object_pool = KnaMapPoolValueNodePtrValueNodePtr::new(zone);
        (*this).loaded_property_pool = KnaMapPoolValueNodePtrKnaMap::new(zone);
        (*this).tagged_keyed_pool = KnaMapPoolValueNodePtrValueNodePtrPair::new(zone);
        (*this).context_slots_pool = KnaMapPoolValueNodePtrValueNodePtrTuple::new(zone);
        (*this).available_expressions_pool = KnaMapPoolAvailableExpression::new(zone);
    }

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

    #[inline]
    pub unsafe fn free(this: *mut Self, kna: *mut KnownNodeAspects) {
        const { assert!(size_of::<KnownNodeAspects>() >= size_of::<FreeKna>()) };
        const { assert!(align_of::<KnownNodeAspects>() >= align_of::<FreeKna>()) };
        const { assert!(align_of::<KnownNodeAspects>() <= 8) };
        (*this).free_kna = rt::new_at(kna as *mut FreeKna, FreeKna { next: (*this).free_kna });
    }
}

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
        KnaMapNodeInfo::mutate_values::<OnSideEffectClosure>(
            &raw mut (*this).node_infos,
            &mut OnSideEffectClosure { _empty: 0 },
        );
        (*this).side_effects_require_invalidation = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnSideEffectClosure {
    pub _empty: u8,
}

impl OnSideEffectClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ValueNode, info: *mut NodeInfo) { NodeInfo::on_side_effect(info); }
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn mark_maps_stale_if_any<Function: Copy>(this: *mut Self, condition: *const Function) -> bool
    where
        Function: minimize_command::Call<MapRef, bool, 0, (), 0>,
    {
        if !(*this).side_effects_require_invalidation {
            return false;
        }
        let mut any_stale = false;
        KnaMapNodeInfo::mutate_values::<MarkMapsStaleIfAnyClosure<Function>>(
            &raw mut (*this).node_infos,
            &mut MarkMapsStaleIfAnyClosure::<Function> { any_stale: &raw mut any_stale, condition },
        );
        any_stale
    }

    #[inline]
    pub unsafe fn find_expression_u32_4<NodeT: Copy, const N: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut Array0_2<*mut ValueNode>,
    ) -> *mut NodeT {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<N>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_5, tuple_5, 0, tuple_5, tuple_5>(NodeBase::options(candidate), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(Array0_2::<*mut ValueNode>::begin(inputs).__i, Array0_2::<*mut ValueNode>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression<const N: usize, NodeT: Copy, const M: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, N>,
    ) -> *mut NodeT {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<M>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_5, tuple_5, 0, tuple_5, tuple_5>(NodeBase::options(candidate), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, N>::begin(inputs).__i, array::<*mut ValueNode, N>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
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
        args_4: U,
    ) -> *mut NodeT
    where
        *const tuple_2<V, W>: Eq<*const tuple_2<T, U>>,
        NodeT: Options<tuple_2<V, W>>,
        T: ForwardAsTuple_2<U, Args0, Args1>,
    {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<M>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if <*const tuple_2<V, W> as Eq<*const tuple_2<T, U>>>::eq(
                &<NodeT as Options<tuple_2<V, W>>>::options(candidate as *const NodeT),
                &<T as ForwardAsTuple_2<U, Args0, Args1>>::forward_as_tuple(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, N>::begin(inputs).__i, array::<*mut ValueNode, N>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_u32<T: Copy, NodeT: Copy, const N: u16, U: Copy, Args0: Copy>(
        this: *mut Self,
        hash: u32,
        inputs: *mut Array0_2<*mut ValueNode>,
        args: T,
    ) -> *mut NodeT
    where
        *const tuple::tuple<U>: Eq<*const tuple::tuple<T>>,
        NodeT: Options<tuple::tuple<U>>,
        T: ForwardAsTuple<Args0>,
    {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<N>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if <*const tuple::tuple<U> as Eq<*const tuple::tuple<T>>>::eq(
                &<NodeT as Options<tuple::tuple<U>>>::options(candidate as *const NodeT),
                &<T as ForwardAsTuple<Args0>>::forward_as_tuple(args),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(Array0_2::<*mut ValueNode>::begin(inputs).__i, Array0_2::<*mut ValueNode>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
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
        Args0: Copy,
    >(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, N>,
        args: T,
    ) -> *mut NodeT
    where
        *const tuple::tuple<U>: Eq<*const tuple::tuple<T>>,
        NodeT: Options<tuple::tuple<U>>,
        T: ForwardAsTuple<Args0>,
    {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<M>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(Opcode::opcode(K))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if <*const tuple::tuple<U> as Eq<*const tuple::tuple<T>>>::eq(
                &<NodeT as Options<tuple::tuple<U>>>::options(candidate as *const NodeT),
                &<T as ForwardAsTuple<Args0>>::forward_as_tuple(args),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, N>::begin(inputs).__i, array::<*mut ValueNode, N>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_u32_3<const N: usize, T: Copy, NodeT: Copy, const M: u16, U: Copy, Args0: Copy>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, N>,
        args: T,
    ) -> *mut NodeT
    where
        *const tuple::tuple<U>: Eq<*const tuple::tuple<T>>,
        NodeT: Options<tuple::tuple<U>>,
        T: ForwardAsTuple<Args0>,
    {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<M>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if <*const tuple::tuple<U> as Eq<*const tuple::tuple<T>>>::eq(
                &<NodeT as Options<tuple::tuple<U>>>::options(candidate as *const NodeT),
                &<T as ForwardAsTuple<Args0>>::forward_as_tuple(args),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, N>::begin(inputs).__i, array::<*mut ValueNode, N>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_u32_5<const N: usize, NodeT: Copy, const M: u16, const K: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, N>,
    ) -> *mut NodeT {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<M>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(Opcode::opcode(K))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_5, tuple_5, 0, tuple_5, tuple_5>(NodeBase::options(candidate), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, N>::begin(inputs).__i, array::<*mut ValueNode, N>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn find_expression_check_instance_type<T: Copy, Args1: Copy, Args0: Copy>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 1>,
        args: T,
        args_4: Args1,
        args_5: Args1,
    ) -> *mut CheckInstanceType
    where
        *const TupleInstanceTypeCheckType_2: Eq_2<T, Args1>,
        T: ForwardAsTuple_4<Args1, Args1, Args0, Args1, Args1>,
    {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<CheckInstanceType>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<CheckInstanceType>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_CHECK_INSTANCE_TYPE as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if <*const TupleInstanceTypeCheckType_2 as Eq_2<T, Args1>>::eq(
                &CheckInstanceType::options(candidate as *const CheckInstanceType),
                &<T as ForwardAsTuple_4<Args1, Args1, Args0, Args1, Args1>>::forward_as_tuple(args, args_4, args_5),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, 1>::begin(inputs).__i, array::<*mut ValueNode, 1>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<CheckInstanceType>()
    }

    #[inline]
    pub unsafe fn find_expression_initial_value<Args0: Copy, Args1: Copy>(
        this: *mut Self,
        hash: u32,
        inputs: *mut Array0_2<*mut ValueNode>,
        args: *mut Register,
        args_4: *mut NodeType,
    ) -> *mut InitialValue
    where
        *mut Register: ForwardAsTuple_2<*mut NodeType, Args0, Args1>,
    {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<InitialValue>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<InitialValue>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_INITIAL_VALUE as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<
                *const tuple_2<Register, NodeType>,
                *const tuple_2<*mut Register, *mut u32>,
                2,
                tuple_2<Register, NodeType>,
                tuple_2<*mut Register, *mut u32>,
            >(
                &InitialValue::options(candidate as *const InitialValue),
                &<*mut Register as ForwardAsTuple_2<*mut NodeType, Args0, Args1>>::forward_as_tuple(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(Array0_2::<*mut ValueNode>::begin(inputs).__i, Array0_2::<*mut ValueNode>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
                    {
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<InitialValue>()
    }

    #[inline]
    pub unsafe fn find_expression_ref<T: Copy, U: Copy, NodeT: Copy, const N: u16, const M: u16, Args1: Copy>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 1>,
        args: *mut T,
        args_4: *mut U,
    ) -> *mut NodeT
    where
        *const tuple_2<T, U>:
            TupleCompareEqual<*const tuple_2<*mut T, *mut U>, 2, tuple_2<T, U>, tuple_2<*mut T, *mut U>>,
        NodeT: Options<tuple_2<T, U>>,
        *mut T: ForwardAsTuple_2<*mut U, *mut T, Args1>,
    {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<N>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(Opcode::opcode(M))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<
                *const tuple_2<T, U>,
                *const tuple_2<*mut T, *mut U>,
                2,
                tuple_2<T, U>,
                tuple_2<*mut T, *mut U>,
            >(
                &<NodeT as Options<tuple_2<T, U>>>::options(candidate as *const NodeT),
                &<*mut T as ForwardAsTuple_2<*mut U, *mut T, Args1>>::forward_as_tuple(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, 1>::begin(inputs).__i, array::<*mut ValueNode, 1>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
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
        NodeT: Options_2,
    {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::is::<N>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(Opcode::opcode(M))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_5, tuple_5, 0, tuple_5, tuple_5>(
                <NodeT as Options_2>::options(candidate as *const NodeT),
                forward_as_tuple_2(),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, 1>::begin(inputs).__i, array::<*mut ValueNode, 1>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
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
        NodeT: Options<tuple::tuple<u32>>,
    {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check = NodeBase::is::<N>(candidate)
            && NodeBase::input_count(candidate) as usize == array::<*mut ValueNode, 4>::size_2(inputs);
        let epoch_check = !Node::needs_epoch_check(Opcode::opcode(M))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if eq_tuple(
                &<NodeT as Options<tuple::tuple<u32>>>::options(candidate as *const NodeT),
                &forward_as_tuple_10::<*mut ExternalArrayType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, 4>::begin(inputs).__i, array::<*mut ValueNode, 4>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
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
        args_4: *mut NodeType,
        args_5: *mut PropertyConstness,
        args_6: *mut PropertyKey,
        args_7: *mut IsArrayLength,
        args_8: *mut OptionalRef<MapRef>,
    ) -> *mut LoadTaggedField
    where
        *const TupleNodeType: TupleCompareEqual_2<
                T,
                tuple_9<
                    *mut T,
                    *mut NodeType,
                    *mut PropertyConstness,
                    *mut PropertyKey,
                    *mut IsArrayLength,
                    *mut OptionalRef<MapRef>,
                    TupleImpl1_2<
                        *mut T,
                        *mut NodeType,
                        *mut PropertyConstness,
                        *mut PropertyKey,
                        *mut IsArrayLength,
                        *mut OptionalRef<MapRef>,
                    >,
                >,
            >,
        *mut T: ForwardAsTuple_3<
                NodeType,
                PropertyConstness,
                PropertyKey,
                IsArrayLength,
                OptionalRef<MapRef>,
                Args0,
                Args1,
                Args2,
                Args3,
                Args4,
                Args5,
            >,
    {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<LoadTaggedField>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<LoadTaggedField>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_LOAD_TAGGED_FIELD as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_TAGGED_FIELD)
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<
                *const TupleNodeType,
                *const tuple_9<
                    *mut T,
                    *mut NodeType,
                    *mut PropertyConstness,
                    *mut PropertyKey,
                    *mut IsArrayLength,
                    *mut OptionalRef<MapRef>,
                    TupleImpl1_2<
                        *mut T,
                        *mut NodeType,
                        *mut PropertyConstness,
                        *mut PropertyKey,
                        *mut IsArrayLength,
                        *mut OptionalRef<MapRef>,
                    >,
                >,
                6,
                TupleNodeType,
                tuple_9<
                    *mut T,
                    *mut NodeType,
                    *mut PropertyConstness,
                    *mut PropertyKey,
                    *mut IsArrayLength,
                    *mut OptionalRef<MapRef>,
                    TupleImpl1_2<
                        *mut T,
                        *mut NodeType,
                        *mut PropertyConstness,
                        *mut PropertyKey,
                        *mut IsArrayLength,
                        *mut OptionalRef<MapRef>,
                    >,
                >,
            >(
                &LoadTaggedField::options(candidate as *const LoadTaggedField),
                &<*mut T as ForwardAsTuple_3<
                    NodeType,
                    PropertyConstness,
                    PropertyKey,
                    IsArrayLength,
                    OptionalRef<MapRef>,
                    Args0,
                    Args1,
                    Args2,
                    Args3,
                    Args4,
                    Args5,
                >>::forward_as_tuple(args, args_4, args_5, args_6, args_7, args_8),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, 1>::begin(inputs).__i, array::<*mut ValueNode, 1>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<LoadTaggedField>()
    }

    #[inline]
    pub unsafe fn find_expression_u32_7<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 3>,
    ) -> *mut NodeT {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check = NodeBase::is::<N>(candidate)
            && NodeBase::input_count(candidate) as usize == array::<*mut ValueNode, 3>::size_2(inputs);
        let epoch_check = !Node::needs_epoch_check(Opcode::opcode(M))
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_5, tuple_5, 0, tuple_5, tuple_5>(NodeBase::options(candidate), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, 3>::begin(inputs).__i, array::<*mut ValueNode, 3>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn add_expression<NodeT: Copy, const N: u16>(this: *mut Self, hash: u32, node: *mut NodeT) {
        let epoch: u32 = if Node::needs_epoch_check(Opcode::opcode(N)) {
            (*this).effect_epoch
        } else {
            Self::EFFECT_EPOCH_FOR_PURE_INSTRUCTIONS
        };
        if epoch == Self::EFFECT_EPOCH_OVERFLOW {
            return;
        }
        KnaMapAvailableExpression::emplace_k::<AvailableExpression, AvailableExpression>(
            &raw mut (*this).available_expressions,
            &raw const hash,
            &mut AvailableExpression { node: node as *mut NodeBase, effect_epoch: epoch },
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
        KnaMapValueNodePtrValueNodePtrPair::clear(&raw mut (*this).loaded_tagged_keyed_properties);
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
        KnaMapValueNodePtrValueNodePtrPair::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        Self::clear_unstable_node_aspects_for_migration(
            this,
            <NodeT as ReceiverInput>::receiver_input(node).node(),
            is_tracing_enabled,
        );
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
        KnaMapValueNodePtrValueNodePtrPair::clear(&raw mut (*this).loaded_tagged_keyed_properties);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_5<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_6<NodeT: Copy>(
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkMapsStaleIfAnyClosure<Function> {
    pub any_stale: *mut bool,
    pub condition: *const Function,
}

impl<Function: Copy> MarkMapsStaleIfAnyClosure<Function> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ValueNode, info: *mut NodeInfo)
    where
        Function: minimize_command::Call<MapRef, bool, 0, (), 0>,
    {
        *(*this).any_stale |= NodeInfo::mark_maps_stale_if_any::<Function>(info, (*this).condition);
    }
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn clear_available_expressions(this: *mut Self) {
        KnaMapAvailableExpression::clear(&raw mut (*this).available_expressions);
    }

    /// Returned `NodeInfo*` pointers (from `try_get_info_for`,
    /// `try_get_mutable_info_for`, and `get_or_create_info_for`) point directly into
    /// `node_infos` storage and are invalidated by any subsequent insertion,
    /// erasure, merge, or `Clone()` on this `KnownNodeAspects` (including emitted
    /// IR nodes that trigger `MarkPossibleSideEffect`).
    #[inline]
    pub unsafe fn try_get_info_for(this: *const Self, node: *mut ValueNode) -> *const NodeInfo {
        let mut info_it = Self::find_info_const(this, node);
        if !Self::is_valid_const_iterator(this, &raw mut info_it) {
            return std::ptr::null::<NodeInfo>();
        }
        &raw const (*KnaMapConstIteratorNodeInfo::arrow(&raw const info_it)).second
    }

    #[inline]
    pub unsafe fn try_get_mutable_info_for(this: *mut Self, node: *mut ValueNode) -> *mut NodeInfo {
        let info_it = Self::find_info(this, node);
        if !Self::is_valid(this, info_it) {
            return std::ptr::null_mut::<NodeInfo>();
        }
        &raw mut (*info_it.arrow()).second
    }

    /// Slow linear lookup, for debug code only.
    #[inline]
    pub unsafe fn find_node(this: *const Self, info: *const NodeInfo) -> *mut ValueNode {
        let mut begin = KnaMapNodeInfo::begin(&raw const (*this).node_infos);
        let end = KnaMapNodeInfo::end(&raw const (*this).node_infos);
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
        let PairKnaMapIterator_4 { first: info_it, second: inserted } =
            KnaMapNodeInfo::try_emplace_value_node(&raw mut (*this).node_infos, &raw const node);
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
        let mut info_it = Self::find_info_const(this, node);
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
        Self::ensure_type_helper(
            this,
            broker,
            node,
            type_,
            old_type,
            StrongAlias::<UpdateTypeOnContradictionTag, bool>::from_move(true),
        )
    }

    #[inline]
    pub unsafe fn try_ensure_type(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        type_: NodeType,
        old_type: *mut NodeType,
    ) -> EnsureTypeResult {
        Self::ensure_type_helper(
            this,
            broker,
            node,
            type_,
            old_type,
            StrongAlias::<UpdateTypeOnContradictionTag, bool>::from_move(false),
        )
    }

    /// Side effects can require invalidation e.g. if unstable maps or node types
    /// (which are two different conceps) have been recorded.
    #[inline]
    pub unsafe fn mark_side_effects_require_invalidation(this: *mut Self) {
        (*this).side_effects_require_invalidation = true;
    }

    #[inline]
    pub unsafe fn virtual_objects(this: *mut Self) -> *mut VirtualObjectList { &raw mut (*this).virtual_objects }

    #[inline]
    pub unsafe fn virtual_objects_const(this: *const Self) -> *const VirtualObjectList {
        &raw const (*this).virtual_objects
    }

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
    ) -> *mut KnaMapValueNodePtrValueNodePtr {
        let properties: *mut KnaMapValueNodePtrKnaMap = if matches!(constness, PropertyConstness::Const) {
            &raw mut (*this).loaded_constant_properties
        } else {
            &raw mut (*this).loaded_properties
        };
        // Try to get loaded_properties[key] if it already exists, otherwise
        // construct loaded_properties[key] = PropertyObjectMap{pool}.
        &raw mut (*KnaMapValueNodePtrKnaMap::try_emplace::<
            *mut *mut KnaMapPoolValueNodePtrValueNodePtr,
            *mut KnaMapPoolValueNodePtrValueNodePtr,
        >(properties, &raw const key, &mut &raw mut (*(*this).pool).property_object_pool)
        .first
        .arrow())
        .second
    }

    #[inline]
    pub unsafe fn clear_loaded_properties_for_key(this: *mut Self, key: PropertyKey) -> bool {
        let it = KnaMapValueNodePtrKnaMap::find(&raw const (*this).loaded_properties, &raw const key);
        if KnaMapConstIteratorValueNodePtrKnaMap::ne(
            &raw const it,
            &KnaMapValueNodePtrKnaMap::end(&raw const (*this).loaded_properties),
        ) {
            if !KnaMapValueNodePtrValueNodePtr::empty(
                &raw const (*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const it)).second,
            ) {
                KnaMapValueNodePtrValueNodePtr::clear(
                    &raw mut (*KnaMapValueNodePtrKnaMap::find_mut(&raw mut (*this).loaded_properties, &raw const key)
                        .arrow())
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
        let it = KnaMapValueNodePtrValueNodePtrPair::find(
            &raw const (*this).loaded_tagged_keyed_properties,
            &pair::<*mut ValueNode, *mut ValueNode>::with_u1(
                ValueNode::unwrap_identities(elements),
                ValueNode::unwrap_identities(index),
            ),
        );
        if KnaMapConstIteratorValueNodePtrValueNodePtrPair::eq(
            &raw const it,
            &KnaMapValueNodePtrValueNodePtrPair::end(&raw const (*this).loaded_tagged_keyed_properties),
        ) {
            return std::ptr::null_mut::<LoadFixedArrayElement>();
        }
        NodeBase::try_cast::<LoadFixedArrayElement, { NodeBase::OPCODE_OF_LOAD_FIXED_ARRAY_ELEMENT as u16 }>(
            &raw mut (*ValueNode::unwrap_identities(
                (*KnaMapConstIteratorValueNodePtrValueNodePtrPair::arrow(&raw const it)).second,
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
            ValueNode::unwrap_identities(elements),
            ValueNode::unwrap_identities(index),
        );
        let it = KnaMapValueNodePtrValueNodePtrPair::find_mut(
            &raw mut (*this).loaded_tagged_keyed_properties,
            &raw const key,
        );
        if it.ne::<9>(&KnaMapValueNodePtrValueNodePtrPair::end(&raw const (*this).loaded_tagged_keyed_properties)) {
            (*it.arrow()).second = &raw mut (*load).base.base.base.base;
            return;
        }
        if KnaMapValueNodePtrValueNodePtrPair::size(&raw const (*this).loaded_tagged_keyed_properties)
            >= Self::MAX_TAGGED_KEYED_PROPERTIES
        {
            return;
        }
        KnaMapValueNodePtrValueNodePtrPair::emplace_k::<*mut LoadFixedArrayElement, *mut *mut LoadFixedArrayElement>(
            &raw mut (*this).loaded_tagged_keyed_properties,
            &raw const key,
            &raw mut load,
        );
    }

    #[inline]
    pub unsafe fn clear_tagged_keyed_properties(this: *mut Self) {
        KnaMapValueNodePtrValueNodePtrPair::clear(&raw mut (*this).loaded_tagged_keyed_properties);
    }

    #[inline]
    pub unsafe fn increment_effect_epoch(this: *mut Self) {
        if (*this).effect_epoch < Self::EFFECT_EPOCH_OVERFLOW {
            (*this).effect_epoch = (*this).effect_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn find_expression_check_homomorphic_map(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 1>,
        args: *mut NameRef,
        args_4: *mut WeakHomomorphicFixedArrayRef,
        args_5: *mut i32,
        args_6: *mut CheckType,
    ) -> *mut CheckHomomorphicMap {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<CheckHomomorphicMap>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<CheckHomomorphicMap>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_CHECK_HOMOMORPHIC_MAP as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_CHECK_HOMOMORPHIC_MAP)
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<
                *const TupleWeakHomomorphicFixedArrayRefCheckType,
                *const TupleWeakHomomorphicFixedArrayRefMove,
                4,
                TupleWeakHomomorphicFixedArrayRefCheckType,
                TupleWeakHomomorphicFixedArrayRefMove,
            >(
                &CheckHomomorphicMap::options(candidate as *const CheckHomomorphicMap),
                &forward_as_tuple_7::<*mut NameRef, *mut WeakHomomorphicFixedArrayRef, *mut i32, *mut CheckType>(
                    args, args_4, args_5, args_6,
                ),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, 1>::begin(inputs).__i, array::<*mut ValueNode, 1>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<CheckHomomorphicMap>()
    }

    #[inline]
    pub unsafe fn find_expression_float64_to_silenced_float64(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 1>,
    ) -> *mut Float64ToSilencedFloat64 {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<Float64ToSilencedFloat64>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<Float64ToSilencedFloat64>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_FLOAT64_TO_SILENCED_FLOAT64 as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_5, tuple_5, 0, tuple_5, tuple_5>(
                Float64ToSilencedFloat64::options(candidate as *const Float64ToSilencedFloat64),
                forward_as_tuple_2(),
            ) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, 1>::begin(inputs).__i, array::<*mut ValueNode, 1>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<Float64ToSilencedFloat64>()
    }

    #[inline]
    pub unsafe fn find_expression_get_continuation_preserved_embedder_data(
        this: *mut Self,
        hash: u32,
        inputs: *mut Array0_2<*mut ValueNode>,
    ) -> *mut GetContinuationPreservedEmbedderData {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<GetContinuationPreservedEmbedderData>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<GetContinuationPreservedEmbedderData>();
        }
        let sanity_check =
            NodeBase::is::<{ NodeBase::OPCODE_OF_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA as u16 }>(candidate)
                && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA)
            || (*this).effect_epoch
                <= (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_5, tuple_5, 0, tuple_5, tuple_5>(NodeBase::options(candidate), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(Array0_2::<*mut ValueNode>::begin(inputs).__i, Array0_2::<*mut ValueNode>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
        }
        std::ptr::null_mut::<GetContinuationPreservedEmbedderData>()
    }

    #[inline]
    pub unsafe fn find_expression_new_cons_string(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, 3>,
    ) -> *mut NewConsString {
        let it = KnaMapAvailableExpression::find(&raw const (*this).available_expressions, &raw const hash);
        if KnaMapConstIteratorAvailableExpression::eq(
            &raw const it,
            &KnaMapAvailableExpression::end(&raw const (*this).available_expressions),
        ) {
            return std::ptr::null_mut::<NewConsString>();
        }
        let candidate = (*KnaMapConstIteratorAvailableExpression::arrow(&raw const it)).second.node;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
            return std::ptr::null_mut::<NewConsString>();
        }
        let sanity_check = NodeBase::is::<{ NodeBase::OPCODE_OF_NEW_CONS_STRING as u16 }>(candidate)
            && NodeBase::input_count(candidate) as usize == array::<*mut ValueNode, 3>::size_2(inputs);
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<tuple_5, tuple_5, 0, tuple_5, tuple_5>(NodeBase::options(candidate), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in
                    rt::each(array::<*mut ValueNode, 3>::begin(inputs).__i, array::<*mut ValueNode, 3>::end(inputs).__i)
                {
                    if ValueNode::unwrap_identities(*inp)
                        != ValueNode::unwrap_identities(NodeBase::input(candidate, i).node())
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
            KnaMapAvailableExpression::erase(&raw mut (*this).available_expressions, &raw const hash);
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
        let map: *mut KnaMapValueNodePtrValueNodePtrTuple = if matches!(assigned, MaybeAssignedFlag::MaybeAssigned) {
            &raw mut (*this).loaded_context_slots
        } else {
            &raw mut (*this).loaded_context_constants
        };
        let it =
            KnaMapValueNodePtrValueNodePtrTuple::find(map, &tuple_2::<*mut ValueNode, i32>::with_u(context, offset));
        if KnaMapConstIteratorValueNodePtrValueNodePtrTuple::eq(
            &raw const it,
            &KnaMapValueNodePtrValueNodePtrTuple::end(map),
        ) {
            return std::ptr::null_mut::<ValueNode>();
        }
        let value = (*KnaMapConstIteratorValueNodePtrValueNodePtrTuple::arrow(&raw const it)).second;
        if !value.is_null() {
            let unwrapped = ValueNode::unwrap_identities(value);
            if unwrapped != value {
                (*KnaMapValueNodePtrValueNodePtrTuple::find_mut(
                    map,
                    &tuple_2::<*mut ValueNode, i32>::with_u(context, offset),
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
            KnaMapValueNodePtrValueNodePtrTuple::index(
                &raw mut (*this).loaded_context_slots,
                &tuple_2::<*mut ValueNode, i32>::with_u(context, offset),
            )
        } else {
            KnaMapValueNodePtrValueNodePtrTuple::index(
                &raw mut (*this).loaded_context_constants,
                &tuple_2::<*mut ValueNode, i32>::with_u(context, offset),
            )
        };
        if !(*cached_value).is_null() {
            *cached_value = ValueNode::unwrap_identities(*cached_value);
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
    pub unsafe fn mark_possible_side_effect_call_builtin(
        this: *mut Self,
        node: *mut CallBuiltin,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMapValueNodePtrValueNodePtrPair::clear(&raw mut (*this).loaded_tagged_keyed_properties);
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
        KnaMapValueNodePtrValueNodePtrPair::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        if Self::clear_loaded_properties_for_key(this, PropertyKey::elements()) {
            if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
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
        KnaMapValueNodePtrValueNodePtrPair::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        if Self::clear_loaded_properties_for_key(this, PropertyKey::new(JSHeapBroker::length_string(broker).base.base))
        {
            if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
                print_str(cout.p(), c"  * Removing non-constant cached \"length\" property".as_ptr());
            }
        }
        if Self::clear_loaded_properties_for_key(this, PropertyKey::elements()) {
            if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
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
        KnaMapValueNodePtrValueNodePtrPair::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        Self::clear_unstable_node_aspects_for_store_map(this, node, is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn ensure_type_helper(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        type_: NodeType,
        old_type: *mut NodeType,
        update_type_on_contradiction: StrongAlias<UpdateTypeOnContradictionTag, bool>,
    ) -> EnsureTypeResult {
        let current_type = Self::get_type_unchecked(this, broker, node);
        if !old_type.is_null() {
            *old_type = current_type;
        }
        let new_type = intersect_type(current_type, type_);
        if Self::is_empty_node_type(this, new_type) {
            if *StrongAlias::<UpdateTypeOnContradictionTag, bool>::to_bool(&raw const update_type_on_contradiction) {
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
                Self::get_type_unchecked(this, broker, NodeBase::input_node(&raw mut (*node).base.base, 0)),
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
        (*this).loaded_constant_properties =
            KnaMapValueNodePtrKnaMap::new(&raw mut (*(*this).pool).loaded_property_pool);
        (*this).loaded_properties = KnaMapValueNodePtrKnaMap::new(&raw mut (*(*this).pool).loaded_property_pool);
        (*this).loaded_tagged_keyed_properties =
            KnaMapValueNodePtrValueNodePtrPair::new(&raw mut (*(*this).pool).tagged_keyed_pool);
        (*this).loaded_context_constants =
            KnaMapValueNodePtrValueNodePtrTuple::new(&raw mut (*(*this).pool).context_slots_pool);
        (*this).loaded_context_slots =
            KnaMapValueNodePtrValueNodePtrTuple::new(&raw mut (*(*this).pool).context_slots_pool);
        (*this).available_expressions =
            KnaMapAvailableExpression::new(&raw mut (*(*this).pool).available_expressions_pool);
        (*this).side_effects_require_invalidation = false;
        (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Never;
        (*this).effect_epoch = 0;
        (*this).node_infos = KnaMapNodeInfo::new(&raw mut (*(*this).pool).node_infos_pool);
        (*this).virtual_objects = VirtualObjectList::new();
    }

    /// Copy constructor is defaulted but private so that we explicitly call the
    /// Clone method.
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).pool = (*other).pool;
        (*this).loaded_constant_properties =
            KnaMapValueNodePtrKnaMap::new_copy(&raw const (*other).loaded_constant_properties);
        (*this).loaded_properties = KnaMapValueNodePtrKnaMap::new_copy(&raw const (*other).loaded_properties);
        (*this).loaded_tagged_keyed_properties =
            KnaMapValueNodePtrValueNodePtrPair::new_copy(&raw const (*other).loaded_tagged_keyed_properties);
        (*this).loaded_context_constants =
            KnaMapValueNodePtrValueNodePtrTuple::new_copy(&raw const (*other).loaded_context_constants);
        (*this).loaded_context_slots =
            KnaMapValueNodePtrValueNodePtrTuple::new_copy(&raw const (*other).loaded_context_slots);
        (*this).available_expressions = KnaMapAvailableExpression::new_copy(&raw const (*other).available_expressions);
        (*this).side_effects_require_invalidation = (*other).side_effects_require_invalidation;
        (*this).may_have_aliasing_contexts = (*other).may_have_aliasing_contexts;
        (*this).effect_epoch = (*other).effect_epoch;
        (*this).node_infos = KnaMapNodeInfo::new_copy(&raw const (*other).node_infos);
        (*this).virtual_objects = (*other).virtual_objects;
    }

    #[inline]
    pub unsafe fn try_find_loaded_property_property_key(
        this: *const Self,
        properties: *const KnaMapValueNodePtrKnaMap,
        lookup_start_object: *mut ValueNode,
        name: PropertyKey,
    ) -> *mut ValueNode {
        let props_for_name = KnaMapValueNodePtrKnaMap::find(properties, &raw const name);
        if KnaMapConstIteratorValueNodePtrKnaMap::eq(
            &raw const props_for_name,
            &KnaMapValueNodePtrKnaMap::end(properties),
        ) {
            return std::ptr::null_mut::<ValueNode>();
        }
        let it = KnaMapValueNodePtrValueNodePtr::find(
            &raw const (*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const props_for_name)).second,
            &raw const lookup_start_object,
        );
        if KnaMapConstIteratorValueNodePtrValueNodePtr::eq(
            &raw const it,
            &KnaMapValueNodePtrValueNodePtr::end(
                &raw const (*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const props_for_name)).second,
            ),
        ) {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::unwrap_identities((*KnaMapConstIteratorValueNodePtrValueNodePtr::arrow(&raw const it)).second)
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
            let input =
                ValueNode::unwrap_identities_and_returned_values(NodeBase::input_node(&raw mut (*node).base.base, 0));
            if ValueNode::is_tagged(input) {
                break;
            }
            node = input;
        }
        node
    }

    #[inline]
    pub unsafe fn find_info(this: *mut Self, mut node: *mut ValueNode) -> KnaMapIterator<*mut ValueNode, NodeInfo> {
        node = Self::get_canonical(node);
        KnaMapNodeInfo::find_mut(&raw mut (*this).node_infos, &raw const node)
    }

    #[inline]
    pub unsafe fn find_info_const(this: *const Self, mut node: *mut ValueNode) -> KnaMapConstIteratorNodeInfo {
        node = Self::get_canonical(node);
        KnaMapNodeInfo::find(&raw const (*this).node_infos, &raw const node)
    }

    #[inline]
    pub unsafe fn is_valid(this: *mut Self, it: KnaMapIterator<*mut ValueNode, NodeInfo>) -> bool {
        it.ne::<9>(&KnaMapNodeInfo::end(&raw const (*this).node_infos))
    }

    #[inline]
    pub unsafe fn is_valid_const_iterator(this: *const Self, it: *mut KnaMapConstIteratorNodeInfo) -> bool {
        KnaMapConstIteratorNodeInfo::ne(it, &KnaMapNodeInfo::end(&raw const (*this).node_infos))
    }
}

impl Call_4 for OnSideEffectClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *mut ValueNode, info: *mut NodeInfo) {
        OnSideEffectClosure::call(this, p1, info)
    }
}

impl<Function: Copy> Call_4 for MarkMapsStaleIfAnyClosure<Function>
where
    Function: minimize_command::Call<MapRef, bool, 0, (), 0>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *mut ValueNode, info: *mut NodeInfo) {
        MarkMapsStaleIfAnyClosure::<Function>::call(this, p1, info)
    }
}

pub trait FindExpression<T, NodeT, const N: u16>: Sized {
    unsafe fn find_expression(this: *mut KnownNodeAspects, hash: u32, inputs: *mut T) -> *mut NodeT;
}

pub trait FindExpression_2<T, U, NodeT, Args0, const N: u16, V>: Sized {
    unsafe fn find_expression(this: *mut KnownNodeAspects, hash: u32, inputs: *mut T, args: U) -> *mut NodeT;
}

impl<NodeT: Copy, const N: u16> FindExpression<Array0_2<*mut ValueNode>, NodeT, N> for KnownNodeAspects {
    #[inline(always)]
    unsafe fn find_expression(this: *mut Self, hash: u32, inputs: *mut Array0_2<*mut ValueNode>) -> *mut NodeT {
        KnownNodeAspects::find_expression_u32_4::<NodeT, N>(this, hash, inputs)
    }
}

impl<const N: usize, NodeT: Copy, const M: u16> FindExpression<array<*mut ValueNode, N>, NodeT, M>
    for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(this: *mut Self, hash: u32, inputs: *mut array<*mut ValueNode, N>) -> *mut NodeT {
        KnownNodeAspects::find_expression::<N, NodeT, M>(this, hash, inputs)
    }
}

impl<T: Copy, NodeT: Copy, Args0: Copy, const N: u16, U: Copy>
    FindExpression_2<Array0_2<*mut ValueNode>, T, NodeT, Args0, N, U> for KnownNodeAspects
where
    *const tuple::tuple<U>: Eq<*const tuple::tuple<T>>,
    NodeT: Options<tuple::tuple<U>>,
    T: ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        this: *mut Self,
        hash: u32,
        inputs: *mut Array0_2<*mut ValueNode>,
        args: T,
    ) -> *mut NodeT {
        KnownNodeAspects::find_expression_u32::<T, NodeT, N, U, Args0>(this, hash, inputs, args)
    }
}

impl<const N: usize, T: Copy, NodeT: Copy, Args0: Copy, const M: u16, U: Copy>
    FindExpression_2<array<*mut ValueNode, N>, T, NodeT, Args0, M, U> for KnownNodeAspects
where
    *const tuple::tuple<U>: Eq<*const tuple::tuple<T>>,
    NodeT: Options<tuple::tuple<U>>,
    T: ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        this: *mut Self,
        hash: u32,
        inputs: *mut array<*mut ValueNode, N>,
        args: T,
    ) -> *mut NodeT {
        KnownNodeAspects::find_expression_u32_3::<N, T, NodeT, M, U, Args0>(this, hash, inputs, args)
    }
}

impl KnownNodeAspectsDeleter {
    #[inline]
    pub unsafe fn call(self, kna: *mut KnownNodeAspects) {
        let pool = (*kna).pool;
        KnownNodeAspects::destroy(kna);
        KNAPool::free(pool, kna);
    }
}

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

pub type KnownMapsMergerMapRef = KnownMapsMerger<SmallVector<MapRef, 1>>;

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

impl KnownMapsMerger<ConstVector<MapRef>> {
    #[inline]
    pub unsafe fn intersect_with_known_node_aspects_map_ref_vector(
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
        any_of_ptr::<MapRef, RequestedMapsAdmitSmisClosure<ConstVector<MapRef>>>(
            (*(*this).requested_maps).begin(),
            (*(*this).requested_maps).end(),
            RequestedMapsAdmitSmisClosure::<ConstVector<MapRef>> { _empty: 0, _of: std::marker::PhantomData },
        )
    }
}

impl KnownMapsMerger<ZoneCompactSet<MapRef>> {
    #[inline]
    pub unsafe fn intersect_with_known_node_aspects_map_ref_zone_compact_set(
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
        any_of_const_iterator::<RequestedMapsAdmitSmisClosure<ZoneCompactSet<MapRef>>>(
            ZoneCompactSet::<MapRef>::begin((*this).requested_maps),
            ZoneCompactSet::<MapRef>::end((*this).requested_maps),
            RequestedMapsAdmitSmisClosure::<ZoneCompactSet<MapRef>> { _empty: 0, _of: std::marker::PhantomData },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequestedMapsAdmitSmisClosure<MapContainer> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<MapContainer>,
}

impl<MapContainer: Copy> RequestedMapsAdmitSmisClosure<MapContainer> {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool { MapRef::is_heap_number_map(&raw const map) }
}

impl<MapContainer: Copy> minimize_command::Call<MapRef, bool, 0, (), 0>
    for RequestedMapsAdmitSmisClosure<MapContainer>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, map: MapRef) -> bool {
        RequestedMapsAdmitSmisClosure::<MapContainer>::call(this, map)
    }
}

pub static RED: rt::Global<*const i8> = rt::Global::new(c"\x1b[31m".as_ptr());

pub static GREEN: rt::Global<*const i8> = rt::Global::new(c"\x1b[32m".as_ptr());

pub static YELLOW: rt::Global<*const i8> = rt::Global::new(c"\x1b[33m".as_ptr());

pub static CYAN: rt::Global<*const i8> = rt::Global::new(c"\x1b[36m".as_ptr());

pub static RESET: rt::Global<*const i8> = rt::Global::new(c"\x1b[0m".as_ptr());

pub static BOLD: rt::Global<*const i8> = rt::Global::new(c"\x1b[1m".as_ptr());

pub unsafe fn print_possible_maps(os: *mut basic_ostream, maps: *const ZoneCompactSet<MapRef>) {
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
        basic_ostream::shl_bool(print_str(cout.p(), c" (stale=".as_ptr()), NodeInfo::maps_are_stale(lhs)),
        c") U ".as_ptr(),
    );
    if NodeInfo::possible_maps_are_known(rhs) {
        print_possible_maps(cout.p(), NodeInfo::possible_maps(rhs));
    } else {
        print_str(cout.p(), c"<unknown>".as_ptr());
    }
    basic_ostream::shl(
        print_str(
            basic_ostream::shl_bool(print_str(cout.p(), c" (stale=".as_ptr()), NodeInfo::maps_are_stale(rhs)),
            c")".as_ptr(),
        ),
        Some(endl),
    );
}

/// Destructively merges the right map into the left map, such that the left
/// map is mutated to become the result. Values that are in both maps are
/// passed to `merge` to be merged with each other -- the LHS here is expected
/// to be mutated. Entries only in the left map are passed to `keep_lhs_only`,
/// which may also mutate the value and decides whether the entry survives;
/// entries only in the right map are dropped. Both functors see keys in
/// ascending order.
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

pub unsafe fn destructively_merge_value_node_ptr_tuple(
    lhs_map: *mut KnaMapValueNodePtrValueNodePtrTuple,
    rhs_map: *const KnaMapValueNodePtrValueNodePtrTuple,
    merge: *mut DefaultMergeFunc,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    KnaMapValueNodePtrValueNodePtrTuple::destructively_merge_with_value_node_ptr_tuple(
        lhs_map,
        rhs_map,
        merge,
        keep_lhs_only,
    );
}

pub unsafe fn destructively_merge_value_node_ptr(
    lhs_map: *mut KnaMapValueNodePtrValueNodePtr,
    rhs_map: *const KnaMapValueNodePtrValueNodePtr,
    merge: *mut DefaultMergeFunc,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    KnaMapValueNodePtrValueNodePtr::destructively_merge_with_value_node_ptr_default_merge_func(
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

pub unsafe fn destructively_intersect_value_node_ptr_tuple(
    lhs_map: *mut KnaMapValueNodePtrValueNodePtrTuple,
    rhs_map: *const KnaMapValueNodePtrValueNodePtrTuple,
    func: *mut DefaultMergeFunc,
) {
    destructively_merge_value_node_ptr_tuple(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

pub unsafe fn destructively_intersect_value_node_ptr(
    lhs_map: *mut KnaMapValueNodePtrValueNodePtr,
    rhs_map: *const KnaMapValueNodePtrValueNodePtr,
    func: *mut DefaultMergeFunc,
) {
    destructively_merge_value_node_ptr(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

// LINT.IfChange(LoopInvariantFacts)

/// Membership queries against a sorted ZoneSet, advanced in lock step with a
/// caller iterating its own sorted container: between Resets, keys must be
/// queried in ascending order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IgnoreListCursor<Key> {
    pub set: *const ZoneSet<Key>,
    pub it: __tree_const_iterator<Key, *mut __tree_node<Key, Key>>,
    pub _of: std::marker::PhantomData<Key>,
}

pub type IgnoreListCursorValueNode = IgnoreListCursor<tuple_2<*mut ValueNode, i32>>;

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
            >::begin_const(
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

impl IgnoreListCursorValueNode {
    #[inline]
    pub unsafe fn contains(this: *mut Self, key: *const tuple_2<*mut ValueNode, i32>) -> bool {
        while ne_tree_const_iterator::<tuple_2<*mut ValueNode, i32>, TreeNodeI32ValueNode>(
            (*this).it,
            SetValueNodePtrTupleZoneAllocator::end_const((*this).set as *const SetValueNodePtrTupleZoneAllocator),
        ) && lt_strong_ordering_2(
            cmp_value_node(
                TreeConstIteratorValueNodePtrTuple::deref::<tuple_2<*mut ValueNode, i32>>(&raw const (*this).it),
                key,
            ),
            CmpUnspecifiedParam { _empty: 0 },
        ) {
            TreeConstIteratorValueNodePtrTuple::inc(&raw mut (*this).it);
        }
        ne_tree_const_iterator::<tuple_2<*mut ValueNode, i32>, TreeNodeI32ValueNode>(
            (*this).it,
            SetValueNodePtrTupleZoneAllocator::end_const((*this).set as *const SetValueNodePtrTupleZoneAllocator),
        ) && eq_i32(
            TreeConstIteratorValueNodePtrTuple::deref::<tuple_2<*mut ValueNode, i32>>(&raw const (*this).it),
            key,
        )
    }
}

impl IgnoreListCursor<PropertyKey> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, key: *const PropertyKey) -> bool {
        while ne_tree_const_iterator::<PropertyKey, __tree_node<PropertyKey, PropertyKey>>(
            (*this).it,
            SetPropertyKey::end_const((*this).set as *const SetPropertyKey),
        ) && (*TreeConstIteratorPropertyKey::deref::<PropertyKey>(&raw const (*this).it)).lt(*key)
        {
            TreeConstIteratorPropertyKey::inc(&raw mut (*this).it);
        }
        ne_tree_const_iterator::<PropertyKey, __tree_node<PropertyKey, PropertyKey>>(
            (*this).it,
            SetPropertyKey::end_const((*this).set as *const SetPropertyKey),
        ) && (*TreeConstIteratorPropertyKey::deref::<PropertyKey>(&raw const (*this).it)).eq(*key)
    }
}

impl IgnoreListCursor<*mut ValueNode> {
    #[inline]
    pub unsafe fn contains(this: *mut Self, key: *const *mut ValueNode) -> bool {
        while ne_tree_const_iterator::<*mut ValueNode, __tree_node<*mut ValueNode, *mut ValueNode>>(
            (*this).it,
            SetValueNodePtrZoneAllocator::end_const((*this).set as *const SetValueNodePtrZoneAllocator),
        ) && *TreeConstIteratorValueNodePtr::deref::<*mut ValueNode>(&raw const (*this).it) < *key
        {
            TreeConstIteratorValueNodePtr::inc(&raw mut (*this).it);
        }
        ne_tree_const_iterator::<*mut ValueNode, __tree_node<*mut ValueNode, *mut ValueNode>>(
            (*this).it,
            SetValueNodePtrZoneAllocator::end_const((*this).set as *const SetValueNodePtrZoneAllocator),
        ) && *TreeConstIteratorValueNodePtr::deref::<*mut ValueNode>(&raw const (*this).it) == *key
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).it = SetValueNodePtrZoneAllocator::begin_const((*this).set as *const SetValueNodePtrZoneAllocator);
    }
}

impl<Key: Copy> New<*const ZoneSet<Key>, false, (), (), (), false> for IgnoreListCursor<Key> {
    #[inline(always)]
    unsafe fn new(set: *const ZoneSet<Key>) -> Self { IgnoreListCursor::<Key>::new(set) }
}

/// Decides whether a cached property fact provably survives a loop whose
/// writes are summarized by `loop_effects`. start_key must be called with
/// ascending keys, and object_invariant with ascending objects per key.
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

// LINT.ThenChange(:is_compatible_with_loop_header)

/// Takes two ordered maps and ensures that every element in `as` is
///  * also present in `bs` and
///  * `Compare(a, b)` holds for each value.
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

pub unsafe fn aspect_includes_property_key(
    as_: *const KnaMapValueNodePtrKnaMap,
    bs: *const KnaMapValueNodePtrKnaMap,
    compare: *const IsCompatibleWithLoopHeaderClosure,
    is_empty: MaybeEmptyAspectIncludesClosure,
) -> bool {
    KnaMapValueNodePtrKnaMap::includes(as_, bs, compare, is_empty)
}

pub unsafe fn aspect_includes_value_node(
    as_: *const KnaMapValueNodePtrValueNodePtr,
    bs: *const KnaMapValueNodePtrValueNodePtr,
    compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
) -> bool {
    KnaMapValueNodePtrValueNodePtr::includes(as_, bs, compare)
}

/// Same as above but allows `as` to contain empty collections as values, which
/// do not need to be present in `bs`.
pub unsafe fn maybe_empty_aspect_includes(
    as_: *const KnaMapValueNodePtrKnaMap,
    bs: *const KnaMapValueNodePtrKnaMap,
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
    pub unsafe fn call(this: *const Self, x: *const KnaMapValueNodePtrValueNodePtr) -> bool {
        KnaMapValueNodePtrValueNodePtr::empty(x)
    }
}

pub unsafe fn maybe_null_aspect_includes(
    as_: *const KnaMapValueNodePtrValueNodePtrTuple,
    bs: *const KnaMapValueNodePtrValueNodePtrTuple,
    compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
) -> bool {
    aspect_includes::<tuple_2<*mut ValueNode, i32>, *mut ValueNode, *mut ValueNode, MaybeNullAspectIncludesClosure>(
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

pub unsafe fn node_info_is_empty(info: *const NodeInfo) -> bool {
    NodeInfo::type_(info) == node_type::UNKNOWN && !NodeInfo::possible_maps_are_known(info)
}

pub unsafe fn node_info_type_is(before: *const NodeInfo, after: *const NodeInfo) -> bool {
    // TODO(428667907): Ideally we should bail out early for the kNone type.
    node_type_is(NodeInfo::type_(after), NodeInfo::type_(before), NodeTypeIsVariant::AllowNone)
}

pub unsafe fn same_value(before: *mut ValueNode, after: *mut ValueNode) -> bool {
    // Nodes from loop headers can contain identities since the KnownNodeAspects
    // constructor used in clone_for_loop_header does not unwrap them.
    before == after || (!before.is_null() && ValueNode::unwrap_identities(before) == after)
}

impl NodeInfo {
    pub unsafe fn trace_set_possible_maps(
        known_node_aspects: *const KnownNodeAspects,
        node_info: *const Self,
        possible_maps: *const ZoneCompactSet<MapRef>,
    ) {
        check_3!((*V8_FLAGS.p()).trace_maglev_kna, c"v8_flags.trace_maglev_kna");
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
        basic_ostream::shl(cout.p(), Some(endl));
    }
}

impl KnownNodeAspects {
    /// Note: `KnaMap::CanSkipSharedRange` skips shared roots and leaves during
    /// `destructively_intersect` based on the survival and side-effect invariants of
    /// the merge callbacks below; keep `CanSkipSharedRange` in sync if these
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
            KnaMapValueNodePtrValueNodePtr,
            KnownNodeAspectsMergeClosure_3,
            *mut KnownNodeAspectsMergeClosure_3,
        >(
            &raw mut (*this).loaded_constant_properties,
            &raw const (*other).loaded_constant_properties,
            &raw mut merge_loaded_properties,
        );
        destructively_intersect::<
            PropertyKey,
            KnaMapValueNodePtrValueNodePtr,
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
        destructively_intersect_value_node_ptr_tuple(
            &raw mut (*this).loaded_context_constants,
            &raw const (*other).loaded_context_constants,
            &mut rt::zeroed!(DefaultMergeFunc),
        );
        (*this).may_have_aliasing_contexts = Self::context_slot_loads_alias_merge(
            (*this).may_have_aliasing_contexts,
            Self::may_have_aliasing_contexts(other),
        );
        destructively_intersect_value_node_ptr_tuple(
            &raw mut (*this).loaded_context_slots,
            &raw const (*other).loaded_context_slots,
            &mut rt::zeroed!(DefaultMergeFunc),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeClosure {
    pub zone: *mut *mut Zone,
    pub side_effects_require_invalidation: *mut bool,
}

impl KnownNodeAspectsMergeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode, lhs: *mut NodeInfo, rhs: *const NodeInfo) -> bool {
        if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() {
            trace_merge(node, lhs, rhs);
        }
        NodeInfo::merge_with(lhs, rhs, *(*this).zone, (*this).side_effects_require_invalidation);
        !NodeInfo::no_info_available(lhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeClosure_2 {
    pub this_: *mut KnownNodeAspects,
}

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
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut KnaMapValueNodePtrValueNodePtr,
        rhs: *const KnaMapValueNodePtrValueNodePtr,
    ) -> bool {
        // Loaded properties are maps of maps, so just do the destructive
        // intersection recursively.
        destructively_intersect_value_node_ptr(lhs, rhs, &mut rt::zeroed!(DefaultMergeFunc));
        !KnaMapValueNodePtrValueNodePtr::empty(lhs)
    }
}

pub trait Call<T, U, V>: Sized {
    unsafe fn call(this: *const Self, p1: T, lhs: U, rhs: V) -> bool;
}

impl Call<*mut ValueNode, *mut NodeInfo, *const NodeInfo> for KnownNodeAspectsMergeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode, lhs: *mut NodeInfo, rhs: *const NodeInfo) -> bool {
        KnownNodeAspectsMergeClosure::call(this, node, lhs, rhs)
    }
}

impl Call<u32, AvailableExpression, *const AvailableExpression> for KnownNodeAspectsMergeClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, hash: u32, lhs: AvailableExpression, rhs: *const AvailableExpression) -> bool {
        KnownNodeAspectsMergeClosure_2::call(this, hash, lhs, rhs)
    }
}

impl Call<PropertyKey, *mut KnaMapValueNodePtrValueNodePtr, *const KnaMapValueNodePtrValueNodePtr>
    for KnownNodeAspectsMergeClosure_3
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut KnaMapValueNodePtrValueNodePtr,
        rhs: *const KnaMapValueNodePtrValueNodePtr,
    ) -> bool {
        KnownNodeAspectsMergeClosure_3::call(this, key, lhs, rhs)
    }
}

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
        KnaMapAvailableExpression::erase_if::<KnownNodeAspectsMergeForLoopClosure_10>(
            &raw mut (*this).available_expressions,
            &mut KnownNodeAspectsMergeForLoopClosure_10 { loop_has_effects: &raw mut loop_has_effects, this_: this },
        );
        let keep_invariant_loads = !loop_effects.is_null() && !(*loop_effects).unstable_aspects_cleared;
        let mut same_load = KnownNodeAspectsMergeForLoopClosure_11 { _empty: 0 };
        let mut merge_constant_properties = KnownNodeAspectsMergeForLoopClosure_5 { same_load: &raw mut same_load };
        rt::object!(ZoneSet<*mut ValueNode>, objects_written = <ZoneSet<*mut ValueNode>>::construct(zone));
        if keep_invariant_loads {
            let mut begin = SetValueNodePtrZoneAllocator::begin_const(&raw const (*loop_effects).objects_written.base);
            let end = SetValueNodePtrZoneAllocator::end_const(&raw const (*loop_effects).objects_written.base);
            while ne_tree_const_iterator::<*mut ValueNode, __tree_node<*mut ValueNode, *mut ValueNode>>(begin, end) {
                let obj = *TreeConstIteratorValueNodePtr::deref::<*mut ValueNode>(&raw const begin);
                SetValueNodePtrZoneAllocator::insert_move_move_2::<
                    __tree_node<*mut ValueNode, *mut ValueNode>,
                    LessVoid,
                    __lazy_synth_three_way_comparator<LessVoid, *mut ValueNode>,
                    (),
                >(
                    objects_written as *mut SetValueNodePtrZoneAllocator, &mut ValueNode::unwrap_identities(obj)
                );
                TreeConstIteratorValueNodePtr::inc(&raw mut begin);
            }
        }
        let mut filter = optional_2::<LoopInvariantPropertyFilter, OptionalMoveBaseLoopInvariantPropertyFilter>::new();
        if keep_invariant_loads {
            optional_2::<LoopInvariantPropertyFilter, OptionalMoveBaseLoopInvariantPropertyFilter>::emplace_loop_effects(&raw mut filter, &raw mut loop_effects, objects_written, &mut { this });
        }
        let mut entry_invariant = KnownNodeAspectsMergeForLoopClosure_12 { filter: &raw mut filter };
        let mut keep_forward_fact = KnownNodeAspectsMergeForLoopClosure_2 { entry_invariant: &raw mut entry_invariant };
        let mut merge_object_fact = KnownNodeAspectsMergeForLoopClosure_3 {
            entry_invariant: &raw mut entry_invariant,
            same_load: &raw mut same_load,
        };
        let mut merge_properties_of_key = KnownNodeAspectsMergeForLoopClosure {
            filter: &raw mut filter,
            merge_object_fact: &raw mut merge_object_fact,
            keep_forward_fact: &raw mut keep_forward_fact,
        };
        let mut keep_forward_properties_of_key = KnownNodeAspectsMergeForLoopClosure_4 {
            filter: &raw mut filter,
            keep_forward_fact: &raw mut keep_forward_fact,
        };
        destructively_intersect::<
            PropertyKey,
            KnaMapValueNodePtrValueNodePtr,
            KnownNodeAspectsMergeForLoopClosure_5,
            *mut KnownNodeAspectsMergeForLoopClosure_5,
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
            KnaMapValueNodePtrValueNodePtr,
            KnownNodeAspectsMergeForLoopClosure,
            KnownNodeAspectsMergeForLoopClosure_4,
            *mut KnownNodeAspectsMergeForLoopClosure,
            *mut KnownNodeAspectsMergeForLoopClosure_4,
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
            tuple_2<*mut ValueNode, i32>,
            *mut ValueNode,
            KnownNodeAspectsMergeForLoopClosure_7,
            KnownNodeAspectsMergeForLoopClosure_7,
        >(
            &raw mut (*this).loaded_context_constants,
            &raw const (*backedge).loaded_context_constants,
            &mut KnownNodeAspectsMergeForLoopClosure_7 { same_load: &raw mut same_load },
        );
        (*this).may_have_aliasing_contexts = Self::context_slot_loads_alias_merge(
            (*this).may_have_aliasing_contexts,
            Self::may_have_aliasing_contexts(backedge),
        );
        let context_stores_may_alias = !matches!((*this).may_have_aliasing_contexts, ContextSlotLoadsAlias::Never);
        let mut slot_written =
            optional_2::<IgnoreListCursorValueNode, OptionalMoveBaseValueNodePtrTupleIgnoreListCursor>::new();
        if keep_invariant_loads && !(*loop_effects).may_have_aliasing_contexts {
            optional_2::<IgnoreListCursorValueNode, OptionalMoveBaseValueNodePtrTupleIgnoreListCursor>::emplace_value_node(&raw mut slot_written, &raw const (*loop_effects).context_slot_written);
        }
        let mut context_slot_invariant = KnownNodeAspectsMergeForLoopClosure_13 {
            slot_written: &raw mut slot_written,
            context_stores_may_alias: &raw const context_stores_may_alias,
            loop_effects: &raw mut loop_effects,
        };
        // TODO(victorgomes): Like loaded_properties above, an invariant forward
        // context slot could be kept without a backedge witness.
        destructively_intersect::<
            tuple_2<*mut ValueNode, i32>,
            *mut ValueNode,
            KnownNodeAspectsMergeForLoopClosure_8,
            KnownNodeAspectsMergeForLoopClosure_8,
        >(
            &raw mut (*this).loaded_context_slots,
            &raw const (*backedge).loaded_context_slots,
            &mut KnownNodeAspectsMergeForLoopClosure_8 {
                context_slot_invariant: &raw mut context_slot_invariant,
                same_load: &raw mut same_load,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_10 {
    pub loop_has_effects: *mut bool,
    pub this_: *mut KnownNodeAspects,
}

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
pub struct KnownNodeAspectsMergeForLoopClosure_11 {
    pub _empty: u8,
}

impl KnownNodeAspectsMergeForLoopClosure_11 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: *mut ValueNode, rhs: *mut ValueNode) -> bool {
        !lhs.is_null()
            && !rhs.is_null()
            && NodeBase::is_structurally_equal_to(
                &raw const (*ValueNode::unwrap_identities(lhs)).base.base,
                &raw const (*ValueNode::unwrap_identities(rhs)).base.base,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_5 {
    pub same_load: *mut KnownNodeAspectsMergeForLoopClosure_11,
}

impl KnownNodeAspectsMergeForLoopClosure_5 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut KnaMapValueNodePtrValueNodePtr,
        rhs: *const KnaMapValueNodePtrValueNodePtr,
    ) -> bool {
        destructively_intersect::<
            *mut ValueNode,
            *mut ValueNode,
            KnownNodeAspectsMergeForLoopClosure_6,
            KnownNodeAspectsMergeForLoopClosure_6,
        >(lhs, rhs, &mut KnownNodeAspectsMergeForLoopClosure_6 { same_load: (*this).same_load });
        !KnaMapValueNodePtrValueNodePtr::empty(lhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_6 {
    pub same_load: *mut KnownNodeAspectsMergeForLoopClosure_11,
}

impl KnownNodeAspectsMergeForLoopClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, l: *mut ValueNode, r: *mut ValueNode) -> bool {
        l == r || KnownNodeAspectsMergeForLoopClosure_11::call((*this).same_load, l, r)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_12 {
    pub filter: *mut optional_2<LoopInvariantPropertyFilter, OptionalMoveBaseLoopInvariantPropertyFilter>,
}

impl KnownNodeAspectsMergeForLoopClosure_12 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode) -> bool {
        OptionalStorageBaseLoopInvariantPropertyFilter::has_value_3(
            &raw const (*(*this).filter).base.base.base.base.base,
        ) && LoopInvariantPropertyFilter::object_invariant(
            optional_2::<LoopInvariantPropertyFilter, OptionalMoveBaseLoopInvariantPropertyFilter>::arrow_mut_4(
                (*this).filter,
            ),
            obj,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_2 {
    pub entry_invariant: *mut KnownNodeAspectsMergeForLoopClosure_12,
}

impl KnownNodeAspectsMergeForLoopClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, l: *mut *mut ValueNode) -> bool {
        if !(*l).is_null() {
            *l = ValueNode::unwrap_identities(*l);
        }
        !(*l).is_null() && KnownNodeAspectsMergeForLoopClosure_12::call((*this).entry_invariant, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_3 {
    pub entry_invariant: *mut KnownNodeAspectsMergeForLoopClosure_12,
    pub same_load: *mut KnownNodeAspectsMergeForLoopClosure_11,
}

impl KnownNodeAspectsMergeForLoopClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, l: *mut *mut ValueNode, mut r: *mut ValueNode) -> bool {
        if !(*l).is_null() {
            *l = ValueNode::unwrap_identities(*l);
        }
        if !r.is_null() {
            r = ValueNode::unwrap_identities(r);
        }
        if r.is_null() {
            return !(*l).is_null() && KnownNodeAspectsMergeForLoopClosure_12::call((*this).entry_invariant, obj);
        }
        *l == r
            || (KnownNodeAspectsMergeForLoopClosure_12::call((*this).entry_invariant, obj)
                && KnownNodeAspectsMergeForLoopClosure_11::call((*this).same_load, *l, r))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure {
    pub filter: *mut optional_2<LoopInvariantPropertyFilter, OptionalMoveBaseLoopInvariantPropertyFilter>,
    pub merge_object_fact: *mut KnownNodeAspectsMergeForLoopClosure_3,
    pub keep_forward_fact: *mut KnownNodeAspectsMergeForLoopClosure_2,
}

impl KnownNodeAspectsMergeForLoopClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut KnaMapValueNodePtrValueNodePtr,
        rhs: *const KnaMapValueNodePtrValueNodePtr,
    ) -> bool {
        if optional_2::<LoopInvariantPropertyFilter, OptionalMoveBaseLoopInvariantPropertyFilter>::to_bool_4(
            (*this).filter,
        ) {
            LoopInvariantPropertyFilter::start_key(
                optional_2::<LoopInvariantPropertyFilter, OptionalMoveBaseLoopInvariantPropertyFilter>::arrow_mut_4(
                    (*this).filter,
                ),
                key,
            );
        }
        destructively_merge::<
            *mut ValueNode,
            *mut ValueNode,
            KnownNodeAspectsMergeForLoopClosure_3,
            KnownNodeAspectsMergeForLoopClosure_2,
            *mut KnownNodeAspectsMergeForLoopClosure_3,
            *mut KnownNodeAspectsMergeForLoopClosure_2,
        >(lhs, rhs, (*this).merge_object_fact, (*this).keep_forward_fact);
        !KnaMapValueNodePtrValueNodePtr::empty(lhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_4 {
    pub filter: *mut optional_2<LoopInvariantPropertyFilter, OptionalMoveBaseLoopInvariantPropertyFilter>,
    pub keep_forward_fact: *mut KnownNodeAspectsMergeForLoopClosure_2,
}

impl KnownNodeAspectsMergeForLoopClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: PropertyKey, lhs: *mut KnaMapValueNodePtrValueNodePtr) -> bool {
        if !optional_2::<LoopInvariantPropertyFilter, OptionalMoveBaseLoopInvariantPropertyFilter>::to_bool_4(
            (*this).filter,
        ) || !LoopInvariantPropertyFilter::start_key(
            optional_2::<LoopInvariantPropertyFilter, OptionalMoveBaseLoopInvariantPropertyFilter>::arrow_mut_4(
                (*this).filter,
            ),
            key,
        ) {
            return false;
        }
        KnaMapValueNodePtrValueNodePtr::erase_if::<KnownNodeAspectsMergeForLoopClosure_9>(
            lhs,
            &mut KnownNodeAspectsMergeForLoopClosure_9 { keep_forward_fact: (*this).keep_forward_fact },
        );
        !KnaMapValueNodePtrValueNodePtr::empty(lhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_9 {
    pub keep_forward_fact: *mut KnownNodeAspectsMergeForLoopClosure_2,
}

impl KnownNodeAspectsMergeForLoopClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut *mut ValueNode) -> bool {
        !KnownNodeAspectsMergeForLoopClosure_2::call((*this).keep_forward_fact, obj, val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_7 {
    pub same_load: *mut KnownNodeAspectsMergeForLoopClosure_11,
}

impl KnownNodeAspectsMergeForLoopClosure_7 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: tuple_2<*mut ValueNode, i32>,
        l: *mut ValueNode,
        r: *mut ValueNode,
    ) -> bool {
        l == r || KnownNodeAspectsMergeForLoopClosure_11::call((*this).same_load, l, r)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_13 {
    pub slot_written: *mut optional_2<IgnoreListCursorValueNode, OptionalMoveBaseValueNodePtrTupleIgnoreListCursor>,
    pub context_stores_may_alias: *const bool,
    pub loop_effects: *mut *const LoopEffects,
}

impl KnownNodeAspectsMergeForLoopClosure_13 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const tuple_2<*mut ValueNode, i32>) -> bool {
        if !OptionalStorageBaseValueNodePtrTupleIgnoreListCursor::has_value_3(
            &raw const (*(*this).slot_written).base.base.base.base.base,
        ) {
            return false;
        }
        if IgnoreListCursorValueNode::contains(
            optional_2::<IgnoreListCursorValueNode, OptionalMoveBaseValueNodePtrTupleIgnoreListCursor>::arrow_mut_4(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_8 {
    pub context_slot_invariant: *mut KnownNodeAspectsMergeForLoopClosure_13,
    pub same_load: *mut KnownNodeAspectsMergeForLoopClosure_11,
}

impl KnownNodeAspectsMergeForLoopClosure_8 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: tuple_2<*mut ValueNode, i32>,
        l: *mut ValueNode,
        r: *mut ValueNode,
    ) -> bool {
        l == r
            || (KnownNodeAspectsMergeForLoopClosure_13::call((*this).context_slot_invariant, &raw const key)
                && KnownNodeAspectsMergeForLoopClosure_11::call((*this).same_load, l, r))
    }
}

pub trait Call_5<T, U>: Sized {
    unsafe fn call(this: *const Self, obj: T, val: U) -> bool;
}

impl Call_5<u32, AvailableExpression> for KnownNodeAspectsMergeForLoopClosure_10 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: u32, expr: AvailableExpression) -> bool {
        KnownNodeAspectsMergeForLoopClosure_10::call(this, p1, expr)
    }
}

impl Call<PropertyKey, *mut KnaMapValueNodePtrValueNodePtr, *const KnaMapValueNodePtrValueNodePtr>
    for KnownNodeAspectsMergeForLoopClosure_5
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut KnaMapValueNodePtrValueNodePtr,
        rhs: *const KnaMapValueNodePtrValueNodePtr,
    ) -> bool {
        KnownNodeAspectsMergeForLoopClosure_5::call(this, key, lhs, rhs)
    }
}

pub trait Call_6<T, U>: Sized {
    unsafe fn call(this: *const Self, k: T, lhs: *mut U) -> bool;
}

impl Call_6<*mut ValueNode, *mut ValueNode> for KnownNodeAspectsMergeForLoopClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut ValueNode, l: *mut *mut ValueNode) -> bool {
        KnownNodeAspectsMergeForLoopClosure_2::call(this, obj, l)
    }
}

impl Call<PropertyKey, *mut KnaMapValueNodePtrValueNodePtr, *const KnaMapValueNodePtrValueNodePtr>
    for KnownNodeAspectsMergeForLoopClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut KnaMapValueNodePtrValueNodePtr,
        rhs: *const KnaMapValueNodePtrValueNodePtr,
    ) -> bool {
        KnownNodeAspectsMergeForLoopClosure::call(this, key, lhs, rhs)
    }
}

impl Call_6<PropertyKey, KnaMapValueNodePtrValueNodePtr> for KnownNodeAspectsMergeForLoopClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: PropertyKey, lhs: *mut KnaMapValueNodePtrValueNodePtr) -> bool {
        KnownNodeAspectsMergeForLoopClosure_4::call(this, key, lhs)
    }
}

impl maglev_kna_map::Call_5<*mut ValueNode, *mut ValueNode> for KnownNodeAspectsMergeForLoopClosure_9 {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut *mut ValueNode) -> bool {
        KnownNodeAspectsMergeForLoopClosure_9::call(this, obj, val)
    }
}

pub trait Call_3: Sized {
    unsafe fn call(this: *const Self, key: tuple_2<*mut ValueNode, i32>, l: *mut ValueNode, r: *mut ValueNode) -> bool;
}

impl Call_3 for KnownNodeAspectsMergeForLoopClosure_7 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: tuple_2<*mut ValueNode, i32>, l: *mut ValueNode, r: *mut ValueNode) -> bool {
        KnownNodeAspectsMergeForLoopClosure_7::call(this, key, l, r)
    }
}

impl Call_3 for KnownNodeAspectsMergeForLoopClosure_8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: tuple_2<*mut ValueNode, i32>, l: *mut ValueNode, r: *mut ValueNode) -> bool {
        KnownNodeAspectsMergeForLoopClosure_8::call(this, key, l, r)
    }
}

impl KnownNodeAspects {
    pub unsafe fn remap_property_and_context_nodes_no_remap_values(
        this: *mut Self,
        remap: *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
    ) {
        let remap_loaded_properties =
            KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure_2 { remap };
        KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure_2::call(
            &raw const remap_loaded_properties,
            &raw mut (*this).loaded_properties,
        );
        KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure_2::call(
            &raw const remap_loaded_properties,
            &raw mut (*this).loaded_constant_properties,
        );
        KnaMapValueNodePtrValueNodePtrPair::remap_keys::<
            KnownNodeAspectsRemapPropertyAndContextNodesClosure<
                false,
                *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
            >,
            KnownNodeAspectsRemapPropertyAndContextNodesClosure<
                false,
                *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
            >,
        >(
            &raw mut (*this).loaded_tagged_keyed_properties,
            &mut KnownNodeAspectsRemapPropertyAndContextNodesClosure::<
                false,
                *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
            > {
                remap,
            },
        );
        let remap_context_slots =
            KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure_3 { remap };
        KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure_3::call(
            &raw const remap_context_slots,
            &raw mut (*this).loaded_context_constants,
        );
        KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure_3::call(
            &raw const remap_context_slots,
            &raw mut (*this).loaded_context_slots,
        );
    }

    pub unsafe fn remap_property_and_context_nodes_remap_values(
        this: *mut Self,
        remap: *mut RemapLoopHeaderPhisClosure,
    ) {
        let mut remap_value = KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure { remap };
        let remap_loaded_properties = KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_3 {
            remap,
            remap_value: &raw mut remap_value,
        };
        KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_3::call(
            &raw const remap_loaded_properties,
            &raw mut (*this).loaded_properties,
        );
        KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_3::call(
            &raw const remap_loaded_properties,
            &raw mut (*this).loaded_constant_properties,
        );
        KnaMapValueNodePtrValueNodePtrPair::remap_keys::<
            KnownNodeAspectsRemapPropertyAndContextNodesClosure<true, *mut RemapLoopHeaderPhisClosure>,
            KnownNodeAspectsRemapPropertyAndContextNodesClosure<true, *mut RemapLoopHeaderPhisClosure>,
        >(
            &raw mut (*this).loaded_tagged_keyed_properties,
            &mut KnownNodeAspectsRemapPropertyAndContextNodesClosure::<true, *mut RemapLoopHeaderPhisClosure> { remap },
        );
        KnaMapValueNodePtrValueNodePtrPair::mutate_values::<
            KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure,
        >(&raw mut (*this).loaded_tagged_keyed_properties, &raw mut remap_value);
        let remap_context_slots = KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_4 {
            remap,
            remap_value: &raw mut remap_value,
        };
        KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_4::call(
            &raw const remap_context_slots,
            &raw mut (*this).loaded_context_constants,
        );
        KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_4::call(
            &raw const remap_context_slots,
            &raw mut (*this).loaded_context_slots,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure {
    pub remap: *mut RemapLoopHeaderPhisClosure,
}

impl KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure {
    #[inline]
    pub unsafe fn call<auto_1: Copy>(this: *const Self, p1: *const auto_1, value: *mut *mut ValueNode) {
        *value = RemapLoopHeaderPhisClosure::call((*this).remap, *value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure_2 {
    pub remap: *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_3 {
    pub remap: *mut RemapLoopHeaderPhisClosure,
    pub remap_value: *mut KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure,
}

impl KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: *mut KnaMapValueNodePtrKnaMap) {
        KnaMapValueNodePtrKnaMap::mutate_values::<
            KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure,
        >(
            map,
            &mut KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure {
                remap: (*this).remap,
            },
        );
    }
}

impl KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: *mut KnaMapValueNodePtrKnaMap) {
        KnaMapValueNodePtrKnaMap::mutate_values::<
            KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_2,
        >(
            map,
            &mut KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_2 {
                remap: (*this).remap,
                remap_value: (*this).remap_value,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure {
    pub remap: *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_2 {
    pub remap: *mut RemapLoopHeaderPhisClosure,
    pub remap_value: *mut KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure,
}

impl KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: PropertyKey, objects: *mut KnaMapValueNodePtrValueNodePtr) {
        KnaMapValueNodePtrValueNodePtr::remap_keys::<
            KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
            *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
        >(objects, (*this).remap);
    }
}

impl KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: PropertyKey, objects: *mut KnaMapValueNodePtrValueNodePtr) {
        KnaMapValueNodePtrValueNodePtr::remap_keys::<RemapLoopHeaderPhisClosure, *mut RemapLoopHeaderPhisClosure>(
            objects,
            (*this).remap,
        );
        KnaMapValueNodePtrValueNodePtr::mutate_values::<
            KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure,
        >(objects, (*this).remap_value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemapPropertyAndContextNodesClosure<const REMAP_VALUES: bool, RemapFn> {
    pub remap: RemapFn,
}

impl<const REMAP_VALUES: bool, T: Copy> KnownNodeAspectsRemapPropertyAndContextNodesClosure<REMAP_VALUES, *mut T> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: pair<*mut ValueNode, *mut ValueNode>,
    ) -> pair<*mut ValueNode, *mut ValueNode>
    where
        T: Call_2,
    {
        make_pair::<*mut ValueNode, *mut ValueNode>(
            <T as Call_2>::call((*this).remap, key.first),
            <T as Call_2>::call((*this).remap, key.second),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure_3 {
    pub remap: *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_4 {
    pub remap: *mut RemapLoopHeaderPhisClosure,
    pub remap_value: *mut KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure,
}

impl KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut KnaMapValueNodePtrValueNodePtrTuple) {
        KnaMapValueNodePtrValueNodePtrTuple::remap_keys::<
            KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<
                false,
                *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
            >,
            KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<
                false,
                *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
            >,
        >(
            m,
            &mut KnownNodeAspectsRemapPropertyAndContextNodesClosureRef::<
                false,
                *mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure,
            > {
                remap: (*this).remap,
            },
        );
    }
}

impl KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut KnaMapValueNodePtrValueNodePtrTuple) {
        KnaMapValueNodePtrValueNodePtrTuple::remap_keys::<
            KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<true, *mut RemapLoopHeaderPhisClosure>,
            KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<true, *mut RemapLoopHeaderPhisClosure>,
        >(
            m,
            &mut KnownNodeAspectsRemapPropertyAndContextNodesClosureRef::<true, *mut RemapLoopHeaderPhisClosure> {
                remap: (*this).remap,
            },
        );
        KnaMapValueNodePtrValueNodePtrTuple::mutate_values::<
            KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure,
        >(m, (*this).remap_value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<const REMAP_VALUES: bool, RemapFn> {
    pub remap: RemapFn,
}

impl<const REMAP_VALUES: bool, T: Copy> KnownNodeAspectsRemapPropertyAndContextNodesClosureRef<REMAP_VALUES, *mut T> {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const tuple_2<*mut ValueNode, i32>) -> tuple_2<*mut ValueNode, i32>
    where
        T: Call_2,
    {
        tuple_2::<*mut ValueNode, i32>::with_u(
            <T as Call_2>::call((*this).remap, *get_t_0_tuple_2::<*mut ValueNode, i32>(key)),
            *get_t_1_tuple_2::<*mut ValueNode, i32>(key),
        )
    }
}

pub trait Call_7: Sized {
    unsafe fn call(this: *const Self, p1: PropertyKey, objects: *mut KnaMapValueNodePtrValueNodePtr);
}

impl Call_7 for KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: PropertyKey, objects: *mut KnaMapValueNodePtrValueNodePtr) {
        KnownNodeAspectsRemapPropertyAndContextNodesClosureUnwrapIdentitiesAndPhisInKeysClosure::call(this, p1, objects)
    }
}

impl Call_7 for KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: PropertyKey, objects: *mut KnaMapValueNodePtrValueNodePtr) {
        KnownNodeAspectsRemapPropertyAndContextNodesClosureRemapLoopHeaderPhisClosure_2::call(this, p1, objects)
    }
}

impl KnownNodeAspects {
    /// Unwraps identities and single-input phis in the node-valued keys of the
    /// aspect maps (node_infos keys, loaded-property object keys and context-slot
    /// context keys), rebuilding them and combining node_infos entries whose keys
    /// collide afterwards. Used at loop headers to normalize the cached backedge
    /// KNA before merging it into the forward KNA.
    pub unsafe fn unwrap_identities_and_phis_in_keys(this: *mut Self) {
        let mut unwrap = KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure { _empty: 0 };
        // node_infos is keyed by value node.
        // TODO(victorgomes): merge_for_loop no longer reads backedge node_infos.
        // Remove this in a follow-up along with an invariant check (e.g. drop
        // node_infos and available_expressions from the saved backedge KNA and
        // DCHECK it in merge_for_loop).
        KnaMapNodeInfo::remap_keys_with_combine(
            &raw mut (*this).node_infos,
            &raw mut unwrap,
            &mut KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure_2 { _empty: 0 },
        );
        // Values are left as-is (the merge already unwraps identities on value
        // comparison, and available_expressions is not remapped at all).
        // kRemapValues=
        Self::remap_property_and_context_nodes_no_remap_values(this, &raw mut unwrap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure {
    pub _empty: u8,
}

impl KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode {
        if node.is_null() { std::ptr::null_mut::<ValueNode>() } else { ValueNode::unwrap_identities_and_phis(node) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure_2 {
    pub _empty: u8,
}

impl KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut NodeInfo, src: *const NodeInfo) {
        // A phi and its single input normalize to the same node; both entries
        // then describe the same value, so combine their facts.
        NodeInfo::combine_same_value_from(dst, src);
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode;
}

impl Call_2 for KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode {
        KnownNodeAspectsUnwrapIdentitiesAndPhisInKeysClosure::call(this, node)
    }
}

impl KnownNodeAspects {
    /// Rewrites references to replaced loop-header phis (keys and cached values)
    /// in a peeled loop's saved backedge KNA before the old phis are overwritten
    /// with identities to the peel-exit-merge phis.
    pub unsafe fn remap_loop_header_phis(this: *mut Self, replacements: *const ZoneAbslFlatHashMapPhiPtr) {
        if RawHashSetPhiPtrPairZoneAllocatorPhi::empty(&raw const (*replacements).base.base.base) {
            return;
        }
        let mut remap = RemapLoopHeaderPhisClosure { replacements };
        // merge_for_loop only reads the property and context maps from the saved
        // backedge KNA (not node_infos or available_expressions).
        // kRemapValues=
        Self::remap_property_and_context_nodes_remap_values(this, &raw mut remap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemapLoopHeaderPhisClosure {
    pub replacements: *const ZoneAbslFlatHashMapPhiPtr,
}

impl RemapLoopHeaderPhisClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode {
        if node.is_null() {
            return std::ptr::null_mut::<ValueNode>();
        }
        let unwrapped = ValueNode::unwrap_identities_and_phis(node);
        let phi = NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*unwrapped).base.base);
        if !phi.is_null() {
            let it = RawHashSetPhiPtrPairZoneAllocatorPhi::find_const::<
                *mut Phi,
                map_slot_type<*mut Phi, *mut Phi>,
                FlatHashMapPolicyBase,
            >(&raw const (*(*this).replacements).base.base.base, &raw const phi);
            if ne_const_iterator::<
                FlatHashMapPolicy<*mut Phi, *mut Phi>,
                HashEqHash<*mut Phi>,
                HashEqEq<*mut Phi>,
                pair<*mut Phi, *mut Phi>,
                map_slot_type<*mut Phi, *mut Phi>,
            >(
                &raw const it,
                &RawHashSetPhiPtrPairZoneAllocatorPhi::end_const::<map_slot_type<*mut Phi, *mut Phi>>(
                    &raw const (*(*this).replacements).base.base.base,
                ),
            ) {
                return (*RawHashSetConstIteratorPhiPtrFlatHashMapPolicyPhi::arrow(&raw const it)).second
                    as *mut ValueNode;
            }
        }
        node
    }
}

impl Call_2 for RemapLoopHeaderPhisClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode {
        RemapLoopHeaderPhisClosure::call(this, node)
    }
}

impl KnownNodeAspects {
    /// Removes entries from a saved backedge KNA that reference any node matching
    /// `should_remove_node` (directly or along `Unwrap()` chains).
    pub unsafe fn remove_backedge_nodes_if(this: *mut Self, mut should_remove_node: FunctionRef_2) {
        let mut is_wrapper = KnownNodeAspectsRemoveBackedgeNodesIfClosure_6 { _empty: 0 };
        let mut should_remove_slow = KnownNodeAspectsRemoveBackedgeNodesIfClosure_7 {
            should_remove_node: &raw mut should_remove_node,
            is_wrapper: &raw mut is_wrapper,
        };
        let mut should_remove = KnownNodeAspectsRemoveBackedgeNodesIfClosure_2 {
            is_wrapper: &raw mut is_wrapper,
            should_remove_slow: &raw mut should_remove_slow,
            should_remove_node: &raw mut should_remove_node,
        };
        let erase_loaded_properties =
            KnownNodeAspectsRemoveBackedgeNodesIfClosure_8 { should_remove: &raw mut should_remove };
        KnownNodeAspectsRemoveBackedgeNodesIfClosure_8::call(
            &raw const erase_loaded_properties,
            &raw mut (*this).loaded_properties,
        );
        KnownNodeAspectsRemoveBackedgeNodesIfClosure_8::call(
            &raw const erase_loaded_properties,
            &raw mut (*this).loaded_constant_properties,
        );
        KnaMapValueNodePtrValueNodePtrPair::erase_if::<KnownNodeAspectsRemoveBackedgeNodesIfClosure_4>(
            &raw mut (*this).loaded_tagged_keyed_properties,
            &mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_4 { should_remove: &raw mut should_remove },
        );
        let erase_context_slots =
            KnownNodeAspectsRemoveBackedgeNodesIfClosure_9 { should_remove: &raw mut should_remove };
        KnownNodeAspectsRemoveBackedgeNodesIfClosure_9::call(
            &raw const erase_context_slots,
            &raw mut (*this).loaded_context_constants,
        );
        KnownNodeAspectsRemoveBackedgeNodesIfClosure_9::call(
            &raw const erase_context_slots,
            &raw mut (*this).loaded_context_slots,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_6 {
    pub _empty: u8,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_6 {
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
            let phi = NodeBase::cast::<Phi>(&raw mut (*node).base.base);
            return !Phi::is_exception_phi(phi)
                && !(Phi::is_loop_phi(phi)
                    && MergePointInterpreterFrameState::is_resumable_loop(Phi::merge_state_mut(phi)));
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_7 {
    pub should_remove_node: *mut FunctionRef_2,
    pub is_wrapper: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_6,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut node: *mut ValueNode) -> bool {
        while !node.is_null() {
            if (*(*this).should_remove_node).call_2(node) {
                return true;
            }
            if KnownNodeAspectsRemoveBackedgeNodesIfClosure_6::call((*this).is_wrapper, node) {
                node = NodeBase::input_node(&raw mut (*node).base.base, 0);
            } else {
                return false;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_2 {
    pub is_wrapper: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_6,
    pub should_remove_slow: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_7,
    pub should_remove_node: *mut FunctionRef_2,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> bool {
        if node.is_null() {
            return false;
        }
        if KnownNodeAspectsRemoveBackedgeNodesIfClosure_6::call((*this).is_wrapper, node) {
            return KnownNodeAspectsRemoveBackedgeNodesIfClosure_7::call((*this).should_remove_slow, node);
        }
        (*(*this).should_remove_node).call_2(node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_8 {
    pub should_remove: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_2,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: *mut KnaMapValueNodePtrKnaMap) {
        KnaMapValueNodePtrKnaMap::erase_if_2::<KnownNodeAspectsRemoveBackedgeNodesIfClosure_3>(
            map,
            &mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_3 { should_remove: (*this).should_remove },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_3 {
    pub should_remove: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_2,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: PropertyKey, objects: *mut KnaMapValueNodePtrValueNodePtr) -> bool {
        KnaMapValueNodePtrValueNodePtr::erase_if::<KnownNodeAspectsRemoveBackedgeNodesIfClosure>(
            objects,
            &mut KnownNodeAspectsRemoveBackedgeNodesIfClosure { should_remove: (*this).should_remove },
        );
        KnaMapValueNodePtrValueNodePtr::empty(objects)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure {
    pub should_remove: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_2,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool {
        KnownNodeAspectsRemoveBackedgeNodesIfClosure_2::call((*this).should_remove, obj)
            || KnownNodeAspectsRemoveBackedgeNodesIfClosure_2::call((*this).should_remove, val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_4 {
    pub should_remove: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_2,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: *const pair<*mut ValueNode, *mut ValueNode>,
        val: *mut ValueNode,
    ) -> bool {
        KnownNodeAspectsRemoveBackedgeNodesIfClosure_2::call((*this).should_remove, (*key).first)
            || KnownNodeAspectsRemoveBackedgeNodesIfClosure_2::call((*this).should_remove, (*key).second)
            || KnownNodeAspectsRemoveBackedgeNodesIfClosure_2::call((*this).should_remove, val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_9 {
    pub should_remove: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_2,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: *mut KnaMapValueNodePtrValueNodePtrTuple) {
        KnaMapValueNodePtrValueNodePtrTuple::erase_if::<KnownNodeAspectsRemoveBackedgeNodesIfClosure_5>(
            map,
            &mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_5 { should_remove: (*this).should_remove },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_5 {
    pub should_remove: *mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_2,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const tuple_2<*mut ValueNode, i32>, val: *mut ValueNode) -> bool {
        KnownNodeAspectsRemoveBackedgeNodesIfClosure_2::call(
            (*this).should_remove,
            *get_t_0_tuple_2::<*mut ValueNode, i32>(key),
        ) || KnownNodeAspectsRemoveBackedgeNodesIfClosure_2::call((*this).should_remove, val)
    }
}

impl maglev_kna_map::Call_5<PropertyKey, KnaMapValueNodePtrValueNodePtr>
    for KnownNodeAspectsRemoveBackedgeNodesIfClosure_3
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: PropertyKey, objects: *mut KnaMapValueNodePtrValueNodePtr) -> bool {
        KnownNodeAspectsRemoveBackedgeNodesIfClosure_3::call(this, p1, objects)
    }
}

impl Call_5<*mut ValueNode, *mut ValueNode> for KnownNodeAspectsRemoveBackedgeNodesIfClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool {
        KnownNodeAspectsRemoveBackedgeNodesIfClosure::call(this, obj, val)
    }
}

pub trait Call_8<T>: Sized {
    unsafe fn call(this: *const Self, key: *const T, val: *mut ValueNode) -> bool;
}

impl Call_8<pair<*mut ValueNode, *mut ValueNode>> for KnownNodeAspectsRemoveBackedgeNodesIfClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const pair<*mut ValueNode, *mut ValueNode>, val: *mut ValueNode) -> bool {
        KnownNodeAspectsRemoveBackedgeNodesIfClosure_4::call(this, key, val)
    }
}

impl Call_8<tuple_2<*mut ValueNode, i32>> for KnownNodeAspectsRemoveBackedgeNodesIfClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const tuple_2<*mut ValueNode, i32>, val: *mut ValueNode) -> bool {
        KnownNodeAspectsRemoveBackedgeNodesIfClosure_5::call(this, key, val)
    }
}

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
                        let load_prev_ctxt = NodeBase::cast::<LoadContextSlotNoCells>(&raw mut (*context).base.base);
                        context = NodeBase::input(&raw mut (*load_prev_ctxt).base.base, 0).node();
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
                if InitialValue::source(NodeBase::cast::<InitialValue>(&raw mut (*context).base.base))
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
        if Self::mark_single_map_as_stale(this, StoreMap::value_input(node).node(), is_tracing_enabled) {
            return;
        }
        // TODO(olivf): Only invalidate nodes with the same type.
        Self::on_side_effect(this);
        if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
            basic_ostream::shl(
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
        if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
            basic_ostream::shl(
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
            KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2 { transition_sources };
        if Self::mark_maps_stale_if_any::<KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2>(
            this,
            &raw const maybe_aliases,
        ) {
            if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
                basic_ostream::shl(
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
        let const_it = KnaMapValueNodePtrKnaMap::find(&raw const (*this).loaded_properties, &PropertyKey::elements());
        if KnaMapConstIteratorValueNodePtrKnaMap::eq(
            &raw const const_it,
            &KnaMapValueNodePtrKnaMap::end(&raw const (*this).loaded_properties),
        ) || KnaMapValueNodePtrValueNodePtr::empty(
            &raw const (*KnaMapConstIteratorValueNodePtrKnaMap::arrow(&raw const const_it)).second,
        ) {
            return;
        }
        let it = KnaMapValueNodePtrKnaMap::find_mut(&raw mut (*this).loaded_properties, &PropertyKey::elements());
        let dropped_any = KnaMapValueNodePtrValueNodePtr::erase_if::<
            KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure,
        >(
            &raw mut (*it.arrow()).second,
            &mut KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure {
                this_: this,
                maybe_aliases: &raw mut maybe_aliases,
            },
        ) > 0;
        if dropped_any && ((*V8_FLAGS.p()).trace_maglev_kna.to_bool() && is_tracing_enabled) {
            basic_ostream::shl(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2 {
    pub transition_sources: *const ZoneVector<MapRef>,
}

impl KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        for source in rt::values(
            ZoneVector::<MapRef>::begin_const((*this).transition_sources),
            ZoneVector::<MapRef>::end_const((*this).transition_sources),
        ) {
            if ObjectRef::equals(&raw const source.base.base, map.base.base) {
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure {
    pub this_: *mut KnownNodeAspects,
    pub maybe_aliases: *mut KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2,
}

impl KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, p2: *const *mut ValueNode) -> bool {
        let info = KnownNodeAspects::try_get_info_with_fresh_maps((*this).this_, obj);
        if info.is_null() {
            return true;
        }
        let maps = NodeInfo::possible_maps(info);
        any_of_const_iterator::<KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2>(
            ZoneCompactSet::<MapRef>::begin(maps),
            ZoneCompactSet::<MapRef>::end(maps),
            *(*this).maybe_aliases,
        )
    }
}

impl minimize_command::Call<MapRef, bool, 0, (), 0>
    for KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, map: MapRef) -> bool {
        KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2::call(this, map)
    }
}

impl Call_10<*mut ValueNode, *mut ValueNode> for KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut ValueNode, p2: *const *mut ValueNode) -> bool {
        KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure::call(this, obj, p2)
    }
}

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
        if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() {
            basic_ostream::shl(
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
        KnaMapValueNodePtrKnaMap::clear(&raw mut (*this).loaded_properties);
        KnaMapValueNodePtrValueNodePtrPair::clear(&raw mut (*this).loaded_tagged_keyed_properties);
        KnaMapValueNodePtrValueNodePtrTuple::clear(&raw mut (*this).loaded_context_slots);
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
            KnaMapValueNodePtrKnaMap::new_copy(&raw const (*other).loaded_constant_properties);
        (*this).loaded_properties = KnaMapValueNodePtrKnaMap::new(&raw mut (*(*this).pool).loaded_property_pool);
        (*this).loaded_tagged_keyed_properties =
            KnaMapValueNodePtrValueNodePtrPair::new(&raw mut (*(*this).pool).tagged_keyed_pool);
        (*this).loaded_context_constants =
            KnaMapValueNodePtrValueNodePtrTuple::new_copy(&raw const (*other).loaded_context_constants);
        (*this).loaded_context_slots =
            KnaMapValueNodePtrValueNodePtrTuple::new(&raw mut (*(*this).pool).context_slots_pool);
        (*this).available_expressions =
            KnaMapAvailableExpression::new(&raw mut (*(*this).pool).available_expressions_pool);
        (*this).side_effects_require_invalidation = false;
        (*this).may_have_aliasing_contexts = ContextSlotLoadsAlias::Never;
        (*this).effect_epoch = (*other).effect_epoch;
        (*this).node_infos = KnaMapNodeInfo::new(&raw mut (*(*this).pool).node_infos_pool);
        (*this).virtual_objects = (*other).virtual_objects;
        if !(*other).side_effects_require_invalidation {
            KnaMapNodeInfo::assign(&raw mut (*this).node_infos, &raw const (*other).node_infos);
        } else if optimistic_initial_state
            && !(*loop_effects).unstable_aspects_cleared
            && !(*loop_effects).elements_kind_transitioned
        {
            KnaMapNodeInfo::assign(&raw mut (*this).node_infos, &raw const (*other).node_infos);
            (*this).side_effects_require_invalidation = (*other).side_effects_require_invalidation;
        } else {
            {
                let mut t = rt::room!(KnownNodeAspectsClosure_3);
                rt::temp!(t_2, KnaMapNodeInfo);
                KnaMapNodeInfo::construct(t_2.p(), &raw const (*other).node_infos, {
                    t = KnownNodeAspectsClosure_3 { _empty: 0 };
                    &raw mut t
                });
                KnaMapNodeInfo::assign_move(&raw mut (*this).node_infos, t_2.live());
            }
        }
        // LINT.IfChange(clone_for_loop_header)
        if optimistic_initial_state && !(*loop_effects).unstable_aspects_cleared {
            // IMPORTANT: Whatever we clone here needs to be checked for consistency
            // in when we try to terminate the loop in `is_compatible_with_loop_header`.
            if SetValueNodePtrZoneAllocator::empty(&raw const (*loop_effects).objects_written.base)
                && SetPropertyKey::empty(&raw const (*loop_effects).keys_cleared.base)
                && !(*loop_effects).elements_kind_transitioned
            {
                KnaMapValueNodePtrKnaMap::assign(
                    &raw mut (*this).loaded_properties,
                    &raw const (*other).loaded_properties,
                );
            } else {
                let mut filter =
                    LoopInvariantPropertyFilter::new(loop_effects, &raw const (*loop_effects).objects_written, this);
                KnaMapValueNodePtrKnaMap::assign(
                    &raw mut (*this).loaded_properties,
                    &raw const (*other).loaded_properties,
                );
                KnaMapValueNodePtrKnaMap::erase_if_2::<KnownNodeAspectsClosure_2>(
                    &raw mut (*this).loaded_properties,
                    &mut KnownNodeAspectsClosure_2 { filter: &raw mut filter },
                );
            }
            if SetValueNodePtrTupleZoneAllocator::empty(&raw const (*loop_effects).context_slot_written.base) {
                KnaMapValueNodePtrValueNodePtrTuple::assign(
                    &raw mut (*this).loaded_context_slots,
                    &raw const (*other).loaded_context_slots,
                );
            } else {
                let mut slot_written = IgnoreListCursorValueNode::new(&raw const (*loop_effects).context_slot_written);
                let mut begin = KnaMapValueNodePtrValueNodePtrTuple::begin(&raw const (*other).loaded_context_slots);
                let end = KnaMapValueNodePtrValueNodePtrTuple::end(&raw const (*other).loaded_context_slots);
                while KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne(&raw const begin, &raw const end) {
                    'next: {
                        let mut loaded = *KnaMapConstIteratorValueNodePtrValueNodePtrTuple::deref(&raw const begin);
                        if loaded.second.is_null() {
                            break 'next;
                        }
                        loaded.second = ValueNode::unwrap_identities(loaded.second);
                        if !IgnoreListCursorValueNode::contains(&raw mut slot_written, &raw const loaded.first) {
                            KnaMapValueNodePtrValueNodePtrTuple::emplace(
                                &raw mut (*this).loaded_context_slots,
                                &raw const loaded,
                            );
                        }
                    }
                    KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc(&raw mut begin);
                }
            }
            if !KnaMapValueNodePtrValueNodePtrTuple::empty(&raw const (*this).loaded_context_slots) {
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
        let mut begin = KnaMapAvailableExpression::begin(&raw const (*other).available_expressions);
        let end = KnaMapAvailableExpression::end(&raw const (*other).available_expressions);
        while KnaMapConstIteratorAvailableExpression::ne(&raw const begin, &raw const end) {
            let e = KnaMapConstIteratorAvailableExpression::deref(&raw const begin);
            if (*e).second.effect_epoch >= (*this).effect_epoch {
                KnaMapAvailableExpression::emplace(&raw mut (*this).available_expressions, e);
            }
            KnaMapConstIteratorAvailableExpression::inc(&raw mut begin);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClosure_3 {
    pub _empty: u8,
}

impl KnownNodeAspectsClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ValueNode, info: *mut NodeInfo) { NodeInfo::on_side_effect(info); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClosure_2 {
    pub filter: *mut LoopInvariantPropertyFilter,
}

impl KnownNodeAspectsClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        props_for_key: *mut KnaMapValueNodePtrValueNodePtr,
    ) -> bool {
        if !LoopInvariantPropertyFilter::start_key((*this).filter, key) {
            return true;
        }
        KnaMapValueNodePtrValueNodePtr::erase_if::<KnownNodeAspectsClosure>(
            props_for_key,
            &mut KnownNodeAspectsClosure { filter: (*this).filter },
        );
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClosure {
    pub filter: *mut LoopInvariantPropertyFilter,
}

impl KnownNodeAspectsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool {
        !LoopInvariantPropertyFilter::object_invariant((*this).filter, obj)
    }
}

pub trait Call_4: Sized {
    unsafe fn call(this: *const Self, p1: *mut ValueNode, info: *mut NodeInfo);
}

impl Call_4 for KnownNodeAspectsClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *mut ValueNode, info: *mut NodeInfo) {
        KnownNodeAspectsClosure_3::call(this, p1, info)
    }
}

impl maglev_kna_map::Call_5<PropertyKey, KnaMapValueNodePtrValueNodePtr> for KnownNodeAspectsClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: PropertyKey, props_for_key: *mut KnaMapValueNodePtrValueNodePtr) -> bool {
        KnownNodeAspectsClosure_2::call(this, key, props_for_key)
    }
}

impl Call_5<*mut ValueNode, *mut ValueNode> for KnownNodeAspectsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool {
        KnownNodeAspectsClosure::call(this, obj, val)
    }
}

impl KnownNodeAspects {
    /// If is_compatible_with_loop_header(other) returns true, it means that
    /// Merge(other) would not remove any information from `this`.
    /// LINT.IfChange(is_compatible_with_loop_header)
    pub unsafe fn is_compatible_with_loop_header(this: *const Self, loop_header: *const Self) -> bool {
        // Analysis state can change with loads.
        if !KnaMapValueNodePtrValueNodePtrTuple::empty(&raw const (*loop_header).loaded_context_slots)
            && !matches!(Self::may_have_aliasing_contexts(loop_header), ContextSlotLoadsAlias::Always)
            && Self::may_have_aliasing_contexts(loop_header) != Self::may_have_aliasing_contexts(this)
            && !matches!(Self::may_have_aliasing_contexts(this), ContextSlotLoadsAlias::Never)
        {
            if (*V8_FLAGS.p()).trace_maglev_loop_speeling.to_bool() {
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
                if (*V8_FLAGS.p()).trace_maglev_loop_speeling.to_bool() {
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
            if (*V8_FLAGS.p()).trace_maglev_loop_speeling.to_bool() {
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
            if (*V8_FLAGS.p()).trace_maglev_loop_speeling.to_bool() {
                print_str(cout.p(), c"KNA after loop has incompatible loaded_properties\n".as_ptr());
            }
            return false;
        }
        if !maybe_null_aspect_includes(
            &raw const (*loop_header).loaded_context_slots,
            &raw const (*this).loaded_context_slots,
            Some(same_value),
        ) {
            if (*V8_FLAGS.p()).trace_maglev_loop_speeling.to_bool() {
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

impl IsCompatibleWithLoopHeaderClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        a: *const KnaMapValueNodePtrValueNodePtr,
        b: *const KnaMapValueNodePtrValueNodePtr,
    ) -> bool {
        aspect_includes_value_node(a, b, Some(same_value))
    }
}

impl KnownNodeAspects {
    // LINT.ThenChange(:LoopInvariantFacts, :clone_for_loop_header)

    pub unsafe fn clear_aliased_context_slots_for(
        ret: *mut SmallZoneVectorValueNodePtrTuple,
        this: *mut Self,
        mut graph: *mut Graph,
        mut context: *mut ValueNode,
        mut offset: i32,
        mut value: *mut ValueNode,
    ) {
        SmallZoneVectorValueNodePtrTuple::construct::<{ INLINE_SIZE_8 }>(ret, Graph::zone(graph));
        Self::update_may_have_aliasing_contexts(
            this,
            Graph::broker(graph),
            JSHeapBroker::local_isolate(Graph::broker(graph)),
            context,
        );
        if matches!(Self::may_have_aliasing_contexts(this), ContextSlotLoadsAlias::Always) {
            KnaMapValueNodePtrValueNodePtrTuple::mutate_values::<ClearAliasedContextSlotsForClosure>(
                &raw mut (*this).loaded_context_slots,
                &mut ClearAliasedContextSlotsForClosure {
                    offset: &raw mut offset,
                    context: &raw mut context,
                    value: &raw mut value,
                    graph: &raw mut graph,
                    aliased_slots_: ret,
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearAliasedContextSlotsForClosure {
    pub offset: *mut i32,
    pub context: *mut *mut ValueNode,
    pub value: *mut *mut ValueNode,
    pub graph: *mut *mut Graph,
    pub aliased_slots_: *mut SmallZoneVectorValueNodePtrTuple,
}

impl ClearAliasedContextSlotsForClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const tuple_2<*mut ValueNode, i32>, cached_val: *mut *mut ValueNode) {
        let cached_offset = *get_value_node::<i32, 1>(key);
        let cached_context = *get_value_node::<*mut ValueNode, 0>(key);
        if cached_offset == *(*this).offset
            && cached_context != *(*this).context
            && *cached_val != *(*this).value
            && Graph::context_may_alias(*(*this).graph, cached_context, OptionalRef::<ScopeInfoRef>::new())
        {
            if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() {
                basic_ostream::shl(
                    print_str(
                        print_print_node(
                            print_str(
                                basic_ostream::shl_i32(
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
                                    *(*this).offset,
                                ),
                                c"] alias ".as_ptr(),
                            ),
                            &PrintNode::new(&raw const (**(*this).value).base.base, false, false),
                        ),
                        *RESET.p(),
                    ),
                    Some(endl),
                );
            }
            *cached_val = std::ptr::null_mut::<ValueNode>();
            SmallVectorValueNodePtrTupleZoneAllocator::push_back(
                (*this).aliased_slots_ as *mut SmallVectorValueNodePtrTupleZoneAllocator,
                *key,
            );
        }
    }
}

impl KnownNodeAspects {
    pub unsafe fn set_context_cached_value(
        this: *mut Self,
        context: *mut ValueNode,
        offset: i32,
        mut value: *mut ValueNode,
        assigned: MaybeAssignedFlag,
    ) -> bool {
        value = ValueNode::unwrap_identities(value);
        if matches!(assigned, MaybeAssignedFlag::NotAssigned) {
            let root_const = NodeBase::try_cast::<RootConstant, { NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>(
                &raw mut (*value).base.base,
            );
            if !root_const.is_null() {
                if matches!(RootConstant::index(root_const), RootIndex::TdzHoleValue) {
                    KnaMapValueNodePtrValueNodePtrTuple::erase(
                        &raw mut (*this).loaded_context_constants,
                        &tuple_2::<*mut ValueNode, i32>::with_u(context, offset),
                    );
                    return false;
                }
            }
        }
        let target_map: *mut KnaMapValueNodePtrValueNodePtrTuple =
            if matches!(assigned, MaybeAssignedFlag::MaybeAssigned) {
                &raw mut (*this).loaded_context_slots
            } else {
                &raw mut (*this).loaded_context_constants
            };
        let pair { first: it, second: inserted } = KnaMapValueNodePtrValueNodePtrTuple::insert(
            target_map,
            &PairValueNodePtrTuple::with_t1(tuple_2::<*mut ValueNode, i32>::with_u(context, offset), value),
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
        rt::local!(
            SmallZoneVectorValueNodePtrTuple,
            aliased_slots = Self::clear_aliased_context_slots_for(this, graph, context, offset, value)
        );
        let inserted_or_updated = Self::set_context_cached_value(this, context, offset, value, assigned);
        if !inserted_or_updated {
            (*ret).type_ = ContextStoreResultType::None;
            SmallZoneVectorValueNodePtrTuple::construct_move::<{ INLINE_SIZE_8 }>(
                &raw mut (*ret).aliased_slots,
                aliased_slots,
            );
            return;
        }
        (*ret).type_ = ContextStoreResultType::SetNewValue;
        SmallZoneVectorValueNodePtrTuple::construct_move::<{ INLINE_SIZE_8 }>(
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
                let mut old_map = (*NodeInfo::possible_maps(node_info)).at(0);
                let maybe_aliases = MarkSingleMapAsStaleClosure { old_map: &raw mut old_map };
                // Mark aliasing maps as stale.
                if Self::mark_maps_stale_if_any::<MarkSingleMapAsStaleClosure>(this, &raw const maybe_aliases) {
                    if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
                        basic_ostream::shl(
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkSingleMapAsStaleClosure {
    pub old_map: *mut MapRef,
}

impl MarkSingleMapAsStaleClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        ObjectRef::equals(&raw const map.base.base, (*(*this).old_map).base.base)
    }
}

impl minimize_command::Call<MapRef, bool, 0, (), 0> for MarkSingleMapAsStaleClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, map: MapRef) -> bool { MarkSingleMapAsStaleClosure::call(this, map) }
}

impl KnownNodeAspects {
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        print_str(
            print_str(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            basic_ostream::shl_bool(
                                print_str(
                                    basic_ostream::shl_u32(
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
        if !KnaMapNodeInfo::empty(&raw const (*this).node_infos) {
            print_str(
                print_str(print_str(print_str(os, *BOLD.p()), c"Node Infos:".as_ptr()), *RESET.p()),
                c"\n".as_ptr(),
            );
            let mut begin = KnaMapNodeInfo::begin(&raw const (*this).node_infos);
            let end = KnaMapNodeInfo::end(&raw const (*this).node_infos);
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
                    let print_alt = KnownNodeAspectsPrintClosure { first_alt: &raw mut first_alt, os };
                    KnownNodeAspectsPrintClosure::call(
                        &raw const print_alt,
                        c"tagged".as_ptr(),
                        AlternativeNodes::tagged(NodeInfo::alternative(info)),
                    );
                    KnownNodeAspectsPrintClosure::call(
                        &raw const print_alt,
                        c"int32".as_ptr(),
                        AlternativeNodes::int32(NodeInfo::alternative(info)),
                    );
                    KnownNodeAspectsPrintClosure::call(
                        &raw const print_alt,
                        c"truncated_int32_to_number".as_ptr(),
                        AlternativeNodes::truncated_int32_to_number(NodeInfo::alternative(info)),
                    );
                    KnownNodeAspectsPrintClosure::call(
                        &raw const print_alt,
                        c"float64".as_ptr(),
                        AlternativeNodes::float64(NodeInfo::alternative(info)),
                    );
                    KnownNodeAspectsPrintClosure::call(
                        &raw const print_alt,
                        c"holey_float64".as_ptr(),
                        AlternativeNodes::holey_float64(NodeInfo::alternative(info)),
                    );
                    KnownNodeAspectsPrintClosure::call(
                        &raw const print_alt,
                        c"checked_value".as_ptr(),
                        AlternativeNodes::checked_value(NodeInfo::alternative(info)),
                    );
                    print_str(os, c"}".as_ptr());
                }
                print_str(os, c"\n".as_ptr());
                KnaMapConstIteratorNodeInfo::inc(&raw mut begin);
            }
        }
        let print_properties = KnownNodeAspectsPrintClosure_2 { os };
        KnownNodeAspectsPrintClosure_2::call(
            &raw const print_properties,
            c"Loaded Constant Properties".as_ptr(),
            &raw const (*this).loaded_constant_properties,
        );
        KnownNodeAspectsPrintClosure_2::call(
            &raw const print_properties,
            c"Loaded Properties".as_ptr(),
            &raw const (*this).loaded_properties,
        );
        let print_context_slots = KnownNodeAspectsPrintClosure_3 { os };
        KnownNodeAspectsPrintClosure_3::call(
            &raw const print_context_slots,
            c"Loaded Context Constants".as_ptr(),
            &raw const (*this).loaded_context_constants,
        );
        KnownNodeAspectsPrintClosure_3::call(
            &raw const print_context_slots,
            c"Loaded Context Slots".as_ptr(),
            &raw const (*this).loaded_context_slots,
        );
        if !KnaMapAvailableExpression::empty(&raw const (*this).available_expressions) {
            print_str(
                print_str(print_str(print_str(os, *BOLD.p()), c"Available Expressions:".as_ptr()), *RESET.p()),
                c"\n".as_ptr(),
            );
            let mut begin = KnaMapAvailableExpression::begin(&raw const (*this).available_expressions);
            let end = KnaMapAvailableExpression::end(&raw const (*this).available_expressions);
            while KnaMapConstIteratorAvailableExpression::ne(&raw const begin, &raw const end) {
                let parts = KnaMapConstIteratorAvailableExpression::deref(&raw const begin);
                let hash = &raw const (*parts).first;
                let expr = &raw const (*parts).second;
                print_str(
                    basic_ostream::shl_u32(
                        print_str(
                            print_str(
                                print_print_node_label(
                                    print_str(
                                        print_str(
                                            print_str(
                                                basic_ostream::shl_2(
                                                    basic_ostream::shl_u32(
                                                        basic_ostream::shl_2(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsPrintClosure {
    pub first_alt: *mut bool,
    pub os: *mut basic_ostream,
}

impl KnownNodeAspectsPrintClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, alt_node: *mut ValueNode) {
        if !alt_node.is_null() {
            if !*(*this).first_alt {
                print_str((*this).os, c", ".as_ptr());
            }
            *(*this).first_alt = false;
            print_str(
                print_print_node_label(
                    print_str(print_str(print_str((*this).os, name), c": ".as_ptr()), *GREEN.p()),
                    &PrintNodeLabel::new(&raw const (*alt_node).base.base),
                ),
                *RESET.p(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsPrintClosure_2 {
    pub os: *mut basic_ostream,
}

impl KnownNodeAspectsPrintClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, label: *const i8, properties: *const KnaMapValueNodePtrKnaMap) {
        if KnaMapValueNodePtrKnaMap::empty(properties) {
            return;
        }
        print_str(
            print_str(print_str(print_str(print_str((*this).os, *BOLD.p()), label), c":".as_ptr()), *RESET.p()),
            c"\n".as_ptr(),
        );
        let mut begin = KnaMapValueNodePtrKnaMap::begin(properties);
        let end = KnaMapValueNodePtrKnaMap::end(properties);
        while KnaMapConstIteratorValueNodePtrKnaMap::ne(&raw const begin, &raw const end) {
            let parts = KnaMapConstIteratorValueNodePtrKnaMap::deref(&raw const begin);
            let key = &raw const (*parts).first;
            let map = &raw const (*parts).second;
            print_str(
                print_str(
                    print_property_key(print_str(print_str((*this).os, c"  - ".as_ptr()), *YELLOW.p()), *key),
                    *RESET.p(),
                ),
                c": { ".as_ptr(),
            );
            let mut is_first = true;
            let mut begin_2 = KnaMapValueNodePtrValueNodePtr::begin(map);
            let end_2 = KnaMapValueNodePtrValueNodePtr::end(map);
            while KnaMapConstIteratorValueNodePtrValueNodePtr::ne(&raw const begin_2, &raw const end_2) {
                let parts_2 = KnaMapConstIteratorValueNodePtrValueNodePtr::deref(&raw const begin_2);
                let object = &raw const (*parts_2).first;
                let value = &raw const (*parts_2).second;
                if !is_first {
                    print_str((*this).os, c", ".as_ptr());
                }
                is_first = false;
                print_str(
                    print_print_node_label(
                        print_str(
                            print_str(
                                print_str(
                                    print_print_node_label(
                                        print_str((*this).os, *GREEN.p()),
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
                KnaMapConstIteratorValueNodePtrValueNodePtr::inc(&raw mut begin_2);
            }
            print_str((*this).os, c" }\n".as_ptr());
            KnaMapConstIteratorValueNodePtrKnaMap::inc(&raw mut begin);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsPrintClosure_3 {
    pub os: *mut basic_ostream,
}

impl KnownNodeAspectsPrintClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, label: *const i8, slots: *const KnaMapValueNodePtrValueNodePtrTuple) {
        if KnaMapValueNodePtrValueNodePtrTuple::empty(slots) {
            return;
        }
        print_str(
            print_str(print_str(print_str(print_str((*this).os, *BOLD.p()), label), c":".as_ptr()), *RESET.p()),
            c"\n".as_ptr(),
        );
        let mut begin = KnaMapValueNodePtrValueNodePtrTuple::begin(slots);
        let end = KnaMapValueNodePtrValueNodePtrTuple::end(slots);
        while KnaMapConstIteratorValueNodePtrValueNodePtrTuple::ne(&raw const begin, &raw const end) {
            'next: {
                let parts = KnaMapConstIteratorValueNodePtrValueNodePtrTuple::deref(&raw const begin);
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
                                    basic_ostream::shl_i32(
                                        print_str(
                                            print_str(
                                                print_print_node_label(
                                                    print_str(print_str((*this).os, c"  - ".as_ptr()), *GREEN.p()),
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
            KnaMapConstIteratorValueNodePtrValueNodePtrTuple::inc(&raw mut begin);
        }
    }
}

pub unsafe fn print_known_node_aspects(os: *mut basic_ostream, aspects: *const KnownNodeAspects) -> *mut basic_ostream {
    KnownNodeAspects::print(aspects, os);
    os
}

impl PrintOpcode<*const KnownNodeAspects> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, aspects: *const KnownNodeAspects) -> Self { print_known_node_aspects(os, aspects) }
}
