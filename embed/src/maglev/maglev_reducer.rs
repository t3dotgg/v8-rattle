// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-reducer-inl.h, src/maglev/maglev-reducer.h
// What libv8.so has in another form than src/maglev/maglev_reducer.rs, or alone.

use super::*;
use crate::lib::tuple::{TupleAssertConditionMoveDeoptimizeReason, TupleRegisterMove, __tuple_leaf};
use crate::src::copies::lib::tuple::{TupleAssertConditionDeoptimizeReason, TupleRegisterNodeType};

impl<BaseT: Copy, T: Copy>
    MaglevReducer<BaseT, MaglevReducerLazyDeoptFrameScope<BaseT, T>, MaglevReducerEagerDeoptFrameScope<BaseT, T>, T>
{
    pub unsafe fn add_new_node_with_2_args<Args0: Copy, Args1: Copy>(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut AssertCondition,
        args_2: *mut DeoptimizeReason,
    ) -> ReduceResult
    where
        BaseT: KnownNodeAspects + GetDeoptFrameForEagerDeopt + IsTracing + MarkPossibleSideEffect<CheckInt32Condition>,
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
        *mut AssertCondition:
            ForwardAsTuple<*mut DeoptimizeReason, TupleAssertConditionMoveDeoptimizeReason, Args0, Args1>,
    {
        if V8_FLAGS.maglev_cse.to_value() {
            return Self::add_new_node_or_get_equivalent_with_2_args_check_int32_condition::<Args0, Args1>(
                this, true, inputs, args, args_2,
            );
        }
        let node = NodeBase::make_usize_with_2_args::<
            CheckInt32Condition,
            Args0,
            Args1,
            _,
            _,
            56,
            { NodeBase::OPCODE_OF_CHECK_INT32_CONDITION as u16 },
            CheckInt32Condition,
        >(Self::zone(this), inputs.size(), args, args_2);
        return_if_abort!(Self::set_node_inputs::<CheckInt32Condition, CheckInt32Condition>(this, node, inputs));
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph_3::<CheckInt32Condition>(this, node) as *mut Node)
    }

    pub unsafe fn add_new_node_or_get_equivalent_with_2_args_check_int32_condition<Args0: Copy, Args1: Copy>(
        this: *mut Self,
        convert_inputs: bool,
        raw_inputs: initializer_list<*mut ValueNode>,
        args: *mut AssertCondition,
        args_2: *mut DeoptimizeReason,
    ) -> ReduceResult
    where
        BaseT: KnownNodeAspects + GetDeoptFrameForEagerDeopt + IsTracing + MarkPossibleSideEffect<CheckInt32Condition>,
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
        *mut AssertCondition:
            ForwardAsTuple<*mut DeoptimizeReason, TupleAssertConditionMoveDeoptimizeReason, Args0, Args1>,
    {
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
                            CHECK_INT32_CONDITION_INPUT_REPRESENTATIONS.p() as *const array<ValueRepresentation, 2>,
                            i as usize
                        )
                    ),
                    ValueNode
                );
            } else {
                check!(value_representation_is(NodeBase::properties(&raw const (*raw_input).base.base).value_representation(), *array::index(CHECK_INT32_CONDITION_INPUT_REPRESENTATIONS.p() as *const array<ValueRepresentation, 2>, i as usize)), c"ValueRepresentationIs( raw_input->properties().value_representation(), NodeT::kInputRepresentations[i])");
                *array::index_mut(&raw mut inputs, i as usize) = raw_input;
            }
            i = i.wrapping_add(1);
        }
        let hash = fast_hash_combine_with_inputs(
            fast_hash_combine_usize_2(
                hash_value_value_opcode(ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_CHECK_INT32_CONDITION),
                args,
                args_2,
            ),
            &raw mut inputs,
        ) as u32;
        let mut node = maglev_known_node_aspects::KnownNodeAspects::find_expression_with_2_args::<
            CheckInt32Condition,
            Args0,
            Args1,
            array<*mut ValueNode, 2>,
            *mut AssertCondition,
            *mut DeoptimizeReason,
            { NodeBase::OPCODE_OF_CHECK_INT32_CONDITION as u16 },
            TupleAssertConditionDeoptimizeReason,
            TupleAssertConditionMoveDeoptimizeReason,
        >(Self::known_node_aspects(this), hash, &raw mut inputs, args, args_2);
        if !node.is_null() {
            return ReduceResult::new(node as *mut Node);
        }
        node = NodeBase::make_usize_with_2_args::<
            CheckInt32Condition,
            Args0,
            Args1,
            _,
            _,
            56,
            { NodeBase::OPCODE_OF_CHECK_INT32_CONDITION as u16 },
            CheckInt32Condition,
        >(Self::zone(this), inputs.size(), args, args_2);
        Self::set_node_inputs_no_conversion_array::<_, CheckInt32Condition>(this, node, inputs);
        maglev_known_node_aspects::KnownNodeAspects::add_expression::<
            _,
            { ADD_EXPRESSION_OP_CHECK_INT32_CONDITION as u16 },
        >(Self::known_node_aspects(this), hash, node);
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph_3::<CheckInt32Condition>(this, node) as *mut Node)
    }
}

impl MaglevReducerMaglevGraphBuilder {
    pub unsafe fn add_new_node_ref_deoptimize_reason<
        NodeT: Copy,
        T: Copy,
        const N: u16,
        const M: u16,
        U: Copy,
        const K: usize,
        const L: u16,
    >(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut T,
        args_2: *mut DeoptimizeReason,
    ) -> ReduceResult
    where
        NodeT: InputRepresentations + Options<U> + HasProperties + NewWithNativeContext<T, DeoptimizeReason>,
        usize: FastHashCombine<T, DeoptimizeReason, *mut T, *mut DeoptimizeReason>,
        *const U: Eq<
                *const tuple_2<
                    *mut T,
                    *mut DeoptimizeReason,
                    __tuple_leaf<0, *mut T>,
                    __tuple_leaf<1, *mut DeoptimizeReason>,
                >,
                (),
            >,
    {
        if V8_FLAGS.maglev_cse.to_value() {
            return Self::add_new_node_or_get_equivalent_with_2_args::<NodeT, *mut T, _, _, N, M, U, K, L>(
                this, true, inputs, args, args_2,
            );
        }
        let node = NodeBase::make_usize_with_2_args::<NodeT, *mut T, *mut DeoptimizeReason, _, _, K, M, NodeT>(
            Self::zone(this),
            inputs.size(),
            args,
            args_2,
        );
        return_if_abort!(Self::set_node_inputs_2::<_, { UseReprHintRecording::Record as i32 }, NodeT>(
            this, node, inputs
        ));
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph_3(this, node) as *mut Node)
    }

    pub unsafe fn add_new_node_ref_2<
        NodeT: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        const N: u16,
        const M: u16,
        const K: u16,
        V: Copy,
        const L: u16,
    >(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut T,
        args_2: *mut U,
    ) -> ReduceResult
    where
        NodeT: InputRepresentations + Options<V> + HasProperties + NewWithNativeContext<T, U>,
        usize: FastHashCombine<T, U, *mut T, Args1>,
        *const V: maglev_known_node_aspects::Eq<T, U>,
        *mut T: ForwardAsTuple<
                *mut U,
                tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
                *mut T,
                Args1,
            >,
    {
        if V8_FLAGS.maglev_cse.to_value() {
            return Self::add_new_node_or_get_equivalent_value_node::<NodeT, Args1, _, _, N, M, K, V, L>(
                this, true, inputs, args, args_2,
            );
        }
        let node = NodeBase::make_usize_with_2_args::<NodeT, *mut T, Args1, _, _, 0, M, NodeT>(
            Self::zone(this),
            inputs.size(),
            args,
            args_2,
        );
        return_if_abort!(Self::set_node_inputs_2::<_, { UseReprHintRecording::Record as i32 }, NodeT>(
            this, node, inputs
        ));
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph_2(this, node) as *mut Node)
    }

    pub unsafe fn add_new_node_no_input_conversion_initial_value<Args0: Copy, Args1: Copy>(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut bytecode_register::Register,
        args_2: *mut NodeType,
    ) -> *mut InitialValue
    where
        *mut bytecode_register::Register: ForwardAsTuple<*mut NodeType, TupleRegisterMove, Args0, Args1>,
    {
        if V8_FLAGS.maglev_cse.to_value() {
            let result = Self::add_new_node_or_get_equivalent_with_2_args_initial_value::<Args0, Args1>(
                this, false, inputs, args, args_2,
            );
            // Without input conversion, AddNewNodeOrGetEquivalent cannot bail out.
            return NodeBase::cast_mut::<InitialValue>(result.base.node() as *mut NodeBase);
        }
        let node = NodeBase::make_usize_with_2_args::<
            InitialValue,
            Args0,
            Args1,
            _,
            _,
            0,
            { NodeBase::OPCODE_OF_INITIAL_VALUE as u16 },
            NodeBase,
        >(Self::zone(this), inputs.size(), args, args_2);
        Self::attach_extra_info_and_add_to_graph(this, node)
    }

    pub unsafe fn add_new_node_or_get_equivalent_with_2_args<
        NodeT: Copy,
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        const N: u16,
        const M: u16,
        U: Copy,
        const K: usize,
        const L: u16,
    >(
        this: *mut Self,
        convert_inputs: bool,
        raw_inputs: initializer_list<*mut ValueNode>,
        args: *mut T,
        args_2: *mut DeoptimizeReason,
    ) -> ReduceResult
    where
        NodeT: InputRepresentations + Options<U> + HasProperties + NewWithNativeContext<T, DeoptimizeReason>,
        usize: FastHashCombine<T, DeoptimizeReason, Args0, Args1>,
        *const U: Eq<
                *const tuple_2<
                    *mut T,
                    *mut DeoptimizeReason,
                    __tuple_leaf<0, *mut T>,
                    __tuple_leaf<1, *mut DeoptimizeReason>,
                >,
                (),
            >,
        *mut T: ForwardAsTuple<
                *mut DeoptimizeReason,
                tuple_2<*mut T, *mut DeoptimizeReason, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut DeoptimizeReason>>,
                Args0,
                Args1,
            >,
    {
        let mut inputs = rt::room!(array<*mut ValueNode, 1>);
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
                            <NodeT as InputRepresentations>::value().p() as *const array<ValueRepresentation, 1>,
                            i as usize
                        )
                    ),
                    ValueNode
                );
            } else {
                check!(value_representation_is(NodeBase::properties(&raw const (*raw_input).base.base).value_representation(), *array::index(<NodeT as InputRepresentations>::value().p() as *const array<ValueRepresentation, 1>, i as usize)), c"ValueRepresentationIs( raw_input->properties().value_representation(), NodeT::kInputRepresentations[i])");
                *array::index_mut(&raw mut inputs, i as usize) = raw_input;
            }
            i = i.wrapping_add(1);
        }
        let hash = fast_hash_combine_with_inputs(
            <usize as FastHashCombine<T, DeoptimizeReason, Args0, Args1>>::fast_hash_combine(
                hash_value_value_opcode(Opcode::from_raw(N)),
                args,
                args_2,
            ),
            &raw mut inputs,
        ) as u32;
        let mut node = maglev_known_node_aspects::KnownNodeAspects::find_expression_with_2_args::<
            NodeT,
            Args0,
            Args1,
            _,
            _,
            _,
            M,
            U,
            tuple_2<*mut T, *mut DeoptimizeReason, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut DeoptimizeReason>>,
        >(Self::known_node_aspects(this), hash, &raw mut inputs, args, args_2);
        if !node.is_null() {
            return ReduceResult::new(node as *mut Node);
        }
        node = NodeBase::make_usize_with_2_args::<NodeT, Args0, Args1, _, _, K, M, NodeT>(
            Self::zone(this),
            inputs.size(),
            args,
            args_2,
        );
        Self::set_node_inputs_no_conversion::<_, NodeT>(this, node, inputs);
        maglev_known_node_aspects::KnownNodeAspects::add_expression::<_, L>(Self::known_node_aspects(this), hash, node);
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph_3(this, node) as *mut Node)
    }

    pub unsafe fn add_new_node_or_get_equivalent_with_2_args_initial_value<Args0: Copy, Args1: Copy>(
        this: *mut Self,
        convert_inputs: bool,
        raw_inputs: initializer_list<*mut ValueNode>,
        args: *mut bytecode_register::Register,
        args_2: *mut NodeType,
    ) -> ReduceResult
    where
        *mut bytecode_register::Register: ForwardAsTuple<*mut NodeType, TupleRegisterMove, Args0, Args1>,
    {
        rt::local!(inputs, array_0_2<*mut ValueNode>);
        // Nodes with zero input count don't have kInputRepresentations defined.
        let hash = fast_hash_combine_with_inputs(
            fast_hash_combine_usize_3(
                hash_value_value_opcode(ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_INITIAL_VALUE),
                args,
                args_2,
            ),
            inputs,
        ) as u32;
        let mut node = maglev_known_node_aspects::KnownNodeAspects::find_expression_with_2_args::<
            InitialValue,
            Args0,
            Args1,
            array_0_2<*mut ValueNode>,
            *mut bytecode_register::Register,
            *mut NodeType,
            { NodeBase::OPCODE_OF_INITIAL_VALUE as u16 },
            TupleRegisterNodeType,
            TupleRegisterMove,
        >(Self::known_node_aspects(this), hash, inputs, args, args_2);
        if !node.is_null() {
            return ReduceResult::new(node as *mut Node);
        }
        node = NodeBase::make_usize_with_2_args::<
            InitialValue,
            Args0,
            Args1,
            _,
            _,
            0,
            { NodeBase::OPCODE_OF_INITIAL_VALUE as u16 },
            NodeBase,
        >(Self::zone(this), (*inputs).size(), args, args_2);
        maglev_known_node_aspects::KnownNodeAspects::add_expression::<_, { ADD_EXPRESSION_OP_INITIAL_VALUE as u16 }>(
            Self::known_node_aspects(this),
            hash,
            node,
        );
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph(this, node) as *mut Node)
    }

    pub unsafe fn add_new_node_or_get_equivalent_value_node<
        NodeT: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        const N: u16,
        const M: u16,
        const K: u16,
        V: Copy,
        const L: u16,
    >(
        this: *mut Self,
        convert_inputs: bool,
        raw_inputs: initializer_list<*mut ValueNode>,
        args: *mut T,
        args_2: *mut U,
    ) -> ReduceResult
    where
        NodeT: InputRepresentations + Options<V> + HasProperties + NewWithNativeContext<T, U>,
        usize: FastHashCombine<T, U, *mut T, Args1>,
        *const V: maglev_known_node_aspects::Eq<T, U>,
        *mut T: ForwardAsTuple<
                *mut U,
                tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
                *mut T,
                Args1,
            >,
    {
        let mut inputs = rt::room!(array<*mut ValueNode, 1>);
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
                            <NodeT as InputRepresentations>::value().p() as *const array<ValueRepresentation, 1>,
                            i as usize
                        )
                    ),
                    ValueNode
                );
            } else {
                check!(value_representation_is(NodeBase::properties(&raw const (*raw_input).base.base).value_representation(), *array::index(<NodeT as InputRepresentations>::value().p() as *const array<ValueRepresentation, 1>, i as usize)), c"ValueRepresentationIs( raw_input->properties().value_representation(), NodeT::kInputRepresentations[i])");
                *array::index_mut(&raw mut inputs, i as usize) = raw_input;
            }
            i = i.wrapping_add(1);
        }
        let hash = fast_hash_combine_with_inputs(
            <usize as FastHashCombine<T, U, *mut T, Args1>>::fast_hash_combine(
                hash_value_value_opcode(Opcode::from_raw(N)),
                args,
                args_2,
            ),
            &raw mut inputs,
        ) as u32;
        let mut node = maglev_known_node_aspects::KnownNodeAspects::find_expression_ref::<NodeT, Args1, _, _, M, K, V>(
            Self::known_node_aspects(this),
            hash,
            &raw mut inputs,
            args,
            args_2,
        );
        if !node.is_null() {
            return ReduceResult::new(node as *mut Node);
        }
        node = NodeBase::make_usize_with_2_args::<NodeT, *mut T, Args1, _, _, 0, M, NodeT>(
            Self::zone(this),
            inputs.size(),
            args,
            args_2,
        );
        Self::set_node_inputs_no_conversion::<_, NodeT>(this, node, inputs);
        maglev_known_node_aspects::KnownNodeAspects::add_expression::<_, L>(Self::known_node_aspects(this), hash, node);
        ReduceResult::new(Self::attach_extra_info_and_add_to_graph_2(this, node) as *mut Node)
    }
}

impl<Args0: Copy, Args1: Copy>
    AddNewNodeNoInputConversionWith2Args<bytecode_register::Register, NodeType, InitialValue, Args0, Args1>
    for MaglevReducerMaglevGraphBuilder
where
    *mut bytecode_register::Register: ForwardAsTuple<*mut NodeType, TupleRegisterMove, Args0, Args1>,
{
    #[inline(always)]
    unsafe fn add_new_node_no_input_conversion(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut bytecode_register::Register,
        args_2: *mut NodeType,
    ) -> *mut InitialValue {
        MaglevReducerMaglevGraphBuilder::add_new_node_no_input_conversion_initial_value::<Args0, Args1>(
            this, inputs, args, args_2,
        )
    }
}
