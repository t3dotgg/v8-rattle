// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-reducer-inl.h, src/maglev/maglev-reducer.h

use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::check;
use crate::src::common::operation::Operation;
use crate::src::copies::base::hashing::hash_value_v_opcode;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_cse::{canonicalize_commutative, fast_hash_combine_2, fast_hash_combine_with_inputs};
use crate::src::maglev::maglev_ir::{
    FLOAT64_BINARY_NODE_INPUT_REPRESENTATIONS_FLOAT64_ADD, Float64Add, Float64BinaryNode, Float64Constant,
    LoadDataViewByteLength, Node, NodeBase, ValueNode, ValueRepresentation, value_representation_is,
};
use crate::src::maglev::maglev_known_node_aspects::{
    ADD_EXPRESSION_OP_FLOAT64_ADD, ADD_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH,
    FIND_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH, KnownNodeAspects,
};
use crate::src::maglev::maglev_reducer::{
    ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_FLOAT64_ADD, ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_LOAD_DATA_VIEW_BYTE_LENGTH,
    MaglevReducerMaglevGraphOptimizer, ReduceResult, get_value_or_abort, return_if_abort,
};

impl rt::Destroy for MaglevReducerMaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevReducerMaglevGraphOptimizer) { MaglevReducerMaglevGraphOptimizer::destroy(this) }
}

impl MaglevReducerMaglevGraphOptimizer {
    /// Add a new node with a static set of inputs.
    pub unsafe fn add_new_node_float64_constant(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut f64,
    ) -> ReduceResult {
        let node = NodeBase::make_usize_3::<*mut f64, Float64Constant, f64, 0>(Self::zone(this), inputs.size(), args);
        return_if_abort!(Self::set_node_inputs_2::<Float64Constant>(this, node, inputs));
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph::<Float64Constant>(this, node) as *mut Node)
    }

    /// Add a new node with a static set of inputs.
    pub unsafe fn add_new_node_no_input_conversion_float64_add(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut Float64Add {
        if (*V8_FLAGS.p()).maglev_cse.to_bool() {
            let result = Self::add_new_node_or_get_equivalent_float64_add(this, false, inputs);
            // Without input conversion, AddNewNodeOrGetEquivalent cannot bail out.
            return NodeBase::cast::<Float64Add>(result.base.node() as *mut NodeBase);
        }
        let node = NodeBase::make_usize::<Float64Add>(Self::zone(this), inputs.size());
        Self::set_node_inputs_no_conversion_value_node_ptr_initializer_list_2::<
            Float64Add,
            Float64BinaryNode<Float64Add, { Operation::Add as u8 }>,
        >(this, node, inputs);
        Self::attach_extra_info_and_add_to_graph_4::<Float64Add>(this, node)
    }

    pub unsafe fn add_new_node_no_input_conversion_load_data_view_byte_length(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut LoadDataViewByteLength {
        if (*V8_FLAGS.p()).maglev_cse.to_bool() {
            let result = Self::add_new_node_or_get_equivalent_9::<
                LoadDataViewByteLength,
                { ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
                { NodeBase::OPCODE_OF_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
                { FIND_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
                { ADD_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
            >(this, false, inputs);
            // Without input conversion, AddNewNodeOrGetEquivalent cannot bail out.
            return NodeBase::cast::<LoadDataViewByteLength>(result.base.node() as *mut NodeBase);
        }
        let node = NodeBase::make_usize::<LoadDataViewByteLength>(Self::zone(this), inputs.size());
        Self::set_node_inputs_no_conversion_value_node_ptr_initializer_list::<LoadDataViewByteLength>(
            this, node, inputs,
        );
        Self::attach_extra_info_and_add_to_graph::<LoadDataViewByteLength>(this, node)
    }

    pub unsafe fn add_new_node_or_get_equivalent_float64_add(
        this: *mut Self,
        convert_inputs: bool,
        raw_inputs: initializer_list<*mut ValueNode>,
    ) -> ReduceResult {
        let mut inputs = rt::room!(array<*mut ValueNode, 2>);
        // Nodes with zero input count don't have kInputRepresentations defined.
        let mut i: i32 = 0;
        for raw_input in rt::values(raw_inputs.begin(), raw_inputs.end()) {
            if convert_inputs {
                get_value_or_abort!(
                    *array::<*mut ValueNode, 2>::index(&raw mut inputs, i as usize),
                    Self::convert_input_to(
                        this,
                        raw_input,
                        *array::<ValueRepresentation, 2>::index_const(
                            FLOAT64_BINARY_NODE_INPUT_REPRESENTATIONS_FLOAT64_ADD.p()
                                as *const array<ValueRepresentation, 2>,
                            i as usize
                        )
                    )
                );
            } else {
                check!(value_representation_is(NodeBase::properties(&raw const (*raw_input).base.base).value_representation(), *array::<ValueRepresentation, 2>::index_const(FLOAT64_BINARY_NODE_INPUT_REPRESENTATIONS_FLOAT64_ADD.p() as *const array<ValueRepresentation, 2>, i as usize)), c"ValueRepresentationIs( raw_input->properties().value_representation(), NodeT::kInputRepresentations[i])");
                *array::<*mut ValueNode, 2>::index(&raw mut inputs, i as usize) = raw_input;
            }
            i = i.wrapping_add(1);
        }
        canonicalize_commutative(&raw mut inputs);
        let hash = fast_hash_combine_with_inputs::<array<*mut ValueNode, 2>>(
            fast_hash_combine_2(hash_value_v_opcode(ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_FLOAT64_ADD)),
            &raw mut inputs,
        ) as u32;
        let mut node = KnownNodeAspects::find_expression::<2, Float64Add, { NodeBase::OPCODE_OF_FLOAT64_ADD as u16 }>(
            Self::known_node_aspects(this),
            hash,
            &raw mut inputs,
        );
        if !node.is_null() {
            return ReduceResult::new(node as *mut Node);
        }
        node = NodeBase::make_usize::<Float64Add>(Self::zone(this), inputs.size());
        Self::set_node_inputs_no_conversion_value_node_ptr_array::<
            Float64Add,
            Float64BinaryNode<Float64Add, { Operation::Add as u8 }>,
        >(this, node, inputs);
        KnownNodeAspects::add_expression::<Float64Add, { ADD_EXPRESSION_OP_FLOAT64_ADD as u16 }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph_4::<Float64Add>(this, node) as *mut Node)
    }
}
