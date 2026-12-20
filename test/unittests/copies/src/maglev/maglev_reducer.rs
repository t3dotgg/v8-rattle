// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-reducer-inl.h, src/maglev/maglev-reducer.h

use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::check;
use crate::src::common::operation::Operation;
use crate::src::copies::base::hashing::hash_value_value_opcode;
use crate::src::copies::maglev::maglev_known_node_aspects::{
    ADD_EXPRESSION_OP_FLOAT64_ADD, ADD_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH,
    FIND_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_cse::{canonicalize_commutative, fast_hash_combine_2, fast_hash_combine_with_inputs};
use crate::src::maglev::maglev_ir::{
    FLOAT64_BINARY_NODE_INPUT_REPRESENTATIONS_FLOAT64_ADD, Float64Add, Float64BinaryNode, LoadDataViewByteLength, Node,
    NodeBase, ValueNode, ValueRepresentation, value_representation_is,
};
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects;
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
        // DCHECK_EQ(inputs.size(), NodeT::kInputCount);
        let node = NodeBase::make_usize_float64_constant(Self::zone(this), inputs.size(), args);
        return_if_abort!(Self::set_node_inputs_3(this, node, inputs));
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph(this, node) as *mut Node)
    }

    /// Add a new node with a static set of inputs.
    pub unsafe fn add_new_node_no_input_conversion_float64_add(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut Float64Add {
        // DCHECK_EQ(inputs.size(), NodeT::kInputCount);
        if V8_FLAGS.maglev_cse.to_value() {
            let result = Self::add_new_node_or_get_equivalent_float64_add(this, false, inputs);
            // Without input conversion, AddNewNodeOrGetEquivalent cannot bail out.
            // DCHECK(result.is_done_with_payload());
            return NodeBase::cast_mut::<Float64Add>(result.base.node() as *mut NodeBase);
        }
        let node = NodeBase::make_usize::<
            Float64Add,
            0,
            { NodeBase::OPCODE_OF_FLOAT64_ADD as u16 },
            Float64BinaryNode<Float64Add, { Operation::Add as u8 }>,
        >(Self::zone(this), inputs.size());
        Self::set_node_inputs_no_conversion_initializer_list_2::<
            _,
            Float64BinaryNode<Float64Add, { Operation::Add as u8 }>,
        >(this, node, inputs);
        Self::attach_extra_info_and_add_to_graph_5(this, node)
    }

    pub unsafe fn add_new_node_no_input_conversion_load_data_view_byte_length(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut LoadDataViewByteLength {
        // DCHECK_EQ(inputs.size(), NodeT::kInputCount);
        if V8_FLAGS.maglev_cse.to_value() {
            let result = Self::add_new_node_or_get_equivalent_6::<
                LoadDataViewByteLength,
                { ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
                { NodeBase::OPCODE_OF_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
                { FIND_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
                { ADD_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
            >(this, false, inputs);
            // Without input conversion, AddNewNodeOrGetEquivalent cannot bail out.
            // DCHECK(result.is_done_with_payload());
            return NodeBase::cast_mut::<LoadDataViewByteLength>(result.base.node() as *mut NodeBase);
        }
        let node = NodeBase::make_usize::<
            LoadDataViewByteLength,
            0,
            { NodeBase::OPCODE_OF_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
            LoadDataViewByteLength,
        >(Self::zone(this), inputs.size());
        Self::set_node_inputs_no_conversion_initializer_list(this, node, inputs);
        Self::attach_extra_info_and_add_to_graph(this, node)
    }

    pub unsafe fn add_new_node_or_get_equivalent_float64_add(
        this: *mut Self,
        convert_inputs: bool,
        raw_inputs: initializer_list<*mut ValueNode>,
    ) -> ReduceResult {
        // DCHECK(v8_flags.maglev_cse);
        let mut inputs = rt::room!(array<*mut ValueNode, 2>);
        // Nodes with zero input count don't have kInputRepresentations defined.
        let mut i: i32 = 0;
        for raw_input in rt::values(raw_inputs.begin(), raw_inputs.end()) {
            if convert_inputs {
                get_value_or_abort!(
                    *array::index_mut(&raw mut inputs, i as usize),
                    Self::convert_input_to(
                        this,
                        raw_input,
                        *array::index(
                            FLOAT64_BINARY_NODE_INPUT_REPRESENTATIONS_FLOAT64_ADD.p()
                                as *const array<ValueRepresentation, 2>,
                            i as usize
                        )
                    ),
                    ValueNode
                );
            } else {
                check!(value_representation_is(NodeBase::properties(&raw const (*raw_input).base.base).value_representation(), *array::index(FLOAT64_BINARY_NODE_INPUT_REPRESENTATIONS_FLOAT64_ADD.p() as *const array<ValueRepresentation, 2>, i as usize)), c"ValueRepresentationIs( raw_input->properties().value_representation(), NodeT::kInputRepresentations[i])");
                *array::index_mut(&raw mut inputs, i as usize) = raw_input;
            }
            i = i.wrapping_add(1);
        }
        canonicalize_commutative(&raw mut inputs);
        let hash = fast_hash_combine_with_inputs(
            fast_hash_combine_2(hash_value_value_opcode(ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_FLOAT64_ADD)),
            &raw mut inputs,
        ) as u32;
        let mut node = KnownNodeAspects::find_expression::<Float64Add, _, { NodeBase::OPCODE_OF_FLOAT64_ADD as u16 }>(
            Self::known_node_aspects(this),
            hash,
            &raw mut inputs,
        );
        if !node.is_null() {
            return ReduceResult::new(node as *mut Node);
        }
        node = NodeBase::make_usize::<
            Float64Add,
            0,
            { NodeBase::OPCODE_OF_FLOAT64_ADD as u16 },
            Float64BinaryNode<Float64Add, { Operation::Add as u8 }>,
        >(Self::zone(this), inputs.size());
        Self::set_node_inputs_no_conversion_array::<_, Float64BinaryNode<Float64Add, { Operation::Add as u8 }>>(
            this, node, inputs,
        );
        // DCHECK_EQ(node->options(), std::tuple{std::forward<Args>(args)...});
        KnownNodeAspects::add_expression::<_, { ADD_EXPRESSION_OP_FLOAT64_ADD as u16 }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph_5(this, node) as *mut Node)
    }
}
