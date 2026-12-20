// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-reducer-inl.h, src/maglev/maglev-reducer.h

use crate::src::base::logging::V8_Fatal;
use crate::src::copies::base::hashing::hash_value_Opcode;
use crate::src::copies::lib::array::{array_ValueNode_ptr_2, array_ValueRepresentation_1, array_ValueRepresentation_2};
use crate::src::copies::lib::initializer_list::initializer_list_ValueNode_ptr;
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_cse::{CanonicalizeCommutative_Float64Add, fast_hash_combine, fast_hash_combine_2};
use crate::src::maglev::maglev_ir::{
    Float64Add, Float64BinaryNode_Float64Add_0, Float64BinaryNode_Float64Add_0_kInputRepresentations, Float64Constant,
    LoadDataViewByteLength, LoadDataViewByteLength_kInputRepresentations, NodeBase, Opcode, ValueNode,
    ValueRepresentationIs, opcode,
};
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects;
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_reducer::{MaglevReducer_MaglevGraphOptimizer, ReduceResult};

impl MaglevReducer_MaglevGraphOptimizer {
    pub unsafe fn AddNewNode_Float64Constant_f64(
        this: *mut Self,
        inputs: initializer_list_ValueNode_ptr,
        args: *mut f64,
    ) -> ReduceResult {
        let node = NodeBase::New_Float64Constant_f64(Self::zone(this), inputs.size(), args);
        if Self::SetNodeInputs_Float64Constant_57a5(this, node, inputs).base.IsDoneWithAbort() {
            return ReduceResult::DoneWithAbort();
        }
        ReduceResult::new_Node_ptr(
            &raw mut (*Self::AttachExtraInfoAndAddToGraph_Float64Constant(this, node)).base.base.base.base.base,
        )
    }

    pub unsafe fn AddNewNodeNoInputConversion_Float64Add(
        this: *mut Self,
        inputs: initializer_list_ValueNode_ptr,
    ) -> *mut Float64Add {
        if (*v8_flags.p()).maglev_cse.to_bool() {
            let result = Self::AddNewNodeOrGetEquivalent_Float64Add(this, false, inputs);
            return NodeBase::Cast_Float64Add(result.base.node() as *mut NodeBase);
        }
        let node = NodeBase::New_Float64Add(Self::zone(this), inputs.size());
        Self::SetNodeInputsNoConversion_Float64Add_52b8(this, node, inputs);
        Self::AttachExtraInfoAndAddToGraph_Float64Add(this, node)
    }

    pub unsafe fn AddNewNodeNoInputConversion_LoadDataViewByteLength(
        this: *mut Self,
        inputs: initializer_list_ValueNode_ptr,
    ) -> *mut LoadDataViewByteLength {
        if (*v8_flags.p()).maglev_cse.to_bool() {
            let result = Self::AddNewNodeOrGetEquivalent_LoadDataViewByteLength(this, false, inputs);
            return NodeBase::Cast_LoadDataViewByteLength(result.base.node() as *mut NodeBase);
        }
        let node = NodeBase::New_LoadDataViewByteLength(Self::zone(this), inputs.size());
        Self::SetNodeInputsNoConversion_4efe(this, node, inputs);
        Self::AttachExtraInfoAndAddToGraph_LoadDataViewByteLength(this, node)
    }

    pub unsafe fn AddNewNodeOrGetEquivalent_Float64Add(
        this: *mut Self,
        convert_inputs: bool,
        raw_inputs: initializer_list_ValueNode_ptr,
    ) -> ReduceResult {
        let mut inputs = rt::room!(array_ValueNode_ptr_2);
        // Nodes with zero input count don't have kInputRepresentations defined.
        let mut i: i32 = 0;
        for raw_input in rt::values(raw_inputs.begin(), raw_inputs.end()) {
            if convert_inputs {
                let res = Self::ConvertInputTo_0(
                    this,
                    raw_input,
                    *array_ValueRepresentation_2::op_index(
                        Float64BinaryNode_Float64Add_0_kInputRepresentations.p() as *const array_ValueRepresentation_2,
                        i as usize,
                    ),
                )
                .base;
                if res.IsDoneWithAbort() {
                    return ReduceResult::DoneWithAbort();
                }
                *array_ValueNode_ptr_2::op_index(&raw mut inputs, i as usize) =
                    NodeBase::Cast_ValueNode(&raw mut (*res.value()).base.base);
            } else {
                rt::check!(ValueRepresentationIs(NodeBase::properties(&raw const (*raw_input).base.base).value_representation(), *array_ValueRepresentation_2::op_index(Float64BinaryNode_Float64Add_0_kInputRepresentations.p() as *const array_ValueRepresentation_2, i as usize)), V8_Fatal, c"ValueRepresentationIs( raw_input->properties().value_representation(), NodeT::kInputRepresentations[i])");
                *array_ValueNode_ptr_2::op_index(&raw mut inputs, i as usize) = raw_input;
            }
            i = i.wrapping_add(1);
        }
        CanonicalizeCommutative_Float64Add(&raw mut inputs);
        let hash = fast_hash_combine_2(
            fast_hash_combine(hash_value_Opcode(
                MaglevReducer_MaglevGraphOptimizer_AddNewNodeOrGetEquivalent_Float64Add_op,
            )),
            &raw mut inputs,
        ) as u32;
        let mut node =
            KnownNodeAspects::FindExpression_Float64Add(Self::known_node_aspects(this), hash, &raw mut inputs);
        if !node.is_null() {
            return ReduceResult::new_Node_ptr(&raw mut (*node).base.base.base.base.base.base);
        }
        node = NodeBase::New_Float64Add(Self::zone(this), inputs.size());
        Self::SetNodeInputsNoConversion_Float64Add_array_ValueNode_ptr_2(this, node, inputs);
        KnownNodeAspects::AddExpression_Float64Add(Self::known_node_aspects(this), hash, node);
        ReduceResult::new_Node_ptr(
            &raw mut (*Self::AttachExtraInfoAndAddToGraph_Float64Add(this, node)).base.base.base.base.base.base,
        )
    }
}

pub const MaglevReducer_MaglevGraphOptimizer_AddNewNodeOrGetEquivalent_Float64Add_op: Opcode =
    NodeBase::opcode_of_Float64Add;

impl MaglevReducer_MaglevGraphOptimizer {
    pub unsafe fn SetNodeInputs_Float64Constant_57a5(
        this: *mut Self,
        node: *mut Float64Constant,
        inputs: initializer_list_ValueNode_ptr,
    ) -> ReduceResult {
        // Nodes with zero input count don't have kInputRepresentations defined.
        ReduceResult::Done()
    }

    pub unsafe fn SetNodeInputsNoConversion_Float64Add_array_ValueNode_ptr_2(
        this: *mut Self,
        node: *mut Float64Add,
        mut inputs: array_ValueNode_ptr_2,
    ) {
        // Nodes with zero input count don't have kInputRepresentations defined.
        let mut i: i32 = 0;
        for input in rt::values(
            array_ValueNode_ptr_2::begin(&raw mut inputs).__i_,
            array_ValueNode_ptr_2::end(&raw mut inputs).__i_,
        ) {
            rt::check!(
                ValueRepresentationIs(
                    NodeBase::properties(&raw const (*input).base.base).value_representation(),
                    *array_ValueRepresentation_2::op_index(
                        Float64BinaryNode_Float64Add_0_kInputRepresentations.p() as *const array_ValueRepresentation_2,
                        i as usize
                    )
                ),
                V8_Fatal,
                c"ValueRepresentationIs(input->properties().value_representation(), NodeT::kInputRepresentations[i])"
            );
            NodeBase::set_input(&raw mut (*node).base.base.base.base.base.base.base, i, input);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SetNodeInputsNoConversion_Float64Add_52b8(
        this: *mut Self,
        node: *mut Float64Add,
        inputs: initializer_list_ValueNode_ptr,
    ) {
        // Nodes with zero input count don't have kInputRepresentations defined.
        let mut i: i32 = 0;
        for input in rt::values(inputs.begin(), inputs.end()) {
            rt::check!(
                ValueRepresentationIs(
                    NodeBase::properties(&raw const (*input).base.base).value_representation(),
                    *array_ValueRepresentation_2::op_index(
                        Float64BinaryNode_Float64Add_0_kInputRepresentations.p() as *const array_ValueRepresentation_2,
                        i as usize
                    )
                ),
                V8_Fatal,
                c"ValueRepresentationIs(input->properties().value_representation(), NodeT::kInputRepresentations[i])"
            );
            NodeBase::set_input(&raw mut (*node).base.base.base.base.base.base.base, i, input);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SetNodeInputsNoConversion_4efe(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        inputs: initializer_list_ValueNode_ptr,
    ) {
        // Nodes with zero input count don't have kInputRepresentations defined.
        let mut i: i32 = 0;
        for input in rt::values(inputs.begin(), inputs.end()) {
            rt::check!(
                ValueRepresentationIs(
                    NodeBase::properties(&raw const (*input).base.base).value_representation(),
                    *array_ValueRepresentation_1::op_index(
                        LoadDataViewByteLength_kInputRepresentations.p() as *const array_ValueRepresentation_1,
                        i as usize
                    )
                ),
                V8_Fatal,
                c"ValueRepresentationIs(input->properties().value_representation(), NodeT::kInputRepresentations[i])"
            );
            NodeBase::set_input(&raw mut (*node).base.base.base.base.base.base, i, input);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn AttachExtraInfoAndAddToGraph_Float64Add(this: *mut Self, node: *mut Float64Add) -> *mut Float64Add {
        Self::AddInitializedNodeToGraph(this, &raw mut (*node).base.base.base.base.base.base);
        Self::MarkPossibleSideEffect_Float64Add(this, node);
        // MarkPossibleSideEffects coming from the base class.
        Self::MarkForInt32Truncation_Float64Add(this, node);
        node
    }

    pub unsafe fn AttachExtraInfoAndAddToGraph_Float64Constant(
        this: *mut Self,
        node: *mut Float64Constant,
    ) -> *mut Float64Constant {
        Self::AddInitializedNodeToGraph(this, &raw mut (*node).base.base.base.base.base);
        Self::MarkPossibleSideEffect_Float64Constant(this, node);
        // MarkPossibleSideEffects coming from the base class.
        node
    }

    pub unsafe fn MarkPossibleSideEffect_Float64Add(this: *mut Self, node: *mut Float64Add) {
        // Don't do anything for nodes without side effects.
    }

    pub unsafe fn MarkPossibleSideEffect_Float64Constant(this: *mut Self, node: *mut Float64Constant) {
        // Don't do anything for nodes without side effects.
    }

    pub unsafe fn MarkForInt32Truncation_Float64Add(this: *mut Self, node: *mut Float64Add) {
        if !(*v8_flags.p()).maglev_truncation.to_bool() {
            return;
        }
        Self::UpdateRange_Float64Add(this, node);
    }

    pub unsafe fn UpdateRange_Float64Add(this: *mut Self, node: *mut Float64Add) {
        let r1 =
            ValueNode::GetStaticRange(NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        let r2 =
            ValueNode::GetStaticRange(NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1));
        if r1.is_all() || r2.is_all() {
            return;
        }
        let mut result = Range::All();
        match NodeBase::opcode_of_Float64Add {
            opcode::kFloat64SpeculateSafeAdd | opcode::kFloat64Add => {
                result = Range::Add(r1, r2);
            }
            opcode::kFloat64Subtract => {
                result = Range::Sub(r1, r2);
            }
            opcode::kFloat64Multiply => {
                result = Range::Mul(r1, r2);
            }
            opcode::kFloat64Divide => {}
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        // TODO(victorgomes): Calculating the range of a LoopPhi might need a
        // fixpoint.
        Float64BinaryNode_Float64Add_0::set_range(node as *mut Float64BinaryNode_Float64Add_0, result);
        if Float64BinaryNode_Float64Add_0::range(node as *const Float64BinaryNode_Float64Add_0).IsSafeInt() {
            // The node can be considered for truncation in the truncation pass.
            ValueNode::set_can_truncate_to_int32(&raw mut (*node).base.base.base.base.base, true);
        }
    }
}

impl rt::Destroy for MaglevReducer_MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevReducer_MaglevGraphOptimizer) { MaglevReducer_MaglevGraphOptimizer::dtor(this) }
}
