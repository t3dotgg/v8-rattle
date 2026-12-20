// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-typed-lowering.cc, src/compiler/js-typed-lowering.h
// What libv8.so has in another form than src/compiler/js_typed_lowering.rs, or alone.

use super::*;
use crate::lib::variant::{VariantBinaryOperationHint, get_3};

impl JSBinopReduction {
    #[inline]
    pub unsafe fn get_binary_operation_hint(this: *const Self, node: *mut Node) -> BinaryOperationHint {
        if Operator::value_input_count(Node::op(node)) == 2 {
            let p = embedded_hint_parameter_of(Node::op(node));
            return *get_3::<VariantBinaryOperationHint, BinaryOperationHint, 2>(EmbeddedHintParameter::hint(p));
        }
        let p = feedback_parameter_of(Node::op(node));
        JSHeapBroker::get_feedback_for_binary_operation(
            JSTypedLowering::broker((*this).lowering),
            FeedbackParameter::feedback(p),
        )
    }

    #[inline]
    pub unsafe fn get_compare_operation_hint(this: *const Self, node: *mut Node) -> CompareOperationHint {
        if Operator::value_input_count(Node::op(node)) == 2 {
            let p = embedded_hint_parameter_of(Node::op(node));
            *get_3::<VariantBinaryOperationHint, CompareOperationHint, 1>(EmbeddedHintParameter::hint(p))
        } else {
            let p = feedback_parameter_of(Node::op(node));
            JSHeapBroker::get_feedback_for_compare_operation(
                JSTypedLowering::broker((*this).lowering),
                FeedbackParameter::feedback(p),
            )
        }
    }
}

impl JSTypedLowering {
    pub unsafe fn reduce_js_bitwise_not(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::plain_primitive()) {
            // JSBitwiseNot(x) => number_bitwise_xor(to_int32(x), -1)
            let p = embedded_hint_parameter_of(Node::op(node));
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                1,
                JSGraph::smi_constant(Self::jsgraph(this), -1),
            );
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::bitwise_xor_binary_operation_hint(
                    Self::javascript(this),
                    *get_3::<VariantBinaryOperationHint, BinaryOperationHint, 2>(EmbeddedHintParameter::hint(p)),
                ),
            );
            let mut r = JSBinopReduction::new(this, node);
            JSBinopReduction::convert_inputs_to_number(&raw mut r);
            JSBinopReduction::convert_inputs_to_ui32(&raw mut r, Signedness::Signed, Signedness::Signed);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                JSBinopReduction::number_op(&raw mut r),
                Type::signed32(),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_decrement(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::plain_primitive()) {
            // JSDecrement(x) => number_subtract(ToNumber(x), 1)
            let p = embedded_hint_parameter_of(Node::op(node));
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                1,
                JSGraph::one_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::subtract_binary_operation_hint(
                    Self::javascript(this),
                    *get_3::<VariantBinaryOperationHint, BinaryOperationHint, 2>(EmbeddedHintParameter::hint(p)),
                ),
            );
            let mut r = JSBinopReduction::new(this, node);
            JSBinopReduction::convert_inputs_to_number(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                JSBinopReduction::number_op(&raw mut r),
                Type::number(),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_increment(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::plain_primitive()) {
            // JSIncrement(x) => NumberAdd(ToNumber(x), 1)
            let p = embedded_hint_parameter_of(Node::op(node));
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                1,
                JSGraph::one_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::add_binary_operation_hint(
                    Self::javascript(this),
                    *get_3::<VariantBinaryOperationHint, BinaryOperationHint, 2>(EmbeddedHintParameter::hint(p)),
                ),
            );
            let mut r = JSBinopReduction::new(this, node);
            JSBinopReduction::convert_inputs_to_number(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                JSBinopReduction::number_op(&raw mut r),
                Type::number(),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_negate(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::plain_primitive()) {
            // JSNegate(x) => number_multiply(ToNumber(x), -1)
            let p = embedded_hint_parameter_of(Node::op(node));
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                1,
                JSGraph::smi_constant(Self::jsgraph(this), -1),
            );
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::multiply_binary_operation_hint(
                    Self::javascript(this),
                    *get_3::<VariantBinaryOperationHint, BinaryOperationHint, 2>(EmbeddedHintParameter::hint(p)),
                ),
            );
            let mut r = JSBinopReduction::new(this, node);
            JSBinopReduction::convert_inputs_to_number(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                JSBinopReduction::number_op(&raw mut r),
                Type::number(),
            );
        }
        Reducer::no_change()
    }
}
