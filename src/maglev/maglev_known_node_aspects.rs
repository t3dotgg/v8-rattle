// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-known-node-aspects.cc, src/maglev/maglev-known-node-aspects.h

use std::marker::PhantomData;
use crate::builtin_definitions::builtin;
use crate::imports::cout;
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::tuple;
use crate::lib::algorithm::{any_of_2, any_of_4};
use crate::lib::array::{array, array_0_2, eq};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::memory::{NewWith3Values, unique_ptr};
use crate::lib::optional::{
    OptionalDestructBaseTrue, OptionalLoopInvariantPropertyFilter, OptionalMoveBaseValueNodeTuple,
    OptionalStorageBaseValueNodeTuple, __optional_storage_base, optional,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::tuple::{
    TupleCompareEqualI32, TupleI32NodeType, eq_assert_condition_abort_reason, eq_assert_condition_deoptimize_reason,
    eq_check_type, eq_i32_deoptimize_reason, eq_i32_maybe_assigned_flag, eq_register, forward_as_tuple,
    forward_as_tuple_2, forward_as_tuple_with_2_args, forward_as_tuple_with_4_args, forward_as_tuple_with_arg,
    get_copy_i32_0, get_copy_i32_1, get_value_node, tuple_0, tuple_1, tuple_1_2, tuple_1_4, tuple_2, tuple_3, tuple_4,
    tuple_6,
};
use crate::lib::utility::{PairKnaMapIterator_3, make_pair, pair};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check, check_3, check_not_null, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::UpdateTypeOnContradiction;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{ExternalArrayType, MaybeAssignedFlag, TypedArrayAccessMode};
use crate::src::common::operation::Operation;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, ObjectData, OptionalMapRef,
    OptionalScopeInfoRef, WeakHomomorphicFixedArrayRef, ZoneCompactSetTraitsMapRef,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::operator::OpShl;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::algorithm::{find_const_iterator, find_map_ref};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::copies::lib::tuple::{
    TupleBool, TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode, TupleCheckType, TupleDeoptimizeReason,
    TupleElementsKind, TupleFloat64, TupleFloat64RoundKind, TupleHeapObjectRef, TupleIeee754Function,
    TupleIeee754Function_2, TupleInternalizedStringRef, TupleLiteralFlag, TupleLoadType, TupleMapRef, TupleNameRef,
    TupleNumberConversionMode, TupleObjectConversion, TupleOperation, TupleStringEqualInputMode,
    TupleTypedArrayAccessMode, cmp_value_node, eq_js_typed_array_ref_ref, eq_value_node,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::{maglev_kna_map, maglev_reducer};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{PrintNode, PrintNodeLabel, print_print_node, print_print_node_label};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{
    AssertCondition, AssertInt32, AssertPeeled, AssumeMap, BigIntBinaryOperation, BigIntCompare,
    BuiltinStringPrototypeCharCodeOrCodePointAt, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CallBuiltin,
    CheckDetectableCallable, CheckDynamicValue, CheckFloat64SameValue, CheckHomomorphicMap, CheckInstanceType,
    CheckInt32Condition, CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined, CheckMaglevType,
    CheckMapsWithAlreadyLoadedMap, CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNumber, CheckString,
    CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckType, CheckTypedArrayValid, CheckValue,
    CheckValueEqualsInt32, CheckValueEqualsString, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedObjectToIndex, EnsureWritableFastElements, Float64Compare,
    Float64Ieee754Binary, Float64Ieee754BinaryIeee754Function, Float64Ieee754Unary, Float64Ieee754UnaryIeee754Function,
    Float64Round, Float64RoundKind, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToTagged,
    GetContinuationPreservedEmbedderData, HoleyFloat64ToTagged, InitialValue, Int32Compare, Int32ToBoolean,
    Int32ToNumber, IntPtrToBoolean, IsArrayLength, LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength,
    LoadDataViewDataPointer, LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement,
    LoadDoubleTypedArrayElement, LoadFixedArrayElement, LoadFloat64, LoadInt32, LoadInt32DataViewElement,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField, LoadType,
    LoadTypedArrayLength, LoadUint32DataViewElement, LoadUnsignedIntConstantTypedArrayElement,
    LoadUnsignedIntTypedArrayElement, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, Node, NodeBase,
    NumberConversionMode, Opcode, Phi, PropertyKey, RestLength, RootConstant, StoreMap, StringEqual,
    StringEqualInputMode, TestTypeOf, TestUndetectable, ThrowReferenceErrorIfTdzHole, ToBoolean, ToBooleanLogicalNot,
    TransitionElementsKind, TransitionElementsKindOrCheckMap, TruncateCheckedNumberOrOddballToInt32,
    TruncateUnsafeNumberOrOddballToInt32, UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64,
    UseRepresentation, ValueNode, VirtualObjectList, print_property_key,
};
use crate::src::maglev::maglev_kna_map::{
    DefaultMergeFunc, KnaMap, KnaMapConstIteratorNodeInfo, KnaMapIterator, KnaMapPoolAvailableExpression,
    KnaMapPoolNodeInfo, KnaMapPoolValueNode, KnaMapPoolValueNodeKnaMap, KnaMapPoolValueNodePair,
    KnaMapPoolValueNodeTuple, KnaMapPropertyKey, KnaMapValueNodePair, KnaMapValueNodeTuple, NeverKeepLhsOnly,
};
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIsVariant, empty_node_type, intersect_type, is_empty_node_type, is_instance_of_node_type,
    node_type, node_type_can_be, node_type_is, node_type_is_smi, node_type_may_be_null_or_undefined, print_node_type,
    static_type_for_map, union_type,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{
    FindExpression, FindExpressionWith2Args, FindExpressionWithArgs,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::{Brief, ObjectConversion, print_brief};
use crate::src::objects::property_details::PropertyConstness;
use crate::src::roots::roots::RootIndex;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone_compact_set;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneAbslFlatHashMapPhi, ZoneSet, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetPhiFlatHashMapPolicy, ne_const_iterator,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::maglev::maglev_ir::ValueRepresentation, src::objects::contexts::Context, src::objects::contexts::ContextField,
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
    pub store: array<Ptr<ValueNode>, 6>,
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
    pub unsafe fn new() -> Self {
        let this = Self { store: rt::room!(array<Ptr<ValueNode>, 6>) };
        this.store.fill(Ptr::to(&mut Ptr::null()));
        this
    }

    #[inline]
    pub unsafe fn d_check_alternative_overwrite(
        kind: AlternativeNodesKind,
        old_alt: Ptr<ValueNode>,
        new_alt: Ptr<ValueNode>,
    ) {
    }

    #[inline]
    pub unsafe fn checked_value(&self) -> Ptr<ValueNode> {
        if (*self.store.index(AlternativeNodesKind::CheckedValue as usize)).is_null() {
            return Ptr::null();
        }
        (*self.store.index(AlternativeNodesKind::CheckedValue as usize)).unwrap_identities_mut()
    }

    #[inline]
    pub unsafe fn float64(&self) -> Ptr<ValueNode> {
        if (*self.store.index(AlternativeNodesKind::Float64 as usize)).is_null() {
            return Ptr::null();
        }
        (*self.store.index(AlternativeNodesKind::Float64 as usize)).unwrap_identities_mut()
    }

    #[inline]
    pub unsafe fn get_or_set_int32(&self, create: impl Fn() -> Ptr<ValueNode> + Copy) -> Ptr<ValueNode> {
        let existing_alt = self.int32();
        if !existing_alt.is_null() {
            return existing_alt;
        }
        let new_alt: Ptr<ValueNode> = create();
        if !new_alt.is_null() {
            return self.set_int32(new_alt);
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn holey_float64(&self) -> Ptr<ValueNode> {
        if (*self.store.index(AlternativeNodesKind::HoleyFloat64 as usize)).is_null() {
            return Ptr::null();
        }
        (*self.store.index(AlternativeNodesKind::HoleyFloat64 as usize)).unwrap_identities_mut()
    }

    #[inline]
    pub unsafe fn int32(&self) -> Ptr<ValueNode> {
        if (*self.store.index(AlternativeNodesKind::Int32 as usize)).is_null() {
            return Ptr::null();
        }
        (*self.store.index(AlternativeNodesKind::Int32 as usize)).unwrap_identities_mut()
    }

    #[inline]
    pub unsafe fn set_checked_value(&self, val: Ptr<ValueNode>) -> Ptr<ValueNode> {
        rt::dcheck!(matches!(val.value_representation(), ValueRepresentation::Tagged));
        Self::d_check_alternative_overwrite(AlternativeNodesKind::CheckedValue, self.checked_value(), val);
        let p = self.store.index_mut(AlternativeNodesKind::CheckedValue as usize);
        *p.m() = val;
        *p
    }

    #[inline]
    pub unsafe fn set_float64(&self, val: Ptr<ValueNode>) -> Ptr<ValueNode> {
        rt::dcheck!(matches!(val.value_representation(), ValueRepresentation::Float64));
        Self::d_check_alternative_overwrite(AlternativeNodesKind::Float64, self.float64(), val);
        let p = self.store.index_mut(AlternativeNodesKind::Float64 as usize);
        *p.m() = val;
        *p
    }

    #[inline]
    pub unsafe fn set_holey_float64(&self, val: Ptr<ValueNode>) -> Ptr<ValueNode> {
        rt::dcheck!(matches!(val.value_representation(), ValueRepresentation::HoleyFloat64));
        Self::d_check_alternative_overwrite(AlternativeNodesKind::HoleyFloat64, self.holey_float64(), val);
        let p = self.store.index_mut(AlternativeNodesKind::HoleyFloat64 as usize);
        *p.m() = val;
        *p
    }

    #[inline]
    pub unsafe fn set_int32(&self, val: Ptr<ValueNode>) -> Ptr<ValueNode> {
        rt::dcheck!(matches!(val.value_representation(), ValueRepresentation::Int32));
        Self::d_check_alternative_overwrite(AlternativeNodesKind::Int32, self.int32(), val);
        let p = self.store.index_mut(AlternativeNodesKind::Int32 as usize);
        *p.m() = val;
        *p
    }

    #[inline]
    pub unsafe fn set_tagged(&self, val: Ptr<ValueNode>) -> Ptr<ValueNode> {
        rt::dcheck!(matches!(val.value_representation(), ValueRepresentation::Tagged));
        Self::d_check_alternative_overwrite(AlternativeNodesKind::Tagged, self.tagged(), val);
        let p = self.store.index_mut(AlternativeNodesKind::Tagged as usize);
        *p.m() = val;
        *p
    }

    #[inline]
    pub unsafe fn set_truncated_int32_to_number(&self, val: Ptr<ValueNode>) -> Ptr<ValueNode> {
        rt::dcheck!(matches!(val.value_representation(), ValueRepresentation::Int32));
        Self::d_check_alternative_overwrite(
            AlternativeNodesKind::TruncatedInt32ToNumber,
            self.truncated_int32_to_number(),
            val,
        );
        let p = self.store.index_mut(AlternativeNodesKind::TruncatedInt32ToNumber as usize);
        *p.m() = val;
        *p
    }

    #[inline]
    pub unsafe fn tagged(&self) -> Ptr<ValueNode> {
        if (*self.store.index(AlternativeNodesKind::Tagged as usize)).is_null() {
            return Ptr::null();
        }
        (*self.store.index(AlternativeNodesKind::Tagged as usize)).unwrap_identities_mut()
    }

    #[inline]
    pub unsafe fn truncated_int32_to_number(&self) -> Ptr<ValueNode> {
        if (*self.store.index(AlternativeNodesKind::TruncatedInt32ToNumber as usize)).is_null() {
            return Ptr::null();
        }
        (*self.store.index(AlternativeNodesKind::TruncatedInt32ToNumber as usize)).unwrap_identities_mut()
    }

    #[inline]
    pub unsafe fn get(&self, repr: UseRepresentation) -> Ptr<ValueNode> {
        match repr {
            UseRepresentation::Tagged | UseRepresentation::TaggedForNumberToString => self.tagged(),
            UseRepresentation::Int32 => self.int32(),
            UseRepresentation::TruncatedInt32 => self.truncated_int32_to_number(),
            UseRepresentation::Float64 => self.float64(),
            UseRepresentation::HoleyFloat64 => self.holey_float64(),
            UseRepresentation::Uint32 | UseRepresentation::NonTruncated => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_none(&self) -> bool { eq(self.store.p(), Ptr::to(&mut Self::new().store)) }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { eq(self.store.p(), other.store.p()) }

    #[inline]
    pub unsafe fn merge_with(&self, other: Ptr<Self>) {
        for i in 0..AlternativeNodesKind::NumberOfAlternatives as usize {
            if !(*self.store.index_mut(i)).is_null() && *self.store.index_mut(i) != *other.store.index(i) {
                *self.store.index_mut(i).m() = Ptr::null();
            }
        }
    }

    /// Fills in alternatives we don't have from `other`. Only valid when both
    /// alternative sets describe the same underlying value.
    #[inline]
    pub unsafe fn fill_missing_from(&self, other: Ptr<Self>) {
        for i in 0..AlternativeNodesKind::NumberOfAlternatives as usize {
            if (*self.store.index_mut(i)).is_null() {
                *self.store.index_mut(i).m() = *other.store.index(i);
            }
        }
    }
}

impl NodeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: node_type::UNKNOWN,
            any_map_is_unstable: false,
            maps_are_stale: false,
            possible_maps_are_known: false,
            possible_maps: ZoneCompactSet::new(),
            alternative: AlternativeNodes::new(),
        }
    }

    #[inline]
    pub unsafe fn type_(&self) -> NodeType { self.type_ }

    #[inline]
    pub unsafe fn set_type(&self, type_: NodeType) { self.m().type_ = type_; }

    #[inline]
    pub unsafe fn intersect_type(&self, other: NodeType) -> NodeType {
        self.m().type_ = intersect_type(self.type_, other);
        self.type_
    }

    #[inline]
    pub unsafe fn union_type(&self, other: NodeType) -> NodeType {
        self.m().type_ = union_type(self.type_, other);
        self.type_
    }

    #[inline]
    pub unsafe fn alternative(&self) -> Ptr<AlternativeNodes> { self.alternative.p() }

    #[inline]
    pub unsafe fn alternative_mut(&self) -> Ptr<AlternativeNodes> { self.alternative.p() }

    #[inline]
    pub unsafe fn no_info_available(&self) -> bool {
        self.type_ == node_type::UNKNOWN && self.alternative.has_none() && !self.possible_maps_are_known
    }

    #[inline]
    pub unsafe fn is_smi(&self) -> bool { node_type_is_smi(self.type_, NodeTypeIsVariant::AllowNone) }

    /// Mutate this node info by merging in another node info, with the result
    /// being a node info that is the subset of information valid in both inputs.
    #[inline]
    pub unsafe fn merge_with(&self, other: Ptr<Self>, zone: Ptr<Zone>, side_effects_require_invalidation: Ptr<bool>) {
        self.alternative.merge_with(other.alternative.p());
        self.merge_type_and_maps(other, zone, side_effects_require_invalidation);
    }

    #[inline]
    pub unsafe fn merge_type_and_maps(
        &self,
        other: Ptr<Self>,
        zone: Ptr<Zone>,
        side_effects_require_invalidation: Ptr<bool>,
    ) {
        self.union_type(other.type_);
        if self.possible_maps_are_known {
            if other.possible_maps_are_known {
                // Map sets are the set of _possible_ maps, so on a merge we need to
                // _union_ them together (i.e. intersect the set of impossible maps).
                self.possible_maps.union_(other.possible_maps.p(), zone);
                // If either path is stale, the result is stale.
                self.m().maps_are_stale = self.maps_are_stale || other.maps_are_stale;
            } else {
                self.possible_maps.clear();
                self.m().possible_maps_are_known = false;
                self.m().maps_are_stale = false;
            }
        }
        self.m().any_map_is_unstable =
            self.possible_maps_are_known && (self.any_map_is_unstable || other.any_map_is_unstable);
        if self.any_map_is_unstable && !self.maps_are_stale {
            *side_effects_require_invalidation.m() = true;
        }
    }

    /// Combines info from `other`, which (after key-normalization) describes the
    /// same underlying value as `this`. Every fact in either entry is valid, so we
    /// keep the most precise type and the union of conversion alternatives.
    /// TODO(victorgomes): also union possible_maps on collision (needs a zone).
    #[inline]
    pub unsafe fn combine_same_value_from(&self, other: Ptr<Self>) {
        self.intersect_type(other.type_);
        self.alternative.fill_missing_from(other.alternative.p());
    }

    /// Takes over the type and the possible maps of `other`, but not its
    /// alternatives. Used for phis, which on one of their incoming edges have the
    /// same value as the input for that edge, but only on that edge.
    #[inline]
    pub unsafe fn set_type_and_maps_from(&self, other: Ptr<Self>) {
        self.m().type_ = other.type_;
        self.m().any_map_is_unstable = other.any_map_is_unstable;
        self.m().maps_are_stale = other.maps_are_stale;
        self.m().possible_maps_are_known = other.possible_maps_are_known;
        self.m().possible_maps = other.possible_maps;
    }

    #[inline]
    pub unsafe fn on_side_effect(&self) {
        if self.any_map_is_unstable {
            self.m().maps_are_stale = true;
        }
    }

    #[inline]
    pub unsafe fn mark_maps_stale_if_any_closure(&self, condition: impl Fn(MapRef) -> bool + Copy) -> bool {
        if !self.any_map_is_unstable {
            return false;
        }
        let begin = self.possible_maps.begin();
        let end = self.possible_maps.end();
        while begin.ne(end) {
            let map = begin.deref();
            if condition(map) {
                self.m().maps_are_stale = true;
                return true;
            }
            begin.inc();
        }
        false
    }

    #[inline]
    pub unsafe fn mark_maps_stale_if_any_clear_unstable_node_aspects_for_elements_transition_closure(
        &self,
        condition: Ptr<KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure>,
    ) -> bool {
        if !self.any_map_is_unstable {
            return false;
        }
        let begin = self.possible_maps.begin();
        let end = self.possible_maps.end();
        while begin.ne(end) {
            let map = begin.deref();
            if condition.call(map) {
                self.m().maps_are_stale = true;
                return true;
            }
            begin.inc();
        }
        false
    }

    #[inline]
    pub unsafe fn possible_maps_are_known(&self) -> bool { self.possible_maps_are_known }

    #[inline]
    pub unsafe fn possible_maps(&self) -> Ptr<ZoneCompactSet<MapRef>> {
        // If !possible_maps_are_known then every map is possible and using the
        // (probably empty) possible_maps set is definitely wrong.
        check!(self.possible_maps_are_known, c"possible_maps_are_known_");
        self.possible_maps.p()
    }

    #[inline]
    pub unsafe fn set_possible_maps(
        &self,
        possible_maps: Ptr<ZoneCompactSet<MapRef>>,
        any_map_is_unstable: bool,
        possible_type: NodeType,
        broker: Ptr<JSHeapBroker>,
        known_node_aspects: Ptr<KnownNodeAspects>,
    ) -> bool {
        if V8_FLAGS.trace_maglev_kna.to_value() {
            Self::trace_set_possible_maps(known_node_aspects, self.p(), possible_maps);
        }
        self.m().possible_maps = *possible_maps;
        self.m().possible_maps_are_known = true;
        self.m().any_map_is_unstable = any_map_is_unstable;
        self.m().maps_are_stale = false;
        self.intersect_type(possible_type);
        !is_empty_node_type(self.type_)
    }

    /// "Stale" means that 1. we've seen unstable maps, and 2. a side effect may
    /// have occurred in the meantime.
    #[inline]
    pub unsafe fn mark_fresh(&self) { self.m().maps_are_stale = false; }

    #[inline]
    pub unsafe fn maps_are_stale(&self) -> bool { self.maps_are_stale }

    /// Objects with "unstable" maps may transition and thus need protection with
    /// map checks. (Objects with "stable" maps invalidate compilation
    /// dependencies when transitioning.)
    #[inline]
    pub unsafe fn any_map_is_unstable(&self) -> bool { self.any_map_is_unstable }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.type_ == other.type_
            && (self.any_map_is_unstable == other.any_map_is_unstable
                && (self.maps_are_stale == other.maps_are_stale
                    && (self.possible_maps_are_known == other.possible_maps_are_known
                        && (zone_compact_set::eq(self.possible_maps, other.possible_maps)
                            && self.alternative.eq(other.alternative.p())))))
    }
}

rt::forward!(NodeInfo as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects {
    pub pool: Ptr<KNAPool>,
    /// Valid across side-effecting calls, as long as we install a dependency.
    pub loaded_constant_properties: KnaMapPropertyKey,
    /// Flushed after side-effecting calls.
    pub loaded_properties: KnaMapPropertyKey,
    pub loaded_tagged_keyed_properties: KnaMapValueNodePair,
    /// Unconditionally valid across side-effecting calls.
    pub loaded_context_constants: KnaMapValueNodeTuple,
    /// Flushed after side-effecting calls.
    pub loaded_context_slots: KnaMapValueNodeTuple,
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
    pub node_infos: KnaMap<Ptr<ValueNode>, NodeInfo, 8, 9>,
    pub virtual_objects: VirtualObjectList,
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.node_infos.destroy();
        self.available_expressions.destroy();
        self.loaded_context_slots.destroy();
        self.loaded_context_constants.destroy();
        self.loaded_tagged_keyed_properties.destroy();
        self.loaded_properties.destroy();
        self.loaded_constant_properties.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableExpression {
    pub node: Ptr<NodeBase>,
    pub effect_epoch: u32,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextStoreResult {
    pub type_: ContextStoreResultType,
    pub aliased_slots: SmallZoneVector<tuple_3<Ptr<ValueNode>>, 8>,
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
    pub zone: Ptr<Zone>,
    pub free_kna: Ptr<FreeKna>,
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
    pub next: Ptr<FreeKna>,
}

impl KNAPool {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.m().free_kna = Ptr::null();
        self.m().node_infos_pool = KnaMapPoolNodeInfo::new(zone);
        self.m().property_object_pool = KnaMapPoolValueNode::new(zone);
        self.m().loaded_property_pool = KnaMapPoolValueNodeKnaMap::new(zone);
        self.m().tagged_keyed_pool = KnaMapPoolValueNodePair::new(zone);
        self.m().context_slots_pool = KnaMapPoolValueNodeTuple::new(zone);
        self.m().available_expressions_pool = KnaMapPoolAvailableExpression::new(zone);
    }

    #[inline]
    pub unsafe fn make_bool(
        &self,
        args: Ptr<KnownNodeAspects>,
        args_2: Ptr<bool>,
        args_3: Ptr<Ptr<LoopEffects>>,
    ) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        let mem: Ptr<rt::c_void>;
        if !self.free_kna.is_null() {
            mem = self.free_kna.cast();
            self.m().free_kna = self.free_kna.next;
        } else {
            mem = self.zone.allocate(size_of::<KnownNodeAspects>());
        }
        let p = mem.cast::<KnownNodeAspects>();
        p.construct_with_other(args, *args_2, *args_3);
        unique_ptr::with_ptr(p)
    }

    #[inline]
    pub unsafe fn make_known_node_aspects(
        &self,
        args: Ptr<KnownNodeAspects>,
    ) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        let mem: Ptr<rt::c_void>;
        if !self.free_kna.is_null() {
            mem = self.free_kna.cast();
            self.m().free_kna = self.free_kna.next;
        } else {
            mem = self.zone.allocate(size_of::<KnownNodeAspects>());
        }
        let p = mem.cast::<KnownNodeAspects>();
        p.construct_copy(args);
        unique_ptr::with_ptr(p)
    }

    #[inline]
    pub unsafe fn make_kna_pool(&self, args: Ptr<Ptr<Self>>) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        let mem: Ptr<rt::c_void>;
        if !self.free_kna.is_null() {
            mem = self.free_kna.cast();
            self.m().free_kna = self.free_kna.next;
        } else {
            mem = self.zone.allocate(size_of::<KnownNodeAspects>());
        }
        let p = mem.cast::<KnownNodeAspects>();
        p.construct(*args);
        unique_ptr::with_ptr(p)
    }

    #[inline]
    pub unsafe fn free(&self, kna: Ptr<KnownNodeAspects>) {
        const { assert!(size_of::<KnownNodeAspects>() >= size_of::<FreeKna>()) };
        const { assert!(align_of::<KnownNodeAspects>() >= align_of::<FreeKna>()) };
        const { assert!(align_of::<KnownNodeAspects>() <= 8) };
        self.m().free_kna = rt::new_at(kna.cast::<FreeKna>(), FreeKna { next: self.free_kna });
    }
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn on_side_effect(&self) {
        // A side effect could change existing objects' maps. For stable maps we
        // know this hasn't happened (because we added a dependency on the maps
        // staying stable and therefore not possible to transition away from), but
        // we can no longer assume that objects with unstable maps still have the
        // same map. Unstable maps can also transition to stable ones, so we have to
        // clear _all_ maps for a node if it had _any_ unstable map.
        if !self.side_effects_require_invalidation {
            return;
        }
        self.node_infos.mutate_values::<Ptr<ValueNode>>(|_: Ptr<ValueNode>, info: Ptr<NodeInfo>| {
            info.on_side_effect();
        });
        self.m().side_effects_require_invalidation = false;
    }

    #[inline]
    pub unsafe fn mark_maps_stale_if_any_closure(&self, condition: impl Fn(MapRef) -> bool + Copy) -> bool {
        if !self.side_effects_require_invalidation {
            return false;
        }
        let mut any_stale = false;
        self.node_infos.mutate_values::<Ptr<ValueNode>>({
            let any_stale = any_stale.p();
            move |_: Ptr<ValueNode>, info: Ptr<NodeInfo>| {
                *any_stale.m() |= info.mark_maps_stale_if_any_closure(condition);
            }
        });
        any_stale
    }

    #[inline]
    pub unsafe fn mark_maps_stale_if_any_clear_unstable_node_aspects_for_elements_transition_closure(
        &self,
        condition: Ptr<KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure>,
    ) -> bool {
        if !self.side_effects_require_invalidation {
            return false;
        }
        let mut any_stale = false;
        self.node_infos.mutate_values::<Ptr<ValueNode>>({
            let any_stale = any_stale.p();
            move |_: Ptr<ValueNode>, info: Ptr<NodeInfo>| {
                *any_stale.m() |=
                    info.mark_maps_stale_if_any_clear_unstable_node_aspects_for_elements_transition_closure(condition);
            }
        });
        any_stale
    }

    #[inline]
    pub unsafe fn clear_available_expressions(&self) { self.available_expressions.clear(); }

    /// Returned `NodeInfo*` pointers (from `try_get_info_for`,
    /// `try_get_mutable_info_for`, and `get_or_create_info_for`) point directly into
    /// `node_infos` storage and are invalidated by any subsequent insertion,
    /// erasure, merge, or `Clone()` on this `KnownNodeAspects` (including emitted
    /// IR nodes that trigger `MarkPossibleSideEffect`).
    #[inline]
    pub unsafe fn try_get_info_for(&self, node: Ptr<ValueNode>) -> Ptr<NodeInfo> {
        let mut info_it = self.find_info(node);
        if !self.is_valid_const_iterator(info_it.p()) {
            return Ptr::null();
        }
        info_it.arrow().second.p()
    }

    #[inline]
    pub unsafe fn try_get_mutable_info_for(&self, node: Ptr<ValueNode>) -> Ptr<NodeInfo> {
        let info_it = self.find_info_mut(node);
        if !self.is_valid(info_it) {
            return Ptr::null();
        }
        info_it.second.p()
    }

    /// Slow linear lookup, for debug code only.
    #[inline]
    pub unsafe fn find_node(&self, info: Ptr<NodeInfo>) -> Ptr<ValueNode> {
        let begin = self.node_infos.begin();
        let end = self.node_infos.end();
        while begin.ne(end.p()) {
            let pair = begin.deref();
            if pair.second.p() == info {
                return pair.first;
            }
            begin.inc();
        }
        Ptr::null()
    }

    /// Note: the returned `NodeInfo*` is invalidated by subsequent insertions,
    /// erasures, merges, or `Clone()` on `KnownNodeAspects`.
    #[inline]
    pub unsafe fn get_or_create_info_for(&self, broker: Ptr<JSHeapBroker>, mut node: Ptr<ValueNode>) -> Ptr<NodeInfo> {
        node = Self::get_canonical(node);
        let pair { first: info_it, second: inserted } = self.node_infos.try_emplace_value_node(node.p());
        let res = info_it.second.p();
        if inserted {
            res.intersect_type(node.get_static_type(broker));
        }
        res
    }

    /// Records for `phi` what is known here about `input`, its input for the edge
    /// that leaves from here. Once the KNAs of all incoming edges are merged, the
    /// phi has the union of its inputs' possible maps. This can't be recovered
    /// after the merge, which drops all inputs that only one edge knows.
    #[inline]
    pub unsafe fn record_phi_input(&self, broker: Ptr<JSHeapBroker>, phi: Ptr<Phi>, input: Ptr<ValueNode>) {
        let input_info = NodeInfo::new();
        let info = self.try_get_info_for(input);
        if !info.is_null() {
            input_info.set_type_and_maps_from(info);
        }
        input_info.intersect_type(input.get_static_type(broker));
        self.record_phi_info(broker, phi, input_info.p());
    }

    #[inline]
    pub unsafe fn record_phi_info(&self, broker: Ptr<JSHeapBroker>, phi: Ptr<Phi>, type_and_maps: Ptr<NodeInfo>) {
        let phi_info = self.get_or_create_info_for(broker, phi.cast());
        phi_info.set_type_and_maps_from(type_and_maps);
        if phi_info.any_map_is_unstable() && !phi_info.maps_are_stale() {
            self.mark_side_effects_require_invalidation();
        }
    }

    #[inline]
    pub unsafe fn try_get_alternative_for(&self, node: Ptr<ValueNode>, repr: UseRepresentation) -> Ptr<ValueNode> {
        let mut info_it = self.find_info(node);
        if !self.is_valid_const_iterator(info_it.p()) {
            return Ptr::null();
        }
        info_it.arrow().second.alternative().get(repr)
    }

    #[inline]
    pub unsafe fn check_type(
        &self,
        broker: Ptr<JSHeapBroker>,
        node: Ptr<ValueNode>,
        type_: NodeType,
        current_type: Ptr<NodeType>,
    ) -> bool {
        if current_type.is_null() && node.static_type_is(broker, type_) {
            return true;
        }
        let known_type = self.get_type_unchecked(broker, node);
        if !current_type.is_null() {
            *current_type.m() = known_type;
        }
        node_type_is(known_type, type_, NodeTypeIsVariant::AllowNone)
    }

    #[inline]
    pub unsafe fn check_types(
        &self,
        broker: Ptr<JSHeapBroker>,
        node: Ptr<ValueNode>,
        types: initializer_list<u32>,
    ) -> NodeType {
        let known_type = self.get_type_unchecked(broker, node);
        for type_ in rt::values(types.begin(), types.end()) {
            if node_type_is(known_type, type_, NodeTypeIsVariant::AllowNone) {
                return type_;
            }
        }
        node_type::UNKNOWN
    }

    #[inline]
    pub unsafe fn may_be_null_or_undefined(&self, broker: Ptr<JSHeapBroker>, node: Ptr<ValueNode>) -> bool {
        if !node_type_may_be_null_or_undefined(node.get_static_type(broker)) {
            return false;
        }
        node_type_may_be_null_or_undefined(self.get_type_unchecked(broker, node))
    }

    #[inline]
    pub unsafe fn is_empty_node_type(&self, type_: NodeType) -> bool { is_empty_node_type(type_) }

    #[inline]
    pub unsafe fn ensure_type(
        &self,
        broker: Ptr<JSHeapBroker>,
        node: Ptr<ValueNode>,
        type_: NodeType,
        old_type: Ptr<NodeType>,
    ) -> EnsureTypeResult {
        self.ensure_type_helper(broker, node, type_, old_type, UpdateTypeOnContradiction::new(true))
    }

    #[inline]
    pub unsafe fn try_ensure_type(
        &self,
        broker: Ptr<JSHeapBroker>,
        node: Ptr<ValueNode>,
        type_: NodeType,
        old_type: Ptr<NodeType>,
    ) -> EnsureTypeResult {
        self.ensure_type_helper(broker, node, type_, old_type, UpdateTypeOnContradiction::new(false))
    }

    /// Side effects can require invalidation e.g. if unstable maps or node types
    /// (which are two different conceps) have been recorded.
    #[inline]
    pub unsafe fn mark_side_effects_require_invalidation(&self) { self.m().side_effects_require_invalidation = true; }

    #[inline]
    pub unsafe fn virtual_objects_mut(&self) -> Ptr<VirtualObjectList> { self.virtual_objects.p() }

    #[inline]
    pub unsafe fn virtual_objects(&self) -> Ptr<VirtualObjectList> { self.virtual_objects.p() }

    #[inline]
    pub unsafe fn try_find_loaded_property(
        &self,
        lookup_start_object: Ptr<ValueNode>,
        name: PropertyKey,
    ) -> Ptr<ValueNode> {
        self.try_find_loaded_property_property_key(self.loaded_properties.p(), lookup_start_object, name)
    }

    #[inline]
    pub unsafe fn try_find_loaded_constant_property(
        &self,
        lookup_start_object: Ptr<ValueNode>,
        name: PropertyKey,
    ) -> Ptr<ValueNode> {
        self.try_find_loaded_property_property_key(self.loaded_constant_properties.p(), lookup_start_object, name)
    }

    #[inline]
    pub unsafe fn try_find_loaded_property_with_constness(
        &self,
        lookup_start_object: Ptr<ValueNode>,
        name: PropertyKey,
        constness: PropertyConstness,
    ) -> Ptr<ValueNode> {
        match constness {
            PropertyConstness::Const => self.try_find_loaded_constant_property(lookup_start_object, name),
            PropertyConstness::Mutable => self.try_find_loaded_property(lookup_start_object, name),
        }
    }

    /// Note: the returned `PropertyObjectMap&` reference is invalidated by
    /// subsequent insertions, erasures, merges, or `Clone()` on the outer
    /// `LoadedPropertyMap`.
    #[inline]
    pub unsafe fn get_loaded_properties_for_key(
        &self,
        constness: PropertyConstness,
        key: PropertyKey,
    ) -> Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>> {
        let properties: Ptr<KnaMapPropertyKey> = if matches!(constness, PropertyConstness::Const) {
            self.loaded_constant_properties.p()
        } else {
            self.loaded_properties.p()
        };
        // Try to get loaded_properties[key] if it already exists, otherwise
        // construct loaded_properties[key] = PropertyObjectMap{pool}.
        properties
            .try_emplace::<_, KnaMapPoolValueNode>(key.p(), Ptr::to(&mut self.pool.property_object_pool.p()))
            .first
            .arrow()
            .second
            .p()
    }

    #[inline]
    pub unsafe fn clear_loaded_properties_for_key(&self, key: PropertyKey) -> bool {
        let it = self.loaded_properties.find(key.p());
        if it.ne(Ptr::to(&mut self.loaded_properties.end())) {
            if !it.arrow().second.empty() {
                self.loaded_properties.find_mut(key.p()).arrow().second.clear();
            }
            return true;
        }
        false
    }

    /// Cache of LoadFixedArrayElement results keyed by (elements, index). Any
    /// write that does not pass preserves_tagged_keyed_properties clears it.
    #[inline]
    pub unsafe fn try_find_tagged_keyed_property(
        &self,
        elements: Ptr<ValueNode>,
        index: Ptr<ValueNode>,
    ) -> Ptr<LoadFixedArrayElement> {
        let it = self
            .loaded_tagged_keyed_properties
            .find(Ptr::to(&mut pair::with_u1(elements.unwrap_identities_mut(), index.unwrap_identities_mut())));
        if it.eq(Ptr::to(&mut self.loaded_tagged_keyed_properties.end())) {
            return Ptr::null();
        }
        it.arrow()
            .second
            .unwrap_identities_mut()
            .try_cast_mut::<LoadFixedArrayElement, { NodeBase::OPCODE_OF_LOAD_FIXED_ARRAY_ELEMENT as u16 }>()
    }

    #[inline]
    pub unsafe fn record_tagged_keyed_property(
        &self,
        elements: Ptr<ValueNode>,
        index: Ptr<ValueNode>,
        mut load: Ptr<LoadFixedArrayElement>,
    ) {
        let key = pair::with_u1(elements.unwrap_identities_mut(), index.unwrap_identities_mut());
        let it = self.loaded_tagged_keyed_properties.find_mut(key.p());
        if it.ne(Ptr::to(&mut self.loaded_tagged_keyed_properties.end())) {
            it.m().second = load.base.base.base.base.p();
            return;
        }
        if self.loaded_tagged_keyed_properties.size() >= Self::MAX_TAGGED_KEYED_PROPERTIES {
            return;
        }
        self.loaded_tagged_keyed_properties.emplace_value::<Ptr<Ptr<LoadFixedArrayElement>>, _>(key.p(), load.p());
    }

    #[inline]
    pub unsafe fn clear_tagged_keyed_properties(&self) { self.loaded_tagged_keyed_properties.clear(); }

    #[inline]
    pub unsafe fn increment_effect_epoch(&self) {
        if self.effect_epoch < Self::EFFECT_EPOCH_OVERFLOW {
            self.m().effect_epoch = self.effect_epoch.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn find_expression_3<NodeT: Copy, const N: u16>(
        &self,
        hash: u32,
        inputs: Ptr<array_0_2<Ptr<ValueNode>>>,
    ) -> Ptr<NodeT> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<N>() && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<_, _, _, tuple_0, tuple_0, _>(candidate.options(), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin().__i, inputs.end().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression<NodeT: Copy, const N: usize, const M: u16>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, N>>,
    ) -> Ptr<NodeT> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<M>() && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<_, _, _, tuple_0, tuple_0, _>(candidate.options(), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_2_args_assert_int32<Args0: Copy, Args1: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<AssertCondition>,
        args_2: Ptr<AbortReason>,
    ) -> Ptr<AssertInt32>
    where
        Ptr<AssertCondition>: ForwardAsTuple<AbortReason, Args0, Args1>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_ASSERT_INT32 as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if eq_assert_condition_abort_reason(
                Ptr::to(&mut candidate.cast::<AssertInt32>().options()),
                Ptr::to(&mut <Ptr<AssertCondition> as ForwardAsTuple<AbortReason, Args0, Args1>>::forward_as_tuple(
                    args, args_2,
                )),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_assert_peeled<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array_0_2<Ptr<ValueNode>>>,
        args: Ptr<bool>,
    ) -> Ptr<AssertPeeled>
    where
        Ptr<bool>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_ASSERT_PEELED as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleBool>, Ptr<tuple_1<Ptr<bool>>>, 1, _, _, Ptr<bool>>(
                Ptr::to(&mut candidate.cast::<AssertPeeled>().options()),
                Ptr::to(&mut <Ptr<bool> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin().__i, inputs.end().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_assume_map<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<ZoneCompactSet<MapRef>>,
    ) -> Ptr<AssumeMap>
    where
        Ptr<ZoneCompactSet<MapRef>>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_ASSUME_MAP as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check =
            !Node::needs_epoch_check(FIND_EXPRESSION_OP_ASSUME_MAP) || self.effect_epoch <= it.second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleMapRef>,
                Ptr<tuple_1<Ptr<ZoneCompactSet<MapRef>>>>,
                1,
                _,
                _,
                Ptr<ZoneCompactSet<MapRef>>,
            >(
                Ptr::to(&mut candidate.cast::<AssumeMap>().options()),
                Ptr::to(&mut <Ptr<ZoneCompactSet<MapRef>> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(
                    args,
                )),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_bigint_binary_operation<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<Operation>,
    ) -> Ptr<BigIntBinaryOperation>
    where
        Ptr<Operation>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_BIGINT_BINARY_OPERATION as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleOperation>, Ptr<tuple_1<Ptr<Operation>>>, 1, _, _, Ptr<Operation>>(
                Ptr::to(&mut candidate.cast::<BigIntBinaryOperation>().options()),
                Ptr::to(&mut <Ptr<Operation> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_bigint_compare(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<Operation>,
    ) -> Ptr<BigIntCompare> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_BIGINT_COMPARE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleOperation>, Ptr<tuple_1<Ptr<Operation>>>, 1, _, _, Ptr<Operation>>(
                Ptr::to(&mut candidate.cast::<BigIntCompare>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_2<NodeT: Copy, const N: usize, const M: u16, const K: u16>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, N>>,
    ) -> Ptr<NodeT> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<M>() && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(Opcode::from_raw(K)) || self.effect_epoch <= it.second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<_, _, _, tuple_0, tuple_0, _>(candidate.options(), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_check_detectable_callable<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckDetectableCallable>
    where
        Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_DETECTABLE_CALLABLE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleCheckType>, Ptr<tuple_1<Ptr<CheckType>>>, 1, _, _, Ptr<CheckType>>(
                Ptr::to(&mut candidate.cast::<CheckDetectableCallable>().options()),
                Ptr::to(&mut <Ptr<CheckType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_check_dynamic_value<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckDynamicValue>
    where
        Ptr<DeoptimizeReason>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_DYNAMIC_VALUE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleDeoptimizeReason>,
                Ptr<tuple_1<Ptr<DeoptimizeReason>>>,
                1,
                _,
                _,
                Ptr<DeoptimizeReason>,
            >(
                Ptr::to(&mut candidate.cast::<CheckDynamicValue>().options()),
                Ptr::to(&mut <Ptr<DeoptimizeReason> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_2_args_check_float64_same_value(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<Float64>,
        args_2: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckFloat64SameValue> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_FLOAT64_SAME_VALUE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleFloat64>, Ptr<tuple_2<Ptr<Float64>, Ptr<DeoptimizeReason>>>, 2, _, _, _>(
                Ptr::to(&mut candidate.cast::<CheckFloat64SameValue>().options()),
                Ptr::to(&mut forward_as_tuple_with_2_args(args, args_2)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_3_args<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
        args_2: Ptr<InstanceType>,
        args_3: Ptr<InstanceType>,
    ) -> Ptr<CheckInstanceType>
    where
        Ptr<CheckType>: ForwardAsTupleWord32<InstanceType, InstanceType, Args0, Ptr<InstanceType>, Ptr<InstanceType>>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_INSTANCE_TYPE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if eq_check_type(
                Ptr::to(&mut candidate.cast::<CheckInstanceType>().options()),
                Ptr::to(&mut <Ptr<CheckType> as ForwardAsTupleWord32<
                    InstanceType,
                    InstanceType,
                    Args0,
                    Ptr<InstanceType>,
                    Ptr<InstanceType>,
                >>::forward_as_tuple(args, args_2, args_3)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_2_args<Args0: Copy, Args1: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<AssertCondition>,
        args_2: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckInt32Condition>
    where
        Ptr<AssertCondition>: ForwardAsTuple<DeoptimizeReason, Args0, Args1>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_INT32_CONDITION as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if eq_assert_condition_deoptimize_reason(
                Ptr::to(&mut candidate.cast::<CheckInt32Condition>().options()),
                Ptr::to(
                    &mut <Ptr<AssertCondition> as ForwardAsTuple<DeoptimizeReason, Args0, Args1>>::forward_as_tuple(
                        args, args_2,
                    ),
                ),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_check_js_data_view_bounds(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<ExternalArrayType>,
    ) -> Ptr<CheckJSDataViewBounds> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_JS_DATA_VIEW_BOUNDS as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_4>, Ptr<tuple_1<Ptr<u32>>>, 1, _, _, Ptr<ExternalArrayType>>(
                Ptr::to(&mut candidate.cast::<CheckJSDataViewBounds>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_check_js_receiver_or_null_or_undefined<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckJSReceiverOrNullOrUndefined>
    where
        Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_JS_RECEIVER_OR_NULL_OR_UNDEFINED as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleCheckType>, Ptr<tuple_1<Ptr<CheckType>>>, 1, _, _, Ptr<CheckType>>(
                Ptr::to(&mut candidate.cast::<CheckJSReceiverOrNullOrUndefined>().options()),
                Ptr::to(&mut <Ptr<CheckType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_check_number<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<ObjectConversion>,
    ) -> Ptr<CheckNumber>
    where
        Ptr<ObjectConversion>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_NUMBER as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleObjectConversion>,
                Ptr<tuple_1<Ptr<ObjectConversion>>>,
                1,
                _,
                _,
                Ptr<ObjectConversion>,
            >(
                Ptr::to(&mut candidate.cast::<CheckNumber>().options()),
                Ptr::to(&mut <Ptr<ObjectConversion> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_check_string<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckString>
    where
        Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_STRING as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleCheckType>, Ptr<tuple_1<Ptr<CheckType>>>, 1, _, _, Ptr<CheckType>>(
                Ptr::to(&mut candidate.cast::<CheckString>().options()),
                Ptr::to(&mut <Ptr<CheckType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_check_string_or_oddball<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckStringOrOddball>
    where
        Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_STRING_OR_ODDBALL as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleCheckType>, Ptr<tuple_1<Ptr<CheckType>>>, 1, _, _, Ptr<CheckType>>(
                Ptr::to(&mut candidate.cast::<CheckStringOrOddball>().options()),
                Ptr::to(&mut <Ptr<CheckType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_check_string_or_string_wrapper<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckStringOrStringWrapper>
    where
        Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_STRING_OR_STRING_WRAPPER as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleCheckType>, Ptr<tuple_1<Ptr<CheckType>>>, 1, _, _, Ptr<CheckType>>(
                Ptr::to(&mut candidate.cast::<CheckStringOrStringWrapper>().options()),
                Ptr::to(&mut <Ptr<CheckType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_check_symbol<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckSymbol>
    where
        Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_SYMBOL as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleCheckType>, Ptr<tuple_1<Ptr<CheckType>>>, 1, _, _, Ptr<CheckType>>(
                Ptr::to(&mut candidate.cast::<CheckSymbol>().options()),
                Ptr::to(&mut <Ptr<CheckType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_2_args_check_value<Args0: Copy, Args1: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<HeapObjectRef>,
        args_2: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckValue>
    where
        Ptr<HeapObjectRef>: ForwardAsTuple<DeoptimizeReason, Args0, Args1>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_VALUE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleHeapObjectRef>, Ptr<tuple_2<Ptr<HeapObjectRef>, Ptr<DeoptimizeReason>>>, 2, _, _, _>(
                Ptr::to(&mut candidate.cast::<CheckValue>().options()),
                Ptr::to(&mut <Ptr<HeapObjectRef> as ForwardAsTuple<DeoptimizeReason, Args0, Args1>>::forward_as_tuple(
                    args, args_2,
                )),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_2_args_check_value_equals_int32(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<i32>,
        args_2: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckValueEqualsInt32> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_VALUE_EQUALS_INT32 as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if eq_i32_deoptimize_reason(
                Ptr::to(&mut candidate.cast::<CheckValueEqualsInt32>().options()),
                Ptr::to(&mut forward_as_tuple_with_2_args(args, args_2)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_2_args_check_value_equals_string(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<InternalizedStringRef>,
        args_2: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckValueEqualsString> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_VALUE_EQUALS_STRING as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleInternalizedStringRef>,
                Ptr<tuple_2<Ptr<InternalizedStringRef>, Ptr<DeoptimizeReason>>>,
                2,
                _,
                _,
                _,
            >(
                Ptr::to(&mut candidate.cast::<CheckValueEqualsString>().options()),
                Ptr::to(&mut forward_as_tuple_with_2_args(args, args_2)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_checked_internalized_string<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckedInternalizedString>
    where
        Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECKED_INTERNALIZED_STRING as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleCheckType>, Ptr<tuple_1<Ptr<CheckType>>>, 1, _, _, Ptr<CheckType>>(
                Ptr::to(&mut candidate.cast::<CheckedInternalizedString>().options()),
                Ptr::to(&mut <Ptr<CheckType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_checked_number_or_oddball_to_float64(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<CheckedNumberOrOddballToFloat64> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_4>, Ptr<tuple_1<Ptr<u32>>>, 1, _, _, Ptr<NodeType>>(
                Ptr::to(&mut candidate.cast::<CheckedNumberOrOddballToFloat64>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_checked_number_or_oddball_to_holey_float64(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<CheckedNumberOrOddballToHoleyFloat64> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64 as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_4>, Ptr<tuple_1<Ptr<u32>>>, 1, _, _, Ptr<NodeType>>(
                Ptr::to(&mut candidate.cast::<CheckedNumberOrOddballToHoleyFloat64>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_checked_object_to_index<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckedObjectToIndex>
    where
        Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECKED_OBJECT_TO_INDEX as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleCheckType>, Ptr<tuple_1<Ptr<CheckType>>>, 1, _, _, Ptr<CheckType>>(
                Ptr::to(&mut candidate.cast::<CheckedObjectToIndex>().options()),
                Ptr::to(&mut <Ptr<CheckType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_float64_compare<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<Operation>,
    ) -> Ptr<Float64Compare>
    where
        Ptr<Operation>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_FLOAT64_COMPARE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleOperation>, Ptr<tuple_1<Ptr<Operation>>>, 1, _, _, Ptr<Operation>>(
                Ptr::to(&mut candidate.cast::<Float64Compare>().options()),
                Ptr::to(&mut <Ptr<Operation> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_float64_ieee754_binary<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<Float64Ieee754BinaryIeee754Function>,
    ) -> Ptr<Float64Ieee754Binary>
    where
        Ptr<Float64Ieee754BinaryIeee754Function>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_FLOAT64_IEEE754_BINARY as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleIeee754Function>, Ptr<tuple_1<Ptr<Float64Ieee754BinaryIeee754Function>>>, 1, _, _, Ptr<Float64Ieee754BinaryIeee754Function>>(Ptr::to(&mut candidate.cast::<Float64Ieee754Binary>().options()), Ptr::to(&mut <Ptr<Float64Ieee754BinaryIeee754Function> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args))) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_float64_ieee754_unary<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<Float64Ieee754UnaryIeee754Function>,
    ) -> Ptr<Float64Ieee754Unary>
    where
        Ptr<Float64Ieee754UnaryIeee754Function>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_FLOAT64_IEEE754_UNARY as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleIeee754Function_2>, Ptr<tuple_1<Ptr<Float64Ieee754UnaryIeee754Function>>>, 1, _, _, Ptr<Float64Ieee754UnaryIeee754Function>>(Ptr::to(&mut candidate.cast::<Float64Ieee754Unary>().options()), Ptr::to(&mut <Ptr<Float64Ieee754UnaryIeee754Function> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args))) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_float64_round<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<Float64RoundKind>,
    ) -> Ptr<Float64Round>
    where
        Ptr<Float64RoundKind>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_FLOAT64_ROUND as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleFloat64RoundKind>,
                Ptr<tuple_1<Ptr<Float64RoundKind>>>,
                1,
                _,
                _,
                Ptr<Float64RoundKind>,
            >(
                Ptr::to(&mut candidate.cast::<Float64Round>().options()),
                Ptr::to(&mut <Ptr<Float64RoundKind> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_float64_to_boolean<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<bool>,
    ) -> Ptr<Float64ToBoolean>
    where
        Ptr<bool>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_FLOAT64_TO_BOOLEAN as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleBool>, Ptr<tuple_1<Ptr<bool>>>, 1, _, _, Ptr<bool>>(
                Ptr::to(&mut candidate.cast::<Float64ToBoolean>().options()),
                Ptr::to(&mut <Ptr<bool> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_float64_to_tagged<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NumberConversionMode>,
    ) -> Ptr<Float64ToTagged>
    where
        Ptr<NumberConversionMode>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_FLOAT64_TO_TAGGED as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleNumberConversionMode>,
                Ptr<tuple_1<Ptr<NumberConversionMode>>>,
                1,
                _,
                _,
                Ptr<NumberConversionMode>,
            >(
                Ptr::to(&mut candidate.cast::<Float64ToTagged>().options()),
                Ptr::to(&mut <Ptr<NumberConversionMode> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(
                    args,
                )),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_holey_float64_to_tagged<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NumberConversionMode>,
    ) -> Ptr<HoleyFloat64ToTagged>
    where
        Ptr<NumberConversionMode>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_HOLEY_FLOAT64_TO_TAGGED as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleNumberConversionMode>,
                Ptr<tuple_1<Ptr<NumberConversionMode>>>,
                1,
                _,
                _,
                Ptr<NumberConversionMode>,
            >(
                Ptr::to(&mut candidate.cast::<HoleyFloat64ToTagged>().options()),
                Ptr::to(&mut <Ptr<NumberConversionMode> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(
                    args,
                )),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_2_args_initial_value<Args0: Copy, Args1: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array_0_2<Ptr<ValueNode>>>,
        args: Ptr<Register>,
        args_2: Ptr<NodeType>,
    ) -> Ptr<InitialValue>
    where
        Ptr<Register>: ForwardAsTuple<NodeType, Args0, Args1>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_INITIAL_VALUE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if eq_register(
                Ptr::to(&mut candidate.cast::<InitialValue>().options()),
                Ptr::to(&mut <Ptr<Register> as ForwardAsTuple<NodeType, Args0, Args1>>::forward_as_tuple(args, args_2)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin().__i, inputs.end().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_int32_compare<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<Operation>,
    ) -> Ptr<Int32Compare>
    where
        Ptr<Operation>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_INT32_COMPARE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleOperation>, Ptr<tuple_1<Ptr<Operation>>>, 1, _, _, Ptr<Operation>>(
                Ptr::to(&mut candidate.cast::<Int32Compare>().options()),
                Ptr::to(&mut <Ptr<Operation> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_int32_to_boolean<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<bool>,
    ) -> Ptr<Int32ToBoolean>
    where
        Ptr<bool>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_INT32_TO_BOOLEAN as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleBool>, Ptr<tuple_1<Ptr<bool>>>, 1, _, _, Ptr<bool>>(
                Ptr::to(&mut candidate.cast::<Int32ToBoolean>().options()),
                Ptr::to(&mut <Ptr<bool> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_int32_to_number<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NumberConversionMode>,
    ) -> Ptr<Int32ToNumber>
    where
        Ptr<NumberConversionMode>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_INT32_TO_NUMBER as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleNumberConversionMode>,
                Ptr<tuple_1<Ptr<NumberConversionMode>>>,
                1,
                _,
                _,
                Ptr<NumberConversionMode>,
            >(
                Ptr::to(&mut candidate.cast::<Int32ToNumber>().options()),
                Ptr::to(&mut <Ptr<NumberConversionMode> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(
                    args,
                )),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_int_ptr_to_boolean<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<bool>,
    ) -> Ptr<IntPtrToBoolean>
    where
        Ptr<bool>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_INT_PTR_TO_BOOLEAN as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleBool>, Ptr<tuple_1<Ptr<bool>>>, 1, _, _, Ptr<bool>>(
                Ptr::to(&mut candidate.cast::<IntPtrToBoolean>().options()),
                Ptr::to(&mut <Ptr<bool> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_context_slot_no_cells<Args1: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<i32>,
        args_2: Ptr<MaybeAssignedFlag>,
    ) -> Ptr<LoadContextSlotNoCells>
    where
        Ptr<i32>: ForwardAsTuple<MaybeAssignedFlag, Ptr<i32>, Args1>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_CONTEXT_SLOT_NO_CELLS as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_CONTEXT_SLOT_NO_CELLS)
            || self.effect_epoch <= it.second.effect_epoch;
        if sanity_check && epoch_check {
            if eq_i32_maybe_assigned_flag(
                Ptr::to(&mut candidate.cast::<LoadContextSlotNoCells>().options()),
                Ptr::to(&mut <Ptr<i32> as ForwardAsTuple<MaybeAssignedFlag, Ptr<i32>, Args1>>::forward_as_tuple(
                    args, args_2,
                )),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_load_fixed_array_element<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<LoadType>,
    ) -> Ptr<LoadFixedArrayElement>
    where
        Ptr<LoadType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_FIXED_ARRAY_ELEMENT as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_FIXED_ARRAY_ELEMENT)
            || self.effect_epoch <= it.second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleLoadType>, Ptr<tuple_1<Ptr<LoadType>>>, 1, _, _, Ptr<LoadType>>(
                Ptr::to(&mut candidate.cast::<LoadFixedArrayElement>().options()),
                Ptr::to(&mut <Ptr<LoadType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_6_args<
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        Args5: Copy,
        T: Copy,
    >(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<T>,
        args_2: Ptr<NodeType>,
        args_3: Ptr<PropertyConstness>,
        args_4: Ptr<PropertyKey>,
        args_5: Ptr<IsArrayLength>,
        args_6: Ptr<OptionalMapRef>,
    ) -> Ptr<LoadTaggedField>
    where
        Ptr<TupleI32NodeType>: TupleCompareEqualI32<
                T,
                tuple_6<
                    Ptr<T>,
                    Ptr<NodeType>,
                    Ptr<PropertyConstness>,
                    Ptr<PropertyKey>,
                    Ptr<IsArrayLength>,
                    Ptr<OptionalMapRef>,
                >,
            >,
        Ptr<T>: ForwardAsTupleI32<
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
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_TAGGED_FIELD as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_TAGGED_FIELD)
            || self.effect_epoch <= it.second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleI32NodeType>,
                Ptr<
                    tuple_6<
                        Ptr<T>,
                        Ptr<NodeType>,
                        Ptr<PropertyConstness>,
                        Ptr<PropertyKey>,
                        Ptr<IsArrayLength>,
                        Ptr<OptionalMapRef>,
                    >,
                >,
                6,
                _,
                _,
                _,
            >(
                Ptr::to(&mut candidate.cast::<LoadTaggedField>().options()),
                Ptr::to(&mut <Ptr<T> as ForwardAsTupleI32<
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
                >>::forward_as_tuple(args, args_2, args_3, args_4, args_5, args_6)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<StringEqualInputMode>,
    ) -> Ptr<StringEqual>
    where
        Ptr<StringEqualInputMode>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_STRING_EQUAL as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleStringEqualInputMode>,
                Ptr<tuple_1<Ptr<StringEqualInputMode>>>,
                1,
                _,
                _,
                Ptr<StringEqualInputMode>,
            >(
                Ptr::to(&mut candidate.cast::<StringEqual>().options()),
                Ptr::to(&mut <Ptr<StringEqualInputMode> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(
                    args,
                )),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_4<NodeT: Copy, const N: u16, const M: u16>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 3>>,
    ) -> Ptr<NodeT> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<N>() && candidate.input_count() as usize == inputs.size_2();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(Opcode::from_raw(M)) || self.effect_epoch <= it.second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<_, _, _, tuple_0, tuple_0, _>(candidate.options(), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size_2() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_test_undetectable<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<TestUndetectable>
    where
        Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_TEST_UNDETECTABLE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleCheckType>, Ptr<tuple_1<Ptr<CheckType>>>, 1, _, _, Ptr<CheckType>>(
                Ptr::to(&mut candidate.cast::<TestUndetectable>().options()),
                Ptr::to(&mut <Ptr<CheckType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_throw_reference_error_if_tdz_hole(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NameRef>,
    ) -> Ptr<ThrowReferenceErrorIfTdzHole> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_THROW_REFERENCE_ERROR_IF_TDZ_HOLE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleNameRef>, Ptr<tuple_1<Ptr<NameRef>>>, 1, _, _, Ptr<NameRef>>(
                Ptr::to(&mut candidate.cast::<ThrowReferenceErrorIfTdzHole>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_to_boolean<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<ToBoolean>
    where
        Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_TO_BOOLEAN as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleCheckType>, Ptr<tuple_1<Ptr<CheckType>>>, 1, _, _, Ptr<CheckType>>(
                Ptr::to(&mut candidate.cast::<ToBoolean>().options()),
                Ptr::to(&mut <Ptr<CheckType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_to_boolean_logical_not<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<ToBooleanLogicalNot>
    where
        Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_TO_BOOLEAN_LOGICAL_NOT as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleCheckType>, Ptr<tuple_1<Ptr<CheckType>>>, 1, _, _, Ptr<CheckType>>(
                Ptr::to(&mut candidate.cast::<ToBooleanLogicalNot>().options()),
                Ptr::to(&mut <Ptr<CheckType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_truncate_checked_number_or_oddball_to_int32(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<TruncateCheckedNumberOrOddballToInt32> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_4>, Ptr<tuple_1<Ptr<u32>>>, 1, _, _, Ptr<NodeType>>(
                Ptr::to(&mut candidate.cast::<TruncateCheckedNumberOrOddballToInt32>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_truncate_unsafe_number_or_oddball_to_int32<Args0: Copy>(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<TruncateUnsafeNumberOrOddballToInt32>
    where
        Ptr<NodeType>: maglev_kna_map::ForwardAsTuple<Args0>,
    {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_4>, Ptr<tuple_1<Ptr<u32>>>, 1, _, _, Ptr<NodeType>>(
                Ptr::to(&mut candidate.cast::<TruncateUnsafeNumberOrOddballToInt32>().options()),
                Ptr::to(&mut <Ptr<NodeType> as maglev_kna_map::ForwardAsTuple<Args0>>::forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_unsafe_number_or_oddball_to_float64(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<UnsafeNumberOrOddballToFloat64> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_UNSAFE_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_4>, Ptr<tuple_1<Ptr<u32>>>, 1, _, _, Ptr<NodeType>>(
                Ptr::to(&mut candidate.cast::<UnsafeNumberOrOddballToFloat64>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_with_arg_unsafe_number_or_oddball_to_holey_float64(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<UnsafeNumberOrOddballToHoleyFloat64> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_UNSAFE_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64 as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_4>, Ptr<tuple_1<Ptr<u32>>>, 1, _, _, Ptr<NodeType>>(
                Ptr::to(&mut candidate.cast::<UnsafeNumberOrOddballToHoleyFloat64>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn add_expression<NodeT: Copy, const N: u16>(&self, hash: u32, node: Ptr<NodeT>) {
        let epoch: u32 = if Node::needs_epoch_check(Opcode::from_raw(N)) {
            self.effect_epoch
        } else {
            Self::EFFECT_EPOCH_FOR_PURE_INSTRUCTIONS
        };
        if epoch == Self::EFFECT_EPOCH_OVERFLOW {
            return;
        }
        self.available_expressions.emplace_value::<AvailableExpression, _>(
            hash.p(),
            Ptr::to(&mut AvailableExpression { node: node.cast(), effect_epoch: epoch }),
        );
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_4<NodeT: Copy>(
        &self,
        node: Ptr<NodeT>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect<NodeT: Copy>(
        &self,
        node: Ptr<NodeT>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
        self.loaded_tagged_keyed_properties.clear();
        // Don't change known node aspects for simple field stores. The only
        // relevant side effect on these is writes to objects which invalidate
        // loaded properties and context slots, and we invalidate these already as
        // part of emitting the store.
        self.clear_unstable_node_aspects(is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_2<NodeT: Copy>(
        &self,
        node: Ptr<NodeT>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
        self.loaded_tagged_keyed_properties.clear();
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_3<NodeT: Copy>(
        &self,
        node: Ptr<NodeT>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
    }

    #[inline]
    pub unsafe fn find_expression_builtin_string_prototype_char_code_or_code_point_at(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
    ) -> Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate
            .is::<{ NodeBase::OPCODE_OF_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check =
            !Node::needs_epoch_check(FIND_EXPRESSION_OP_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT)
                || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode>,
                Ptr<tuple_1<Ptr<BuiltinStringPrototypeCharCodeOrCodePointAtMode>>>,
                1,
                _,
                _,
                Ptr<BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
            >(
                Ptr::to(&mut candidate.cast::<BuiltinStringPrototypeCharCodeOrCodePointAt>().options()),
                Ptr::to(&mut forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_check_homomorphic_map(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NameRef>,
        args_2: Ptr<WeakHomomorphicFixedArrayRef>,
        args_3: Ptr<i32>,
        args_4: Ptr<CheckType>,
    ) -> Ptr<CheckHomomorphicMap> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_HOMOMORPHIC_MAP as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_CHECK_HOMOMORPHIC_MAP)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
                Ptr<tuple_4<Ptr<NameRef>, Ptr<WeakHomomorphicFixedArrayRef>, Ptr<i32>, Ptr<CheckType>>>,
                4,
                _,
                _,
                _,
            >(
                Ptr::to(&mut candidate.cast::<CheckHomomorphicMap>().options()),
                Ptr::to(&mut forward_as_tuple_with_4_args(args, args_2, args_3, args_4)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_check_maglev_type(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<CheckMaglevType> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_MAGLEV_TYPE as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_CHECK_MAGLEV_TYPE)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_4>, Ptr<tuple_1<Ptr<u32>>>, 1, _, _, Ptr<NodeType>>(
                Ptr::to(&mut candidate.cast::<CheckMaglevType>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_check_maps_with_already_loaded_map(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<ZoneCompactSet<MapRef>>,
    ) -> Ptr<CheckMapsWithAlreadyLoadedMap> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_MAPS_WITH_ALREADY_LOADED_MAP as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_CHECK_MAPS_WITH_ALREADY_LOADED_MAP)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleMapRef>,
                Ptr<tuple_1<Ptr<ZoneCompactSet<MapRef>>>>,
                1,
                _,
                _,
                Ptr<ZoneCompactSet<MapRef>>,
            >(
                Ptr::to(&mut candidate.cast::<CheckMapsWithAlreadyLoadedMap>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_check_typed_array_valid(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<TypedArrayAccessMode>,
    ) -> Ptr<CheckTypedArrayValid> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_CHECK_TYPED_ARRAY_VALID as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_CHECK_TYPED_ARRAY_VALID)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<
                Ptr<TupleTypedArrayAccessMode>,
                Ptr<tuple_1<Ptr<TypedArrayAccessMode>>>,
                1,
                _,
                _,
                Ptr<TypedArrayAccessMode>,
            >(
                Ptr::to(&mut candidate.cast::<CheckTypedArrayValid>().options()), Ptr::to(&mut forward_as_tuple(args))
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_float64_to_silenced_float64(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
    ) -> Ptr<Float64ToSilencedFloat64> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_FLOAT64_TO_SILENCED_FLOAT64 as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<_, _, _, tuple_0, tuple_0, _>(
                candidate.cast::<Float64ToSilencedFloat64>().options(),
                forward_as_tuple_2(),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_get_continuation_preserved_embedder_data(
        &self,
        hash: u32,
        inputs: Ptr<array_0_2<Ptr<ValueNode>>>,
    ) -> Ptr<GetContinuationPreservedEmbedderData> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<_, _, _, tuple_0, tuple_0, _>(candidate.options(), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin().__i, inputs.end().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_context_slot(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<i32>,
    ) -> Ptr<LoadContextSlot> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_CONTEXT_SLOT as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_CONTEXT_SLOT)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_2>, Ptr<tuple_1<Ptr<i32>>>, 1, _, _, Ptr<i32>>(
                Ptr::to(&mut candidate.cast::<LoadContextSlot>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_data_view_byte_length(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
    ) -> Ptr<LoadDataViewByteLength> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_DATA_VIEW_BYTE_LENGTH as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<_, _, _, tuple_0, tuple_0, _>(
                candidate.cast::<LoadDataViewByteLength>().options(),
                forward_as_tuple_2(),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_data_view_data_pointer(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
    ) -> Ptr<LoadDataViewDataPointer> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_DATA_VIEW_DATA_POINTER as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_DATA_VIEW_DATA_POINTER)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<_, _, _, tuple_0, tuple_0, _>(
                candidate.cast::<LoadDataViewDataPointer>().options(),
                forward_as_tuple_2(),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_double_constant_typed_array_element(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<JSTypedArrayRef>,
        args_2: Ptr<ElementsKind>,
    ) -> Ptr<LoadDoubleConstantTypedArrayElement> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_DOUBLE_CONSTANT_TYPED_ARRAY_ELEMENT as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_DOUBLE_CONSTANT_TYPED_ARRAY_ELEMENT)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if eq_js_typed_array_ref_ref(
                Ptr::to(&mut candidate.cast::<LoadDoubleConstantTypedArrayElement>().options()),
                Ptr::to(&mut forward_as_tuple_with_2_args(args, args_2)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_double_data_view_element(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 4>>,
        args: Ptr<ExternalArrayType>,
    ) -> Ptr<LoadDoubleDataViewElement> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_DOUBLE_DATA_VIEW_ELEMENT as u16 }>()
            && candidate.input_count() as usize == inputs.size_2();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_DOUBLE_DATA_VIEW_ELEMENT)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_4>, Ptr<tuple_1<Ptr<u32>>>, 1, _, _, Ptr<ExternalArrayType>>(
                Ptr::to(&mut candidate.cast::<LoadDoubleDataViewElement>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size_2() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_double_typed_array_element(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<ElementsKind>,
    ) -> Ptr<LoadDoubleTypedArrayElement> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_DOUBLE_TYPED_ARRAY_ELEMENT as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_DOUBLE_TYPED_ARRAY_ELEMENT)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleElementsKind>, Ptr<tuple_1<Ptr<ElementsKind>>>, 1, _, _, Ptr<ElementsKind>>(
                Ptr::to(&mut candidate.cast::<LoadDoubleTypedArrayElement>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_float64(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<i32>,
    ) -> Ptr<LoadFloat64> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_FLOAT64 as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_FLOAT64)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_2>, Ptr<tuple_1<Ptr<i32>>>, 1, _, _, Ptr<i32>>(
                Ptr::to(&mut candidate.cast::<LoadFloat64>().options()),
                Ptr::to(&mut forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_int32(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<i32>,
    ) -> Ptr<LoadInt32> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_INT32 as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_INT32)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_2>, Ptr<tuple_1<Ptr<i32>>>, 1, _, _, Ptr<i32>>(
                Ptr::to(&mut candidate.cast::<LoadInt32>().options()),
                Ptr::to(&mut forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_int32_data_view_element(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 4>>,
        args: Ptr<ExternalArrayType>,
    ) -> Ptr<LoadInt32DataViewElement> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_INT32_DATA_VIEW_ELEMENT as u16 }>()
            && candidate.input_count() as usize == inputs.size_2();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_INT32_DATA_VIEW_ELEMENT)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_4>, Ptr<tuple_1<Ptr<u32>>>, 1, _, _, Ptr<ExternalArrayType>>(
                Ptr::to(&mut candidate.cast::<LoadInt32DataViewElement>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size_2() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_signed_int_constant_typed_array_element(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<JSTypedArrayRef>,
        args_2: Ptr<ElementsKind>,
    ) -> Ptr<LoadSignedIntConstantTypedArrayElement> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate
            .is::<{ NodeBase::OPCODE_OF_LOAD_SIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_SIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if eq_js_typed_array_ref_ref(
                Ptr::to(&mut candidate.cast::<LoadSignedIntConstantTypedArrayElement>().options()),
                Ptr::to(&mut forward_as_tuple_with_2_args(args, args_2)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_signed_int_typed_array_element(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<ElementsKind>,
    ) -> Ptr<LoadSignedIntTypedArrayElement> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_SIGNED_INT_TYPED_ARRAY_ELEMENT as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_SIGNED_INT_TYPED_ARRAY_ELEMENT)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleElementsKind>, Ptr<tuple_1<Ptr<ElementsKind>>>, 1, _, _, Ptr<ElementsKind>>(
                Ptr::to(&mut candidate.cast::<LoadSignedIntTypedArrayElement>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_typed_array_length(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<ElementsKind>,
    ) -> Ptr<LoadTypedArrayLength> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_TYPED_ARRAY_LENGTH as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_TYPED_ARRAY_LENGTH)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleElementsKind>, Ptr<tuple_1<Ptr<ElementsKind>>>, 1, _, _, Ptr<ElementsKind>>(
                Ptr::to(&mut candidate.cast::<LoadTypedArrayLength>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_uint32_data_view_element(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 4>>,
        args: Ptr<ExternalArrayType>,
    ) -> Ptr<LoadUint32DataViewElement> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_UINT32_DATA_VIEW_ELEMENT as u16 }>()
            && candidate.input_count() as usize == inputs.size_2();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_UINT32_DATA_VIEW_ELEMENT)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_4>, Ptr<tuple_1<Ptr<u32>>>, 1, _, _, Ptr<ExternalArrayType>>(
                Ptr::to(&mut candidate.cast::<LoadUint32DataViewElement>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size_2() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_unsigned_int_constant_typed_array_element(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<JSTypedArrayRef>,
        args_2: Ptr<ElementsKind>,
    ) -> Ptr<LoadUnsignedIntConstantTypedArrayElement> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate
            .is::<{ NodeBase::OPCODE_OF_LOAD_UNSIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_UNSIGNED_INT_CONSTANT_TYPED_ARRAY_ELEMENT)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if eq_js_typed_array_ref_ref(
                Ptr::to(&mut candidate.cast::<LoadUnsignedIntConstantTypedArrayElement>().options()),
                Ptr::to(&mut forward_as_tuple_with_2_args(args, args_2)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_load_unsigned_int_typed_array_element(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<ElementsKind>,
    ) -> Ptr<LoadUnsignedIntTypedArrayElement> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_LOAD_UNSIGNED_INT_TYPED_ARRAY_ELEMENT as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = !Node::needs_epoch_check(FIND_EXPRESSION_OP_LOAD_UNSIGNED_INT_TYPED_ARRAY_ELEMENT)
            || self.effect_epoch <= it.arrow().second.effect_epoch;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleElementsKind>, Ptr<tuple_1<Ptr<ElementsKind>>>, 1, _, _, Ptr<ElementsKind>>(
                Ptr::to(&mut candidate.cast::<LoadUnsignedIntTypedArrayElement>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_new_cons_string(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 3>>,
    ) -> Ptr<NewConsString> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_NEW_CONS_STRING as u16 }>()
            && candidate.input_count() as usize == inputs.size_2();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<_, _, _, tuple_0, tuple_0, _>(candidate.options(), forward_as_tuple_2()) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size_2() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_rest_length(
        &self,
        hash: u32,
        inputs: Ptr<array_0_2<Ptr<ValueNode>>>,
        args: Ptr<i32>,
    ) -> Ptr<RestLength> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_REST_LENGTH as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<tuple_1_2>, Ptr<tuple_1<Ptr<i32>>>, 1, _, _, Ptr<i32>>(
                Ptr::to(&mut candidate.cast::<RestLength>().options()),
                Ptr::to(&mut forward_as_tuple(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin().__i, inputs.end().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn find_expression_test_type_of(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<LiteralFlag>,
    ) -> Ptr<TestTypeOf> {
        let it = self.available_expressions.find(hash.p());
        if it.eq(Ptr::to(&mut self.available_expressions.end())) {
            return Ptr::null();
        }
        let candidate = it.arrow().second.node;
        if candidate.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            // This expression was removed from the graph. Do not reuse it.
            self.available_expressions.erase(hash.p());
            return Ptr::null();
        }
        let sanity_check = candidate.is::<{ NodeBase::OPCODE_OF_TEST_TYPE_OF as u16 }>()
            && candidate.input_count() as usize == inputs.size();
        // DCHECK_IMPLIES(sanity_check, (static_properties_for_opcode(op) & candidate->properties()) ==
        //     candidate->properties());
        let epoch_check = true;
        if sanity_check && epoch_check {
            if tuple::eq::<Ptr<TupleLiteralFlag>, Ptr<tuple_1<Ptr<LiteralFlag>>>, 1, _, _, Ptr<LiteralFlag>>(
                Ptr::to(&mut candidate.cast::<TestTypeOf>().options()),
                Ptr::to(&mut forward_as_tuple_with_arg(args)),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
                    if (*inp).unwrap_identities_mut() != candidate.input_mut(i).node().unwrap_identities_mut() {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == inputs.size() {
                    return candidate.cast();
                }
            }
        }
        if !epoch_check {
            self.available_expressions.erase(hash.p());
        }
        Ptr::null()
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
    pub unsafe fn may_have_aliasing_contexts(&self) -> ContextSlotLoadsAlias { self.may_have_aliasing_contexts }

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
        &self,
        context: Ptr<ValueNode>,
        offset: i32,
        assigned: MaybeAssignedFlag,
    ) -> Ptr<ValueNode> {
        let map: Ptr<KnaMapValueNodeTuple> = if matches!(assigned, MaybeAssignedFlag::MaybeAssigned) {
            self.loaded_context_slots.p()
        } else {
            self.loaded_context_constants.p()
        };
        let it = map.find(Ptr::to(&mut tuple_3::<Ptr<ValueNode>>::new(context, offset)));
        if it.eq(Ptr::to(&mut map.end())) {
            return Ptr::null();
        }
        let value = it.arrow().second;
        if !value.is_null() {
            let unwrapped = value.unwrap_identities_mut();
            if unwrapped != value {
                map.find_mut(Ptr::to(&mut tuple_3::<Ptr<ValueNode>>::new(context, offset))).m().second = unwrapped;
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
        &self,
        context: Ptr<ValueNode>,
        offset: i32,
        assigned: MaybeAssignedFlag,
    ) -> Ptr<Ptr<ValueNode>> {
        let cached_value: Ptr<Ptr<ValueNode>> = if matches!(assigned, MaybeAssignedFlag::MaybeAssigned) {
            self.loaded_context_slots.index(Ptr::to(&mut tuple_3::<Ptr<ValueNode>>::new(context, offset)))
        } else {
            self.loaded_context_constants.index(Ptr::to(&mut tuple_3::<Ptr<ValueNode>>::new(context, offset)))
        };
        if !(*cached_value).is_null() {
            *cached_value.m() = (*cached_value).unwrap_identities_mut();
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
        &self,
        node: Ptr<CallBuiltin>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
        self.loaded_tagged_keyed_properties.clear();
        if !Self::builtin_invalidates_kna(node.builtin()) {
            return;
        }
        // Don't change known node aspects for simple field stores. The only
        // relevant side effect on these is writes to objects which invalidate
        // loaded properties and context slots, and we invalidate these already as
        // part of emitting the store.
        self.clear_unstable_node_aspects(is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
        self.loaded_tagged_keyed_properties.clear();
        self.clear_unstable_node_aspects_for_migration(node.receiver_input().node(), is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
        self.loaded_tagged_keyed_properties.clear();
        self.clear_unstable_node_aspects_for_migration(node.receiver_input().node(), is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_ensure_writable_fast_elements(
        &self,
        node: Ptr<EnsureWritableFastElements>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
        self.loaded_tagged_keyed_properties.clear();
        if self.clear_loaded_properties_for_key(PropertyKey::elements()) {
            if V8_FLAGS.trace_maglev_kna.to_value() && is_tracing_enabled {
                print_str(cout.p(), c"  * Removing non-constant cached [Elements]".p());
            }
        }
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_maybe_grow_fast_elements(
        &self,
        node: Ptr<MaybeGrowFastElements>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
        self.loaded_tagged_keyed_properties.clear();
        if self.clear_loaded_properties_for_key(PropertyKey::new(broker.length_string().base.base)) {
            if V8_FLAGS.trace_maglev_kna.to_value() && is_tracing_enabled {
                print_str(cout.p(), c"  * Removing non-constant cached \"length\" property".p());
            }
        }
        if self.clear_loaded_properties_for_key(PropertyKey::elements()) {
            if V8_FLAGS.trace_maglev_kna.to_value() && is_tracing_enabled {
                print_str(cout.p(), c"  * Removing non-constant cached [Elements]".p());
            }
        }
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_migrate_map_if_needed(
        &self,
        node: Ptr<MigrateMapIfNeeded>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
        self.loaded_tagged_keyed_properties.clear();
        self.clear_unstable_node_aspects_for_migration(node.receiver_input().node(), is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_store_map(
        &self,
        node: Ptr<StoreMap>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
        self.loaded_tagged_keyed_properties.clear();
        self.clear_unstable_node_aspects_for_store_map(node, is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_transition_elements_kind(
        &self,
        node: Ptr<TransitionElementsKind>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
        self.clear_unstable_node_aspects_for_elements_transition(node.transition_sources(), is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn mark_possible_side_effect_transition_elements_kind_or_check_map(
        &self,
        node: Ptr<TransitionElementsKindOrCheckMap>,
        broker: Ptr<JSHeapBroker>,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        self.increment_effect_epoch();
        self.clear_unstable_node_aspects_for_elements_transition(node.transition_sources(), is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn ensure_type_helper(
        &self,
        broker: Ptr<JSHeapBroker>,
        node: Ptr<ValueNode>,
        type_: NodeType,
        old_type: Ptr<NodeType>,
        update_type_on_contradiction: UpdateTypeOnContradiction,
    ) -> EnsureTypeResult {
        let current_type = self.get_type_unchecked(broker, node);
        if !old_type.is_null() {
            *old_type.m() = current_type;
        }
        let new_type = intersect_type(current_type, type_);
        if self.is_empty_node_type(new_type) {
            if *update_type_on_contradiction.to_ref() {
                self.get_or_create_info_for(broker, node).set_type(node_type::NONE);
            }
            return EnsureTypeResult::Contradiction;
        }
        if node_type_is(current_type, type_, NodeTypeIsVariant::AllowNone) {
            return EnsureTypeResult::AlreadyHadType;
        }
        self.get_or_create_info_for(broker, node).intersect_type(new_type);
        EnsureTypeResult::TypeUpdated
    }

    pub const EFFECT_EPOCH_FOR_PURE_INSTRUCTIONS: u32 = u32::MAX;

    pub const EFFECT_EPOCH_OVERFLOW: u32 = Self::EFFECT_EPOCH_FOR_PURE_INSTRUCTIONS - 1;

    #[inline]
    pub unsafe fn get_type_unchecked(&self, broker: Ptr<JSHeapBroker>, node: Ptr<ValueNode>) -> NodeType {
        // We first check the KnownNodeAspects in order to return the most precise
        // type possible.
        let info = self.try_get_info_for(node);
        if info.is_null() {
            // If this node has no NodeInfo (or not known type in its NodeInfo), we
            // fall back to its static type.
            return node.get_static_type(broker);
        }
        let mut actual_type = intersect_type(info.type_(), node.get_static_type(broker));
        if node.is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>() {
            // The returned value might be more precise than the one stored in the
            // node info.
            actual_type = intersect_type(actual_type, self.get_type_unchecked(broker, node.input_node_mut(0)));
        }
        actual_type
    }

    /// (elements, index) -> LoadFixedArrayElement. Flushed by any write that
    /// does not pass preserves_tagged_keyed_properties. Bounded by
    /// MAX_TAGGED_KEYED_PROPERTIES, since the map is copied at every clone.
    pub const MAX_TAGGED_KEYED_PROPERTIES: usize = 100;

    #[inline]
    pub unsafe fn construct(&self, pool: Ptr<KNAPool>) {
        self.m().pool = pool;
        self.m().loaded_constant_properties = KnaMapPropertyKey::new(self.pool.loaded_property_pool.p());
        self.m().loaded_properties = KnaMapPropertyKey::new(self.pool.loaded_property_pool.p());
        self.m().loaded_tagged_keyed_properties = KnaMapValueNodePair::new(self.pool.tagged_keyed_pool.p());
        self.m().loaded_context_constants = KnaMapValueNodeTuple::new(self.pool.context_slots_pool.p());
        self.m().loaded_context_slots = KnaMapValueNodeTuple::new(self.pool.context_slots_pool.p());
        self.m().available_expressions = KnaMap::new(self.pool.available_expressions_pool.p());
        self.m().side_effects_require_invalidation = false;
        self.m().may_have_aliasing_contexts = ContextSlotLoadsAlias::Never;
        self.m().effect_epoch = 0;
        self.m().node_infos = KnaMap::new(self.pool.node_infos_pool.p());
        self.m().virtual_objects = VirtualObjectList::new();
    }

    /// Copy constructor is defaulted but private so that we explicitly call the
    /// Clone method.
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().pool = other.pool;
        self.m().loaded_constant_properties = KnaMapPropertyKey::new_copy(other.loaded_constant_properties.p());
        self.m().loaded_properties = KnaMapPropertyKey::new_copy(other.loaded_properties.p());
        self.m().loaded_tagged_keyed_properties =
            KnaMapValueNodePair::new_copy(other.loaded_tagged_keyed_properties.p());
        self.m().loaded_context_constants = KnaMapValueNodeTuple::new_copy(other.loaded_context_constants.p());
        self.m().loaded_context_slots = KnaMapValueNodeTuple::new_copy(other.loaded_context_slots.p());
        self.m().available_expressions = KnaMap::new_copy(other.available_expressions.p());
        self.m().side_effects_require_invalidation = other.side_effects_require_invalidation;
        self.m().may_have_aliasing_contexts = other.may_have_aliasing_contexts;
        self.m().effect_epoch = other.effect_epoch;
        self.m().node_infos = KnaMap::new_copy(other.node_infos.p());
        self.m().virtual_objects = other.virtual_objects;
    }

    #[inline]
    pub unsafe fn try_find_loaded_property_property_key(
        &self,
        properties: Ptr<KnaMapPropertyKey>,
        lookup_start_object: Ptr<ValueNode>,
        name: PropertyKey,
    ) -> Ptr<ValueNode> {
        let props_for_name = properties.find(name.p());
        if props_for_name.eq(Ptr::to(&mut properties.end())) {
            return Ptr::null();
        }
        let it = props_for_name.arrow().second.find(lookup_start_object.p());
        if it.eq(Ptr::to(&mut props_for_name.arrow().second.end())) {
            return Ptr::null();
        }
        it.arrow().second.unwrap_identities_mut()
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
    pub unsafe fn get_canonical(mut node: Ptr<ValueNode>) -> Ptr<ValueNode> {
        node = node.unwrap_identities_and_returned_values();
        if node.is_tagged() {
            return node;
        }
        while node.is_conversion() {
            let input = node.input_node_mut(0).unwrap_identities_and_returned_values();
            if input.is_tagged() {
                break;
            }
            node = input;
        }
        node
    }

    #[inline]
    pub unsafe fn find_info_mut(&self, mut node: Ptr<ValueNode>) -> KnaMapIterator<Ptr<ValueNode>, NodeInfo> {
        node = Self::get_canonical(node);
        self.node_infos.find_mut(node.p())
    }

    #[inline]
    pub unsafe fn find_info(&self, mut node: Ptr<ValueNode>) -> KnaMapConstIteratorNodeInfo {
        node = Self::get_canonical(node);
        self.node_infos.find(node.p())
    }

    #[inline]
    pub unsafe fn is_valid(&self, it: KnaMapIterator<Ptr<ValueNode>, NodeInfo>) -> bool {
        it.ne(Ptr::to(&mut self.node_infos.end()))
    }

    #[inline]
    pub unsafe fn is_valid_const_iterator(&self, it: Ptr<KnaMapConstIteratorNodeInfo>) -> bool {
        (*it).ne(Ptr::to(&mut self.node_infos.end()))
    }
}

pub trait ForwardAsTuple<T, _Tp0, _Tp1>: Sized {
    unsafe fn forward_as_tuple(__t: Self, __t_2: Ptr<T>) -> tuple_2<Self, Ptr<T>>;
}

pub trait ForwardAsTupleWord32<T, U, _Tp0, _Tp1, _Tp2>: Sized {
    unsafe fn forward_as_tuple(__t: Self, __t_2: Ptr<T>, __t_3: Ptr<U>) -> tuple::tuple<Self, Ptr<T>, Ptr<U>>;
}

pub trait ForwardAsTupleI32<T, U, V, W, X, _Tp0, _Tp1, _Tp2, _Tp3, _Tp4, _Tp5>: Sized {
    unsafe fn forward_as_tuple(
        __t: Self,
        __t_2: Ptr<T>,
        __t_3: Ptr<U>,
        __t_4: Ptr<V>,
        __t_5: Ptr<W>,
        __t_6: Ptr<X>,
    ) -> tuple_6<Self, Ptr<T>, Ptr<U>, Ptr<V>, Ptr<W>, Ptr<X>>;
}

impl<NodeT: Copy, const N: u16> FindExpression<array_0_2<Ptr<ValueNode>>, NodeT, N> for KnownNodeAspects {
    #[inline(always)]
    unsafe fn find_expression(&self, hash: u32, inputs: Ptr<array_0_2<Ptr<ValueNode>>>) -> Ptr<NodeT> {
        KnownNodeAspects::find_expression_3::<NodeT, N>(self, hash, inputs)
    }
}

impl<T: Copy, const N: u16> FindExpression<array<Ptr<ValueNode>, 1>, T, N> for KnownNodeAspects {
    #[inline(always)]
    unsafe fn find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> Ptr<T> {
        KnownNodeAspects::find_expression::<T, 1, N>(self, hash, inputs)
    }
}

impl<T: Copy, const N: u16> FindExpression<array<Ptr<ValueNode>, 2>, T, N> for KnownNodeAspects {
    #[inline(always)]
    unsafe fn find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 2>>) -> Ptr<T> {
        KnownNodeAspects::find_expression::<T, 2, N>(self, hash, inputs)
    }
}

impl<Args0: Copy, Args1: Copy> FindExpressionWith2Args<2, AssertCondition, AbortReason, AssertInt32, Args0, Args1>
    for KnownNodeAspects
where
    Ptr<AssertCondition>: ForwardAsTuple<AbortReason, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<AssertCondition>,
        args_2: Ptr<AbortReason>,
    ) -> Ptr<AssertInt32> {
        KnownNodeAspects::find_expression_with_2_args_assert_int32::<Args0, Args1>(self, hash, inputs, args, args_2)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array_0_2<Ptr<ValueNode>>, bool, AssertPeeled, Args0> for KnownNodeAspects
where
    Ptr<bool>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array_0_2<Ptr<ValueNode>>>,
        args: Ptr<bool>,
    ) -> Ptr<AssertPeeled> {
        KnownNodeAspects::find_expression_with_arg_assert_peeled::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, ZoneCompactSet<MapRef>, AssumeMap, Args0>
    for KnownNodeAspects
where
    Ptr<ZoneCompactSet<MapRef>>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<ZoneCompactSet<MapRef>>,
    ) -> Ptr<AssumeMap> {
        KnownNodeAspects::find_expression_with_arg_assume_map::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, Operation, BigIntBinaryOperation, Args0>
    for KnownNodeAspects
where
    Ptr<Operation>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<Operation>,
    ) -> Ptr<BigIntBinaryOperation> {
        KnownNodeAspects::find_expression_with_arg_bigint_binary_operation::<Args0>(self, hash, inputs, args)
    }
}

impl FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, Operation, BigIntCompare, Ptr<Operation>> for KnownNodeAspects {
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<Operation>,
    ) -> Ptr<BigIntCompare> {
        KnownNodeAspects::find_expression_with_arg_bigint_compare(self, hash, inputs, args)
    }
}

rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, BuiltinStringPrototypeCharCodeOrCodePointAtMode, BuiltinStringPrototypeCharCodeOrCodePointAt, BuiltinStringPrototypeCharCodeOrCodePointAtMode>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 2>>, args: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAtMode>) -> Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt> = Self::find_expression_builtin_string_prototype_char_code_or_code_point_at);

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, CheckType, CheckDetectableCallable, Args0>
    for KnownNodeAspects
where
    Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckDetectableCallable> {
        KnownNodeAspects::find_expression_with_arg_check_detectable_callable::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, DeoptimizeReason, CheckDynamicValue, Args0>
    for KnownNodeAspects
where
    Ptr<DeoptimizeReason>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckDynamicValue> {
        KnownNodeAspects::find_expression_with_arg_check_dynamic_value::<Args0>(self, hash, inputs, args)
    }
}

impl FindExpressionWith2Args<1, Float64, DeoptimizeReason, CheckFloat64SameValue, Ptr<Float64>, Ptr<DeoptimizeReason>>
    for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<Float64>,
        args_2: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckFloat64SameValue> {
        KnownNodeAspects::find_expression_with_2_args_check_float64_same_value(self, hash, inputs, args, args_2)
    }
}

impl<Args0: Copy, Args1: Copy>
    FindExpressionWith2Args<2, AssertCondition, DeoptimizeReason, CheckInt32Condition, Args0, Args1>
    for KnownNodeAspects
where
    Ptr<AssertCondition>: ForwardAsTuple<DeoptimizeReason, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<AssertCondition>,
        args_2: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckInt32Condition> {
        KnownNodeAspects::find_expression_with_2_args::<Args0, Args1>(self, hash, inputs, args, args_2)
    }
}

impl FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, ExternalArrayType, CheckJSDataViewBounds, Ptr<ExternalArrayType>>
    for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<ExternalArrayType>,
    ) -> Ptr<CheckJSDataViewBounds> {
        KnownNodeAspects::find_expression_with_arg_check_js_data_view_bounds(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, CheckType, CheckJSReceiverOrNullOrUndefined, Args0>
    for KnownNodeAspects
where
    Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckJSReceiverOrNullOrUndefined> {
        KnownNodeAspects::find_expression_with_arg_check_js_receiver_or_null_or_undefined::<Args0>(
            self, hash, inputs, args,
        )
    }
}

rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, NodeType, CheckMaglevType, Ptr<NodeType>>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 1>>, args: Ptr<NodeType>) -> Ptr<CheckMaglevType> = Self::find_expression_check_maglev_type);
rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, ZoneCompactSet<MapRef>, CheckMapsWithAlreadyLoadedMap, Ptr<ZoneCompactSet<MapRef>>>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 2>>, args: Ptr<ZoneCompactSet<MapRef>>) -> Ptr<CheckMapsWithAlreadyLoadedMap> = Self::find_expression_check_maps_with_already_loaded_map);

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, ObjectConversion, CheckNumber, Args0>
    for KnownNodeAspects
where
    Ptr<ObjectConversion>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<ObjectConversion>,
    ) -> Ptr<CheckNumber> {
        KnownNodeAspects::find_expression_with_arg_check_number::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, CheckType, CheckString, Args0> for KnownNodeAspects
where
    Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckString> {
        KnownNodeAspects::find_expression_with_arg_check_string::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, CheckType, CheckStringOrOddball, Args0>
    for KnownNodeAspects
where
    Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckStringOrOddball> {
        KnownNodeAspects::find_expression_with_arg_check_string_or_oddball::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, CheckType, CheckStringOrStringWrapper, Args0>
    for KnownNodeAspects
where
    Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckStringOrStringWrapper> {
        KnownNodeAspects::find_expression_with_arg_check_string_or_string_wrapper::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, CheckType, CheckSymbol, Args0> for KnownNodeAspects
where
    Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckSymbol> {
        KnownNodeAspects::find_expression_with_arg_check_symbol::<Args0>(self, hash, inputs, args)
    }
}

rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, TypedArrayAccessMode, CheckTypedArrayValid, TypedArrayAccessMode>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 1>>, args: Ptr<TypedArrayAccessMode>) -> Ptr<CheckTypedArrayValid> = Self::find_expression_check_typed_array_valid);

impl<Args0: Copy, Args1: Copy> FindExpressionWith2Args<1, HeapObjectRef, DeoptimizeReason, CheckValue, Args0, Args1>
    for KnownNodeAspects
where
    Ptr<HeapObjectRef>: ForwardAsTuple<DeoptimizeReason, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<HeapObjectRef>,
        args_2: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckValue> {
        KnownNodeAspects::find_expression_with_2_args_check_value::<Args0, Args1>(self, hash, inputs, args, args_2)
    }
}

impl FindExpressionWith2Args<1, i32, DeoptimizeReason, CheckValueEqualsInt32, Ptr<i32>, Ptr<DeoptimizeReason>>
    for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<i32>,
        args_2: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckValueEqualsInt32> {
        KnownNodeAspects::find_expression_with_2_args_check_value_equals_int32(self, hash, inputs, args, args_2)
    }
}

impl
    FindExpressionWith2Args<
        1,
        InternalizedStringRef,
        DeoptimizeReason,
        CheckValueEqualsString,
        Ptr<InternalizedStringRef>,
        Ptr<DeoptimizeReason>,
    > for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<InternalizedStringRef>,
        args_2: Ptr<DeoptimizeReason>,
    ) -> Ptr<CheckValueEqualsString> {
        KnownNodeAspects::find_expression_with_2_args_check_value_equals_string(self, hash, inputs, args, args_2)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, CheckType, CheckedInternalizedString, Args0>
    for KnownNodeAspects
where
    Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckedInternalizedString> {
        KnownNodeAspects::find_expression_with_arg_checked_internalized_string::<Args0>(self, hash, inputs, args)
    }
}

impl FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, NodeType, CheckedNumberOrOddballToFloat64, Ptr<NodeType>>
    for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<CheckedNumberOrOddballToFloat64> {
        KnownNodeAspects::find_expression_with_arg_checked_number_or_oddball_to_float64(self, hash, inputs, args)
    }
}

impl FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, NodeType, CheckedNumberOrOddballToHoleyFloat64, Ptr<NodeType>>
    for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<CheckedNumberOrOddballToHoleyFloat64> {
        KnownNodeAspects::find_expression_with_arg_checked_number_or_oddball_to_holey_float64(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, CheckType, CheckedObjectToIndex, Args0>
    for KnownNodeAspects
where
    Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<CheckedObjectToIndex> {
        KnownNodeAspects::find_expression_with_arg_checked_object_to_index::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, Operation, Float64Compare, Args0>
    for KnownNodeAspects
where
    Ptr<Operation>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<Operation>,
    ) -> Ptr<Float64Compare> {
        KnownNodeAspects::find_expression_with_arg_float64_compare::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy>
    FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, Float64Ieee754BinaryIeee754Function, Float64Ieee754Binary, Args0>
    for KnownNodeAspects
where
    Ptr<Float64Ieee754BinaryIeee754Function>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<Float64Ieee754BinaryIeee754Function>,
    ) -> Ptr<Float64Ieee754Binary> {
        KnownNodeAspects::find_expression_with_arg_float64_ieee754_binary::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy>
    FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, Float64Ieee754UnaryIeee754Function, Float64Ieee754Unary, Args0>
    for KnownNodeAspects
where
    Ptr<Float64Ieee754UnaryIeee754Function>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<Float64Ieee754UnaryIeee754Function>,
    ) -> Ptr<Float64Ieee754Unary> {
        KnownNodeAspects::find_expression_with_arg_float64_ieee754_unary::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, Float64RoundKind, Float64Round, Args0>
    for KnownNodeAspects
where
    Ptr<Float64RoundKind>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<Float64RoundKind>,
    ) -> Ptr<Float64Round> {
        KnownNodeAspects::find_expression_with_arg_float64_round::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, bool, Float64ToBoolean, Args0> for KnownNodeAspects
where
    Ptr<bool>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<bool>,
    ) -> Ptr<Float64ToBoolean> {
        KnownNodeAspects::find_expression_with_arg_float64_to_boolean::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, NumberConversionMode, Float64ToTagged, Args0>
    for KnownNodeAspects
where
    Ptr<NumberConversionMode>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NumberConversionMode>,
    ) -> Ptr<Float64ToTagged> {
        KnownNodeAspects::find_expression_with_arg_float64_to_tagged::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, NumberConversionMode, HoleyFloat64ToTagged, Args0>
    for KnownNodeAspects
where
    Ptr<NumberConversionMode>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NumberConversionMode>,
    ) -> Ptr<HoleyFloat64ToTagged> {
        KnownNodeAspects::find_expression_with_arg_holey_float64_to_tagged::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, Operation, Int32Compare, Args0> for KnownNodeAspects
where
    Ptr<Operation>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<Operation>,
    ) -> Ptr<Int32Compare> {
        KnownNodeAspects::find_expression_with_arg_int32_compare::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, bool, Int32ToBoolean, Args0> for KnownNodeAspects
where
    Ptr<bool>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<bool>,
    ) -> Ptr<Int32ToBoolean> {
        KnownNodeAspects::find_expression_with_arg_int32_to_boolean::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, NumberConversionMode, Int32ToNumber, Args0>
    for KnownNodeAspects
where
    Ptr<NumberConversionMode>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NumberConversionMode>,
    ) -> Ptr<Int32ToNumber> {
        KnownNodeAspects::find_expression_with_arg_int32_to_number::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, bool, IntPtrToBoolean, Args0> for KnownNodeAspects
where
    Ptr<bool>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<bool>,
    ) -> Ptr<IntPtrToBoolean> {
        KnownNodeAspects::find_expression_with_arg_int_ptr_to_boolean::<Args0>(self, hash, inputs, args)
    }
}

rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, i32, LoadContextSlot, Ptr<i32>>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 1>>, args: Ptr<i32>) -> Ptr<LoadContextSlot> = Self::find_expression_load_context_slot);

impl<Args1: Copy> FindExpressionWith2Args<1, i32, MaybeAssignedFlag, LoadContextSlotNoCells, Ptr<i32>, Args1>
    for KnownNodeAspects
where
    Ptr<i32>: ForwardAsTuple<MaybeAssignedFlag, Ptr<i32>, Args1>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<i32>,
        args_2: Ptr<MaybeAssignedFlag>,
    ) -> Ptr<LoadContextSlotNoCells> {
        KnownNodeAspects::find_expression_load_context_slot_no_cells::<Args1>(self, hash, inputs, args, args_2)
    }
}

rt::forward!(KnownNodeAspects as FindExpressionWith2Args<1, JSTypedArrayRef, ElementsKind, LoadDoubleConstantTypedArrayElement, Ptr<JSTypedArrayRef>, Ptr<ElementsKind>>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 1>>, args: Ptr<JSTypedArrayRef>, args_2: Ptr<ElementsKind>) -> Ptr<LoadDoubleConstantTypedArrayElement> = Self::find_expression_load_double_constant_typed_array_element);
rt::forward!(KnownNodeAspects as maglev_reducer::FindExpression<LoadDoubleDataViewElement>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 4>>, args: Ptr<ExternalArrayType>) -> Ptr<LoadDoubleDataViewElement> = Self::find_expression_load_double_data_view_element);
rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, ElementsKind, LoadDoubleTypedArrayElement, Ptr<ElementsKind>>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 2>>, args: Ptr<ElementsKind>) -> Ptr<LoadDoubleTypedArrayElement> = Self::find_expression_load_double_typed_array_element);
rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, i32, LoadFloat64, i32>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 1>>, args: Ptr<i32>) -> Ptr<LoadFloat64> = Self::find_expression_load_float64);
rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, i32, LoadInt32, i32>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 1>>, args: Ptr<i32>) -> Ptr<LoadInt32> = Self::find_expression_load_int32);
rt::forward!(KnownNodeAspects as maglev_reducer::FindExpression<LoadInt32DataViewElement>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 4>>, args: Ptr<ExternalArrayType>) -> Ptr<LoadInt32DataViewElement> = Self::find_expression_load_int32_data_view_element);
rt::forward!(KnownNodeAspects as FindExpressionWith2Args<1, JSTypedArrayRef, ElementsKind, LoadSignedIntConstantTypedArrayElement, Ptr<JSTypedArrayRef>, Ptr<ElementsKind>>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 1>>, args: Ptr<JSTypedArrayRef>, args_2: Ptr<ElementsKind>) -> Ptr<LoadSignedIntConstantTypedArrayElement> = Self::find_expression_load_signed_int_constant_typed_array_element);
rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, ElementsKind, LoadSignedIntTypedArrayElement, Ptr<ElementsKind>>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 2>>, args: Ptr<ElementsKind>) -> Ptr<LoadSignedIntTypedArrayElement> = Self::find_expression_load_signed_int_typed_array_element);
rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, ElementsKind, LoadTypedArrayLength, Ptr<ElementsKind>>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 1>>, args: Ptr<ElementsKind>) -> Ptr<LoadTypedArrayLength> = Self::find_expression_load_typed_array_length);
rt::forward!(KnownNodeAspects as maglev_reducer::FindExpression<LoadUint32DataViewElement>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 4>>, args: Ptr<ExternalArrayType>) -> Ptr<LoadUint32DataViewElement> = Self::find_expression_load_uint32_data_view_element);
rt::forward!(KnownNodeAspects as FindExpressionWith2Args<1, JSTypedArrayRef, ElementsKind, LoadUnsignedIntConstantTypedArrayElement, Ptr<JSTypedArrayRef>, Ptr<ElementsKind>>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 1>>, args: Ptr<JSTypedArrayRef>, args_2: Ptr<ElementsKind>) -> Ptr<LoadUnsignedIntConstantTypedArrayElement> = Self::find_expression_load_unsigned_int_constant_typed_array_element);
rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, ElementsKind, LoadUnsignedIntTypedArrayElement, Ptr<ElementsKind>>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 2>>, args: Ptr<ElementsKind>) -> Ptr<LoadUnsignedIntTypedArrayElement> = Self::find_expression_load_unsigned_int_typed_array_element);
rt::forward!(KnownNodeAspects as FindExpression<array<Ptr<ValueNode>, 3>, NewConsString, 0>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 3>>) -> Ptr<NewConsString> = Self::find_expression_new_cons_string);
rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array_0_2<Ptr<ValueNode>>, i32, RestLength, i32>: find_expression(&self, hash: u32, inputs: Ptr<array_0_2<Ptr<ValueNode>>>, args: Ptr<i32>) -> Ptr<RestLength> = Self::find_expression_rest_length);

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 2>, StringEqualInputMode, StringEqual, Args0>
    for KnownNodeAspects
where
    Ptr<StringEqualInputMode>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 2>>,
        args: Ptr<StringEqualInputMode>,
    ) -> Ptr<StringEqual> {
        KnownNodeAspects::find_expression_with_arg::<Args0>(self, hash, inputs, args)
    }
}

rt::forward!(KnownNodeAspects as FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, LiteralFlag, TestTypeOf, Ptr<LiteralFlag>>: find_expression(&self, hash: u32, inputs: Ptr<array<Ptr<ValueNode>, 1>>, args: Ptr<LiteralFlag>) -> Ptr<TestTypeOf> = Self::find_expression_test_type_of);

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, CheckType, TestUndetectable, Args0>
    for KnownNodeAspects
where
    Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<TestUndetectable> {
        KnownNodeAspects::find_expression_with_arg_test_undetectable::<Args0>(self, hash, inputs, args)
    }
}

impl FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, NameRef, ThrowReferenceErrorIfTdzHole, Ptr<NameRef>>
    for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NameRef>,
    ) -> Ptr<ThrowReferenceErrorIfTdzHole> {
        KnownNodeAspects::find_expression_with_arg_throw_reference_error_if_tdz_hole(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, CheckType, ToBoolean, Args0> for KnownNodeAspects
where
    Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<ToBoolean> {
        KnownNodeAspects::find_expression_with_arg_to_boolean::<Args0>(self, hash, inputs, args)
    }
}

impl<Args0: Copy> FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, CheckType, ToBooleanLogicalNot, Args0>
    for KnownNodeAspects
where
    Ptr<CheckType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<CheckType>,
    ) -> Ptr<ToBooleanLogicalNot> {
        KnownNodeAspects::find_expression_with_arg_to_boolean_logical_not::<Args0>(self, hash, inputs, args)
    }
}

impl FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, NodeType, TruncateCheckedNumberOrOddballToInt32, Ptr<NodeType>>
    for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<TruncateCheckedNumberOrOddballToInt32> {
        KnownNodeAspects::find_expression_with_arg_truncate_checked_number_or_oddball_to_int32(self, hash, inputs, args)
    }
}

impl<Args0: Copy>
    FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, NodeType, TruncateUnsafeNumberOrOddballToInt32, Args0>
    for KnownNodeAspects
where
    Ptr<NodeType>: maglev_kna_map::ForwardAsTuple<Args0>,
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<TruncateUnsafeNumberOrOddballToInt32> {
        KnownNodeAspects::find_expression_with_arg_truncate_unsafe_number_or_oddball_to_int32::<Args0>(
            self, hash, inputs, args,
        )
    }
}

impl FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, NodeType, UnsafeNumberOrOddballToFloat64, Ptr<NodeType>>
    for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<UnsafeNumberOrOddballToFloat64> {
        KnownNodeAspects::find_expression_with_arg_unsafe_number_or_oddball_to_float64(self, hash, inputs, args)
    }
}

impl FindExpressionWithArgs<array<Ptr<ValueNode>, 1>, NodeType, UnsafeNumberOrOddballToHoleyFloat64, Ptr<NodeType>>
    for KnownNodeAspects
{
    #[inline(always)]
    unsafe fn find_expression(
        &self,
        hash: u32,
        inputs: Ptr<array<Ptr<ValueNode>, 1>>,
        args: Ptr<NodeType>,
    ) -> Ptr<UnsafeNumberOrOddballToHoleyFloat64> {
        KnownNodeAspects::find_expression_with_arg_unsafe_number_or_oddball_to_holey_float64(self, hash, inputs, args)
    }
}

impl KnownNodeAspectsDeleter {
    #[inline]
    pub unsafe fn call(self, kna: Ptr<KnownNodeAspects>) {
        let pool = kna.pool;
        kna.destroy();
        pool.free(kna);
    }
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn make(mut pool: Ptr<KNAPool>) -> unique_ptr<Self, KnownNodeAspectsDeleter> {
        pool.make_kna_pool(pool.p())
    }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Self, KnownNodeAspectsDeleter> {
        self.pool.make_known_node_aspects(self.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownMapsMerger<MapContainer> {
    pub broker: Ptr<JSHeapBroker>,
    pub zone: Ptr<Zone>,
    pub requested_maps: Ptr<MapContainer>,
    pub intersect_set: ZoneCompactSet<MapRef>,
    pub known_maps_are_subset_of_requested_maps: bool,
    pub existing_known_maps_found: bool,
    pub emit_check_with_migration: bool,
    pub any_map_is_unstable: bool,
    pub node_type: NodeType,
}

impl<MapContainer: Copy> KnownMapsMerger<MapContainer> {
    #[inline]
    pub unsafe fn new(broker: Ptr<JSHeapBroker>, zone: Ptr<Zone>, requested_maps: Ptr<MapContainer>) -> Self {
        Self {
            broker,
            zone,
            requested_maps,
            intersect_set: ZoneCompactSet::new(),
            known_maps_are_subset_of_requested_maps: true,
            existing_known_maps_found: true,
            emit_check_with_migration: false,
            any_map_is_unstable: false,
            node_type: empty_node_type(),
        }
    }

    /// Returns false if the object now has the empty type, true otherwise.
    #[inline]
    pub unsafe fn update_known_node_aspects(
        &self,
        object: Ptr<ValueNode>,
        known_node_aspects: Ptr<KnownNodeAspects>,
    ) -> bool {
        // Update known maps.
        let node_info = known_node_aspects.get_or_create_info_for(self.broker, object);
        if !node_info.set_possible_maps(
            self.intersect_set.p(),
            self.any_map_is_unstable,
            self.node_type,
            self.broker,
            known_node_aspects,
        ) {
            return false;
        }
        // Make sure known_node_aspects.side_effects_require_invalidation is updated
        // in case any_map_is_unstable changed to true for this object
        // -- this can happen if this was an intersection with the universal set
        // which added new possible unstable maps.
        if self.any_map_is_unstable {
            known_node_aspects.mark_side_effects_require_invalidation();
        }
        // At this point, known_node_aspects.side_effects_require_invalidation may
        // be true despite there no longer being any unstable maps for any nodes (if
        // this was the only node with unstable maps and this intersection removed
        // those). This is ok, because that's at worst just an overestimate -- we
        // could track whether this node's any_map_is_unstable flipped
        // from true to false, but this is likely overkill. Insert stable map
        // dependencies which weren't inserted yet. This is only needed if our set
        // of known maps was empty and we created it anew based on maps we checked.
        if !self.existing_known_maps_found {
            let begin = self.intersect_set.begin();
            let end = self.intersect_set.end();
            while begin.ne(end) {
                let map = begin.deref();
                if map.is_stable() {
                    self.broker.dependencies().depend_on_stable_map(map);
                }
                begin.inc();
            }
        } else {
            // TODO(victorgomes): Add a DCHECK_SLOW that checks if the maps already
            // exist in the CompilationDependencySet.
        }
        true
    }

    #[inline]
    pub unsafe fn known_maps_are_subset_of_requested_maps(&self) -> bool {
        self.known_maps_are_subset_of_requested_maps
    }

    #[inline]
    pub unsafe fn intersect_set(&self) -> Ptr<ZoneCompactSet<MapRef>> { self.intersect_set.p() }

    #[inline]
    pub unsafe fn node_type(&self) -> NodeType { self.node_type }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn insert_map(&self, map: MapRef) {
        if map.is_migration_target() {
            self.m().emit_check_with_migration = true;
        }
        let mut new_type = static_type_for_map(map, self.broker);
        if new_type == node_type::HEAP_NUMBER {
            new_type = union_type(new_type, node_type::SMI);
        }
        self.m().node_type = union_type(self.node_type, new_type);
        if !map.is_stable() {
            self.m().any_map_is_unstable = true;
        }
        self.intersect_set.insert::<ZoneCompactSetTraitsMapRef, ObjectData>(map, self.zone());
    }
}

impl KnownMapsMerger<SmallVector<MapRef, 1>> {
    #[inline]
    pub unsafe fn intersect_with_known_node_aspects(
        &self,
        object: Ptr<ValueNode>,
        known_node_aspects: Ptr<KnownNodeAspects>,
    ) {
        let node_info = known_node_aspects.try_get_info_for(object);
        let type_: NodeType = if !node_info.is_null() { node_info.type_() } else { node_type::UNKNOWN };
        // KnownMapsMerger is for avoiding map checks that we've already done, so
        // only consider non-stale maps here.
        if !node_info.is_null() && node_info.possible_maps_are_known() && !node_info.maps_are_stale() {
            // TODO(v8:7700): Make intersection non-quadratic.
            let range = node_info.possible_maps();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let possible_map = begin.deref();
                if find_map_ref(self.requested_maps.begin(), self.requested_maps.end(), possible_map.p())
                    != self.requested_maps.end()
                {
                    // No need to add dependencies, we already have them for all known
                    // possible maps.
                    // Filter maps which are impossible given this objects type. Since we
                    // want to prove that an object with map `map` is not an instance of
                    // `type`, we cannot use `static_type_for_map`, as it only provides an
                    // approximation. This filtering is done to avoid creating
                    // non-sensical types later (e.g. if we think only a non-string map
                    // is possible, after a string check).
                    if is_instance_of_node_type(possible_map, type_, self.broker)
                        || (possible_map.is_heap_number_map() && node_type_can_be(type_, node_type::SMI))
                    {
                        self.insert_map(possible_map);
                    }
                } else {
                    self.m().known_maps_are_subset_of_requested_maps = false;
                }
                begin.inc();
            }
            if self.intersect_set.is_empty() {
                // TODO(marja): Refactor to return false here explicitly.
                self.m().node_type = empty_node_type();
            }
        } else {
            // A missing entry here means the universal set, i.e., we don't know
            // anything about the possible maps of the object. Intersect with the
            // universal set, which means just insert all requested maps.
            self.m().known_maps_are_subset_of_requested_maps = false;
            self.m().existing_known_maps_found = false;
            for map in rt::values(self.requested_maps.begin(), self.requested_maps.end()) {
                self.insert_map(map);
            }
        }
    }
}

impl KnownMapsMerger<Vector<MapRef>> {
    #[inline]
    pub unsafe fn intersect_with_known_node_aspects(
        &self,
        object: Ptr<ValueNode>,
        known_node_aspects: Ptr<KnownNodeAspects>,
    ) {
        let node_info = known_node_aspects.try_get_info_for(object);
        let type_: NodeType = if !node_info.is_null() { node_info.type_() } else { node_type::UNKNOWN };
        // KnownMapsMerger is for avoiding map checks that we've already done, so
        // only consider non-stale maps here.
        if !node_info.is_null() && node_info.possible_maps_are_known() && !node_info.maps_are_stale() {
            // TODO(v8:7700): Make intersection non-quadratic.
            let range = node_info.possible_maps();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let possible_map = begin.deref();
                if find_map_ref(self.requested_maps.begin(), self.requested_maps.end(), possible_map.p())
                    != self.requested_maps.end()
                {
                    // No need to add dependencies, we already have them for all known
                    // possible maps.
                    // Filter maps which are impossible given this objects type. Since we
                    // want to prove that an object with map `map` is not an instance of
                    // `type`, we cannot use `static_type_for_map`, as it only provides an
                    // approximation. This filtering is done to avoid creating
                    // non-sensical types later (e.g. if we think only a non-string map
                    // is possible, after a string check).
                    if is_instance_of_node_type(possible_map, type_, self.broker)
                        || (possible_map.is_heap_number_map() && node_type_can_be(type_, node_type::SMI))
                    {
                        self.insert_map(possible_map);
                    }
                } else {
                    self.m().known_maps_are_subset_of_requested_maps = false;
                }
                begin.inc();
            }
            if self.intersect_set.is_empty() {
                // TODO(marja): Refactor to return false here explicitly.
                self.m().node_type = empty_node_type();
            }
        } else {
            // A missing entry here means the universal set, i.e., we don't know
            // anything about the possible maps of the object. Intersect with the
            // universal set, which means just insert all requested maps.
            self.m().known_maps_are_subset_of_requested_maps = false;
            self.m().existing_known_maps_found = false;
            for map in rt::values(self.requested_maps.begin(), self.requested_maps.end()) {
                self.insert_map(map);
            }
        }
    }

    #[inline]
    pub unsafe fn emit_check_with_migration(&self) -> bool { self.emit_check_with_migration }

    #[inline]
    pub unsafe fn requested_maps_admit_smis(&self) -> bool {
        any_of_4(self.requested_maps.begin(), self.requested_maps.end(), |map: MapRef| map.is_heap_number_map())
    }
}

impl KnownMapsMerger<ZoneCompactSet<MapRef>> {
    #[inline]
    pub unsafe fn intersect_with_known_node_aspects(
        &self,
        object: Ptr<ValueNode>,
        known_node_aspects: Ptr<KnownNodeAspects>,
    ) {
        let node_info = known_node_aspects.try_get_info_for(object);
        let type_: NodeType = if !node_info.is_null() { node_info.type_() } else { node_type::UNKNOWN };
        // KnownMapsMerger is for avoiding map checks that we've already done, so
        // only consider non-stale maps here.
        if !node_info.is_null() && node_info.possible_maps_are_known() && !node_info.maps_are_stale() {
            // TODO(v8:7700): Make intersection non-quadratic.
            let range = node_info.possible_maps();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let possible_map = begin.deref();
                if find_const_iterator(self.requested_maps.begin(), self.requested_maps.end(), possible_map.p())
                    .ne(self.requested_maps.end())
                {
                    // No need to add dependencies, we already have them for all known
                    // possible maps.
                    // Filter maps which are impossible given this objects type. Since we
                    // want to prove that an object with map `map` is not an instance of
                    // `type`, we cannot use `static_type_for_map`, as it only provides an
                    // approximation. This filtering is done to avoid creating
                    // non-sensical types later (e.g. if we think only a non-string map
                    // is possible, after a string check).
                    if is_instance_of_node_type(possible_map, type_, self.broker)
                        || (possible_map.is_heap_number_map() && node_type_can_be(type_, node_type::SMI))
                    {
                        self.insert_map(possible_map);
                    }
                } else {
                    self.m().known_maps_are_subset_of_requested_maps = false;
                }
                begin.inc();
            }
            if self.intersect_set.is_empty() {
                // TODO(marja): Refactor to return false here explicitly.
                self.m().node_type = empty_node_type();
            }
        } else {
            // A missing entry here means the universal set, i.e., we don't know
            // anything about the possible maps of the object. Intersect with the
            // universal set, which means just insert all requested maps.
            self.m().known_maps_are_subset_of_requested_maps = false;
            self.m().existing_known_maps_found = false;
            let begin = self.requested_maps.begin();
            let end = self.requested_maps.end();
            while begin.ne(end) {
                let map = begin.deref();
                self.insert_map(map);
                begin.inc();
            }
        }
    }

    #[inline]
    pub unsafe fn requested_maps_admit_smis(&self) -> bool {
        any_of_4(self.requested_maps.begin(), self.requested_maps.end(), |map: MapRef| map.is_heap_number_map())
    }
}

impl KnownMapsMerger<ZoneVector<MapRef>> {
    #[inline]
    pub unsafe fn intersect_with_known_node_aspects(
        &self,
        object: Ptr<ValueNode>,
        known_node_aspects: Ptr<KnownNodeAspects>,
    ) {
        let node_info = known_node_aspects.try_get_info_for(object);
        let type_: NodeType = if !node_info.is_null() { node_info.type_() } else { node_type::UNKNOWN };
        // KnownMapsMerger is for avoiding map checks that we've already done, so
        // only consider non-stale maps here.
        if !node_info.is_null() && node_info.possible_maps_are_known() && !node_info.maps_are_stale() {
            // TODO(v8:7700): Make intersection non-quadratic.
            let range = node_info.possible_maps();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let possible_map = begin.deref();
                if find_map_ref(self.requested_maps.begin(), self.requested_maps.end(), possible_map.p())
                    != self.requested_maps.end()
                {
                    // No need to add dependencies, we already have them for all known
                    // possible maps.
                    // Filter maps which are impossible given this objects type. Since we
                    // want to prove that an object with map `map` is not an instance of
                    // `type`, we cannot use `static_type_for_map`, as it only provides an
                    // approximation. This filtering is done to avoid creating
                    // non-sensical types later (e.g. if we think only a non-string map
                    // is possible, after a string check).
                    if is_instance_of_node_type(possible_map, type_, self.broker)
                        || (possible_map.is_heap_number_map() && node_type_can_be(type_, node_type::SMI))
                    {
                        self.insert_map(possible_map);
                    }
                } else {
                    self.m().known_maps_are_subset_of_requested_maps = false;
                }
                begin.inc();
            }
            if self.intersect_set.is_empty() {
                // TODO(marja): Refactor to return false here explicitly.
                self.m().node_type = empty_node_type();
            }
        } else {
            // A missing entry here means the universal set, i.e., we don't know
            // anything about the possible maps of the object. Intersect with the
            // universal set, which means just insert all requested maps.
            self.m().known_maps_are_subset_of_requested_maps = false;
            self.m().existing_known_maps_found = false;
            for map in rt::values(self.requested_maps.begin(), self.requested_maps.end()) {
                self.insert_map(map);
            }
        }
    }
}

pub static RED: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\x1b[31m".as_ptr()));

pub static GREEN: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\x1b[32m".as_ptr()));

pub static YELLOW: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\x1b[33m".as_ptr()));

pub static CYAN: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\x1b[36m".as_ptr()));

pub static RESET: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\x1b[0m".as_ptr()));

pub static BOLD: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\x1b[1m".as_ptr()));

pub unsafe fn print_possible_maps(os: Ptr<ostream>, maps: Ptr<ZoneCompactSet<MapRef>>) {
    print_str(os, c"{ ".p());
    let mut first = true;
    let begin = maps.begin();
    let end = maps.end();
    while begin.ne(end) {
        let map = begin.deref();
        if !first {
            print_str(os, c", ".p());
        }
        first = false;
        print_brief(os, Ptr::to(&mut Brief::new(map.object().deref().base.base)));
        begin.inc();
    }
    print_str(os, c" }".p());
}

pub unsafe fn trace_merge(node: Ptr<ValueNode>, lhs: Ptr<NodeInfo>, rhs: Ptr<NodeInfo>) {
    // Only print if there is something interesting to merge.
    if !lhs.possible_maps_are_known() && !rhs.possible_maps_are_known() {
        return;
    }
    print_str(
        print_str(
            print_print_node_label(
                print_str(print_str(cout.p(), *YELLOW.p()), c"[KNA] Merge: ".p()),
                Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
            ),
            c" ".p(),
        ),
        *RESET.p(),
    );
    if lhs.possible_maps_are_known() {
        print_possible_maps(cout.p(), lhs.possible_maps());
    } else {
        print_str(cout.p(), c"<unknown>".p());
    }
    print_str(print_str(cout.p(), c" (stale=".p()).shl_bool(lhs.maps_are_stale()), c") U ".p());
    if rhs.possible_maps_are_known() {
        print_possible_maps(cout.p(), rhs.possible_maps());
    } else {
        print_str(cout.p(), c"<unknown>".p());
    }
    print_str(print_str(cout.p(), c" (stale=".p()).shl_bool(rhs.maps_are_stale()), c")".p()).shl(Some(endl_plain));
}

pub trait DestructivelyMergeWith<T, U, MergeFunc, KeepLhsOnlyFunc>: Sized {
    unsafe fn destructively_merge_with(&self, rhs: Ptr<Self>, merge: Ptr<T>, keep_lhs_only: Ptr<U>);
}

/// Destructively merges the right map into the left map, such that the left
/// map is mutated to become the result. Values that are in both maps are
/// passed to `merge` to be merged with each other -- the LHS here is expected
/// to be mutated. Entries only in the left map are passed to `keep_lhs_only`,
/// which may also mutate the value and decides whether the entry survives;
/// entries only in the right map are dropped. Both functors see keys in
/// ascending order.
pub unsafe fn destructively_merge<Key: Copy, Value: Copy, MergeFunc: Copy, KeepLhsOnlyFunc: Copy, T: Copy, U: Copy>(
    lhs_map: Ptr<KnaMap<Key, Value, 8, 9>>,
    rhs_map: Ptr<KnaMap<Key, Value, 8, 9>>,
    merge: Ptr<T>,
    keep_lhs_only: Ptr<U>,
) where
    KnaMap<Key, Value, 8, 9>: DestructivelyMergeWith<T, U, MergeFunc, KeepLhsOnlyFunc>,
{
    <KnaMap<Key, Value, 8, 9> as DestructivelyMergeWith<T, U, MergeFunc, KeepLhsOnlyFunc>>::destructively_merge_with(
        &lhs_map,
        rhs_map,
        merge,
        keep_lhs_only,
    );
}

/// Destructively intersects the right map into the left map, such that the
/// left map is mutated to become the result of the intersection. Values that
/// are in both maps are passed to the merging function to be merged with each
/// other -- again, the LHS here is expected to be mutated.
pub unsafe fn destructively_intersect<Key: Copy, Value: Copy, MergeFunc: Copy, T: Copy>(
    lhs_map: Ptr<KnaMap<Key, Value, 8, 9>>,
    rhs_map: Ptr<KnaMap<Key, Value, 8, 9>>,
    func: Ptr<T>,
) where
    KnaMap<Key, Value, 8, 9>: DestructivelyMergeWith<T, NeverKeepLhsOnly, MergeFunc, NeverKeepLhsOnly>,
{
    destructively_merge::<_, _, MergeFunc, NeverKeepLhsOnly, _, NeverKeepLhsOnly>(
        lhs_map,
        rhs_map,
        func,
        Ptr::to(&mut rt::zeroed!(NeverKeepLhsOnly)),
    );
}

// LINT.IfChange(LoopInvariantFacts)

/// Membership queries against a sorted ZoneSet, advanced in lock step with a
/// caller iterating its own sorted container: between Resets, keys must be
/// queried in ascending order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IgnoreListCursor<Key> {
    pub set: Ptr<ZoneSet<Key>>,
    pub it: __tree_const_iterator<Key, Ptr<__tree_node<Key, Key>>>,
    pub _of: PhantomData<Key>,
}

impl<Key: Copy> IgnoreListCursor<Key> {
    #[inline]
    pub unsafe fn new(set: Ptr<ZoneSet<Key>>) -> Self { Self { set, it: set.begin(), _of: PhantomData } }
}

impl IgnoreListCursor<tuple_3<Ptr<ValueNode>>> {
    #[inline]
    pub unsafe fn contains(&self, key: Ptr<tuple_3<Ptr<ValueNode>>>) -> bool {
        while ne_tree_const_iterator(self.it, self.set.end())
            && lt_strong_ordering_2(cmp_value_node(self.it.deref(), key), CmpUnspecifiedParam { _empty: 0 })
        {
            self.it.inc();
        }
        ne_tree_const_iterator(self.it, self.set.end()) && eq_value_node(self.it.deref(), key)
    }
}

impl IgnoreListCursor<PropertyKey> {
    #[inline]
    pub unsafe fn contains(&self, key: Ptr<PropertyKey>) -> bool {
        while ne_tree_const_iterator(self.it, self.set.end()) && (*self.it.deref()).lt(*key) {
            self.it.inc();
        }
        ne_tree_const_iterator(self.it, self.set.end()) && (*self.it.deref()).eq(*key)
    }
}

impl IgnoreListCursor<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn contains(&self, key: Ptr<Ptr<ValueNode>>) -> bool {
        while ne_tree_const_iterator(self.it, self.set.end()) && *self.it.deref() < *key {
            self.it.inc();
        }
        ne_tree_const_iterator(self.it, self.set.end()) && *self.it.deref() == *key
    }

    #[inline]
    pub unsafe fn reset(&self) { self.m().it = self.set.begin(); }
}

impl<Key: Copy> NewWithZone<Ptr<ZoneSet<Key>>, false, (), (), (), false> for IgnoreListCursor<Key> {
    #[inline(always)]
    unsafe fn new(set: Ptr<ZoneSet<Key>>) -> Self { IgnoreListCursor::<Key>::new(set) }
}

/// Decides whether a cached property fact provably survives a loop whose
/// writes are summarized by `loop_effects`. start_key must be called with
/// ascending keys, and object_invariant with ascending objects per key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopInvariantPropertyFilter {
    pub loop_effects: Ptr<LoopEffects>,
    pub keys_cleared: IgnoreListCursor<PropertyKey>,
    pub objects_written: IgnoreListCursor<Ptr<ValueNode>>,
    pub aspects: Ptr<KnownNodeAspects>,
    pub key_cleared: bool,
    pub check_elements_transition: bool,
}

impl LoopInvariantPropertyFilter {
    #[inline]
    pub unsafe fn new(
        loop_effects: Ptr<LoopEffects>,
        objects_written: Ptr<ZoneSet<Ptr<ValueNode>>>,
        aspects: Ptr<KnownNodeAspects>,
    ) -> Self {
        Self {
            loop_effects,
            keys_cleared: IgnoreListCursor::new(loop_effects.keys_cleared.p()),
            objects_written: IgnoreListCursor::new(objects_written),
            aspects,
            key_cleared: false,
            check_elements_transition: false,
        }
    }

    #[inline]
    pub unsafe fn start_key(&self, key: PropertyKey) -> bool {
        self.m().key_cleared = self.keys_cleared.contains(key.p());
        self.m().check_elements_transition =
            self.loop_effects.elements_kind_transitioned && key.eq(PropertyKey::elements());
        self.objects_written.reset();
        !self.key_cleared
    }

    #[inline]
    pub unsafe fn object_invariant(&self, obj: Ptr<ValueNode>) -> bool {
        if self.key_cleared {
            return false;
        }
        if self.objects_written.contains(obj.p()) {
            return false;
        }
        if self.check_elements_transition && self.aspects.try_get_info_with_fresh_maps(obj).is_null() {
            return false;
        }
        true
    }
}

rt::forward!(LoopInvariantPropertyFilter as NewWith3Values<Ptr<LoopEffects>, Ptr<ZoneSet<Ptr<ValueNode>>>, Ptr<KnownNodeAspects>>: new(loop_effects: Ptr<LoopEffects>, objects_written: Ptr<ZoneSet<Ptr<ValueNode>>>, aspects: Ptr<KnownNodeAspects>) -> Self = Self::new);

pub trait Includes<T, IsEmptyFunction>: Sized {
    unsafe fn includes(
        &self,
        bs: Ptr<Self>,
        compare: Option<unsafe fn(T, T) -> bool>,
        is_empty: IsEmptyFunction,
    ) -> bool;
}

// LINT.ThenChange(:is_compatible_with_loop_header)

/// Takes two ordered maps and ensures that every element in `as` is
///  * also present in `bs` and
///  * `Compare(a, b)` holds for each value.
pub unsafe fn aspect_includes<IsEmptyFunction: Copy, T: Copy, U: Copy, V: Copy>(
    as_: Ptr<KnaMap<T, U, 8, 9>>,
    bs: Ptr<KnaMap<T, U, 8, 9>>,
    compare: Option<unsafe fn(V, V) -> bool>,
    is_empty: IsEmptyFunction,
) -> bool
where
    KnaMap<T, U, 8, 9>: Includes<V, IsEmptyFunction>,
{
    <KnaMap<T, U, 8, 9> as Includes<V, IsEmptyFunction>>::includes(&as_, bs, compare, is_empty)
}

pub unsafe fn aspect_includes_property_key(
    as_: Ptr<KnaMapPropertyKey>,
    bs: Ptr<KnaMapPropertyKey>,
    compare: Ptr<IsCompatibleWithLoopHeaderClosure>,
    is_empty: MaybeEmptyAspectIncludesClosure,
) -> bool {
    as_.includes(bs, compare, is_empty)
}

pub unsafe fn aspect_includes_value_node(
    as_: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    bs: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
) -> bool {
    as_.includes(bs, compare)
}

/// Same as above but allows `as` to contain empty collections as values, which
/// do not need to be present in `bs`.
pub unsafe fn maybe_empty_aspect_includes(
    as_: Ptr<KnaMapPropertyKey>,
    bs: Ptr<KnaMapPropertyKey>,
    compare: Ptr<IsCompatibleWithLoopHeaderClosure>,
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
    pub unsafe fn call(&self, x: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>) -> bool { x.empty() }
}

pub unsafe fn maybe_null_aspect_includes(
    as_: Ptr<KnaMapValueNodeTuple>,
    bs: Ptr<KnaMapValueNodeTuple>,
    compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
) -> bool {
    aspect_includes(as_, bs, compare, MaybeNullAspectIncludesClosure { _empty: 0 })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeNullAspectIncludesClosure {
    pub _empty: u8,
}

impl MaybeNullAspectIncludesClosure {
    #[inline]
    pub unsafe fn call(&self, x: Ptr<ValueNode>) -> bool { x.is_null() }
}

pub unsafe fn loop_header_compatible_with_back_edge(loop_header: Ptr<NodeInfo>, backedge: Ptr<NodeInfo>) -> bool {
    // TODO(428667907): Ideally we should bail out early for the kNone type.
    if !node_type_is(backedge.type_(), loop_header.type_(), NodeTypeIsVariant::AllowNone) {
        return false;
    }
    if loop_header.possible_maps_are_known() && loop_header.any_map_is_unstable() {
        if !backedge.possible_maps_are_known() {
            return false;
        }
        if !loop_header.maps_are_stale() && backedge.maps_are_stale() {
            return false;
        }
        if !loop_header.possible_maps().contains::<ObjectData>(*backedge.possible_maps()) {
            return false;
        }
    }
    true
}

pub unsafe fn loop_header_compatible_with_back_edge_plain(p0: *const NodeInfo, p1: *const NodeInfo) -> bool {
    loop_header_compatible_with_back_edge(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn node_info_is_empty(info: Ptr<NodeInfo>) -> bool {
    info.type_() == node_type::UNKNOWN && !info.possible_maps_are_known()
}

pub unsafe fn node_info_is_empty_plain(p0: *const NodeInfo) -> bool { node_info_is_empty(Ptr::new(p0)) }

pub unsafe fn node_info_type_is(before: Ptr<NodeInfo>, after: Ptr<NodeInfo>) -> bool {
    // TODO(428667907): Ideally we should bail out early for the kNone type.
    node_type_is(after.type_(), before.type_(), NodeTypeIsVariant::AllowNone)
}

pub unsafe fn node_info_type_is_plain(p0: *const NodeInfo, p1: *const NodeInfo) -> bool {
    node_info_type_is(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn same_value(before: Ptr<ValueNode>, after: Ptr<ValueNode>) -> bool {
    // Nodes from loop headers can contain identities since the KnownNodeAspects
    // constructor used in clone_for_loop_header does not unwrap them.
    before == after || (!before.is_null() && before.unwrap_identities_mut() == after)
}

pub unsafe fn same_value_plain(p0: *mut ValueNode, p1: *mut ValueNode) -> bool {
    same_value(Ptr::new(p0), Ptr::new(p1))
}

impl NodeInfo {
    pub unsafe fn trace_set_possible_maps(
        known_node_aspects: Ptr<KnownNodeAspects>,
        node_info: Ptr<Self>,
        possible_maps: Ptr<ZoneCompactSet<MapRef>>,
    ) {
        check_3!(V8_FLAGS.trace_maglev_kna, c"v8_flags.trace_maglev_kna");
        let node = known_node_aspects.find_node(node_info);
        check_not_null!(node, c"(node) != nullptr");
        print_str(
            print_str(
                print_print_node_label(
                    print_str(print_str(cout.p(), *GREEN.p()), c"[KNA] Set maps: ".p()),
                    Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                ),
                c" ".p(),
            ),
            *RESET.p(),
        );
        print_possible_maps(cout.p(), possible_maps);
        cout.p().shl(Some(endl_plain));
    }
}

impl KnownNodeAspects {
    /// Note: `KnaMap::CanSkipSharedRange` skips shared roots and leaves during
    /// `destructively_intersect` based on the survival and side-effect invariants of
    /// the merge callbacks below; keep `CanSkipSharedRange` in sync if these
    /// callbacks change.
    /// LINT.IfChange(KnaMergeSkipShared)
    pub unsafe fn merge(&self, other: Ptr<Self>, mut zone: Ptr<Zone>) {
        let mut side_effects_require_invalidation = false;
        destructively_intersect(
            self.node_infos.p(),
            other.node_infos.p(),
            Ptr::to(&mut KnownNodeAspectsMergeClosure {
                zone: zone.p(),
                side_effects_require_invalidation: side_effects_require_invalidation.p(),
            }),
        );
        if self.effect_epoch != other.effect_epoch {
            self.m().effect_epoch = self.effect_epoch.max(other.effect_epoch).wrapping_add(1);
        }
        destructively_intersect(
            self.available_expressions.p(),
            other.available_expressions.p(),
            Ptr::to(&mut KnownNodeAspectsMergeClosure_2 { this_: self.p() }),
        );
        self.m().side_effects_require_invalidation = side_effects_require_invalidation;
        let mut merge_loaded_properties = KnownNodeAspectsMergeClosure_3 { _empty: 0 };
        destructively_intersect(
            self.loaded_constant_properties.p(),
            other.loaded_constant_properties.p(),
            merge_loaded_properties.p(),
        );
        destructively_intersect(self.loaded_properties.p(), other.loaded_properties.p(), merge_loaded_properties.p());
        destructively_intersect(
            self.loaded_tagged_keyed_properties.p(),
            other.loaded_tagged_keyed_properties.p(),
            Ptr::to(&mut rt::zeroed!(DefaultMergeFunc)),
        );
        destructively_intersect::<_, _, DefaultMergeFunc, _>(
            self.loaded_context_constants.p(),
            other.loaded_context_constants.p(),
            Ptr::to(&mut rt::zeroed!(DefaultMergeFunc)),
        );
        self.m().may_have_aliasing_contexts =
            Self::context_slot_loads_alias_merge(self.may_have_aliasing_contexts, other.may_have_aliasing_contexts());
        destructively_intersect::<_, _, DefaultMergeFunc, _>(
            self.loaded_context_slots.p(),
            other.loaded_context_slots.p(),
            Ptr::to(&mut rt::zeroed!(DefaultMergeFunc)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeClosure {
    pub zone: Ptr<Ptr<Zone>>,
    pub side_effects_require_invalidation: Ptr<bool>,
}

impl KnownNodeAspectsMergeClosure {
    #[inline]
    pub unsafe fn call(&self, node: Ptr<ValueNode>, lhs: Ptr<NodeInfo>, rhs: Ptr<NodeInfo>) -> bool {
        if V8_FLAGS.trace_maglev_kna.to_value() {
            trace_merge(node, lhs, rhs);
        }
        lhs.merge_with(rhs, *self.zone, self.side_effects_require_invalidation);
        !lhs.no_info_available()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeClosure_2 {
    pub this_: Ptr<KnownNodeAspects>,
}

impl KnownNodeAspectsMergeClosure_2 {
    #[inline]
    // DCHECK_IMPLIES(lhs.node == rhs.node, lhs.effect_epoch == rhs.effect_epoch);
    // DCHECK_NE(lhs.effect_epoch, EFFECT_EPOCH_OVERFLOW);
    // DCHECK_IMPLIES(!lhs.node->Is<Identity>(), Node::needs_epoch_check(lhs.node->opcode()) == (lhs.effect_epoch
    //     != EFFECT_EPOCH_FOR_PURE_INSTRUCTIONS));
    pub unsafe fn call(&self, hash: u32, lhs: AvailableExpression, rhs: Ptr<AvailableExpression>) -> bool {
        !lhs.node.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>()
            && lhs.node == rhs.node
            && lhs.effect_epoch >= self.this_.effect_epoch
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
        &self,
        key: PropertyKey,
        lhs: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
        rhs: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    ) -> bool {
        // Loaded properties are maps of maps, so just do the destructive
        // intersection recursively.
        destructively_intersect::<_, _, DefaultMergeFunc, _>(lhs, rhs, Ptr::to(&mut rt::zeroed!(DefaultMergeFunc)));
        !lhs.empty()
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
        &self,
        backedge: Ptr<Self>,
        zone: Ptr<Zone>,
        mut loop_effects: Ptr<LoopEffects>,
        mut loop_has_effects: bool,
    ) {
        if self.side_effects_require_invalidation && (loop_effects.is_null() || loop_effects.maps_may_change()) {
            self.on_side_effect();
        }
        if loop_has_effects {
            self.increment_effect_epoch();
        }
        self.available_expressions.erase_if(Ptr::to(&mut KnownNodeAspectsMergeForLoopClosure_10 {
            loop_has_effects: loop_has_effects.p(),
            this_: self.p(),
        }));
        let keep_invariant_loads = !loop_effects.is_null() && !loop_effects.unstable_aspects_cleared;
        let mut same_load = KnownNodeAspectsMergeForLoopClosure_8 { _empty: 0 };
        let mut merge_constant_properties = KnownNodeAspectsMergeForLoopClosure_9 { same_load: same_load.p() };
        rt::object!(ZoneSet<Ptr<ValueNode>>, objects_written = <ZoneSet<Ptr<ValueNode>>>::construct(zone));
        if keep_invariant_loads {
            let begin = loop_effects.objects_written.begin();
            let end = loop_effects.objects_written.end();
            while ne_tree_const_iterator(begin, end) {
                let obj = *begin.deref();
                objects_written.insert(Ptr::to(&mut obj.unwrap_identities_mut()));
                begin.inc();
            }
        }
        let mut filter = OptionalLoopInvariantPropertyFilter::new();
        if keep_invariant_loads {
            filter.emplace_loop_effects(loop_effects.p(), objects_written, Ptr::to(&mut { self.p() }));
        }
        let mut entry_invariant = KnownNodeAspectsMergeForLoopClosure_11 { filter: filter.p() };
        let mut keep_forward_fact = KnownNodeAspectsMergeForLoopClosure_2 { entry_invariant: entry_invariant.p() };
        let mut merge_object_fact =
            KnownNodeAspectsMergeForLoopClosure_3 { entry_invariant: entry_invariant.p(), same_load: same_load.p() };
        let mut merge_properties_of_key = KnownNodeAspectsMergeForLoopClosure {
            filter: filter.p(),
            merge_object_fact: merge_object_fact.p(),
            keep_forward_fact: keep_forward_fact.p(),
        };
        let mut keep_forward_properties_of_key =
            KnownNodeAspectsMergeForLoopClosure_4 { filter: filter.p(), keep_forward_fact: keep_forward_fact.p() };
        if loop_effects.is_null() || !loop_effects.is_recomputed {
            destructively_intersect(
                self.loaded_constant_properties.p(),
                backedge.loaded_constant_properties.p(),
                merge_constant_properties.p(),
            );
        }
        // The forward predecessor dominates the loop body and the loop effects
        // summarize every write in the body, so a forward fact provably untouched
        // by the loop is kept even without a matching backedge entry.
        destructively_merge(
            self.loaded_properties.p(),
            backedge.loaded_properties.p(),
            merge_properties_of_key.p(),
            keep_forward_properties_of_key.p(),
        );
        if loop_effects.is_null() || !loop_effects.is_recomputed || loop_effects.tagged_elements_written {
            destructively_intersect(
                self.loaded_tagged_keyed_properties.p(),
                backedge.loaded_tagged_keyed_properties.p(),
                Ptr::to(&mut rt::zeroed!(DefaultMergeFunc)),
            );
        }
        destructively_intersect(
            self.loaded_context_constants.p(),
            backedge.loaded_context_constants.p(),
            Ptr::to(&mut KnownNodeAspectsMergeForLoopClosure_6 { same_load: same_load.p() }),
        );
        self.m().may_have_aliasing_contexts = Self::context_slot_loads_alias_merge(
            self.may_have_aliasing_contexts,
            backedge.may_have_aliasing_contexts(),
        );
        let context_stores_may_alias = !matches!(self.may_have_aliasing_contexts, ContextSlotLoadsAlias::Never);
        let mut slot_written =
            optional::<IgnoreListCursor<tuple_3<Ptr<ValueNode>>>, OptionalMoveBaseValueNodeTuple>::new();
        if keep_invariant_loads && !loop_effects.may_have_aliasing_contexts {
            slot_written
                .emplace_with_arg::<Ptr<ZoneSet<tuple_3<Ptr<ValueNode>>>>, _>(loop_effects.context_slot_written.p());
        }
        let mut context_slot_invariant = KnownNodeAspectsMergeForLoopClosure_13 {
            slot_written: slot_written.p(),
            context_stores_may_alias: context_stores_may_alias.p(),
            loop_effects: loop_effects.p(),
        };
        if !loop_effects.is_null() && loop_effects.is_recomputed {
            // As for loaded_properties above: what the loop doesn't write stays valid.
            self.loaded_context_slots.erase_if(Ptr::to(&mut KnownNodeAspectsMergeForLoopClosure_14 {
                context_slot_invariant: context_slot_invariant.p(),
            }));
            return;
        }
        destructively_intersect(
            self.loaded_context_slots.p(),
            backedge.loaded_context_slots.p(),
            Ptr::to(&mut KnownNodeAspectsMergeForLoopClosure_7 {
                context_slot_invariant: context_slot_invariant.p(),
                same_load: same_load.p(),
            }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_10 {
    pub loop_has_effects: Ptr<bool>,
    pub this_: Ptr<KnownNodeAspects>,
}

impl KnownNodeAspectsMergeForLoopClosure_10 {
    #[inline]
    pub unsafe fn call(&self, p1: u32, expr: AvailableExpression) -> bool {
        rt::dcheck!(expr.effect_epoch != KnownNodeAspects::EFFECT_EPOCH_OVERFLOW);
        // DCHECK_IMPLIES(!expr.node->Is<Identity>(), Node::needs_epoch_check(expr.node->opcode()) ==
        //     (expr.effect_epoch != EFFECT_EPOCH_FOR_PURE_INSTRUCTIONS));
        if expr.node.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            return true;
        }
        if expr.effect_epoch == KnownNodeAspects::EFFECT_EPOCH_FOR_PURE_INSTRUCTIONS {
            return false;
        }
        // The graph builder's backedge epoch is not comparable with the recomputed
        // forward epoch. loop_has_effects was determined during graph building.
        if *self.loop_has_effects {
            return true;
        }
        expr.effect_epoch < self.this_.effect_epoch
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_8 {
    pub _empty: u8,
}

impl KnownNodeAspectsMergeForLoopClosure_8 {
    #[inline]
    pub unsafe fn call(&self, lhs: Ptr<ValueNode>, rhs: Ptr<ValueNode>) -> bool {
        !lhs.is_null()
            && !rhs.is_null()
            && lhs.unwrap_identities_mut().is_structurally_equal_to(rhs.unwrap_identities_mut().base.base.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_9 {
    pub same_load: Ptr<KnownNodeAspectsMergeForLoopClosure_8>,
}

impl KnownNodeAspectsMergeForLoopClosure_9 {
    #[inline]
    pub unsafe fn call(
        &self,
        key: PropertyKey,
        lhs: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
        rhs: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    ) -> bool {
        destructively_intersect(
            lhs,
            rhs,
            Ptr::to(&mut KnownNodeAspectsMergeForLoopClosure_5 { same_load: self.same_load }),
        );
        !lhs.empty()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_5 {
    pub same_load: Ptr<KnownNodeAspectsMergeForLoopClosure_8>,
}

impl KnownNodeAspectsMergeForLoopClosure_5 {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<ValueNode>, l: Ptr<ValueNode>, r: Ptr<ValueNode>) -> bool {
        l == r || self.same_load.call(l, r)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_11 {
    pub filter: Ptr<OptionalLoopInvariantPropertyFilter>,
}

impl KnownNodeAspectsMergeForLoopClosure_11 {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<ValueNode>) -> bool {
        __optional_storage_base::<LoopInvariantPropertyFilter, OptionalDestructBaseTrue<LoopInvariantPropertyFilter>>::has_value_2(&self.filter.base) && self.filter.arrow_mut().object_invariant(obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_2 {
    pub entry_invariant: Ptr<KnownNodeAspectsMergeForLoopClosure_11>,
}

impl KnownNodeAspectsMergeForLoopClosure_2 {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<ValueNode>, l: Ptr<Ptr<ValueNode>>) -> bool {
        if !(*l).is_null() {
            *l.m() = (*l).unwrap_identities_mut();
        }
        !(*l).is_null() && self.entry_invariant.call(obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_3 {
    pub entry_invariant: Ptr<KnownNodeAspectsMergeForLoopClosure_11>,
    pub same_load: Ptr<KnownNodeAspectsMergeForLoopClosure_8>,
}

impl KnownNodeAspectsMergeForLoopClosure_3 {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<ValueNode>, l: Ptr<Ptr<ValueNode>>, mut r: Ptr<ValueNode>) -> bool {
        if !(*l).is_null() {
            *l.m() = (*l).unwrap_identities_mut();
        }
        if !r.is_null() {
            r = r.unwrap_identities_mut();
        }
        if r.is_null() {
            return !(*l).is_null() && self.entry_invariant.call(obj);
        }
        *l == r || (self.entry_invariant.call(obj) && self.same_load.call(*l, r))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure {
    pub filter: Ptr<OptionalLoopInvariantPropertyFilter>,
    pub merge_object_fact: Ptr<KnownNodeAspectsMergeForLoopClosure_3>,
    pub keep_forward_fact: Ptr<KnownNodeAspectsMergeForLoopClosure_2>,
}

impl KnownNodeAspectsMergeForLoopClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        key: PropertyKey,
        lhs: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
        rhs: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    ) -> bool {
        if self.filter.to_bool() {
            self.filter.arrow_mut().start_key(key);
        }
        destructively_merge(lhs, rhs, self.merge_object_fact, self.keep_forward_fact);
        !lhs.empty()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_4 {
    pub filter: Ptr<OptionalLoopInvariantPropertyFilter>,
    pub keep_forward_fact: Ptr<KnownNodeAspectsMergeForLoopClosure_2>,
}

impl KnownNodeAspectsMergeForLoopClosure_4 {
    #[inline]
    pub unsafe fn call(&self, key: PropertyKey, lhs: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>) -> bool {
        if !self.filter.to_bool() || !self.filter.arrow_mut().start_key(key) {
            return false;
        }
        lhs.erase_if(Ptr::to(&mut KnownNodeAspectsMergeForLoopClosure_12 {
            keep_forward_fact: self.keep_forward_fact,
        }));
        !lhs.empty()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_12 {
    pub keep_forward_fact: Ptr<KnownNodeAspectsMergeForLoopClosure_2>,
}

impl KnownNodeAspectsMergeForLoopClosure_12 {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<ValueNode>, val: Ptr<Ptr<ValueNode>>) -> bool {
        !self.keep_forward_fact.call(obj, val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_6 {
    pub same_load: Ptr<KnownNodeAspectsMergeForLoopClosure_8>,
}

impl KnownNodeAspectsMergeForLoopClosure_6 {
    #[inline]
    pub unsafe fn call(&self, key: tuple_3<Ptr<ValueNode>>, l: Ptr<ValueNode>, r: Ptr<ValueNode>) -> bool {
        l == r || self.same_load.call(l, r)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_13 {
    pub slot_written: Ptr<optional<IgnoreListCursor<tuple_3<Ptr<ValueNode>>>, OptionalMoveBaseValueNodeTuple>>,
    pub context_stores_may_alias: Ptr<bool>,
    pub loop_effects: Ptr<Ptr<LoopEffects>>,
}

impl KnownNodeAspectsMergeForLoopClosure_13 {
    #[inline]
    pub unsafe fn call(&self, key: Ptr<tuple_3<Ptr<ValueNode>>>) -> bool {
        if !OptionalStorageBaseValueNodeTuple::has_value_2(&self.slot_written.base) {
            return false;
        }
        if self.slot_written.arrow_mut().contains(key) {
            return false;
        }
        // Recomputed loop effects have stores that the saved backedge KNA doesn't
        // know, and so doesn't know the aliases of their contexts either.
        if (*self.context_stores_may_alias || (*self.loop_effects).is_recomputed)
            && (*self.loop_effects).writes_context_slot_offset(*get_value_node::<i32, _>(key))
        {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_14 {
    pub context_slot_invariant: Ptr<KnownNodeAspectsMergeForLoopClosure_13>,
}

impl KnownNodeAspectsMergeForLoopClosure_14 {
    #[inline]
    pub unsafe fn call(&self, key: tuple_3<Ptr<ValueNode>>, value: Ptr<Ptr<ValueNode>>) -> bool {
        if !(*value).is_null() {
            *value.m() = (*value).unwrap_identities_mut();
        }
        (*value).is_null() || !self.context_slot_invariant.call(key.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsMergeForLoopClosure_7 {
    pub context_slot_invariant: Ptr<KnownNodeAspectsMergeForLoopClosure_13>,
    pub same_load: Ptr<KnownNodeAspectsMergeForLoopClosure_8>,
}

impl KnownNodeAspectsMergeForLoopClosure_7 {
    #[inline]
    pub unsafe fn call(&self, key: tuple_3<Ptr<ValueNode>>, l: Ptr<ValueNode>, r: Ptr<ValueNode>) -> bool {
        l == r || (self.context_slot_invariant.call(key.p()) && self.same_load.call(l, r))
    }
}

impl KnownNodeAspects {
    pub unsafe fn remap_property_and_context_nodes_no_remap_values(
        &self,
        remap: Ptr<UnwrapIdentitiesAndPhisInKeysClosure>,
    ) {
        let remap_loaded_properties = move |map: Ptr<KnaMapPropertyKey>| {
            map.mutate_values::<PropertyKey>(
                move |_: PropertyKey, objects: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>| {
                    objects.remap_keys_ref(remap);
                },
            );
        };
        remap_loaded_properties(self.loaded_properties.p());
        remap_loaded_properties(self.loaded_constant_properties.p());
        self.loaded_tagged_keyed_properties.remap_keys::<pair<Ptr<ValueNode>, Ptr<ValueNode>>>(
            move |key: pair<Ptr<ValueNode>, Ptr<ValueNode>>| {
                make_pair::<Ptr<ValueNode>, Ptr<ValueNode>, _, _, Ptr<ValueNode>, Ptr<ValueNode>>(
                    remap.call(key.first),
                    remap.call(key.second),
                )
            },
        );
        let remap_context_slots = move |m: Ptr<KnaMapValueNodeTuple>| {
            m.remap_keys::<Ptr<tuple_3<Ptr<ValueNode>>>>(move |key: Ptr<tuple_3<Ptr<ValueNode>>>| {
                tuple_3::<Ptr<ValueNode>>::new(remap.call(*get_copy_i32_0(key)), *get_copy_i32_1(key))
            });
        };
        remap_context_slots(self.loaded_context_constants.p());
        remap_context_slots(self.loaded_context_slots.p());
    }

    pub unsafe fn remap_property_and_context_nodes_remap_values(&self, remap: Ptr<RemapLoopHeaderPhisClosure>) {
        let mut remap_value = RemapPropertyAndContextNodesClosure { remap };
        let remap_loaded_properties = {
            let remap_value = remap_value.p();
            move |map: Ptr<KnaMapPropertyKey>| {
                map.mutate_values::<PropertyKey>(
                    move |_: PropertyKey, objects: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>| {
                        objects.remap_keys_ref(remap);
                        objects.mutate_values_2(remap_value);
                    },
                );
            }
        };
        remap_loaded_properties(self.loaded_properties.p());
        remap_loaded_properties(self.loaded_constant_properties.p());
        self.loaded_tagged_keyed_properties.remap_keys::<pair<Ptr<ValueNode>, Ptr<ValueNode>>>(
            move |key: pair<Ptr<ValueNode>, Ptr<ValueNode>>| {
                make_pair::<Ptr<ValueNode>, Ptr<ValueNode>, _, _, Ptr<ValueNode>, Ptr<ValueNode>>(
                    remap.call(key.first),
                    remap.call(key.second),
                )
            },
        );
        self.loaded_tagged_keyed_properties.mutate_values_2(remap_value.p());
        let remap_value = remap_value.p();
        let remap_context_slots = move |m: Ptr<KnaMapValueNodeTuple>| {
            m.remap_keys::<Ptr<tuple_3<Ptr<ValueNode>>>>(move |key: Ptr<tuple_3<Ptr<ValueNode>>>| {
                tuple_3::<Ptr<ValueNode>>::new(remap.call(*get_copy_i32_0(key)), *get_copy_i32_1(key))
            });
            m.mutate_values_2(remap_value);
        };
        remap_context_slots(self.loaded_context_constants.p());
        remap_context_slots(self.loaded_context_slots.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemapPropertyAndContextNodesClosure {
    pub remap: Ptr<RemapLoopHeaderPhisClosure>,
}

impl RemapPropertyAndContextNodesClosure {
    #[inline]
    pub unsafe fn call<auto_1: Copy>(&self, p1: Ptr<auto_1>, value: Ptr<Ptr<ValueNode>>) {
        *value.m() = self.remap.call(*value);
    }
}

impl KnownNodeAspects {
    /// Unwraps identities and single-input phis in the node-valued keys of the
    /// aspect maps (node_infos keys, loaded-property object keys and context-slot
    /// context keys), rebuilding them and combining node_infos entries whose keys
    /// collide afterwards. Used at loop headers to normalize the cached backedge
    /// KNA before merging it into the forward KNA.
    pub unsafe fn unwrap_identities_and_phis_in_keys(&self) {
        let mut unwrap = UnwrapIdentitiesAndPhisInKeysClosure { _empty: 0 };
        // node_infos is keyed by value node.
        // TODO(victorgomes): merge_for_loop no longer reads backedge node_infos.
        // Remove this in a follow-up along with an invariant check (e.g. drop
        // node_infos and available_expressions from the saved backedge KNA and
        // DCHECK it in merge_for_loop).
        self.node_infos.remap_keys_with_combine(unwrap.p(), |dst: Ptr<NodeInfo>, src: Ptr<NodeInfo>| {
            // A phi and its single input normalize to the same node; both entries
            // then describe the same value, so combine their facts.
            dst.combine_same_value_from(src);
        });
        // Values are left as-is (the merge already unwraps identities on value
        // comparison, and available_expressions is not remapped at all).
        // kRemapValues=
        self.remap_property_and_context_nodes_no_remap_values(unwrap.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwrapIdentitiesAndPhisInKeysClosure {
    pub _empty: u8,
}

impl UnwrapIdentitiesAndPhisInKeysClosure {
    #[inline]
    pub unsafe fn call(&self, node: Ptr<ValueNode>) -> Ptr<ValueNode> {
        if node.is_null() { Ptr::null() } else { node.unwrap_identities_and_phis() }
    }
}

impl KnownNodeAspects {
    /// Rewrites references to replaced loop-header phis (keys and cached values)
    /// in a peeled loop's saved backedge KNA before the old phis are overwritten
    /// with identities to the peel-exit-merge phis.
    pub unsafe fn remap_loop_header_phis(&self, replacements: Ptr<ZoneAbslFlatHashMapPhi>) {
        if RawHashSetPhiFlatHashMapPolicy::empty(&*replacements) {
            return;
        }
        let mut remap = RemapLoopHeaderPhisClosure { replacements };
        // merge_for_loop only reads the property and context maps from the saved
        // backedge KNA (not node_infos or available_expressions).
        // kRemapValues=
        self.remap_property_and_context_nodes_remap_values(remap.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemapLoopHeaderPhisClosure {
    pub replacements: Ptr<ZoneAbslFlatHashMapPhi>,
}

impl RemapLoopHeaderPhisClosure {
    #[inline]
    pub unsafe fn call(&self, node: Ptr<ValueNode>) -> Ptr<ValueNode> {
        if node.is_null() {
            return Ptr::null();
        }
        let unwrapped = node.unwrap_identities_and_phis();
        let phi = unwrapped.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
        if !phi.is_null() {
            let it = RawHashSetPhiFlatHashMapPolicy::find::<Ptr<Phi>, map_slot_type<Ptr<Phi>, Ptr<Phi>>>(
                &*self.replacements,
                phi.p(),
            );
            if ne_const_iterator(
                it.p(),
                Ptr::to(&mut RawHashSetPhiFlatHashMapPolicy::end::<map_slot_type<Ptr<Phi>, Ptr<Phi>>>(
                    &*self.replacements,
                )),
            ) {
                return it.arrow().second.cast();
            }
        }
        node
    }
}

impl KnownNodeAspects {
    /// Removes entries from a saved backedge KNA that reference any node matching
    /// `should_remove_node` (directly or along `Unwrap()` chains).
    pub unsafe fn remove_backedge_nodes_if(
        &self,
        mut should_remove_node: FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool>,
    ) {
        let mut is_wrapper = KnownNodeAspectsRemoveBackedgeNodesIfClosure_2 { _empty: 0 };
        let mut should_remove_slow = KnownNodeAspectsRemoveBackedgeNodesIfClosure_4 {
            should_remove_node: should_remove_node.p(),
            is_wrapper: is_wrapper.p(),
        };
        let mut should_remove = KnownNodeAspectsRemoveBackedgeNodesIfClosure {
            is_wrapper: is_wrapper.p(),
            should_remove_slow: should_remove_slow.p(),
            should_remove_node: should_remove_node.p(),
        };
        let erase_loaded_properties = {
            let should_remove = should_remove.p();
            move |map: Ptr<KnaMapPropertyKey>| {
                map.erase_if_2(Ptr::to(&mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_5 { should_remove }));
            }
        };
        erase_loaded_properties(self.loaded_properties.p());
        erase_loaded_properties(self.loaded_constant_properties.p());
        self.loaded_tagged_keyed_properties.erase_if(Ptr::to(&mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_6 {
            should_remove: should_remove.p(),
        }));
        let should_remove = should_remove.p();
        let erase_context_slots = move |map: Ptr<KnaMapValueNodeTuple>| {
            map.erase_if(Ptr::to(&mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_7 { should_remove }));
        };
        erase_context_slots(self.loaded_context_constants.p());
        erase_context_slots(self.loaded_context_slots.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_2 {
    pub _empty: u8,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_2 {
    #[inline]
    pub unsafe fn call(&self, node: Ptr<ValueNode>) -> bool {
        if node.is_conversion()
            || node.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>()
            || node.is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>()
        {
            return true;
        }
        if node.is::<{ NodeBase::OPCODE_OF_PHI as u16 }>() && node.input_count() == 1 {
            let phi = (*node).cast_mut::<Phi>();
            return !phi.is_exception_phi() && !(phi.is_loop_phi() && phi.merge_state_mut().is_resumable_loop());
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_4 {
    pub should_remove_node: Ptr<FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool>>,
    pub is_wrapper: Ptr<KnownNodeAspectsRemoveBackedgeNodesIfClosure_2>,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_4 {
    #[inline]
    pub unsafe fn call(&self, mut node: Ptr<ValueNode>) -> bool {
        while !node.is_null() {
            if self.should_remove_node.call_2::<bool>(node) {
                return true;
            }
            if self.is_wrapper.call(node) {
                node = node.input_node_mut(0);
            } else {
                return false;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure {
    pub is_wrapper: Ptr<KnownNodeAspectsRemoveBackedgeNodesIfClosure_2>,
    pub should_remove_slow: Ptr<KnownNodeAspectsRemoveBackedgeNodesIfClosure_4>,
    pub should_remove_node: Ptr<FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool>>,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure {
    #[inline]
    pub unsafe fn call(&self, node: Ptr<ValueNode>) -> bool {
        if node.is_null() {
            return false;
        }
        if self.is_wrapper.call(node) {
            return self.should_remove_slow.call(node);
        }
        self.should_remove_node.call_2::<bool>(node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_5 {
    pub should_remove: Ptr<KnownNodeAspectsRemoveBackedgeNodesIfClosure>,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_5 {
    #[inline]
    pub unsafe fn call(&self, p1: PropertyKey, objects: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>) -> bool {
        objects.erase_if(Ptr::to(&mut KnownNodeAspectsRemoveBackedgeNodesIfClosure_3 {
            should_remove: self.should_remove,
        }));
        objects.empty()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_3 {
    pub should_remove: Ptr<KnownNodeAspectsRemoveBackedgeNodesIfClosure>,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_3 {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<ValueNode>, val: Ptr<ValueNode>) -> bool {
        self.should_remove.call(obj) || self.should_remove.call(val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_6 {
    pub should_remove: Ptr<KnownNodeAspectsRemoveBackedgeNodesIfClosure>,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_6 {
    #[inline]
    pub unsafe fn call(&self, key: Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>, val: Ptr<ValueNode>) -> bool {
        self.should_remove.call(key.first) || self.should_remove.call(key.second) || self.should_remove.call(val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsRemoveBackedgeNodesIfClosure_7 {
    pub should_remove: Ptr<KnownNodeAspectsRemoveBackedgeNodesIfClosure>,
}

impl KnownNodeAspectsRemoveBackedgeNodesIfClosure_7 {
    #[inline]
    pub unsafe fn call(&self, key: Ptr<tuple_3<Ptr<ValueNode>>>, val: Ptr<ValueNode>) -> bool {
        self.should_remove.call(*get_copy_i32_0(key)) || self.should_remove.call(val)
    }
}

impl KnownNodeAspects {
    pub unsafe fn update_may_have_aliasing_contexts(
        &self,
        broker: Ptr<JSHeapBroker>,
        local_isolate: Ptr<LocalIsolate>,
        mut context: Ptr<ValueNode>,
    ) {
        if matches!(self.may_have_aliasing_contexts, ContextSlotLoadsAlias::Always) {
            return;
        }
        let on = context.opcode();
        match on {
            Opcode::LoadContextSlotNoCells | Opcode::InitialValue => 'switch: {
                if on == Opcode::LoadContextSlotNoCells {
                    loop {
                        let load_prev_ctxt = (*context).cast_mut::<LoadContextSlotNoCells>();
                        rt::dcheck!(
                            (*load_prev_ctxt).offset()
                                == Context::offset_of_element_at(ContextField::PREVIOUS_INDEX as i32)
                        );
                        context = load_prev_ctxt.input_mut(0).node();
                        if !context.is::<{ NodeBase::OPCODE_OF_LOAD_CONTEXT_SLOT_NO_CELLS as u16 }>() {
                            break;
                        }
                    }
                    // Walking PREVIOUS_INDEX loads is only non-aliasing if rooted at the
                    // incoming context InitialValue, since any other root (such as an
                    // allocated context or a HeapConstant) can have its parent context
                    // represented directly by a distinct ValueNode in the graph.
                    if !context.is::<{ NodeBase::OPCODE_OF_INITIAL_VALUE as u16 }>() {
                        self.m().may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
                        break 'switch;
                    }
                }
                // In OSR, local registers also start as InitialValues and may hold outer
                // contexts saved by push_context, which can alias PREVIOUS_INDEX loads
                // from the incoming context.
                if (*context).cast_mut::<InitialValue>().source().eq(Register::current_context()) {
                    self.m().may_have_aliasing_contexts = Self::context_slot_loads_alias_merge(
                        self.may_have_aliasing_contexts,
                        ContextSlotLoadsAlias::OnlyLoadsRelativeToCurrentContext,
                    );
                } else {
                    self.m().may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
                }
            }
            Opcode::HeapConstant => {
                self.m().may_have_aliasing_contexts = Self::context_slot_loads_alias_merge(
                    self.may_have_aliasing_contexts,
                    ContextSlotLoadsAlias::OnlyLoadsRelativeToConstant,
                );
                rt::dcheck!(node_type_is(
                    self.get_type_unchecked(broker, context),
                    node_type::CONTEXT,
                    NodeTypeIsVariant::AllowNone
                ));
            }
            Opcode::CreateFunctionContext | Opcode::InlinedAllocation => {
                // These can be precisely tracked.
                rt::dcheck!(node_type_is(
                    self.get_type_unchecked(broker, context),
                    node_type::CONTEXT,
                    NodeTypeIsVariant::AllowNone
                ));
            }
            Opcode::LoadTaggedField => {
                // Currently, the only way to leak a context via load tagged field is with
                // JSFunction or JSGeneratorObject.
                // DCHECK(load->offset() == offsetof(JSFunction, context) || load->offset() == offsetof(JSGeneratorObject,
                //     context));
                self.m().may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
                rt::dcheck!(node_type_is(
                    self.get_type_unchecked(broker, context),
                    node_type::CONTEXT,
                    NodeTypeIsVariant::AllowNone
                ));
            }
            Opcode::CallRuntime => {
                rt::dcheck!(node_type_is(
                    self.get_type_unchecked(broker, context),
                    node_type::CONTEXT,
                    NodeTypeIsVariant::AllowNone
                ));
                self.m().may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
            }
            Opcode::GeneratorRestoreRegister => {
                self.m().may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
            }
            Opcode::Phi => {
                self.m().may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
            }
            _ => {
                // This DCHECK only shows which kind of nodes can be a context, even if
                // this DCHECK fails, it is always safe to set aliasing context mode to
                // Always.
                rt::dcheck!(false);
                self.m().may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
            }
        }
    }

    pub unsafe fn clear_unstable_node_aspects_for_store_map(&self, node: Ptr<StoreMap>, is_tracing_enabled: bool) {
        if !node.is_transitioning() {
            return;
        }
        if self.mark_single_map_as_stale(node.value_input_mut().node(), is_tracing_enabled) {
            return;
        }
        // TODO(olivf): Only invalidate nodes with the same type.
        self.on_side_effect();
        if V8_FLAGS.trace_maglev_kna.to_value() && is_tracing_enabled {
            print_str(
                print_str(print_str(cout.p(), *RED.p()), c"[KNA] StoreMap: Invalidate all unstable maps".p()),
                *RESET.p(),
            )
            .shl(Some(endl_plain));
        }
    }

    pub unsafe fn clear_unstable_node_aspects_for_migration(&self, object: Ptr<ValueNode>, is_tracing_enabled: bool) {
        if self.mark_single_map_as_stale(object, is_tracing_enabled) {
            return;
        }
        // TODO(olivf): Only invalidate nodes with the same type.
        self.on_side_effect();
        if V8_FLAGS.trace_maglev_kna.to_value() && is_tracing_enabled {
            print_str(
                print_str(print_str(cout.p(), *RED.p()), c"[KNA] StoreMap: Invalidate all unstable maps".p()),
                *RESET.p(),
            )
            .shl(Some(endl_plain));
        }
    }

    pub unsafe fn clear_unstable_node_aspects_for_elements_transition(
        &self,
        transition_sources: Ptr<ZoneVector<MapRef>>,
        is_tracing_enabled: bool,
    ) {
        // The transition only fires on objects whose current map is one of the
        // sources, so only facts about nodes that may hold such an object can go
        // stale; everything else survives.
        let mut maybe_aliases =
            KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure { transition_sources };
        if self.mark_maps_stale_if_any_clear_unstable_node_aspects_for_elements_transition_closure(maybe_aliases.p()) {
            if V8_FLAGS.trace_maglev_kna.to_value() && is_tracing_enabled {
                print_str(
                    print_str(
                        print_str(cout.p(), *RED.p()),
                        c"[KNA] ElementsTransition: Invalidate source-map aliases".p(),
                    ),
                    *RESET.p(),
                )
                .shl(Some(endl_plain));
            }
        }
        // A transitioning object's elements store may be reallocated; drop cached
        // elements for any node that may alias a source-mapped object (including
        // nodes whose map is unknown or already stale).
        let const_it = self.loaded_properties.find(Ptr::to(&mut PropertyKey::elements()));
        if const_it.eq(Ptr::to(&mut self.loaded_properties.end())) || const_it.arrow().second.empty() {
            return;
        }
        let it = self.loaded_properties.find_mut(Ptr::to(&mut PropertyKey::elements()));
        let dropped_any = it.arrow().second.erase_if(Ptr::to(
            &mut KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2 {
                this_: self.p(),
                maybe_aliases: maybe_aliases.p(),
            },
        )) > 0;
        if dropped_any && (V8_FLAGS.trace_maglev_kna.to_value() && is_tracing_enabled) {
            print_str(
                print_str(print_str(cout.p(), *RED.p()), c"[KNA] ElementsTransition: Drop aliased [Elements]".p()),
                *RESET.p(),
            )
            .shl(Some(endl_plain));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure {
    pub transition_sources: Ptr<ZoneVector<MapRef>>,
}

impl KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure {
    #[inline]
    pub unsafe fn call(&self, map: MapRef) -> bool {
        for source in rt::values(self.transition_sources.begin(), self.transition_sources.end()) {
            if source.equals(map.base.base) {
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2 {
    pub this_: Ptr<KnownNodeAspects>,
    pub maybe_aliases: Ptr<KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure>,
}

impl KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure_2 {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<ValueNode>, p2: Ptr<Ptr<ValueNode>>) -> bool {
        let info = self.this_.try_get_info_with_fresh_maps(obj);
        if info.is_null() {
            return true;
        }
        let maps = info.possible_maps();
        any_of_2(maps.begin(), maps.end(), *self.maybe_aliases)
    }
}

impl KnownNodeAspects {
    /// Returns the node info for `object` if its possible maps are known and not
    /// stale, otherwise nullptr. Cached [Elements] facts survive an elements-kind
    /// transition only for such objects: stale or unknown maps mean the object
    /// may alias a transition source, whose elements store can be reallocated.
    pub unsafe fn try_get_info_with_fresh_maps(&self, object: Ptr<ValueNode>) -> Ptr<NodeInfo> {
        let info = self.try_get_info_for(object);
        if info.is_null() || !info.possible_maps_are_known() || info.maps_are_stale() {
            return Ptr::null();
        }
        info
    }

    pub unsafe fn clear_unstable_node_aspects(&self, is_tracing_enabled: bool) {
        if V8_FLAGS.trace_maglev_kna.to_value() {
            print_str(
                print_str(print_str(cout.p(), *RED.p()), c"[KNA] Invalidate: all unstable aspects".p()),
                *RESET.p(),
            )
            .shl(Some(endl_plain));
        }
        self.on_side_effect();
        // Side-effects can change object contents, so we have to clear
        // our known loaded properties -- however, constant properties are known
        // to not change (and we added a dependency on this), so we don't have to
        // clear those.
        self.loaded_properties.clear();
        self.loaded_tagged_keyed_properties.clear();
        self.loaded_context_slots.clear();
        self.m().may_have_aliasing_contexts = ContextSlotLoadsAlias::Never;
    }

    /// Loop headers can safely clone the node types, since those won't be
    /// invalidated in the loop body, and similarly stable maps will have
    /// dependencies installed. Unstable maps however might be invalidated by
    /// calls, and we don't know about these until it's too late.
    pub unsafe fn clone_for_loop_header(
        &self,
        mut optimistic: bool,
        mut loop_effects: Ptr<LoopEffects>,
    ) -> unique_ptr<Self, KnownNodeAspectsDeleter> {
        self.pool.make_bool(self.p(), optimistic.p(), loop_effects.p())
    }

    /// Copy constructor for clone_for_loop_header.
    pub unsafe fn construct_with_other(
        &self,
        other: Ptr<Self>,
        optimistic_initial_state: bool,
        loop_effects: Ptr<LoopEffects>,
    ) {
        self.m().pool = other.pool;
        self.m().loaded_constant_properties = KnaMapPropertyKey::new_copy(other.loaded_constant_properties.p());
        self.m().loaded_properties = KnaMapPropertyKey::new(self.pool.loaded_property_pool.p());
        self.m().loaded_tagged_keyed_properties = KnaMapValueNodePair::new(self.pool.tagged_keyed_pool.p());
        self.m().loaded_context_constants = KnaMapValueNodeTuple::new_copy(other.loaded_context_constants.p());
        self.m().loaded_context_slots = KnaMapValueNodeTuple::new(self.pool.context_slots_pool.p());
        self.m().available_expressions = KnaMap::new(self.pool.available_expressions_pool.p());
        self.m().side_effects_require_invalidation = false;
        self.m().may_have_aliasing_contexts = ContextSlotLoadsAlias::Never;
        self.m().effect_epoch = other.effect_epoch;
        self.m().node_infos = KnaMap::new(self.pool.node_infos_pool.p());
        self.m().virtual_objects = other.virtual_objects;
        if !other.side_effects_require_invalidation {
            self.node_infos.assign(other.node_infos.p());
        } else if optimistic_initial_state
            && !loop_effects.unstable_aspects_cleared
            && !loop_effects.elements_kind_transitioned
        {
            self.node_infos.assign(other.node_infos.p());
            self.m().side_effects_require_invalidation = other.side_effects_require_invalidation;
        } else {
            let mut t = rt::room!(KnownNodeAspectsClosure);
            rt::object!(
                t_2 = KnaMap::<Ptr<ValueNode>, NodeInfo, 8, 9>::construct(other.node_infos.p(), {
                    t = KnownNodeAspectsClosure { _empty: 0 };
                    t.p()
                })
            );
            self.node_infos.assign_move(t_2);
        }
        // LINT.IfChange(clone_for_loop_header)
        if optimistic_initial_state && !loop_effects.unstable_aspects_cleared {
            // IMPORTANT: Whatever we clone here needs to be checked for consistency
            // in when we try to terminate the loop in `is_compatible_with_loop_header`.
            if loop_effects.objects_written.empty()
                && loop_effects.keys_cleared.empty()
                && !loop_effects.elements_kind_transitioned
            {
                self.loaded_properties.assign(other.loaded_properties.p());
            } else {
                let mut filter =
                    LoopInvariantPropertyFilter::new(loop_effects, loop_effects.objects_written.p(), self.p());
                self.loaded_properties.assign(other.loaded_properties.p());
                self.loaded_properties.erase_if_2(Ptr::to(&mut KnownNodeAspectsClosure_3 { filter: filter.p() }));
            }
            if loop_effects.context_slot_written.empty() {
                self.loaded_context_slots.assign(other.loaded_context_slots.p());
            } else {
                let slot_written = IgnoreListCursor::new(loop_effects.context_slot_written.p());
                let begin = other.loaded_context_slots.begin();
                let end = other.loaded_context_slots.end();
                while begin.ne(end.p()) {
                    'next: {
                        let mut loaded = *begin.deref();
                        if loaded.second.is_null() {
                            break 'next;
                        }
                        loaded.second = loaded.second.unwrap_identities_mut();
                        if !slot_written.contains(loaded.first.p()) {
                            self.loaded_context_slots.emplace(loaded.p());
                        }
                    }
                    begin.inc();
                }
            }
            if !self.loaded_context_slots.empty() {
                if loop_effects.may_have_aliasing_contexts {
                    self.m().may_have_aliasing_contexts = ContextSlotLoadsAlias::Always;
                } else {
                    rt::dcheck!(matches!(self.may_have_aliasing_contexts, ContextSlotLoadsAlias::Never));
                    self.m().may_have_aliasing_contexts = other.may_have_aliasing_contexts();
                }
            }
        }
        // LINT.ThenChange(:is_compatible_with_loop_header)

        // To account for the back-jump we must not allow effects to be reshuffled
        // across loop headers.
        // TODO(olivf): Only do this if the loop contains write effects.
        self.increment_effect_epoch();
        let begin = other.available_expressions.begin();
        let end = other.available_expressions.end();
        while begin.ne(end.p()) {
            let e = begin.deref();
            if e.second.effect_epoch >= self.effect_epoch {
                self.available_expressions.emplace(e);
            }
            begin.inc();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClosure {
    pub _empty: u8,
}

impl KnownNodeAspectsClosure {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<ValueNode>, info: Ptr<NodeInfo>) { info.on_side_effect(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClosure_3 {
    pub filter: Ptr<LoopInvariantPropertyFilter>,
}

impl KnownNodeAspectsClosure_3 {
    #[inline]
    pub unsafe fn call(
        &self,
        key: PropertyKey,
        props_for_key: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    ) -> bool {
        if !self.filter.start_key(key) {
            return true;
        }
        props_for_key.erase_if(Ptr::to(&mut KnownNodeAspectsClosure_2 { filter: self.filter }));
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspectsClosure_2 {
    pub filter: Ptr<LoopInvariantPropertyFilter>,
}

impl KnownNodeAspectsClosure_2 {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<ValueNode>, val: Ptr<ValueNode>) -> bool { !self.filter.object_invariant(obj) }
}

impl KnownNodeAspects {
    /// If is_compatible_with_loop_header(other) returns true, it means that
    /// Merge(other) would not remove any information from `this`.
    /// LINT.IfChange(is_compatible_with_loop_header)
    pub unsafe fn is_compatible_with_loop_header(&self, loop_header: Ptr<Self>) -> bool {
        // Analysis state can change with loads.
        if !loop_header.loaded_context_slots.empty()
            && !matches!(loop_header.may_have_aliasing_contexts(), ContextSlotLoadsAlias::Always)
            && loop_header.may_have_aliasing_contexts() != self.may_have_aliasing_contexts()
            && !matches!(self.may_have_aliasing_contexts(), ContextSlotLoadsAlias::Never)
        {
            if V8_FLAGS.trace_maglev_loop_speeling.to_value() {
                print_str(cout.p(), c"KNA after loop has incompatible loop_header.may_have_aliasing_contexts\n".p());
            }
            return false;
        }
        let had_effects = self.effect_epoch != loop_header.effect_epoch;
        if !had_effects {
            if !aspect_includes::<Option<unsafe fn(*const NodeInfo) -> bool>, _, _, _>(
                loop_header.node_infos.p(),
                self.node_infos.p(),
                Some(node_info_type_is_plain),
                Some(node_info_is_empty_plain),
            ) {
                if V8_FLAGS.trace_maglev_loop_speeling.to_value() {
                    print_str(cout.p(), c"KNA after effectless loop has incompatible node_infos\n".p());
                }
                return false;
            }
            // In debug builds we do a full comparison to ensure that without an effect
            // epoch change all unstable properties still hold.

            return true;
        }
        if !aspect_includes::<Option<unsafe fn(*const NodeInfo) -> bool>, _, _, _>(
            loop_header.node_infos.p(),
            self.node_infos.p(),
            Some(loop_header_compatible_with_back_edge_plain),
            Some(node_info_is_empty_plain),
        ) {
            if V8_FLAGS.trace_maglev_loop_speeling.to_value() {
                print_str(cout.p(), c"KNA after loop has incompatible node_infos\n".p());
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
            loop_header.loaded_properties.p(),
            self.loaded_properties.p(),
            Ptr::to(&mut IsCompatibleWithLoopHeaderClosure { _empty: 0 }),
        ) {
            if V8_FLAGS.trace_maglev_loop_speeling.to_value() {
                print_str(cout.p(), c"KNA after loop has incompatible loaded_properties\n".p());
            }
            rt::dcheck!(had_effects);
            return false;
        }
        if !maybe_null_aspect_includes(
            loop_header.loaded_context_slots.p(),
            self.loaded_context_slots.p(),
            Some(same_value_plain),
        ) {
            if V8_FLAGS.trace_maglev_loop_speeling.to_value() {
                print_str(cout.p(), c"KNA after loop has incompatible loaded_context_slots\n".p());
            }
            rt::dcheck!(had_effects);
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
        &self,
        a: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
        b: Ptr<KnaMap<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>>,
    ) -> bool {
        aspect_includes_value_node(a, b, Some(same_value_plain))
    }
}

impl KnownNodeAspects {
    // LINT.ThenChange(:LoopInvariantFacts, :clone_for_loop_header)

    pub unsafe fn clear_aliased_context_slots_for(
        &self,
        ret: Ptr<SmallZoneVector<tuple_3<Ptr<ValueNode>>, 8>>,
        graph: Ptr<Graph>,
        context: Ptr<ValueNode>,
        offset: i32,
        value: Ptr<ValueNode>,
    ) {
        ret.construct::<{ INLINE_SIZE_8 }>(graph.zone());
        self.update_may_have_aliasing_contexts(graph.broker(), graph.broker().local_isolate(), context);
        if matches!(self.may_have_aliasing_contexts(), ContextSlotLoadsAlias::Always) {
            self.loaded_context_slots.mutate_values::<Ptr<tuple_3<Ptr<ValueNode>>>>(
                move |key: Ptr<tuple_3<Ptr<ValueNode>>>, cached_val: Ptr<Ptr<ValueNode>>| {
                    let cached_offset = *get_value_node::<i32, _>(key);
                    let cached_context = *get_value_node::<Ptr<ValueNode>, _>(key);
                    if cached_offset == offset
                        && cached_context != context
                        && *cached_val != value
                        && graph.context_may_alias(cached_context, OptionalScopeInfoRef::new())
                    {
                        if V8_FLAGS.trace_maglev_kna.to_value() {
                            print_str(
                                print_print_node(
                                    print_str(
                                        print_str(
                                            print_print_node_label(
                                                print_str(
                                                    print_str(cout.p(), *RED.p()),
                                                    c"[KNA] Clear context slot: ".p(),
                                                ),
                                                Ptr::to(&mut PrintNodeLabel::new(cached_context.base.base.p())),
                                            ),
                                            c"[".p(),
                                        )
                                        .shl_i32(offset),
                                        c"] alias ".p(),
                                    ),
                                    Ptr::to(&mut PrintNode::new(value.base.base.p(), false, false)),
                                ),
                                *RESET.p(),
                            )
                            .shl(Some(endl_plain));
                        }
                        *cached_val.m() = Ptr::null();
                        ret.push_back(*key);
                    }
                },
            );
        }
    }

    pub unsafe fn set_context_cached_value(
        &self,
        context: Ptr<ValueNode>,
        offset: i32,
        mut value: Ptr<ValueNode>,
        assigned: MaybeAssignedFlag,
    ) -> bool {
        value = value.unwrap_identities_mut();
        if matches!(assigned, MaybeAssignedFlag::NotAssigned) {
            let root_const = value.try_cast_mut::<RootConstant, { NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>();
            if !root_const.is_null() {
                rt::dcheck!(!matches!(root_const.index(), RootIndex::TheHoleValue));
                if matches!(root_const.index(), RootIndex::TdzHoleValue) {
                    self.loaded_context_constants.erase(Ptr::to(&mut tuple_3::<Ptr<ValueNode>>::new(context, offset)));
                    return false;
                }
            }
        }
        let target_map: Ptr<KnaMapValueNodeTuple> = if matches!(assigned, MaybeAssignedFlag::MaybeAssigned) {
            self.loaded_context_slots.p()
        } else {
            self.loaded_context_constants.p()
        };
        let PairKnaMapIterator_3 { first: it, second: inserted } =
            target_map.insert(Ptr::to(&mut pair::with_t1(tuple_3::<Ptr<ValueNode>>::new(context, offset), value)));
        if !inserted {
            it.m().second = value;
            return false;
        }
        true
    }

    pub unsafe fn record_context_slot_store(
        &self,
        ret: Ptr<ContextStoreResult>,
        graph: Ptr<Graph>,
        context: Ptr<ValueNode>,
        offset: i32,
        value: Ptr<ValueNode>,
        assigned: MaybeAssignedFlag,
    ) {
        rt::local!(
            SmallZoneVector<tuple_3<Ptr<ValueNode>>, 8>,
            aliased_slots = self.clear_aliased_context_slots_for(graph, context, offset, value)
        );
        let inserted_or_updated = self.set_context_cached_value(context, offset, value, assigned);
        if !inserted_or_updated {
            ret.m().type_ = ContextStoreResultType::None;
            ret.aliased_slots.construct_move::<{ INLINE_SIZE_8 }>(aliased_slots);
            return;
        }
        ret.m().type_ = ContextStoreResultType::SetNewValue;
        ret.aliased_slots.construct_move::<{ INLINE_SIZE_8 }>(aliased_slots);
    }

    pub unsafe fn mark_single_map_as_stale(&self, node: Ptr<ValueNode>, is_tracing_enabled: bool) -> bool {
        let node_info = self.try_get_info_for(node);
        if !node_info.is_null() {
            if node_info.possible_maps_are_known()
                && !node_info.maps_are_stale()
                && node_info.possible_maps().size() == 1
            {
                let old_map = node_info.possible_maps().at::<ZoneCompactSetTraitsMapRef, ObjectData>(0);
                let maybe_aliases = {
                    let old_map = old_map.p();
                    move |map: MapRef| map.equals(old_map.base.base)
                };
                // Mark aliasing maps as stale.
                if self.mark_maps_stale_if_any_closure(maybe_aliases) {
                    if V8_FLAGS.trace_maglev_kna.to_value() && is_tracing_enabled {
                        print_str(
                            print_brief(
                                print_str(
                                    print_str(cout.p(), *RED.p()),
                                    c"[KNA]: MarkSingleMapAsStale: Invalidate alias ".p(),
                                ),
                                Ptr::to(&mut Brief::new(old_map.object().deref().base.base)),
                            ),
                            *RESET.p(),
                        )
                        .shl(Some(endl_plain));
                    }
                }
                return true;
            }
        }
        false
    }

    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(print_str(os, *BOLD.p()), *CYAN.p()),
                                c"=== KnownNodeAspects (epoch: ".p(),
                            )
                            .shl_u32(self.effect_epoch),
                            c", side_effects_require_invalidation: ".p(),
                        )
                        .shl_bool(self.side_effects_require_invalidation),
                        c", aliasing_contexts: ".p(),
                    )
                    .shl_i32(self.may_have_aliasing_contexts as i32),
                    c") ===".p(),
                ),
                *RESET.p(),
            ),
            c"\n".p(),
        );
        if !self.node_infos.empty() {
            print_str(print_str(print_str(print_str(os, *BOLD.p()), c"Node Infos:".p()), *RESET.p()), c"\n".p());
            let begin = self.node_infos.begin();
            let end = self.node_infos.end();
            while begin.ne(end.p()) {
                let parts = begin.deref();
                let node = parts.first.p();
                let info = parts.second.p();
                print_str(
                    print_node_type(
                        print_str(
                            print_str(
                                print_str(
                                    print_print_node_label(
                                        print_str(print_str(os, c"  - ".p()), *GREEN.p()),
                                        Ptr::to(&mut PrintNodeLabel::new((*node).base.base.p())),
                                    ),
                                    *RESET.p(),
                                ),
                                c": type=".p(),
                            ),
                            *YELLOW.p(),
                        ),
                        Ptr::to(&mut info.type_()),
                    ),
                    *RESET.p(),
                );
                if info.possible_maps_are_known() {
                    print_str(os, c", maps=".p());
                    print_possible_maps(os, info.possible_maps());
                    if info.maps_are_stale() {
                        print_str(print_str(print_str(print_str(os, c" ".p()), *RED.p()), c"[stale]".p()), *RESET.p());
                    }
                }
                if info.any_map_is_unstable() {
                    print_str(print_str(print_str(print_str(os, c" ".p()), *RED.p()), c"[unstable]".p()), *RESET.p());
                }
                if !info.alternative().has_none() {
                    print_str(os, c", alternatives={".p());
                    let mut first_alt = true;
                    let first_alt = first_alt.p();
                    let print_alt = move |name: Ptr<i8>, alt_node: Ptr<ValueNode>| {
                        if !alt_node.is_null() {
                            if !*first_alt {
                                print_str(os, c", ".p());
                            }
                            *first_alt.m() = false;
                            print_str(
                                print_print_node_label(
                                    print_str(print_str(print_str(os, name), c": ".p()), *GREEN.p()),
                                    Ptr::to(&mut PrintNodeLabel::new(alt_node.base.base.p())),
                                ),
                                *RESET.p(),
                            );
                        }
                    };
                    print_alt(c"tagged".p(), info.alternative().tagged());
                    print_alt(c"int32".p(), info.alternative().int32());
                    print_alt(c"truncated_int32_to_number".p(), info.alternative().truncated_int32_to_number());
                    print_alt(c"float64".p(), info.alternative().float64());
                    print_alt(c"holey_float64".p(), info.alternative().holey_float64());
                    print_alt(c"checked_value".p(), info.alternative().checked_value());
                    print_str(os, c"}".p());
                }
                print_str(os, c"\n".p());
                begin.inc();
            }
        }
        let print_properties = move |label: Ptr<i8>, properties: Ptr<KnaMapPropertyKey>| {
            if properties.empty() {
                return;
            }
            print_str(
                print_str(print_str(print_str(print_str(os, *BOLD.p()), label), c":".p()), *RESET.p()),
                c"\n".p(),
            );
            let begin = properties.begin();
            let end = properties.end();
            while begin.ne(end.p()) {
                let parts = begin.deref();
                let key = parts.first.p();
                let map = parts.second.p();
                print_str(
                    print_str(print_property_key(print_str(print_str(os, c"  - ".p()), *YELLOW.p()), *key), *RESET.p()),
                    c": { ".p(),
                );
                let mut is_first = true;
                let begin_2 = map.begin();
                let end_2 = map.end();
                while begin_2.ne(end_2.p()) {
                    let parts_2 = begin_2.deref();
                    let object = parts_2.first.p();
                    let value = parts_2.second.p();
                    if !is_first {
                        print_str(os, c", ".p());
                    }
                    is_first = false;
                    print_str(
                        print_print_node_label(
                            print_str(
                                print_str(
                                    print_str(
                                        print_print_node_label(
                                            print_str(os, *GREEN.p()),
                                            Ptr::to(&mut PrintNodeLabel::new((*object).base.base.p())),
                                        ),
                                        *RESET.p(),
                                    ),
                                    c" => ".p(),
                                ),
                                *GREEN.p(),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new((*value).base.base.p())),
                        ),
                        *RESET.p(),
                    );
                    begin_2.inc();
                }
                print_str(os, c" }\n".p());
                begin.inc();
            }
        };
        print_properties(c"Loaded Constant Properties".p(), self.loaded_constant_properties.p());
        print_properties(c"Loaded Properties".p(), self.loaded_properties.p());
        let print_context_slots = move |label: Ptr<i8>, slots: Ptr<KnaMapValueNodeTuple>| {
            if slots.empty() {
                return;
            }
            print_str(
                print_str(print_str(print_str(print_str(os, *BOLD.p()), label), c":".p()), *RESET.p()),
                c"\n".p(),
            );
            let begin = slots.begin();
            let end = slots.end();
            while begin.ne(end.p()) {
                'next: {
                    let parts = begin.deref();
                    let key = parts.first.p();
                    let object = parts.second.p();
                    if (*object).is_null() {
                        break 'next;
                    }
                    print_str(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_print_node_label(
                                                    print_str(print_str(os, c"  - ".p()), *GREEN.p()),
                                                    Ptr::to(&mut PrintNodeLabel::new(
                                                        (*get_value_node::<Ptr<ValueNode>, _>(key)).base.base.p(),
                                                    )),
                                                ),
                                                *RESET.p(),
                                            ),
                                            c"@".p(),
                                        )
                                        .shl_i32(*get_value_node::<i32, _>(key)),
                                        c" => ".p(),
                                    ),
                                    *GREEN.p(),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new((*object).base.base.p())),
                            ),
                            *RESET.p(),
                        ),
                        c"\n".p(),
                    );
                }
                begin.inc();
            }
        };
        print_context_slots(c"Loaded Context Constants".p(), self.loaded_context_constants.p());
        print_context_slots(c"Loaded Context Slots".p(), self.loaded_context_slots.p());
        if !self.available_expressions.empty() {
            print_str(
                print_str(print_str(print_str(os, *BOLD.p()), c"Available Expressions:".p()), *RESET.p()),
                c"\n".p(),
            );
            let begin = self.available_expressions.begin();
            let end = self.available_expressions.end();
            while begin.ne(end.p()) {
                let parts = begin.deref();
                let hash = parts.first.p();
                let expr = parts.second.p();
                print_str(
                    print_str(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(print_str(print_str(os, c"  - ".p()), *YELLOW.p()), c"0x".p())
                                                .shl_2(Some(hex_plain))
                                                .shl_u32(*hash)
                                                .shl_2(Some(dec_plain)),
                                            *RESET.p(),
                                        ),
                                        c": ".p(),
                                    ),
                                    *GREEN.p(),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(expr.node)),
                            ),
                            *RESET.p(),
                        ),
                        c" (epoch: ".p(),
                    )
                    .shl_u32(expr.effect_epoch),
                    c")\n".p(),
                );
                begin.inc();
            }
        }
        if !self.virtual_objects.is_empty() {
            print_str(print_str(print_str(print_str(os, *BOLD.p()), c"Virtual Objects:".p()), *RESET.p()), c"\n".p());
            self.virtual_objects.print(os, c"  ".p());
        }
    }
}

pub unsafe fn print_known_node_aspects(os: Ptr<ostream>, aspects: Ptr<KnownNodeAspects>) -> Ptr<ostream> {
    aspects.print(os);
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<KnownNodeAspects>>: op_shl(os: Self, aspects: Ptr<KnownNodeAspects>) -> Self = print_known_node_aspects);
