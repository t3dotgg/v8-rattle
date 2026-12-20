// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-reducer-inl.h, src/maglev/maglev-reducer.h

use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::hashing::base_hash_value_T_296_dce81;
use crate::src::base::logging::V8_Fatal;
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_cse::{CanonicalizeCommutative, fast_hash_combine, fast_hash_combine_usize_T_82};
use crate::src::maglev::maglev_ir::{
    Float64Add, Float64BinaryNode_Float64Add_0_kInputRepresentations, Float64Constant, LoadDataViewByteLength,
    LoadDataViewByteLength_kInputRepresentations, Node, NodeBase, ValueNode, ValueRepresentationIs,
};
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects, KnownNodeAspects_AddExpression_Float64Add_op};
use crate::src::maglev::maglev_reducer::{
    MaglevReducer_MaglevGraphOptimizer, ReduceResult, maglev_MaglevReducer_AddNewNodeOrGetEquivalent_op_245_c0694,
};

impl MaglevReducer_MaglevGraphOptimizer {
    /// Add a new node with a static set of inputs.
    pub unsafe fn AddNewNode_Float64Constant_f64(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut f64,
    ) -> ReduceResult {
        let node = NodeBase::New_Float64Constant_f64(Self::zone(this), inputs.size(), args);
        if Self::SetNodeInputs::<Float64Constant>(this, node, inputs).base.IsDoneWithAbort() {
            return ReduceResult::DoneWithAbort();
        }
        ReduceResult::new_Node_ptr(
            Self::maglev_AttachExtraInfoAndAddToGraph_T_415_970db::<Float64Constant>(this, node) as *mut Node
        )
    }

    /// Add a new node with a static set of inputs.
    pub unsafe fn AddNewNodeNoInputConversion_Float64Add(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut Float64Add {
        if (*v8_flags.p()).maglev_cse.to_bool() {
            let result =
                Self::maglev_AddNewNodeOrGetEquivalent_Float64Add_bool_initializer_list_ValueNode_ptr_241_9d037(
                    this, false, inputs,
                );
            // Without input conversion, AddNewNodeOrGetEquivalent cannot bail out.
            return NodeBase::Cast::<Float64Add>(result.base.node() as *mut NodeBase);
        }
        let node = NodeBase::New_Float64Add(Self::zone(this), inputs.size());
        Self::SetNodeInputsNoConversion_Float64Add_52b8(this, node, inputs);
        Self::AttachExtraInfoAndAddToGraph_Float64Add(this, node)
    }

    pub unsafe fn AddNewNodeNoInputConversion_LoadDataViewByteLength(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut LoadDataViewByteLength {
        if (*v8_flags.p()).maglev_cse.to_bool() {
            let result = Self::maglev_AddNewNodeOrGetEquivalent_LoadDataViewByteLength_bool_initializer_list_ValueNode_ptr_241_c0245(this, false, inputs);
            // Without input conversion, AddNewNodeOrGetEquivalent cannot bail out.
            return NodeBase::Cast::<LoadDataViewByteLength>(result.base.node() as *mut NodeBase);
        }
        let node = NodeBase::New_LoadDataViewByteLength(Self::zone(this), inputs.size());
        Self::SetNodeInputsNoConversion_4efe(this, node, inputs);
        Self::maglev_AttachExtraInfoAndAddToGraph_T_415_970db::<LoadDataViewByteLength>(this, node)
    }

    pub unsafe fn maglev_AddNewNodeOrGetEquivalent_Float64Add_bool_initializer_list_ValueNode_ptr_241_9d037(
        this: *mut Self,
        convert_inputs: bool,
        raw_inputs: initializer_list<*mut ValueNode>,
    ) -> ReduceResult {
        let mut inputs = rt::room!(__Cr_array_b7f31<*mut ValueNode, 2>);
        // Nodes with zero input count don't have kInputRepresentations defined.
        let mut i: i32 = 0;
        for raw_input in rt::values(raw_inputs.begin(), raw_inputs.end()) {
            if convert_inputs {
                let res = Self::ConvertInputTo_0(
                    this,
                    raw_input,
                    *__Cr_array_b7f31::<u8, 2>::op_index_const(
                        Float64BinaryNode_Float64Add_0_kInputRepresentations.p() as *const __Cr_array_b7f31<u8, 2>,
                        i as usize,
                    ),
                )
                .base;
                if res.IsDoneWithAbort() {
                    return ReduceResult::DoneWithAbort();
                }
                *__Cr_array_b7f31::<*mut ValueNode, 2>::op_index(&raw mut inputs, i as usize) =
                    NodeBase::Cast::<ValueNode>(&raw mut (*res.value()).base.base);
            } else {
                rt::check!(ValueRepresentationIs(NodeBase::properties(&raw const (*raw_input).base.base).value_representation(), *__Cr_array_b7f31::<u8, 2>::op_index_const(Float64BinaryNode_Float64Add_0_kInputRepresentations.p() as *const __Cr_array_b7f31<u8, 2>, i as usize)), V8_Fatal, c"ValueRepresentationIs( raw_input->properties().value_representation(), NodeT::kInputRepresentations[i])");
                *__Cr_array_b7f31::<*mut ValueNode, 2>::op_index(&raw mut inputs, i as usize) = raw_input;
            }
            i = i.wrapping_add(1);
        }
        CanonicalizeCommutative(&raw mut inputs);
        let hash = fast_hash_combine_usize_T_82::<2>(
            fast_hash_combine(base_hash_value_T_296_dce81(maglev_MaglevReducer_AddNewNodeOrGetEquivalent_op_245_c0694)),
            &raw mut inputs,
        ) as u32;
        let mut node = KnownNodeAspects::maglev_FindExpression_u32_T_693_fba23::<
            2,
            Float64Add,
            { NodeBase::opcode_of_Float64Add },
        >(Self::maglev_known_node_aspects_feed5(this), hash, &raw mut inputs);
        if !node.is_null() {
            return ReduceResult::new_Node_ptr(node as *mut Node);
        }
        node = NodeBase::New_Float64Add(Self::zone(this), inputs.__Cr_size_const_2ee19());
        Self::SetNodeInputsNoConversion_Float64Add_ptr(this, node, inputs);
        KnownNodeAspects::AddExpression::<Float64Add, { KnownNodeAspects_AddExpression_Float64Add_op }>(
            Self::maglev_known_node_aspects_feed5(this),
            hash,
            node,
        );
        ReduceResult::new_Node_ptr(Self::AttachExtraInfoAndAddToGraph_Float64Add(this, node) as *mut Node)
    }

    /// TODO(marja): When we have C++26, `inputs` can be std::span<ValueNode*>,
    /// since std::intializer_list can be converted to std::span.
    pub unsafe fn SetNodeInputsNoConversion_Float64Add_52b8(
        this: *mut Self,
        node: *mut Float64Add,
        inputs: initializer_list<*mut ValueNode>,
    ) {
        // Nodes with zero input count don't have kInputRepresentations defined.
        let mut i: i32 = 0;
        for input in rt::values(inputs.begin(), inputs.end()) {
            rt::check!(
                ValueRepresentationIs(
                    NodeBase::properties(&raw const (*input).base.base).value_representation(),
                    *__Cr_array_b7f31::<u8, 2>::op_index_const(
                        Float64BinaryNode_Float64Add_0_kInputRepresentations.p() as *const __Cr_array_b7f31<u8, 2>,
                        i as usize
                    )
                ),
                V8_Fatal,
                c"ValueRepresentationIs(input->properties().value_representation(), NodeT::kInputRepresentations[i])"
            );
            NodeBase::set_input(node as *mut NodeBase, i, input);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SetNodeInputsNoConversion_4efe(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        inputs: initializer_list<*mut ValueNode>,
    ) {
        // Nodes with zero input count don't have kInputRepresentations defined.
        let mut i: i32 = 0;
        for input in rt::values(inputs.begin(), inputs.end()) {
            rt::check!(
                ValueRepresentationIs(
                    NodeBase::properties(&raw const (*input).base.base).value_representation(),
                    *__Cr_array_b7f31::<u8, 1>::op_index_const(
                        LoadDataViewByteLength_kInputRepresentations.p() as *const __Cr_array_b7f31<u8, 1>,
                        i as usize
                    )
                ),
                V8_Fatal,
                c"ValueRepresentationIs(input->properties().value_representation(), NodeT::kInputRepresentations[i])"
            );
            NodeBase::set_input(node as *mut NodeBase, i, input);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn AttachExtraInfoAndAddToGraph_Float64Add(this: *mut Self, node: *mut Float64Add) -> *mut Float64Add {
        Self::maglev_AddInitializedNodeToGraph_Node_ptr_daab2(this, node as *mut Node);
        Self::maglev_MarkPossibleSideEffect_T_477_5a545::<Float64Add>(this, node);
        // MarkPossibleSideEffects coming from the base class.
        Self::maglev_MarkForInt32Truncation_T_493_3e253::<Float64Add, { NodeBase::opcode_of_Float64Add }, 0>(
            this, node,
        );
        node
    }
}

impl rt::Destroy for MaglevReducer_MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevReducer_MaglevGraphOptimizer) { MaglevReducer_MaglevGraphOptimizer::dtor(this) }
}
