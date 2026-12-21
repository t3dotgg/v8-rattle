// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-reducer-inl.h, src/maglev/maglev-reducer.h

use crate::lib::initializer_list::initializer_list;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_ir::{LoadDataViewByteLength, NodeBase, ValueNode};
use crate::src::maglev::maglev_reducer::{MaglevReducerMaglevGraphOptimizer, ReduceResult, return_if_abort};
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for MaglevReducerMaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevReducerMaglevGraphOptimizer) {
        MaglevReducerMaglevGraphOptimizer::destroy(&*this)
    }
}

impl MaglevReducerMaglevGraphOptimizer {
    /// Add a new node with a static set of inputs.
    pub unsafe fn add_new_node_float64_constant(
        &self,
        inputs: initializer_list<Ptr<ValueNode>>,
        args: Ptr<f64>,
    ) -> ReduceResult {
        // DCHECK_EQ(inputs.size(), NodeT::kInputCount);
        let node = NodeBase::make_usize_float64_constant(self.zone(), inputs.size(), args);
        return_if_abort!(self.set_node_inputs_3(node, inputs));
        ReduceResult::new(self.attach_extra_info_and_add_to_graph(node).cast())
    }

    /// Add a new node with a static set of inputs.
    pub unsafe fn add_new_node_no_input_conversion_load_data_view_byte_length(
        &self,
        inputs: initializer_list<Ptr<ValueNode>>,
    ) -> Ptr<LoadDataViewByteLength> {
        // DCHECK_EQ(inputs.size(), NodeT::kInputCount);
        if V8_FLAGS.maglev_cse.to_value() {
            let result = self.add_new_node_or_get_equivalent_load_data_view_byte_length(false, inputs);
            // Without input conversion, add_new_node_or_get_equivalent cannot bail out.
            // DCHECK(result.is_done_with_payload());
            return (*result.node()).cast_mut::<LoadDataViewByteLength>();
        }
        let node = NodeBase::make_usize::<
            LoadDataViewByteLength,
            0,
            { NodeBase::OPCODE_OF_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
            LoadDataViewByteLength,
        >(self.zone(), inputs.size());
        self.set_node_inputs_no_conversion(node, inputs);
        self.attach_extra_info_and_add_to_graph(node)
    }
}
