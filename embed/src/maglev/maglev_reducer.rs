// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-reducer-inl.h, src/maglev/maglev-reducer.h
// What libv8.so has in another form than src/maglev/maglev_reducer.rs, or alone.

use super::*;

impl<BaseT: Copy, T: Copy>
    MaglevReducer<BaseT, MaglevReducerLazyDeoptFrameScope<BaseT, T>, MaglevReducerEagerDeoptFrameScope<BaseT, T>, T>
{
    pub unsafe fn add_new_node_value_node_2<
        U: Copy,
        NodeT: Copy,
        Args0: Copy,
        const N: u16,
        const M: u16,
        const K: u16,
    >(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut U,
    ) -> ReduceResult
    where
        Self: AddNewNodeOrGetEquivalent<U, NodeT, Args0, N, M, K>
            + EmitUnconditionalDeopt
            + maglev_graph_builder::AddNewNodeNoInputConversion<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + maglev_graph_builder::AddNewNodeNoInputConversion<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + maglev_graph_builder::AddNewNodeNoInputConversion<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + maglev_graph_builder::AddNewNodeNoInputConversion<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + maglev_graph_builder::AddNewNodeNoInputConversion<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + GetInt32
            + GetFloat64ForToNumber
            + GetHoleyFloat64ForToNumber,
        NodeBase: AllocateWithArgs<*mut U, NodeT, Args0, 0>,
        NodeT: InputRepresentations,
        BaseT: GetDeoptFrameForEagerDeopt + IsTracing + MarkPossibleSideEffect<NodeT> + KnownNodeAspects,
    {
        if V8_FLAGS.maglev_cse.to_bool() {
            return <Self as AddNewNodeOrGetEquivalent<U, NodeT, Args0, N, M, K>>::add_new_node_or_get_equivalent(
                this, true, inputs, args,
            );
        }
        let node = NodeBase::make_usize_3::<*mut U, NodeT, Args0, 0>(Self::zone(this), inputs.size(), args);
        return_if_abort!(Self::set_node_inputs::<NodeT, { UseReprHintRecording::Record as i32 }, NodeT>(
            this, node, inputs
        ));
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph_3::<NodeT>(this, node) as *mut Node)
    }

    pub unsafe fn set_node_inputs_2<NodeT: Copy, U: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        inputs: initializer_list<*mut ValueNode>,
    ) -> ReduceResult
    where
        BaseT: KnownNodeAspects,
        Self: EmitUnconditionalDeopt
            + maglev_graph_builder::AddNewNodeNoInputConversion<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + maglev_graph_builder::AddNewNodeNoInputConversion<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + maglev_graph_builder::AddNewNodeNoInputConversion<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + maglev_graph_builder::AddNewNodeNoInputConversion<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + maglev_graph_builder::AddNewNodeNoInputConversion<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + GetInt32
            + GetFloat64ForToNumber
            + GetHoleyFloat64ForToNumber,
        U: InputRepresentations_2,
    {
        // Nodes with zero input count don't have kInputRepresentations defined.
        let mut i: i32 = 0;
        for input in rt::values(inputs.begin(), inputs.end()) {
            let mut converted = std::ptr::null_mut::<ValueNode>();
            get_value_or_abort!(
                converted,
                Self::convert_input_to(
                    this,
                    input,
                    *array::<ValueRepresentation, 2>::index(
                        <U as InputRepresentations_2>::value().p() as *const array<ValueRepresentation, 2>,
                        i as usize
                    )
                )
            );
            NodeBase::set_input(node as *mut NodeBase, i, converted);
            i = i.wrapping_add(1);
        }
        ReduceResult::done()
    }
}
