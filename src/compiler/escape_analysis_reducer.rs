// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/escape-analysis-reducer.cc, src/compiler/escape-analysis-reducer.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{CreateArgumentsType, create_arguments_type, kTaggedSize};
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, FrameState};
use crate::src::compiler::escape_analysis::{EscapeAnalysisResult, VirtualObject};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::{Edge, Node, Node_UseEdges, Node_UseEdges_iterator};
use crate::src::compiler::node_matchers::SkipValueIdentities;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    ElementAccess, ElementAccessOf, FieldAccessOf, NewArgumentsElementsParameters, NewArgumentsElementsParametersOf,
    SimplifiedOperatorBuilder,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::__hash_table::op_ne___hash_const_iterator_8a8b_ref;
use crate::src::copies::lib::__tree::{__tree_const_iterator_Node_ptr_cf3d, op_ne___tree_const_iterator_Node_ptr_cf3d_ref};
use crate::src::copies::lib::__vector::vector::__Cr_vector_Node_ptr_6063a;
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::copies::lib::set::set_Node_ptr_085b;
use crate::src::copies::lib::unordered_set::unordered_set_Node_ptr_50e2;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneSet_Node_ptr, ZoneUnorderedSet_Node_ptr_NodeHashCode_NodeEquals, internal_ZoneVector_Node_ptr_45226,
};
use std::mem::offset_of;

impl EscapeAnalysisReducer {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        analysis_result: EscapeAnalysisResult,
        zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const EscapeAnalysisReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
        (*this).analysis_result_ = analysis_result;
        (*this).object_id_cache_ = internal_ZoneVector_Node_ptr_45226::new(zone);
        NodeHashCache::ctor(&raw mut (*this).node_cache_, MachineGraph::graph(jsgraph as *const MachineGraph), zone);
        ZoneSet_Node_ptr::ctor(&raw mut (*this).arguments_elements_, zone);
        (*this).zone_ = zone;
    }

    pub unsafe fn ReplaceNode(this: *mut Self, original: *mut Node, replacement: *mut Node) -> Reduction {
        let vobject = EscapeAnalysisResult::GetVirtualObject(&mut Self::analysis_result(this), replacement);
        if Node::opcode(replacement) as i32 == IrOpcode::kDead as i32
            || (!vobject.is_null() && !VirtualObject::HasEscaped(vobject))
        {
            AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, original);
            return AdvancedReducer::Replace(replacement);
        }
        let replacement_type = NodeProperties::GetType(replacement);
        let original_type = NodeProperties::GetType(original);
        if Type::Is(&raw const replacement_type, original_type) {
            AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, original);
            return AdvancedReducer::Replace(replacement);
        }
        let effect = NodeProperties::GetEffectInput(original, 0);
        let control = NodeProperties::GetControlInput(original, 0);
        Node::TrimInputCount(original, 0);
        Node::AppendInput(original, MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph), replacement);
        Node::AppendInput(original, MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph), effect);
        Node::AppendInput(original, MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph), control);
        NodeProperties::SetType(
            original,
            Type::Intersect(
                original_type,
                replacement_type,
                MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
            ),
        );
        NodeProperties::ChangeOp(
            original,
            CommonOperatorBuilder::TypeGuard(
                MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                original_type,
            ),
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, original, original, original, control);
        Reducer::NoChange()
    }

    pub unsafe fn ObjectIdNode(this: *mut Self, vobject: *const VirtualObject) -> *mut Node {
        let id = VirtualObject::id(vobject);
        if id as usize >= internal_ZoneVector_Node_ptr_45226::size(&raw const (*this).object_id_cache_) {
            internal_ZoneVector_Node_ptr_45226::resize(&raw mut (*this).object_id_cache_, id.wrapping_add(1) as usize);
        }
        if (*internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).object_id_cache_, id as usize)).is_null() {
            let node = TFGraph::NewNode(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::ObjectId(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph), id),
            );
            NodeProperties::SetType(node, Type::Object());
            *internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).object_id_cache_, id as usize) = node;
        }
        *internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).object_id_cache_, id as usize)
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        let replacement = EscapeAnalysisResult::GetReplacementOf(&mut Self::analysis_result(this), node);
        if !replacement.is_null() {
            return Self::ReplaceNode(this, node, replacement);
        }
        match Node::opcode(node) {
            IrOpcode::kAllocate | IrOpcode::kTypeGuard => {
                let vobject = EscapeAnalysisResult::GetVirtualObject(&mut Self::analysis_result(this), node);
                if !vobject.is_null() && !VirtualObject::HasEscaped(vobject) {
                    AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
                }
                Reducer::NoChange()
            }
            IrOpcode::kFinishRegion => {
                let effect = NodeProperties::GetEffectInput(node, 0);
                if Node::opcode(effect) as i32 == IrOpcode::kBeginRegion as i32 {
                    AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, effect);
                    AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
                }
                Reducer::NoChange()
            }
            IrOpcode::kNewArgumentsElements => {
                set_Node_ptr_085b::insert(&raw mut (*this).arguments_elements_.base, &raw const node);
                Reducer::NoChange()
            }
            _ => {
                // TODO(sigurds): Change this to GetFrameStateInputCount once
                // it is working. For now we use EffectInputCount > 0 to determine
                // whether a node might have a frame state input.
                if Operator::EffectInputCount(Node::op(node)) > 0 {
                    Self::ReduceFrameStateInputs(this, node);
                }
                Reducer::NoChange()
            }
        }
    }
}

// While doing DFS on the FrameState tree, we have to recognize duplicate
// occurrences of virtual objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deduplicator {
    pub zone_: *mut Zone,
    pub is_duplicate_: BitVector,
}

impl Deduplicator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        BitVector::ctor(&raw mut (*this).is_duplicate_);
    }

    #[inline]
    pub unsafe fn SeenBefore(this: *mut Self, vobject: *const VirtualObject) -> bool {
        let id = VirtualObject::id(vobject) as i32;
        if id >= BitVector::length(&raw const (*this).is_duplicate_) {
            BitVector::Resize(&raw mut (*this).is_duplicate_, id.wrapping_add(1), (*this).zone_);
        }
        let is_duplicate = BitVector::Contains(&raw const (*this).is_duplicate_, id);
        BitVector::Add(&raw mut (*this).is_duplicate_, id);
        is_duplicate
    }
}

impl EscapeAnalysisReducer {
    pub unsafe fn ReduceFrameStateInputs(this: *mut Self, node: *mut Node) {
        let mut i: i32 = 0;
        while i < Node::InputCount(node) {
            let input = Node::InputAt(node, i);
            if Node::opcode(input) as i32 == IrOpcode::kFrameState as i32 {
                let mut deduplicator = rt::room!(Deduplicator);
                Deduplicator::ctor(&raw mut deduplicator, Self::zone(this));
                let ret_ = Self::ReduceDeoptState(this, input, node, &raw mut deduplicator);
                if !ret_.is_null() {
                    Node::ReplaceInput(node, i, ret_);
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ReduceDeoptState(
        this: *mut Self,
        node: *mut Node,
        effect: *mut Node,
        deduplicator: *mut Deduplicator,
    ) -> *mut Node {
        if Node::opcode(node) as i32 == IrOpcode::kFrameState as i32 {
            let mut new_node = NodeHashCache_Constructor::new(&raw mut (*this).node_cache_, node);
            // This input order is important to match the DFS traversal used in the
            // instruction selector. Otherwise, the instruction selector might find a
            // duplicate node before the original one.
            {
                rt::large!(t_1, [i32; 6]);
                *(t_1 as *mut i32) = FrameState::kFrameStateOuterStateInput;
                *(t_1 as *mut i32).add(1) = FrameState::kFrameStateFunctionInput;
                *(t_1 as *mut i32).add(2) = FrameState::kFrameStateParametersInput;
                *(t_1 as *mut i32).add(3) = FrameState::kFrameStateContextInput;
                *(t_1 as *mut i32).add(4) = FrameState::kFrameStateLocalsInput;
                *(t_1 as *mut i32).add(5) = FrameState::kFrameStateStackInput;
                let range_1 = initializer_list_i32 { __begin_: t_1 as *const i32, __size_: 6 };
                for input_id in rt::values(range_1.begin(), range_1.end()) {
                    let input = Node::InputAt(node, input_id);
                    NodeHashCache_Constructor::ReplaceInput(
                        &raw mut new_node,
                        Self::ReduceDeoptState(this, input, effect, deduplicator),
                        input_id,
                    );
                }
            }
            NodeHashCache_Constructor::Get(&raw mut new_node)
        } else if Node::opcode(node) as i32 == IrOpcode::kStateValues as i32 {
            let mut new_node = NodeHashCache_Constructor::new(&raw mut (*this).node_cache_, node);
            let mut i: i32 = 0;
            while i < Operator::ValueInputCount(Node::op(node)) {
                let input = NodeProperties::GetValueInput(node, i);
                NodeHashCache_Constructor::ReplaceValueInput(
                    &raw mut new_node,
                    Self::ReduceDeoptState(this, input, effect, deduplicator),
                    i,
                );
                i = i.wrapping_add(1);
            }
            NodeHashCache_Constructor::Get(&raw mut new_node)
        } else {
            let vobject =
                EscapeAnalysisResult::GetVirtualObject(&mut Self::analysis_result(this), SkipValueIdentities(node));
            if !vobject.is_null() {
                if VirtualObject::HasEscaped(vobject) {
                    return node;
                }
                if Deduplicator::SeenBefore(deduplicator, vobject) {
                    Self::ObjectIdNode(this, vobject)
                } else {
                    let mut inputs = __Cr_vector_Node_ptr_6063a::new();
                    let _inputs = rt::guard(&raw mut inputs);
                    let mut offset: i32 = 0;
                    while offset < VirtualObject::size(vobject) {
                        let field = EscapeAnalysisResult::GetVirtualObjectField(
                            &mut Self::analysis_result(this),
                            vobject,
                            offset,
                            effect,
                        );
                        rt::check!(!field.is_null(), V8_Fatal, c"(field) != nullptr");
                        if field != MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph) {
                            __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_a80c3(
                                &raw mut inputs,
                                &mut Self::ReduceDeoptState(this, field, effect, deduplicator),
                            );
                        }
                        offset = offset.wrapping_add(kTaggedSize);
                    }
                    let num_inputs = __Cr_vector_Node_ptr_6063a::size(&raw const inputs) as i32;
                    let mut new_node = rt::room!(NodeHashCache_Constructor);
                    NodeHashCache_Constructor::ctor(
                        &raw mut new_node,
                        &raw mut (*this).node_cache_,
                        CommonOperatorBuilder::ObjectState(
                            MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                            VirtualObject::id(vobject),
                            num_inputs,
                        ),
                        num_inputs,
                        __Cr_vector_Node_ptr_6063a::front(&raw mut inputs),
                        NodeProperties::GetType(node),
                    );
                    NodeHashCache_Constructor::Get(&raw mut new_node)
                }
            } else {
                node
            }
        }
    }

    pub unsafe fn VerifyReplacement(this: *const Self) {
        let mut all = rt::room!(AllNodes);
        AllNodes::ctor(
            &raw mut all,
            Self::zone(this),
            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
            true,
        );
        for node in rt::values(
            internal_ZoneVector_Node_ptr_45226::begin(&raw mut all.reachable),
            internal_ZoneVector_Node_ptr_45226::end(&raw mut all.reachable),
        ) {
            if Node::opcode(node) as i32 == IrOpcode::kAllocate as i32 {
                let vobject = EscapeAnalysisResult::GetVirtualObject(&mut Self::analysis_result(this), node);
                if !vobject.is_null() {
                    if !VirtualObject::HasEscaped(vobject) {
                        V8_Fatal(
                            c"Escape analysis failed to remove node %s#%d\n".as_ptr(),
                            rt::va!(Operator::mnemonic(Node::op(node)), Node::id(node)),
                        );
                    }
                }
            }
        }
    }

    pub unsafe fn Finalize(this: *mut Self) {
        let mut op_typer = rt::room!(OperationTyper);
        OperationTyper::ctor(
            &raw mut op_typer,
            (*this).broker_,
            TFGraph::zone(MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)),
        );
        let mut begin_1 = set_Node_ptr_085b::begin(&raw mut (*this).arguments_elements_.base);
        let end_1 = set_Node_ptr_085b::end(&raw mut (*this).arguments_elements_.base);
        while op_ne___tree_const_iterator_Node_ptr_cf3d_ref(begin_1, end_1) {
            'next: {
                let node = *__tree_const_iterator_Node_ptr_cf3d::op_deref(&raw const begin_1);
                let params: *const NewArgumentsElementsParameters = NewArgumentsElementsParametersOf(Node::op(node));
                let type_: CreateArgumentsType = (*params).arguments_type();
                let mapped_count: i32 = if type_ == create_arguments_type::kMappedArguments {
                    (*params).formal_parameter_count()
                } else {
                    0
                };
                let arguments_length = NodeProperties::GetValueInput(node, 0);
                if Node::opcode(arguments_length) as i32 != IrOpcode::kArgumentsLength as i32 {
                    break 'next;
                }
                let mut arguments_length_state: *mut Node = std::ptr::null_mut::<Node>();
                let range_2 = Node::use_edges(arguments_length);
                let mut begin_2: Node_UseEdges_iterator = range_2.begin();
                let end_2: Node_UseEdges_iterator = range_2.end();
                while begin_2.op_ne(end_2) {
                    let mut edge: Edge = begin_2.op_deref();
                    let use_: *mut Node = edge.from();
                    match Node::opcode(use_) {
                        IrOpcode::kObjectState
                        | IrOpcode::kTypedObjectState
                        | IrOpcode::kStateValues
                        | IrOpcode::kTypedStateValues => {
                            if arguments_length_state.is_null() {
                                arguments_length_state = TFGraph::NewNode(
                                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                    CommonOperatorBuilder::ArgumentsLengthState(MachineGraph::common(
                                        Self::jsgraph(this) as *const MachineGraph,
                                    )),
                                );
                                NodeProperties::SetType(arguments_length_state, Type::OtherInternal());
                            }
                            Edge::UpdateTo(&raw mut edge, arguments_length_state);
                        }
                        _ => {}
                    }
                    Node_UseEdges_iterator::op_inc(&raw mut begin_2);
                }
                let mut escaping_use: bool = false;
                let mut loads = internal_ZoneVector_Node_ptr_45226::new(Self::zone(this));
                let range_3 = Node::use_edges(node);
                let mut begin_3: Node_UseEdges_iterator = range_3.begin();
                let end_3: Node_UseEdges_iterator = range_3.end();
                'outer: while begin_3.op_ne(end_3) {
                    'next2: {
                        let mut edge: Edge = begin_3.op_deref();
                        let use_: *mut Node = edge.from();
                        if !NodeProperties::IsValueEdge(edge) {
                            break 'next2;
                        }
                        if Node_UseEdges::empty(&Node::use_edges(use_)) {
                            // A node without uses is dead, so we don't have to care about it.
                            break 'next2;
                        }
                        match Node::opcode(use_) {
                            IrOpcode::kStateValues
                            | IrOpcode::kTypedStateValues
                            | IrOpcode::kObjectState
                            | IrOpcode::kTypedObjectState => {}
                            IrOpcode::kLoadElement => {
                                if mapped_count == 0 {
                                    internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                                        &raw mut loads,
                                        &raw const use_,
                                    );
                                } else {
                                    escaping_use = true;
                                }
                            }
                            IrOpcode::kLoadField => {
                                if (*FieldAccessOf(Node::op(use_))).offset as usize
                                    == offset_of!(FixedArray, base.base.length_)
                                {
                                    internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                                        &raw mut loads,
                                        &raw const use_,
                                    );
                                } else {
                                    escaping_use = true;
                                }
                            }
                            _ => {
                                // If the arguments elements node node is used by an unhandled node,
                                // then we cannot remove this allocation.
                                escaping_use = true;
                            }
                        }
                        if escaping_use {
                            break 'outer;
                        }
                    }
                    Node_UseEdges_iterator::op_inc(&raw mut begin_3);
                }
                if !escaping_use {
                    let arguments_elements_state = TFGraph::NewNode(
                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                        CommonOperatorBuilder::ArgumentsElementsState(
                            MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                            type_,
                        ),
                    );
                    NodeProperties::SetType(arguments_elements_state, Type::OtherInternal());
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        arguments_elements_state,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    for load in rt::values(
                        internal_ZoneVector_Node_ptr_45226::begin(&raw mut loads),
                        internal_ZoneVector_Node_ptr_45226::end(&raw mut loads),
                    ) {
                        match Node::opcode(load) {
                            IrOpcode::kLoadElement => {
                                let access: *const ElementAccess = ElementAccessOf(Node::op(load));
                                if !(*access).machine_type.IsTagged() {
                                    // We could have generated (unreachable) branches where we load
                                    // non-tagged elements due to clobbered feedback.
                                    NodeProperties::RemoveValueInputs(load);
                                    NodeProperties::ChangeOp(
                                        load,
                                        CommonOperatorBuilder::Unreachable(MachineGraph::common(
                                            Self::jsgraph(this) as *const MachineGraph
                                        )),
                                    );
                                    let dead_value = TFGraph::NewNode_Node_ptr(
                                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                        CommonOperatorBuilder::DeadValue(
                                            MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                                            (*access).machine_type.representation(),
                                            1,
                                        ),
                                        load,
                                    );
                                    NodeProperties::SetType(load, Type::None_());
                                    NodeProperties::SetType(dead_value, Type::None_());
                                    NodeProperties::ReplaceUses(
                                        load,
                                        dead_value,
                                        load,
                                        std::ptr::null_mut::<Node>(),
                                        std::ptr::null_mut::<Node>(),
                                    );
                                    NodeProperties::ReplaceValueInput(dead_value, load, 0);
                                    continue;
                                }
                                let index = NodeProperties::GetValueInput(load, 1);
                                let formal_parameter_count = JSGraph::ConstantNoHole(
                                    Self::jsgraph(this),
                                    (*params).formal_parameter_count() as f64,
                                );
                                NodeProperties::SetType(
                                    formal_parameter_count,
                                    Type::Constant(
                                        (*params).formal_parameter_count() as f64,
                                        TFGraph::zone(MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)),
                                    ),
                                );
                                let offset_to_first_elem = JSGraph::ConstantNoHole(
                                    Self::jsgraph(this),
                                    CommonFrameConstants::kFixedSlotCountAboveFp as f64,
                                );
                                if !NodeProperties::IsTyped(offset_to_first_elem) {
                                    NodeProperties::SetType(
                                        offset_to_first_elem,
                                        Type::Constant(
                                            CommonFrameConstants::kFixedSlotCountAboveFp as f64,
                                            TFGraph::zone(MachineGraph::graph(
                                                Self::jsgraph(this) as *const MachineGraph
                                            )),
                                        ),
                                    );
                                }
                                let mut offset = TFGraph::NewNode_Node_ptr_Node_ptr(
                                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                    SimplifiedOperatorBuilder::NumberAdd(JSGraph::simplified(Self::jsgraph(this))),
                                    index,
                                    offset_to_first_elem,
                                );
                                let offset_type = OperationTyper::NumberAdd(
                                    &raw mut op_typer,
                                    NodeProperties::GetType(index),
                                    NodeProperties::GetType(offset_to_first_elem),
                                );
                                NodeProperties::SetType(offset, offset_type);
                                if type_ == create_arguments_type::kRestParameter {
                                    // In the case of rest parameters we should skip the formal
                                    // parameters.
                                    offset = TFGraph::NewNode_Node_ptr_Node_ptr(
                                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                        SimplifiedOperatorBuilder::NumberAdd(JSGraph::simplified(Self::jsgraph(this))),
                                        offset,
                                        formal_parameter_count,
                                    );
                                    NodeProperties::SetType(
                                        offset,
                                        OperationTyper::NumberAdd(
                                            &raw mut op_typer,
                                            offset_type,
                                            NodeProperties::GetType(formal_parameter_count),
                                        ),
                                    );
                                }
                                let frame = TFGraph::NewNode(
                                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                    MachineOperatorBuilder::LoadFramePointer(MachineGraph::machine(
                                        Self::jsgraph(this) as *const MachineGraph,
                                    )),
                                );
                                NodeProperties::SetType(frame, Type::ExternalPointer());
                                NodeProperties::ReplaceValueInput(load, frame, 0);
                                NodeProperties::ReplaceValueInput(load, offset, 1);
                                NodeProperties::ChangeOp(
                                    load,
                                    SimplifiedOperatorBuilder::LoadStackArgument(JSGraph::simplified(Self::jsgraph(
                                        this,
                                    ))),
                                );
                            }
                            IrOpcode::kLoadField => {
                                let length = NodeProperties::GetValueInput(node, 0);
                                AdvancedReducer::ReplaceWithValue(
                                    this as *mut AdvancedReducer,
                                    load,
                                    length,
                                    std::ptr::null_mut::<Node>(),
                                    std::ptr::null_mut::<Node>(),
                                );
                            }
                            _ => {
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                        }
                    }
                }
            }
            __tree_const_iterator_Node_ptr_cf3d::op_inc(&raw mut begin_1);
        }
    }
}

impl NodeHashCache {
    pub unsafe fn Query(this: *mut Self, node: *mut Node) -> *mut Node {
        let it = unordered_set_Node_ptr_50e2::find(&raw mut (*this).cache_.base, &raw const node);
        if op_ne___hash_const_iterator_8a8b_ref(it, unordered_set_Node_ptr_50e2::end(&raw mut (*this).cache_.base)) {
            *it.op_deref()
        } else {
            std::ptr::null_mut::<Node>()
        }
    }
}

impl NodeHashCache_Constructor {
    pub unsafe fn ctor(
        this: *mut Self,
        cache: *mut NodeHashCache,
        op: *const Operator,
        input_count: i32,
        inputs: *mut *mut Node,
        type_: Type,
    ) {
        (*this).node_cache_ = cache;
        (*this).from_ = std::ptr::null_mut::<Node>();
        if !internal_ZoneVector_Node_ptr_45226::empty(&raw const (*(*this).node_cache_).temp_nodes_) {
            (*this).tmp_ = *internal_ZoneVector_Node_ptr_45226::back(&raw mut (*(*this).node_cache_).temp_nodes_);
            internal_ZoneVector_Node_ptr_45226::pop_back(&raw mut (*(*this).node_cache_).temp_nodes_);
            let tmp_input_count = Node::InputCount((*this).tmp_);
            if input_count <= tmp_input_count {
                Node::TrimInputCount((*this).tmp_, input_count);
            }
            for i in 0..input_count {
                if i < tmp_input_count {
                    Node::ReplaceInput((*this).tmp_, i, *inputs.offset(i as isize));
                } else {
                    Node::AppendInput(
                        (*this).tmp_,
                        TFGraph::zone((*(*this).node_cache_).graph_),
                        *inputs.offset(i as isize),
                    );
                }
            }
            NodeProperties::ChangeOp((*this).tmp_, op);
        } else {
            (*this).tmp_ = TFGraph::NewNode_i32((*(*this).node_cache_).graph_, op, input_count, inputs, false);
        }
        NodeProperties::SetType((*this).tmp_, type_);
    }

    pub unsafe fn Get(this: *mut Self) -> *mut Node {
        let mut node = std::ptr::null_mut::<Node>();
        if (*this).tmp_.is_null() {
            node = NodeHashCache::Query((*this).node_cache_, (*this).from_);
            if node.is_null() {
                node = (*this).from_;
            }
        } else {
            node = NodeHashCache::Query((*this).node_cache_, (*this).tmp_);
            if !node.is_null() {
                internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                    &raw mut (*(*this).node_cache_).temp_nodes_,
                    &raw const (*this).tmp_,
                );
            } else {
                node = (*this).tmp_;
                NodeHashCache::Insert((*this).node_cache_, node);
            }
        }
        (*this).from_ = std::ptr::null_mut::<Node>();
        (*this).tmp_ = std::ptr::null_mut::<Node>();
        node
    }

    pub unsafe fn MutableNode(this: *mut Self) -> *mut Node {
        if (*this).tmp_.is_null() {
            if internal_ZoneVector_Node_ptr_45226::empty(&raw const (*(*this).node_cache_).temp_nodes_) {
                (*this).tmp_ = TFGraph::CloneNode((*(*this).node_cache_).graph_, (*this).from_);
            } else {
                (*this).tmp_ = *internal_ZoneVector_Node_ptr_45226::back(&raw mut (*(*this).node_cache_).temp_nodes_);
                internal_ZoneVector_Node_ptr_45226::pop_back(&raw mut (*(*this).node_cache_).temp_nodes_);
                let from_input_count = Node::InputCount((*this).from_);
                let tmp_input_count = Node::InputCount((*this).tmp_);
                if from_input_count <= tmp_input_count {
                    Node::TrimInputCount((*this).tmp_, from_input_count);
                }
                for i in 0..from_input_count {
                    if i < tmp_input_count {
                        Node::ReplaceInput((*this).tmp_, i, Node::InputAt((*this).from_, i));
                    } else {
                        Node::AppendInput(
                            (*this).tmp_,
                            TFGraph::zone((*(*this).node_cache_).graph_),
                            Node::InputAt((*this).from_, i),
                        );
                    }
                }
                NodeProperties::SetType((*this).tmp_, NodeProperties::GetType((*this).from_));
                NodeProperties::ChangeOp((*this).tmp_, Node::op((*this).from_));
            }
        }
        (*this).tmp_
    }
}

// Perform hash-consing when creating or mutating nodes. Used to avoid duplicate
// nodes when creating ObjectState, StateValues and FrameState nodes
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashCache {
    pub graph_: *mut TFGraph,
    pub cache_: ZoneUnorderedSet_Node_ptr_NodeHashCode_NodeEquals,
    // Unused nodes whose memory can be recycled.
    pub temp_nodes_: internal_ZoneVector_Node_ptr_45226,
}

impl NodeHashCache {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedSet_Node_ptr_NodeHashCode_NodeEquals::dtor(&raw mut (*this).cache_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut TFGraph, zone: *mut Zone) {
        (*this).graph_ = graph;
        ZoneUnorderedSet_Node_ptr_NodeHashCode_NodeEquals::ctor(&raw mut (*this).cache_, zone, 0);
        (*this).temp_nodes_ = internal_ZoneVector_Node_ptr_45226::new(zone);
    }
}

// Handle to a conceptually new mutable node. Tries to reuse existing nodes
// and to recycle memory if possible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashCache_Constructor {
    pub node_cache_: *mut NodeHashCache,
    // Original node, copied on write.
    pub from_: *mut Node,
    // Temporary node used for mutations, can be recycled if cache is hit.
    pub tmp_: *mut Node,
}

impl NodeHashCache_Constructor {
    // Construct a new node as a clone of [from].
    #[inline]
    pub unsafe fn new(cache: *mut NodeHashCache, from: *mut Node) -> Self {
        Self { node_cache_: cache, from_: from, tmp_: std::ptr::null_mut::<Node>() }
    }

    // Modify the new node.
    #[inline]
    pub unsafe fn ReplaceValueInput(this: *mut Self, input: *mut Node, i: i32) {
        if (*this).tmp_.is_null() && input == NodeProperties::GetValueInput((*this).from_, i) {
            return;
        }
        let node = Self::MutableNode(this);
        NodeProperties::ReplaceValueInput(node, input, i);
    }

    #[inline]
    pub unsafe fn ReplaceInput(this: *mut Self, input: *mut Node, i: i32) {
        if (*this).tmp_.is_null() && input == Node::InputAt((*this).from_, i) {
            return;
        }
        let node = Self::MutableNode(this);
        Node::ReplaceInput(node, i, input);
    }
}

impl NodeHashCache {
    #[inline]
    pub unsafe fn Insert(this: *mut Self, node: *mut Node) {
        unordered_set_Node_ptr_50e2::insert(&raw mut (*this).cache_.base, &raw const node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashCache_NodeEquals {
    pub _empty: u8,
}

impl NodeHashCache_NodeEquals {
    #[inline]
    pub unsafe fn call(self, a: *mut Node, b: *mut Node) -> bool { NodeProperties::Equals(a, b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashCache_NodeHashCode {
    pub _empty: u8,
}

impl NodeHashCache_NodeHashCode {
    #[inline]
    pub unsafe fn call(self, n: *mut Node) -> usize { NodeProperties::HashCode(n) }
}

// Modify the graph according to the information computed in the previous phase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisReducer {
    pub base: AdvancedReducer,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub analysis_result_: EscapeAnalysisResult,
    pub object_id_cache_: internal_ZoneVector_Node_ptr_45226,
    pub node_cache_: NodeHashCache,
    pub arguments_elements_: ZoneSet_Node_ptr,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisReducer_vtable {
    pub destroy: unsafe fn(*mut EscapeAnalysisReducer),
    pub delete: unsafe fn(*mut EscapeAnalysisReducer),
    pub reducer_name: unsafe fn(*const EscapeAnalysisReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut EscapeAnalysisReducer),
    pub Reduce: unsafe fn(*mut EscapeAnalysisReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for EscapeAnalysisReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapeAnalysisReducer) { EscapeAnalysisReducer::dtor(this) }
}

pub static EscapeAnalysisReducer_VTABLE: rt::Const<(rt::VTable<EscapeAnalysisReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EscapeAnalysisReducer_vtable {
            destroy: EscapeAnalysisReducer::dtor,
            delete: |p0| unsafe {
                EscapeAnalysisReducer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: EscapeAnalysisReducer::reducer_name,
            Finalize: EscapeAnalysisReducer::Finalize,
            Reduce: EscapeAnalysisReducer::Reduce,
        },
    },));

impl EscapeAnalysisReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneSet_Node_ptr::dtor(&raw mut (*this).arguments_elements_);
        NodeHashCache::dtor(&raw mut (*this).node_cache_);
        AdvancedReducer::dtor(this as *mut AdvancedReducer);
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"EscapeAnalysisReducer".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn analysis_result(this: *const Self) -> EscapeAnalysisResult { (*this).analysis_result_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}
