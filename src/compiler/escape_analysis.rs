// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/escape-analysis.cc, src/compiler/escape-analysis.h

use crate::copies::lib::__ostream::basic_ostream::op_shl_char_traits_i8_i8_ptr;
use crate::imports::cout;
use crate::include::v8_maybe::{Maybe, Nothing_Variable, v8_Just_T_140_d378b, v8_Nothing_135_38e2d, v8_Nothing_135_729ab};
use crate::lib::__functional::function::__Cr_function_fn_d6905;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{__hash_const_iterator, __hash_node_8ce2, __hash_node_922c};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_01d95, __Cr_make_pair_T_T_525_9be21};
use crate::lib::stack::{__Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2, stack_Node_ptr_ZoneDeque_Node_ptr};
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __hash_map_const_iterator, unordered_map_Node_ptr_bool_2f43,
    unordered_map_u32_State_c79a, unordered_map_u32_e1a2,
};
use crate::src::base::hashing::{hash, hash_value_i32};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::checked_math::{
    CheckedNumeric, op_add_CheckedNumeric_i32_i32, op_shl_CheckedNumeric_i32_i32,
};
use crate::src::base::numerics::safe_conversions::IsValueInRangeForNumericType_i32_f64;
use crate::src::codegen::machine_type::{ElementSizeLog2Of, machine_representation};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{branch_hint, kTaggedSize};
use crate::src::compiler::common_operator::{CommonOperatorBuilder, FrameState, branch_semantics};
use crate::src::compiler::frame_states::{FrameStateInfo, frame_state_type};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Node, Node_UseEdges_iterator, Node_Uses_const_iterator};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_matchers::{FloatMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::persistent_map::{PersistentMap_Variable_Node_ptr_iterator, compiler_PersistentMap_7e2e3};
use crate::src::compiler::simplified_operator::{
    CheckMapsParameters, CheckMapsParametersOf, CompareMapsParametersOf, ElementAccess, ElementAccessOf,
    ElementsTransitionWithMultipleSources, ElementsTransitionWithMultipleSourcesOf, FieldAccessOf,
    SimplifiedOperatorBuilder,
};
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesAccess_iterator};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::copies::base::macros::IsAligned_i32_i32;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};
use crate::src::zone::zone_containers::{ZoneStack, ZoneUnorderedMap, ZoneUnorderedMap_Node_ptr_bool, ZoneVector};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sidetable_Node_ptr {
    pub map_: ZoneVector<*mut Node>,
}

impl Sidetable_Node_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { map_: ZoneVector::<*mut Node>::new(zone) } }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, node: *const Node) -> *mut *mut Node {
        let id = Node::id(node);
        if id as usize >= ZoneVector::<*mut Node>::size(&raw const (*this).map_) {
            ZoneVector::<*mut Node>::internal_resize_usize_c82b9(&raw mut (*this).map_, id.wrapping_add(1) as usize);
        }
        ZoneVector::<*mut Node>::op_index(&raw mut (*this).map_, id as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseSidetable<T> {
    pub def_value_: T,
    pub map_: ZoneUnorderedMap<u32, T, hash<u32>, __Cr_equal_to_7c429<u32>>,
}

impl<T: Copy> SparseSidetable<T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, def_value: T) {
        (*this).def_value_ = def_value;
        ZoneUnorderedMap::<u32, T, hash<u32>, __Cr_equal_to_7c429<u32>>::ctor_Zone_ptr(&raw mut (*this).map_, zone, 0);
    }
}

impl SparseSidetable<VariableTracker_State> {
    #[inline]
    pub unsafe fn Set(this: *mut Self, node: *const Node, mut value: VariableTracker_State) {
        let iter = unordered_map_u32_State_c79a::__Cr_find_u32_ref_b95cd(&raw mut (*this).map_.base, &Node::id(node));
        if !__Cr_op_eq_T_T_95895::<u32, VariableTracker_State>(
            iter,
            unordered_map_u32_State_c79a::end(&raw mut (*this).map_.base),
        ) {
            (*iter.op_arrow()).second = value;
        } else if VariableTracker_State::op_ne(&raw const value, &raw const (*this).def_value_) {
            unordered_map_u32_State_c79a::insert_pair_u32_State_0___hash_map_const_iterator_b735(
                &raw mut (*this).map_.base,
                __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_8ce2>>::__Cr_new_T_f60d3(iter),
                &mut __Cr_make_pair_T_T_525_01d95::<u32, VariableTracker_State>(Node::id(node), &raw mut value),
            );
        }
    }

    #[inline]
    pub unsafe fn compiler_Get_Node_ptr_const_241a2(
        this: *const Self,
        node: *const Node,
    ) -> *const VariableTracker_State {
        let iter =
            unordered_map_u32_State_c79a::__Cr_find_u32_ref_const_571d4(&raw const (*this).map_.base, &Node::id(node));
        if !__Cr_op_eq_T_T_7a4cb::<u32, VariableTracker_State>(
            iter,
            unordered_map_u32_State_c79a::end_const(&raw const (*this).map_.base),
        ) {
            &raw const (*iter.op_arrow()).second
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl SparseSidetable<*mut VirtualObject> {
    #[inline]
    pub unsafe fn Set_VirtualObject_ptr(this: *mut Self, node: *const Node, value: *mut VirtualObject) {
        let iter = unordered_map_u32_e1a2::__Cr_find_u32_ref_ded03(&raw mut (*this).map_.base, &Node::id(node));
        if !__Cr_op_eq_T_T_95895::<u32, *mut VirtualObject>(
            iter,
            unordered_map_u32_e1a2::end(&raw mut (*this).map_.base),
        ) {
            (*iter.op_arrow()).second = value;
        } else if value != (*this).def_value_ {
            unordered_map_u32_e1a2::insert_pair_u32_VirtualObject_ptr_0___hash_map_const_iterator_ffa0(
                &raw mut (*this).map_.base,
                __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_922c>>::__Cr_new_T_f60d3(iter),
                &mut __Cr_make_pair_T_T_525_9be21::<u32, *mut VirtualObject>(Node::id(node), value),
            );
        }
    }

    #[inline]
    pub unsafe fn compiler_Get_Node_ptr_const_f2639(this: *const Self, node: *const Node) -> *const *mut VirtualObject {
        let iter = unordered_map_u32_e1a2::__Cr_find_u32_ref_const_eaeea(&raw const (*this).map_.base, &Node::id(node));
        if !__Cr_op_eq_T_T_7a4cb::<u32, *mut VirtualObject>(
            iter,
            unordered_map_u32_e1a2::end_const(&raw const (*this).map_.base),
        ) {
            &raw const (*iter.op_arrow()).second
        } else {
            &raw const (*this).def_value_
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
    pub current_node_: *mut Node,
    pub reduction_: *mut EffectGraphReducer_Reduction,
}

impl ReduceScope {
    #[inline]
    pub unsafe fn new(node: *mut Node, reduction: *mut EffectGraphReducer_Reduction) -> Self {
        Self { current_node_: node, reduction_: reduction }
    }

    #[inline]
    pub unsafe fn SetValueChanged(this: *mut Self) {
        EffectGraphReducer_Reduction::set_value_changed(Self::reduction(this));
    }

    #[inline]
    pub unsafe fn current_node(self) -> *mut Node { self.current_node_ }

    #[inline]
    pub unsafe fn reduction(this: *mut Self) -> *mut EffectGraphReducer_Reduction { (*this).reduction_ }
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
    pub zone_: *mut Zone,
    pub graph_: *mut JSGraph,
    pub table_: SparseSidetable<VariableTracker_State>,
    pub buffer_: ZoneVector<*mut Node>,
    pub reducer_: *mut EffectGraphReducer,
    pub next_variable_: i32,
    pub tick_counter_: *mut TickCounter,
}

/// The state of all variables at one point in the effect chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableTracker_State {
    pub map_: compiler_PersistentMap_7e2e3<Variable, *mut Node>,
}

impl VariableTracker_State {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { map_: compiler_PersistentMap_7e2e3::<Variable, *mut Node>::new(zone, std::ptr::null_mut::<Node>()) }
    }

    #[inline]
    pub unsafe fn Get(this: *const Self, var: Variable) -> *mut Node {
        rt::check!(var.op_ne(Variable::Invalid()), V8_Fatal, c"var != Variable::Invalid()");
        *compiler_PersistentMap_7e2e3::<Variable, *mut Node>::Get_Variable_ref(&raw const (*this).map_, &raw const var)
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, var: Variable, node: *mut Node) {
        rt::check!(var.op_ne(Variable::Invalid()), V8_Fatal, c"var != Variable::Invalid()");
        compiler_PersistentMap_7e2e3::<Variable, *mut Node>::Set(&raw mut (*this).map_, var, node);
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMap_Variable_Node_ptr_iterator {
        compiler_PersistentMap_7e2e3::<Variable, *mut Node>::compiler_begin_const_8f60f(&raw const (*this).map_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMap_Variable_Node_ptr_iterator {
        compiler_PersistentMap_7e2e3::<Variable, *mut Node>::end(&raw const (*this).map_)
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool {
        compiler_PersistentMap_7e2e3::<Variable, *mut Node>::op_ne(&raw const (*this).map_, &raw const (*other).map_)
    }
}

impl VariableTracker {
    #[inline]
    pub unsafe fn NewVariable(this: *mut Self) -> Variable {
        let v_1 = (*this).next_variable_;
        (*this).next_variable_ = v_1.wrapping_add(1);
        Variable::new_i32(v_1)
    }

    #[inline]
    pub unsafe fn Get(this: *mut Self, var: Variable, effect: *mut Node) -> *mut Node {
        VariableTracker_State::Get(
            SparseSidetable::<VariableTracker_State>::compiler_Get_Node_ptr_const_241a2(
                &raw const (*this).table_,
                effect,
            ),
            var,
        )
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableTracker_Scope {
    pub base: ReduceScope,
    pub states_: *mut VariableTracker,
    pub current_state_: VariableTracker_State,
}

impl VariableTracker_Scope {
    #[inline]
    pub unsafe fn Get(this: *mut Self, var: Variable) -> Maybe<*mut Node> {
        let node = VariableTracker_State::Get(&raw const (*this).current_state_, var);
        if !node.is_null() && Node::opcode(node) == IrOpcode::kDead {
            // TODO(turbofan): We use {Dead} as a sentinel for uninitialized memory.
            // Reading uninitialized memory can only happen in unreachable code. In
            // this case, we have to mark the object as escaping to avoid dead nodes
            // in the graph. This is a workaround that should be removed once we can
            // handle dead nodes everywhere.
            return v8_Nothing_135_729ab::<Node>();
        }
        v8_Just_T_140_d378b::<*mut Node>(node)
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, var: Variable, node: *mut Node) {
        VariableTracker_State::Set(&raw mut (*this).current_state_, var, node);
    }
}

/// Encapsulates the current state of the escape analysis reducer to preserve
/// invariants regarding changes and re-visitation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisTracker {
    pub virtual_objects_: SparseSidetable<*mut VirtualObject>,
    pub replacements_: Sidetable_Node_ptr,
    pub framestate_might_lazy_deopt_: ZoneUnorderedMap_Node_ptr_bool,
    pub variable_states_: VariableTracker,
    pub next_object_id_: u32,
    pub number_of_tracked_bytes_: i32,
    pub jsgraph_: *mut JSGraph,
    pub zone_: *mut Zone,
}

impl EscapeAnalysisTracker {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, jsgraph: *mut JSGraph, reducer: *mut EffectGraphReducer, zone: *mut Zone) {
        SparseSidetable::<*mut VirtualObject>::ctor(
            &raw mut (*this).virtual_objects_,
            zone,
            std::ptr::null_mut::<VirtualObject>(),
        );
        (*this).replacements_ = Sidetable_Node_ptr::new(zone);
        ZoneUnorderedMap_Node_ptr_bool::ctor_Zone_ptr(&raw mut (*this).framestate_might_lazy_deopt_, zone, 0);
        VariableTracker::ctor(&raw mut (*this).variable_states_, jsgraph, reducer, zone);
        (*this).next_object_id_ = 0;
        (*this).number_of_tracked_bytes_ = 0;
        (*this).jsgraph_ = jsgraph;
        (*this).zone_ = zone;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisTracker_Scope {
    pub base: VariableTracker_Scope,
    pub tracker_: *mut EscapeAnalysisTracker,
    pub reducer_: *mut EffectGraphReducer,
    pub vobject_: *mut VirtualObject,
    pub replacement_: *mut Node,
}

impl rt::Destroy for EscapeAnalysisTracker_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapeAnalysisTracker_Scope) { EscapeAnalysisTracker_Scope::dtor(this) }
}

impl EscapeAnalysisTracker_Scope {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        reducer: *mut EffectGraphReducer,
        tracker: *mut EscapeAnalysisTracker,
        node: *mut Node,
        reduction: *mut EffectGraphReducer_Reduction,
    ) {
        VariableTracker_Scope::ctor(
            this as *mut VariableTracker_Scope,
            &raw mut (*tracker).variable_states_,
            node,
            reduction,
        );
        (*this).tracker_ = tracker;
        (*this).reducer_ = reducer;
        (*this).vobject_ = std::ptr::null_mut::<VirtualObject>();
        (*this).replacement_ = std::ptr::null_mut::<Node>();
    }

    #[inline]
    pub unsafe fn GetVirtualObject(this: *mut Self, node: *mut Node) -> *const VirtualObject {
        let vobject = *SparseSidetable::<*mut VirtualObject>::compiler_Get_Node_ptr_const_f2639(
            &raw const (*(*this).tracker_).virtual_objects_,
            node,
        );
        if !vobject.is_null() {
            Dependable::AddDependency(vobject as *mut Dependable, (*this).base.base.current_node());
        }
        vobject
    }

    /// Create or retrieve a virtual object for the current node.
    #[inline]
    pub unsafe fn InitVirtualObject(this: *mut Self, size: i32) -> *const VirtualObject {
        let mut vobject = *SparseSidetable::<*mut VirtualObject>::compiler_Get_Node_ptr_const_f2639(
            &raw const (*(*this).tracker_).virtual_objects_,
            (*this).base.base.current_node(),
        );
        if !vobject.is_null() {
            rt::check!(VirtualObject::size(vobject) == size, V8_Fatal, c"vobject->size() == size");
        } else {
            vobject = EscapeAnalysisTracker::NewVirtualObject((*this).tracker_, size);
        }
        if !vobject.is_null() {
            Dependable::AddDependency(vobject as *mut Dependable, (*this).base.base.current_node());
        }
        (*this).vobject_ = vobject;
        vobject
    }

    #[inline]
    pub unsafe fn SetVirtualObject(this: *mut Self, object: *mut Node) {
        (*this).vobject_ = *SparseSidetable::<*mut VirtualObject>::compiler_Get_Node_ptr_const_f2639(
            &raw const (*(*this).tracker_).virtual_objects_,
            object,
        );
    }

    #[inline]
    pub unsafe fn SetEscaped(this: *mut Self, node: *mut Node) {
        let object = *SparseSidetable::<*mut VirtualObject>::compiler_Get_Node_ptr_const_f2639(
            &raw const (*(*this).tracker_).virtual_objects_,
            node,
        );
        if !object.is_null() {
            if VirtualObject::HasEscaped(object) {
                return;
            }
            VirtualObject::SetEscaped(object);
            Dependable::RevisitDependants(object as *mut Dependable, (*this).reducer_);
        }
    }

    /// The inputs of the current node have to be accessed through the scope to
    /// ensure that they respect the node replacements.
    #[inline]
    pub unsafe fn ValueInput(this: *mut Self, i: i32) -> *mut Node {
        EscapeAnalysisTracker::ResolveReplacement(
            (*this).tracker_,
            NodeProperties::GetValueInput((*this).base.base.current_node(), i),
        )
    }

    #[inline]
    pub unsafe fn ContextInput(this: *mut Self) -> *mut Node {
        EscapeAnalysisTracker::ResolveReplacement(
            (*this).tracker_,
            NodeProperties::GetContextInput((*this).base.base.current_node()),
        )
    }

    /// Accessing the current node is fine for `FrameState nodes.
    #[inline]
    pub unsafe fn CurrentNode(this: *mut Self) -> *mut Node { (*this).base.base.current_node() }

    #[inline]
    pub unsafe fn SetReplacement(this: *mut Self, replacement: *mut Node) {
        (*this).replacement_ = replacement;
        (*this).vobject_ = if !replacement.is_null() {
            *SparseSidetable::<*mut VirtualObject>::compiler_Get_Node_ptr_const_f2639(
                &raw const (*(*this).tracker_).virtual_objects_,
                replacement,
            )
        } else {
            std::ptr::null_mut::<VirtualObject>()
        };
        if !replacement.is_null() {}
    }

    #[inline]
    pub unsafe fn MarkForDeletion(this: *mut Self) {
        Self::SetReplacement(this, MachineGraph::Dead((*(*this).tracker_).jsgraph_ as *mut MachineGraph));
    }

    #[inline]
    pub unsafe fn FrameStateMightLazyDeopt(this: *mut Self, framestate: *mut Node) -> bool {
        let it = unordered_map_Node_ptr_bool_2f43::__Cr_find_T_88feb(
            &raw mut (*(*this).tracker_).framestate_might_lazy_deopt_.base,
            &raw const framestate,
        );
        if !__Cr_op_eq_T_T_95895::<*mut Node, bool>(
            it,
            unordered_map_Node_ptr_bool_2f43::end(&raw mut (*(*this).tracker_).framestate_might_lazy_deopt_.base),
        ) {
            return (*it.op_arrow()).second;
        }
        let range_1 = Node::uses(framestate);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            match Node::opcode(use_) {
                IrOpcode::kCheckpoint
                | IrOpcode::kDeoptimize
                | IrOpcode::kDeoptimizeIf
                | IrOpcode::kDeoptimizeUnless => {
                    // These nodes only cause eager deopts.
                }
                _ => 'switch: {
                    if Node::opcode(use_) == IrOpcode::kFrameState && !Self::FrameStateMightLazyDeopt(this, use_) {
                        break 'switch;
                    }
                    *unordered_map_Node_ptr_bool_2f43::__Cr_op_index_Node_ptr_ref_621c8(
                        &raw mut (*(*this).tracker_).framestate_might_lazy_deopt_.base,
                        &raw const framestate,
                    ) = true;
                    return true;
                }
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        *unordered_map_Node_ptr_bool_2f43::__Cr_op_index_Node_ptr_ref_621c8(
            &raw mut (*(*this).tracker_).framestate_might_lazy_deopt_.base,
            &raw const framestate,
        ) = false;
        false
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).replacement_
            != *Sidetable_Node_ptr::op_index(
                &raw mut (*(*this).tracker_).replacements_,
                (*this).base.base.current_node(),
            )
            || (*this).vobject_
                != *SparseSidetable::<*mut VirtualObject>::compiler_Get_Node_ptr_const_f2639(
                    &raw const (*(*this).tracker_).virtual_objects_,
                    (*this).base.base.current_node(),
                )
        {
            EffectGraphReducer_Reduction::set_value_changed(ReduceScope::reduction(this as *mut ReduceScope));
        }
        *Sidetable_Node_ptr::op_index(&raw mut (*(*this).tracker_).replacements_, (*this).base.base.current_node()) =
            (*this).replacement_;
        SparseSidetable::<*mut VirtualObject>::Set_VirtualObject_ptr(
            &raw mut (*(*this).tracker_).virtual_objects_,
            (*this).base.base.current_node(),
            (*this).vobject_,
        );
        VariableTracker_Scope::dtor(this as *mut VariableTracker_Scope);
    }
}

impl EscapeAnalysisTracker {
    #[inline]
    pub unsafe fn GetReplacementOf(this: *mut Self, node: *mut Node) -> *mut Node {
        *Sidetable_Node_ptr::op_index(&raw mut (*this).replacements_, node)
    }

    #[inline]
    pub unsafe fn ResolveReplacement(this: *mut Self, node: *mut Node) -> *mut Node {
        let replacement = Self::GetReplacementOf(this, node);
        if !replacement.is_null() {
            return replacement;
        }
        node
    }

    pub const kTrackingBudget: i32 = 1300;

    #[inline]
    pub unsafe fn NewVirtualObject(this: *mut Self, size: i32) -> *mut VirtualObject {
        if (*this).number_of_tracked_bytes_.wrapping_add(size) >= Self::kTrackingBudget {
            if (*v8_flags.p()).trace_turbo_bailouts.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    cout.p(),
                    c"Bailing out in Escape Analysis because of kTrackingBudget\n".as_ptr(),
                );
            }
            return std::ptr::null_mut::<VirtualObject>();
        }
        (*this).number_of_tracked_bytes_ = (*this).number_of_tracked_bytes_.wrapping_add(size);
        Zone::New_VirtualObject(
            (*this).zone_,
            &raw mut (*this).variable_states_,
            {
                let v_1 = (*this).next_object_id_;
                (*this).next_object_id_ = v_1.wrapping_add(1);
                v_1
            },
            size,
        )
    }
}

impl EffectGraphReducer {
    pub unsafe fn ctor(
        this: *mut Self,
        graph: *mut TFGraph,
        reduce: *mut __Cr_function_fn_d6905,
        tick_counter: *mut TickCounter,
        zone: *mut Zone,
    ) {
        (*this).kNumStates = (effect_graph_reducer_state::kVisited as i32 + 1) as u8;
        (*this).graph_ = graph;
        NodeMarker::<u8>::ctor(&raw mut (*this).state_, graph, (*this).kNumStates as u32);
        (*this).revisit_ = ZoneStack::<*mut Node>::new(zone);
        (*this).stack_ = ZoneStack::<EffectGraphReducer_NodeState>::new(zone);
        (*this).reduce_ = __Cr_function_fn_d6905::__Cr_new_function_fn_ref_cfb01(reduce);
        (*this).tick_counter_ = tick_counter;
    }

    pub unsafe fn ReduceFrom(this: *mut Self, node: *mut Node) {
        // Perform DFS and eagerly trigger revisitation as soon as possible.
        // A stack element {node, i} indicates that input i of node should be visited
        // next.
        __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2::__Cr_push_T_fe67f::<32>(
            &raw mut (*this).stack_.base,
            &mut EffectGraphReducer_NodeState { node, input_index: 0 },
        );
        while !__Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2::__Cr_empty_const_c3bf3(&raw const (*this).stack_.base) {
            TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
            let current =
                (*__Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2::__Cr_top_ce181::<32>(&raw mut (*this).stack_.base))
                    .node;
            let input_index = &raw mut (*__Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2::__Cr_top_ce181::<32>(
                &raw mut (*this).stack_.base,
            ))
            .input_index;
            if *input_index < Node::InputCount(current) {
                let input = Node::InputAt(current, *input_index);
                *input_index = (*input_index).wrapping_add(1);
                match NodeMarker::<u8>::compiler_Get_Node_ptr_55569(&raw mut (*this).state_, input) {
                    effect_graph_reducer_state::kVisited => {
                        // The input is already reduced.
                    }
                    effect_graph_reducer_state::kOnStack => {
                        // The input is on the DFS stack right now, so it will be revisited
                        // later anyway.
                    }
                    effect_graph_reducer_state::kUnvisited | effect_graph_reducer_state::kRevisit => {
                        NodeMarker::<u8>::Set_State(
                            &raw mut (*this).state_,
                            input,
                            effect_graph_reducer_state::kOnStack,
                        );
                        __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2::__Cr_push_T_fe67f::<32>(
                            &raw mut (*this).stack_.base,
                            &mut EffectGraphReducer_NodeState { node: input, input_index: 0 },
                        );
                    }
                    _ => {}
                }
            } else {
                __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2::__Cr_pop_ab3a7::<32>(&raw mut (*this).stack_.base);
                let mut reduction = EffectGraphReducer_Reduction::new();
                __Cr_function_fn_d6905::__Cr_call_T_T_const_0e045(
                    &raw const (*this).reduce_,
                    current,
                    &raw mut reduction,
                );
                let range_1 = Node::use_edges(current);
                let mut begin_1 = range_1.begin();
                let end_1 = range_1.end();
                while begin_1.op_ne(end_1) {
                    let edge = begin_1.op_deref();
                    // Mark uses for revisitation.
                    let use_ = edge.from();
                    if NodeProperties::IsEffectEdge(edge) {
                        if reduction.effect_changed() {
                            Self::Revisit(this, use_);
                        }
                    } else if reduction.value_changed() {
                        Self::Revisit(this, use_);
                    }
                    Node_UseEdges_iterator::op_inc(&raw mut begin_1);
                }
                NodeMarker::<u8>::Set_State(&raw mut (*this).state_, current, effect_graph_reducer_state::kVisited);
                // Process the revisitation buffer immediately. This improves performance
                // of escape analysis. Using a stack for {revisit_} reverses the order in
                // which the revisitation happens. This also seems to improve performance.
                while !stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_c3bf3(&raw const (*this).revisit_.base) {
                    let revisit =
                        *stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_top_ce181::<64>(&raw mut (*this).revisit_.base);
                    if NodeMarker::<u8>::compiler_Get_Node_ptr_55569(&raw mut (*this).state_, revisit)
                        == effect_graph_reducer_state::kRevisit
                    {
                        NodeMarker::<u8>::Set_State(
                            &raw mut (*this).state_,
                            revisit,
                            effect_graph_reducer_state::kOnStack,
                        );
                        __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2::__Cr_push_T_fe67f::<32>(
                            &raw mut (*this).stack_.base,
                            &mut EffectGraphReducer_NodeState { node: revisit, input_index: 0 },
                        );
                    }
                    stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_ab3a7::<64>(&raw mut (*this).revisit_.base);
                }
            }
        }
    }

    /// Mark node for revisitation.
    pub unsafe fn Revisit(this: *mut Self, node: *mut Node) {
        if NodeMarker::<u8>::compiler_Get_Node_ptr_55569(&raw mut (*this).state_, node)
            == effect_graph_reducer_state::kVisited
        {
            NodeMarker::<u8>::Set_State(&raw mut (*this).state_, node, effect_graph_reducer_state::kRevisit);
            stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_a5aa7::<64>(&raw mut (*this).revisit_.base, &raw const node);
        }
    }
}

impl VariableTracker {
    pub unsafe fn ctor(this: *mut Self, graph: *mut JSGraph, reducer: *mut EffectGraphReducer, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).graph_ = graph;
        SparseSidetable::<VariableTracker_State>::ctor(&raw mut (*this).table_, zone, VariableTracker_State::new(zone));
        (*this).buffer_ = ZoneVector::<*mut Node>::new(zone);
        (*this).reducer_ = reducer;
        (*this).next_variable_ = 0;
        (*this).tick_counter_ = EffectGraphReducer::tick_counter(reducer);
    }
}

impl VariableTracker_Scope {
    pub unsafe fn ctor(
        this: *mut Self,
        states: *mut VariableTracker,
        node: *mut Node,
        reduction: *mut EffectGraphReducer_Reduction,
    ) {
        *(this as *mut ReduceScope) = ReduceScope::new(node, reduction);
        (*this).states_ = states;
        (*this).current_state_ = VariableTracker_State::new((*states).zone_);
        match Node::opcode(node) {
            IrOpcode::kEffectPhi => {
                (*this).current_state_ = VariableTracker::MergeInputs((*this).states_, node);
            }
            _ => {
                let effect_inputs = Operator::EffectInputCount(Node::op(node));
                if effect_inputs == 1 {
                    (*this).current_state_ =
                        *SparseSidetable::<VariableTracker_State>::compiler_Get_Node_ptr_const_241a2(
                            &raw const (*(*this).states_).table_,
                            NodeProperties::GetEffectInput(node, 0),
                        );
                }
            }
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*ReduceScope::reduction(this as *mut ReduceScope)).effect_changed()
            && VariableTracker_State::op_ne(
                SparseSidetable::<VariableTracker_State>::compiler_Get_Node_ptr_const_241a2(
                    &raw const (*(*this).states_).table_,
                    (*this).base.current_node(),
                ),
                &raw const (*this).current_state_,
            )
        {
            EffectGraphReducer_Reduction::set_effect_changed(ReduceScope::reduction(this as *mut ReduceScope));
        }
        SparseSidetable::<VariableTracker_State>::Set(
            &raw mut (*(*this).states_).table_,
            (*this).base.current_node(),
            (*this).current_state_,
        );
    }
}

impl VariableTracker {
    pub unsafe fn MergeInputs(this: *mut Self, effect_phi: *mut Node) -> VariableTracker_State {
        // A variable that is mapped to [nullptr] was not assigned a value on every
        // execution path to the current effect phi. Relying on the invariant that
        // every variable is initialized (at least with a sentinel like the Dead
        // node), this means that the variable initialization does not dominate the
        // current point. So for loop effect phis, we can keep nullptr for a variable
        // as long as the first input of the loop has nullptr for this variable. For
        // non-loop effect phis, we can even keep it nullptr as long as any input has
        // nullptr.
        let arity = Operator::EffectInputCount(Node::op(effect_phi));
        let control = NodeProperties::GetControlInput(effect_phi, 0);
        let is_loop = Node::opcode(control) == IrOpcode::kLoop;
        ZoneVector::<*mut Node>::internal_reserve_usize_5e1d3(&raw mut (*this).buffer_, arity.wrapping_add(1) as usize);
        let first_input = *SparseSidetable::<VariableTracker_State>::compiler_Get_Node_ptr_const_241a2(
            &raw const (*this).table_,
            NodeProperties::GetEffectInput(effect_phi, 0),
        );
        let mut result = first_input;
        let mut begin_1 = VariableTracker_State::begin(&raw const first_input);
        let end_1 = VariableTracker_State::end(&raw const first_input);
        while PersistentMap_Variable_Node_ptr_iterator::compiler_op_ne_iterator_ref_const_813d4(
            &raw const begin_1,
            &raw const end_1,
        ) {
            let var_value = PersistentMap_Variable_Node_ptr_iterator::compiler_op_deref_const_b4d11(&raw const begin_1);
            TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
            let value = var_value.second;
            if !value.is_null() {
                let var = var_value.first;
                ZoneVector::<*mut Node>::internal_clear_b4641(&raw mut (*this).buffer_);
                ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).buffer_, &raw const value);
                let mut identical_inputs = true;
                let mut num_defined_inputs: i32 = 1;
                for i in 1..arity {
                    let next_value = VariableTracker_State::Get(
                        SparseSidetable::<VariableTracker_State>::compiler_Get_Node_ptr_const_241a2(
                            &raw const (*this).table_,
                            NodeProperties::GetEffectInput(effect_phi, i),
                        ),
                        var,
                    );
                    if next_value != value {
                        identical_inputs = false;
                    }
                    if !next_value.is_null() {
                        num_defined_inputs = num_defined_inputs.wrapping_add(1);
                    }
                    ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                        &raw mut (*this).buffer_,
                        &raw const next_value,
                    );
                }
                let old_value = VariableTracker_State::Get(
                    SparseSidetable::<VariableTracker_State>::compiler_Get_Node_ptr_const_241a2(
                        &raw const (*this).table_,
                        effect_phi,
                    ),
                    var,
                );
                if !old_value.is_null() {}
                // Reuse a previously created phi node if possible.
                if !old_value.is_null()
                    && Node::opcode(old_value) == IrOpcode::kPhi
                    && NodeProperties::GetControlInput(old_value, 0) == control
                {
                    // Since a phi node can never dominate its control node,
                    // [old_value] cannot originate from the inputs. Thus [old_value]
                    // must have been created by a previous reduction of this [effect_phi].
                    for i in 0..arity {
                        let old_input = NodeProperties::GetValueInput(old_value, i);
                        let new_input: *mut Node =
                            if !(*ZoneVector::<*mut Node>::op_index(&raw mut (*this).buffer_, i as usize)).is_null() {
                                *ZoneVector::<*mut Node>::op_index(&raw mut (*this).buffer_, i as usize)
                            } else {
                                MachineGraph::Dead((*this).graph_ as *mut MachineGraph)
                            };
                        if old_input != new_input {
                            NodeProperties::ReplaceValueInput(old_value, new_input, i);
                            EffectGraphReducer::Revisit((*this).reducer_, old_value);
                        }
                    }
                    VariableTracker_State::Set(&raw mut result, var, old_value);
                } else if num_defined_inputs == 1 && is_loop {
                    // For loop effect phis, the variable initialization dominates iff it
                    // dominates the first input.
                    VariableTracker_State::Set(&raw mut result, var, value);
                } else if num_defined_inputs < arity {
                    // If the variable is undefined on some input of this non-loop effect
                    // phi, then its initialization does not dominate this point.
                    VariableTracker_State::Set(&raw mut result, var, std::ptr::null_mut::<Node>());
                } else {
                    // We only create a phi if the values are different.
                    if identical_inputs {
                        VariableTracker_State::Set(&raw mut result, var, value);
                    } else {
                        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                            &raw mut (*this).buffer_,
                            &raw const control,
                        );
                        let phi = TFGraph::NewNode_i32(
                            MachineGraph::graph((*this).graph_ as *const MachineGraph),
                            CommonOperatorBuilder::Phi(
                                MachineGraph::common((*this).graph_ as *const MachineGraph),
                                machine_representation::kTagged,
                                arity,
                            ),
                            arity.wrapping_add(1),
                            ZoneVector::<*mut Node>::front(&raw mut (*this).buffer_),
                            false,
                        );
                        // TODO(turbofan): Computing precise types here is tricky, because
                        // of the necessary revisitations. If we really need this, we should
                        // probably do it afterwards.
                        NodeProperties::SetType(phi, Type::Any());
                        EffectGraphReducer::AddRoot((*this).reducer_, phi);
                        VariableTracker_State::Set(&raw mut result, var, phi);
                    }
                }
            }
            PersistentMap_Variable_Node_ptr_iterator::compiler_op_inc_68d25(&raw mut begin_1);
        }
        result
    }
}

pub unsafe fn OffsetOfFieldAccess(op: *const Operator) -> i32 {
    let access = *FieldAccessOf(op);
    access.offset
}

pub unsafe fn OffsetOfElementAt(access: *const ElementAccess, index: i32) -> Maybe<i32> {
    let representation = (*access).machine_type.representation();
    // Double elements accesses are not yet supported. See chromium:1237821.
    if representation == machine_representation::kFloat64 {
        return v8_Nothing_135_38e2d();
    }
    let byte_index =
        op_shl_CheckedNumeric_i32_i32(CheckedNumeric::<i32>::new_i32(index), ElementSizeLog2Of(representation));
    let offset = op_add_CheckedNumeric_i32_i32(byte_index, (*access).header_size);
    let mut result: i32 = 0;
    if !offset.AssignIfValid_i32(&raw mut result) {
        return v8_Nothing_135_38e2d();
    }
    v8_Just_T_140_d378b::<i32>(result)
}

pub unsafe fn OffsetOfElementsAccess(op: *const Operator, index_node: *mut Node) -> Maybe<i32> {
    let index_type = NodeProperties::GetType(index_node);
    if !Type::Is(&raw const index_type, Type::OrderedNumber()) {
        return v8_Nothing_135_38e2d();
    }
    let max = Type::Max(&raw const index_type);
    let min = Type::Min(&raw const index_type);
    if min < 0.0 || min != max || !IsValueInRangeForNumericType_i32_f64(min) {
        return v8_Nothing_135_38e2d();
    }
    let index: i32 = rt::f64_to_i32(min);
    if index as f64 != min {
        return v8_Nothing_135_38e2d();
    }
    OffsetOfElementAt(ElementAccessOf(op), index)
}

pub unsafe fn LowerCompareMapsWithoutLoad(
    checked_map: *mut Node,
    checked_against: *const ZoneCompactSet<MapRef>,
    jsgraph: *mut JSGraph,
) -> *mut Node {
    let true_node = JSGraph::TrueConstant(jsgraph).to_Node_ptr();
    let false_node = JSGraph::FalseConstant(jsgraph).to_Node_ptr();
    let mut replacement = false_node;
    let mut begin_1 = ZoneCompactSet::<MapRef>::begin(checked_against);
    let end_1 = ZoneCompactSet::<MapRef>::end(checked_against);
    while begin_1.op_ne(end_1) {
        let map = begin_1.op_deref();
        // We are using HeapConstantMaybeHole here instead of HeapConstantNoHole
        // as we cannot do the CHECK(object is hole) here as the compile thread is
        // parked during EscapeAnalysis for performance reasons, see pipeline.cc.
        // TODO(cffsmith): do manual checking against hole values here.
        let map_node = JSGraph::HeapConstantMaybeHole(
            jsgraph,
            Handle::<HeapObject>::new_T_172::<Map>(MapRef::object(&raw const map)),
        );
        // We cannot create a HeapConstant type here as we are off-thread.
        NodeProperties::SetType(map_node, Type::Internal());
        let comparison = TFGraph::NewNode_Node_ptr_Node_ptr(
            MachineGraph::graph(jsgraph as *const MachineGraph),
            SimplifiedOperatorBuilder::ReferenceEqual(JSGraph::simplified(jsgraph)),
            checked_map,
            map_node,
        );
        NodeProperties::SetType(comparison, Type::Boolean());
        if replacement == false_node {
            replacement = comparison;
        } else {
            replacement = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                MachineGraph::graph(jsgraph as *const MachineGraph),
                CommonOperatorBuilder::Select(
                    MachineGraph::common(jsgraph as *const MachineGraph),
                    machine_representation::kTaggedPointer,
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                comparison,
                true_node,
                replacement,
            );
            NodeProperties::SetType(replacement, Type::Boolean());
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
    }
    replacement
}

pub unsafe fn CheckMapsHelper(
    current: *mut EscapeAnalysisTracker_Scope,
    checked: *mut Node,
    target: ZoneCompactSet<MapRef>,
) -> bool {
    let vobject = EscapeAnalysisTracker_Scope::GetVirtualObject(current, checked);
    let mut map_field = Variable::new();
    let mut map = std::ptr::null_mut::<Node>();
    if !vobject.is_null()
        && !VirtualObject::HasEscaped(vobject)
        && Maybe::<Variable>::v8_To_T_const_78c1d(
            &VirtualObject::FieldAt(vobject, offset_of!(HeapObject, map_) as i32),
            &raw mut map_field,
        )
        && Maybe::<*mut Node>::v8_To_T_const_78c1d(
            &VariableTracker_Scope::Get(current as *mut VariableTracker_Scope, map_field),
            &raw mut map,
        )
    {
        if !map.is_null() {
            let map_type = NodeProperties::GetType(map);
            if map_type.IsHeapConstant()
                && ZoneCompactSet::<MapRef>::contains_MapRef(
                    &raw const target,
                    ObjectRef::AsMap(&HeapConstantType::Ref(Type::AsHeapConstant(&raw const map_type)).base),
                )
            {
                EscapeAnalysisTracker_Scope::MarkForDeletion(current);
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

pub unsafe fn ReduceNode(op: *const Operator, current: *mut EscapeAnalysisTracker_Scope, jsgraph: *mut JSGraph) {
    match Operator::opcode(op) as IrOpcode_Value {
        IrOpcode::kAllocate => 'switch: {
            let size = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(EscapeAnalysisTracker_Scope::ValueInput(
                current, 0,
            ));
            if !ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(&raw const size.base) {
                break 'switch;
            }
            let size_int: i32 =
                rt::f64_to_i32(*ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(&raw const size.base));
            if size_int as f64 != *ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(&raw const size.base) {
                break 'switch;
            }
            let vobject = EscapeAnalysisTracker_Scope::InitVirtualObject(current, size_int);
            if !vobject.is_null() {
                // Initialize with dead nodes as a sentinel for uninitialized memory.
                for field in rt::values(VirtualObject::begin(vobject), VirtualObject::end(vobject)) {
                    VariableTracker_Scope::Set(
                        current as *mut VariableTracker_Scope,
                        field,
                        MachineGraph::Dead(jsgraph as *mut MachineGraph),
                    );
                }
            }
        }
        IrOpcode::kFinishRegion => {
            EscapeAnalysisTracker_Scope::SetVirtualObject(current, EscapeAnalysisTracker_Scope::ValueInput(current, 0));
        }
        IrOpcode::kStoreField => 'switch: {
            let object = EscapeAnalysisTracker_Scope::ValueInput(current, 0);
            let mut value = EscapeAnalysisTracker_Scope::ValueInput(current, 1);
            let vobject = EscapeAnalysisTracker_Scope::GetVirtualObject(current, object);
            let mut var = Variable::new();
            if Node::opcode(value) == IrOpcode::kTrustedHeapConstant {
                // TODO(dmercadier): enable escaping objects containing
                // TrustedHeapConstants. This is currently disabled because it leads to
                // bugs when Trusted HeapConstant and regular HeapConstant flow into the
                // same Phi, which can then be marked as Compressed, messing up the
                // tagging of the Trusted HeapConstant.
                EscapeAnalysisTracker_Scope::SetEscaped(current, object);
                EscapeAnalysisTracker_Scope::SetEscaped(current, value);
                break 'switch;
            }
            // BoundedSize fields cannot currently be materialized by the deoptimizer,
            // so we must not dematerialze them.
            if !vobject.is_null()
                && !VirtualObject::HasEscaped(vobject)
                && Maybe::<Variable>::v8_To_T_const_78c1d(
                    &VirtualObject::FieldAt(vobject, OffsetOfFieldAccess(op)),
                    &raw mut var,
                )
                && !(*FieldAccessOf(op)).is_bounded_size_access
            {
                VariableTracker_Scope::Set(current as *mut VariableTracker_Scope, var, value);
                EscapeAnalysisTracker_Scope::MarkForDeletion(current);
            } else {
                EscapeAnalysisTracker_Scope::SetEscaped(current, object);
                EscapeAnalysisTracker_Scope::SetEscaped(current, value);
            }
        }
        IrOpcode::kStoreElement => {
            let object = EscapeAnalysisTracker_Scope::ValueInput(current, 0);
            let index = EscapeAnalysisTracker_Scope::ValueInput(current, 1);
            let mut value = EscapeAnalysisTracker_Scope::ValueInput(current, 2);
            let vobject = EscapeAnalysisTracker_Scope::GetVirtualObject(current, object);
            let mut offset: i32 = 0;
            let mut var = Variable::new();
            if !vobject.is_null()
                && !VirtualObject::HasEscaped(vobject)
                && Maybe::<i32>::v8_To_T_const_78c1d(&OffsetOfElementsAccess(op, index), &raw mut offset)
                && Maybe::<Variable>::v8_To_T_const_78c1d(&VirtualObject::FieldAt(vobject, offset), &raw mut var)
            {
                VariableTracker_Scope::Set(current as *mut VariableTracker_Scope, var, value);
                EscapeAnalysisTracker_Scope::MarkForDeletion(current);
            } else {
                EscapeAnalysisTracker_Scope::SetEscaped(current, value);
                EscapeAnalysisTracker_Scope::SetEscaped(current, object);
            }
        }
        IrOpcode::kLoadField => {
            let object = EscapeAnalysisTracker_Scope::ValueInput(current, 0);
            let vobject = EscapeAnalysisTracker_Scope::GetVirtualObject(current, object);
            let mut var = Variable::new();
            let mut value = std::ptr::null_mut::<Node>();
            if !vobject.is_null()
                && !VirtualObject::HasEscaped(vobject)
                && Maybe::<Variable>::v8_To_T_const_78c1d(
                    &VirtualObject::FieldAt(vobject, OffsetOfFieldAccess(op)),
                    &raw mut var,
                )
                && Maybe::<*mut Node>::v8_To_T_const_78c1d(
                    &VariableTracker_Scope::Get(current as *mut VariableTracker_Scope, var),
                    &raw mut value,
                )
            {
                EscapeAnalysisTracker_Scope::SetReplacement(current, value);
            } else {
                EscapeAnalysisTracker_Scope::SetEscaped(current, object);
            }
        }
        IrOpcode::kLoadElement => 'switch: {
            let object = EscapeAnalysisTracker_Scope::ValueInput(current, 0);
            let index = EscapeAnalysisTracker_Scope::ValueInput(current, 1);
            let vobject = EscapeAnalysisTracker_Scope::GetVirtualObject(current, object);
            let mut offset: i32 = 0;
            let mut var = Variable::new();
            let mut value = std::ptr::null_mut::<Node>();
            if !vobject.is_null()
                && !VirtualObject::HasEscaped(vobject)
                && Maybe::<i32>::v8_To_T_const_78c1d(&OffsetOfElementsAccess(op, index), &raw mut offset)
                && Maybe::<Variable>::v8_To_T_const_78c1d(&VirtualObject::FieldAt(vobject, offset), &raw mut var)
                && Maybe::<*mut Node>::v8_To_T_const_78c1d(
                    &VariableTracker_Scope::Get(current as *mut VariableTracker_Scope, var),
                    &raw mut value,
                )
            {
                EscapeAnalysisTracker_Scope::SetReplacement(current, value);
                break 'switch;
            } else if !vobject.is_null() && !VirtualObject::HasEscaped(vobject) {
                // Compute the known length (aka the number of elements) of {object}
                // based on the virtual object information.
                let access = ElementAccessOf(op);
                let length = VirtualObject::size(vobject)
                    .wrapping_sub((*access).header_size)
                    .wrapping_shr(ElementSizeLog2Of((*access).machine_type.representation()) as u32);
                let mut var0 = Variable::new();
                let mut var1 = Variable::new();
                let mut value0 = std::ptr::null_mut::<Node>();
                let mut value1 = std::ptr::null_mut::<Node>();
                if length == 1
                    && Maybe::<Variable>::v8_To_T_const_78c1d(
                        &VirtualObject::FieldAt_Maybe_i32(vobject, OffsetOfElementAt(access, 0)),
                        &raw mut var,
                    )
                    && Maybe::<*mut Node>::v8_To_T_const_78c1d(
                        &VariableTracker_Scope::Get(current as *mut VariableTracker_Scope, var),
                        &raw mut value,
                    )
                    && (value.is_null() || Type::Is(&NodeProperties::GetType(value), (*access).type_))
                {
                    // The {object} has no elements, and we know that the LoadElement
                    // {index} must be within bounds, thus it must always yield this
                    // one element of {object}.
                    EscapeAnalysisTracker_Scope::SetReplacement(current, value);
                    break 'switch;
                } else if length == 2
                    && Maybe::<Variable>::v8_To_T_const_78c1d(
                        &VirtualObject::FieldAt_Maybe_i32(vobject, OffsetOfElementAt(access, 0)),
                        &raw mut var0,
                    )
                    && Maybe::<*mut Node>::v8_To_T_const_78c1d(
                        &VariableTracker_Scope::Get(current as *mut VariableTracker_Scope, var0),
                        &raw mut value0,
                    )
                    && (value0.is_null() || Type::Is(&NodeProperties::GetType(value0), (*access).type_))
                    && Maybe::<Variable>::v8_To_T_const_78c1d(
                        &VirtualObject::FieldAt_Maybe_i32(vobject, OffsetOfElementAt(access, 1)),
                        &raw mut var1,
                    )
                    && Maybe::<*mut Node>::v8_To_T_const_78c1d(
                        &VariableTracker_Scope::Get(current as *mut VariableTracker_Scope, var1),
                        &raw mut value1,
                    )
                    && (value1.is_null() || Type::Is(&NodeProperties::GetType(value1), (*access).type_))
                {
                    if !value0.is_null() && !value1.is_null() {
                        // The {object} has exactly two elements, so the LoadElement
                        // must return one of them (i.e. either the element at index
                        // 0 or the one at index 1). So we can turn the LoadElement
                        // into a Select operation instead (still allowing the {object}
                        // to be scalar replaced). We must however mark the elements
                        // of the {object} itself as escaping.
                        let check = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                            MachineGraph::graph(jsgraph as *const MachineGraph),
                            SimplifiedOperatorBuilder::NumberEqual(JSGraph::simplified(jsgraph)),
                            index,
                            JSGraph::ZeroConstant(jsgraph),
                        );
                        NodeProperties::SetType(check, Type::Boolean());
                        let select = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            MachineGraph::graph(jsgraph as *const MachineGraph),
                            CommonOperatorBuilder::Select(
                                MachineGraph::common(jsgraph as *const MachineGraph),
                                (*access).machine_type.representation(),
                                branch_hint::kNone,
                                branch_semantics::kUnspecified,
                            ),
                            check,
                            value0,
                            value1,
                        );
                        NodeProperties::SetType(select, (*access).type_);
                        EscapeAnalysisTracker_Scope::SetReplacement(current, select);
                        EscapeAnalysisTracker_Scope::SetEscaped(current, value0);
                        EscapeAnalysisTracker_Scope::SetEscaped(current, value1);
                        break 'switch;
                    } else {
                        // If the variables have no values, we have
                        // not reached the fixed-point yet.
                        break 'switch;
                    }
                }
            }
            EscapeAnalysisTracker_Scope::SetEscaped(current, object);
        }
        IrOpcode::kTypeGuard => {
            EscapeAnalysisTracker_Scope::SetVirtualObject(current, EscapeAnalysisTracker_Scope::ValueInput(current, 0));
        }
        IrOpcode::kReferenceEqual => 'switch: {
            let left = EscapeAnalysisTracker_Scope::ValueInput(current, 0);
            let right = EscapeAnalysisTracker_Scope::ValueInput(current, 1);
            let left_object = EscapeAnalysisTracker_Scope::GetVirtualObject(current, left);
            let right_object = EscapeAnalysisTracker_Scope::GetVirtualObject(current, right);
            let mut replacement: *mut Node = std::ptr::null_mut::<Node>();
            if !left_object.is_null() && !VirtualObject::HasEscaped(left_object) {
                if !right_object.is_null()
                    && !VirtualObject::HasEscaped(right_object)
                    && VirtualObject::id(left_object) == VirtualObject::id(right_object)
                {
                    replacement = JSGraph::TrueConstant(jsgraph).to_Node_ptr();
                } else {
                    replacement = JSGraph::FalseConstant(jsgraph).to_Node_ptr();
                }
            } else if !right_object.is_null() && !VirtualObject::HasEscaped(right_object) {
                replacement = JSGraph::FalseConstant(jsgraph).to_Node_ptr();
            }
            // TODO(turbofan) This is a workaround for uninhabited types. If we
            // replaced a value of uninhabited type with a constant, we would
            // widen the type of the node. This could produce inconsistent
            // types (which might confuse representation selection). We get
            // around this by refusing to constant-fold and escape-analyze
            // if the type is not inhabited.
            if !replacement.is_null()
                && !NodeProperties::GetType(left).IsNone()
                && !NodeProperties::GetType(right).IsNone()
            {
                EscapeAnalysisTracker_Scope::SetReplacement(current, replacement);
                break 'switch;
            }
            EscapeAnalysisTracker_Scope::SetEscaped(current, left);
            EscapeAnalysisTracker_Scope::SetEscaped(current, right);
        }
        IrOpcode::kCheckMaps => 'switch: {
            let params = *CheckMapsParametersOf(op);
            let checked = EscapeAnalysisTracker_Scope::ValueInput(current, 0);
            if CheckMapsHelper(current, checked, *CheckMapsParameters::maps(&raw const params)) {
                break 'switch;
            }
            EscapeAnalysisTracker_Scope::SetEscaped(current, checked);
        }
        IrOpcode::kTransitionElementsKindOrCheckMap => 'switch: {
            let params = *ElementsTransitionWithMultipleSourcesOf(op);
            let checked = EscapeAnalysisTracker_Scope::ValueInput(current, 0);
            if CheckMapsHelper(
                current,
                checked,
                ZoneCompactSet::<MapRef>::new_MapRef(ElementsTransitionWithMultipleSources::target(&raw const params)),
            ) {
                break 'switch;
            }
            EscapeAnalysisTracker_Scope::SetEscaped(current, checked);
        }
        IrOpcode::kCompareMaps => 'switch: {
            let object = EscapeAnalysisTracker_Scope::ValueInput(current, 0);
            let vobject = EscapeAnalysisTracker_Scope::GetVirtualObject(current, object);
            let mut map_field = Variable::new();
            let mut object_map = std::ptr::null_mut::<Node>();
            if !vobject.is_null()
                && !VirtualObject::HasEscaped(vobject)
                && Maybe::<Variable>::v8_To_T_const_78c1d(
                    &VirtualObject::FieldAt(vobject, offset_of!(HeapObject, map_) as i32),
                    &raw mut map_field,
                )
                && Maybe::<*mut Node>::v8_To_T_const_78c1d(
                    &VariableTracker_Scope::Get(current as *mut VariableTracker_Scope, map_field),
                    &raw mut object_map,
                )
            {
                if !object_map.is_null() {
                    EscapeAnalysisTracker_Scope::SetReplacement(
                        current,
                        LowerCompareMapsWithoutLoad(object_map, CompareMapsParametersOf(op), jsgraph),
                    );
                    break 'switch;
                } else {
                    // If the variable has no value, we have not reached the fixed-point
                    // yet.
                    break 'switch;
                }
            }
            EscapeAnalysisTracker_Scope::SetEscaped(current, object);
        }
        IrOpcode::kCheckHeapObject => {
            let checked = EscapeAnalysisTracker_Scope::ValueInput(current, 0);
            match Node::opcode(checked) {
                IrOpcode::kAllocate | IrOpcode::kFinishRegion | IrOpcode::kHeapConstant => {
                    EscapeAnalysisTracker_Scope::SetReplacement(current, checked);
                }
                _ => {
                    EscapeAnalysisTracker_Scope::SetEscaped(current, checked);
                }
            }
        }
        IrOpcode::kMapGuard => {
            let object = EscapeAnalysisTracker_Scope::ValueInput(current, 0);
            let vobject = EscapeAnalysisTracker_Scope::GetVirtualObject(current, object);
            if !vobject.is_null() && !VirtualObject::HasEscaped(vobject) {
                EscapeAnalysisTracker_Scope::MarkForDeletion(current);
            }
        }
        IrOpcode::kStateValues => {
            // We visit StateValue nodes through their correpsonding FrameState node,
            // so we need to make sure we revisit the FrameState.
            ReduceScope::SetValueChanged(current as *mut ReduceScope);
        }
        IrOpcode::kFrameState => 'switch: {
            // We mark the receiver and closure as escaping due to the non-standard
            // `.getThis` API.
            let frame_state = FrameState::new(EscapeAnalysisTracker_Scope::CurrentNode(current));
            let type_ = FrameStateInfo::type_(frame_state.frame_state_info());
            // This needs to be kept in sync with the frame types supported in
            // `OptimizedJSFrame::Summarize`.
            if type_ != frame_state_type::kUnoptimizedFunction
                && type_ != frame_state_type::kJavaScriptBuiltinContinuation
                && type_ != frame_state_type::kJavaScriptBuiltinContinuationWithCatch
            {
                break 'switch;
            }
            if !EscapeAnalysisTracker_Scope::FrameStateMightLazyDeopt(
                current,
                EscapeAnalysisTracker_Scope::CurrentNode(current),
            ) {
                // Only lazy deopt frame states are used to generate stack traces.
                break 'switch;
            }
            let mut it = StateValuesAccess::new(frame_state.parameters()).begin();
            if !StateValuesAccess_iterator::done(&raw const it) {
                let receiver = StateValuesAccess_iterator::node(&raw mut it);
                if !receiver.is_null() {
                    EscapeAnalysisTracker_Scope::SetEscaped(current, receiver);
                }
                EscapeAnalysisTracker_Scope::SetEscaped(current, frame_state.function());
            }
        }
        _ => {
            // For unknown nodes, treat all value inputs as escaping.
            let value_input_count = Operator::ValueInputCount(op);
            for i in 0..value_input_count {
                let input = EscapeAnalysisTracker_Scope::ValueInput(current, i);
                EscapeAnalysisTracker_Scope::SetEscaped(current, input);
            }
            if OperatorProperties::HasContextInput(op) {
                EscapeAnalysisTracker_Scope::SetEscaped(current, EscapeAnalysisTracker_Scope::ContextInput(current));
            }
        }
    }
}

impl EscapeAnalysis {
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node, reduction: *mut EffectGraphReducer_Reduction) {
        let op = Node::op(node);
        rt::local!(current, EscapeAnalysisTracker_Scope);
        EscapeAnalysisTracker_Scope::ctor(current, this as *mut EffectGraphReducer, (*this).tracker_, node, reduction);
        let _current = rt::guard(current);
        ReduceNode(op, current, Self::jsgraph(this));
    }

    pub unsafe fn ctor(this: *mut Self, jsgraph: *mut JSGraph, tick_counter: *mut TickCounter, zone: *mut Zone) {
        {
            rt::temp!(t_1, __Cr_function_fn_d6905);
            EffectGraphReducer::ctor(
                this as *mut EffectGraphReducer,
                MachineGraph::graph(jsgraph as *const MachineGraph),
                {
                    __Cr_function_fn_d6905::__Cr_ctor_Lambda_void_Lambda_647_07eba(
                        t_1.p(),
                        EscapeAnalysis_ctor_Lambda { this_: this },
                    );
                    t_1.live()
                },
                tick_counter,
                zone,
            );
        }
        (*this).tracker_ = Zone::New_EscapeAnalysisTracker(zone, jsgraph, this as *mut EffectGraphReducer, zone);
        (*this).jsgraph_ = jsgraph;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysis_ctor_Lambda {
    pub this_: *mut EscapeAnalysis,
}

impl EscapeAnalysis_ctor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node, reduction: *mut EffectGraphReducer_Reduction) {
        EscapeAnalysis::Reduce((*this).this_, node, reduction);
    }
}

impl EscapeAnalysisResult {
    pub unsafe fn GetReplacementOf(this: *mut Self, node: *mut Node) -> *mut Node {
        let replacement = EscapeAnalysisTracker::GetReplacementOf((*this).tracker_, node);
        // Replacements cannot have replacements. This is important to ensure
        // re-visitation: If a replacement is replaced, then all nodes accessing
        // the replacement have to be updated.
        if !replacement.is_null() {}
        replacement
    }

    pub unsafe fn GetVirtualObjectField(
        this: *mut Self,
        vobject: *const VirtualObject,
        field: i32,
        effect: *mut Node,
    ) -> *mut Node {
        VariableTracker::Get(
            &raw mut (*(*this).tracker_).variable_states_,
            Maybe::<Variable>::v8_FromJust_d919d(&mut VirtualObject::FieldAt(vobject, field)),
            effect,
        )
    }

    pub unsafe fn GetVirtualObject(this: *mut Self, node: *mut Node) -> *const VirtualObject {
        *SparseSidetable::<*mut VirtualObject>::compiler_Get_Node_ptr_const_f2639(
            &raw const (*(*this).tracker_).virtual_objects_,
            node,
        )
    }
}

impl VirtualObject {
    pub unsafe fn ctor(this: *mut Self, var_states: *mut VariableTracker, id: u32, size: i32) {
        *(this as *mut Dependable) = Dependable::new(VariableTracker::zone(var_states));
        (*this).escaped_ = false;
        (*this).id_ = id;
        (*this).fields_ = ZoneVector::<Variable>::new(VariableTracker::zone(var_states));
        let num_fields = size / kTaggedSize;
        ZoneVector::<Variable>::internal_reserve_usize_5e1d3(&raw mut (*this).fields_, num_fields as usize);
        for _ in 0..num_fields {
            ZoneVector::<Variable>::internal_push_back_T_ed28d(
                &raw mut (*this).fields_,
                &mut VariableTracker::NewVariable(var_states),
            );
        }
    }
}

/// {EffectGraphReducer} reduces up to a fixed point. It distinguishes changes to
/// the effect output of a node from changes to the value output to reduce the
/// number of revisitations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectGraphReducer {
    pub kNumStates: u8,
    pub graph_: *mut TFGraph,
    pub state_: NodeMarker<u8>,
    pub revisit_: ZoneStack<*mut Node>,
    pub stack_: ZoneStack<EffectGraphReducer_NodeState>,
    pub reduce_: __Cr_function_fn_d6905,
    pub tick_counter_: *mut TickCounter,
}

impl EffectGraphReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_d6905::__Cr_dtor_e57b0(&raw mut (*this).reduce_);
        ZoneStack::<EffectGraphReducer_NodeState>::dtor::<32, 32>(&raw mut (*this).stack_);
        ZoneStack::<*mut Node>::dtor::<64, 64>(&raw mut (*this).revisit_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectGraphReducer_Reduction {
    pub value_changed_: bool,
    pub effect_changed_: bool,
}

impl EffectGraphReducer_Reduction {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_changed_: false, effect_changed_: false } }

    #[inline]
    pub unsafe fn value_changed(self) -> bool { self.value_changed_ }

    #[inline]
    pub unsafe fn set_value_changed(this: *mut Self) { (*this).value_changed_ = true; }

    #[inline]
    pub unsafe fn effect_changed(self) -> bool { self.effect_changed_ }

    #[inline]
    pub unsafe fn set_effect_changed(this: *mut Self) { (*this).effect_changed_ = true; }
}

impl EffectGraphReducer {
    #[inline]
    pub unsafe fn ReduceGraph(this: *mut Self) { Self::ReduceFrom(this, TFGraph::end((*this).graph_)); }

    /// Add a new root node to start reduction from. This is useful if the reducer
    /// adds nodes that are not yet reachable, but should already be considered
    /// part of the graph.
    #[inline]
    pub unsafe fn AddRoot(this: *mut Self, node: *mut Node) {
        NodeMarker::<u8>::Set_State(&raw mut (*this).state_, node, effect_graph_reducer_state::kRevisit);
        stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_a5aa7::<64>(&raw mut (*this).revisit_.base, &raw const node);
    }

    #[inline]
    pub unsafe fn tick_counter(this: *const Self) -> *mut TickCounter { (*this).tick_counter_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectGraphReducer_NodeState {
    pub node: *mut Node,
    pub input_index: i32,
}

pub type EffectGraphReducer_State = u8;
pub mod effect_graph_reducer_state {
    pub const kUnvisited: u8 = 0;
    pub const kRevisit: u8 = 1;
    pub const kOnStack: u8 = 2;
    pub const kVisited: u8 = 3;
}

/// A variable is an abstract storage location, which is lowered to SSA values
/// and phi nodes by {VariableTracker}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variable {
    pub id_: i32,
}

impl Variable {
    #[inline]
    pub unsafe fn new() -> Self { Self { id_: Self::kInvalid } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.id_ == other.id_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.id_ != other.id_ }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.id_ < other.id_ }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_i32(Self::kInvalid) }
}

#[inline(always)]
pub unsafe fn hash_value(v: Variable) -> usize { hash_value_i32(v.id_) }

impl Variable {
    #[inline]
    pub unsafe fn new_i32(id: i32) -> Self { Self { id_: id } }

    pub const kInvalid: i32 = -1;
}

/// An object that can track the nodes in the graph whose current reduction
/// depends on the value of the object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dependable {
    pub dependants_: ZoneVector<*mut Node>,
}

impl Dependable {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { dependants_: ZoneVector::<*mut Node>::new(zone) } }

    #[inline]
    pub unsafe fn AddDependency(this: *mut Self, node: *mut Node) {
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).dependants_, &raw const node);
    }

    #[inline]
    pub unsafe fn RevisitDependants(this: *mut Self, reducer: *mut EffectGraphReducer) {
        for node in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*this).dependants_),
            ZoneVector::<*mut Node>::end(&raw mut (*this).dependants_),
        ) {
            EffectGraphReducer::Revisit(reducer, node);
        }
        ZoneVector::<*mut Node>::internal_clear_b4641(&raw mut (*this).dependants_);
    }
}

/// A virtual object represents an allocation site and tracks the Variables
/// associated with its fields as well as its global escape status.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualObject {
    pub base: Dependable,
    pub escaped_: bool,
    pub id_: u32,
    pub fields_: ZoneVector<Variable>,
}

impl VirtualObject {
    #[inline]
    pub unsafe fn FieldAt(this: *const Self, offset: i32) -> Maybe<Variable> {
        rt::check!(IsAligned_i32_i32(offset, kTaggedSize), V8_Fatal, c"IsAligned(offset, kTaggedSize)");
        rt::check!(!Self::HasEscaped(this), V8_Fatal, c"!HasEscaped()");
        if offset < 0 || offset >= Self::size(this) {
            // TODO(turbofan): Reading out-of-bounds can only happen in unreachable
            // code. In this case, we have to mark the object as escaping to avoid
            // dead nodes in the graph. This is a workaround that should be removed
            // once we can handle dead nodes everywhere.
            return Nothing_Variable();
        }
        v8_Just_T_140_d378b::<Variable>(*ZoneVector::<Variable>::at_const(
            &raw const (*this).fields_,
            (offset / kTaggedSize) as usize,
        ))
    }

    #[inline]
    pub unsafe fn FieldAt_Maybe_i32(this: *const Self, maybe_offset: Maybe<i32>) -> Maybe<Variable> {
        let mut offset: i32 = 0;
        if !Maybe::<i32>::v8_To_T_const_78c1d(&raw const maybe_offset, &raw mut offset) {
            return Nothing_Variable();
        }
        Self::FieldAt(this, offset)
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        kTaggedSize.wrapping_mul(ZoneVector::<Variable>::size(&raw const (*this).fields_) as i32)
    }

    /// Escaped might mean that the object escaped to untracked memory or that it
    /// is used in an operation that requires materialization.
    #[inline]
    pub unsafe fn SetEscaped(this: *mut Self) { (*this).escaped_ = true; }

    #[inline]
    pub unsafe fn HasEscaped(this: *const Self) -> bool { (*this).escaped_ }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const Variable {
        ZoneVector::<Variable>::begin_const(&raw const (*this).fields_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const Variable {
        ZoneVector::<Variable>::end_const(&raw const (*this).fields_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisResult {
    pub tracker_: *mut EscapeAnalysisTracker,
}

impl EscapeAnalysisResult {
    #[inline]
    pub unsafe fn new(tracker: *mut EscapeAnalysisTracker) -> Self { Self { tracker_: tracker } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysis {
    pub base: EffectGraphReducer,
    pub tracker_: *mut EscapeAnalysisTracker,
    pub jsgraph_: *mut JSGraph,
}

impl rt::Destroy for EscapeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapeAnalysis) { EscapeAnalysis::dtor(this) }
}

impl EscapeAnalysis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EffectGraphReducer::dtor(this as *mut EffectGraphReducer); }

    #[inline]
    pub unsafe fn analysis_result(this: *mut Self) -> EscapeAnalysisResult {
        EscapeAnalysisResult::new((*this).tracker_)
    }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { (*this).jsgraph_ }
}
