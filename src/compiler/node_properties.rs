// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-properties.cc, src/compiler/node-properties.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::base::flags::base_op_and_T_T_da37f;
use crate::src::base::logging::{CmpGTImpl_i32_i32, CmpLEImpl_i32_i32, CmpLEImpl_usize_usize, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::compiler::common_operator::{CallDescriptorOf, CommonOperatorBuilder, ProjectionIndexOf};
use crate::src::compiler::globals::kTaggedBase;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, JSFunctionRef, JSObjectRef, MapRef, NativeContextRef, ObjectRef, OptionalRef,
    OptionalRef_ArrowOperatorHelper, oddball_type,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::map_inference::MapInference;
use crate::src::compiler::node::{
    Edge, Effect, Node, Node_Inputs_const_iterator, Node_UseEdges_iterator, Node_Uses_const_iterator,
};
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher_Handle_HeapObject_25};
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{Operator, Operator_vtable};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{
    CheckMapsParameters, CheckMapsParametersOf, ElementsTransitionWithMultipleSources,
    ElementsTransitionWithMultipleSourcesOf, FieldAccessOf, MapGuardMapsOf,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::base::hashing::{hash_combine_usize_i32, hash_combine_usize_u32};
use crate::src::copies::base::logging::CmpNEImpl_i32_i32;
use crate::src::objects::heap_object::HeapObject;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::offset_of;

impl NodeProperties {
    // ---------------------------------------------------------------------------
    // Edge kinds.

    pub unsafe fn IsValueEdge(edge: Edge) -> bool {
        let node = edge.from();
        Self::IsInputRange(edge, Self::FirstValueIndex(node), Operator::ValueInputCount(Node::op(node)))
    }

    pub unsafe fn IsContextEdge(edge: Edge) -> bool {
        let node = edge.from();
        Self::IsInputRange(
            edge,
            Self::FirstContextIndex(node),
            OperatorProperties::GetContextInputCount(Node::op(node)),
        )
    }

    pub unsafe fn IsFrameStateEdge(edge: Edge) -> bool {
        let node = edge.from();
        Self::IsInputRange(
            edge,
            Self::FirstFrameStateIndex(node),
            OperatorProperties::GetFrameStateInputCount(Node::op(node)),
        )
    }

    pub unsafe fn IsEffectEdge(edge: Edge) -> bool {
        let node = edge.from();
        Self::IsInputRange(edge, Self::FirstEffectIndex(node), Operator::EffectInputCount(Node::op(node)))
    }

    pub unsafe fn IsControlEdge(edge: Edge) -> bool {
        let node = edge.from();
        Self::IsInputRange(edge, Self::FirstControlIndex(node), Operator::ControlInputCount(Node::op(node)))
    }

    /// Determines whether exceptions thrown by the given node are handled locally
    /// within the graph (i.e. an IfException projection is present). Optionally
    /// the present IfException projection is returned via {out_exception}.
    pub unsafe fn IsExceptionalCall(node: *mut Node, out_exception: *mut *mut Node) -> bool {
        if Operator::HasProperty(Node::op(node), Operator::kNoThrow) {
            return false;
        }
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let edge = begin_1.op_deref();
                if !Self::IsControlEdge(edge) {
                    break 'next;
                }
                if Node::opcode(edge.from()) == IrOpcode::kIfException {
                    if !out_exception.is_null() {
                        *out_exception = edge.from();
                    }
                    return true;
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        false
    }

    /// Returns the node producing the successful control output of {node}. This is
    /// the IfSuccess projection of {node} if present and {node} itself otherwise.
    pub unsafe fn FindSuccessfulControlProjection(node: *mut Node) -> *mut Node {
        let _cmp = CmpGTImpl_i32_i32(Operator::ControlOutputCount(Node::op(node)), 0);
        rt::check!(_cmp, V8_Fatal, c"node->op()->ControlOutputCount() > 0");
        if Operator::HasProperty(Node::op(node), Operator::kNoThrow) {
            return node;
        }
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let edge = begin_1.op_deref();
                if !Self::IsControlEdge(edge) {
                    break 'next;
                }
                if Node::opcode(edge.from()) == IrOpcode::kIfSuccess {
                    return edge.from();
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        node
    }

    // ---------------------------------------------------------------------------
    // Miscellaneous mutators.

    pub unsafe fn ReplaceValueInput(node: *mut Node, value: *mut Node, index: i32) {
        let _cmp = CmpLEImpl_i32_i32(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 <= index");
        let _cmp = CmpLTImpl_i32_i32(index, Operator::ValueInputCount(Node::op(node)));
        rt::check!(_cmp, V8_Fatal, c"index < node->op()->ValueInputCount()");
        Node::ReplaceInput(node, Self::FirstValueIndex(node).wrapping_add(index), value);
    }

    /// Replaces all value inputs of {node} with the single input {value}.
    pub unsafe fn ReplaceValueInputs(node: *mut Node, value: *mut Node) {
        let mut value_input_count = Operator::ValueInputCount(Node::op(node));
        let _cmp = CmpGTImpl_i32_i32(value_input_count, 0);
        rt::check!(_cmp, V8_Fatal, c"value_input_count > 0");
        Node::ReplaceInput(node, 0, value);
        while {
            value_input_count = value_input_count.wrapping_sub(1);
            value_input_count
        } > 0
        {
            Node::RemoveInput(node, value_input_count);
        }
    }

    pub unsafe fn ReplaceContextInput(node: *mut Node, context: *mut Node) {
        rt::check!(
            OperatorProperties::HasContextInput(Node::op(node)),
            V8_Fatal,
            c"OperatorProperties::HasContextInput(node->op())"
        );
        Node::ReplaceInput(node, Self::FirstContextIndex(node), context);
    }

    pub unsafe fn ReplaceControlInput(node: *mut Node, control: *mut Node, index: i32) {
        let _cmp = CmpLEImpl_i32_i32(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 <= index");
        let _cmp = CmpLTImpl_i32_i32(index, Operator::ControlInputCount(Node::op(node)));
        rt::check!(_cmp, V8_Fatal, c"index < node->op()->ControlInputCount()");
        Node::ReplaceInput(node, Self::FirstControlIndex(node).wrapping_add(index), control);
    }

    pub unsafe fn ReplaceEffectInput(node: *mut Node, effect: *mut Node, index: i32) {
        let _cmp = CmpLEImpl_i32_i32(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 <= index");
        let _cmp = CmpLTImpl_i32_i32(index, Operator::EffectInputCount(Node::op(node)));
        rt::check!(_cmp, V8_Fatal, c"index < node->op()->EffectInputCount()");
        Node::ReplaceInput(node, Self::FirstEffectIndex(node).wrapping_add(index), effect);
    }

    pub unsafe fn ReplaceFrameStateInput(node: *mut Node, frame_state: *mut Node) {
        rt::check!(
            OperatorProperties::HasFrameStateInput(Node::op(node)),
            V8_Fatal,
            c"OperatorProperties::HasFrameStateInput(node->op())"
        );
        Node::ReplaceInput(node, Self::FirstFrameStateIndex(node), frame_state);
    }

    pub unsafe fn RemoveNonValueInputs(node: *mut Node) {
        Node::TrimInputCount(node, Operator::ValueInputCount(Node::op(node)));
    }

    pub unsafe fn RemoveValueInputs(node: *mut Node) {
        let mut value_input_count = Operator::ValueInputCount(Node::op(node));
        while {
            value_input_count = value_input_count.wrapping_sub(1);
            value_input_count
        } >= 0
        {
            Node::RemoveInput(node, value_input_count);
        }
    }

    /// Merge the control node {node} into the end of the graph, introducing a
    /// merge node or expanding an existing merge node if necessary.
    pub unsafe fn MergeControlToEnd(graph: *mut TFGraph, common: *mut CommonOperatorBuilder, node: *mut Node) {
        Node::AppendInput(TFGraph::end(graph), TFGraph::zone(graph), node);
        Node::set_op(
            TFGraph::end(graph),
            CommonOperatorBuilder::End(common, Node::InputCount(TFGraph::end(graph)) as usize),
        );
    }

    /// Removes the control node {node} from the end of the graph, reducing the
    /// existing merge node's input count.
    pub unsafe fn RemoveControlFromEnd(graph: *mut TFGraph, common: *mut CommonOperatorBuilder, node: *mut Node) {
        let mut index_to_remove: i32 = -1;
        let mut i: i32 = 0;
        while i < Operator::ControlInputCount(Node::op(TFGraph::end(graph))) {
            let index = Self::FirstControlIndex(TFGraph::end(graph)).wrapping_add(i);
            if Node::InputAt(TFGraph::end(graph), index) == node {
                index_to_remove = index;
                break;
            }
            i = i.wrapping_add(1);
        }
        let _cmp = CmpNEImpl_i32_i32(-1, index_to_remove);
        rt::check!(_cmp, V8_Fatal, c"-1 != index_to_remove");
        Node::RemoveInput(TFGraph::end(graph), index_to_remove);
        Node::set_op(
            TFGraph::end(graph),
            CommonOperatorBuilder::End(common, Node::InputCount(TFGraph::end(graph)) as usize),
        );
    }

    /// Replace all uses of {node} with the given replacement nodes. All occurring
    /// use kinds need to be replaced, {nullptr} is only valid if a use kind is
    /// guaranteed not to exist.
    pub unsafe fn ReplaceUses(
        node: *mut Node,
        value: *mut Node,
        effect: *mut Node,
        success: *mut Node,
        exception: *mut Node,
    ) {
        // Requires distinguishing between value, effect and control edges.
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let mut edge = begin_1.op_deref();
            if Self::IsControlEdge(edge) {
                if Node::opcode(edge.from()) == IrOpcode::kIfSuccess {
                    Edge::UpdateTo(&raw mut edge, success);
                } else if Node::opcode(edge.from()) == IrOpcode::kIfException {
                    Edge::UpdateTo(&raw mut edge, exception);
                } else {
                    Edge::UpdateTo(&raw mut edge, success);
                }
            } else if Self::IsEffectEdge(edge) {
                Edge::UpdateTo(&raw mut edge, effect);
            } else {
                Edge::UpdateTo(&raw mut edge, value);
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
    }

    /// Safe wrapper to mutate the operator of a node. Checks that the node is
    /// currently in a state that satisfies constraints of the new operator.
    pub unsafe fn ChangeOp(node: *mut Node, new_op: *const Operator) { Node::set_op(node, new_op); }

    /// Like `ChangeOp`, but without checking constraints.
    pub unsafe fn ChangeOpUnchecked(node: *mut Node, new_op: *const Operator) { Node::set_op(node, new_op); }

    // ---------------------------------------------------------------------------
    // Miscellaneous utilities.

    /// Find the last frame state that is effect-wise before the given node. This
    /// assumes a linear effect-chain up to a {CheckPoint} node in the graph.
    /// Returns {unreachable_sentinel} if {node} is determined to be unreachable.
    pub unsafe fn FindFrameStateBefore(node: *mut Node, unreachable_sentinel: *mut Node) -> *mut Node {
        let mut effect = Self::GetEffectInput(node, 0);
        while Node::opcode(effect) != IrOpcode::kCheckpoint {
            if Node::opcode(effect) == IrOpcode::kDead || Node::opcode(effect) == IrOpcode::kUnreachable {
                return unreachable_sentinel;
            }
            effect = Self::GetEffectInput(effect, 0);
        }
        let frame_state = Self::GetFrameStateInput(effect);
        frame_state
    }

    /// Collect the output-value projection for the given output index.
    pub unsafe fn FindProjection(node: *mut Node, projection_index: usize) -> *mut Node {
        let range_1 = Node::uses(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            if Node::opcode(use_) == IrOpcode::kProjection && ProjectionIndexOf(Node::op(use_)) == projection_index {
                return use_;
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        std::ptr::null_mut::<Node>()
    }

    /// Collect the value projections from a node.
    pub unsafe fn CollectValueProjections(node: *mut Node, projections: *mut *mut Node, projection_count: usize) {
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let edge = begin_1.op_deref();
                if !Self::IsValueEdge(edge) {
                    break 'next;
                }
                let use_ = edge.from();
                *projections.add(ProjectionIndexOf(Node::op(use_))) = use_;
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
    }

    /// Collect the branch-related projections from a node, such as IfTrue,
    /// IfFalse, IfSuccess, IfException, IfValue and IfDefault.
    ///  - Branch: [ IfTrue, IfFalse ]
    ///  - Call  : [ IfSuccess, IfException ]
    ///  - Switch: [ IfValue, ..., IfDefault ]
    pub unsafe fn CollectControlProjections(node: *mut Node, projections: *mut *mut Node, projection_count: usize) {
        let mut if_value_index: usize = 0;
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let edge = begin_1.op_deref();
                if !Self::IsControlEdge(edge) {
                    break 'next;
                }
                let use_ = edge.from();
                let index: usize;
                match Node::opcode(use_) {
                    IrOpcode::kIfTrue => {
                        index = 0;
                    }
                    IrOpcode::kIfFalse => {
                        index = 1;
                    }
                    IrOpcode::kIfSuccess => {
                        index = 0;
                    }
                    IrOpcode::kIfException => {
                        index = 1;
                    }
                    IrOpcode::kIfValue => {
                        index = if_value_index;
                        if_value_index = if_value_index.wrapping_add(1);
                    }
                    IrOpcode::kIfDefault => {
                        index = projection_count.wrapping_sub(1);
                    }
                    _ => break 'next,
                }
                *projections.add(index) = use_;
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
    }

    /// Return the MachineRepresentation of a Projection based on its input.
    pub unsafe fn GetProjectionType(projection: *const Node) -> MachineRepresentation {
        let index = ProjectionIndexOf(Node::op(projection));
        let input = Node::InputAt(projection, 0);
        match Node::opcode(input) {
            IrOpcode::kInt32AddWithOverflow
            | IrOpcode::kInt32SubWithOverflow
            | IrOpcode::kInt32MulWithOverflow
            | IrOpcode::kInt32AbsWithOverflow => {
                let _cmp = CmpLEImpl_usize_usize(index, 1);
                rt::check!(_cmp, V8_Fatal, c"index <= static_cast<size_t>(1)");
                if index == 0 { machine_representation::kWord32 } else { machine_representation::kBit }
            }
            IrOpcode::kInt64AddWithOverflow
            | IrOpcode::kInt64SubWithOverflow
            | IrOpcode::kInt64MulWithOverflow
            | IrOpcode::kInt64AbsWithOverflow => {
                let _cmp = CmpLEImpl_usize_usize(index, 1);
                rt::check!(_cmp, V8_Fatal, c"index <= static_cast<size_t>(1)");
                if index == 0 { machine_representation::kWord64 } else { machine_representation::kBit }
            }
            IrOpcode::kTryTruncateFloat64ToInt32 | IrOpcode::kTryTruncateFloat64ToUint32 => {
                let _cmp = CmpLEImpl_usize_usize(index, 1);
                rt::check!(_cmp, V8_Fatal, c"index <= static_cast<size_t>(1)");
                if index == 0 { machine_representation::kWord32 } else { machine_representation::kBit }
            }
            IrOpcode::kTryTruncateFloat32ToInt64
            | IrOpcode::kTryTruncateFloat64ToInt64
            | IrOpcode::kTryTruncateFloat64ToUint64
            | IrOpcode::kTryTruncateFloat32ToUint64 => {
                let _cmp = CmpLEImpl_usize_usize(index, 1);
                rt::check!(_cmp, V8_Fatal, c"index <= static_cast<size_t>(1)");
                if index == 0 { machine_representation::kWord64 } else { machine_representation::kBit }
            }
            IrOpcode::kCall => {
                let call_descriptor = CallDescriptorOf(Node::op(input));
                CallDescriptor::GetReturnType(call_descriptor, index).representation()
            }
            IrOpcode::kInt32PairAdd
            | IrOpcode::kInt32PairSub
            | IrOpcode::kWord32AtomicPairLoad
            | IrOpcode::kWord32AtomicPairAdd
            | IrOpcode::kWord32AtomicPairSub
            | IrOpcode::kWord32AtomicPairAnd
            | IrOpcode::kWord32AtomicPairOr
            | IrOpcode::kWord32AtomicPairXor
            | IrOpcode::kWord32AtomicPairExchange
            | IrOpcode::kWord32AtomicPairCompareExchange => {
                let _cmp = CmpLEImpl_usize_usize(index, 1);
                rt::check!(_cmp, V8_Fatal, c"index <= static_cast<size_t>(1)");
                machine_representation::kWord32
            }
            _ => machine_representation::kNone,
        }
    }

    /// Checks if two nodes are the same, looking past {CheckHeapObject}.
    pub unsafe fn IsSame(mut a: *mut Node, mut b: *mut Node) -> bool {
        loop {
            if Node::opcode(a) == IrOpcode::kCheckHeapObject || Node::opcode(a) == IrOpcode::kTypeGuard {
                a = Self::GetValueInput(a, 0);
                continue;
            }
            if Node::opcode(b) == IrOpcode::kCheckHeapObject || Node::opcode(b) == IrOpcode::kTypeGuard {
                b = Self::GetValueInput(b, 0);
                continue;
            }
            return a == b;
        }
    }

    /// Return the initial map of the new-target if the allocation can be inlined.
    pub unsafe fn GetJSCreateMap(broker: *mut JSHeapBroker, receiver: *mut Node) -> OptionalRef<MapRef> {
        let mtarget = HeapObjectMatcher::new(Self::GetValueInput(receiver, 0));
        let mnewtarget = HeapObjectMatcher::new(Self::GetValueInput(receiver, 1));
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const mtarget.base)
            && ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const mnewtarget.base)
            && ObjectRef::IsJSFunctionWithPrototype(&HeapObjectMatcher::Ref(&raw const mnewtarget, broker).base)
        {
            let target = HeapObjectMatcher::Ref(&raw const mtarget, broker).base;
            let newtarget = ObjectRef::AsJSFunction(&HeapObjectMatcher::Ref(&raw const mnewtarget, broker).base);
            if JSFunctionRef::has_initial_map(&raw const newtarget, broker) {
                let initial_map = JSFunctionRef::initial_map(&raw const newtarget, broker);
                let ctor = MapRef::GetConstructor(&raw const initial_map, broker);
                if ctor.has_value()
                    && ObjectRef::equals(
                        OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                            &mut ctor.compiler_op_arrow_const_e4f7d(),
                        ),
                        target,
                    )
                {
                    return OptionalRef::<MapRef>::new_MapRef(initial_map);
                }
            }
        }
        OptionalRef::<MapRef>::new_nullopt_t(nullopt)
    }

    /// DO NOT USE InferMapsUnsafe IN NEW CODE. Use MapInference instead.
    pub unsafe fn InferMapsUnsafe(
        broker: *mut JSHeapBroker,
        mut receiver: *mut Node,
        mut effect: Effect,
        maps_out: *mut ZoneCompactSet<MapRef>,
    ) -> NodeProperties_InferMapsResult {
        let m = HeapObjectMatcher::new(receiver);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let ref_ = HeapObjectMatcher::Ref(&raw const m, broker);
            // We don't use ICs for the Array.prototype and the Object.prototype
            // because the runtime has to be able to intercept them properly, so
            // we better make sure that TurboFan doesn't outsmart the system here
            // by storing to elements of either prototype directly.
            //
            // TODO(bmeurer): This can be removed once the Array.prototype and
            // Object.prototype have NO_ELEMENTS elements kind.
            if !ObjectRef::IsJSObject(&raw const ref_.base)
                || !JSObjectRef::IsArrayOrObjectPrototype(&ObjectRef::AsJSObject(&raw const ref_.base), broker)
            {
                if MapRef::is_stable(&HeapObjectRef::map(&raw const ref_, broker)) {
                    // The {receiver_map} is only reliable when we install a stability
                    // code dependency.
                    *maps_out = ZoneCompactSet::<MapRef>::new_MapRef(HeapObjectRef::map(&raw const ref_, broker));
                    return Self::kUnreliableMaps;
                }
            }
        }
        let mut result = Self::kReliableMaps;
        loop {
            // Swallow the semicolon.

            match Node::opcode(effect.base.op_arrow()) {
                IrOpcode::kTypeGuard => {
                    Effect::op_assign(&raw mut effect, Self::GetEffectInput(effect.base.to_Node_ptr(), 0));
                    continue;
                }
                IrOpcode::kMapGuard => {
                    let object = Self::GetValueInput(effect.base.to_Node_ptr(), 0);
                    if Self::IsSame(receiver, object) {
                        *maps_out = *MapGuardMapsOf(Node::op(effect.base.op_arrow()));
                        return result;
                    }
                }
                IrOpcode::kCheckMaps => {
                    let object = Self::GetValueInput(effect.base.to_Node_ptr(), 0);
                    if Self::IsSame(receiver, object) {
                        *maps_out = *CheckMapsParameters::maps(CheckMapsParametersOf(Node::op(effect.base.op_arrow())));
                        return result;
                    }
                    // This is subtle: CheckMaps with TryMigrateInstance _can_ write maps,
                    // but it can only transition away from deprecated maps, which should
                    // never be inferable maps, since we eagerly try to find the migration
                    // target of deprecated maps when we see them. It could be that a
                    // previous CheckMaps or other map inference node contains deprecated
                    // maps as of this check, because there could have been a concurrent
                    // deprecation, and this means that we can't CHECK this invariant here;
                    // but, then compilation would fail during finalization thanks to a
                    // CheckNoDeprecatedMaps check.
                }
                IrOpcode::kTransitionElementsKindOrCheckMap => {
                    let object = Self::GetValueInput(effect.base.to_Node_ptr(), 0);
                    if Self::IsSame(receiver, object) {
                        *maps_out =
                            ZoneCompactSet::<MapRef>::new_MapRef(ElementsTransitionWithMultipleSources::target(
                                ElementsTransitionWithMultipleSourcesOf(Node::op(effect.base.op_arrow())),
                            ));
                        return result;
                    }
                    // `receiver` and `object` might alias, so
                    // TransitionElementsKindOrCheckMaps might change receiver's map.
                    result = Self::kUnreliableMaps;
                }
                IrOpcode::kJSCreate => {
                    if Self::IsSame(receiver, effect.base.to_Node_ptr()) {
                        let initial_map = Self::GetJSCreateMap(broker, receiver);
                        if initial_map.has_value() {
                            *maps_out = ZoneCompactSet::<MapRef>::new_MapRef(initial_map.compiler_value_const_c8d05());
                            return result;
                        }
                        // We reached the allocation of the {receiver}.
                        return Self::kNoMaps;
                    }
                    result = Self::kUnreliableMaps; // JSCreate can have side-effect.
                }
                IrOpcode::kJSCreatePromise => {
                    if Self::IsSame(receiver, effect.base.to_Node_ptr()) {
                        *maps_out = ZoneCompactSet::<MapRef>::new_MapRef(JSFunctionRef::initial_map(
                            &NativeContextRef::promise_function(&JSHeapBroker::target_native_context(broker), broker),
                            broker,
                        ));
                        return result;
                    }
                }
                IrOpcode::kStoreField => {
                    // We only care about StoreField of maps.
                    let object = Self::GetValueInput(effect.base.to_Node_ptr(), 0);
                    let access = FieldAccessOf(Node::op(effect.base.op_arrow()));
                    if (*access).base_is_tagged == kTaggedBase
                        && (*access).offset as usize == offset_of!(HeapObject, map_)
                    {
                        if Self::IsSame(receiver, object) {
                            let value = Self::GetValueInput(effect.base.to_Node_ptr(), 1);
                            let m2 = HeapObjectMatcher::new(value);
                            if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(
                                &raw const m2.base,
                            ) {
                                *maps_out = ZoneCompactSet::<MapRef>::new_MapRef(ObjectRef::AsMap(
                                    &HeapObjectMatcher::Ref(&raw const m2, broker).base,
                                ));
                                return result;
                            }
                        }
                        // Without alias analysis we cannot tell whether this
                        // StoreField[map] affects {receiver} or not.
                        result = Self::kUnreliableMaps;
                    }
                }
                IrOpcode::kJSStoreMessage
                | IrOpcode::kJSStoreModule
                | IrOpcode::kStoreElement
                | IrOpcode::kStoreTypedElement => {
                    // These never change the map of objects.
                }
                IrOpcode::kFinishRegion => {
                    // FinishRegion renames the output of allocations, so we need
                    // to update the {receiver} that we are looking for, if the
                    // {receiver} matches the current {effect}.
                    if Self::IsSame(receiver, effect.base.to_Node_ptr()) {
                        receiver = Self::GetValueInput(effect.base.to_Node_ptr(), 0);
                    }
                    // This never change the map of objects.
                }
                IrOpcode::kEffectPhi => {
                    let control = Self::GetControlInput(effect.base.to_Node_ptr(), 0);
                    if Node::opcode(control) != IrOpcode::kLoop {
                        return Self::kNoMaps;
                    }
                    // Continue search for receiver map outside the loop. Since operations
                    // inside the loop may change the map, the result is unreliable.
                    Effect::op_assign(&raw mut effect, Self::GetEffectInput(effect.base.to_Node_ptr(), 0));
                    result = Self::kUnreliableMaps;
                    continue;
                }
                _ => {
                    if Operator::EffectInputCount(Node::op(effect.base.op_arrow())) != 1 {
                        // Didn't find any appropriate CheckMaps node.
                        return Self::kNoMaps;
                    }
                    if !Operator::HasProperty(Node::op(effect.base.op_arrow()), Operator::kNoWrite) {
                        // Without alias/escape analysis we cannot tell whether this
                        // {effect} affects {receiver} or not.
                        result = Self::kUnreliableMaps;
                    }
                }
            }
            // Stop walking the effect chain once we hit the definition of
            // the {receiver} along the {effect}s.
            if Self::IsSame(receiver, effect.base.to_Node_ptr()) {
                return Self::kNoMaps;
            }
            // Continue with the next {effect}.
            Effect::op_assign(&raw mut effect, Self::GetEffectInput(effect.base.to_Node_ptr(), 0));
        }
    }

    /// Walks up the {effect} chain to check that there's no observable side-effect
    /// between the {effect} and it's {dominator}. Aborts the walk if there's join
    /// in the effect chain.
    pub unsafe fn NoObservableSideEffectBetween(mut effect: *mut Node, dominator: *mut Node) -> bool {
        while effect != dominator {
            if Operator::EffectInputCount(Node::op(effect)) == 1
                && base_op_and_T_T_da37f(Operator::properties(Node::op(effect)), Operator::kNoWrite)
                    .base_to_u8_const_a53a3()
                    != 0
            {
                effect = Self::GetEffectInput(effect, 0);
            } else {
                return false;
            }
        }
        true
    }

    /// Returns true if the {receiver} can be a primitive value (i.e. is not
    /// definitely a JavaScript object); might walk up the {effect} chain to
    /// find map checks on {receiver}.
    pub unsafe fn CanBePrimitive(broker: *mut JSHeapBroker, receiver: *mut Node, effect: Effect) -> bool {
        match Node::opcode(receiver) {
            IrOpcode::kJSConstructForwardVarargs
            | IrOpcode::kJSConstructForwardAllArgs
            | IrOpcode::kJSConstruct
            | IrOpcode::kJSConstructWithArrayLike
            | IrOpcode::kJSConstructWithSpread
            | IrOpcode::kJSCloneObject
            | IrOpcode::kJSCreate
            | IrOpcode::kJSCreateArguments
            | IrOpcode::kJSCreateArray
            | IrOpcode::kJSCreateArrayFromIterable
            | IrOpcode::kJSCreateArrayIterator
            | IrOpcode::kJSCreateAsyncFunctionObject
            | IrOpcode::kJSCreateBoundFunction
            | IrOpcode::kJSCreateClosure
            | IrOpcode::kJSCreateCollectionIterator
            | IrOpcode::kJSCreateEmptyLiteralArray
            | IrOpcode::kJSCreateEmptyLiteralObject
            | IrOpcode::kJSCreateGeneratorObject
            | IrOpcode::kJSCreateIterResultObject
            | IrOpcode::kJSCreateKeyValueArray
            | IrOpcode::kJSCreateLiteralArray
            | IrOpcode::kJSCreateLiteralObject
            | IrOpcode::kJSCreateLiteralRegExp
            | IrOpcode::kJSCreateObject
            | IrOpcode::kJSCreateStringWrapper
            | IrOpcode::kJSCreatePromise
            | IrOpcode::kJSCreateStringIterator
            | IrOpcode::kJSCreateTypedArray
            | IrOpcode::kJSGetTemplateObject
            | IrOpcode::kCheckReceiver
            | IrOpcode::kConvertReceiver
            | IrOpcode::kJSGetSuperConstructor
            | IrOpcode::kJSToObject => false,
            IrOpcode::kHeapConstant => {
                let value = HeapObjectMatcher::Ref(&HeapObjectMatcher::new(receiver), broker);
                MapRef::IsPrimitiveMap(&HeapObjectRef::map(&raw const value, broker))
            }
            _ => {
                rt::local!(inference, MapInference);
                MapInference::ctor(inference, broker, receiver, effect);
                let _inference = rt::guard(inference);
                !MapInference::HaveMaps(inference) || !MapInference::AllOfInstanceTypesAreJSReceiver(inference)
            }
        }
    }

    /// Returns true if the {receiver} can be null or undefined. Might walk
    /// up the {effect} chain to find map checks for {receiver}.
    pub unsafe fn CanBeNullOrUndefined(broker: *mut JSHeapBroker, receiver: *mut Node, effect: Effect) -> bool {
        if Self::CanBePrimitive(broker, receiver, effect) {
            match Node::opcode(receiver) {
                IrOpcode::kCheckInternalizedString
                | IrOpcode::kCheckNumber
                | IrOpcode::kCheckNumberFitsInt32
                | IrOpcode::kCheckSmi
                | IrOpcode::kCheckString
                | IrOpcode::kCheckSymbol
                | IrOpcode::kJSToLength
                | IrOpcode::kJSToName
                | IrOpcode::kJSToNumber
                | IrOpcode::kJSToNumberConvertBigInt
                | IrOpcode::kJSToNumeric
                | IrOpcode::kJSToString
                | IrOpcode::kToBoolean => return false,
                IrOpcode::kHeapConstant => {
                    let value = HeapObjectMatcher::Ref(&HeapObjectMatcher::new(receiver), broker);
                    let type_ = MapRef::oddball_type(&HeapObjectRef::map(&raw const value, broker), broker);
                    return type_ == oddball_type::kNull || type_ == oddball_type::kUndefined;
                }
                _ => return true,
            }
        }
        false
    }

    // ---------------------------------------------------------------------------
    // Context.

    /// Walk up the context chain from the given {node} until we reduce the {depth}
    /// to 0 or hit a node that does not extend the context chain ({depth} will be
    /// updated accordingly).
    pub unsafe fn GetOuterContext(node: *mut Node, depth: *mut usize) -> *mut Node {
        let mut context = Self::GetContextInput(node);
        while *depth > 0 && IrOpcode::IsContextChainExtendingOpcode(Node::opcode(context)) {
            context = Self::GetContextInput(context);
            *depth = (*depth).wrapping_sub(1);
        }
        context
    }

    pub unsafe fn GetTypeOrAny(node: *const Node) -> Type {
        if Self::IsTyped(node) { Node::type_(node) } else { Type::Any() }
    }

    pub unsafe fn AllValueInputsAreTyped(node: *mut Node) -> bool {
        let input_count = Operator::ValueInputCount(Node::op(node));
        for index in 0..input_count {
            if !Self::IsTyped(Self::GetValueInput(node, index)) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn IsInputRange(edge: Edge, first: i32, num: i32) -> bool {
        if num == 0 {
            return false;
        }
        let index = edge.index();
        first <= index && index < first.wrapping_add(num)
    }

    /// A corresponding hash function.
    pub unsafe fn HashCode(node: *mut Node) -> usize {
        let this_1 = Node::op(node);
        let mut h = hash_combine_usize_i32(
            ((**(this_1 as *const *const Operator_vtable)).HashCode)(this_1),
            &Node::InputCount(node),
        );
        let range_1 = Node::inputs(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let input = begin_1.op_deref();
            h = hash_combine_usize_u32(h, &Node::id(input));
            Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
        }
        h
    }

    /// Check if two nodes have equal operators and reference-equal inputs. Used
    /// for value numbering/hash-consing.
    pub unsafe fn Equals(a: *mut Node, b: *mut Node) -> bool {
        let this_1 = Node::op(a);
        if !((**(this_1 as *const *const Operator_vtable)).Equals)(this_1, Node::op(b)) {
            return false;
        }
        if Node::InputCount(a) != Node::InputCount(b) {
            return false;
        }
        let aInputs = Node::inputs(a);
        let bInputs = Node::inputs(b);
        let mut aIt = aInputs.begin();
        let mut bIt = bInputs.begin();
        let aEnd = aInputs.end();
        while aIt.op_ne(aEnd) {
            if Node::id(aIt.op_deref()) != Node::id(bIt.op_deref()) {
                return false;
            }
            Node_Inputs_const_iterator::op_inc(&raw mut aIt);
            Node_Inputs_const_iterator::op_inc(&raw mut bIt);
        }
        true
    }
}

/// A facade that simplifies access to the different kinds of inputs to a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeProperties {
    pub _empty: u8,
}

impl NodeProperties {
    // ---------------------------------------------------------------------------
    // Input layout.
    // Inputs are always arranged in order as follows:
    //     0 [ values, context, frame state, effects, control ] node->InputCount()

    #[inline]
    pub unsafe fn FirstValueIndex(node: *const Node) -> i32 { 0 }

    #[inline]
    pub unsafe fn FirstContextIndex(node: *mut Node) -> i32 { Self::PastValueIndex(node) }

    #[inline]
    pub unsafe fn FirstFrameStateIndex(node: *mut Node) -> i32 { Self::PastContextIndex(node) }

    #[inline]
    pub unsafe fn FirstEffectIndex(node: *mut Node) -> i32 { Self::PastFrameStateIndex(node) }

    #[inline]
    pub unsafe fn FirstControlIndex(node: *mut Node) -> i32 { Self::PastEffectIndex(node) }

    #[inline]
    pub unsafe fn PastValueIndex(node: *mut Node) -> i32 {
        Self::FirstValueIndex(node).wrapping_add(Operator::ValueInputCount(Node::op(node)))
    }

    #[inline]
    pub unsafe fn PastContextIndex(node: *mut Node) -> i32 {
        Self::FirstContextIndex(node).wrapping_add(OperatorProperties::GetContextInputCount(Node::op(node)))
    }

    #[inline]
    pub unsafe fn PastFrameStateIndex(node: *mut Node) -> i32 {
        Self::FirstFrameStateIndex(node).wrapping_add(OperatorProperties::GetFrameStateInputCount(Node::op(node)))
    }

    #[inline]
    pub unsafe fn PastEffectIndex(node: *mut Node) -> i32 {
        Self::FirstEffectIndex(node).wrapping_add(Operator::EffectInputCount(Node::op(node)))
    }

    #[inline]
    pub unsafe fn PastControlIndex(node: *mut Node) -> i32 {
        Self::FirstControlIndex(node).wrapping_add(Operator::ControlInputCount(Node::op(node)))
    }

    // ---------------------------------------------------------------------------
    // Input accessors.

    #[inline]
    pub unsafe fn GetValueInput(node: *mut Node, index: i32) -> *mut Node {
        let _cmp = CmpLEImpl_i32_i32(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 <= index");
        let _cmp = CmpLTImpl_i32_i32(index, Operator::ValueInputCount(Node::op(node)));
        rt::check!(_cmp, V8_Fatal, c"index < node->op()->ValueInputCount()");
        Node::InputAt(node, Self::FirstValueIndex(node).wrapping_add(index))
    }

    #[inline]
    pub unsafe fn GetContextInput(node: *mut Node) -> *mut Node {
        rt::check!(
            OperatorProperties::HasContextInput(Node::op(node)),
            V8_Fatal,
            c"OperatorProperties::HasContextInput(node->op())"
        );
        Node::InputAt(node, Self::FirstContextIndex(node))
    }

    #[inline]
    pub unsafe fn GetFrameStateInput(node: *mut Node) -> *mut Node {
        rt::check!(
            OperatorProperties::HasFrameStateInput(Node::op(node)),
            V8_Fatal,
            c"OperatorProperties::HasFrameStateInput(node->op())"
        );
        Node::InputAt(node, Self::FirstFrameStateIndex(node))
    }

    #[inline]
    pub unsafe fn GetEffectInput(node: *mut Node, index: i32) -> *mut Node {
        let _cmp = CmpLEImpl_i32_i32(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 <= index");
        let _cmp = CmpLTImpl_i32_i32(index, Operator::EffectInputCount(Node::op(node)));
        rt::check!(_cmp, V8_Fatal, c"index < node->op()->EffectInputCount()");
        Node::InputAt(node, Self::FirstEffectIndex(node).wrapping_add(index))
    }

    #[inline]
    pub unsafe fn GetControlInput(node: *mut Node, index: i32) -> *mut Node {
        let _cmp = CmpLEImpl_i32_i32(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 <= index");
        let _cmp = CmpLTImpl_i32_i32(index, Operator::ControlInputCount(Node::op(node)));
        rt::check!(_cmp, V8_Fatal, c"index < node->op()->ControlInputCount()");
        Node::InputAt(node, Self::FirstControlIndex(node).wrapping_add(index))
    }

    #[inline]
    pub unsafe fn IsControl(node: *mut Node) -> bool { IrOpcode::IsControlOpcode(Node::opcode(node)) }

    #[inline]
    pub unsafe fn IsConstant(node: *mut Node) -> bool { IrOpcode::IsConstantOpcode(Node::opcode(node)) }

    #[inline]
    pub unsafe fn IsPhi(node: *mut Node) -> bool { IrOpcode::IsPhiOpcode(Node::opcode(node)) }

    /// Returns whether the node acts as the identity function on a value
    /// input. The input that is passed through is returned via {out_value}.
    #[inline]
    pub unsafe fn IsValueIdentity(node: *mut Node, out_value: *mut *mut Node) -> bool {
        match Node::opcode(node) {
            IrOpcode::kTypeGuard => {
                if !out_value.is_null() {
                    *out_value = Self::GetValueInput(node, 0);
                }
                true
            }
            _ => false,
        }
    }
}

/// Walks up the {effect} chain to find a witness that provides map
/// information about the {receiver}. Can look through potentially
/// side effecting nodes.
pub type NodeProperties_InferMapsResult = u32;
impl NodeProperties {
    /// No maps inferred.
    pub const kNoMaps: NodeProperties_InferMapsResult = 0;
    /// Maps can be trusted.
    pub const kReliableMaps: NodeProperties_InferMapsResult = 1;
    /// Maps might have changed (side-effect).
    pub const kUnreliableMaps: NodeProperties_InferMapsResult = 2;

    // ---------------------------------------------------------------------------
    // Type.

    #[inline]
    pub unsafe fn IsTyped(node: *const Node) -> bool { !Node::type_(node).IsInvalid() }

    #[inline]
    pub unsafe fn GetType(node: *const Node) -> Type { Node::type_(node) }

    #[inline]
    pub unsafe fn SetType(node: *mut Node, type_: Type) { Node::set_type(node, type_); }

    #[inline]
    pub unsafe fn RemoveType(node: *mut Node) { Node::set_type(node, Type::Invalid()); }
}
