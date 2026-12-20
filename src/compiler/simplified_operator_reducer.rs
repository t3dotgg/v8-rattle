// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/simplified-operator-reducer.cc, src/compiler/simplified-operator-reducer.h

use crate::src::base::bits::SignedAddOverflow32;
use crate::src::base::macros::bit_cast_i32_u32;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Decision, Reducer, Reduction, decision};
use crate::src::compiler::heap_refs::ObjectRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::{Edge, Node, Node_UseEdges_iterator};
use crate::src::compiler::node_matchers::{
    Float64Matcher, HeapObjectBinopMatcher, HeapObjectMatcher, Int32BinopMatcher, Int32Matcher, Int64Matcher,
    NodeMatcher, NumberMatcher, Uint32Matcher, ValueMatcher_Float64_31, ValueMatcher_Handle_HeapObject_25,
    ValueMatcher_f64_23, ValueMatcher_i32_27, ValueMatcher_isize_28, ValueMatcher_u32_27,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{CheckParameters, CheckParametersOf, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::__optional::optional::optional_bool;
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_HeapObject;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::conversions::{DoubleToInt32, DoubleToUint32, FastUI2D, IsInt32Double, IsMinusZero, IsSmiDouble};
use crate::src::utils::boxed_float::Float64;

pub unsafe fn DecideObjectIsSmi(input: *mut Node) -> Decision {
    let m = NumberMatcher::new(input);
    if ValueMatcher_f64_23::HasResolvedValue(&raw const m.base) {
        return if IsSmiDouble(*ValueMatcher_f64_23::ResolvedValue(&raw const m.base)) {
            decision::kTrue
        } else {
            decision::kFalse
        };
    }
    if m.base.base.IsAllocate() {
        return decision::kFalse;
    }
    if m.base.base.IsChangeBitToTagged() {
        return decision::kFalse;
    }
    if m.base.base.IsChangeFloat64OrUndefinedToTagged() {
        return decision::kFalse;
    }
    if m.base.base.IsChangeFloat64ToTaggedPointer() {
        return decision::kFalse;
    }
    if m.base.base.IsChangeTaggedToTaggedPointer() {
        return decision::kFalse;
    }
    if m.base.base.IsChangeInt31ToTaggedSigned() {
        return decision::kTrue;
    }
    if m.base.base.IsChangeTaggedToTaggedSigned() {
        return decision::kTrue;
    }
    if m.base.base.IsHeapConstant() {
        return decision::kFalse;
    }
    decision::kUnknown
}

pub unsafe fn IsUint64Double(value: f64) -> bool {
    // It is a bit ugly to use the constant `0x1.0p64` here, but there are no nice
    // ways to express 2^64 in C++. UINT64_MAX + 1 would look good, but is
    // incorrect because of rounding.
    value >= 0.0 && value < 1.8446744073709552e19 && rt::math::floor(value) == value && !IsMinusZero(value)
}

impl SimplifiedOperatorReducer {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        branch_semantics: BranchSemantics,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const SimplifiedOperatorReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
        (*this).branch_semantics_ = branch_semantics;
    }

    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kBooleanNot => {
                let mut m = HeapObjectMatcher::new(Node::InputAt(node, 0));
                if HeapObjectMatcher::Is(
                    &raw const m,
                    &Handle_HeapObject::new_True(FactoryBase_Factory::true_value(
                        Self::factory(this) as *mut FactoryBase_Factory
                    )),
                ) {
                    return Self::ReplaceBoolean(this, false);
                }
                if HeapObjectMatcher::Is(
                    &raw const m,
                    &Handle_HeapObject::new_False(FactoryBase_Factory::false_value(
                        Self::factory(this) as *mut FactoryBase_Factory
                    )),
                ) {
                    return Self::ReplaceBoolean(this, true);
                }
                if m.base.base.IsBooleanNot() {
                    return AdvancedReducer::Replace(m.base.base.InputAt(0));
                }
            }
            IrOpcode::kChangeBitToTagged => {
                let mut m = Int32Matcher::new(Node::InputAt(node, 0));
                if Int32Matcher::Is(&raw const m, &0) {
                    return AdvancedReducer::Replace(JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr());
                }
                if Int32Matcher::Is(&raw const m, &1) {
                    return AdvancedReducer::Replace(JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr());
                }
                if m.base.base.IsChangeTaggedToBit() {
                    return AdvancedReducer::Replace(m.base.base.InputAt(0));
                }
            }
            IrOpcode::kChangeTaggedToBit => {
                let mut m = HeapObjectMatcher::new(Node::InputAt(node, 0));
                if ValueMatcher_Handle_HeapObject_25::HasResolvedValue(&raw const m.base) {
                    let mut maybe_result = ObjectRef::TryGetBooleanValue(
                        &HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base,
                        Self::broker(this),
                    );
                    if maybe_result.base.base.base.base.base.has_value() {
                        return Self::ReplaceInt32(
                            this,
                            *optional_bool::__Cr_op_deref_978b4(&raw mut maybe_result) as i32,
                        );
                    }
                }
                if m.base.base.IsChangeBitToTagged() {
                    return AdvancedReducer::Replace(m.base.base.InputAt(0));
                }
            }
            IrOpcode::kChangeFloat64ToTagged => {
                let mut m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher_Float64_31::HasResolvedValue(&raw const m.base) {
                    return Self::ReplaceNumber_Float64(
                        this,
                        *ValueMatcher_Float64_31::ResolvedValue(&raw const m.base),
                    );
                }
            }
            IrOpcode::kChangeFloat64OrUndefinedToTagged => {
                // TODO(385155404): Handle some constants here.
            }
            IrOpcode::kChangeInt31ToTaggedSigned | IrOpcode::kChangeInt32ToTagged => {
                let mut m = Int32Matcher::new(Node::InputAt(node, 0));
                if m.base.HasResolvedValue() {
                    return Self::ReplaceNumber_i32(this, *ValueMatcher_i32_27::ResolvedValue(&raw const m.base));
                }
                if m.base.base.IsChangeTaggedSignedToInt32() {
                    return AdvancedReducer::Replace(m.base.base.InputAt(0));
                }
            }
            IrOpcode::kChangeTaggedToFloat64 | IrOpcode::kTruncateTaggedToFloat64 => {
                let mut m = NumberMatcher::new(Node::InputAt(node, 0));
                if ValueMatcher_f64_23::HasResolvedValue(&raw const m.base) {
                    return Self::ReplaceFloat64(this, *ValueMatcher_f64_23::ResolvedValue(&raw const m.base));
                }
                // TODO(385155404): Consider handling ChangeFloat64OrUndefinedToTagged
                // here.
                if m.base.base.IsChangeFloat64ToTagged() || m.base.base.IsChangeFloat64ToTaggedPointer() {
                    return AdvancedReducer::Replace(Node::InputAt(m.base.base.node(), 0));
                }
                if m.base.base.IsChangeInt31ToTaggedSigned() || m.base.base.IsChangeInt32ToTagged() {
                    return Self::Change(
                        this,
                        node,
                        MachineOperatorBuilder::ChangeInt32ToFloat64(Self::machine(this)),
                        m.base.base.InputAt(0),
                    );
                }
                if m.base.base.IsChangeUint32ToTagged() {
                    return Self::Change(
                        this,
                        node,
                        MachineOperatorBuilder::ChangeUint32ToFloat64(Self::machine(this)),
                        m.base.base.InputAt(0),
                    );
                }
            }
            IrOpcode::kChangeTaggedSignedToInt32 | IrOpcode::kChangeTaggedToInt32 => {
                let mut m = NumberMatcher::new(Node::InputAt(node, 0));
                if ValueMatcher_f64_23::HasResolvedValue(&raw const m.base) {
                    return Self::ReplaceInt32(
                        this,
                        DoubleToInt32(*ValueMatcher_f64_23::ResolvedValue(&raw const m.base)),
                    );
                }
                // TODO(385155404): Consider handling ChangeFloat64OrUndefinedToTagged
                // here.
                if m.base.base.IsChangeFloat64ToTagged() || m.base.base.IsChangeFloat64ToTaggedPointer() {
                    return Self::Change(
                        this,
                        node,
                        MachineOperatorBuilder::ChangeFloat64ToInt32(Self::machine(this)),
                        m.base.base.InputAt(0),
                    );
                }
                if m.base.base.IsChangeInt31ToTaggedSigned() || m.base.base.IsChangeInt32ToTagged() {
                    return AdvancedReducer::Replace(m.base.base.InputAt(0));
                }
            }
            IrOpcode::kChangeTaggedToUint32 => {
                let mut m = NumberMatcher::new(Node::InputAt(node, 0));
                if ValueMatcher_f64_23::HasResolvedValue(&raw const m.base) {
                    return Self::ReplaceUint32(
                        this,
                        DoubleToUint32(*ValueMatcher_f64_23::ResolvedValue(&raw const m.base)),
                    );
                }
                // TODO(385155404): Consider handling ChangeFloat64OrUndefinedToTagged
                // here.
                if m.base.base.IsChangeFloat64ToTagged() || m.base.base.IsChangeFloat64ToTaggedPointer() {
                    return Self::Change(
                        this,
                        node,
                        MachineOperatorBuilder::ChangeFloat64ToUint32(Self::machine(this)),
                        m.base.base.InputAt(0),
                    );
                }
                if m.base.base.IsChangeUint32ToTagged() {
                    return AdvancedReducer::Replace(m.base.base.InputAt(0));
                }
            }
            IrOpcode::kChangeUint32ToTagged => {
                let mut m = Uint32Matcher::new(Node::InputAt(node, 0));
                if m.base.HasResolvedValue() {
                    return Self::ReplaceNumber(this, FastUI2D(*ValueMatcher_u32_27::ResolvedValue(&raw const m.base)));
                }
            }
            IrOpcode::kTruncateNumberOrOddballToWord32 => {
                let mut m = NumberMatcher::new(Node::InputAt(node, 0));
                if ValueMatcher_f64_23::HasResolvedValue(&raw const m.base) {
                    return Self::ReplaceInt32(
                        this,
                        DoubleToInt32(*ValueMatcher_f64_23::ResolvedValue(&raw const m.base)),
                    );
                }
                if m.base.base.IsChangeInt31ToTaggedSigned()
                    || m.base.base.IsChangeInt32ToTagged()
                    || m.base.base.IsChangeUint32ToTagged()
                {
                    return AdvancedReducer::Replace(m.base.base.InputAt(0));
                }
                // TODO(385155404): Consider handling ChangeFloat64OrUndefinedToTagged
                // here.
                if m.base.base.IsChangeFloat64ToTagged() || m.base.base.IsChangeFloat64ToTaggedPointer() {
                    return Self::Change(
                        this,
                        node,
                        MachineOperatorBuilder::TruncateFloat64ToWord32(Self::machine(this)),
                        m.base.base.InputAt(0),
                    );
                }
            }
            IrOpcode::kCheckedFloat64ToInt32 => {
                let mut m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher_Float64_31::HasResolvedValue(&raw const m.base)
                    && IsInt32Double(Float64Matcher::ScalarValue(&raw const m))
                {
                    let value = MachineGraph::Int32Constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        rt::f64_to_i32(Float64Matcher::ScalarValue(&raw const m)),
                    );
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        value,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::Replace(value);
                }
            }
            IrOpcode::kCheckedInt32ToUint64 => {
                let mut m = Int32Matcher::new(Node::InputAt(node, 0));
                if m.base.HasResolvedValue() && *ValueMatcher_i32_27::ResolvedValue(&raw const m.base) >= 0 {
                    let value = MachineGraph::Uint64Constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        *ValueMatcher_i32_27::ResolvedValue(&raw const m.base) as usize,
                    );
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        value,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::Replace(value);
                }
            }
            IrOpcode::kCheckedInt64ToUint64 => {
                let mut m = Int64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher_isize_28::HasResolvedValue(&raw const m.base)
                    && *ValueMatcher_isize_28::ResolvedValue(&raw const m.base) >= 0
                {
                    let value = MachineGraph::Uint64Constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        *ValueMatcher_isize_28::ResolvedValue(&raw const m.base) as usize,
                    );
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        value,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::Replace(value);
                }
            }
            IrOpcode::kCheckedFloat64ToUint64 => {
                let mut m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher_Float64_31::HasResolvedValue(&raw const m.base)
                    && IsUint64Double(Float64Matcher::ScalarValue(&raw const m))
                {
                    let value = MachineGraph::Uint64Constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        rt::f64_to_usize(Float64Matcher::ScalarValue(&raw const m)),
                    );
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        value,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::Replace(value);
                }
            }
            IrOpcode::kCheckedTaggedToUint64 => {
                let mut m = NumberMatcher::new(Node::InputAt(node, 0));
                if ValueMatcher_f64_23::HasResolvedValue(&raw const m.base)
                    && IsUint64Double(*ValueMatcher_f64_23::ResolvedValue(&raw const m.base))
                {
                    let value = MachineGraph::Uint64Constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        rt::f64_to_usize(*ValueMatcher_f64_23::ResolvedValue(&raw const m.base)),
                    );
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        value,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::Replace(value);
                }
            }
            IrOpcode::kCheckIf => {
                let mut m = HeapObjectMatcher::new(Node::InputAt(node, 0));
                if HeapObjectMatcher::Is(
                    &raw const m,
                    &Handle_HeapObject::new_True(FactoryBase_Factory::true_value(
                        Self::factory(this) as *mut FactoryBase_Factory
                    )),
                ) {
                    let effect = NodeProperties::GetEffectInput(node, 0);
                    return AdvancedReducer::Replace(effect);
                }
            }
            IrOpcode::kCheckedTaggedSignedToInt32 => {
                if Node::opcode(Node::InputAt(node, 0)) as i32 == IrOpcode::kConvertTaggedHoleToUndefined as i32 {
                    Node::ReplaceInput(node, 0, Node::InputAt(Node::InputAt(node, 0), 0));
                    return Reducer::Changed(node);
                }
            }
            IrOpcode::kChangeTaggedToTaggedPointer => {
                let input = Node::InputAt(node, 0);
                if DecideObjectIsSmi(input) == decision::kFalse {
                    return AdvancedReducer::Replace(input);
                }
            }
            IrOpcode::kCheckedTaggedToTaggedPointer => {
                let input = Node::InputAt(node, 0);
                match DecideObjectIsSmi(input) {
                    decision::kFalse => {
                        AdvancedReducer::ReplaceWithValue(
                            this as *mut AdvancedReducer,
                            node,
                            input,
                            std::ptr::null_mut::<Node>(),
                            std::ptr::null_mut::<Node>(),
                        );
                        return AdvancedReducer::Replace(input);
                    }
                    decision::kTrue => {
                        let effect = NodeProperties::GetEffectInput(node, 0);
                        let control = NodeProperties::GetControlInput(node, 0);
                        let deopt = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                            SimplifiedOperatorBuilder::CheckIf(
                                Self::simplified(this),
                                deoptimize_reason::kSmi,
                                CheckParameters::feedback(CheckParametersOf(Node::op(node))),
                            ),
                            MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0),
                            effect,
                            control,
                        );
                        let unreachable = TFGraph::NewNode_Node_ptr_Node_ptr(
                            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                            CommonOperatorBuilder::Unreachable(MachineGraph::common(
                                Self::jsgraph(this) as *const MachineGraph
                            )),
                            deopt,
                            control,
                        );
                        NodeProperties::ReplaceEffectInput(node, unreachable, 0);
                        return Reducer::Changed(node);
                    }
                    decision::kUnknown => {}
                    _ => {}
                }
            }
            IrOpcode::kCheckHeapObject => {
                let input = Node::InputAt(node, 0);
                if DecideObjectIsSmi(input) == decision::kFalse {
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        input,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::Replace(input);
                }
                let mut m = NodeMatcher::new(input);
                if m.IsCheckHeapObject() {
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        input,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::Replace(input);
                }
            }
            IrOpcode::kCheckSmi => {
                let input = Node::InputAt(node, 0);
                if DecideObjectIsSmi(input) == decision::kTrue {
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        input,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::Replace(input);
                }
                let mut m = NodeMatcher::new(input);
                if m.IsCheckSmi() {
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        input,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::Replace(input);
                }
            }
            IrOpcode::kObjectIsSmi => {
                let input = Node::InputAt(node, 0);
                match DecideObjectIsSmi(input) {
                    decision::kTrue => return Self::ReplaceBoolean(this, true),
                    decision::kFalse => return Self::ReplaceBoolean(this, false),
                    decision::kUnknown => {}
                    _ => {}
                }
            }
            IrOpcode::kNumberAbs => {
                let mut m = NumberMatcher::new(Node::InputAt(node, 0));
                if ValueMatcher_f64_23::HasResolvedValue(&raw const m.base) {
                    return Self::ReplaceNumber(
                        this,
                        rt::math::fabs(*ValueMatcher_f64_23::ResolvedValue(&raw const m.base)),
                    );
                }
            }
            IrOpcode::kReferenceEqual => {
                let mut m = rt::room!(HeapObjectBinopMatcher);
                HeapObjectBinopMatcher::ctor(&raw mut m, node);
                if (*HeapObjectBinopMatcher::left(&raw const m)).base.base.node()
                    == (*HeapObjectBinopMatcher::right(&raw const m)).base.base.node()
                {
                    return Self::ReplaceBoolean(this, true);
                }
            }
            IrOpcode::kCheckedInt32Add => {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let mut m = rt::room!(Int32BinopMatcher);
                Int32BinopMatcher::ctor(&raw mut m, node);
                if (*Int32BinopMatcher::right(&raw const m)).base.HasResolvedValue() {
                    let checked_int32_add: *mut Node = (*Int32BinopMatcher::left(&raw const m)).base.base.node();
                    if Node::opcode(checked_int32_add) as i32 == IrOpcode::kCheckedInt32Add as i32 {
                        let mut n = rt::room!(Int32BinopMatcher);
                        Int32BinopMatcher::ctor(&raw mut n, checked_int32_add);
                        if (*Int32BinopMatcher::right(&raw const n)).base.HasResolvedValue()
                            && (*ValueMatcher_i32_27::ResolvedValue(
                                Int32BinopMatcher::right(&raw const n) as *const ValueMatcher_i32_27
                            ) >= 0)
                                == (*ValueMatcher_i32_27::ResolvedValue(
                                    Int32BinopMatcher::right(&raw const m) as *const ValueMatcher_i32_27
                                ) >= 0)
                        {
                            let mut val: i32 = 0;
                            let overflow = SignedAddOverflow32(
                                *ValueMatcher_i32_27::ResolvedValue(
                                    Int32BinopMatcher::right(&raw const n) as *const ValueMatcher_i32_27
                                ),
                                *ValueMatcher_i32_27::ResolvedValue(
                                    Int32BinopMatcher::right(&raw const m) as *const ValueMatcher_i32_27
                                ),
                                &raw mut val,
                            );
                            if !overflow {
                                let mut has_no_other_uses: bool = true;
                                let range_1 = Node::use_edges(checked_int32_add);
                                let mut begin_1: Node_UseEdges_iterator = range_1.begin();
                                let end_1: Node_UseEdges_iterator = range_1.end();
                                while begin_1.op_ne(end_1) {
                                    let edge: Edge = begin_1.op_deref();
                                    if !Node::IsDead(edge.from()) && edge.from() != node {
                                        has_no_other_uses = false;
                                        break;
                                    }
                                    Node_UseEdges_iterator::op_inc(&raw mut begin_1);
                                }
                                if has_no_other_uses {
                                    Node::ReplaceInput(
                                        node,
                                        0,
                                        (*Int32BinopMatcher::left(&raw const n)).base.base.node(),
                                    );
                                    Node::ReplaceInput(
                                        node,
                                        1,
                                        MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, val),
                                    );
                                    AdvancedReducer::RelaxEffectsAndControls(
                                        this as *mut AdvancedReducer,
                                        checked_int32_add,
                                    );
                                    Node::Kill(checked_int32_add);
                                    return Reducer::Changed(node);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Reducer::NoChange()
    }

    pub unsafe fn Change(this: *mut Self, node: *mut Node, op: *const Operator, a: *mut Node) -> Reduction {
        Node::ReplaceInput(node, 0, a);
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }

    pub unsafe fn ReplaceBoolean(this: *mut Self, value: bool) -> Reduction {
        if (*this).branch_semantics_ == branch_semantics::kJS {
            AdvancedReducer::Replace(JSGraph::BooleanConstant(Self::jsgraph(this), value).to_Node_ptr())
        } else {
            Self::ReplaceInt32(this, value as i32)
        }
    }

    pub unsafe fn ReplaceFloat64(this: *mut Self, value: f64) -> Reduction {
        AdvancedReducer::Replace(MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, value))
    }

    pub unsafe fn ReplaceFloat64_Float64(this: *mut Self, value: Float64) -> Reduction {
        AdvancedReducer::Replace(MachineGraph::Float64Constant_Float64(Self::jsgraph(this) as *mut MachineGraph, value))
    }

    pub unsafe fn ReplaceInt32(this: *mut Self, value: i32) -> Reduction {
        AdvancedReducer::Replace(MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, value))
    }

    pub unsafe fn ReplaceNumber(this: *mut Self, value: f64) -> Reduction {
        AdvancedReducer::Replace(JSGraph::ConstantNoHole(Self::jsgraph(this), value))
    }

    pub unsafe fn ReplaceNumber_Float64(this: *mut Self, value: Float64) -> Reduction {
        AdvancedReducer::Replace(JSGraph::ConstantNoHole_Float64(Self::jsgraph(this), value))
    }

    pub unsafe fn ReplaceNumber_i32(this: *mut Self, value: i32) -> Reduction {
        AdvancedReducer::Replace(JSGraph::ConstantNoHole(Self::jsgraph(this), value as f64))
    }

    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(JSGraph::isolate(Self::jsgraph(this))) }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder {
        MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducer {
    pub base: AdvancedReducer,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub branch_semantics_: BranchSemantics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducer_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducer),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducer),
    pub reducer_name: unsafe fn(*const SimplifiedOperatorReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut SimplifiedOperatorReducer),
    pub Reduce: unsafe fn(*mut SimplifiedOperatorReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for SimplifiedOperatorReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimplifiedOperatorReducer) { SimplifiedOperatorReducer::dtor(this) }
}

pub static SimplifiedOperatorReducer_VTABLE: rt::Const<(rt::VTable<SimplifiedOperatorReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducer_vtable {
            destroy: SimplifiedOperatorReducer::dtor,
            delete: |p0| unsafe {
                SimplifiedOperatorReducer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: SimplifiedOperatorReducer::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: SimplifiedOperatorReducer::Reduce,
        },
    },));

impl SimplifiedOperatorReducer {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"SimplifiedOperatorReducer".as_ptr() }

    #[inline]
    pub unsafe fn ReplaceUint32(this: *mut Self, value: u32) -> Reduction {
        Self::ReplaceInt32(this, bit_cast_i32_u32(&raw const value))
    }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }
}
