// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/escape-analysis.cc, src/compiler/escape-analysis.h

use crate::imports::cout;
use crate::include::v8_maybe::{Maybe, New, just_copy, nothing};
use crate::lib::algorithm::sort_with_comp_ptr;
use crate::lib::functional::{__policy_storage, function_5};
use crate::lib::ostream::print_str;
use crate::lib::unordered_map::{UnorderedMapBoolNode, __hash_map_const_iterator, eq, eq_hash_const_iterator};
use crate::lib::utility::make_pair;
use crate::src::base::hashing::{HashValueWithId, hash, hash_value_i32};
use crate::src::base::logging::check;
use crate::src::base::numerics::checked_math::{CheckedNumeric, add, shl};
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::{DstRangeRelationToSrcRangeImpl, IntegerRepresentation};
use crate::src::codegen::machine_type::{MachineRepresentation, element_size_log2_of};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{BranchHint, TAGGED_SIZE};
use crate::src::compiler::common_operator::{BranchSemantics, FrameState};
use crate::src::compiler::frame_states::FrameStateType;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_matchers::{NumberMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::persistent_map::{IterationOrder, PersistentMap};
use crate::src::compiler::simplified_operator::{
    ElementAccess, check_maps_parameters_of, compare_maps_parameters_of, element_access_of,
    elements_transition_with_multiple_sources_of, field_access_of,
};
use crate::src::compiler::state_values_utils::StateValuesAccess;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::base::macros::is_aligned_i32_i32;
use crate::src::copies::lib::algorithm::unique;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::heap_object::HeapObject;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{NodeVector, ZoneStack, ZoneUnorderedMap, ZoneUnorderedMapBool, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::TAGGED_SIZE_LOG2};

/// {EffectGraphReducer} reduces up to a fixed point. It distinguishes changes to
/// the effect output of a node from changes to the value output to reduce the
/// number of revisitations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectGraphReducer {
    pub num_states: u8,
    pub graph: Ptr<TFGraph>,
    pub state: NodeMarker<EffectGraphReducerState>,
    pub revisit: ZoneStack<Ptr<Node>>,
    pub stack: ZoneStack<EffectGraphReducerNodeState>,
    pub reduce: function_5<*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction>,
    pub tick_counter: Ptr<TickCounter>,
}

impl EffectGraphReducer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.reduce.destroy();
        self.stack.destroy::<32, 32>();
        self.revisit.destroy::<64, 64>();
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
    pub unsafe fn set_value_changed(&self) { self.m().value_changed = true; }

    #[inline]
    pub unsafe fn effect_changed(self) -> bool { self.effect_changed }

    #[inline]
    pub unsafe fn set_effect_changed(&self) { self.m().effect_changed = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectGraphReducerNodeState {
    pub node: Ptr<Node>,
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
    pub unsafe fn reduce_graph(&self) { self.reduce_from(self.graph.end()); }

    /// Add a new root node to start reduction from. This is useful if the reducer
    /// adds nodes that are not yet reachable, but should already be considered
    /// part of the graph.
    #[inline]
    pub unsafe fn add_root(&self, node: Ptr<Node>) {
        rt::dcheck!(matches!(self.state.get(node), EffectGraphReducerState::Unvisited));
        self.state.set(node, EffectGraphReducerState::Revisit);
        self.revisit.push_copy(node.p());
    }

    #[inline]
    pub unsafe fn tick_counter(&self) -> Ptr<TickCounter> { self.tick_counter }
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
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { dependants: NodeVector::new(zone) } }

    #[inline]
    pub unsafe fn add_dependency(&self, node: Ptr<Node>) { self.dependants.push_back_copy(node.p()); }

    #[inline]
    pub unsafe fn revisit_dependants(&self, reducer: Ptr<EffectGraphReducer>) {
        for node in rt::values(self.dependants.begin_mut(), self.dependants.end_mut()) {
            reducer.revisit(node);
        }
        self.dependants.clear();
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

rt::derives!(VirtualObject, base: Dependable);

impl VirtualObject {
    #[inline]
    pub unsafe fn field_at(&self, offset: i32) -> Maybe<Variable> {
        check!(is_aligned_i32_i32(offset, TAGGED_SIZE), c"IsAligned(offset, kTaggedSize)");
        check!(!self.has_escaped(), c"!HasEscaped()");
        if offset < 0 || offset >= self.size() {
            // TODO(turbofan): Reading out-of-bounds can only happen in unreachable
            // code. In this case, we have to mark the object as escaping to avoid
            // dead nodes in the graph. This is a workaround that should be removed
            // once we can handle dead nodes everywhere.
            return nothing::<Variable>();
        }
        just_copy(*self.fields.at((offset / TAGGED_SIZE) as usize))
    }

    #[inline]
    pub unsafe fn field_at_maybe(&self, maybe_offset: Maybe<i32>) -> Maybe<Variable> {
        let mut offset: i32 = 0;
        if !maybe_offset.to(offset.p()) {
            return nothing::<Variable>();
        }
        self.field_at(offset)
    }

    #[inline]
    pub unsafe fn id(&self) -> u32 { self.id }

    #[inline]
    pub unsafe fn size(&self) -> i32 { TAGGED_SIZE.wrapping_mul(self.fields.size() as i32) }

    /// Escaped might mean that the object escaped to untracked memory or that it
    /// is used in an operation that requires materialization.
    #[inline]
    pub unsafe fn set_escaped(&self) { self.m().escaped = true; }

    #[inline]
    pub unsafe fn has_escaped(&self) -> bool { self.escaped }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<Variable> { self.fields.begin() }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<Variable> { self.fields.end() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisResult {
    pub tracker: Ptr<EscapeAnalysisTracker>,
}

impl EscapeAnalysisResult {
    #[inline]
    pub unsafe fn new(tracker: Ptr<EscapeAnalysisTracker>) -> Self { Self { tracker } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysis {
    pub base: EffectGraphReducer,
    pub tracker: Ptr<EscapeAnalysisTracker>,
    pub jsgraph: Ptr<JSGraph>,
}

rt::derives!(EscapeAnalysis, base: EffectGraphReducer);

impl EscapeAnalysis {
    #[inline]
    pub unsafe fn destroy(&self) { EffectGraphReducer::destroy(self); }

    #[inline]
    // DCHECK(Complete());
    pub unsafe fn analysis_result(&self) -> EscapeAnalysisResult { EscapeAnalysisResult::new(self.tracker) }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }
}

impl rt::Destroy for EscapeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapeAnalysis) { EscapeAnalysis::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sidetable {
    pub map: NodeVector,
}

impl Sidetable {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { map: NodeVector::new(zone) } }

    #[inline]
    pub unsafe fn index(&self, node: Ptr<Node>) -> Ptr<Ptr<Node>> {
        let id = node.id();
        if id as usize >= self.map.size() {
            self.map.resize_usize(id.wrapping_add(1) as usize);
        }
        self.map.index_mut(id as usize)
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
    pub unsafe fn construct(&self, zone: Ptr<Zone>, def_value: T) {
        self.m().def_value = def_value;
        self.map.construct(zone, 0);
    }
}

impl SparseSidetable<VariableTrackerState> {
    #[inline]
    pub unsafe fn set(&self, node: Ptr<Node>, mut value: VariableTrackerState) {
        let iter = self.map.find_mut(Ptr::to(&mut node.id()));
        if !eq(iter, self.map.end_mut()) {
            iter.m().second = value;
        } else if value.ne(self.def_value.p()) {
            self.map.insert_u32(
                __hash_map_const_iterator::from___hash_value_type_hash_iterator(iter),
                Ptr::to(&mut make_pair::<u32, VariableTrackerState, _, _, u32, VariableTrackerState>(
                    node.id(),
                    value.p(),
                )),
            );
        }
    }

    #[inline]
    pub unsafe fn get(&self, node: Ptr<Node>) -> Ptr<VariableTrackerState> {
        let iter = self.map.find(Ptr::to(&mut node.id()));
        if !eq_hash_const_iterator(iter, self.map.end()) { iter.second.p() } else { self.def_value.p() }
    }
}

impl SparseSidetable<Ptr<VirtualObject>> {
    #[inline]
    pub unsafe fn set(&self, node: Ptr<Node>, value: Ptr<VirtualObject>) {
        let iter = self.map.find_mut_2(Ptr::to(&mut node.id()));
        if !eq(iter, self.map.end_mut()) {
            iter.m().second = value;
        } else if value != self.def_value {
            self.map.insert_u32(
                __hash_map_const_iterator::from___hash_value_type_hash_iterator(iter),
                Ptr::to(&mut make_pair::<u32, Ptr<VirtualObject>, _, _, u32, Ptr<VirtualObject>>(node.id(), value)),
            );
        }
    }

    #[inline]
    pub unsafe fn get(&self, node: Ptr<Node>) -> Ptr<Ptr<VirtualObject>> {
        let iter = self.map.find_2(Ptr::to(&mut node.id()));
        if !eq_hash_const_iterator(iter, self.map.end()) { iter.second.p() } else { self.def_value.p() }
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
    pub current_node: Ptr<Node>,
    pub reduction: Ptr<EffectGraphReducerReduction>,
}

impl ReduceScope {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>, reduction: Ptr<EffectGraphReducerReduction>) -> Self {
        Self { current_node: node, reduction }
    }

    #[inline]
    pub unsafe fn set_value_changed(&self) { self.reduction().set_value_changed(); }

    #[inline]
    pub unsafe fn current_node(self) -> Ptr<Node> { self.current_node }

    #[inline]
    pub unsafe fn reduction(&self) -> Ptr<EffectGraphReducerReduction> { self.reduction }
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
    pub zone: Ptr<Zone>,
    pub graph: Ptr<JSGraph>,
    pub table: SparseSidetable<VariableTrackerState>,
    pub buffer: NodeVector,
    pub changed: ZoneVector<Variable>,
    pub reducer: Ptr<EffectGraphReducer>,
    pub next_variable: i32,
    pub escaped: ZoneVector<bool>,
    pub tick_counter: Ptr<TickCounter>,
}

/// The state of all variables at one point in the effect chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableTrackerState {
    pub map: PersistentMap<Variable, Ptr<Node>>,
}

impl VariableTrackerState {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        Self { map: PersistentMap::<Variable, Ptr<Node>>::new(zone, Ptr::null()) }
    }

    #[inline]
    pub unsafe fn get(&self, var: Variable) -> Ptr<Node> {
        check!(var.ne(Variable::invalid()), c"var != Variable::Invalid()");
        *self.map.get_2(var.p())
    }

    #[inline]
    pub unsafe fn set(&self, var: Variable, node: Ptr<Node>) {
        check!(var.ne(Variable::invalid()), c"var != Variable::Invalid()");
        self.map.set(var, node);
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.map.begin::<()>().eq(Ptr::to(&mut self.map.end())) }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { self.map.ne(other.map.p()) }

    /// Calls {f} with each variable that has different values in the two states.
    #[inline]
    pub unsafe fn for_each_difference(&self, other: Ptr<Self>, f: impl Fn(Variable) + Copy) {
        self.map.for_each_difference::<Variable, Node>(
            other.map.p(),
            move |var: Variable, _: Ptr<Node>, _: Ptr<Node>| -> bool {
                f(var);
                true
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableTrackerScope {
    pub base: ReduceScope,
    pub states: Ptr<VariableTracker>,
    pub current_state: VariableTrackerState,
}

rt::derives!(VariableTrackerScope, base: ReduceScope);

impl VariableTrackerScope {
    #[inline]
    pub unsafe fn get(&self, var: Variable) -> Maybe<Ptr<Node>> {
        let node = self.current_state.get(var);
        if !node.is_null() && matches!(node.opcode(), IrOpcodeValue::Dead) {
            // TODO(turbofan): We use {Dead} as a sentinel for uninitialized memory.
            // Reading uninitialized memory can only happen in unreachable code. In
            // this case, we have to mark the object as escaping to avoid dead nodes
            // in the graph. This is a workaround that should be removed once we can
            // handle dead nodes everywhere.
            return nothing::<Ptr<Node>>();
        }
        just_copy(node)
    }

    #[inline]
    pub unsafe fn set(&self, var: Variable, node: Ptr<Node>) { self.current_state.set(var, node); }
}

impl VariableTracker {
    #[inline]
    pub unsafe fn new_variable(&self) -> Variable {
        self.escaped.push_back(Ptr::to(&mut false));
        let v = self.next_variable;
        self.m().next_variable = v.wrapping_add(1);
        Variable::with_id(v)
    }

    /// Nobody reads the fields of an object that has escaped, so there is no need
    /// to merge their values any more.
    #[inline]
    pub unsafe fn set_escaped(&self, var: Variable) { *self.escaped.index_mut(var.id as usize).m() = true; }

    #[inline]
    pub unsafe fn get(&self, var: Variable, effect: Ptr<Node>) -> Ptr<Node> { self.table.get(effect).get(var) }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

/// Encapsulates the current state of the escape analysis reducer to preserve
/// invariants regarding changes and re-visitation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisTracker {
    pub virtual_objects: SparseSidetable<Ptr<VirtualObject>>,
    pub replacements: Sidetable,
    pub framestate_might_lazy_deopt: ZoneUnorderedMapBool,
    pub variable_states: VariableTracker,
    pub next_object_id: u32,
    pub number_of_tracked_bytes: i32,
    pub jsgraph: Ptr<JSGraph>,
    pub zone: Ptr<Zone>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisTrackerScope {
    pub base: VariableTrackerScope,
    pub tracker: Ptr<EscapeAnalysisTracker>,
    pub reducer: Ptr<EffectGraphReducer>,
    pub vobject: Ptr<VirtualObject>,
    pub replacement: Ptr<Node>,
}

rt::derives!(EscapeAnalysisTrackerScope, base: VariableTrackerScope);

impl EscapeAnalysisTrackerScope {
    #[inline]
    pub unsafe fn construct(
        &self,
        reducer: Ptr<EffectGraphReducer>,
        tracker: Ptr<EscapeAnalysisTracker>,
        node: Ptr<Node>,
        reduction: Ptr<EffectGraphReducerReduction>,
    ) {
        VariableTrackerScope::construct(self, tracker.variable_states.p(), node, reduction);
        self.m().tracker = tracker;
        self.m().reducer = reducer;
        self.m().vobject = Ptr::null();
        self.m().replacement = Ptr::null();
    }

    #[inline]
    pub unsafe fn get_virtual_object(&self, node: Ptr<Node>) -> Ptr<VirtualObject> {
        let vobject = *self.tracker.virtual_objects.get(node);
        if !vobject.is_null() {
            vobject.add_dependency(self.base.base.current_node());
        }
        vobject
    }

    /// Create or retrieve a virtual object for the current node.
    #[inline]
    pub unsafe fn init_virtual_object(&self, size: i32) -> Ptr<VirtualObject> {
        rt::dcheck!(matches!(self.base.base.current_node().opcode(), IrOpcodeValue::Allocate));
        let mut vobject = *self.tracker.virtual_objects.get(self.base.base.current_node());
        if !vobject.is_null() {
            check!(vobject.size() == size, c"vobject->size() == size");
        } else {
            vobject = self.tracker.new_virtual_object(size);
        }
        if !vobject.is_null() {
            vobject.add_dependency(self.base.base.current_node());
        }
        self.m().vobject = vobject;
        vobject
    }

    #[inline]
    pub unsafe fn set_virtual_object(&self, object: Ptr<Node>) {
        self.m().vobject = *self.tracker.virtual_objects.get(object);
    }

    #[inline]
    pub unsafe fn set_escaped(&self, node: Ptr<Node>) {
        let object = *self.tracker.virtual_objects.get(node);
        if !object.is_null() {
            if object.has_escaped() {
                return;
            }
            object.set_escaped();
            for field in rt::values(object.begin(), object.end()) {
                self.tracker.variable_states.set_escaped(field);
            }
            object.revisit_dependants(self.reducer);
        }
    }

    /// The inputs of the current node have to be accessed through the scope to
    /// ensure that they respect the node replacements.
    #[inline]
    pub unsafe fn value_input(&self, i: i32) -> Ptr<Node> {
        self.tracker.resolve_replacement(NodeProperties::get_value_input(self.base.base.current_node(), i))
    }

    #[inline]
    pub unsafe fn context_input(&self) -> Ptr<Node> {
        self.tracker.resolve_replacement(NodeProperties::get_context_input(self.base.base.current_node()))
    }

    /// Accessing the current node is fine for `FrameState nodes.
    #[inline]
    // DCHECK_EQ(current_node()->opcode(), IrOpcode::FrameState);
    pub unsafe fn current_node(&self) -> Ptr<Node> { self.base.base.current_node() }

    #[inline]
    pub unsafe fn set_replacement(&self, replacement: Ptr<Node>) {
        self.m().replacement = replacement;
        self.m().vobject =
            if !replacement.is_null() { *self.tracker.virtual_objects.get(replacement) } else { Ptr::null() };
        if !replacement.is_null() {}
    }

    #[inline]
    pub unsafe fn mark_for_deletion(&self) { self.set_replacement(self.tracker.jsgraph.dead()); }

    #[inline]
    pub unsafe fn frame_state_might_lazy_deopt(&self, framestate: Ptr<Node>) -> bool {
        rt::dcheck!(matches!(framestate.opcode(), IrOpcodeValue::FrameState));
        let it = UnorderedMapBoolNode::find_mut_2(&self.tracker.framestate_might_lazy_deopt, framestate.p());
        if !eq(it, UnorderedMapBoolNode::end_mut(&self.tracker.framestate_might_lazy_deopt)) {
            return it.second;
        }
        let range = framestate.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            match use_.opcode() {
                IrOpcodeValue::Checkpoint
                | IrOpcodeValue::Deoptimize
                | IrOpcodeValue::DeoptimizeIf
                | IrOpcodeValue::DeoptimizeUnless => {
                    // These nodes only cause eager deopts.
                }
                _ => 'switch: {
                    if matches!(use_.opcode(), IrOpcodeValue::FrameState) && !self.frame_state_might_lazy_deopt(use_) {
                        break 'switch;
                    }
                    *UnorderedMapBoolNode::index_copy(&self.tracker.framestate_might_lazy_deopt, framestate.p()).m() =
                        true;
                    return true;
                }
            }
            begin.inc();
        }
        *UnorderedMapBoolNode::index_copy(&self.tracker.framestate_might_lazy_deopt, framestate.p()).m() = false;
        false
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.replacement != *self.tracker.replacements.index(self.base.base.current_node())
            || self.vobject != *self.tracker.virtual_objects.get(self.base.base.current_node())
        {
            self.reduction().set_value_changed();
        }
        *self.tracker.replacements.index(self.base.base.current_node()).m() = self.replacement;
        self.tracker.virtual_objects.set(self.base.base.current_node(), self.vobject);
        VariableTrackerScope::destroy(self);
    }
}

impl rt::Destroy for EscapeAnalysisTrackerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapeAnalysisTrackerScope) { EscapeAnalysisTrackerScope::destroy(&*this) }
}

impl EscapeAnalysisTracker {
    #[inline]
    pub unsafe fn construct(&self, jsgraph: Ptr<JSGraph>, reducer: Ptr<EffectGraphReducer>, zone: Ptr<Zone>) {
        self.virtual_objects.construct(zone, Ptr::null());
        self.m().replacements = Sidetable::new(zone);
        self.framestate_might_lazy_deopt.construct(zone, 0);
        self.variable_states.construct(jsgraph, reducer, zone);
        self.m().next_object_id = 0;
        self.m().number_of_tracked_bytes = 0;
        self.m().jsgraph = jsgraph;
        self.m().zone = zone;
    }

    #[inline]
    pub unsafe fn get_replacement_of(&self, node: Ptr<Node>) -> Ptr<Node> { *self.replacements.index(node) }

    #[inline]
    pub unsafe fn resolve_replacement(&self, node: Ptr<Node>) -> Ptr<Node> {
        let replacement = self.get_replacement_of(node);
        if !replacement.is_null() {
            return replacement;
        }
        node
    }

    pub const TRACKING_BUDGET: i32 = 2600;

    #[inline]
    pub unsafe fn new_virtual_object(&self, size: i32) -> Ptr<VirtualObject> {
        if self.number_of_tracked_bytes.wrapping_add(size) >= Self::TRACKING_BUDGET {
            if V8_FLAGS.trace_turbo_bailouts.to_value() {
                print_str(cout.p(), c"Bailing out in Escape Analysis because of kTrackingBudget\n".p());
            }
            return Ptr::null();
        }
        self.m().number_of_tracked_bytes = self.number_of_tracked_bytes.wrapping_add(size);
        self.zone.make_virtual_object(
            self.variable_states.p(),
            {
                let v = self.next_object_id;
                self.m().next_object_id = v.wrapping_add(1);
                v
            },
            size,
        )
    }
}

impl EffectGraphReducer {
    pub unsafe fn construct(
        &self,
        graph: Ptr<TFGraph>,
        reduce: Ptr<function_5<*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction>>,
        tick_counter: Ptr<TickCounter>,
        zone: Ptr<Zone>,
    ) {
        self.m().num_states = (EffectGraphReducerState::Visited as u8).wrapping_add(1);
        self.m().graph = graph;
        self.state.construct(graph, self.num_states as u32);
        self.m().revisit = ZoneStack::<Ptr<Node>>::new(zone);
        self.m().stack = ZoneStack::<EffectGraphReducerNodeState>::new(zone);
        self.m().reduce = function_5::new_move(reduce);
        self.m().tick_counter = tick_counter;
    }

    pub unsafe fn reduce_from(&self, node: Ptr<Node>) {
        // Perform DFS and eagerly trigger revisitation as soon as possible.
        // A stack element {node, i} indicates that input i of node should be visited
        // next.
        // DCHECK(stack.empty());
        self.stack.push_move(Ptr::to(&mut EffectGraphReducerNodeState { node, input_index: 0 }));
        while !self.stack.empty() {
            self.tick_counter.tick_and_maybe_enter_safepoint();
            let current = self.stack.top_mut_2().node;
            let input_index = self.stack.top_mut_2().input_index.p();
            if *input_index < current.input_count() {
                let input = current.input_at(*input_index);
                *input_index.m() = (*input_index).wrapping_add(1);
                match self.state.get(input) {
                    EffectGraphReducerState::Visited => {
                        // The input is already reduced.
                    }
                    EffectGraphReducerState::OnStack => {
                        // The input is on the DFS stack right now, so it will be revisited
                        // later anyway.
                    }
                    EffectGraphReducerState::Unvisited | EffectGraphReducerState::Revisit => {
                        self.state.set(input, EffectGraphReducerState::OnStack);
                        self.stack.push_move(Ptr::to(&mut EffectGraphReducerNodeState { node: input, input_index: 0 }));
                    }
                }
            } else {
                self.stack.pop::<32>();
                let mut reduction = EffectGraphReducerReduction::new();
                self.reduce.call(current, reduction.p());
                let range = current.use_edges();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let edge = begin.deref();
                    // Mark uses for revisitation.
                    let use_ = edge.from();
                    if NodeProperties::is_effect_edge(edge) {
                        if reduction.effect_changed() {
                            self.revisit(use_);
                        }
                    } else if reduction.value_changed() {
                        self.revisit(use_);
                    }
                    begin.inc();
                }
                self.state.set(current, EffectGraphReducerState::Visited);
                // Process the revisitation buffer immediately. This improves performance
                // of escape analysis. Using a stack for {revisit} reverses the order in
                // which the revisitation happens. This also seems to improve performance.
                while !self.revisit.empty() {
                    let revisit = *self.revisit.top_mut();
                    if matches!(self.state.get(revisit), EffectGraphReducerState::Revisit) {
                        self.state.set(revisit, EffectGraphReducerState::OnStack);
                        self.stack
                            .push_move(Ptr::to(&mut EffectGraphReducerNodeState { node: revisit, input_index: 0 }));
                    }
                    self.revisit.pop::<64>();
                }
            }
        }
    }

    /// Mark node for revisitation.
    pub unsafe fn revisit(&self, node: Ptr<Node>) {
        if matches!(self.state.get(node), EffectGraphReducerState::Visited) {
            self.state.set(node, EffectGraphReducerState::Revisit);
            self.revisit.push_copy(node.p());
        }
    }
}

impl VariableTracker {
    pub unsafe fn construct(&self, graph: Ptr<JSGraph>, reducer: Ptr<EffectGraphReducer>, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.m().graph = graph;
        self.table.construct(zone, VariableTrackerState::new(zone));
        self.m().buffer = NodeVector::new(zone);
        self.m().changed = ZoneVector::<Variable>::new(zone);
        self.m().reducer = reducer;
        self.m().next_variable = 0;
        self.m().escaped = ZoneVector::<bool>::new(zone);
        self.m().tick_counter = reducer.tick_counter();
    }
}

impl VariableTrackerScope {
    pub unsafe fn construct(
        &self,
        states: Ptr<VariableTracker>,
        node: Ptr<Node>,
        reduction: Ptr<EffectGraphReducerReduction>,
    ) {
        *self.p().cast::<ReduceScope>().m() = ReduceScope::new(node, reduction);
        self.m().states = states;
        self.m().current_state = VariableTrackerState::new(states.zone);
        match node.opcode() {
            IrOpcodeValue::EffectPhi => {
                self.m().current_state = self.states.merge_inputs(node);
            }
            _ => {
                let effect_inputs = node.op().effect_input_count();
                if effect_inputs == 1 {
                    self.m().current_state = *self.states.table.get(NodeProperties::get_effect_input(node, 0));
                    // DCHECK_EQ(0, effect_inputs);
                }
            }
        }
    }

    pub unsafe fn destroy(&self) {
        if !self.reduction().effect_changed()
            && (*self.states.table.get(self.current_node())).ne(self.current_state.p())
        {
            self.reduction().set_effect_changed();
        }
        self.states.table.set(self.current_node(), self.current_state);
    }
}

impl VariableTracker {
    pub unsafe fn merge_inputs(&self, effect_phi: Ptr<Node>) -> VariableTrackerState {
        // A variable that is mapped to [nullptr] was not assigned a value on every
        // execution path to the current effect phi. Relying on the invariant that
        // every variable is initialized (at least with a sentinel like the Dead
        // node), this means that the variable initialization does not dominate the
        // current point. So for loop effect phis, we can keep nullptr for a variable
        // as long as the first input of the loop has nullptr for this variable. For
        // non-loop effect phis, we can even keep it nullptr as long as any input has
        // nullptr.
        rt::dcheck!(matches!(effect_phi.opcode(), IrOpcodeValue::EffectPhi));
        let arity = effect_phi.op().effect_input_count();
        let control = NodeProperties::get_control_input(effect_phi, 0);
        let is_loop = matches!(control.opcode(), IrOpcodeValue::Loop);
        self.buffer.reserve(arity.wrapping_add(1) as usize);
        let mut first_input = *self.table.get(NodeProperties::get_effect_input(effect_phi, 0));
        let result = first_input;
        // Most variables have one value at all inputs. If it was also the result of
        // the last reduction, it stays the result: it comes from the first input, so
        // it can't be a phi node that was created here. So only look at the others,
        // which are few and quickly found, since the states share what is the same.
        // There is no last result at the first reduction, and no state at the end of
        // a loop before its first iteration was reduced.
        self.changed.clear();
        let add_differences = {
            let first_input = first_input.p();
            move |other: Ptr<VariableTrackerState>| {
                first_input.for_each_difference(other, move |var: Variable| {
                    self.changed.push_back_copy(var.p());
                });
            }
        };
        for i in 1..arity {
            let input = self.table.get(NodeProperties::get_effect_input(effect_phi, i));
            if !is_loop || !input.is_empty() {
                add_differences(input);
            }
        }
        let last_result = self.table.get(effect_phi);
        if !last_result.is_empty() {
            add_differences(last_result);
        }
        sort_with_comp_ptr::<IterationOrder<Variable, Ptr<Node>>, _>(
            self.changed.begin_mut(),
            self.changed.end_mut(),
            rt::zeroed!(IterationOrder<Variable, Ptr<Node>>),
        );
        self.changed.erase_with_last(unique(self.changed.begin_mut(), self.changed.end_mut()), self.changed.end_mut());
        for var in rt::values(self.changed.begin_mut(), self.changed.end_mut()) {
            self.tick_counter.tick_and_maybe_enter_safepoint();
            let value = first_input.get(var);
            if !value.is_null() {
                if *self.escaped.index_mut(var.id as usize) {
                    result.set(var, Ptr::null());
                    continue;
                }
                self.buffer.clear();
                self.buffer.push_back_copy(value.p());
                let mut identical_inputs = true;
                let mut num_defined_inputs: i32 = 1;
                for i in 1..arity {
                    let next_value = self.table.get(NodeProperties::get_effect_input(effect_phi, i)).get(var);
                    if next_value != value {
                        identical_inputs = false;
                    }
                    if !next_value.is_null() {
                        num_defined_inputs = num_defined_inputs.wrapping_add(1);
                    }
                    self.buffer.push_back_copy(next_value.p());
                }
                let old_value = self.table.get(effect_phi).get(var);
                if !old_value.is_null() {}
                // Reuse a previously created phi node if possible.
                if !old_value.is_null()
                    && matches!(old_value.opcode(), IrOpcodeValue::Phi)
                    && NodeProperties::get_control_input(old_value, 0) == control
                {
                    // Since a phi node can never dominate its control node,
                    // [old_value] cannot originate from the inputs. Thus [old_value]
                    // must have been created by a previous reduction of this [effect_phi].
                    for i in 0..arity {
                        let old_input = NodeProperties::get_value_input(old_value, i);
                        let new_input: Ptr<Node> = if !(*self.buffer.index_mut(i as usize)).is_null() {
                            *self.buffer.index_mut(i as usize)
                        } else {
                            self.graph.dead()
                        };
                        if old_input != new_input {
                            NodeProperties::replace_value_input(old_value, new_input, i);
                            self.reducer.revisit(old_value);
                        }
                    }
                    result.set(var, old_value);
                } else if num_defined_inputs == 1 && is_loop {
                    // For loop effect phis, the variable initialization dominates iff it
                    // dominates the first input.
                    rt::dcheck!(2 == arity);
                    // DCHECK_EQ(value, buffer[0]);
                    result.set(var, value);
                } else if num_defined_inputs < arity {
                    // If the variable is undefined on some input of this non-loop effect
                    // phi, then its initialization does not dominate this point.
                    result.set(var, Ptr::null());
                } else {
                    rt::dcheck!(num_defined_inputs == arity);
                    // We only create a phi if the values are different.
                    if identical_inputs {
                        result.set(var, value);
                    } else {
                        self.buffer.push_back_copy(control.p());
                        let phi = self.graph.graph().new_node_with_input_count(
                            self.graph.common().phi(MachineRepresentation::Tagged, arity),
                            arity.wrapping_add(1),
                            self.buffer.front_mut(),
                            false,
                        );
                        // TODO(turbofan): Computing precise types here is tricky, because
                        // of the necessary revisitations. If we really need this, we should
                        // probably do it afterwards.
                        NodeProperties::set_type(phi, Type::any());
                        self.reducer.add_root(phi);
                        result.set(var, phi);
                    }
                }
            }
        }
        result
    }
}

pub unsafe fn offset_of_field_access(op: Ptr<Operator>) -> i32 {
    rt::dcheck!(
        op.opcode() as i32 == IrOpcodeValue::LoadField as i32 || op.opcode() as i32 == IrOpcodeValue::StoreField as i32
    );
    let access = *field_access_of(op);
    access.offset
}

pub unsafe fn offset_of_element_at(access: Ptr<ElementAccess>, index: i32) -> Maybe<i32> {
    let representation = access.machine_type.representation();
    // Double elements accesses are not yet supported. See chromium:1237821.
    if matches!(representation, MachineRepresentation::Float64) {
        return nothing::<i32>();
    }
    rt::dcheck!(index >= 0);
    rt::dcheck!(element_size_log2_of(representation) >= TAGGED_SIZE_LOG2);
    let byte_index = shl(CheckedNumeric::from_value(index), element_size_log2_of(representation));
    let offset = add(byte_index, access.header_size);
    let mut result: i32 = 0;
    if !offset.assign_if_valid::<{ IntegerRepresentation::Signed as i32 }>(result.p()) {
        return nothing::<i32>();
    }
    just_copy(result)
}

pub unsafe fn offset_of_elements_access(op: Ptr<Operator>, index_node: Ptr<Node>) -> Maybe<i32> {
    rt::dcheck!(
        op.opcode() as i32 == IrOpcodeValue::LoadElement as i32
            || op.opcode() as i32 == IrOpcodeValue::StoreElement as i32
    );
    let index_type = NodeProperties::get_type(index_node);
    if !index_type.is(Type::ordered_number()) {
        return nothing::<i32>();
    }
    let max = index_type.max();
    let min = index_type.min();
    if min < 0.0
        || min != max
        || !is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<i32, f64>,
            _,
            DstRangeRelationToSrcRangeImpl<i32, f64>,
        >(min)
    {
        return nothing::<i32>();
    }
    let index: i32 = rt::f64_to_i32(min);
    if index as f64 != min {
        return nothing::<i32>();
    }
    offset_of_element_at(element_access_of(op), index)
}

pub unsafe fn lower_compare_maps_without_load(
    checked_map: Ptr<Node>,
    checked_against: Ptr<ZoneCompactSet<MapRef>>,
    jsgraph: Ptr<JSGraph>,
) -> Ptr<Node> {
    let true_node = jsgraph.true_constant().to_node_ptr();
    let false_node = jsgraph.false_constant().to_node_ptr();
    let mut replacement = false_node;
    let begin = checked_against.begin();
    let end = checked_against.end();
    while begin.ne(end) {
        let map = begin.deref();
        // We are using heap_constant_maybe_hole here instead of heap_constant_no_hole
        // as we cannot do the CHECK(object is hole) here as the compile thread is
        // parked during EscapeAnalysis for performance reasons, see pipeline.cc.
        // TODO(cffsmith): do manual checking against hole values here.
        let map_node = jsgraph.heap_constant_maybe_hole(Handle_2::from_handle(map.object()));
        // We cannot create a HeapConstant type here as we are off-thread.
        NodeProperties::set_type(map_node, Type::internal());
        let comparison =
            jsgraph.graph().new_node_with_2_nodes(jsgraph.simplified().reference_equal(), checked_map, map_node);
        NodeProperties::set_type(comparison, Type::boolean());
        if replacement == false_node {
            replacement = comparison;
        } else {
            replacement = jsgraph.graph().new_node_with_3_nodes(
                jsgraph.common().select(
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
        begin.inc();
    }
    replacement
}

pub unsafe fn check_maps_helper(
    current: Ptr<EscapeAnalysisTrackerScope>,
    checked: Ptr<Node>,
    target: ZoneCompactSet<MapRef>,
) -> bool {
    let vobject = current.get_virtual_object(checked);
    let mut map_field = Variable::new();
    let mut map = Ptr::<Node>::null();
    if !vobject.is_null()
        && !vobject.has_escaped()
        && vobject.field_at(offset_of!(HeapObject, map) as i32).to(map_field.p())
        && current.get(map_field).to(map.p())
    {
        if !map.is_null() {
            let map_type = NodeProperties::get_type(map);
            if map_type.is_heap_constant() && target.contains_handle(map_type.as_heap_constant().ref_().as_map()) {
                current.mark_for_deletion();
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

pub unsafe fn reduce_node(op: Ptr<Operator>, current: Ptr<EscapeAnalysisTrackerScope>, jsgraph: Ptr<JSGraph>) {
    match IrOpcodeValue::try_from_raw(op.opcode() as u32) {
        Some(IrOpcodeValue::Allocate) => 'switch: {
            let size = NumberMatcher::new(current.value_input(0));
            if !ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&size) {
                break 'switch;
            }
            let size_int: i32 =
                rt::f64_to_i32(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&size));
            if size_int as f64 != *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&size)
            {
                break 'switch;
            }
            let vobject = current.init_virtual_object(size_int);
            if !vobject.is_null() {
                // Initialize with dead nodes as a sentinel for uninitialized memory.
                for field in rt::values(vobject.begin(), vobject.end()) {
                    current.set(field, jsgraph.dead());
                }
            }
        }
        Some(IrOpcodeValue::FinishRegion) => {
            current.set_virtual_object(current.value_input(0));
        }
        Some(IrOpcodeValue::StoreField) => 'switch: {
            let object = current.value_input(0);
            let mut value = current.value_input(1);
            let vobject = current.get_virtual_object(object);
            let mut var = Variable::new();
            if matches!(value.opcode(), IrOpcodeValue::TrustedHeapConstant) {
                // TODO(dmercadier): enable escaping objects containing
                // TrustedHeapConstants. This is currently disabled because it leads to
                // bugs when Trusted HeapConstant and regular HeapConstant flow into the
                // same Phi, which can then be marked as Compressed, messing up the
                // tagging of the Trusted HeapConstant.
                current.set_escaped(object);
                current.set_escaped(value);
                break 'switch;
            }
            // BoundedSize fields cannot currently be materialized by the deoptimizer,
            // so we must not dematerialze them.
            if !vobject.is_null()
                && !vobject.has_escaped()
                && vobject.field_at(offset_of_field_access(op)).to(var.p())
                && !field_access_of(op).is_bounded_size_access
            {
                current.set(var, value);
                current.mark_for_deletion();
            } else {
                current.set_escaped(object);
                current.set_escaped(value);
            }
        }
        Some(IrOpcodeValue::StoreElement) => {
            let object = current.value_input(0);
            let index = current.value_input(1);
            let mut value = current.value_input(2);
            let vobject = current.get_virtual_object(object);
            let mut offset: i32 = 0;
            let mut var = Variable::new();
            if !vobject.is_null()
                && !vobject.has_escaped()
                && offset_of_elements_access(op, index).to(offset.p())
                && vobject.field_at(offset).to(var.p())
            {
                current.set(var, value);
                current.mark_for_deletion();
            } else {
                current.set_escaped(value);
                current.set_escaped(object);
            }
        }
        Some(IrOpcodeValue::LoadField) => {
            let object = current.value_input(0);
            let vobject = current.get_virtual_object(object);
            let mut var = Variable::new();
            let mut value = Ptr::<Node>::null();
            if !vobject.is_null()
                && !vobject.has_escaped()
                && vobject.field_at(offset_of_field_access(op)).to(var.p())
                && current.get(var).to(value.p())
            {
                current.set_replacement(value);
            } else {
                current.set_escaped(object);
            }
        }
        Some(IrOpcodeValue::LoadElement) => 'switch: {
            let object = current.value_input(0);
            let index = current.value_input(1);
            let vobject = current.get_virtual_object(object);
            let mut offset: i32 = 0;
            let mut var = Variable::new();
            let mut value = Ptr::<Node>::null();
            if !vobject.is_null()
                && !vobject.has_escaped()
                && offset_of_elements_access(op, index).to(offset.p())
                && vobject.field_at(offset).to(var.p())
                && current.get(var).to(value.p())
            {
                current.set_replacement(value);
                break 'switch;
            } else if !vobject.is_null() && !vobject.has_escaped() {
                // Compute the known length (aka the number of elements) of {object}
                // based on the virtual object information.
                let access = element_access_of(op);
                let length = vobject
                    .size()
                    .wrapping_sub(access.header_size)
                    .wrapping_shr(element_size_log2_of(access.machine_type.representation()) as u32);
                let mut var0 = Variable::new();
                let mut var1 = Variable::new();
                let mut value0 = Ptr::<Node>::null();
                let mut value1 = Ptr::<Node>::null();
                if length == 1
                    && vobject.field_at_maybe(offset_of_element_at(access, 0)).to(var.p())
                    && current.get(var).to(value.p())
                    && (value.is_null() || NodeProperties::get_type(value).is(access.type_))
                {
                    // The {object} has no elements, and we know that the load_element
                    // {index} must be within bounds, thus it must always yield this
                    // one element of {object}.
                    current.set_replacement(value);
                    break 'switch;
                } else if length == 2
                    && vobject.field_at_maybe(offset_of_element_at(access, 0)).to(var0.p())
                    && current.get(var0).to(value0.p())
                    && (value0.is_null() || NodeProperties::get_type(value0).is(access.type_))
                    && vobject.field_at_maybe(offset_of_element_at(access, 1)).to(var1.p())
                    && current.get(var1).to(value1.p())
                    && (value1.is_null() || NodeProperties::get_type(value1).is(access.type_))
                {
                    if !value0.is_null() && !value1.is_null() {
                        // The {object} has exactly two elements, so the load_element
                        // must return one of them (i.e. either the element at index
                        // 0 or the one at index 1). So we can turn the load_element
                        // into a Select operation instead (still allowing the {object}
                        // to be scalar replaced). We must however mark the elements
                        // of the {object} itself as escaping.
                        let check = jsgraph.graph().new_node(
                            jsgraph.simplified().number_equal(),
                            index,
                            jsgraph.zero_constant(),
                        );
                        NodeProperties::set_type(check, Type::boolean());
                        let select = jsgraph.graph().new_node_with_3_nodes(
                            jsgraph.common().select(
                                access.machine_type.representation(),
                                BranchHint::None,
                                BranchSemantics::Unspecified,
                            ),
                            check,
                            value0,
                            value1,
                        );
                        NodeProperties::set_type(select, access.type_);
                        current.set_replacement(select);
                        current.set_escaped(value0);
                        current.set_escaped(value1);
                        break 'switch;
                    } else {
                        // If the variables have no values, we have
                        // not reached the fixed-point yet.
                        break 'switch;
                    }
                }
            }
            current.set_escaped(object);
        }
        Some(IrOpcodeValue::TypeGuard) => {
            current.set_virtual_object(current.value_input(0));
        }
        Some(IrOpcodeValue::ReferenceEqual) => 'switch: {
            let left = current.value_input(0);
            let right = current.value_input(1);
            let left_object = current.get_virtual_object(left);
            let right_object = current.get_virtual_object(right);
            let mut replacement: Ptr<Node> = Ptr::null();
            if !left_object.is_null() && !left_object.has_escaped() {
                if !right_object.is_null() && !right_object.has_escaped() && left_object.id() == right_object.id() {
                    replacement = jsgraph.true_constant().to_node_ptr();
                } else {
                    replacement = jsgraph.false_constant().to_node_ptr();
                }
            } else if !right_object.is_null() && !right_object.has_escaped() {
                replacement = jsgraph.false_constant().to_node_ptr();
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
                current.set_replacement(replacement);
                break 'switch;
            }
            current.set_escaped(left);
            current.set_escaped(right);
        }
        Some(IrOpcodeValue::CheckMaps) => 'switch: {
            let params = *check_maps_parameters_of(op);
            let checked = current.value_input(0);
            if check_maps_helper(current, checked, *params.maps()) {
                break 'switch;
            }
            current.set_escaped(checked);
        }
        Some(IrOpcodeValue::TransitionElementsKindOrCheckMap) => 'switch: {
            let params = *elements_transition_with_multiple_sources_of(op);
            let checked = current.value_input(0);
            if check_maps_helper(current, checked, ZoneCompactSet::<MapRef>::with_handle(params.target())) {
                break 'switch;
            }
            current.set_escaped(checked);
        }
        Some(IrOpcodeValue::CompareMaps) => 'switch: {
            let object = current.value_input(0);
            let vobject = current.get_virtual_object(object);
            let mut map_field = Variable::new();
            let mut object_map = Ptr::<Node>::null();
            if !vobject.is_null()
                && !vobject.has_escaped()
                && vobject.field_at(offset_of!(HeapObject, map) as i32).to(map_field.p())
                && current.get(map_field).to(object_map.p())
            {
                if !object_map.is_null() {
                    current.set_replacement(lower_compare_maps_without_load(
                        object_map,
                        compare_maps_parameters_of(op),
                        jsgraph,
                    ));
                    break 'switch;
                } else {
                    // If the variable has no value, we have not reached the fixed-point
                    // yet.
                    break 'switch;
                }
            }
            current.set_escaped(object);
        }
        Some(IrOpcodeValue::CheckHeapObject) => {
            let checked = current.value_input(0);
            match checked.opcode() {
                IrOpcodeValue::Allocate | IrOpcodeValue::FinishRegion | IrOpcodeValue::HeapConstant => {
                    current.set_replacement(checked);
                }
                _ => {
                    current.set_escaped(checked);
                }
            }
        }
        Some(IrOpcodeValue::MapGuard) => {
            let object = current.value_input(0);
            let vobject = current.get_virtual_object(object);
            if !vobject.is_null() && !vobject.has_escaped() {
                current.mark_for_deletion();
            }
        }
        Some(IrOpcodeValue::StateValues) => {
            // We visit StateValue nodes through their correpsonding FrameState node,
            // so we need to make sure we revisit the FrameState.
            current.set_value_changed();
        }
        Some(IrOpcodeValue::FrameState) => 'switch: {
            // We mark the receiver and closure as escaping due to the non-standard
            // `.getThis` API.
            let frame_state = FrameState::new(current.current_node());
            let type_ = frame_state.frame_state_info().type_();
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
            if !current.frame_state_might_lazy_deopt(current.current_node()) {
                // Only lazy deopt frame states are used to generate stack traces.
                break 'switch;
            }
            let it = StateValuesAccess::new(frame_state.parameters()).begin();
            if !it.done() {
                let receiver = it.node();
                if !receiver.is_null() {
                    current.set_escaped(receiver);
                }
                current.set_escaped(frame_state.function());
            }
        }
        _ => {
            // For unknown nodes, treat all value inputs as escaping.
            let value_input_count = op.value_input_count();
            for i in 0..value_input_count {
                let input = current.value_input(i);
                current.set_escaped(input);
            }
            if OperatorProperties::has_context_input(op) {
                current.set_escaped(current.context_input());
            }
        }
    }
}

impl EscapeAnalysis {
    pub unsafe fn reduce(&self, node: Ptr<Node>, reduction: Ptr<EffectGraphReducerReduction>) {
        let op = node.op();
        rt::object!(current = EscapeAnalysisTrackerScope::construct(self.p().cast(), self.tracker, node, reduction));
        reduce_node(op, current, self.jsgraph());
    }

    pub unsafe fn construct(&self, jsgraph: Ptr<JSGraph>, tick_counter: Ptr<TickCounter>, zone: Ptr<Zone>) {
        {
            let a = jsgraph.graph();
            rt::object!(
                function_5<*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction>,
                t = function_5::<*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction>::construct::<
                    EscapeAnalysisClosure,
                >(EscapeAnalysisClosure { this_: self.p() })
            );
            EffectGraphReducer::construct(self, a, t, tick_counter, zone);
        }
        self.m().tracker = zone.make_escape_analysis_tracker(jsgraph, self.p().cast(), zone);
        self.m().jsgraph = jsgraph;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisClosure {
    pub this_: Ptr<EscapeAnalysis>,
}

impl EscapeAnalysisClosure {
    #[inline]
    pub unsafe fn call(&self, node: Ptr<Node>, reduction: Ptr<EffectGraphReducerReduction>) {
        self.this_.reduce(node, reduction);
    }
}

impl EscapeAnalysisResult {
    pub unsafe fn get_replacement_of(&self, node: Ptr<Node>) -> Ptr<Node> {
        let replacement = self.tracker.get_replacement_of(node);
        // Replacements cannot have replacements. This is important to ensure
        // re-visitation: If a replacement is replaced, then all nodes accessing
        // the replacement have to be updated.
        // DCHECK_NULL(tracker->get_replacement_of(replacement));
        if !replacement.is_null() {}
        replacement
    }

    pub unsafe fn get_virtual_object_field(
        &self,
        vobject: Ptr<VirtualObject>,
        field: i32,
        effect: Ptr<Node>,
    ) -> Ptr<Node> {
        self.tracker.variable_states.get(Ptr::to(&mut vobject.field_at(field)).from_just_move(), effect)
    }

    pub unsafe fn get_virtual_object(&self, node: Ptr<Node>) -> Ptr<VirtualObject> {
        *self.tracker.virtual_objects.get(node)
    }
}

impl VirtualObject {
    pub unsafe fn construct(&self, var_states: Ptr<VariableTracker>, id: u32, size: i32) {
        *self.p().cast::<Dependable>().m() = Dependable::new(var_states.zone());
        self.m().escaped = false;
        self.m().id = id;
        self.m().fields = ZoneVector::<Variable>::new(var_states.zone());
        rt::dcheck!(is_aligned_i32_i32(size, TAGGED_SIZE));
        let num_fields = size / TAGGED_SIZE;
        self.fields.reserve(num_fields as usize);
        for _ in 0..num_fields {
            self.fields.push_back(Ptr::to(&mut var_states.new_variable()));
        }
    }
}
