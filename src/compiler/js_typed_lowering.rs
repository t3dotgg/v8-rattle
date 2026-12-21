// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-typed-lowering.cc, src/compiler/js-typed-lowering.h

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_promise::PromiseState;
use crate::lib::functional::{__policy_storage, function, function_3, function_6};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseFnFunction_21, optional};
use crate::lib::variant::get_3;
use crate::src::ast::modules::{CellIndexKind, SourceTextModuleDescriptor};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::base::flags::{BytecodeGraphBuilderFlags, Flags};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::code_factory::CodeFactory;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::{Int32T, PHI_MACHINE_REPRESENTATION_OF_OBJECT, SloppyTNode, TNode, Word32T};
use crate::src::common::globals::{
    AllocationType, ArgvMode, BranchHint, ConvertReceiverMode, MAX_SAFE_INTEGER, PLACEHOLDER_DISPATCH_HANDLE_STATIC,
    StubCallMode, is_sloppy, js_parameter_count, kJSArgcReceiverSlots,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::allocation_builder::AllocationBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState, projection_index_of};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_assembler::{GraphAssemblerLabel, IfBuilder0, IfBuilder1, JSGraphAssembler};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    FeedbackCellRef, MapRef, OptionalJSFunctionRef, OptionalSharedFunctionInfoRef, PropertyCellRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_operator::{
    ForInMode, JSBinaryOpNode, JSCallNode, JSCallOrConstructNode, JSConstructNode, JSCreateClosureNode,
    JSForInNextNode, JSForInPrepareNode, JSLoadNamedNode, JSOperatorBuilder, call_forward_varargs_parameters_of,
    construct_forward_varargs_parameters_of, context_access_of, embedded_hint_parameter_of, feedback_parameter_of,
    generator_store_value_count_of, named_access_of, restore_register_index_of,
};
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectBinopMatcher, HeapObjectMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, OperatorProperty, bitor, op_parameter};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{
    BigIntOperationHint, FieldAccess, NumberOperationHint, SimplifiedOperatorBuilder, feedback_cell_of, field_access_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::heap::factory::Factory;
use crate::src::objects::contexts::{Context, ContextCellState, ContextField};
use crate::src::objects::function_kind::is_class_constructor;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::{
    AsyncResumeTask, AsyncResumeTaskKind, ObjectTraitsAsyncResumeTask, ObjectTraitsMicrotask,
};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::string::{ConsString, String};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint, StringAddFlags};
use crate::src::objects::union::Number;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_ge};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::kDontAdaptArgumentsSentinel};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Signedness {
    Signed,
    Unsigned,
}

/// Lowers JS-level operators to simplified operators based on types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering {
    pub base: AdvancedReducer,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub empty_string_type: Type,
    pub pointer_comparable_type: Type,
    pub type_cache: Ptr<TypeCache>,
}

rt::derives!(JSTypedLowering, base: AdvancedReducer);

impl JSTypedLowering {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"JSTypedLowering".p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringVtable {
    pub destroy: unsafe fn(*mut JSTypedLowering),
    pub delete: unsafe fn(*mut JSTypedLowering),
    pub reducer_name: unsafe fn(*const JSTypedLowering) -> *const i8,
    pub finalize: unsafe fn(*mut JSTypedLowering),
    pub reduce: unsafe fn(*mut JSTypedLowering, *mut Node) -> Reduction,
}

pub static JS_TYPED_LOWERING_VTABLE: rt::Const<(rt::VTable<JSTypedLoweringVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// A helper class to simplify the process of reducing a single binop node with a
/// JSOperator. This class manages the rewriting of context, control, and effect
/// dependencies during lowering of a binop and contains numerous helper
/// functions for matching the types of inputs to an operation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBinopReduction {
    /// The containing lowering instance.
    pub lowering: Ptr<JSTypedLowering>,
    /// The original node.
    pub node: Ptr<Node>,
}

impl JSBinopReduction {
    #[inline]
    pub unsafe fn new(lowering: Ptr<JSTypedLowering>, node: Ptr<Node>) -> Self { Self { lowering, node } }

    #[inline]
    pub unsafe fn get_compare_number_operation_hint(&self, hint: Ptr<NumberOperationHint>) -> bool {
        rt::dcheck!(1 == self.node.op().effect_output_count());
        match self.get_compare_operation_hint(self.node) {
            CompareOperationHint::SignedSmall => {
                *hint.m() = NumberOperationHint::SignedSmall;
                return true;
            }
            CompareOperationHint::Number => {
                *hint.m() = NumberOperationHint::Number;
                return true;
            }
            CompareOperationHint::NumberOrBoolean => {
                *hint.m() = NumberOperationHint::NumberOrBoolean;
                return true;
            }
            CompareOperationHint::NumberOrOddball => {
                *hint.m() = NumberOperationHint::NumberOrOddball;
                return true;
            }
            CompareOperationHint::Any
            | CompareOperationHint::None
            | CompareOperationHint::String
            | CompareOperationHint::Symbol
            | CompareOperationHint::BigInt
            | CompareOperationHint::BigInt64
            | CompareOperationHint::Receiver
            | CompareOperationHint::ReceiverOrNullOrUndefined
            | CompareOperationHint::StringOrOddball
            | CompareOperationHint::InternalizedString => {}
        }
        false
    }

    #[inline]
    pub unsafe fn get_compare_bigint_operation_hint(&self, hint: Ptr<BigIntOperationHint>) -> bool {
        rt::dcheck!(1 == self.node.op().effect_output_count());
        match self.get_compare_operation_hint(self.node) {
            CompareOperationHint::SignedSmall
            | CompareOperationHint::Number
            | CompareOperationHint::NumberOrBoolean
            | CompareOperationHint::NumberOrOddball
            | CompareOperationHint::Any
            | CompareOperationHint::None
            | CompareOperationHint::String
            | CompareOperationHint::Symbol
            | CompareOperationHint::Receiver
            | CompareOperationHint::ReceiverOrNullOrUndefined
            | CompareOperationHint::StringOrOddball
            | CompareOperationHint::InternalizedString => false,
            CompareOperationHint::BigInt => {
                *hint.m() = BigIntOperationHint::BigInt;
                true
            }
            CompareOperationHint::BigInt64 => {
                *hint.m() = BigIntOperationHint::BigInt64;
                true
            }
        }
    }

    #[inline]
    // DCHECK_EQ(1, node->op()->effect_output_count());
    pub unsafe fn is_internalized_string_compare_operation(&self) -> bool {
        matches!(self.get_compare_operation_hint(self.node), CompareOperationHint::InternalizedString)
            && self.both_inputs_maybe(Type::internalized_string())
    }

    #[inline]
    // DCHECK_EQ(1, node->op()->effect_output_count());
    pub unsafe fn is_receiver_compare_operation(&self) -> bool {
        matches!(self.get_compare_operation_hint(self.node), CompareOperationHint::Receiver)
            && self.both_inputs_maybe(Type::receiver())
    }

    #[inline]
    // DCHECK_EQ(1, node->op()->effect_output_count());
    pub unsafe fn is_receiver_or_null_or_undefined_compare_operation(&self) -> bool {
        matches!(self.get_compare_operation_hint(self.node), CompareOperationHint::ReceiverOrNullOrUndefined)
            && self.both_inputs_maybe(Type::receiver_or_null_or_undefined())
    }

    #[inline]
    // DCHECK_EQ(1, node->op()->effect_output_count());
    pub unsafe fn is_string_compare_operation(&self) -> bool {
        matches!(self.get_compare_operation_hint(self.node), CompareOperationHint::String)
            && self.both_inputs_maybe(Type::string())
    }

    #[inline]
    // DCHECK_EQ(1, node->op()->effect_output_count());
    pub unsafe fn is_string_or_oddball_compare_operation(&self) -> bool {
        matches!(self.get_compare_operation_hint(self.node), CompareOperationHint::StringOrOddball)
            && self.both_inputs_maybe(Type::string_or_oddball())
    }

    #[inline]
    // DCHECK_EQ(1, node->op()->effect_output_count());
    pub unsafe fn is_symbol_compare_operation(&self) -> bool {
        matches!(self.get_compare_operation_hint(self.node), CompareOperationHint::Symbol)
            && self.both_inputs_maybe(Type::symbol())
    }

    /// Check if a string addition will definitely result in creating a ConsString,
    /// i.e. if the combined length of the resulting string exceeds the ConsString
    /// minimum length.
    #[inline]
    pub unsafe fn should_create_cons_string(&self) -> bool {
        rt::dcheck!(matches!(self.node.opcode(), IrOpcodeValue::JSAdd));
        rt::dcheck!(self.one_input_is(Type::string_or_string_wrapper()));
        if matches!(self.node.input_at(1).opcode(), IrOpcodeValue::NewConsString) {
            // If the right hand side is a ConsString, then we can create a
            // ConsString. This doesn't work with the left hand side, since the right
            // hand side of a ConsString cannot be the empty string except when the
            // left hand side is a SeqString or External string, but we don't know
            // that here.
            return true;
        }
        // We don't look inside JSStringWrappers, but if the other side is a long
        // enough string, that's enough to trigger cons string creation.
        if self.both_inputs_are(Type::string_or_string_wrapper())
            || matches!(self.get_binary_operation_hint(self.node), BinaryOperationHint::String)
        {
            rt::local!(m = HeapObjectBinopMatcher::construct(self.node));
            let broker = self.lowering.broker();
            if m.right().has_resolved_value() && m.right().ref_(broker).is_string() {
                let right_string = m.right().ref_(broker).as_string();
                if right_string.length() >= ConsString::MIN_LENGTH {
                    return true;
                }
                if right_string.length() > 0 && matches!(m.left().opcode(), IrOpcodeValue::NewConsString) {
                    // Left is a ConsString and right is not the empty string, so we can
                    // create a ConsString.
                    return true;
                }
            }
            if m.left().has_resolved_value() && m.left().ref_(broker).is_string() {
                let left_string = m.left().ref_(broker).as_string();
                if left_string.length() >= ConsString::MIN_LENGTH {
                    // The invariant for ConsString requires the left hand side to be
                    // a sequential or external string if the right hand side is the
                    // empty string. Since we don't know anything about the right hand
                    // side here, we must ensure that the left hand side satisfy the
                    // constraints independent of the right hand side.
                    return left_string.is_seq_string() || left_string.is_external_string();
                }
            }
        }
        false
    }

    /// Inserts a check_receiver for the left input.
    #[inline]
    pub unsafe fn check_left_input_to_receiver(&self) {
        let left_input = self.graph().new_node_with_3_nodes(
            self.simplified().check_receiver(),
            self.left(),
            self.effect(),
            self.control(),
        );
        self.node.replace_input(0, left_input);
        self.update_effect(left_input);
    }

    /// Inserts a check_receiver_or_null_or_undefined for the left input.
    #[inline]
    pub unsafe fn check_left_input_to_receiver_or_null_or_undefined(&self) {
        let left_input = self.graph().new_node_with_3_nodes(
            self.simplified().check_receiver_or_null_or_undefined(),
            self.left(),
            self.effect(),
            self.control(),
        );
        self.node.replace_input(0, left_input);
        self.update_effect(left_input);
    }

    /// Checks that both inputs are Receiver, and if we don't know
    /// statically that one side is already a Receiver, insert a
    /// check_receiver node.
    #[inline]
    pub unsafe fn check_inputs_to_receiver(&self) {
        if !self.left_type().is(Type::receiver()) {
            self.check_left_input_to_receiver();
        }
        if !self.right_type().is(Type::receiver()) {
            let right_input = self.graph().new_node_with_3_nodes(
                self.simplified().check_receiver(),
                self.right(),
                self.effect(),
                self.control(),
            );
            self.node.replace_input(1, right_input);
            self.update_effect(right_input);
        }
    }

    /// Checks that both inputs are Receiver, Null or Undefined and if
    /// we don't know statically that one side is already a Receiver,
    /// Null or Undefined, insert check_receiver_or_null_or_undefined nodes.
    #[inline]
    pub unsafe fn check_inputs_to_receiver_or_null_or_undefined(&self) {
        if !self.left_type().is(Type::receiver_or_null_or_undefined()) {
            self.check_left_input_to_receiver_or_null_or_undefined();
        }
        if !self.right_type().is(Type::receiver_or_null_or_undefined()) {
            let right_input = self.graph().new_node_with_3_nodes(
                self.simplified().check_receiver_or_null_or_undefined(),
                self.right(),
                self.effect(),
                self.control(),
            );
            self.node.replace_input(1, right_input);
            self.update_effect(right_input);
        }
    }

    /// Inserts a CheckSymbol for the left input.
    #[inline]
    pub unsafe fn check_left_input_to_symbol(&self) {
        let left_input = self.graph().new_node_with_3_nodes(
            self.simplified().check_symbol(),
            self.left(),
            self.effect(),
            self.control(),
        );
        self.node.replace_input(0, left_input);
        self.update_effect(left_input);
    }

    /// Checks that both inputs are Symbol, and if we don't know
    /// statically that one side is already a Symbol, insert a
    /// CheckSymbol node.
    #[inline]
    pub unsafe fn check_inputs_to_symbol(&self) {
        if !self.left_type().is(Type::symbol()) {
            self.check_left_input_to_symbol();
        }
        if !self.right_type().is(Type::symbol()) {
            let right_input = self.graph().new_node_with_3_nodes(
                self.simplified().check_symbol(),
                self.right(),
                self.effect(),
                self.control(),
            );
            self.node.replace_input(1, right_input);
            self.update_effect(right_input);
        }
    }

    /// Checks that both inputs are String, and if we don't know
    /// statically that one side is already a String, insert a
    /// CheckString node.
    #[inline]
    pub unsafe fn check_inputs_to_string(&self) {
        if !self.left_type().is(Type::string()) {
            let left_input = self.graph().new_node_with_3_nodes(
                self.simplified().check_string(Ptr::to(&mut FeedbackSource::new())),
                self.left(),
                self.effect(),
                self.control(),
            );
            self.node.replace_input(0, left_input);
            self.update_effect(left_input);
        }
        if !self.right_type().is(Type::string()) {
            let right_input = self.graph().new_node_with_3_nodes(
                self.simplified().check_string(Ptr::to(&mut FeedbackSource::new())),
                self.right(),
                self.effect(),
                self.control(),
            );
            self.node.replace_input(1, right_input);
            self.update_effect(right_input);
        }
    }

    #[inline]
    pub unsafe fn check_inputs_to_string_or_oddball(&self) {
        if !self.left_type().is(Type::string_or_oddball()) {
            let left_input = self.graph().new_node_with_3_nodes(
                self.simplified().check_string_or_oddball(Ptr::to(&mut FeedbackSource::new())),
                self.left(),
                self.effect(),
                self.control(),
            );
            self.node.replace_input(0, left_input);
            self.update_effect(left_input);
        }
        if !self.right_type().is(Type::string_or_oddball()) {
            let right_input = self.graph().new_node_with_3_nodes(
                self.simplified().check_string_or_oddball(Ptr::to(&mut FeedbackSource::new())),
                self.right(),
                self.effect(),
                self.control(),
            );
            self.node.replace_input(1, right_input);
            self.update_effect(right_input);
        }
    }

    /// Checks that both inputs are String or string wrapper, and if we don't know
    /// statically that one side is already a String or a string wrapper, insert a
    /// CheckStringOrStringWrapper node.
    #[inline]
    pub unsafe fn check_inputs_to_string_or_string_wrapper(&self) {
        if !self.left_type().is(Type::string_or_string_wrapper()) {
            let left_input = self.graph().new_node_with_3_nodes(
                self.simplified().check_string_or_string_wrapper(Ptr::to(&mut FeedbackSource::new())),
                self.left(),
                self.effect(),
                self.control(),
            );
            self.node.replace_input(0, left_input);
            self.update_effect(left_input);
        }
        if !self.right_type().is(Type::string_or_string_wrapper()) {
            let right_input = self.graph().new_node_with_3_nodes(
                self.simplified().check_string_or_string_wrapper(Ptr::to(&mut FeedbackSource::new())),
                self.right(),
                self.effect(),
                self.control(),
            );
            self.node.replace_input(1, right_input);
            self.update_effect(right_input);
        }
    }

    /// Checks that both inputs are InternalizedString, and if we don't know
    /// statically that one side is already an InternalizedString, insert a
    /// check_internalized_string node.
    #[inline]
    pub unsafe fn check_inputs_to_internalized_string(&self) {
        if !self.left_type().is(Type::unique_name()) {
            let left_input = self.graph().new_node_with_3_nodes(
                self.simplified().check_internalized_string(),
                self.left(),
                self.effect(),
                self.control(),
            );
            self.node.replace_input(0, left_input);
            self.update_effect(left_input);
        }
        if !self.right_type().is(Type::unique_name()) {
            let right_input = self.graph().new_node_with_3_nodes(
                self.simplified().check_internalized_string(),
                self.right(),
                self.effect(),
                self.control(),
            );
            self.node.replace_input(1, right_input);
            self.update_effect(right_input);
        }
    }

    #[inline]
    pub unsafe fn convert_inputs_to_number(&self) {
        rt::dcheck!(self.left_type().is(Type::plain_primitive()));
        rt::dcheck!(self.right_type().is(Type::plain_primitive()));
        self.node.replace_input(0, self.convert_plain_primitive_to_number(self.left()));
        self.node.replace_input(1, self.convert_plain_primitive_to_number(self.right()));
    }

    #[inline]
    pub unsafe fn convert_inputs_to_ui32(&self, left_signedness: Signedness, right_signedness: Signedness) {
        self.node.replace_input(0, self.convert_to_ui32(self.left(), left_signedness));
        self.node.replace_input(1, self.convert_to_ui32(self.right(), right_signedness));
    }

    #[inline]
    pub unsafe fn swap_inputs(&self) {
        let l = self.left();
        let r = self.right();
        self.node.replace_input(0, r);
        self.node.replace_input(1, l);
    }

    /// Remove all effect and control inputs and outputs to this node and change
    /// to the pure operator {op}.
    #[inline]
    pub unsafe fn change_to_pure_operator(&self, op: Ptr<Operator>, type_: Type) -> Reduction {
        rt::dcheck!(0 == op.effect_input_count());
        rt::dcheck!(false == OperatorProperties::has_context_input(op));
        rt::dcheck!(0 == op.control_input_count());
        rt::dcheck!(2 == op.value_input_count());
        // Remove the effects from the node, and update its effect/control usages.
        if self.node.op().effect_input_count() > 0 {
            self.lowering.relax_effects_and_controls(self.node);
        }
        // Remove the inputs corresponding to context, effect, and control.
        NodeProperties::remove_non_value_inputs(self.node);
        // Remove the feedback vector input, if applicable.
        if self.node.op().value_input_count() > 2 {
            self.node.remove_input(JSBinaryOpNode::feedback_vector_index());
        }
        // Finally, update the operator to the new one.
        NodeProperties::change_op(self.node, op);
        // TODO(jarin): Replace the explicit typing hack with a call to some method
        // that encapsulates changing the operator and re-typing.
        let node_type = NodeProperties::get_type(self.node);
        NodeProperties::set_type(self.node, Type::intersect(node_type, type_, self.zone()));
        Reducer::changed(self.node)
    }

    #[inline]
    pub unsafe fn change_to_speculative_operator(&self, op: Ptr<Operator>, upper_bound: Type) -> Reduction {
        rt::dcheck!(1 == op.effect_input_count());
        rt::dcheck!(1 == op.effect_output_count());
        rt::dcheck!(false == OperatorProperties::has_context_input(op));
        rt::dcheck!(1 == op.control_input_count());
        rt::dcheck!(0 == op.control_output_count());
        rt::dcheck!(0 == OperatorProperties::get_frame_state_input_count(op));
        rt::dcheck!(2 == op.value_input_count());
        rt::dcheck!(1 == self.node.op().effect_input_count());
        rt::dcheck!(1 == self.node.op().effect_output_count());
        rt::dcheck!(1 == self.node.op().control_input_count());
        // Reconnect the control output to bypass the if_success node and
        // possibly disconnect from the if_exception node.
        self.lowering.relax_controls(self.node, Ptr::null());
        // Remove the frame state and the context.
        if OperatorProperties::has_frame_state_input(self.node.op()) {
            self.node.remove_input(NodeProperties::first_frame_state_index(self.node));
        }
        self.node.remove_input(NodeProperties::first_context_index(self.node));
        // Remove the feedback vector input, if applicable.
        if self.node.op().value_input_count() > 2 {
            self.node.remove_input(JSBinaryOpNode::feedback_vector_index());
        }
        // Finally, update the operator to the new one.
        NodeProperties::change_op(self.node, op);
        // Update the type to number.
        let node_type = NodeProperties::get_type(self.node);
        NodeProperties::set_type(self.node, Type::intersect(node_type, upper_bound, self.zone()));
        Reducer::changed(self.node)
    }

    #[inline]
    pub unsafe fn number_op(&self) -> Ptr<Operator> {
        match self.node.opcode() {
            IrOpcodeValue::JSAdd => return self.simplified().number_add(),
            IrOpcodeValue::JSSubtract => return self.simplified().number_subtract(),
            IrOpcodeValue::JSMultiply => return self.simplified().number_multiply(),
            IrOpcodeValue::JSDivide => return self.simplified().number_divide(),
            IrOpcodeValue::JSModulus => return self.simplified().number_modulus(),
            IrOpcodeValue::JSExponentiate => return self.simplified().number_pow(),
            IrOpcodeValue::JSBitwiseAnd => return self.simplified().number_bitwise_and(),
            IrOpcodeValue::JSBitwiseOr => return self.simplified().number_bitwise_or(),
            IrOpcodeValue::JSBitwiseXor => return self.simplified().number_bitwise_xor(),
            IrOpcodeValue::JSShiftLeft => return self.simplified().number_shift_left(),
            IrOpcodeValue::JSShiftRight => return self.simplified().number_shift_right(),
            IrOpcodeValue::JSShiftRightLogical => return self.simplified().number_shift_right_logical(),
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn left_input_is(&self, t: Type) -> bool { self.left_type().is(t) }

    #[inline]
    pub unsafe fn right_input_is(&self, t: Type) -> bool { self.right_type().is(t) }

    #[inline]
    pub unsafe fn one_input_is(&self, t: Type) -> bool { self.left_input_is(t) || self.right_input_is(t) }

    #[inline]
    pub unsafe fn both_inputs_are(&self, t: Type) -> bool { self.left_input_is(t) && self.right_input_is(t) }

    #[inline]
    pub unsafe fn both_inputs_maybe(&self, t: Type) -> bool { self.left_type().maybe(t) && self.right_type().maybe(t) }

    #[inline]
    pub unsafe fn one_input_cannot_be(&self, t: Type) -> bool {
        !self.left_type().maybe(t) || !self.right_type().maybe(t)
    }

    #[inline]
    pub unsafe fn neither_input_can_be(&self, t: Type) -> bool {
        !self.left_type().maybe(t) && !self.right_type().maybe(t)
    }

    #[inline]
    pub unsafe fn get_binary_operation_hint(&self, node: Ptr<Node>) -> BinaryOperationHint {
        if node.op().value_input_count() == 2 {
            let p = embedded_hint_parameter_of(node.op());
            return *get_3::<BinaryOperationHint, _, 2, ()>(p.hint());
        }
        let p = feedback_parameter_of(node.op());
        self.lowering.broker().get_feedback_for_binary_operation(p.feedback())
    }

    #[inline]
    pub unsafe fn effect(&self) -> Ptr<Node> { NodeProperties::get_effect_input(self.node, 0) }

    #[inline]
    pub unsafe fn control(&self) -> Ptr<Node> { NodeProperties::get_control_input(self.node, 0) }

    #[inline]
    pub unsafe fn left(&self) -> Ptr<Node> { NodeProperties::get_value_input(self.node, 0) }

    #[inline]
    pub unsafe fn right(&self) -> Ptr<Node> { NodeProperties::get_value_input(self.node, 1) }

    #[inline]
    pub unsafe fn left_type(&self) -> Type { NodeProperties::get_type(self.node.input_at(0)) }

    #[inline]
    pub unsafe fn right_type(&self) -> Type { NodeProperties::get_type(self.node.input_at(1)) }

    #[inline]
    pub unsafe fn type_(&self) -> Type { NodeProperties::get_type(self.node) }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.lowering.simplified() }

    #[inline]
    pub unsafe fn graph(self) -> Ptr<TFGraph> { self.lowering.graph() }

    #[inline]
    pub unsafe fn zone(self) -> Ptr<Zone> { self.graph().zone() }

    #[inline]
    pub unsafe fn convert_plain_primitive_to_number(&self, node: Ptr<Node>) -> Ptr<Node> {
        rt::dcheck!(NodeProperties::get_type(node).is(Type::plain_primitive()));
        // Avoid inserting too many eager ToNumber() operations.
        let reduction = self.lowering.reduce_js_to_number_input(node);
        if reduction.changed() {
            return reduction.replacement();
        }
        if NodeProperties::get_type(node).is(Type::number()) {
            return node;
        }
        self.graph().new_node_with_node(self.simplified().plain_primitive_to_number(), node)
    }

    #[inline]
    pub unsafe fn convert_to_ui32(&self, mut node: Ptr<Node>, signedness: Signedness) -> Ptr<Node> {
        // Avoid introducing too many eager NumberToXXnt32() operations.
        let type_ = NodeProperties::get_type(node);
        if matches!(signedness, Signedness::Signed) {
            if !type_.is(Type::signed32()) {
                node = self.graph().new_node_with_node(self.simplified().number_to_int32(), node);
            }
        } else if !type_.is(Type::unsigned32()) {
            node = self.graph().new_node_with_node(self.simplified().number_to_uint32(), node);
        }
        node
    }

    #[inline]
    pub unsafe fn get_compare_operation_hint(&self, node: Ptr<Node>) -> CompareOperationHint {
        if node.op().value_input_count() == 2 {
            let p = embedded_hint_parameter_of(node.op());
            *get_3::<CompareOperationHint, _, 1, ()>(p.hint())
        } else {
            let p = feedback_parameter_of(node.op());
            self.lowering.broker().get_feedback_for_compare_operation(p.feedback())
        }
    }

    #[inline]
    pub unsafe fn update_effect(&self, effect: Ptr<Node>) {
        NodeProperties::replace_effect_input(self.node, effect, 0);
    }
}

impl JSTypedLowering {
    // TODO(turbofan): js-typed-lowering improvements possible
    // - immediately put in type bounds for all new nodes
    // - relax effects from generic but not-side-effecting operations

    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
        zone: Ptr<Zone>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(JS_TYPED_LOWERING_VTABLE));
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
        self.m().empty_string_type = Type::constant_js_heap_broker_object_ref(
            broker,
            broker.empty_string().base.base.base.base,
            self.graph().zone(),
        );
        self.m().pointer_comparable_type = Type::union_(
            Type::union_(Type::boolean_or_null_or_undefined(), Type::hole(), self.graph().zone()),
            Type::union_(Type::symbol_or_receiver(), self.empty_string_type, self.graph().zone()),
            self.graph().zone(),
        );
        self.m().type_cache = TypeCache::get();
    }

    pub unsafe fn reduce_js_bitwise_not(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::plain_primitive()) {
            // JSBitwiseNot(x) => number_bitwise_xor(to_int32(x), -1)
            let p = embedded_hint_parameter_of(node.op());
            node.insert_input(self.graph().zone(), 1, self.jsgraph().smi_constant(-1));
            NodeProperties::change_op(
                node,
                self.javascript().bitwise_xor_binary_operation_hint(*get_3::<BinaryOperationHint, _, 2, ()>(p.hint())),
            );
            let r = JSBinopReduction::new(self.p(), node);
            r.convert_inputs_to_number();
            r.convert_inputs_to_ui32(Signedness::Signed, Signedness::Signed);
            return r.change_to_pure_operator(r.number_op(), Type::signed32());
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_decrement(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::plain_primitive()) {
            // JSDecrement(x) => number_subtract(ToNumber(x), 1)
            let p = embedded_hint_parameter_of(node.op());
            node.insert_input(self.graph().zone(), 1, self.jsgraph().one_constant().to_node_ptr());
            NodeProperties::change_op(
                node,
                self.javascript().subtract_binary_operation_hint(*get_3::<BinaryOperationHint, _, 2, ()>(p.hint())),
            );
            let r = JSBinopReduction::new(self.p(), node);
            r.convert_inputs_to_number();
            rt::dcheck!(self.simplified().number_subtract() == r.number_op());
            return r.change_to_pure_operator(r.number_op(), Type::number());
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_increment(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::plain_primitive()) {
            // JSIncrement(x) => NumberAdd(ToNumber(x), 1)
            let p = embedded_hint_parameter_of(node.op());
            node.insert_input(self.graph().zone(), 1, self.jsgraph().one_constant().to_node_ptr());
            NodeProperties::change_op(
                node,
                (*self.javascript()).add_binary_operation_hint(*get_3::<BinaryOperationHint, _, 2, ()>(p.hint())),
            );
            let r = JSBinopReduction::new(self.p(), node);
            r.convert_inputs_to_number();
            rt::dcheck!(self.simplified().number_add() == r.number_op());
            return r.change_to_pure_operator(r.number_op(), Type::number());
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_negate(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::plain_primitive()) {
            // JSNegate(x) => number_multiply(ToNumber(x), -1)
            let p = embedded_hint_parameter_of(node.op());
            node.insert_input(self.graph().zone(), 1, self.jsgraph().smi_constant(-1));
            NodeProperties::change_op(
                node,
                self.javascript().multiply_binary_operation_hint(*get_3::<BinaryOperationHint, _, 2, ()>(p.hint())),
            );
            let r = JSBinopReduction::new(self.p(), node);
            r.convert_inputs_to_number();
            return r.change_to_pure_operator(r.number_op(), Type::number());
        }
        Reducer::no_change()
    }

    /// Helpers for reduce_js_add.
    pub unsafe fn generate_string_addition(
        &self,
        node: Ptr<Node>,
        left: Ptr<Node>,
        right: Ptr<Node>,
        context: Ptr<Node>,
        frame_state: Ptr<Node>,
        effect: Ptr<Ptr<Node>>,
        control: Ptr<Ptr<Node>>,
        should_create_cons_string: bool,
    ) -> Reduction {
        // Compute the resulting length.
        let left_length = self.graph().new_node_with_node(self.simplified().string_length(), left);
        let right_length = self.graph().new_node_with_node(self.simplified().string_length(), right);
        let mut length = self.graph().new_node_with_2_nodes(self.simplified().number_add(), left_length, right_length);
        let string_length_protector =
            make_ref_handle::<_, PropertyCellRef>(self.broker(), self.factory().string_length_protector());
        string_length_protector.cache_as_protector(self.broker());
        if string_length_protector.value(self.broker()).as_smi() == Protectors::PROTECTOR_VALID {
            // We can just deoptimize if the {length} is out-of-bounds. Besides
            // generating a shorter code sequence than the version below, this
            // has the additional benefit of not holding on to the lazy {frame_state}
            // and thus potentially reduces the number of live ranges and allows for
            // more truncations.
            let mut t = rt::room!(FeedbackSource);
            *effect.m() = self.graph().new_node_with_4_nodes(
                self.simplified().check_bounds(
                    {
                        t = FeedbackSource::new();
                        t.p()
                    },
                    BytecodeGraphBuilderFlags::new(),
                ),
                length,
                self.jsgraph().constant_no_hole((String::MAX_LENGTH + 1) as f64),
                *effect,
                *control,
            );
            length = *effect;
        } else {
            // Check if we would overflow the allowed maximum string length.
            let check = self.graph().new_node_with_2_nodes(
                self.simplified().number_less_than_or_equal(),
                length,
                self.jsgraph().constant_no_hole(String::MAX_LENGTH as f64),
            );
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
                check,
                *control,
            );
            let mut if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            let mut efalse = *effect;
            // Throw a range_error in case of overflow.
            if_false = self.graph().new_node_with_4_nodes(
                self.javascript().call_runtime(FunctionId::ThrowInvalidStringLength),
                context,
                frame_state,
                efalse,
                if_false,
            );
            efalse = if_false;
            let vfalse = efalse;
            // Update potential {if_exception} uses of {node} to point to the
            // %ThrowInvalidStringLength runtime call node instead.
            let mut on_exception: Ptr<Node> = Ptr::null();
            if NodeProperties::is_exceptional_call(node, on_exception.p()) {
                NodeProperties::replace_control_input(on_exception, vfalse, 0);
                NodeProperties::replace_effect_input(on_exception, efalse, 0);
                if_false = self.graph().new_node_with_node(self.common().if_success(), vfalse);
                self.revisit(on_exception);
            }
            // The above %ThrowInvalidStringLength runtime call is an unconditional
            // throw, making it impossible to return a successful completion in this
            // case. We simply connect the successful completion to the graph end.
            if_false = self.graph().new_node_with_2_nodes(self.common().throw(), efalse, if_false);
            self.merge_control_to_end(self.graph(), self.common(), if_false);
            *control.m() = self.graph().new_node_with_node(self.common().if_true(), branch);
            *effect.m() = self.graph().new_node_with_3_nodes(
                self.common().type_guard(self.type_cache.string_length_type),
                length,
                *effect,
                *control,
            );
            length = *effect;
        }
        // TODO(bmeurer): Ideally this should always use StringConcat and decide to
        // optimize to NewConsString later during SimplifiedLowering, but for that
        // to work we need to know that it's safe to create a ConsString.
        let op: Ptr<Operator> = if should_create_cons_string {
            self.simplified().new_cons_string()
        } else {
            self.simplified().string_concat()
        };
        let value = self.graph().new_node_with_3_nodes(op, length, left, right);
        self.replace_with_value(node, value, *effect, *control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn unwrap_string_wrapper(
        &self,
        string_or_wrapper: Ptr<Node>,
        effect: Ptr<Ptr<Node>>,
        control: Ptr<Ptr<Node>>,
    ) -> Ptr<Node> {
        let check = self.graph().new_node_with_node(self.simplified().object_is_string(), string_or_wrapper);
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            *control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let mut etrue = *effect;
        let mut vtrue = string_or_wrapper;
        // We just checked that the value is a string.
        etrue = self.graph().new_node_with_3_nodes(self.common().type_guard(Type::string()), vtrue, etrue, if_true);
        vtrue = etrue;
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let mut efalse = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_primitive_wrapper_value())),
            string_or_wrapper,
            *effect,
            if_false,
        );
        let mut vfalse = efalse;
        // The value read from a string wrapper is a string.
        efalse = self.graph().new_node_with_3_nodes(self.common().type_guard(Type::string()), vfalse, efalse, if_false);
        vfalse = efalse;
        *control.m() = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        *effect.m() = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, *control);
        self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), vtrue, vfalse, *control)
    }

    pub unsafe fn reduce_js_add(&self, node: Ptr<Node>) -> Reduction {
        let r = JSBinopReduction::new(self.p(), node);
        if r.both_inputs_are(Type::number()) {
            // JSAdd(x:number, y:number) => NumberAdd(x, y)
            return r.change_to_pure_operator(self.simplified().number_add(), Type::number());
        }
        if r.both_inputs_are(Type::plain_primitive()) && r.neither_input_can_be(Type::string_or_receiver()) {
            // JSAdd(x:-string, y:-string) => NumberAdd(ToNumber(x), ToNumber(y))
            r.convert_inputs_to_number();
            return r.change_to_pure_operator(self.simplified().number_add(), Type::number());
        }
        // Strength-reduce if one input is already known to be a string.
        if r.left_input_is(Type::string()) {
            // JSAdd(x:string, y) => JSAdd(x, JSToString(y))
            let reduction = self.reduce_js_to_string_input(r.right());
            if reduction.changed() {
                NodeProperties::replace_value_input(node, reduction.replacement(), 1);
            }
        } else if r.right_input_is(Type::string()) {
            // JSAdd(x, y:string) => JSAdd(JSToString(x), y)
            let reduction = self.reduce_js_to_string_input(r.left());
            if reduction.changed() {
                NodeProperties::replace_value_input(node, reduction.replacement(), 0);
            }
        }
        let to_primitive_protector = make_ref_handle::<_, PropertyCellRef>(
            self.broker(),
            self.factory().string_wrapper_to_primitive_protector(),
        );
        to_primitive_protector.cache_as_protector(self.broker());
        let mut can_inline_string_wrapper_add = false;
        // Always bake in String feedback into the graph.
        if matches!(r.get_binary_operation_hint(node), BinaryOperationHint::String) {
            r.check_inputs_to_string();
        } else if matches!(r.get_binary_operation_hint(node), BinaryOperationHint::StringOrStringWrapper) {
            can_inline_string_wrapper_add = self.dependencies().depend_on_protector(to_primitive_protector);
            if can_inline_string_wrapper_add {
                r.check_inputs_to_string_or_string_wrapper();
            }
        }
        // Strength-reduce concatenation of empty strings if both sides are
        // primitives, as in that case the to_primitive on the other side is
        // definitely going to be a no-op.
        if r.both_inputs_are(Type::primitive()) {
            if r.left_input_is(self.empty_string_type) {
                // JSAdd("", x:primitive) => JSToString(x)
                NodeProperties::replace_value_inputs(node, r.right());
                NodeProperties::change_op(node, self.javascript().to_string());
                NodeProperties::set_type(node, Type::intersect(r.type_(), Type::string(), self.graph().zone()));
                return Reducer::changed(node).followed_by(self.reduce_js_to_string(node));
            } else if r.right_input_is(self.empty_string_type) {
                // JSAdd(x:primitive, "") => JSToString(x)
                NodeProperties::replace_value_inputs(node, r.left());
                NodeProperties::change_op(node, self.javascript().to_string());
                NodeProperties::set_type(node, Type::intersect(r.type_(), Type::string(), self.graph().zone()));
                return Reducer::changed(node).followed_by(self.reduce_js_to_string(node));
            }
        }
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        // Lower to string addition if both inputs are known to be strings.
        if r.both_inputs_are(Type::string()) {
            return self.generate_string_addition(
                node,
                r.left(),
                r.right(),
                context,
                frame_state,
                effect.p(),
                control.p(),
                r.should_create_cons_string(),
            );
        } else if r.both_inputs_are(Type::string_or_string_wrapper()) && can_inline_string_wrapper_add {
            // If the left hand side is a string wrapper, unwrap it.
            let left_string = self.unwrap_string_wrapper(r.left(), effect.p(), control.p());
            // If the right hand side is a string wrapper, unwrap it.
            let right_string = self.unwrap_string_wrapper(r.right(), effect.p(), control.p());
            // Generate the string addition.
            return self.generate_string_addition(
                node,
                left_string,
                right_string,
                context,
                frame_state,
                effect.p(),
                control.p(),
                r.should_create_cons_string(),
            );
        }
        // We never get here when we had String feedback.
        rt::dcheck!(!matches!(r.get_binary_operation_hint(node), BinaryOperationHint::String));
        if r.one_input_is(Type::string()) {
            let mut flags = StringAddFlags::STRING_ADD_CHECK_NONE;
            if !r.left_input_is(Type::string()) {
                flags = StringAddFlags::STRING_ADD_CONVERT_LEFT;
            } else if !r.right_input_is(Type::string()) {
                flags = StringAddFlags::STRING_ADD_CONVERT_RIGHT;
            }
            let mut properties = node.op().properties();
            if r.neither_input_can_be(Type::receiver()) {
                // Both sides are already strings, so we know that the
                // string addition will not cause any observable side
                // effects; it can still throw obviously.
                properties = bitor(OperatorProperty::NoWrite, OperatorProperty::NoDeopt);
            }
            // JSAdd(x:string, y) => call_stub[string_add](x, y)
            // JSAdd(x, y:string) => call_stub[string_add](x, y)
            let callable = CodeFactory::string_add(self.isolate(), flags);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                self.graph().zone(),
                Ptr::to(&mut callable.descriptor()),
                callable.descriptor().get_stack_parameter_count(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
                properties,
                StubCallMode::CallCodeObject,
            );
            rt::dcheck!(1 == OperatorProperties::get_frame_state_input_count(node.op()));
            if node.op().value_input_count() > 2 {
                node.remove_input(JSBinaryOpNode::feedback_vector_index());
            }
            node.insert_input(
                self.graph().zone(),
                0,
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
            );
            NodeProperties::change_op(node, self.common().call(call_descriptor));
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_number_binop(&self, node: Ptr<Node>) -> Reduction {
        let r = JSBinopReduction::new(self.p(), node);
        if r.both_inputs_are(Type::plain_primitive()) {
            r.convert_inputs_to_number();
            return r.change_to_pure_operator(r.number_op(), Type::number());
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int32_binop(&self, node: Ptr<Node>) -> Reduction {
        let r = JSBinopReduction::new(self.p(), node);
        if r.both_inputs_are(Type::plain_primitive()) {
            r.convert_inputs_to_number();
            r.convert_inputs_to_ui32(Signedness::Signed, Signedness::Signed);
            return r.change_to_pure_operator(r.number_op(), Type::signed32());
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_ui32_shift(&self, node: Ptr<Node>, signedness: Signedness) -> Reduction {
        let r = JSBinopReduction::new(self.p(), node);
        if r.both_inputs_are(Type::plain_primitive()) {
            r.convert_inputs_to_number();
            r.convert_inputs_to_ui32(signedness, Signedness::Unsigned);
            return r.change_to_pure_operator(
                r.number_op(),
                if matches!(signedness, Signedness::Unsigned) { Type::unsigned32() } else { Type::signed32() },
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_comparison(&self, node: Ptr<Node>) -> Reduction {
        let r = JSBinopReduction::new(self.p(), node);
        if r.both_inputs_are(Type::string()) {
            // If both inputs are definitely strings, perform a string comparison.
            let string_op: Ptr<Operator>;
            match node.opcode() {
                IrOpcodeValue::JSLessThan => {
                    string_op = self.simplified().string_less_than();
                }
                IrOpcodeValue::JSGreaterThan => {
                    string_op = self.simplified().string_less_than();
                    r.swap_inputs(); // a > b => b < a
                }
                IrOpcodeValue::JSLessThanOrEqual => {
                    string_op = self.simplified().string_less_than_or_equal();
                }
                IrOpcodeValue::JSGreaterThanOrEqual => {
                    string_op = self.simplified().string_less_than_or_equal();
                    r.swap_inputs(); // a >= b => b <= a
                }
                _ => return Reducer::no_change(),
            }
            r.change_to_pure_operator(string_op, Type::any());
            return Reducer::changed(node);
        }
        let less_than: Ptr<Operator>;
        let less_than_or_equal: Ptr<Operator>;
        if r.both_inputs_are(Type::signed32()) || r.both_inputs_are(Type::unsigned32()) {
            less_than = self.simplified().number_less_than();
            less_than_or_equal = self.simplified().number_less_than_or_equal();
        } else if r.one_input_cannot_be(Type::string_or_receiver()) && r.both_inputs_are(Type::plain_primitive()) {
            r.convert_inputs_to_number();
            less_than = self.simplified().number_less_than();
            less_than_or_equal = self.simplified().number_less_than_or_equal();
        } else if r.is_string_compare_operation() {
            r.check_inputs_to_string();
            less_than = self.simplified().string_less_than();
            less_than_or_equal = self.simplified().string_less_than_or_equal();
        } else {
            return Reducer::no_change();
        }
        let comparison: Ptr<Operator>;
        match node.opcode() {
            IrOpcodeValue::JSLessThan => {
                comparison = less_than;
            }
            IrOpcodeValue::JSGreaterThan => {
                comparison = less_than;
                r.swap_inputs(); // a > b => b < a
            }
            IrOpcodeValue::JSLessThanOrEqual => {
                comparison = less_than_or_equal;
            }
            IrOpcodeValue::JSGreaterThanOrEqual => {
                comparison = less_than_or_equal;
                r.swap_inputs(); // a >= b => b <= a
            }
            _ => return Reducer::no_change(),
        }
        r.change_to_pure_operator(comparison, Type::any())
    }

    pub unsafe fn reduce_js_equal(&self, node: Ptr<Node>) -> Reduction {
        let r = JSBinopReduction::new(self.p(), node);
        if r.both_inputs_are(Type::unique_name()) {
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        }
        if r.is_internalized_string_compare_operation() {
            r.check_inputs_to_internalized_string();
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        }
        if r.both_inputs_are(Type::string()) {
            return r.change_to_pure_operator(self.simplified().string_equal(), Type::any());
        }
        if r.both_inputs_are(Type::boolean()) {
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        }
        if r.both_inputs_are(Type::receiver()) {
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        }
        if r.one_input_is(Type::null_or_undefined()) {
            self.relax_effects_and_controls(node);
            node.remove_input(if r.left_input_is(Type::null_or_undefined()) { 0 } else { 1 });
            node.trim_input_count(1);
            NodeProperties::change_op(node, self.simplified().object_is_undetectable());
            return Reducer::changed(node);
        }
        if r.both_inputs_are(Type::signed32()) || r.both_inputs_are(Type::unsigned32()) {
            return r.change_to_pure_operator(self.simplified().number_equal(), Type::any());
        } else if r.both_inputs_are(Type::number()) {
            return r.change_to_pure_operator(self.simplified().number_equal(), Type::any());
        } else if r.is_receiver_compare_operation() {
            r.check_inputs_to_receiver();
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        } else if r.is_receiver_or_null_or_undefined_compare_operation() {
            // Check that both inputs are Receiver, Null or Undefined.
            r.check_inputs_to_receiver_or_null_or_undefined();
            // If one side is known to be a detectable receiver now, we
            // can simply perform reference equality here, since this
            // known detectable receiver is going to only match itself.
            if r.one_input_is(Type::detectable_receiver()) {
                return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
            }
            // Known that both sides are Receiver, Null or Undefined, the
            // abstract equality operation can be performed like this:
            //
            // if left == undefined || left == null
            //    then object_is_undetectable(right)
            // else if right == undefined || right == null
            //    then object_is_undetectable(left)
            // else reference_equal(left, right)

            rt::object!(
                gasm = JSGraphAssembler::construct(
                    self.broker(),
                    self.jsgraph(),
                    self.jsgraph().zone(),
                    BranchSemantics::JS,
                    Ptr::to(
                        &mut rt::scoped(optional::<
                            function<*const __policy_storage, *mut Node>,
                            OptionalMoveBaseFnFunction_21,
                        >::from_nullopt_t(NULLOPT))
                        .0
                    ),
                    false
                )
            );
            gasm.initialize_effect_control(r.effect(), r.control());
            let lhs = TNode::<Object>::unchecked_cast(r.left());
            let rhs = TNode::<Object>::unchecked_cast(r.right());
            rt::local!(GraphAssemblerLabel<1>, mut done = gasm.make_label_with_rep(MachineRepresentation::Tagged));
            rt::local!(GraphAssemblerLabel<1>, mut check_undetectable = gasm.make_label_with_rep(MachineRepresentation::Tagged));
            gasm.goto_if::<TNode<Object>>(
                gasm.reference_equal(lhs, TNode::from_t_node_undefined(gasm.undefined_constant())).to_node_ptr(),
                check_undetectable.p(),
                rhs,
            );
            gasm.goto_if::<TNode<Object>>(
                gasm.reference_equal(lhs, TNode::<Object>::from_t_node_null(gasm.null_constant())).to_node_ptr(),
                check_undetectable.p(),
                rhs,
            );
            gasm.goto_if::<TNode<Object>>(
                gasm.reference_equal(rhs, TNode::from_t_node_undefined(gasm.undefined_constant())).to_node_ptr(),
                check_undetectable.p(),
                lhs,
            );
            gasm.goto_if::<TNode<Object>>(
                gasm.reference_equal(rhs, TNode::<Object>::from_t_node_null(gasm.null_constant())).to_node_ptr(),
                check_undetectable.p(),
                lhs,
            );
            gasm.goto::<TNode<Boolean>>(done.p(), gasm.reference_equal(lhs, rhs));
            gasm.bind::<1>(check_undetectable.p());
            gasm.goto::<TNode<Boolean>>(
                done.p(),
                gasm.object_is_undetectable(check_undetectable.phi_at_as::<Object>(0)),
            );
            gasm.bind::<1>(done.p());
            let value = done.phi_at(0);
            self.replace_with_value(node, value, gasm.effect().to_node_ptr(), gasm.control().to_node_ptr());
            return AdvancedReducer::replace(value);
        } else if r.is_string_compare_operation() {
            r.check_inputs_to_string();
            return r.change_to_pure_operator(self.simplified().string_equal(), Type::any());
        } else if r.is_symbol_compare_operation() {
            r.check_inputs_to_symbol();
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_strict_equal(&self, node: Ptr<Node>) -> Reduction {
        let r = JSBinopReduction::new(self.p(), node);
        if r.type_().is_singleton() {
            // Let ConstantFoldingReducer handle this.
            return Reducer::no_change();
        }
        if r.left() == r.right() {
            // x === x is always true if x != NaN
            let replacement = self.graph().new_node_with_node(
                self.simplified().boolean_not(),
                self.graph().new_node_with_node(self.simplified().object_is_nan(), r.left()),
            );
            rt::dcheck!(NodeProperties::get_type(replacement).is(r.type_()));
            self.replace_with_value(node, replacement, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(replacement);
        }
        if r.both_inputs_are(Type::unique()) {
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        }
        if r.one_input_is(self.pointer_comparable_type) {
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        }
        if r.is_internalized_string_compare_operation() {
            r.check_inputs_to_internalized_string();
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        }
        if r.both_inputs_are(Type::string()) {
            return r.change_to_pure_operator(self.simplified().string_equal(), Type::any());
        }
        if r.is_string_or_oddball_compare_operation() {
            r.check_inputs_to_string_or_oddball();
            return r.change_to_pure_operator(self.simplified().string_or_oddball_strict_equal(), Type::any());
        }
        let mut hint = NumberOperationHint::SignedSmall;
        let mut hint_bigint = BigIntOperationHint::BigInt;
        if r.both_inputs_are(Type::signed32()) || r.both_inputs_are(Type::unsigned32()) {
            return r.change_to_pure_operator(self.simplified().number_equal(), Type::any());
        } else if r.get_compare_number_operation_hint(hint.p())
            && !matches!(hint, NumberOperationHint::NumberOrOddball | NumberOperationHint::NumberOrBoolean)
        {
            // speculative_number_equal performs implicit conversion of oddballs to
            // numbers, so me must not generate it for strict equality with respective
            // hint.
            rt::dcheck!(matches!(hint, NumberOperationHint::Number | NumberOperationHint::SignedSmall));
            return r.change_to_speculative_operator(self.simplified().speculative_number_equal(hint), Type::boolean());
        } else if r.both_inputs_are(Type::number()) {
            return r.change_to_pure_operator(self.simplified().number_equal(), Type::any());
        } else if r.get_compare_bigint_operation_hint(hint_bigint.p()) {
            rt::dcheck!(matches!(hint_bigint, BigIntOperationHint::BigInt | BigIntOperationHint::BigInt64));
            return r.change_to_speculative_operator(
                self.simplified().speculative_bigint_equal(hint_bigint),
                Type::boolean(),
            );
        } else if r.is_receiver_compare_operation() {
            // For strict equality, it's enough to know that one input is a Receiver,
            // as a strict equality comparison with a Receiver can only yield true if
            // both sides refer to the same Receiver.
            r.check_left_input_to_receiver();
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        } else if r.is_receiver_or_null_or_undefined_compare_operation() {
            // For strict equality, it's enough to know that one input is a Receiver,
            // Null or Undefined, as a strict equality comparison with a Receiver,
            // Null or Undefined can only yield true if both sides refer to the same
            // instance.
            r.check_left_input_to_receiver_or_null_or_undefined();
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        } else if r.is_string_compare_operation() {
            r.check_inputs_to_string();
            return r.change_to_pure_operator(self.simplified().string_equal(), Type::any());
        } else if r.is_symbol_compare_operation() {
            // For strict equality, it's enough to know that one input is a Symbol,
            // as a strict equality comparison with a Symbol can only yield true if
            // both sides refer to the same Symbol.
            r.check_left_input_to_symbol();
            return r.change_to_pure_operator(self.simplified().reference_equal(), Type::any());
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_name(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::name()) {
            // JSToName(x:name) => x
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_length(&self, node: Ptr<Node>) -> Reduction {
        let mut input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(self.type_cache.integer_or_minus_zero) {
            if input_type.is_none() || input_type.max() <= 0.0 {
                input = self.jsgraph().zero_constant().to_node_ptr();
            } else if input_type.min() >= MAX_SAFE_INTEGER {
                input = self.jsgraph().constant_no_hole(MAX_SAFE_INTEGER);
            } else {
                if input_type.min() <= 0.0 {
                    input = self.graph().new_node_node_operator_t_node(
                        self.simplified().number_max(),
                        self.jsgraph().zero_constant(),
                        input,
                    );
                }
                if input_type.max() > MAX_SAFE_INTEGER {
                    input = self.graph().new_node_with_2_nodes(
                        self.simplified().number_min(),
                        self.jsgraph().constant_no_hole(MAX_SAFE_INTEGER),
                        input,
                    );
                }
            }
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_number_input(&self, input: Ptr<Node>) -> Reduction {
        // Try constant-folding of JSToNumber with constant inputs.
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::string()) {
            let m = HeapObjectMatcher::new(input);
            if m.has_resolved_value() && m.ref_(self.broker()).is_string() {
                let input_value = m.ref_(self.broker()).as_string();
                let number = input_value.to_number(self.broker());
                if !number.has_value() {
                    return Reducer::no_change();
                }
                return AdvancedReducer::replace(self.jsgraph().constant_no_hole(*number.value_mut()));
            }
        }
        if input_type.is_heap_constant() {
            let input_value = input_type.as_heap_constant().ref_();
            let mut value = 0.0f64;
            if input_value.oddball_to_number(self.broker()).to(value.p()) {
                return AdvancedReducer::replace(self.jsgraph().constant_no_hole(value));
            }
        }
        if input_type.is(Type::number()) {
            // JSToNumber(x:number) => x
            return Reducer::changed(input);
        }
        if input_type.is(Type::undefined()) {
            // JSToNumber(undefined) => #NaN
            return AdvancedReducer::replace(self.jsgraph().nan_constant().to_node_ptr());
        }
        if input_type.is(Type::null()) {
            // JSToNumber(null) => #0
            return AdvancedReducer::replace(self.jsgraph().zero_constant().to_node_ptr());
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_number(&self, node: Ptr<Node>) -> Reduction {
        // Try to reduce the input first.
        let input = node.input_at(0);
        let reduction = self.reduce_js_to_number_input(input);
        if reduction.changed() {
            self.replace_with_value(node, reduction.replacement(), Ptr::null(), Ptr::null());
            return reduction;
        }
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::plain_primitive()) {
            self.relax_effects_and_controls(node);
            node.trim_input_count(1);
            // For a plain_primitive, ToNumeric is the same as ToNumber.
            let node_type = NodeProperties::get_type(node);
            NodeProperties::set_type(node, Type::intersect(node_type, Type::number(), self.graph().zone()));
            NodeProperties::change_op(node, self.simplified().plain_primitive_to_number());
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_bigint(&self, node: Ptr<Node>) -> Reduction {
        // TODO(panq): Reduce constant inputs.
        let input = node.input_at(0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::bigint()) {
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
            return Reducer::changed(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_bigint_convert_number(&self, node: Ptr<Node>) -> Reduction {
        // TODO(panq): Reduce constant inputs.
        let input = node.input_at(0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::bigint()) {
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
            return Reducer::changed(input);
        } else if input_type.is(Type::signed32_or_minus_zero()) || input_type.is(Type::unsigned32_or_minus_zero()) {
            self.relax_effects_and_controls(node);
            node.trim_input_count(1);
            let node_type = NodeProperties::get_type(node);
            NodeProperties::set_type(node, Type::intersect(node_type, Type::signed_bigint64(), self.graph().zone()));
            NodeProperties::change_op(node, self.simplified().integral32_or_minus_zero_to_bigint());
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_numeric(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::non_bigint_primitive()) {
            // ToNumeric(x:primitive\bigint) => ToNumber(x)
            NodeProperties::change_op(node, self.javascript().to_number());
            let node_type = NodeProperties::get_type(node);
            NodeProperties::set_type(node, Type::intersect(node_type, Type::number(), self.graph().zone()));
            return Reducer::changed(node).followed_by(self.reduce_js_to_number(node));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_string_input(&self, input: Ptr<Node>) -> Reduction {
        if matches!(input.opcode(), IrOpcodeValue::JSToString) {
            // Recursively try to reduce the input first.
            let result = self.reduce_js_to_string(input);
            if result.changed() {
                return result;
            }
            // JSToString(JSToString(x)) => JSToString(x)
            return Reducer::changed(input);
        }
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::string()) {
            // JSToString(x:string) => x
            return Reducer::changed(input);
        }
        if input_type.is(Type::boolean()) {
            return AdvancedReducer::replace(self.graph().new_node_with_3_nodes(
                self.common().select(MachineRepresentation::Tagged, BranchHint::None, BranchSemantics::Unspecified),
                input,
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(self.factory().true_string())),
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(self.factory().false_string())),
            ));
        }
        if input_type.is(Type::undefined()) {
            return AdvancedReducer::replace(
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(self.factory().undefined_string())),
            );
        }
        if input_type.is(Type::null()) {
            return AdvancedReducer::replace(
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(self.factory().null_string())),
            );
        }
        if input_type.is(Type::nan()) {
            return AdvancedReducer::replace(
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(self.factory().nan_string())),
            );
        }
        if input_type.is(Type::number()) {
            return AdvancedReducer::replace(
                self.graph().new_node_with_node(self.simplified().number_to_string(), input),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_string(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSToString));
        // Try to reduce the input first.
        let input = node.input_at(0);
        let reduction = self.reduce_js_to_string_input(input);
        if reduction.changed() {
            self.replace_with_value(node, reduction.replacement(), Ptr::null(), Ptr::null());
            return reduction;
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_object(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSToObject));
        let receiver = NodeProperties::get_value_input(node, 0);
        let receiver_type = NodeProperties::get_type(receiver);
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        if receiver_type.is(Type::receiver()) {
            self.replace_with_value(node, receiver, effect, control);
            return AdvancedReducer::replace(receiver);
        }
        // Check whether {receiver} is a spec object.
        let check = self.graph().new_node_with_node(self.simplified().object_is_receiver(), receiver);
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let etrue = effect;
        let rtrue = receiver;
        let mut if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let mut efalse = effect;
        // Convert {receiver} using the ToObjectStub.
        let callable = Builtins::CallableFor(self.isolate(), builtin::ToObject);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.graph().zone(),
            Ptr::to(&mut callable.descriptor()),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            node.op().properties(),
            StubCallMode::CallCodeObject,
        );
        if_false = self.graph().new_node_with_6_nodes(
            self.common().call(call_descriptor),
            self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
            receiver,
            context,
            frame_state,
            efalse,
            if_false,
        );
        efalse = if_false;
        let rfalse = efalse;
        let call = rfalse;
        // We preserve the type of {node}. This is generally useful (to  enable
        // type-based optimizations), and is also required in order to help
        // verification of TypeGuards.
        NodeProperties::set_type(call, NodeProperties::get_type(node));
        // Update potential {if_exception} uses of {node} to point to the above
        // ToObject stub call node instead. Note that the stub can only throw on
        // receivers that can be null or undefined.
        let mut on_exception: Ptr<Node> = Ptr::null();
        if receiver_type.maybe(Type::null_or_undefined()) && NodeProperties::is_exceptional_call(node, on_exception.p())
        {
            NodeProperties::replace_control_input(on_exception, if_false, 0);
            NodeProperties::replace_effect_input(on_exception, efalse, 0);
            if_false = self.graph().new_node_with_node(self.common().if_success(), if_false);
            self.revisit(on_exception);
        }
        control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, control);
        // Morph the {node} into an appropriate Phi.
        self.replace_with_value(node, node, effect, control);
        node.replace_input(0, rtrue);
        node.replace_input(1, rfalse);
        node.replace_input(2, control);
        node.trim_input_count(3);
        NodeProperties::change_op(node, self.common().phi(MachineRepresentation::Tagged, 2));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_load_named(&self, node: Ptr<Node>) -> Reduction {
        let n = JSLoadNamedNode::new(node);
        let receiver = n.object().to_node_ptr();
        let receiver_type = NodeProperties::get_type(receiver);
        let name = named_access_of(node.op()).name();
        let length_str = self.broker().length_string().base.base;
        // Optimize "length" property of strings.
        if name.equals(length_str.base.base) && receiver_type.is(Type::string()) {
            let value = self.graph().new_node_with_node(self.simplified().string_length(), receiver);
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_has_in_prototype_chain(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSHasInPrototypeChain));
        let mut value = NodeProperties::get_value_input(node, 0);
        let value_type = NodeProperties::get_type(value);
        let prototype = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        // If {value} cannot be a receiver, then it cannot have {prototype} in
        // it's prototype chain (all Primitive values have a null prototype).
        if value_type.is(Type::primitive()) {
            value = self.jsgraph().false_constant().to_node_ptr();
            self.replace_with_value(node, value, effect, control);
            return AdvancedReducer::replace(value);
        }
        let check0 = self.graph().new_node_with_node(self.simplified().object_is_smi(), value);
        let branch0 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            check0,
            control,
        );
        let if_true0 = self.graph().new_node_with_node(self.common().if_true(), branch0);
        let etrue0 = effect;
        let vtrue0 = self.jsgraph().false_constant().to_node_ptr();
        control = self.graph().new_node_with_node(self.common().if_false(), branch0);
        // Loop through the {value}s prototype chain looking for the {prototype}.
        control = self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            control,
            control,
        );
        let loop_ = control;
        effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), effect, effect, loop_);
        let eloop = effect;
        let terminate = self.graph().new_node_with_2_nodes(self.common().terminate(), eloop, loop_);
        self.merge_control_to_end(self.graph(), self.common(), terminate);
        value = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Tagged, 2),
            value,
            value,
            loop_,
        );
        let vloop = value;
        NodeProperties::set_type(vloop, Type::non_internal());
        // Load the {value} map and instance type.
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                SharedFlag::new(false),
            ))),
            value,
            effect,
            control,
        );
        let value_map = effect;
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_instance_type())),
            value_map,
            effect,
            control,
        );
        let value_instance_type = effect;
        // Check if the {value} is a special receiver, because for special
        // receivers, i.e. proxies or API values that need access checks,
        // we have to use the %HasInPrototypeChain runtime function instead.
        let check1 = self.graph().new_node_with_2_nodes(
            self.simplified().number_less_than_or_equal(),
            value_instance_type,
            self.jsgraph().constant_no_hole(instance_types::LAST_SPECIAL_RECEIVER_TYPE as f64),
        );
        let branch1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            check1,
            control,
        );
        control = self.graph().new_node_with_node(self.common().if_false(), branch1);
        let mut if_true1 = self.graph().new_node_with_node(self.common().if_true(), branch1);
        let etrue1 = effect;
        // Check if the {value} is not a receiver at all.
        let check10 = self.graph().new_node_with_2_nodes(
            self.simplified().number_less_than(),
            value_instance_type,
            self.jsgraph().constant_no_hole(instance_types::FIRST_JS_RECEIVER_TYPE as f64),
        );
        let branch10 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            check10,
            if_true1,
        );
        // A primitive value cannot match the {prototype} we're looking for.
        if_true1 = self.graph().new_node_with_node(self.common().if_true(), branch10);
        let vtrue1 = self.jsgraph().false_constant().to_node_ptr();
        let mut if_false1 = self.graph().new_node_with_node(self.common().if_false(), branch10);
        let mut efalse1 = etrue1;
        // Slow path, need to call the %HasInPrototypeChain runtime function.
        if_false1 = self.graph().new_node_with_6_nodes(
            self.javascript().call_runtime(FunctionId::HasInPrototypeChain),
            value,
            prototype,
            context,
            frame_state,
            efalse1,
            if_false1,
        );
        efalse1 = if_false1;
        let vfalse1 = efalse1;
        // Replace any potential {if_exception} uses of {node} to catch
        // exceptions from this %HasInPrototypeChain runtime call instead.
        let mut on_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, on_exception.p()) {
            NodeProperties::replace_control_input(on_exception, vfalse1, 0);
            NodeProperties::replace_effect_input(on_exception, efalse1, 0);
            if_false1 = self.graph().new_node_with_node(self.common().if_success(), vfalse1);
            self.revisit(on_exception);
        }
        // Load the {value} prototype.
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_prototype())),
            value_map,
            effect,
            control,
        );
        let value_prototype = effect;
        // Check if we reached the end of {value}s prototype chain.
        let check2 =
            self.graph().new_node(self.simplified().reference_equal(), value_prototype, self.jsgraph().null_constant());
        let branch2 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check2,
            control,
        );
        let if_true2 = self.graph().new_node_with_node(self.common().if_true(), branch2);
        let etrue2 = effect;
        let vtrue2 = self.jsgraph().false_constant().to_node_ptr();
        control = self.graph().new_node_with_node(self.common().if_false(), branch2);
        // Check if we reached the {prototype}.
        let check3 =
            self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), value_prototype, prototype);
        let branch3 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check3,
            control,
        );
        let if_true3 = self.graph().new_node_with_node(self.common().if_true(), branch3);
        let etrue3 = effect;
        let vtrue3 = self.jsgraph().true_constant().to_node_ptr();
        control = self.graph().new_node_with_node(self.common().if_false(), branch3);
        // Close the loop.
        vloop.replace_input(1, value_prototype);
        eloop.replace_input(1, effect);
        loop_.replace_input(1, control);
        control = self.graph().new_node_with_5_nodes(
            self.common().merge(5),
            if_true0,
            if_true1,
            if_true2,
            if_true3,
            if_false1,
        );
        effect = self.graph().new_node_with_6_nodes(
            self.common().effect_phi(5),
            etrue0,
            etrue1,
            etrue2,
            etrue3,
            efalse1,
            control,
        );
        // Morph the {node} into an appropriate Phi.
        self.replace_with_value(node, node, effect, control);
        node.replace_input(0, vtrue0);
        node.replace_input(1, vtrue1);
        node.replace_input(2, vtrue2);
        node.replace_input(3, vtrue3);
        node.replace_input(4, vfalse1);
        node.replace_input(5, control);
        node.trim_input_count(6);
        NodeProperties::change_op(node, self.common().phi(MachineRepresentation::Tagged, 5));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_ordinary_has_instance(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSOrdinaryHasInstance));
        let constructor = NodeProperties::get_value_input(node, 0);
        let constructor_type = NodeProperties::get_type(constructor);
        let object = NodeProperties::get_value_input(node, 1);
        let object_type = NodeProperties::get_type(object);
        // Check if the {constructor} cannot be callable.
        // See ES6 section 7.3.19 OrdinaryHasInstance ( C, O ) step 1.
        if !constructor_type.maybe(Type::callable()) {
            let value = self.jsgraph().false_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        // If the {constructor} cannot be a JSBoundFunction and then {object}
        // cannot be a JSReceiver, then this can be constant-folded to false.
        // See ES6 section 7.3.19 OrdinaryHasInstance ( C, O ) step 2 and 3.
        if !object_type.maybe(Type::receiver()) && !constructor_type.maybe(Type::bound_function()) {
            let value = self.jsgraph().false_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_has_context_extension(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSHasContextExtension));
        let depth = *op_parameter::<usize, OpEqualTo<usize>, OpHash<usize>>(node.op());
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut context = TNode::<Context>::unchecked_cast(NodeProperties::get_context_input(node));
        let control = NodeProperties::get_control_input(node, 0);
        rt::object!(
            gasm = JSGraphAssembler::construct(
                self.broker(),
                self.jsgraph,
                self.jsgraph.zone(),
                BranchSemantics::JS,
                Ptr::to(
                    &mut rt::scoped(optional::<
                        function<*const __policy_storage, *mut Node>,
                        OptionalMoveBaseFnFunction_21,
                    >::from_nullopt_t(NULLOPT))
                    .0
                ),
                false
            )
        );
        gasm.initialize_effect_control(effect, control);
        for _ in 0..depth {
            context = gasm.load_field::<Context>(
                Ptr::to(&mut AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize)),
                TNode::from_t_node_context(context),
            );
        }
        let scope_info = gasm.load_field::<ScopeInfo>(
            Ptr::to(&mut AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize)),
            TNode::from_t_node_context(context),
        );
        let scope_info_flags = gasm.enter_machine_graph::<Word32T, _>(
            gasm.load_field::<Word32T>(
                Ptr::to(&mut AccessBuilder::for_scope_info_flags()),
                TNode::from_t_node_scope_info(scope_info),
            ),
            UseInfo::truncating_word32(),
        );
        let flags_masked = gasm.word32_and(
            SloppyTNode::from_t_node(scope_info_flags),
            SloppyTNode::from_t_node_2(gasm.uint32_constant(<BitField<bool, 25, 1>>::MASK_BOOL)),
        );
        let no_extension =
            TNode::<Word32T>::from_t_node(gasm.word32_equal(
                SloppyTNode::from_t_node(flags_masked),
                SloppyTNode::from_t_node_2(gasm.uint32_constant(0)),
            ));
        let has_extension =
            TNode::<Word32T>::from_t_node(gasm.word32_equal(
                SloppyTNode::from_t_node(no_extension),
                SloppyTNode::from_t_node_2(gasm.uint32_constant(0)),
            ));
        let has_extension_boolean =
            gasm.exit_machine_graph::<Boolean, _>(has_extension, MachineRepresentation::Bit, Type::boolean());
        self.replace_with_value(
            node,
            has_extension_boolean.to_node_ptr(),
            gasm.effect().to_node_ptr(),
            gasm.control().to_node_ptr(),
        );
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_load_context_no_cell(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSLoadContextNoCell));
        let access = context_access_of(node.op());
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut context = NodeProperties::get_context_input(node);
        let control = NodeProperties::get_control_input(node, 0);
        let mut i: usize = 0;
        while i < access.depth() {
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_context_slot_known_pointer(
                    ContextField::PREVIOUS_INDEX as usize,
                ))),
                context,
                effect,
                control,
            );
            context = effect;
            i += 1;
        }
        node.replace_input(0, context);
        node.replace_input(1, effect);
        NodeProperties::change_op(
            node,
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_context_slot(access.index()))),
        );
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_load_context(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSLoadContext));
        let access = context_access_of(node.op());
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        rt::object!(
            gasm = JSGraphAssembler::construct(
                self.broker(),
                self.jsgraph(),
                self.jsgraph().zone(),
                BranchSemantics::JS,
                Ptr::to(
                    &mut rt::scoped(optional::<
                        function<*const __policy_storage, *mut Node>,
                        OptionalMoveBaseFnFunction_21,
                    >::from_nullopt_t(NULLOPT))
                    .0
                ),
                false
            )
        );
        gasm.initialize_effect_control(effect, control);
        let mut context = TNode::<Context>::unchecked_cast(NodeProperties::get_context_input(node));
        let mut i: usize = 0;
        while i < access.depth() {
            context = gasm.load_field::<Context>(
                Ptr::to(&mut AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize)),
                TNode::from_t_node_context(context),
            );
            i += 1;
        }
        let value = gasm.load_field::<Object>(
            Ptr::to(&mut AccessBuilder::for_context_slot(access.index())),
            TNode::from_t_node_context(context),
        );
        let result: TNode<Object> = {
            rt::temp!(t, IfBuilder1<Object, Boolean>);
            gasm.select_if::<Object>(t.p(), gasm.object_is_smi(value));
            rt::temp!(t_11, function_3<TNode<Object>>);
            rt::temp!(t_12, function_3<TNode<Object>>);
            t.live().then({
                *t_11.p().m() = rt::function!(move || value);
                t_11.live()
            }).else_({
                *t_12.p().m() = rt::function!(move || -> TNode<Object> {
                    let value_map = gasm.load_map(TNode::unchecked_cast(value.to_node_ptr()));
                    rt::object!(IfBuilder1<Object, Boolean>, t_2 = gasm.select_if::<Object>(gasm.is_context_cell_map(TNode::from_t_node_map(value_map))));
                    rt::temp!(t_9, function_3<TNode<Object>>);
                    rt::temp!(t_10, function_3<TNode<Object>>);
                    t_2.then({
                        *t_9.p().m() = rt::function!(move || -> TNode<Object> {
                            let mut heap_value = TNode::<HeapObject>::unchecked_cast(value.to_node_ptr());
                            let mut state = gasm.load_field::<Int32T>(Ptr::to(&mut AccessBuilder::for_context_cell_state()), heap_value);
                            const { assert!(ContextCellState::Const as i32 == 0) };
                            const { assert!(ContextCellState::Smi as i32 == 1) };
                            rt::object!(IfBuilder1<Object, Word32T>, t_3 = gasm.machine_select_if::<Object>(TNode::<Word32T>::from_t_node(gasm.int32_less_than_or_equal(SloppyTNode::from_t_node(state), SloppyTNode::new(gasm.int32_constant(ContextCellState::Smi as i32))))));
                            rt::temp!(t_7, function_3<TNode<Object>>);
                            rt::temp!(t_8, function_3<TNode<Object>>);
                            t_3.then({
                                let heap_value = heap_value.p();
                                *t_7.p().m() = rt::function!(move || gasm.load_field::<Object>(Ptr::to(&mut AccessBuilder::for_context_cell_tagged_value()), *heap_value));
                                t_7.live()
                            }).else_({
                                let state = state.p();
                                let heap_value = heap_value.p();
                                *t_8.p().m() = rt::function!(move || -> TNode<Object> {
                                    rt::object!(IfBuilder1<Object, Word32T>, t_4 = gasm.machine_select_if::<Object>(TNode::<Word32T>::from_t_node(gasm.word32_equal(SloppyTNode::from_t_node_2(*state), SloppyTNode::new(gasm.int32_constant(ContextCellState::Int32 as i32))))));
                                    rt::temp!(t_5, function_3<TNode<Object>>);
                                    rt::temp!(t_6, function_3<TNode<Object>>);
                                    t_4.then({
                                        t_5.p().construct(JSTypedLoweringReduceJSLoadContextClosure { gasm, heap_value });
                                        t_5.live()
                                    }).else_({
                                        t_6.p().construct(JSTypedLoweringReduceJSLoadContextClosure_2 { gasm, heap_value });
                                        t_6.live()
                                    }).value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>()
                                });
                                t_8.live()
                            }).value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>()
                        });
                        t_9.live()
                    }).else_({
                        *t_10.p().m() = rt::function!(move || value);
                        t_10.live()
                    }).expect_false().value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>()
                });
                t_12.live()
            }).value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>()
        };
        self.replace_with_value(node, result.to_node_ptr(), gasm.effect().to_node_ptr(), gasm.control().to_node_ptr());
        Reducer::changed(node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringReduceJSLoadContextClosure {
    pub gasm: Ptr<JSGraphAssembler>,
    pub heap_value: Ptr<TNode<HeapObject>>,
}

impl JSTypedLoweringReduceJSLoadContextClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<Number> {
        self.gasm.load_field::<Number>(Ptr::to(&mut AccessBuilder::for_context_cell_int32_value()), *self.heap_value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringReduceJSLoadContextClosure_2 {
    pub gasm: Ptr<JSGraphAssembler>,
    pub heap_value: Ptr<TNode<HeapObject>>,
}

impl JSTypedLoweringReduceJSLoadContextClosure_2 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<Number> {
        self.gasm.load_field::<Number>(Ptr::to(&mut AccessBuilder::for_context_cell_float64_value()), *self.heap_value)
    }
}

impl JSTypedLowering {
    pub unsafe fn reduce_js_store_context_no_cell(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSStoreContextNoCell));
        let access = context_access_of(node.op());
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut context = NodeProperties::get_context_input(node);
        let control = NodeProperties::get_control_input(node, 0);
        let value = NodeProperties::get_value_input(node, 0);
        let mut i: usize = 0;
        while i < access.depth() {
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_context_slot_known_pointer(
                    ContextField::PREVIOUS_INDEX as usize,
                ))),
                context,
                effect,
                control,
            );
            context = effect;
            i += 1;
        }
        node.replace_input(0, context);
        node.replace_input(1, value);
        node.replace_input(2, effect);
        NodeProperties::change_op(
            node,
            self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_context_slot(access.index())), true),
        );
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_store_context(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSStoreContext));
        let access = context_access_of(node.op());
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        rt::object!(
            gasm = JSGraphAssembler::construct(
                self.broker(),
                self.jsgraph(),
                self.jsgraph().zone(),
                BranchSemantics::JS,
                Ptr::to(
                    &mut rt::scoped(optional::<
                        function<*const __policy_storage, *mut Node>,
                        OptionalMoveBaseFnFunction_21,
                    >::from_nullopt_t(NULLOPT))
                    .0
                ),
                false
            )
        );
        gasm.initialize_effect_control(effect, control);
        let mut context = TNode::<Context>::unchecked_cast(NodeProperties::get_context_input(node));
        let mut i: usize = 0;
        while i < access.depth() {
            context = gasm.load_field::<Context>(
                Ptr::to(&mut AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize)),
                TNode::from_t_node_context(context),
            );
            i += 1;
        }
        let old_value = gasm.load_field::<Object>(
            Ptr::to(&mut AccessBuilder::for_context_slot(access.index())),
            TNode::from_t_node_context(context),
        );
        let new_value = TNode::<Object>::unchecked_cast(NodeProperties::get_value_input(node, 0));
        {
            rt::object!(IfBuilder0, t = gasm.if_(gasm.object_is_smi(old_value)));
            rt::temp!(t_5, function_6);
            rt::temp!(t_6, function_6);
            t.then({
                let context = context.p();
                *t_5.p().m() = rt::function!(move || {
                    gasm.store_field(
                        Ptr::to(&mut AccessBuilder::for_context_slot(access.index())),
                        context.to_node_ptr(),
                        new_value.to_node_ptr(),
                    );
                });
                t_5.live()
            })
            .else_({
                let context = context.p();
                *t_6.p().m() = rt::function!(move || {
                    let old_value_map = gasm.load_map(TNode::unchecked_cast(old_value.to_node_ptr()));
                    rt::object!(
                        IfBuilder0,
                        t_2 = gasm.if_(gasm.is_context_cell_map(TNode::from_t_node_map(old_value_map)))
                    );
                    rt::temp!(t_3, function_6);
                    rt::temp!(t_4, function_6);
                    t_2.then({
                        *t_3.p().m() = rt::function!(move || {
                            gasm.detach_context_cell(
                                TNode::from_t_node_context(*context),
                                new_value,
                                access.index() as i32,
                                frame_state,
                            );
                        });
                        t_3.live()
                    })
                    .else_({
                        *t_4.p().m() = rt::function!(move || {
                            gasm.store_field(
                                Ptr::to(&mut AccessBuilder::for_context_slot(access.index())),
                                context.to_node_ptr(),
                                new_value.to_node_ptr(),
                            );
                        });
                        t_4.live()
                    })
                    .expect_false();
                });
                t_6.live()
            });
        }
        self.replace_with_value(
            node,
            gasm.effect().to_node_ptr(),
            gasm.effect().to_node_ptr(),
            gasm.control().to_node_ptr(),
        );
        Reducer::changed(node)
    }

    /// Helper for reduce_js_load_module and reduce_js_store_module.
    pub unsafe fn build_get_module_cell(&self, node: Ptr<Node>) -> Ptr<Node> {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSLoadModule)
                || matches!(node.opcode(), IrOpcodeValue::JSStoreModule)
        );
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let cell_index = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op());
        let module = NodeProperties::get_value_input(node, 0);
        let module_type = NodeProperties::get_type(module);
        if module_type.is_heap_constant() {
            let module_constant = module_type.as_heap_constant().ref_().as_source_text_module();
            let cell_constant = module_constant.get_cell(self.broker(), cell_index);
            if cell_constant.has_value() {
                return self.jsgraph().constant_no_hole_object_ref(cell_constant.deref().base.base, self.broker());
            }
        }
        let field_access: FieldAccess;
        let index: i32;
        if matches!(SourceTextModuleDescriptor::get_cell_index_kind(cell_index), CellIndexKind::Export) {
            field_access = AccessBuilder::for_module_regular_exports();
            index = cell_index.wrapping_sub(1);
        } else {
            rt::dcheck!(matches!(SourceTextModuleDescriptor::get_cell_index_kind(cell_index), CellIndexKind::Import));
            field_access = AccessBuilder::for_module_regular_imports();
            index = cell_index.wrapping_neg().wrapping_sub(1);
        }
        effect =
            self.graph().new_node_with_3_nodes(self.simplified().load_field(field_access.p()), module, effect, control);
        let array = effect;
        self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_fixed_array_slot(
                index as usize,
                WriteBarrierKind::FullWriteBarrier,
            ))),
            array,
            effect,
            control,
        )
    }

    pub unsafe fn reduce_js_load_module(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSLoadModule));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let cell = self.build_get_module_cell(node);
        if cell.op().effect_output_count() > 0 {
            effect = cell;
        }
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_cell_value())),
            cell,
            effect,
            control,
        );
        let value = effect;
        self.replace_with_value(node, value, effect, control);
        Reducer::changed(value)
    }

    pub unsafe fn reduce_js_store_module(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSStoreModule));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        // DCHECK_EQ(SourceTextModuleDescriptor::get_cell_index_kind(op_parameter<int32_t>(node->op())),
        //     SourceTextModuleDescriptor::Export);
        let cell = self.build_get_module_cell(node);
        if cell.op().effect_output_count() > 0 {
            effect = cell;
        }
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_cell_value()), true),
            cell,
            value,
            effect,
            control,
        );
        self.replace_with_value(node, effect, effect, control);
        Reducer::changed(value)
    }
}

pub unsafe fn reduce_builtin(
    jsgraph: Ptr<JSGraph>,
    node: Ptr<Node>,
    builtin: Builtin,
    arity: i32,
    flags: Flags<CallDescriptorFlag, u32>,
) {
    // Patch {node} to a direct c_entry call.
    // ----------- A r g u m e n t s -----------
    // -- 0: c_entry
    // --- Stack args ---
    // -- 1: new_target
    // -- 2: target
    // -- 3: argc, including the receiver and implicit args (Smi)
    // -- 4: padding
    // -- 5: receiver
    // -- [6, 6 + n[: the n actual arguments passed to the builtin
    // --- Register args ---
    // -- 6 + n: the C entry point
    // -- 6 + n + 1: argc (Int32)
    // -----------------------------------

    // These SBXCHECKs are a defense-in-depth measure to ensure that we always
    // generate valid calls here (with matching signatures).
    sbxcheck!(
        Builtins::IsCpp(builtin) && Builtins::IsEnabledAndNotJSTrampoline(builtin),
        c"Builtins::IsCpp(builtin) && Builtins::IsEnabledAndNotJSTrampoline(builtin)"
    );
    sbxcheck_ge!(
        arity.wrapping_add(kJSArgcReceiverSlots),
        Builtins::GetFormalParameterCount(builtin),
        c"arity + kJSArgcReceiverSlots >= Builtins::GetFormalParameterCount(builtin)"
    );
    // The logic contained here is mirrored in Builtins::Adaptor.
    // Keep these in sync.

    let target = node.input_at(JSCallOrConstructNode::target_index());
    // Unify representations between construct and call nodes. For construct
    // nodes, the receiver is undefined. For call nodes, the new_target is
    // undefined.
    let zone = jsgraph.zone();
    let new_target: Ptr<Node>;
    if matches!(node.opcode(), IrOpcodeValue::JSConstruct) {
        new_target = JSConstructNode::new(node).new_target().to_node_ptr();
        node.replace_input(JSConstructNode::new_target_index(), jsgraph.undefined_constant().to_node_ptr());
        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&JSConstructNode::new(node)));
    } else {
        new_target = jsgraph.undefined_constant().to_node_ptr();
        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&JSCallNode::new(node)));
    }
    // CPP builtins are implemented in C++, and we can inline it.
    // CPP builtins create a builtin exit frame.
    let has_builtin_exit_frame = true;
    let stub = jsgraph.c_entry_stub_constant(1, ArgvMode::Stack, has_builtin_exit_frame);
    node.replace_input(0, stub);
    let argc = arity.wrapping_add(BuiltinArguments::NUM_EXTRA_ARGS_WITH_RECEIVER);
    let argc_node = jsgraph.constant_no_hole(argc as f64);
    const { assert!(BuiltinArguments::NEW_TARGET_INDEX == 0) };
    const { assert!(BuiltinArguments::TARGET_INDEX == 1) };
    node.insert_input(zone, 1, new_target);
    node.insert_input(zone, 2, target);
    node.insert_input(zone, 3, argc_node);
    // No padding required.
    const { assert!(BuiltinArguments::NUM_EXTRA_ARGS == 3) };
    let mut cursor =
        arity.wrapping_add(REDUCE_BUILTIN_STUB).wrapping_add(BuiltinArguments::NUM_EXTRA_ARGS_WITH_RECEIVER);
    let entry = Builtins::CppEntryOf(builtin);
    let entry_ref = ExternalReference::create_usize(entry, ExternalReferenceType::BUILTIN_CALL);
    let entry_node = jsgraph.external_constant(entry_ref);
    node.insert_input(zone, cursor, entry_node);
    cursor = cursor.wrapping_add(1);
    node.insert_input(zone, cursor, argc_node);
    cursor = cursor.wrapping_add(1);
    let debug_name = Builtins::name(builtin);
    let properties = node.op().properties();
    let call_descriptor = Linkage::get_cpp_builtin_call_descriptor(zone, argc, debug_name, properties, flags);
    NodeProperties::change_op(node, jsgraph.common().call(call_descriptor));
}

pub const REDUCE_BUILTIN_STUB: i32 = 1;

impl JSTypedLowering {
    pub unsafe fn reduce_js_construct_forward_varargs(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSConstructForwardVarargs));
        let p = *construct_forward_varargs_parameters_of(node.op());
        rt::dcheck!(2 <= p.arity());
        let arity = p.arity().wrapping_sub(2) as i32;
        let start_index = p.start_index() as i32;
        let target = NodeProperties::get_value_input(node, 0);
        let target_type = NodeProperties::get_type(target);
        // Check if {target} is a JSFunction.
        if target_type.is_heap_constant() && target_type.as_heap_constant().ref_().is_js_function() {
            // Only optimize [[Construct]] here if {function} is a Constructor.
            let function = target_type.as_heap_constant().ref_().as_js_function();
            if !function.map(self.broker()).is_constructor() {
                return Reducer::no_change();
            }
            // Patch {node} to an indirect call via construct_function_forward_varargs.
            let callable = CodeFactory::construct_function_forward_varargs(self.isolate());
            node.insert_input(
                self.graph().zone(),
                0,
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
            );
            node.insert_input(
                self.graph().zone(),
                3,
                self.jsgraph().constant_no_hole(js_parameter_count(arity) as f64),
            );
            node.insert_input(self.graph().zone(), 4, self.jsgraph().constant_no_hole(start_index as f64));
            node.insert_input(self.graph().zone(), 5, self.jsgraph().undefined_constant().to_node_ptr());
            NodeProperties::change_op(
                node,
                self.common().call(Linkage::get_stub_call_descriptor(
                    self.graph().zone(),
                    Ptr::to(&mut callable.descriptor()),
                    arity.wrapping_add(1),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                        CallDescriptorFlag::NeedsFrameState,
                    ),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallCodeObject,
                )),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_construct(&self, node: Ptr<Node>) -> Reduction {
        let n = JSConstructNode::new(node);
        let p = n.parameters();
        let arity = p.arity_without_implicit_args();
        let target = n.target().to_node_ptr();
        let target_type = NodeProperties::get_type(target);
        // Check if {target} is a known JSFunction.
        if target_type.is_heap_constant() && target_type.as_heap_constant().ref_().is_js_function() {
            let function = target_type.as_heap_constant().ref_().as_js_function();
            // Only optimize [[Construct]] here if {function} is a Constructor.
            if !function.map(self.broker()).is_constructor() {
                return Reducer::no_change();
            }
            // Patch {node} to an indirect call via the {function}s construct stub.
            let callable = Builtins::CallableFor(
                self.isolate(),
                if function.shared(self.broker()).construct_as_builtin() {
                    builtin::JSBuiltinsConstructStub
                } else {
                    builtin::JSConstructStubGeneric
                },
            );
            node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
            node.insert_input(
                self.graph().zone(),
                0,
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
            );
            node.insert_input(
                self.graph().zone(),
                3,
                self.jsgraph().constant_no_hole(js_parameter_count(arity) as f64),
            );
            node.insert_input(self.graph().zone(), 4, self.jsgraph().undefined_constant().to_node_ptr());
            NodeProperties::change_op(
                node,
                self.common().call(Linkage::get_stub_call_descriptor(
                    self.graph().zone(),
                    Ptr::to(&mut callable.descriptor()),
                    1i32.wrapping_add(arity),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                        CallDescriptorFlag::NeedsFrameState,
                    ),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallCodeObject,
                )),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_call_forward_varargs(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCallForwardVarargs));
        let p = *call_forward_varargs_parameters_of(node.op());
        rt::dcheck!(2 <= p.arity());
        let arity = p.arity().wrapping_sub(2) as i32;
        let start_index = p.start_index() as i32;
        let target = NodeProperties::get_value_input(node, 0);
        let target_type = NodeProperties::get_type(target);
        // Check if {target} is a directly callable JSFunction.
        if target_type.is(Type::callable_function()) {
            // Compute flags for the call.
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            // Patch {node} to an indirect call via call_function_forward_varargs.
            let callable = CodeFactory::call_function_forward_varargs(self.isolate());
            node.insert_input(
                self.graph().zone(),
                0,
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
            );
            node.insert_input(
                self.graph().zone(),
                2,
                self.jsgraph().constant_no_hole(js_parameter_count(arity) as f64),
            );
            node.insert_input(self.graph().zone(), 3, self.jsgraph().constant_no_hole(start_index as f64));
            NodeProperties::change_op(
                node,
                self.common().call(Linkage::get_stub_call_descriptor(
                    self.graph().zone(),
                    Ptr::to(&mut callable.descriptor()),
                    arity.wrapping_add(1),
                    flags,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallCodeObject,
                )),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_call(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let arity = p.arity_without_implicit_args();
        let mut convert_mode = p.convert_mode();
        let target = n.target().to_node_ptr();
        let target_type = NodeProperties::get_type(target);
        let mut receiver = n.receiver().to_node_ptr();
        let receiver_type = NodeProperties::get_type(receiver);
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // Try to infer receiver {convert_mode} from {receiver} type.
        if receiver_type.is(Type::null_or_undefined()) {
            convert_mode = ConvertReceiverMode::NullOrUndefined;
        } else if !receiver_type.maybe(Type::null_or_undefined()) {
            convert_mode = ConvertReceiverMode::NotNullOrUndefined;
        }
        // Check if we know the SharedFunctionInfo of {target}.
        let mut function = OptionalJSFunctionRef::new();
        let mut shared = OptionalSharedFunctionInfoRef::new();
        if target_type.is_heap_constant() && target_type.as_heap_constant().ref_().is_js_function() {
            function =
                OptionalJSFunctionRef::from_ref_js_function_ref(target_type.as_heap_constant().ref_().as_js_function());
            shared = OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(
                Ptr::to(&mut function.arrow()).arrow().shared(self.broker()),
            );
        } else if matches!(target.opcode(), IrOpcodeValue::JSCreateClosure) {
            shared = OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(
                JSCreateClosureNode::new(target).shared_info(),
            );
        } else if matches!(target.opcode(), IrOpcodeValue::CheckClosure) {
            let cell = make_ref_handle::<_, FeedbackCellRef>(self.broker(), feedback_cell_of(target.op()));
            shared = cell.shared_function_info(self.broker());
        }
        if shared.has_value() {
            // Do not inline the call if we need to check whether to break at entry.
            // If this state changes during background compilation, the compilation
            // job will be aborted from the main thread (see
            // Debug::prepare_function_for_debug_execution()).
            if Ptr::to(&mut shared.arrow()).arrow().has_break_info(self.broker()) {
                return Reducer::no_change();
            }
            // Class constructors are callable, but [[Call]] will raise an exception.
            // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
            // We need to check here in addition to JSCallReducer for Realms.
            // TODO(pthier): Consolidate all the class constructor checks.
            if is_class_constructor(Ptr::to(&mut shared.arrow()).arrow().kind()) {
                return Reducer::no_change();
            }
            // Check if we need to convert the {receiver}, but bailout if it would
            // require data from a foreign native context. A closure that is known by its
            // feedback cell only, or that is created here, belongs to the native context
            // of the call site (see JSCallReducer::reduce_js_call).
            if is_sloppy(Ptr::to(&mut shared.arrow()).arrow().language_mode())
                && !Ptr::to(&mut shared.arrow()).arrow().native()
                && !receiver_type.is(Type::receiver())
            {
                let native_context = self.broker().target_native_context();
                if function.has_value()
                    && !Ptr::to(&mut function.arrow())
                        .arrow()
                        .native_context(self.broker())
                        .equals(native_context.base.base.base)
                {
                    return Reducer::no_change();
                }
                let global_proxy = self.jsgraph().constant_no_hole_object_ref(
                    native_context.global_proxy_object(self.broker()).base.base.base.base,
                    self.broker(),
                );
                receiver = effect.assign(self.graph().new_node_node_node_effect_2(
                    self.simplified().convert_receiver(convert_mode),
                    receiver,
                    self.jsgraph().constant_no_hole_object_ref(native_context.base.base.base, self.broker()),
                    global_proxy,
                    effect,
                    control,
                ));
                NodeProperties::replace_value_input(node, receiver, 1);
            }
            // Load the context from the {target}.
            if function.to_bool() {
                NodeProperties::replace_context_input(
                    node,
                    self.jsgraph().constant_no_hole_object_ref(
                        Ptr::to(&mut function.arrow()).arrow().context(self.broker()).base.base,
                        self.broker(),
                    ),
                );
            } else {
                let context = effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_function_context())),
                    target,
                    effect,
                    control,
                ));
                NodeProperties::replace_context_input(node, context);
            }
            // Update the effect dependency for the {node}.
            NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
            // Compute flags for the call.
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            let new_target = self.jsgraph().undefined_constant().to_node_ptr();
            // TODO(412398354): use the dispatch handle here to avoid a runtime check.
            let expected_formal_parameter_count =
                Ptr::to(&mut shared.arrow()).arrow().internal_formal_parameter_count_with_receiver_deprecated();
            if expected_formal_parameter_count > js_parameter_count(arity) {
                rt::dcheck!(expected_formal_parameter_count != kDontAdaptArgumentsSentinel as i32);
                // Formal parameter count without receiver.
                let formal_count = expected_formal_parameter_count - kJSArgcReceiverSlots;
                node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
                // Underapplication. Massage the arguments to match the expected number of
                // arguments.
                for _ in arity..formal_count {
                    node.insert_input(
                        self.graph().zone(),
                        arity.wrapping_add(2),
                        self.jsgraph().undefined_constant().to_node_ptr(),
                    );
                }
                // Patch {node} to a direct call.
                node.insert_input(self.graph().zone(), formal_count.wrapping_add(2), new_target);
                node.insert_input(
                    self.graph().zone(),
                    formal_count.wrapping_add(3),
                    self.jsgraph().constant_no_hole(js_parameter_count(arity) as f64),
                );
                node.insert_input(
                    self.graph().zone(),
                    formal_count.wrapping_add(4),
                    self.jsgraph().constant_no_hole(*PLACEHOLDER_DISPATCH_HANDLE_STATIC.p().value() as f64),
                );
                NodeProperties::change_op(
                    node,
                    self.common().call(Linkage::get_js_call_descriptor_u16(
                        self.graph().zone(),
                        false,
                        js_parameter_count(formal_count),
                        expected_formal_parameter_count as u16,
                        flags,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    )),
                );
            } else if Ptr::to(&mut shared.arrow()).arrow().has_builtin_id()
                && Builtins::IsCpp(Ptr::to(&mut shared.arrow()).arrow().builtin_id())
            {
                // Patch {node} to a direct c_entry call.
                reduce_builtin(self.jsgraph(), node, Ptr::to(&mut shared.arrow()).arrow().builtin_id(), arity, flags);
            } else if Ptr::to(&mut shared.arrow()).arrow().has_builtin_id() {
                let builtin = Ptr::to(&mut shared.arrow()).arrow().builtin_id();
                rt::dcheck!(Builtins::HasJSLinkage(builtin));
                // This SBXCHECK is a defense-in-depth measure to ensure that we always
                // generate valid calls here (with matching signatures).
                sbxcheck_ge!(
                    js_parameter_count(arity),
                    Builtins::GetFormalParameterCount(builtin),
                    c"JSParameterCount(arity) >= Builtins::GetFormalParameterCount(builtin)"
                );
                // Patch {node} to a direct code object call.
                let callable = Builtins::CallableFor(self.isolate(), builtin);
                let descriptor = callable.descriptor();
                let call_descriptor = Linkage::get_stub_call_descriptor(
                    self.graph().zone(),
                    descriptor.p(),
                    1i32.wrapping_add(arity),
                    flags,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallCodeObject,
                );
                let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
                node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
                node.insert_input(self.graph().zone(), 0, stub_code); // Code object.
                node.insert_input(self.graph().zone(), 2, new_target);
                node.insert_input(
                    self.graph().zone(),
                    3,
                    self.jsgraph().constant_no_hole(js_parameter_count(arity) as f64),
                );
                node.insert_input(
                    self.graph().zone(),
                    4,
                    self.jsgraph().constant_no_hole(*PLACEHOLDER_DISPATCH_HANDLE_STATIC.p().value() as f64),
                );
                NodeProperties::change_op(node, self.common().call(call_descriptor));
            } else {
                // Patch {node} to a direct call.
                node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
                node.insert_input(self.graph().zone(), arity.wrapping_add(2), new_target);
                node.insert_input(
                    self.graph().zone(),
                    arity.wrapping_add(3),
                    self.jsgraph().constant_no_hole(js_parameter_count(arity) as f64),
                );
                node.insert_input(
                    self.graph().zone(),
                    arity.wrapping_add(4),
                    self.jsgraph().constant_no_hole(*PLACEHOLDER_DISPATCH_HANDLE_STATIC.p().value() as f64),
                );
                NodeProperties::change_op(
                    node,
                    self.common().call(Linkage::get_js_call_descriptor_u16(
                        self.graph().zone(),
                        false,
                        js_parameter_count(arity),
                        expected_formal_parameter_count as u16,
                        flags,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    )),
                );
            }
            return Reducer::changed(node);
        }
        // Check if {target} is a directly callable JSFunction.
        if target_type.is(Type::callable_function()) {
            // The node will change operators, remove the feedback vector.
            node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
            // Compute flags for the call.
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            // Patch {node} to an indirect call via the call_function builtin.
            let callable = CodeFactory::call_function(self.isolate(), convert_mode);
            node.insert_input(
                self.graph().zone(),
                0,
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
            );
            node.insert_input(
                self.graph().zone(),
                2,
                self.jsgraph().constant_no_hole(js_parameter_count(arity) as f64),
            );
            NodeProperties::change_op(
                node,
                self.common().call(Linkage::get_stub_call_descriptor(
                    self.graph().zone(),
                    Ptr::to(&mut callable.descriptor()),
                    1i32.wrapping_add(arity),
                    flags,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallCodeObject,
                )),
            );
            return Reducer::changed(node);
        }
        // Maybe we did at least learn something about the {receiver}.
        if p.convert_mode() != convert_mode {
            NodeProperties::change_op(
                node,
                self.javascript().call(
                    p.arity(),
                    p.frequency(),
                    p.feedback(),
                    convert_mode,
                    p.speculation_mode(),
                    p.feedback_relation(),
                ),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_for_in_next(&self, node: Ptr<Node>) -> Reduction {
        check!(!V8_FLAGS.forin_enumerator_holder.to_value(), c"!v8_flags.forin_enumerator_holder");
        let n = JSForInNextNode::new(node);
        let receiver = n.receiver().to_node_ptr();
        let cache_array = n.cache_array().to_node_ptr();
        let cache_type = n.cache_type().to_node_ptr();
        let index = n.index().to_node_ptr();
        let context = n.context().to_node_ptr();
        let frame_state = n.frame_state();
        let effect = n.effect();
        let control = n.control();
        // Load the map of the {receiver}.
        let receiver_map = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                SharedFlag::new(false),
            ))),
            receiver,
            effect,
            control,
        ));
        match n.parameters().mode() {
            ForInMode::UseEnumCacheKeys | ForInMode::UseEnumCacheKeysAndIndices => {
                // Ensure that the expected map still matches that of the {receiver}.
                let check =
                    self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), receiver_map, cache_type);
                effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().check_if(DeoptimizeReason::WrongMap, Ptr::to(&mut FeedbackSource::new())),
                    check,
                    effect,
                    control,
                ));
                // Since the change to load_element() below is effectful, we connect
                // node to all effect uses.
                self.replace_with_value(node, node, node, control.to_node_ptr());
                // Morph the {node} into a load_element.
                node.replace_input(0, cache_array);
                node.replace_input(1, index);
                node.replace_input(2, effect.to_node_ptr());
                node.replace_input(3, control.to_node_ptr());
                node.trim_input_count(4);
                let access = AccessBuilder::for_js_for_in_cache_array_element(n.parameters().mode());
                NodeProperties::change_op(node, self.simplified().load_element(access.p()));
                NodeProperties::set_type(node, access.type_);
            }
            ForInMode::Generic => {
                // Load the next {key} from the {cache_array}.
                let key = effect.assign(self.graph().new_node_node_effect(
                    self.simplified().load_element(Ptr::to(&mut AccessBuilder::for_js_for_in_cache_array_element(
                        n.parameters().mode(),
                    ))),
                    cache_array,
                    index,
                    effect,
                    control,
                ));
                // Check if the expected map still matches that of the {receiver}.
                let check =
                    self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), receiver_map, cache_type);
                let branch = self.graph().new_node_control_node(
                    self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
                    check,
                    control,
                );
                let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                // Don't need filtering since expected map still matches that of the
                // {receiver}.
                let etrue = effect.to_node_ptr();
                let vtrue = key;
                let mut if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                // Filter the {key} to check if it's still a valid property of the
                // {receiver} (does the ToName conversion implicitly).
                let callable = Builtins::CallableFor(self.isolate(), builtin::ForInFilter);
                let call_descriptor = Linkage::get_stub_call_descriptor(
                    self.graph().zone(),
                    Ptr::to(&mut callable.descriptor()),
                    callable.descriptor().get_stack_parameter_count(),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                        CallDescriptorFlag::NeedsFrameState,
                    ),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallCodeObject,
                );
                if_false = self.graph().new_node_node_node_node_2(
                    self.common().call(call_descriptor),
                    self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
                    key,
                    receiver,
                    context,
                    frame_state,
                    effect,
                    if_false,
                );
                let efalse = if_false;
                let vfalse = efalse;
                NodeProperties::set_type(vfalse, Type::union_(Type::string(), Type::undefined(), self.graph().zone()));
                // Update potential {if_exception} uses of {node} to point to the above
                // ForInFilter stub call node instead.
                let mut if_exception: Ptr<Node> = Ptr::null();
                if NodeProperties::is_exceptional_call(node, if_exception.p()) {
                    if_false = self.graph().new_node_with_node(self.common().if_success(), vfalse);
                    NodeProperties::replace_control_input(if_exception, vfalse, 0);
                    NodeProperties::replace_effect_input(if_exception, efalse, 0);
                    self.revisit(if_exception);
                }
                control.assign(self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false));
                effect.assign(self.graph().new_node_node_control_node(
                    self.common().effect_phi(2),
                    etrue,
                    efalse,
                    control,
                ));
                self.replace_with_value(node, node, effect.to_node_ptr(), control.to_node_ptr());
                // Morph the {node} into a Phi.
                node.replace_input(0, vtrue);
                node.replace_input(1, vfalse);
                node.replace_input(2, control.to_node_ptr());
                node.trim_input_count(3);
                NodeProperties::change_op(node, self.common().phi(MachineRepresentation::Tagged, 2));
            }
        }
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_for_in_prepare(&self, node: Ptr<Node>) -> Reduction {
        check!(!V8_FLAGS.forin_enumerator_holder.to_value(), c"!v8_flags.forin_enumerator_holder");
        let n = JSForInPrepareNode::new(node);
        let enumerator = n.enumerator().to_node_ptr();
        let effect = n.effect();
        let control = n.control();
        let cache_type = enumerator;
        let cache_array: Ptr<Node>;
        let cache_length: Ptr<Node>;
        match n.parameters().mode() {
            ForInMode::UseEnumCacheKeys | ForInMode::UseEnumCacheKeysAndIndices => {
                // Check that the {enumerator} is a Map.
                // The direct is_map check requires reading of an instance type, so we
                // compare its map against fixed_array_map instead (by definition,
                // the {enumerator} is either the receiver's Map or a FixedArray).
                let check_for_fixed_array = effect.assign(
                    self.graph().new_node_effect_node_control(
                        self.simplified()
                            .compare_maps(ZoneCompactSet::<MapRef>::with_handle(self.broker().fixed_array_map())),
                        enumerator,
                        effect,
                        control,
                    ),
                );
                let check_for_not_fixed_array =
                    self.graph().new_node_with_node(self.simplified().boolean_not(), check_for_fixed_array);
                effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().check_if(DeoptimizeReason::WrongMap, Ptr::to(&mut FeedbackSource::new())),
                    check_for_not_fixed_array,
                    effect,
                    control,
                ));
                // Load the enum cache from the {enumerator} map.
                let descriptor_array = effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_descriptors())),
                    enumerator,
                    effect,
                    control,
                ));
                let enum_cache = effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_descriptor_array_enum_cache())),
                    descriptor_array,
                    effect,
                    control,
                ));
                cache_array = effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_enum_cache_keys())),
                    enum_cache,
                    effect,
                    control,
                ));
                // Load the enum length of the {enumerator} map.
                let bit_field3 = effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_bit_field3())),
                    enumerator,
                    effect,
                    control,
                ));
                const { assert!(BIT_FIELD_SHIFT_0 == 0) };
                cache_length = self.graph().new_node_with_2_nodes(
                    self.simplified().number_bitwise_and(),
                    bit_field3,
                    self.jsgraph().constant_no_hole(<BitField<i32, 0, 10>>::MASK_I32 as f64),
                );
            }
            ForInMode::Generic => {
                // Check if the {enumerator} is a Map or a FixedArray.
                // The direct is_map check requires reading of an instance type, so we
                // compare against fixed array map instead (by definition,
                // the {enumerator} is either the receiver's Map or a FixedArray).
                let check = effect.assign(
                    self.graph().new_node_effect_node_control(
                        self.simplified()
                            .compare_maps(ZoneCompactSet::<MapRef>::with_handle(self.broker().fixed_array_map())),
                        enumerator,
                        effect,
                        control,
                    ),
                );
                let branch = self.graph().new_node_control_node(
                    self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
                    check,
                    control,
                );
                let if_map = self.graph().new_node_with_node(self.common().if_false(), branch);
                let mut etrue = effect.to_node_ptr();
                // Load the enum cache from the {enumerator} map.
                etrue = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_descriptors())),
                    enumerator,
                    etrue,
                    if_map,
                );
                let descriptor_array = etrue;
                etrue = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_descriptor_array_enum_cache())),
                    descriptor_array,
                    etrue,
                    if_map,
                );
                let enum_cache = etrue;
                etrue = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_enum_cache_keys())),
                    enum_cache,
                    etrue,
                    if_map,
                );
                let cache_array_true = etrue;
                // Load the enum length of the {enumerator} map.
                etrue = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_bit_field3())),
                    enumerator,
                    etrue,
                    if_map,
                );
                let bit_field3 = etrue;
                const { assert!(BIT_FIELD_SHIFT_0 == 0) };
                let cache_length_true = self.graph().new_node_with_2_nodes(
                    self.simplified().number_bitwise_and(),
                    bit_field3,
                    self.jsgraph().constant_no_hole(<BitField<i32, 0, 10>>::MASK_I32 as f64),
                );
                let if_fixed_array = self.graph().new_node_with_node(self.common().if_true(), branch);
                let mut efalse = effect.to_node_ptr();
                // The {enumerator} is the FixedArray with the keys to iterate.
                let cache_array_false = enumerator;
                efalse = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_fixed_array_length_legacy())),
                    cache_array_false,
                    efalse,
                    if_fixed_array,
                );
                let cache_length_false = efalse;
                // Rewrite the uses of the {node}.
                control.assign(self.graph().new_node_with_2_nodes(self.common().merge(2), if_map, if_fixed_array));
                effect.assign(self.graph().new_node_node_control_node(
                    self.common().effect_phi(2),
                    etrue,
                    efalse,
                    control,
                ));
                cache_array = self.graph().new_node_node_control_node(
                    self.common().phi(MachineRepresentation::Tagged, 2),
                    cache_array_true,
                    cache_array_false,
                    control,
                );
                cache_length = self.graph().new_node_node_control_node(
                    self.common().phi(MachineRepresentation::Tagged, 2),
                    cache_length_true,
                    cache_length_false,
                    control,
                );
            }
        }
        // Update the uses of {node}.
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            let user = edge.from();
            if NodeProperties::is_effect_edge(edge) {
                edge.update_to(effect.to_node_ptr());
                self.revisit(user);
            } else if NodeProperties::is_control_edge(edge) {
                edge.update_to(control.to_node_ptr());
                self.revisit(user);
            } else {
                rt::dcheck!(NodeProperties::is_value_edge(edge));
                match projection_index_of(user.op()) {
                    0 => {
                        self.replace_with_replacement(user, cache_type);
                    }
                    1 => {
                        self.replace_with_replacement(user, cache_array);
                    }
                    2 => {
                        self.replace_with_replacement(user, cache_length);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            begin.inc();
        }
        node.kill();
        AdvancedReducer::replace(effect.to_node_ptr())
    }

    pub unsafe fn reduce_js_load_message(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSLoadMessage));
        let ref_ = ExternalReference::create(IsolateFieldId::PendingMessage);
        node.replace_input(0, self.jsgraph().external_constant(ref_));
        NodeProperties::change_op(node, self.simplified().load_message());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_store_message(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSStoreMessage));
        let ref_ = ExternalReference::create(IsolateFieldId::PendingMessage);
        let value = NodeProperties::get_value_input(node, 0);
        node.replace_input(0, self.jsgraph().external_constant(ref_));
        node.replace_input(1, value);
        NodeProperties::change_op(node, self.simplified().store_message());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_generator_store(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSGeneratorStore));
        let generator = NodeProperties::get_value_input(node, 0);
        let continuation = NodeProperties::get_value_input(node, 1);
        let offset = NodeProperties::get_value_input(node, 2);
        let context = NodeProperties::get_context_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let value_count = generator_store_value_count_of(node.op());
        let array_field = AccessBuilder::for_js_generator_object_parameters_and_registers();
        let context_field = AccessBuilder::for_js_generator_object_context();
        let continuation_field = AccessBuilder::for_js_generator_object_continuation();
        let input_or_debug_pos_field = AccessBuilder::for_js_generator_object_input_or_debug_pos();
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(array_field.p()),
            generator,
            effect,
            control,
        );
        let array = effect;
        for i in 0..value_count {
            let value = NodeProperties::get_value_input(node, 3i32.wrapping_add(i));
            if value != self.jsgraph().optimized_out_constant().to_node_ptr() {
                effect = self.graph().new_node_with_4_nodes(
                    self.simplified().store_field(
                        Ptr::to(&mut AccessBuilder::for_fixed_array_slot(
                            i as usize,
                            WriteBarrierKind::FullWriteBarrier,
                        )),
                        true,
                    ),
                    array,
                    value,
                    effect,
                    control,
                );
            }
        }
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(context_field.p(), true),
            generator,
            context,
            effect,
            control,
        );
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(continuation_field.p(), true),
            generator,
            continuation,
            effect,
            control,
        );
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(input_or_debug_pos_field.p(), true),
            generator,
            offset,
            effect,
            control,
        );
        self.replace_with_value(node, effect, effect, control);
        Reducer::changed(effect)
    }

    pub unsafe fn reduce_js_generator_restore_continuation(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSGeneratorRestoreContinuation));
        let generator = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let continuation_field = AccessBuilder::for_js_generator_object_continuation();
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(continuation_field.p()),
            generator,
            effect,
            control,
        );
        let continuation = effect;
        let executing = self.jsgraph().constant_no_hole(JSGeneratorObject::GENERATOR_EXECUTING as f64);
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(continuation_field.p(), true),
            generator,
            executing,
            effect,
            control,
        );
        self.replace_with_value(node, continuation, effect, control);
        Reducer::changed(continuation)
    }

    pub unsafe fn reduce_js_generator_restore_context_no_cell(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSGeneratorRestoreContextNoCell));
        let new_op = self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_generator_object_context()));
        // Mutate the node in-place.
        rt::dcheck!(OperatorProperties::has_context_input(node.op()));
        rt::dcheck!(!OperatorProperties::has_context_input(new_op));
        node.remove_input(NodeProperties::first_context_index(node));
        NodeProperties::change_op(node, new_op);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_generator_restore_register(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSGeneratorRestoreRegister));
        let generator = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let index = restore_register_index_of(node.op());
        let array_field = AccessBuilder::for_js_generator_object_parameters_and_registers();
        let element_field = AccessBuilder::for_fixed_array_slot(index as usize, WriteBarrierKind::FullWriteBarrier);
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(array_field.p()),
            generator,
            effect,
            control,
        );
        let array = effect;
        effect =
            self.graph().new_node_with_3_nodes(self.simplified().load_field(element_field.p()), array, effect, control);
        let element = effect;
        let stale = self.jsgraph().stale_register_constant().to_node_ptr();
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(element_field.p(), true),
            array,
            stale,
            effect,
            control,
        );
        self.replace_with_value(node, element, effect, control);
        Reducer::changed(element)
    }

    pub unsafe fn reduce_js_generator_restore_input_or_debug_pos(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos));
        let input_or_debug_pos_field = AccessBuilder::for_js_generator_object_input_or_debug_pos();
        let new_op = self.simplified().load_field(input_or_debug_pos_field.p());
        // Mutate the node in-place.
        rt::dcheck!(OperatorProperties::has_context_input(node.op()));
        rt::dcheck!(!OperatorProperties::has_context_input(new_op));
        node.remove_input(NodeProperties::first_context_index(node));
        NodeProperties::change_op(node, new_op);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_object_is_array(&self, node: Ptr<Node>) -> Reduction {
        let mut value = NodeProperties::get_value_input(node, 0);
        let value_type = NodeProperties::get_type(value);
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        // Constant-fold based on {value} type.
        if value_type.is(Type::array()) {
            value = self.jsgraph().true_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        } else if !value_type.maybe(Type::array_or_proxy()) {
            value = self.jsgraph().false_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        let mut count: i32 = 0;
        rt::local!(values, [Ptr<Node>; 5]);
        rt::local!(effects, [Ptr<Node>; 5]);
        let mut controls = rt::room!([Ptr<Node>; 4]);
        // Check if the {value} is a Smi.
        let mut check = self.graph().new_node_with_node(self.simplified().object_is_smi(), value);
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            check,
            control,
        );
        // The {value} is a Smi.
        *controls.p().cast::<Ptr<Node>>().offset(count as isize).m() =
            self.graph().new_node_with_node(self.common().if_true(), control);
        *effects.cast::<Ptr<Node>>().offset(count as isize).m() = effect;
        *values.cast::<Ptr<Node>>().offset(count as isize).m() = self.jsgraph().false_constant().to_node_ptr();
        count = count.wrapping_add(1);
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        // Load the {value}s instance type.
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                SharedFlag::new(false),
            ))),
            value,
            effect,
            control,
        );
        let value_map = effect;
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_instance_type())),
            value_map,
            effect,
            control,
        );
        let value_instance_type = effect;
        // Check if the {value} is a JSArray.
        check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            value_instance_type,
            self.jsgraph().constant_no_hole(instance_types::JS_ARRAY_TYPE as f64),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        // The {value} is a JSArray.
        *controls.p().cast::<Ptr<Node>>().offset(count as isize).m() =
            self.graph().new_node_with_node(self.common().if_true(), control);
        *effects.cast::<Ptr<Node>>().offset(count as isize).m() = effect;
        *values.cast::<Ptr<Node>>().offset(count as isize).m() = self.jsgraph().true_constant().to_node_ptr();
        count = count.wrapping_add(1);
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        // Check if the {value} is a JSProxy.
        check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            value_instance_type,
            self.jsgraph().constant_no_hole(instance_types::JS_PROXY_TYPE as f64),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            check,
            control,
        );
        // The {value} is neither a JSArray nor a JSProxy.
        *controls.p().cast::<Ptr<Node>>().offset(count as isize).m() =
            self.graph().new_node_with_node(self.common().if_false(), control);
        *effects.cast::<Ptr<Node>>().offset(count as isize).m() = effect;
        *values.cast::<Ptr<Node>>().offset(count as isize).m() = self.jsgraph().false_constant().to_node_ptr();
        count = count.wrapping_add(1);
        control = self.graph().new_node_with_node(self.common().if_true(), control);
        // Let the %ArrayIsArray runtime function deal with the JSProxy {value}.
        control = self.graph().new_node_with_5_nodes(
            self.javascript().call_runtime(FunctionId::ArrayIsArray),
            value,
            context,
            frame_state,
            effect,
            control,
        );
        effect = control;
        value = effect;
        NodeProperties::set_type(value, Type::boolean());
        // Update potential {if_exception} uses of {node} to point to the above
        // %ArrayIsArray runtime call node instead.
        let mut on_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, on_exception.p()) {
            NodeProperties::replace_control_input(on_exception, control, 0);
            NodeProperties::replace_effect_input(on_exception, effect, 0);
            control = self.graph().new_node_with_node(self.common().if_success(), control);
            self.revisit(on_exception);
        }
        // The {value} is neither a JSArray nor a JSProxy.
        *controls.p().cast::<Ptr<Node>>().offset(count as isize).m() = control;
        *effects.cast::<Ptr<Node>>().offset(count as isize).m() = effect;
        *values.cast::<Ptr<Node>>().offset(count as isize).m() = value;
        count = count.wrapping_add(1);
        control = self.graph().new_node_with_input_count(self.common().merge(count), count, controls.p().cast(), false);
        *effects.cast::<Ptr<Node>>().offset(count as isize).m() = control;
        *values.cast::<Ptr<Node>>().offset(count as isize).m() = control;
        effect = self.graph().new_node_with_input_count(
            self.common().effect_phi(count),
            count.wrapping_add(1),
            effects.cast(),
            false,
        );
        value = self.graph().new_node_with_input_count(
            self.common().phi(MachineRepresentation::Tagged, count),
            count.wrapping_add(1),
            values.cast(),
            false,
        );
        self.replace_with_value(node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_js_parse_int(&self, node: Ptr<Node>) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let value_type = NodeProperties::get_type(value);
        let radix = NodeProperties::get_value_input(node, 1);
        let radix_type = NodeProperties::get_type(radix);
        // We need kTenOrUndefined and kZeroOrUndefined because
        // the type representing {0,10} would become the range 1-10.
        if value_type.is(self.type_cache.safe_integer)
            && (radix_type.is(self.type_cache.ten_or_undefined) || radix_type.is(self.type_cache.zero_or_undefined))
        {
            // Number.parseInt(a:safe-integer) -> a
            // Number.parseInt(a:safe-integer,b:#0\/undefined) -> a
            // Number.parseInt(a:safe-integer,b:#10\/undefined) -> a
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_async_function_await(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSAsyncFunctionAwait));
        let async_function_object = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Only optimize when the awaited value is known to be a receiver.
        let value_type = NodeProperties::get_type(value);
        if !value_type.is(Type::receiver()) {
            return Reducer::no_change();
        }
        // We need promise-related protectors to be intact.
        if !self.dependencies().depend_on_promise_hook_protector() {
            return Reducer::no_change();
        }
        if !self.dependencies().depend_on_promise_species_protector() {
            return Reducer::no_change();
        }
        if !self.dependencies().depend_on_promise_then_protector() {
            return Reducer::no_change();
        }
        let promise_map =
            self.broker().target_native_context().promise_function(self.broker()).initial_map(self.broker());
        // Load outer promise before branching — it's the same on both paths
        // and the field never changes after async_function_enter.
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_async_function_object_promise())),
            async_function_object,
            effect,
            control,
        );
        let outer_promise = effect;
        // Branch: is value's map the initial promise map?
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                SharedFlag::new(false),
            ))),
            value,
            effect,
            control,
        );
        let value_map = effect;
        let map_effect = effect;
        let is_promise = self.graph().new_node_with_2_nodes(
            self.simplified().reference_equal(),
            value_map,
            self.jsgraph().constant_no_hole_object_ref(promise_map.base.base, self.broker()),
        );
        let branch_map = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            is_promise,
            control,
        );
        let if_promise = self.graph().new_node_with_node(self.common().if_true(), branch_map);
        let if_not_promise = self.graph().new_node_with_node(self.common().if_false(), branch_map);
        // Branch: is the promise fulfilled (flags == Smi(Fulfilled))?
        // This is a strict check — if has_handler or other bits are set, we fall
        // through to the slow path.  The builtin path uses a masked check.
        let flags = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_object_offset(
                offset_of!(JSPromise, flags) as i32,
                WriteBarrierKind::FullWriteBarrier,
            ))),
            value,
            map_effect,
            if_promise,
        );
        let is_fulfilled = self.graph().new_node_with_2_nodes(
            self.simplified().reference_equal(),
            flags,
            self.jsgraph().smi_constant(PromiseState::Fulfilled as i32),
        );
        let branch_fulfilled = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            is_fulfilled,
            if_promise,
        );
        let if_fulfilled = self.graph().new_node_with_node(self.common().if_true(), branch_fulfilled);
        let if_not_fulfilled = self.graph().new_node_with_node(self.common().if_false(), branch_fulfilled);
        // === Fast path: fulfilled promise with initial map ===
        let mut fast_effect = flags; // load_field is both value and effect.
        let fast_control = if_fulfilled;
        // Extract the fulfilled value.
        fast_effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_object_offset(
                offset_of!(JSPromise, reactions_or_result) as i32,
                WriteBarrierKind::FullWriteBarrier,
            ))),
            value,
            fast_effect,
            fast_control,
        );
        let fulfilled_value = fast_effect;
        // Mark as handled.
        fast_effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(
                Ptr::to(&mut AccessBuilder::for_js_object_offset(
                    offset_of!(JSPromise, flags) as i32,
                    WriteBarrierKind::FullWriteBarrier,
                )),
                true,
            ),
            value,
            self.jsgraph().smi_constant((PromiseState::Fulfilled as u32 | <BitField<bool, 3, 1>>::MASK_BOOL) as i32),
            fast_effect,
            fast_control,
        );
        // Note: resume_mode is NOT set here — the AsyncResumeTask handler in
        // run_single_microtask sets it to kNext before calling
        // ResumeGeneratorTrampoline.

        // Allocate AsyncResumeTask and enqueue.

        fast_effect =
            self.graph().new_node_with_node(self.simplified().get_continuation_preserved_embedder_data(), fast_effect);
        let cped = fast_effect;
        let ab = AllocationBuilder::new(self.jsgraph(), self.broker(), fast_effect, fast_control);
        ab.allocate(size_of::<AsyncResumeTask>() as i32, AllocationType::Young, Type::any());
        ab.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            self.broker().async_resume_task_map().base.base,
        );
        ab.store(
            Ptr::to(&mut AccessBuilder::for_js_object_offset(
                ObjectTraitsMicrotask::CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET,
                WriteBarrierKind::FullWriteBarrier,
            )),
            cped,
        );
        ab.store(
            Ptr::to(&mut AccessBuilder::for_js_object_offset(
                ObjectTraitsAsyncResumeTask::GENERATOR_OFFSET,
                WriteBarrierKind::FullWriteBarrier,
            )),
            async_function_object,
        );
        ab.store(
            Ptr::to(&mut AccessBuilder::for_js_object_offset(
                ObjectTraitsAsyncResumeTask::VALUE_OFFSET,
                WriteBarrierKind::FullWriteBarrier,
            )),
            fulfilled_value,
        );
        ab.store(
            Ptr::to(&mut AccessBuilder::for_js_object_offset(
                ObjectTraitsAsyncResumeTask::KIND_OFFSET,
                WriteBarrierKind::FullWriteBarrier,
            )),
            self.jsgraph().smi_constant(AsyncResumeTaskKind::AsyncFunctionAwait as i32),
        );
        let task = ab.finish();
        fast_effect = task;
        let callable = Builtins::CallableFor(self.isolate(), builtin::EnqueueMicrotask);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.graph().zone(),
            Ptr::to(&mut callable.descriptor()),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
        fast_effect = self.graph().new_node_with_5_nodes(
            self.common().call(call_descriptor),
            stub_code,
            task,
            context,
            fast_effect,
            fast_control,
        );
        // === Slow path: call the async_function_await builtin ===
        // The builtin can call user-defined .then getters, which may throw or trigger
        // lazy deoptimization. A frame state is required so the deoptimizer can
        // reconstruct the frame at this call site.
        let mut slow_control =
            self.graph().new_node_with_2_nodes(self.common().merge(2), if_not_promise, if_not_fulfilled);
        let mut slow_effect =
            self.graph().new_node_with_3_nodes(self.common().effect_phi(2), map_effect, flags, slow_control);
        let await_callable = Builtins::CallableFor(self.isolate(), builtin::AsyncFunctionAwait);
        let await_descriptor = Linkage::get_stub_call_descriptor(
            self.graph().zone(),
            Ptr::to(&mut await_callable.descriptor()),
            await_callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let await_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(await_callable.code()));
        let call = self.graph().new_node_with_7_nodes(
            self.common().call(await_descriptor),
            await_code,
            async_function_object,
            value,
            context,
            frame_state,
            slow_effect,
            slow_control,
        );
        slow_effect = call;
        slow_control = call;
        // The slow-path builtin can throw (e.g. via promise_resolve's .constructor
        // getter). Rewire any if_exception user of {node} to the slow-path call.
        let mut on_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, on_exception.p()) {
            NodeProperties::replace_control_input(on_exception, call, 0);
            NodeProperties::replace_effect_input(on_exception, call, 0);
            slow_control = self.graph().new_node_with_node(self.common().if_success(), call);
            self.revisit(on_exception);
        }
        // === Merge ===
        let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), fast_control, slow_control);
        let effect_phi =
            self.graph().new_node_with_3_nodes(self.common().effect_phi(2), fast_effect, slow_effect, merge);
        self.replace_with_value(node, outer_promise, effect_phi, merge);
        AdvancedReducer::replace(outer_promise)
    }

    pub unsafe fn reduce_js_fulfill_promise(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSFulfillPromise));
        let promise = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // We can only inline FulfillPromise when the promise is freshly allocated
        // with no reactions attached.  This covers the inlined async-function
        // pattern where a trivial async function (no awaits) is inlined:
        //
        //   JSCreatePromise → JSCreateAsyncFunctionObject(promise) →
        //   ... body (no suspend) ... → load_field[Promise] →
        //   JSResolvePromise(promise, primitive) → JSFulfillPromise(promise, value)
        //
        // At TypedLowering time, the promise input is typically
        // load_field[Promise](JSCreateAsyncFunctionObject(_, _, JSCreatePromise)).
        // Trace through the value chain to verify the promise is freshly allocated.
        // If JSCreateLowering has already run, JSCreatePromise will have been
        // lowered to Allocate+store_field+finish_region.  The promise then arrives
        // here as load_field[Promise](finish_region(async_fn_object)), where the
        // promise was stored by a store_field[Promise] with a finish_region from
        // the lowered JSCreatePromise.  We handle both the lowered and unlowered
        // cases.
        let mut promise_origin = promise;
        // Look through load_field[JSAsyncFunctionObjectPromise].
        if matches!(promise_origin.opcode(), IrOpcodeValue::LoadField) {
            let access = field_access_of(promise_origin.op());
            if access.offset as usize == offset_of!(JSAsyncFunctionObject, promise) {
                let async_fn = NodeProperties::get_value_input(promise_origin, 0);
                // The async function object is a finish_region wrapping its Allocate.
                // Find the store_field[Promise] that stored the promise into it.
                if matches!(async_fn.opcode(), IrOpcodeValue::FinishRegion) {
                    // Walk the effect chain of stores on the async function object to
                    // find the store_field for the promise field.
                    let mut effect_scan = NodeProperties::get_effect_input(async_fn, 0);
                    while matches!(effect_scan.opcode(), IrOpcodeValue::StoreField) {
                        let store_access = field_access_of(effect_scan.op());
                        if store_access.offset as usize == offset_of!(JSAsyncFunctionObject, promise) {
                            promise_origin = NodeProperties::get_value_input(effect_scan, 1);
                            break;
                        }
                        effect_scan = NodeProperties::get_effect_input(effect_scan, 0);
                    }
                }
            }
        }
        // After tracing, promise_origin should be a finish_region wrapping the
        // Allocate from the lowered JSCreatePromise, or JSCreatePromise itself
        // if it hasn't been lowered yet.
        let mut is_fresh_promise = false;
        if matches!(promise_origin.opcode(), IrOpcodeValue::JSCreatePromise) {
            is_fresh_promise = true;
        } else if matches!(promise_origin.opcode(), IrOpcodeValue::FinishRegion) {
            // Check that the finish_region wraps an Allocate (lowered JSCreatePromise).
            let alloc_ = NodeProperties::get_value_input(promise_origin, 0);
            if matches!(alloc_.opcode(), IrOpcodeValue::Allocate) {
                is_fresh_promise = true;
            }
        }
        if !is_fresh_promise {
            return Reducer::no_change();
        }
        // The promise was freshly created by JSCreatePromise in the same
        // compilation unit.  A fresh promise has reactions_or_result = Zero and
        // flags = 0 (pending, no handler).  Since it was created inside an
        // inlined async function that completes synchronously (the resolution
        // was typed as Primitive, which is why JSResolvePromise was already
        // reduced to JSFulfillPromise), no user code could have called
        // perform_promise_then on it.

        // Replace JSFulfillPromise with inline field stores:
        //   promise.reactions_or_result = value
        //   promise.flags = Smi(Fulfilled)
        //
        // We skip RunContextPromiseHookResolve (promise hooks cause deopt before
        // reaching here) and trigger_promise_reactions (no reactions on fresh
        // promise).

        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(
                Ptr::to(&mut AccessBuilder::for_js_object_offset(
                    offset_of!(JSPromise, reactions_or_result) as i32,
                    WriteBarrierKind::FullWriteBarrier,
                )),
                true,
            ),
            promise,
            value,
            effect,
            control,
        );
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(
                Ptr::to(&mut AccessBuilder::for_js_object_offset(
                    offset_of!(JSPromise, flags) as i32,
                    WriteBarrierKind::FullWriteBarrier,
                )),
                true,
            ),
            promise,
            self.jsgraph().smi_constant(PromiseState::Fulfilled as i32),
            effect,
            control,
        );
        self.replace_with_value(node, self.jsgraph().undefined_constant().to_node_ptr(), effect, control);
        AdvancedReducer::replace(self.jsgraph().undefined_constant().to_node_ptr())
    }

    pub unsafe fn reduce_js_resolve_promise(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSResolvePromise));
        let resolution = NodeProperties::get_value_input(node, 1);
        let resolution_type = NodeProperties::get_type(resolution);
        // We can strength-reduce JSResolvePromise to JSFulfillPromise
        // if the {resolution} is known to be a primitive, as in that
        // case we don't perform the implicit chaining (via "then").
        if resolution_type.is(Type::primitive()) {
            // JSResolvePromise(p,v:primitive) -> JSFulfillPromise(p,v)
            node.remove_input(3); // frame state
            NodeProperties::change_op(node, self.javascript().fulfill_promise());
            // Try to further reduce the newly-created JSFulfillPromise.
            let r = self.reduce_js_fulfill_promise(node);
            return if r.changed() { r } else { Reducer::changed(node) };
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::JSEqual => return self.reduce_js_equal(node),
            IrOpcodeValue::JSStrictEqual => return self.reduce_js_strict_equal(node),
            // fall through
            // fall through
            // fall through
            IrOpcodeValue::JSLessThan
            | IrOpcodeValue::JSGreaterThan
            | IrOpcodeValue::JSLessThanOrEqual
            | IrOpcodeValue::JSGreaterThanOrEqual => return self.reduce_js_comparison(node),
            IrOpcodeValue::JSBitwiseOr | IrOpcodeValue::JSBitwiseXor | IrOpcodeValue::JSBitwiseAnd => {
                return self.reduce_int32_binop(node);
            }
            IrOpcodeValue::JSShiftLeft | IrOpcodeValue::JSShiftRight => {
                return self.reduce_ui32_shift(node, Signedness::Signed);
            }
            IrOpcodeValue::JSShiftRightLogical => return self.reduce_ui32_shift(node, Signedness::Unsigned),
            IrOpcodeValue::JSAdd => return self.reduce_js_add(node),
            IrOpcodeValue::JSSubtract
            | IrOpcodeValue::JSMultiply
            | IrOpcodeValue::JSDivide
            | IrOpcodeValue::JSModulus
            | IrOpcodeValue::JSExponentiate => return self.reduce_number_binop(node),
            IrOpcodeValue::JSBitwiseNot => return self.reduce_js_bitwise_not(node),
            IrOpcodeValue::JSDecrement => return self.reduce_js_decrement(node),
            IrOpcodeValue::JSIncrement => return self.reduce_js_increment(node),
            IrOpcodeValue::JSNegate => return self.reduce_js_negate(node),
            IrOpcodeValue::JSHasInPrototypeChain => return self.reduce_js_has_in_prototype_chain(node),
            IrOpcodeValue::JSOrdinaryHasInstance => return self.reduce_js_ordinary_has_instance(node),
            IrOpcodeValue::JSToLength => return self.reduce_js_to_length(node),
            IrOpcodeValue::JSToName => return self.reduce_js_to_name(node),
            IrOpcodeValue::JSToNumber | IrOpcodeValue::JSToNumberConvertBigInt => {
                return self.reduce_js_to_number(node);
            }
            IrOpcodeValue::JSToBigInt => return self.reduce_js_to_bigint(node),
            IrOpcodeValue::JSToBigIntConvertNumber => return self.reduce_js_to_bigint_convert_number(node),
            IrOpcodeValue::JSToNumeric => return self.reduce_js_to_numeric(node),
            IrOpcodeValue::JSToString => return self.reduce_js_to_string(node),
            IrOpcodeValue::JSToObject => return self.reduce_js_to_object(node),
            IrOpcodeValue::JSLoadNamed => return self.reduce_js_load_named(node),
            IrOpcodeValue::JSLoadContextNoCell => return self.reduce_js_load_context_no_cell(node),
            IrOpcodeValue::JSLoadContext => return self.reduce_js_load_context(node),
            IrOpcodeValue::JSStoreContextNoCell => return self.reduce_js_store_context_no_cell(node),
            IrOpcodeValue::JSStoreContext => return self.reduce_js_store_context(node),
            IrOpcodeValue::JSLoadModule => return self.reduce_js_load_module(node),
            IrOpcodeValue::JSStoreModule => return self.reduce_js_store_module(node),
            IrOpcodeValue::JSConstructForwardVarargs => return self.reduce_js_construct_forward_varargs(node),
            IrOpcodeValue::JSConstruct => return self.reduce_js_construct(node),
            IrOpcodeValue::JSCallForwardVarargs => return self.reduce_js_call_forward_varargs(node),
            IrOpcodeValue::JSCall => return self.reduce_js_call(node),
            IrOpcodeValue::JSForInPrepare => return self.reduce_js_for_in_prepare(node),
            IrOpcodeValue::JSForInNext => return self.reduce_js_for_in_next(node),
            IrOpcodeValue::JSHasContextExtension => return self.reduce_js_has_context_extension(node),
            IrOpcodeValue::JSLoadMessage => return self.reduce_js_load_message(node),
            IrOpcodeValue::JSStoreMessage => return self.reduce_js_store_message(node),
            IrOpcodeValue::JSGeneratorStore => return self.reduce_js_generator_store(node),
            IrOpcodeValue::JSGeneratorRestoreContinuation => {
                return self.reduce_js_generator_restore_continuation(node);
            }
            IrOpcodeValue::JSGeneratorRestoreContextNoCell => {
                return self.reduce_js_generator_restore_context_no_cell(node);
            }
            IrOpcodeValue::JSGeneratorRestoreRegister => return self.reduce_js_generator_restore_register(node),
            IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos => {
                return self.reduce_js_generator_restore_input_or_debug_pos(node);
            }
            IrOpcodeValue::JSObjectIsArray => return self.reduce_object_is_array(node),
            IrOpcodeValue::JSParseInt => return self.reduce_js_parse_int(node),
            IrOpcodeValue::JSAsyncFunctionAwait => return self.reduce_js_async_function_await(node),
            IrOpcodeValue::JSFulfillPromise => return self.reduce_js_fulfill_promise(node),
            IrOpcodeValue::JSResolvePromise => return self.reduce_js_resolve_promise(node),
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn factory(&self) -> Ptr<Factory> { self.jsgraph().factory() }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn dependencies(&self) -> Ptr<CompilationDependencies> { self.broker().dependencies() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }

    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.jsgraph().javascript() }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }
}
