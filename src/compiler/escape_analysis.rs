// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/escape-analysis.cc, src/compiler/escape-analysis.h

use crate::imports::cout;
use crate::include::v8_maybe::{Maybe, New, just_copy, nothing, nothing_8};
use crate::lib::functional::{__policy_storage, equal_to, function_5};
use crate::lib::hash_table::{
    FindBlock, HashNodeVariableTrackerState, HashNodeVirtualObjectU32, HashTableZoneAllocator, __hash_const_iterator,
};
use crate::lib::ostream::print_str;
use crate::lib::stack::stack;
use crate::lib::unordered_map::{
    UnorderedMapBoolNode, UnorderedMapPairZoneAllocator, __hash_map_const_iterator, __unordered_map_equal,
    __unordered_map_hasher, eq, eq_hash_const_iterator,
};
use crate::lib::utility::{make_pair, make_pair_4, pair};
use crate::opaque::__hash_value_type;
use crate::src::base::hashing::{HashValueWithId, hash, hash_value_i32};
use crate::src::base::logging::check;
use crate::src::base::numerics::checked_math::{CheckedNumeric, add, shl};
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::{DstRangeRelationToSrcRangeImpl, IntegerRepresentation};
use crate::src::baseline::baseline_compiler::Call;
use crate::src::codegen::machine_type::{MachineRepresentation, element_size_log2_of};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{BranchHint, TAGGED_SIZE};
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState};
use crate::src::compiler::frame_states::{FrameStateInfo, FrameStateType};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_matchers::{NumberMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::persistent_map::{PersistentMap, PersistentMapIterator};
use crate::src::compiler::simplified_operator::{
    CheckMapsParameters, ElementAccess, ElementsTransitionWithMultipleSources, SimplifiedOperatorBuilder,
    check_maps_parameters_of, compare_maps_parameters_of, element_access_of,
    elements_transition_with_multiple_sources_of, field_access_of,
};
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesAccessIterator};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::copies::base::macros::is_aligned_i32_i32;
use crate::src::copies::include::v8_maybe::nothing_i32;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::union::Number;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::src::zone::zone_containers::{
    NodeDeque, NodeVector, ZoneDeque, ZoneStack, ZoneUnorderedMap, ZoneUnorderedMapBool, ZoneVector,
};
use rt::offset_of;

/// {EffectGraphReducer} reduces up to a fixed point. It distinguishes changes to
/// the effect output of a node from changes to the value output to reduce the
/// number of revisitations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectGraphReducer {
    pub num_states: u8,
    pub graph: *mut TFGraph,
    pub state: NodeMarker<EffectGraphReducerState>,
    pub revisit: ZoneStack<*mut Node>,
    pub stack: ZoneStack<EffectGraphReducerNodeState>,
    pub reduce: function_5<*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction>,
    pub tick_counter: *mut TickCounter,
}

impl EffectGraphReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_5::<*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction>::destroy(
            &raw mut (*this).reduce,
        );
        ZoneStack::<EffectGraphReducerNodeState>::destroy::<32, 32>(&raw mut (*this).stack);
        ZoneStack::<*mut Node>::destroy::<64, 64>(&raw mut (*this).revisit);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectGraphReducerReduction {
    pub value_changed: bool,
    pub effect_changed: bool,
}

impl EffectGraphReducerReduction {
    #[inline]
    pub unsafe fn value_changed(self) -> bool { self.value_changed }

    #[inline]
    pub unsafe fn set_value_changed(this: *mut Self) { (*this).value_changed = true; }

    #[inline]
    pub unsafe fn effect_changed(self) -> bool { self.effect_changed }

    #[inline]
    pub unsafe fn set_effect_changed(this: *mut Self) { (*this).effect_changed = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectGraphReducerNodeState {
    pub node: *mut Node,
    pub input_index: i32,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EffectGraphReducerState {
    Unvisited = 0,
    Revisit,
    OnStack,
    Visited,
}

impl EffectGraphReducerReduction {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_changed: false, effect_changed: false } }
}

impl EffectGraphReducer {
    #[inline]
    pub unsafe fn reduce_graph(this: *mut Self) { Self::reduce_from(this, TFGraph::end((*this).graph)); }

    /// Add a new root node to start reduction from. This is useful if the reducer
    /// adds nodes that are not yet reachable, but should already be considered
    /// part of the graph.
    #[inline]
    pub unsafe fn add_root(this: *mut Self, node: *mut Node) {
        NodeMarker::<EffectGraphReducerState>::set(&raw mut (*this).state, node, EffectGraphReducerState::Revisit);
        stack::<*mut Node, NodeDeque>::push_copy::<64>(&raw mut (*this).revisit.base, &raw const node);
    }

    #[inline]
    pub unsafe fn tick_counter(this: *const Self) -> *mut TickCounter { (*this).tick_counter }
}

impl EffectGraphReducerState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Visited as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// A variable is an abstract storage location, which is lowered to SSA values
/// and phi nodes by {VariableTracker}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variable {
    pub id: i32,
}

impl Variable {
    #[inline]
    pub unsafe fn new() -> Self { Self { id: Self::INVALID } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.id == other.id }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.id != other.id }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.id < other.id }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::with_id(Self::INVALID) }
}

#[inline(always)]
pub unsafe fn hash_value(v: Variable) -> usize { hash_value_i32(v.id) }

impl Variable {
    #[inline]
    pub unsafe fn with_id(id: i32) -> Self { Self { id } }

    pub const INVALID: i32 = -1;
}

rt::forward!(Variable as New: new() -> Self = Self::new);
rt::forward!(Variable as HashValueWithId: hash_value(v: Self) -> usize = hash_value);

/// An object that can track the nodes in the graph whose current reduction
/// depends on the value of the object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dependable {
    pub dependants: NodeVector,
}

impl Dependable {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { dependants: NodeVector::new(zone) } }

    #[inline]
    pub unsafe fn add_dependency(this: *mut Self, node: *mut Node) {
        NodeVector::push_back_copy(&raw mut (*this).dependants, &raw const node);
    }

    #[inline]
    pub unsafe fn revisit_dependants(this: *mut Self, reducer: *mut EffectGraphReducer) {
        for node in rt::values(
            NodeVector::begin_mut(&raw mut (*this).dependants),
            NodeVector::end_mut(&raw mut (*this).dependants),
        ) {
            EffectGraphReducer::revisit(reducer, node);
        }
        NodeVector::clear(&raw mut (*this).dependants);
    }
}

/// A virtual object represents an allocation site and tracks the Variables
/// associated with its fields as well as its global escape status.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualObject {
    pub base: Dependable,
    pub escaped: bool,
    pub id: u32,
    pub fields: ZoneVector<Variable>,
}

impl VirtualObject {
    #[inline]
    pub unsafe fn field_at(this: *const Self, offset: i32) -> Maybe<Variable> {
        check!(is_aligned_i32_i32(offset, TAGGED_SIZE), c"IsAligned(offset, kTaggedSize)");
        check!(!Self::has_escaped(this), c"!HasEscaped()");
        if offset < 0 || offset >= Self::size(this) {
            // TODO(turbofan): Reading out-of-bounds can only happen in unreachable
            // code. In this case, we have to mark the object as escaping to avoid
            // dead nodes in the graph. This is a workaround that should be removed
            // once we can handle dead nodes everywhere.
            return nothing::<Variable>();
        }
        just_copy::<Variable>(*ZoneVector::<Variable>::at(&raw const (*this).fields, (offset / TAGGED_SIZE) as usize))
    }

    #[inline]
    pub unsafe fn field_at_maybe(this: *const Self, maybe_offset: Maybe<i32>) -> Maybe<Variable> {
        let mut offset: i32 = 0;
        if !Maybe::<i32>::to(&raw const maybe_offset, &raw mut offset) {
            return nothing::<Variable>();
        }
        Self::field_at(this, offset)
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        TAGGED_SIZE.wrapping_mul(ZoneVector::<Variable>::size(&raw const (*this).fields) as i32)
    }

    /// Escaped might mean that the object escaped to untracked memory or that it
    /// is used in an operation that requires materialization.
    #[inline]
    pub unsafe fn set_escaped(this: *mut Self) { (*this).escaped = true; }

    #[inline]
    pub unsafe fn has_escaped(this: *const Self) -> bool { (*this).escaped }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const Variable {
        ZoneVector::<Variable>::begin(&raw const (*this).fields)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const Variable { ZoneVector::<Variable>::end(&raw const (*this).fields) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisResult {
    pub tracker: *mut EscapeAnalysisTracker,
}

impl EscapeAnalysisResult {
    #[inline]
    pub unsafe fn new(tracker: *mut EscapeAnalysisTracker) -> Self { Self { tracker } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysis {
    pub base: EffectGraphReducer,
    pub tracker: *mut EscapeAnalysisTracker,
    pub jsgraph: *mut JSGraph,
}

impl EscapeAnalysis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EffectGraphReducer::destroy(this as *mut EffectGraphReducer); }

    #[inline]
    pub unsafe fn analysis_result(this: *mut Self) -> EscapeAnalysisResult {
        EscapeAnalysisResult::new((*this).tracker)
    }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { (*this).jsgraph }
}

impl rt::Destroy for EscapeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapeAnalysis) { EscapeAnalysis::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sidetable {
    pub map: NodeVector,
}

impl Sidetable {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { map: NodeVector::new(zone) } }

    #[inline]
    pub unsafe fn index(this: *mut Self, node: *const Node) -> *mut *mut Node {
        let id = Node::id(node);
        if id as usize >= NodeVector::size(&raw const (*this).map) {
            NodeVector::resize(&raw mut (*this).map, id.wrapping_add(1) as usize);
        }
        NodeVector::index_mut(&raw mut (*this).map, id as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseSidetable<T> {
    pub def_value: T,
    pub map: ZoneUnorderedMap<u32, T, hash<u32>>,
}

impl<T: Copy> SparseSidetable<T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, def_value: T) {
        (*this).def_value = def_value;
        <ZoneUnorderedMap<u32, T, hash<u32>>>::construct(&raw mut (*this).map, zone, 0);
    }

    #[inline]
    pub unsafe fn get(this: *const Self, node: *const Node) -> *const T
    where
        HashTableZoneAllocator<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, hash<u32>>,
            pair<u32, T>,
        >: FindBlock<u32, __hash_value_type<u32, T>, pair<u32, T>>,
    {
        let iter =
            <UnorderedMapPairZoneAllocator<u32, T, hash<u32>>>::find(&raw const (*this).map.base, &Node::id(node));
        if !eq_hash_const_iterator::<u32, T>(
            iter,
            <UnorderedMapPairZoneAllocator<u32, T, hash<u32>>>::end(&raw const (*this).map.base),
        ) {
            &raw const (*iter.arrow()).second
        } else {
            &raw const (*this).def_value
        }
    }
}

impl SparseSidetable<VariableTrackerState> {
    #[inline]
    pub unsafe fn set(this: *mut Self, node: *const Node, mut value: VariableTrackerState) {
        let iter = <UnorderedMapPairZoneAllocator<u32, VariableTrackerState, hash<u32>>>::find_mut_u32(
            &raw mut (*this).map.base,
            &Node::id(node),
        );
        if !eq::<u32, VariableTrackerState>(
            iter,
            <UnorderedMapPairZoneAllocator<u32, VariableTrackerState, hash<u32>>>::end_mut(&raw mut (*this).map.base),
        ) {
            (*iter.arrow()).second = value;
        } else if VariableTrackerState::ne(&raw const value, &raw const (*this).def_value) {
            <UnorderedMapPairZoneAllocator<u32, VariableTrackerState, hash<u32>>>::insert_u32(&raw mut (*this).map.base, __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeVariableTrackerState>>::from___hash_value_type_hash_iterator(iter), &mut make_pair_4::<u32, VariableTrackerState>(Node::id(node), &raw mut value));
        }
    }
}

impl SparseSidetable<*mut VirtualObject> {
    #[inline]
    pub unsafe fn set(this: *mut Self, node: *const Node, value: *mut VirtualObject) {
        let iter = <UnorderedMapPairZoneAllocator<u32, *mut VirtualObject, hash<u32>>>::find_mut(
            &raw mut (*this).map.base,
            &Node::id(node),
        );
        if !eq::<u32, *mut VirtualObject>(
            iter,
            <UnorderedMapPairZoneAllocator<u32, *mut VirtualObject, hash<u32>>>::end_mut(&raw mut (*this).map.base),
        ) {
            (*iter.arrow()).second = value;
        } else if value != (*this).def_value {
            <UnorderedMapPairZoneAllocator<u32, *mut VirtualObject, hash<u32>>>::insert_u32(&raw mut (*this).map.base, __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeVirtualObjectU32>>::from___hash_value_type_hash_iterator(iter), &mut make_pair::<u32, *mut VirtualObject>(Node::id(node), value));
        }
    }
}

/// Keeps track of the changes to the current node during reduction.
/// Encapsulates the current state of the IR graph and the reducer state like
/// side-tables. All access to the IR and the reducer state should happen through
/// a ReduceScope to ensure that changes and dependencies are tracked and all
/// necessary node revisitations happen.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceScope {
    pub current_node: *mut Node,
    pub reduction: *mut EffectGraphReducerReduction,
}

impl ReduceScope {
    #[inline]
    pub unsafe fn new(node: *mut Node, reduction: *mut EffectGraphReducerReduction) -> Self {
        Self { current_node: node, reduction }
    }

    #[inline]
    pub unsafe fn set_value_changed(this: *mut Self) {
        EffectGraphReducerReduction::set_value_changed(Self::reduction(this));
    }

    #[inline]
    pub unsafe fn current_node(self) -> *mut Node { self.current_node }

    #[inline]
    pub unsafe fn reduction(this: *mut Self) -> *mut EffectGraphReducerReduction { (*this).reduction }
}

/// A VariableTracker object keeps track of the values of variables at all points
/// of the effect chain and introduces new phi nodes when necessary.
/// Initially and by default, variables are mapped to nullptr, which means that
/// the variable allocation point does not dominate the current point on the
/// effect chain. We map variables that represent uninitialized memory to the
/// Dead node to ensure it is not read.
/// Unmapped values are impossible by construction, it is indistinguishable if a
/// PersistentMap does not contain an element or maps it to the default element.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableTracker {
    pub zone: *mut Zone,
    pub graph: *mut JSGraph,
    pub table: SparseSidetable<VariableTrackerState>,
    pub buffer: NodeVector,
    pub reducer: *mut EffectGraphReducer,
    pub next_variable: i32,
    pub tick_counter: *mut TickCounter,
}

/// The state of all variables at one point in the effect chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableTrackerState {
    pub map: PersistentMap<Variable, *mut Node>,
}

impl VariableTrackerState {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { map: PersistentMap::<Variable, *mut Node>::new(zone, std::ptr::null_mut::<Node>()) }
    }

    #[inline]
    pub unsafe fn get(this: *const Self, var: Variable) -> *mut Node {
        check!(var.ne(Variable::invalid()), c"var != Variable::Invalid()");
        *PersistentMap::<Variable, *mut Node>::get_2(&raw const (*this).map, &raw const var)
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, var: Variable, node: *mut Node) {
        check!(var.ne(Variable::invalid()), c"var != Variable::Invalid()");
        PersistentMap::<Variable, *mut Node>::set(&raw mut (*this).map, var, node);
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMapIterator<Variable, *mut Node> {
        PersistentMap::<Variable, *mut Node>::begin::<()>(&raw const (*this).map)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMapIterator<Variable, *mut Node> {
        PersistentMap::<Variable, *mut Node>::end(&raw const (*this).map)
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool {
        PersistentMap::<Variable, *mut Node>::ne(&raw const (*this).map, &raw const (*other).map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableTrackerScope {
    pub base: ReduceScope,
    pub states: *mut VariableTracker,
    pub current_state: VariableTrackerState,
}

impl VariableTrackerScope {
    #[inline]
    pub unsafe fn get(this: *mut Self, var: Variable) -> Maybe<*mut Node> {
        let node = VariableTrackerState::get(&raw const (*this).current_state, var);
        if !node.is_null() && matches!(Node::opcode(node), IrOpcodeValue::Dead) {
            // TODO(turbofan): We use {Dead} as a sentinel for uninitialized memory.
            // Reading uninitialized memory can only happen in unreachable code. In
            // this case, we have to mark the object as escaping to avoid dead nodes
            // in the graph. This is a workaround that should be removed once we can
            // handle dead nodes everywhere.
            return nothing_8::<Node>();
        }
        just_copy::<*mut Node>(node)
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, var: Variable, node: *mut Node) {
        VariableTrackerState::set(&raw mut (*this).current_state, var, node);
    }
}

impl VariableTracker {
    #[inline]
    pub unsafe fn new_variable(this: *mut Self) -> Variable {
        let v = (*this).next_variable;
        (*this).next_variable = v.wrapping_add(1);
        Variable::with_id(v)
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, var: Variable, effect: *mut Node) -> *mut Node {
        VariableTrackerState::get(SparseSidetable::<VariableTrackerState>::get(&raw const (*this).table, effect), var)
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }
}

/// Encapsulates the current state of the escape analysis reducer to preserve
/// invariants regarding changes and re-visitation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisTracker {
    pub virtual_objects: SparseSidetable<*mut VirtualObject>,
    pub replacements: Sidetable,
    pub framestate_might_lazy_deopt: ZoneUnorderedMapBool,
    pub variable_states: VariableTracker,
    pub next_object_id: u32,
    pub number_of_tracked_bytes: i32,
    pub jsgraph: *mut JSGraph,
    pub zone: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisTrackerScope {
    pub base: VariableTrackerScope,
    pub tracker: *mut EscapeAnalysisTracker,
    pub reducer: *mut EffectGraphReducer,
    pub vobject: *mut VirtualObject,
    pub replacement: *mut Node,
}

impl EscapeAnalysisTrackerScope {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        reducer: *mut EffectGraphReducer,
        tracker: *mut EscapeAnalysisTracker,
        node: *mut Node,
        reduction: *mut EffectGraphReducerReduction,
    ) {
        VariableTrackerScope::construct(
            this as *mut VariableTrackerScope,
            &raw mut (*tracker).variable_states,
            node,
            reduction,
        );
        (*this).tracker = tracker;
        (*this).reducer = reducer;
        (*this).vobject = std::ptr::null_mut::<VirtualObject>();
        (*this).replacement = std::ptr::null_mut::<Node>();
    }

    #[inline]
    pub unsafe fn get_virtual_object(this: *mut Self, node: *mut Node) -> *const VirtualObject {
        let vobject = *SparseSidetable::<*mut VirtualObject>::get(&raw const (*(*this).tracker).virtual_objects, node);
        if !vobject.is_null() {
            Dependable::add_dependency(vobject as *mut Dependable, (*this).base.base.current_node());
        }
        vobject
    }

    /// Create or retrieve a virtual object for the current node.
    #[inline]
    pub unsafe fn init_virtual_object(this: *mut Self, size: i32) -> *const VirtualObject {
        let mut vobject = *SparseSidetable::<*mut VirtualObject>::get(
            &raw const (*(*this).tracker).virtual_objects,
            (*this).base.base.current_node(),
        );
        if !vobject.is_null() {
            check!(VirtualObject::size(vobject) == size, c"vobject->size() == size");
        } else {
            vobject = EscapeAnalysisTracker::new_virtual_object((*this).tracker, size);
        }
        if !vobject.is_null() {
            Dependable::add_dependency(vobject as *mut Dependable, (*this).base.base.current_node());
        }
        (*this).vobject = vobject;
        vobject
    }

    #[inline]
    pub unsafe fn set_virtual_object(this: *mut Self, object: *mut Node) {
        (*this).vobject =
            *SparseSidetable::<*mut VirtualObject>::get(&raw const (*(*this).tracker).virtual_objects, object);
    }

    #[inline]
    pub unsafe fn set_escaped(this: *mut Self, node: *mut Node) {
        let object = *SparseSidetable::<*mut VirtualObject>::get(&raw const (*(*this).tracker).virtual_objects, node);
        if !object.is_null() {
            if VirtualObject::has_escaped(object) {
                return;
            }
            VirtualObject::set_escaped(object);
            Dependable::revisit_dependants(object as *mut Dependable, (*this).reducer);
        }
    }

    /// The inputs of the current node have to be accessed through the scope to
    /// ensure that they respect the node replacements.
    #[inline]
    pub unsafe fn value_input(this: *mut Self, i: i32) -> *mut Node {
        EscapeAnalysisTracker::resolve_replacement(
            (*this).tracker,
            NodeProperties::get_value_input((*this).base.base.current_node(), i),
        )
    }

    #[inline]
    pub unsafe fn context_input(this: *mut Self) -> *mut Node {
        EscapeAnalysisTracker::resolve_replacement(
            (*this).tracker,
            NodeProperties::get_context_input((*this).base.base.current_node()),
        )
    }

    /// Accessing the current node is fine for `FrameState nodes.
    #[inline]
    pub unsafe fn current_node(this: *mut Self) -> *mut Node { (*this).base.base.current_node() }

    #[inline]
    pub unsafe fn set_replacement(this: *mut Self, replacement: *mut Node) {
        (*this).replacement = replacement;
        (*this).vobject = if !replacement.is_null() {
            *SparseSidetable::<*mut VirtualObject>::get(&raw const (*(*this).tracker).virtual_objects, replacement)
        } else {
            std::ptr::null_mut::<VirtualObject>()
        };
        if !replacement.is_null() {}
    }

    #[inline]
    pub unsafe fn mark_for_deletion(this: *mut Self) {
        Self::set_replacement(this, MachineGraph::dead((*(*this).tracker).jsgraph as *mut MachineGraph));
    }

    #[inline]
    pub unsafe fn frame_state_might_lazy_deopt(this: *mut Self, framestate: *mut Node) -> bool {
        let it = UnorderedMapBoolNode::find_mut(
            &raw mut (*(*this).tracker).framestate_might_lazy_deopt.base,
            &raw const framestate,
        );
        if !eq::<*mut Node, bool>(
            it,
            UnorderedMapBoolNode::end_mut(&raw mut (*(*this).tracker).framestate_might_lazy_deopt.base),
        ) {
            return (*it.arrow()).second;
        }
        let range = Node::uses(framestate);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            match Node::opcode(use_) {
                IrOpcodeValue::Checkpoint
                | IrOpcodeValue::Deoptimize
                | IrOpcodeValue::DeoptimizeIf
                | IrOpcodeValue::DeoptimizeUnless => {
                    // These nodes only cause eager deopts.
                }
                _ => 'switch: {
                    if matches!(Node::opcode(use_), IrOpcodeValue::FrameState)
                        && !Self::frame_state_might_lazy_deopt(this, use_)
                    {
                        break 'switch;
                    }
                    *UnorderedMapBoolNode::index_copy(
                        &raw mut (*(*this).tracker).framestate_might_lazy_deopt.base,
                        &raw const framestate,
                    ) = true;
                    return true;
                }
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        *UnorderedMapBoolNode::index_copy(
            &raw mut (*(*this).tracker).framestate_might_lazy_deopt.base,
            &raw const framestate,
        ) = false;
        false
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).replacement
            != *Sidetable::index(&raw mut (*(*this).tracker).replacements, (*this).base.base.current_node())
            || (*this).vobject
                != *SparseSidetable::<*mut VirtualObject>::get(
                    &raw const (*(*this).tracker).virtual_objects,
                    (*this).base.base.current_node(),
                )
        {
            EffectGraphReducerReduction::set_value_changed(ReduceScope::reduction(this as *mut ReduceScope));
        }
        *Sidetable::index(&raw mut (*(*this).tracker).replacements, (*this).base.base.current_node()) =
            (*this).replacement;
        SparseSidetable::<*mut VirtualObject>::set(
            &raw mut (*(*this).tracker).virtual_objects,
            (*this).base.base.current_node(),
            (*this).vobject,
        );
        VariableTrackerScope::destroy(this as *mut VariableTrackerScope);
    }
}

impl rt::Destroy for EscapeAnalysisTrackerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapeAnalysisTrackerScope) { EscapeAnalysisTrackerScope::destroy(this) }
}

impl EscapeAnalysisTracker {
    #[inline]
    pub unsafe fn construct(this: *mut Self, jsgraph: *mut JSGraph, reducer: *mut EffectGraphReducer, zone: *mut Zone) {
        SparseSidetable::<*mut VirtualObject>::construct(
            &raw mut (*this).virtual_objects,
            zone,
            std::ptr::null_mut::<VirtualObject>(),
        );
        (*this).replacements = Sidetable::new(zone);
        ZoneUnorderedMapBool::construct(&raw mut (*this).framestate_might_lazy_deopt, zone, 0);
        VariableTracker::construct(&raw mut (*this).variable_states, jsgraph, reducer, zone);
        (*this).next_object_id = 0;
        (*this).number_of_tracked_bytes = 0;
        (*this).jsgraph = jsgraph;
        (*this).zone = zone;
    }

    #[inline]
    pub unsafe fn get_replacement_of(this: *mut Self, node: *mut Node) -> *mut Node {
        *Sidetable::index(&raw mut (*this).replacements, node)
    }

    #[inline]
    pub unsafe fn resolve_replacement(this: *mut Self, node: *mut Node) -> *mut Node {
        let replacement = Self::get_replacement_of(this, node);
        if !replacement.is_null() {
            return replacement;
        }
        node
    }

    pub const TRACKING_BUDGET: i32 = 1300;

    #[inline]
    pub unsafe fn new_virtual_object(this: *mut Self, size: i32) -> *mut VirtualObject {
        if (*this).number_of_tracked_bytes.wrapping_add(size) >= Self::TRACKING_BUDGET {
            if V8_FLAGS.trace_turbo_bailouts.to_bool() {
                print_str(cout.p(), c"Bailing out in Escape Analysis because of kTrackingBudget\n".as_ptr());
            }
            return std::ptr::null_mut::<VirtualObject>();
        }
        (*this).number_of_tracked_bytes = (*this).number_of_tracked_bytes.wrapping_add(size);
        Zone::make_virtual_object(
            (*this).zone,
            &raw mut (*this).variable_states,
            {
                let v = (*this).next_object_id;
                (*this).next_object_id = v.wrapping_add(1);
                v
            },
            size,
        )
    }
}

impl EffectGraphReducer {
    pub unsafe fn construct(
        this: *mut Self,
        graph: *mut TFGraph,
        reduce: *mut function_5<*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction>,
        tick_counter: *mut TickCounter,
        zone: *mut Zone,
    ) {
        (*this).num_states = (EffectGraphReducerState::Visited as u8).wrapping_add(1);
        (*this).graph = graph;
        NodeMarker::<EffectGraphReducerState>::construct(&raw mut (*this).state, graph, (*this).num_states as u32);
        (*this).revisit = ZoneStack::<*mut Node>::new(zone);
        (*this).stack = ZoneStack::<EffectGraphReducerNodeState>::new(zone);
        (*this).reduce =
            function_5::<*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction>::new_move(reduce);
        (*this).tick_counter = tick_counter;
    }

    pub unsafe fn reduce_from(this: *mut Self, node: *mut Node) {
        // Perform DFS and eagerly trigger revisitation as soon as possible.
        // A stack element {node, i} indicates that input i of node should be visited
        // next.
        stack::<EffectGraphReducerNodeState, ZoneDeque<EffectGraphReducerNodeState>>::push::<32>(
            &raw mut (*this).stack.base,
            &mut EffectGraphReducerNodeState { node, input_index: 0 },
        );
        while !stack::<EffectGraphReducerNodeState, ZoneDeque<EffectGraphReducerNodeState>>::empty(
            &raw const (*this).stack.base,
        ) {
            TickCounter::tick_and_maybe_enter_safepoint((*this).tick_counter);
            let current = (*stack::<EffectGraphReducerNodeState, ZoneDeque<EffectGraphReducerNodeState>>::top_mut_2::<
                32,
            >(&raw mut (*this).stack.base))
            .node;
            let input_index = &raw mut (*stack::<EffectGraphReducerNodeState, ZoneDeque<EffectGraphReducerNodeState>>::top_mut_2::<32>(&raw mut (*this).stack.base)).input_index;
            if *input_index < Node::input_count(current) {
                let input = Node::input_at(current, *input_index);
                *input_index = (*input_index).wrapping_add(1);
                match NodeMarker::<EffectGraphReducerState>::get(&raw mut (*this).state, input) {
                    EffectGraphReducerState::Visited => {
                        // The input is already reduced.
                    }
                    EffectGraphReducerState::OnStack => {
                        // The input is on the DFS stack right now, so it will be revisited
                        // later anyway.
                    }
                    EffectGraphReducerState::Unvisited | EffectGraphReducerState::Revisit => {
                        NodeMarker::<EffectGraphReducerState>::set(
                            &raw mut (*this).state,
                            input,
                            EffectGraphReducerState::OnStack,
                        );
                        stack::<EffectGraphReducerNodeState, ZoneDeque<EffectGraphReducerNodeState>>::push::<32>(
                            &raw mut (*this).stack.base,
                            &mut EffectGraphReducerNodeState { node: input, input_index: 0 },
                        );
                    }
                }
            } else {
                stack::<EffectGraphReducerNodeState, ZoneDeque<EffectGraphReducerNodeState>>::pop::<32>(
                    &raw mut (*this).stack.base,
                );
                let mut reduction = EffectGraphReducerReduction::new();
                function_5::<*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction>::call_2(
                    &raw const (*this).reduce,
                    current,
                    &raw mut reduction,
                );
                let range = Node::use_edges(current);
                let mut begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let edge = begin.deref();
                    // Mark uses for revisitation.
                    let use_ = edge.from();
                    if NodeProperties::is_effect_edge(edge) {
                        if reduction.effect_changed() {
                            Self::revisit(this, use_);
                        }
                    } else if reduction.value_changed() {
                        Self::revisit(this, use_);
                    }
                    UseEdgesIterator::inc(&raw mut begin);
                }
                NodeMarker::<EffectGraphReducerState>::set(
                    &raw mut (*this).state,
                    current,
                    EffectGraphReducerState::Visited,
                );
                // Process the revisitation buffer immediately. This improves performance
                // of escape analysis. Using a stack for {revisit} reverses the order in
                // which the revisitation happens. This also seems to improve performance.
                while !stack::<*mut Node, NodeDeque>::empty(&raw const (*this).revisit.base) {
                    let revisit = *stack::<*mut Node, NodeDeque>::top_mut_2::<64>(&raw mut (*this).revisit.base);
                    if matches!(
                        NodeMarker::<EffectGraphReducerState>::get(&raw mut (*this).state, revisit),
                        EffectGraphReducerState::Revisit
                    ) {
                        NodeMarker::<EffectGraphReducerState>::set(
                            &raw mut (*this).state,
                            revisit,
                            EffectGraphReducerState::OnStack,
                        );
                        stack::<EffectGraphReducerNodeState, ZoneDeque<EffectGraphReducerNodeState>>::push::<32>(
                            &raw mut (*this).stack.base,
                            &mut EffectGraphReducerNodeState { node: revisit, input_index: 0 },
                        );
                    }
                    stack::<*mut Node, NodeDeque>::pop::<64>(&raw mut (*this).revisit.base);
                }
            }
        }
    }

    /// Mark node for revisitation.
    pub unsafe fn revisit(this: *mut Self, node: *mut Node) {
        if matches!(
            NodeMarker::<EffectGraphReducerState>::get(&raw mut (*this).state, node),
            EffectGraphReducerState::Visited
        ) {
            NodeMarker::<EffectGraphReducerState>::set(&raw mut (*this).state, node, EffectGraphReducerState::Revisit);
            stack::<*mut Node, NodeDeque>::push_copy::<64>(&raw mut (*this).revisit.base, &raw const node);
        }
    }
}

impl VariableTracker {
    pub unsafe fn construct(this: *mut Self, graph: *mut JSGraph, reducer: *mut EffectGraphReducer, zone: *mut Zone) {
        (*this).zone = zone;
        (*this).graph = graph;
        SparseSidetable::<VariableTrackerState>::construct(
            &raw mut (*this).table,
            zone,
            VariableTrackerState::new(zone),
        );
        (*this).buffer = NodeVector::new(zone);
        (*this).reducer = reducer;
        (*this).next_variable = 0;
        (*this).tick_counter = EffectGraphReducer::tick_counter(reducer);
    }
}

impl VariableTrackerScope {
    pub unsafe fn construct(
        this: *mut Self,
        states: *mut VariableTracker,
        node: *mut Node,
        reduction: *mut EffectGraphReducerReduction,
    ) {
        *(this as *mut ReduceScope) = ReduceScope::new(node, reduction);
        (*this).states = states;
        (*this).current_state = VariableTrackerState::new((*states).zone);
        match Node::opcode(node) {
            IrOpcodeValue::EffectPhi => {
                (*this).current_state = VariableTracker::merge_inputs((*this).states, node);
            }
            _ => {
                let effect_inputs = Operator::effect_input_count(Node::op(node));
                if effect_inputs == 1 {
                    (*this).current_state = *SparseSidetable::<VariableTrackerState>::get(
                        &raw const (*(*this).states).table,
                        NodeProperties::get_effect_input(node, 0),
                    );
                }
            }
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*ReduceScope::reduction(this as *mut ReduceScope)).effect_changed()
            && VariableTrackerState::ne(
                SparseSidetable::<VariableTrackerState>::get(
                    &raw const (*(*this).states).table,
                    (*this).base.current_node(),
                ),
                &raw const (*this).current_state,
            )
        {
            EffectGraphReducerReduction::set_effect_changed(ReduceScope::reduction(this as *mut ReduceScope));
        }
        SparseSidetable::<VariableTrackerState>::set(
            &raw mut (*(*this).states).table,
            (*this).base.current_node(),
            (*this).current_state,
        );
    }
}

impl VariableTracker {
    pub unsafe fn merge_inputs(this: *mut Self, effect_phi: *mut Node) -> VariableTrackerState {
        // A variable that is mapped to [nullptr] was not assigned a value on every
        // execution path to the current effect phi. Relying on the invariant that
        // every variable is initialized (at least with a sentinel like the Dead
        // node), this means that the variable initialization does not dominate the
        // current point. So for loop effect phis, we can keep nullptr for a variable
        // as long as the first input of the loop has nullptr for this variable. For
        // non-loop effect phis, we can even keep it nullptr as long as any input has
        // nullptr.
        let arity = Operator::effect_input_count(Node::op(effect_phi));
        let control = NodeProperties::get_control_input(effect_phi, 0);
        let is_loop = matches!(Node::opcode(control), IrOpcodeValue::Loop);
        NodeVector::reserve(&raw mut (*this).buffer, arity.wrapping_add(1) as usize);
        let first_input = *SparseSidetable::<VariableTrackerState>::get(
            &raw const (*this).table,
            NodeProperties::get_effect_input(effect_phi, 0),
        );
        let mut result = first_input;
        let mut begin = VariableTrackerState::begin(&raw const first_input);
        let end = VariableTrackerState::end(&raw const first_input);
        while <PersistentMapIterator<Variable, *mut Node>>::ne(&raw const begin, &raw const end) {
            let var_value = <PersistentMapIterator<Variable, *mut Node>>::deref_2(&raw const begin);
            TickCounter::tick_and_maybe_enter_safepoint((*this).tick_counter);
            let value = var_value.second;
            if !value.is_null() {
                let var = var_value.first;
                NodeVector::clear(&raw mut (*this).buffer);
                NodeVector::push_back_copy(&raw mut (*this).buffer, &raw const value);
                let mut identical_inputs = true;
                let mut num_defined_inputs: i32 = 1;
                for i in 1..arity {
                    let next_value = VariableTrackerState::get(
                        SparseSidetable::<VariableTrackerState>::get(
                            &raw const (*this).table,
                            NodeProperties::get_effect_input(effect_phi, i),
                        ),
                        var,
                    );
                    if next_value != value {
                        identical_inputs = false;
                    }
                    if !next_value.is_null() {
                        num_defined_inputs = num_defined_inputs.wrapping_add(1);
                    }
                    NodeVector::push_back_copy(&raw mut (*this).buffer, &raw const next_value);
                }
                let old_value = VariableTrackerState::get(
                    SparseSidetable::<VariableTrackerState>::get(&raw const (*this).table, effect_phi),
                    var,
                );
                if !old_value.is_null() {}
                // Reuse a previously created phi node if possible.
                if !old_value.is_null()
                    && matches!(Node::opcode(old_value), IrOpcodeValue::Phi)
                    && NodeProperties::get_control_input(old_value, 0) == control
                {
                    // Since a phi node can never dominate its control node,
                    // [old_value] cannot originate from the inputs. Thus [old_value]
                    // must have been created by a previous reduction of this [effect_phi].
                    for i in 0..arity {
                        let old_input = NodeProperties::get_value_input(old_value, i);
                        let new_input: *mut Node =
                            if !(*NodeVector::index_mut(&raw mut (*this).buffer, i as usize)).is_null() {
                                *NodeVector::index_mut(&raw mut (*this).buffer, i as usize)
                            } else {
                                MachineGraph::dead((*this).graph as *mut MachineGraph)
                            };
                        if old_input != new_input {
                            NodeProperties::replace_value_input(old_value, new_input, i);
                            EffectGraphReducer::revisit((*this).reducer, old_value);
                        }
                    }
                    VariableTrackerState::set(&raw mut result, var, old_value);
                } else if num_defined_inputs == 1 && is_loop {
                    // For loop effect phis, the variable initialization dominates iff it
                    // dominates the first input.
                    VariableTrackerState::set(&raw mut result, var, value);
                } else if num_defined_inputs < arity {
                    // If the variable is undefined on some input of this non-loop effect
                    // phi, then its initialization does not dominate this point.
                    VariableTrackerState::set(&raw mut result, var, std::ptr::null_mut::<Node>());
                } else {
                    // We only create a phi if the values are different.
                    if identical_inputs {
                        VariableTrackerState::set(&raw mut result, var, value);
                    } else {
                        NodeVector::push_back_copy(&raw mut (*this).buffer, &raw const control);
                        let phi = TFGraph::new_node_with_input_count(
                            MachineGraph::graph((*this).graph as *const MachineGraph),
                            CommonOperatorBuilder::phi(
                                MachineGraph::common((*this).graph as *const MachineGraph),
                                MachineRepresentation::Tagged,
                                arity,
                            ),
                            arity.wrapping_add(1),
                            NodeVector::front_mut(&raw mut (*this).buffer),
                            false,
                        );
                        // TODO(turbofan): Computing precise types here is tricky, because
                        // of the necessary revisitations. If we really need this, we should
                        // probably do it afterwards.
                        NodeProperties::set_type(phi, Type::any());
                        EffectGraphReducer::add_root((*this).reducer, phi);
                        VariableTrackerState::set(&raw mut result, var, phi);
                    }
                }
            }
            <PersistentMapIterator<Variable, *mut Node>>::inc(&raw mut begin);
        }
        result
    }
}

pub unsafe fn offset_of_field_access(op: *const Operator) -> i32 {
    let access = *field_access_of(op);
    access.offset
}

pub unsafe fn offset_of_element_at(access: *const ElementAccess, index: i32) -> Maybe<i32> {
    let representation = (*access).machine_type.representation();
    // Double elements accesses are not yet supported. See chromium:1237821.
    if matches!(representation, MachineRepresentation::Float64) {
        return nothing_i32();
    }
    let byte_index = shl(CheckedNumeric::<i32>::from_value(index), element_size_log2_of(representation));
    let offset = add(byte_index, (*access).header_size);
    let mut result: i32 = 0;
    if !offset.assign_if_valid::<{ IntegerRepresentation::Signed as i32 }>(&raw mut result) {
        return nothing_i32();
    }
    just_copy::<i32>(result)
}

pub unsafe fn offset_of_elements_access(op: *const Operator, index_node: *mut Node) -> Maybe<i32> {
    let index_type = NodeProperties::get_type(index_node);
    if !Type::is(&raw const index_type, Type::ordered_number()) {
        return nothing_i32();
    }
    let max = Type::max(&raw const index_type);
    let min = Type::min(&raw const index_type);
    if min < 0.0
        || min != max
        || !is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<i32, f64>,
            0,
            DstRangeRelationToSrcRangeImpl<i32, f64>,
        >(min)
    {
        return nothing_i32();
    }
    let index: i32 = rt::f64_to_i32(min);
    if index as f64 != min {
        return nothing_i32();
    }
    offset_of_element_at(element_access_of(op), index)
}

pub unsafe fn lower_compare_maps_without_load(
    checked_map: *mut Node,
    checked_against: *const ZoneCompactSet<MapRef>,
    jsgraph: *mut JSGraph,
) -> *mut Node {
    let true_node = JSGraph::true_constant(jsgraph).to_node_ptr();
    let false_node = JSGraph::false_constant(jsgraph).to_node_ptr();
    let mut replacement = false_node;
    let mut begin = ZoneCompactSet::<MapRef>::begin(checked_against);
    let end = ZoneCompactSet::<MapRef>::end(checked_against);
    while begin.ne(end) {
        let map = begin.deref();
        // We are using heap_constant_maybe_hole here instead of heap_constant_no_hole
        // as we cannot do the CHECK(object is hole) here as the compile thread is
        // parked during EscapeAnalysis for performance reasons, see pipeline.cc.
        // TODO(cffsmith): do manual checking against hole values here.
        let map_node = JSGraph::heap_constant_maybe_hole(
            jsgraph,
            Handle::<HeapObject>::from_handle::<Map>(MapRef::object(&raw const map)),
        );
        // We cannot create a HeapConstant type here as we are off-thread.
        NodeProperties::set_type(map_node, Type::internal());
        let comparison = TFGraph::new_node_node_operator_node(
            MachineGraph::graph(jsgraph as *const MachineGraph),
            SimplifiedOperatorBuilder::reference_equal(JSGraph::simplified(jsgraph)),
            checked_map,
            map_node,
        );
        NodeProperties::set_type(comparison, Type::boolean());
        if replacement == false_node {
            replacement = comparison;
        } else {
            replacement = TFGraph::new_node_node_node_operator_3(
                MachineGraph::graph(jsgraph as *const MachineGraph),
                CommonOperatorBuilder::select(
                    MachineGraph::common(jsgraph as *const MachineGraph),
                    MachineRepresentation::TaggedPointer,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                comparison,
                true_node,
                replacement,
            );
            NodeProperties::set_type(replacement, Type::boolean());
        }
        ZoneCompactSetConstIterator::inc(&raw mut begin);
    }
    replacement
}

pub unsafe fn check_maps_helper(
    current: *mut EscapeAnalysisTrackerScope,
    checked: *mut Node,
    target: ZoneCompactSet<MapRef>,
) -> bool {
    let vobject = EscapeAnalysisTrackerScope::get_virtual_object(current, checked);
    let mut map_field = Variable::new();
    let mut map = std::ptr::null_mut::<Node>();
    if !vobject.is_null()
        && !VirtualObject::has_escaped(vobject)
        && Maybe::<Variable>::to(
            &VirtualObject::field_at(vobject, offset_of!(HeapObject, map) as i32),
            &raw mut map_field,
        )
        && Maybe::<*mut Node>::to(
            &VariableTrackerScope::get(current as *mut VariableTrackerScope, map_field),
            &raw mut map,
        )
    {
        if !map.is_null() {
            let map_type = NodeProperties::get_type(map);
            if map_type.is_heap_constant()
                && ZoneCompactSet::<MapRef>::contains_handle(
                    &raw const target,
                    ObjectRef::as_map(&HeapConstantType::ref_(Type::as_heap_constant(&raw const map_type)).base),
                )
            {
                EscapeAnalysisTrackerScope::mark_for_deletion(current);
                return true;
            }
        } else {
            // If the variable has no value, we have not reached the fixed-point
            // yet.
            return true;
        }
    }
    false
}

pub unsafe fn reduce_node(op: *const Operator, current: *mut EscapeAnalysisTrackerScope, jsgraph: *mut JSGraph) {
    match IrOpcodeValue::try_from_raw(Operator::opcode(op) as u32) {
        Some(IrOpcodeValue::Allocate) => 'switch: {
            let size = NumberMatcher::new(EscapeAnalysisTrackerScope::value_input(current, 0));
            if !ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&raw const size.base)
            {
                break 'switch;
            }
            let size_int: i32 = rt::f64_to_i32(
                *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&raw const size.base),
            );
            if size_int as f64
                != *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&raw const size.base)
            {
                break 'switch;
            }
            let vobject = EscapeAnalysisTrackerScope::init_virtual_object(current, size_int);
            if !vobject.is_null() {
                // Initialize with dead nodes as a sentinel for uninitialized memory.
                for field in rt::values(VirtualObject::begin(vobject), VirtualObject::end(vobject)) {
                    VariableTrackerScope::set(
                        current as *mut VariableTrackerScope,
                        field,
                        MachineGraph::dead(jsgraph as *mut MachineGraph),
                    );
                }
            }
        }
        Some(IrOpcodeValue::FinishRegion) => {
            EscapeAnalysisTrackerScope::set_virtual_object(
                current,
                EscapeAnalysisTrackerScope::value_input(current, 0),
            );
        }
        Some(IrOpcodeValue::StoreField) => 'switch: {
            let object = EscapeAnalysisTrackerScope::value_input(current, 0);
            let mut value = EscapeAnalysisTrackerScope::value_input(current, 1);
            let vobject = EscapeAnalysisTrackerScope::get_virtual_object(current, object);
            let mut var = Variable::new();
            if matches!(Node::opcode(value), IrOpcodeValue::TrustedHeapConstant) {
                // TODO(dmercadier): enable escaping objects containing
                // TrustedHeapConstants. This is currently disabled because it leads to
                // bugs when Trusted HeapConstant and regular HeapConstant flow into the
                // same Phi, which can then be marked as Compressed, messing up the
                // tagging of the Trusted HeapConstant.
                EscapeAnalysisTrackerScope::set_escaped(current, object);
                EscapeAnalysisTrackerScope::set_escaped(current, value);
                break 'switch;
            }
            // BoundedSize fields cannot currently be materialized by the deoptimizer,
            // so we must not dematerialze them.
            if !vobject.is_null()
                && !VirtualObject::has_escaped(vobject)
                && Maybe::<Variable>::to(&VirtualObject::field_at(vobject, offset_of_field_access(op)), &raw mut var)
                && !(*field_access_of(op)).is_bounded_size_access
            {
                VariableTrackerScope::set(current as *mut VariableTrackerScope, var, value);
                EscapeAnalysisTrackerScope::mark_for_deletion(current);
            } else {
                EscapeAnalysisTrackerScope::set_escaped(current, object);
                EscapeAnalysisTrackerScope::set_escaped(current, value);
            }
        }
        Some(IrOpcodeValue::StoreElement) => {
            let object = EscapeAnalysisTrackerScope::value_input(current, 0);
            let index = EscapeAnalysisTrackerScope::value_input(current, 1);
            let mut value = EscapeAnalysisTrackerScope::value_input(current, 2);
            let vobject = EscapeAnalysisTrackerScope::get_virtual_object(current, object);
            let mut offset: i32 = 0;
            let mut var = Variable::new();
            if !vobject.is_null()
                && !VirtualObject::has_escaped(vobject)
                && Maybe::<i32>::to(&offset_of_elements_access(op, index), &raw mut offset)
                && Maybe::<Variable>::to(&VirtualObject::field_at(vobject, offset), &raw mut var)
            {
                VariableTrackerScope::set(current as *mut VariableTrackerScope, var, value);
                EscapeAnalysisTrackerScope::mark_for_deletion(current);
            } else {
                EscapeAnalysisTrackerScope::set_escaped(current, value);
                EscapeAnalysisTrackerScope::set_escaped(current, object);
            }
        }
        Some(IrOpcodeValue::LoadField) => {
            let object = EscapeAnalysisTrackerScope::value_input(current, 0);
            let vobject = EscapeAnalysisTrackerScope::get_virtual_object(current, object);
            let mut var = Variable::new();
            let mut value = std::ptr::null_mut::<Node>();
            if !vobject.is_null()
                && !VirtualObject::has_escaped(vobject)
                && Maybe::<Variable>::to(&VirtualObject::field_at(vobject, offset_of_field_access(op)), &raw mut var)
                && Maybe::<*mut Node>::to(
                    &VariableTrackerScope::get(current as *mut VariableTrackerScope, var),
                    &raw mut value,
                )
            {
                EscapeAnalysisTrackerScope::set_replacement(current, value);
            } else {
                EscapeAnalysisTrackerScope::set_escaped(current, object);
            }
        }
        Some(IrOpcodeValue::LoadElement) => 'switch: {
            let object = EscapeAnalysisTrackerScope::value_input(current, 0);
            let index = EscapeAnalysisTrackerScope::value_input(current, 1);
            let vobject = EscapeAnalysisTrackerScope::get_virtual_object(current, object);
            let mut offset: i32 = 0;
            let mut var = Variable::new();
            let mut value = std::ptr::null_mut::<Node>();
            if !vobject.is_null()
                && !VirtualObject::has_escaped(vobject)
                && Maybe::<i32>::to(&offset_of_elements_access(op, index), &raw mut offset)
                && Maybe::<Variable>::to(&VirtualObject::field_at(vobject, offset), &raw mut var)
                && Maybe::<*mut Node>::to(
                    &VariableTrackerScope::get(current as *mut VariableTrackerScope, var),
                    &raw mut value,
                )
            {
                EscapeAnalysisTrackerScope::set_replacement(current, value);
                break 'switch;
            } else if !vobject.is_null() && !VirtualObject::has_escaped(vobject) {
                // Compute the known length (aka the number of elements) of {object}
                // based on the virtual object information.
                let access = element_access_of(op);
                let length = VirtualObject::size(vobject)
                    .wrapping_sub((*access).header_size)
                    .wrapping_shr(element_size_log2_of((*access).machine_type.representation()) as u32);
                let mut var0 = Variable::new();
                let mut var1 = Variable::new();
                let mut value0 = std::ptr::null_mut::<Node>();
                let mut value1 = std::ptr::null_mut::<Node>();
                if length == 1
                    && Maybe::<Variable>::to(
                        &VirtualObject::field_at_maybe(vobject, offset_of_element_at(access, 0)),
                        &raw mut var,
                    )
                    && Maybe::<*mut Node>::to(
                        &VariableTrackerScope::get(current as *mut VariableTrackerScope, var),
                        &raw mut value,
                    )
                    && (value.is_null() || Type::is(&NodeProperties::get_type(value), (*access).type_))
                {
                    // The {object} has no elements, and we know that the load_element
                    // {index} must be within bounds, thus it must always yield this
                    // one element of {object}.
                    EscapeAnalysisTrackerScope::set_replacement(current, value);
                    break 'switch;
                } else if length == 2
                    && Maybe::<Variable>::to(
                        &VirtualObject::field_at_maybe(vobject, offset_of_element_at(access, 0)),
                        &raw mut var0,
                    )
                    && Maybe::<*mut Node>::to(
                        &VariableTrackerScope::get(current as *mut VariableTrackerScope, var0),
                        &raw mut value0,
                    )
                    && (value0.is_null() || Type::is(&NodeProperties::get_type(value0), (*access).type_))
                    && Maybe::<Variable>::to(
                        &VirtualObject::field_at_maybe(vobject, offset_of_element_at(access, 1)),
                        &raw mut var1,
                    )
                    && Maybe::<*mut Node>::to(
                        &VariableTrackerScope::get(current as *mut VariableTrackerScope, var1),
                        &raw mut value1,
                    )
                    && (value1.is_null() || Type::is(&NodeProperties::get_type(value1), (*access).type_))
                {
                    if !value0.is_null() && !value1.is_null() {
                        // The {object} has exactly two elements, so the load_element
                        // must return one of them (i.e. either the element at index
                        // 0 or the one at index 1). So we can turn the load_element
                        // into a Select operation instead (still allowing the {object}
                        // to be scalar replaced). We must however mark the elements
                        // of the {object} itself as escaping.
                        let check = TFGraph::new_node::<Number>(
                            MachineGraph::graph(jsgraph as *const MachineGraph),
                            SimplifiedOperatorBuilder::number_equal(JSGraph::simplified(jsgraph)),
                            index,
                            JSGraph::zero_constant(jsgraph),
                        );
                        NodeProperties::set_type(check, Type::boolean());
                        let select = TFGraph::new_node_node_node_operator_3(
                            MachineGraph::graph(jsgraph as *const MachineGraph),
                            CommonOperatorBuilder::select(
                                MachineGraph::common(jsgraph as *const MachineGraph),
                                (*access).machine_type.representation(),
                                BranchHint::None,
                                BranchSemantics::Unspecified,
                            ),
                            check,
                            value0,
                            value1,
                        );
                        NodeProperties::set_type(select, (*access).type_);
                        EscapeAnalysisTrackerScope::set_replacement(current, select);
                        EscapeAnalysisTrackerScope::set_escaped(current, value0);
                        EscapeAnalysisTrackerScope::set_escaped(current, value1);
                        break 'switch;
                    } else {
                        // If the variables have no values, we have
                        // not reached the fixed-point yet.
                        break 'switch;
                    }
                }
            }
            EscapeAnalysisTrackerScope::set_escaped(current, object);
        }
        Some(IrOpcodeValue::TypeGuard) => {
            EscapeAnalysisTrackerScope::set_virtual_object(
                current,
                EscapeAnalysisTrackerScope::value_input(current, 0),
            );
        }
        Some(IrOpcodeValue::ReferenceEqual) => 'switch: {
            let left = EscapeAnalysisTrackerScope::value_input(current, 0);
            let right = EscapeAnalysisTrackerScope::value_input(current, 1);
            let left_object = EscapeAnalysisTrackerScope::get_virtual_object(current, left);
            let right_object = EscapeAnalysisTrackerScope::get_virtual_object(current, right);
            let mut replacement: *mut Node = std::ptr::null_mut::<Node>();
            if !left_object.is_null() && !VirtualObject::has_escaped(left_object) {
                if !right_object.is_null()
                    && !VirtualObject::has_escaped(right_object)
                    && VirtualObject::id(left_object) == VirtualObject::id(right_object)
                {
                    replacement = JSGraph::true_constant(jsgraph).to_node_ptr();
                } else {
                    replacement = JSGraph::false_constant(jsgraph).to_node_ptr();
                }
            } else if !right_object.is_null() && !VirtualObject::has_escaped(right_object) {
                replacement = JSGraph::false_constant(jsgraph).to_node_ptr();
            }
            // TODO(turbofan) This is a workaround for uninhabited types. If we
            // replaced a value of uninhabited type with a constant, we would
            // widen the type of the node. This could produce inconsistent
            // types (which might confuse representation selection). We get
            // around this by refusing to constant-fold and escape-analyze
            // if the type is not inhabited.
            if !replacement.is_null()
                && !NodeProperties::get_type(left).is_none()
                && !NodeProperties::get_type(right).is_none()
            {
                EscapeAnalysisTrackerScope::set_replacement(current, replacement);
                break 'switch;
            }
            EscapeAnalysisTrackerScope::set_escaped(current, left);
            EscapeAnalysisTrackerScope::set_escaped(current, right);
        }
        Some(IrOpcodeValue::CheckMaps) => 'switch: {
            let params = *check_maps_parameters_of(op);
            let checked = EscapeAnalysisTrackerScope::value_input(current, 0);
            if check_maps_helper(current, checked, *CheckMapsParameters::maps(&raw const params)) {
                break 'switch;
            }
            EscapeAnalysisTrackerScope::set_escaped(current, checked);
        }
        Some(IrOpcodeValue::TransitionElementsKindOrCheckMap) => 'switch: {
            let params = *elements_transition_with_multiple_sources_of(op);
            let checked = EscapeAnalysisTrackerScope::value_input(current, 0);
            if check_maps_helper(
                current,
                checked,
                ZoneCompactSet::<MapRef>::with_handle(ElementsTransitionWithMultipleSources::target(&raw const params)),
            ) {
                break 'switch;
            }
            EscapeAnalysisTrackerScope::set_escaped(current, checked);
        }
        Some(IrOpcodeValue::CompareMaps) => 'switch: {
            let object = EscapeAnalysisTrackerScope::value_input(current, 0);
            let vobject = EscapeAnalysisTrackerScope::get_virtual_object(current, object);
            let mut map_field = Variable::new();
            let mut object_map = std::ptr::null_mut::<Node>();
            if !vobject.is_null()
                && !VirtualObject::has_escaped(vobject)
                && Maybe::<Variable>::to(
                    &VirtualObject::field_at(vobject, offset_of!(HeapObject, map) as i32),
                    &raw mut map_field,
                )
                && Maybe::<*mut Node>::to(
                    &VariableTrackerScope::get(current as *mut VariableTrackerScope, map_field),
                    &raw mut object_map,
                )
            {
                if !object_map.is_null() {
                    EscapeAnalysisTrackerScope::set_replacement(
                        current,
                        lower_compare_maps_without_load(object_map, compare_maps_parameters_of(op), jsgraph),
                    );
                    break 'switch;
                } else {
                    // If the variable has no value, we have not reached the fixed-point
                    // yet.
                    break 'switch;
                }
            }
            EscapeAnalysisTrackerScope::set_escaped(current, object);
        }
        Some(IrOpcodeValue::CheckHeapObject) => {
            let checked = EscapeAnalysisTrackerScope::value_input(current, 0);
            match Node::opcode(checked) {
                IrOpcodeValue::Allocate | IrOpcodeValue::FinishRegion | IrOpcodeValue::HeapConstant => {
                    EscapeAnalysisTrackerScope::set_replacement(current, checked);
                }
                _ => {
                    EscapeAnalysisTrackerScope::set_escaped(current, checked);
                }
            }
        }
        Some(IrOpcodeValue::MapGuard) => {
            let object = EscapeAnalysisTrackerScope::value_input(current, 0);
            let vobject = EscapeAnalysisTrackerScope::get_virtual_object(current, object);
            if !vobject.is_null() && !VirtualObject::has_escaped(vobject) {
                EscapeAnalysisTrackerScope::mark_for_deletion(current);
            }
        }
        Some(IrOpcodeValue::StateValues) => {
            // We visit StateValue nodes through their correpsonding FrameState node,
            // so we need to make sure we revisit the FrameState.
            ReduceScope::set_value_changed(current as *mut ReduceScope);
        }
        Some(IrOpcodeValue::FrameState) => 'switch: {
            // We mark the receiver and closure as escaping due to the non-standard
            // `.getThis` API.
            let frame_state = FrameState::new(EscapeAnalysisTrackerScope::current_node(current));
            let type_ = FrameStateInfo::type_(frame_state.frame_state_info());
            // This needs to be kept in sync with the frame types supported in
            // `OptimizedJSFrame::summarize`.
            if !matches!(
                type_,
                FrameStateType::UnoptimizedFunction
                    | FrameStateType::JavaScriptBuiltinContinuation
                    | FrameStateType::JavaScriptBuiltinContinuationWithCatch
            ) {
                break 'switch;
            }
            if !EscapeAnalysisTrackerScope::frame_state_might_lazy_deopt(
                current,
                EscapeAnalysisTrackerScope::current_node(current),
            ) {
                // Only lazy deopt frame states are used to generate stack traces.
                break 'switch;
            }
            let mut it = StateValuesAccess::new(frame_state.parameters()).begin();
            if !StateValuesAccessIterator::done(&raw const it) {
                let receiver = StateValuesAccessIterator::node(&raw mut it);
                if !receiver.is_null() {
                    EscapeAnalysisTrackerScope::set_escaped(current, receiver);
                }
                EscapeAnalysisTrackerScope::set_escaped(current, frame_state.function());
            }
        }
        _ => {
            // For unknown nodes, treat all value inputs as escaping.
            let value_input_count = Operator::value_input_count(op);
            for i in 0..value_input_count {
                let input = EscapeAnalysisTrackerScope::value_input(current, i);
                EscapeAnalysisTrackerScope::set_escaped(current, input);
            }
            if OperatorProperties::has_context_input(op) {
                EscapeAnalysisTrackerScope::set_escaped(current, EscapeAnalysisTrackerScope::context_input(current));
            }
        }
    }
}

impl EscapeAnalysis {
    pub unsafe fn reduce(this: *mut Self, node: *mut Node, reduction: *mut EffectGraphReducerReduction) {
        let op = Node::op(node);
        rt::object!(
            current = EscapeAnalysisTrackerScope::construct(
                this as *mut EffectGraphReducer,
                (*this).tracker,
                node,
                reduction
            )
        );
        reduce_node(op, current, Self::jsgraph(this));
    }

    pub unsafe fn construct(this: *mut Self, jsgraph: *mut JSGraph, tick_counter: *mut TickCounter, zone: *mut Zone) {
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction>);
            EffectGraphReducer::construct(
                this as *mut EffectGraphReducer,
                MachineGraph::graph(jsgraph as *const MachineGraph),
                {
                    function_5::<*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction>::construct::<
                        EscapeAnalysisClosure,
                    >(t.p(), EscapeAnalysisClosure { this_: this });
                    t.live()
                },
                tick_counter,
                zone,
            );
        }
        (*this).tracker = Zone::make_escape_analysis_tracker(zone, jsgraph, this as *mut EffectGraphReducer, zone);
        (*this).jsgraph = jsgraph;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisClosure {
    pub this_: *mut EscapeAnalysis,
}

impl EscapeAnalysisClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node, reduction: *mut EffectGraphReducerReduction) {
        EscapeAnalysis::reduce((*this).this_, node, reduction);
    }
}

rt::forward!(EscapeAnalysisClosure as Call<*mut Node, *mut EffectGraphReducerReduction>: call(this: *const Self, node: *mut Node, reduction: *mut EffectGraphReducerReduction) = Self::call);

impl EscapeAnalysisResult {
    pub unsafe fn get_replacement_of(this: *mut Self, node: *mut Node) -> *mut Node {
        let replacement = EscapeAnalysisTracker::get_replacement_of((*this).tracker, node);
        // Replacements cannot have replacements. This is important to ensure
        // re-visitation: If a replacement is replaced, then all nodes accessing
        // the replacement have to be updated.
        if !replacement.is_null() {}
        replacement
    }

    pub unsafe fn get_virtual_object_field(
        this: *mut Self,
        vobject: *const VirtualObject,
        field: i32,
        effect: *mut Node,
    ) -> *mut Node {
        VariableTracker::get(
            &raw mut (*(*this).tracker).variable_states,
            Maybe::<Variable>::from_just_move(&mut VirtualObject::field_at(vobject, field)),
            effect,
        )
    }

    pub unsafe fn get_virtual_object(this: *mut Self, node: *mut Node) -> *const VirtualObject {
        *SparseSidetable::<*mut VirtualObject>::get(&raw const (*(*this).tracker).virtual_objects, node)
    }
}

impl VirtualObject {
    pub unsafe fn construct(this: *mut Self, var_states: *mut VariableTracker, id: u32, size: i32) {
        *(this as *mut Dependable) = Dependable::new(VariableTracker::zone(var_states));
        (*this).escaped = false;
        (*this).id = id;
        (*this).fields = ZoneVector::<Variable>::new(VariableTracker::zone(var_states));
        let num_fields = size / TAGGED_SIZE;
        ZoneVector::<Variable>::reserve(&raw mut (*this).fields, num_fields as usize);
        for _ in 0..num_fields {
            ZoneVector::<Variable>::push_back(&raw mut (*this).fields, &mut VariableTracker::new_variable(var_states));
        }
    }
}
