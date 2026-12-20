// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-typed-lowering.cc, src/compiler/js-typed-lowering.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_promise::Promise;
use crate::lib::__functional::function::{__Cr_function_7c2b3, __Cr_function_fn_d0930};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_function_fn_e5b47};
use crate::lib::variant::{get_09a7, get_c176};
use crate::opaque::{JSDispatchHandleAliasTag, SharedFlagTag};
use crate::src::ast::modules::SourceTextModuleDescriptor;
use crate::src::base::bit_field::{BitField_bool_25_1, BitField_bool_3_1, BitField_i32_0_10};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::code_factory::CodeFactory;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::machine_representation;
use crate::src::codegen::tnode::{
    BoolT, Int32T, PhiMachineRepresentationOf_Object, SloppyTNode, TNode, TNode_Number, Uint32T, Word32T,
};
use crate::src::common::globals::{
    JSParameterCount, allocation_type, argv_mode, branch_hint, convert_receiver_mode, is_sloppy, kJSArgcReceiverSlots,
    kMaxSafeInteger, kPlaceholderDispatchHandle_, stub_call_mode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::allocation_builder::AllocationBuilder;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, FrameState, ProjectionIndexOf, branch_semantics};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_assembler::{
    GraphAssembler, GraphAssemblerLabel_1, JSGraphAssembler, JSGraphAssembler_IfBuilder0_Boolean,
    JSGraphAssembler_IfBuilder1,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    FeedbackCellRef, HeapObjectRef, JSFunctionRef, MapRef, NativeContextRef, ObjectRef, OptionalRef,
    OptionalRef_ArrowOperatorHelper, PropertyCellRef, SharedFunctionInfoRef, SourceTextModuleRef, StringRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_FeedbackCell, MakeRef_PropertyCell};
use crate::src::compiler::js_operator::{
    CallForwardVarargsParametersOf, CallParameters, ConstructForwardVarargsParametersOf, ConstructParameters,
    ContextAccess, ContextAccessOf, EmbeddedHintParameter, EmbeddedHintParameterOf, FeedbackParameter,
    FeedbackParameterOf, ForInParameters, GeneratorStoreValueCountOf, JSBinaryOpNode, JSCallNodeBase,
    JSCallOrConstructNode, JSConstructNodeBase, JSCreateClosureNode, JSForInNextNode, JSForInPrepareNode,
    JSLoadNamedNode, JSOperatorBuilder, NamedAccess, NamedAccessOf, RestoreRegisterIndexOf, for_in_mode,
};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Control, Edge, Effect, Node, Node_UseEdges_iterator};
use crate::src::compiler::node_matchers::{BinopMatcher, HeapObjectMatcher, ValueMatcher_Handle_HeapObject_25};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5, op_or};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{
    BigIntOperationHint, FeedbackCellOf, FieldAccess, FieldAccessOf, NumberOperationHint, SimplifiedOperatorBuilder,
    big_int_operation_hint, number_operation_hint,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kMapWriteBarrier};
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCell};
use crate::src::objects::function_kind::IsClassConstructor;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::{AsyncResumeTask, ObjectTraits_AsyncResumeTask, ObjectTraits_Microtask};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, InternalizedString, String_};
use crate::src::objects::type_hints::{
    BinaryOperationHint, CompareOperationHint, STRING_ADD_CHECK_NONE, STRING_ADD_CONVERT_LEFT,
    STRING_ADD_CONVERT_RIGHT, binary_operation_hint, compare_operation_hint,
};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::runtime::runtime::Runtime;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::offset_of;

/// A helper class to simplify the process of reducing a single binop node with a
/// JSOperator. This class manages the rewriting of context, control, and effect
/// dependencies during lowering of a binop and contains numerous helper
/// functions for matching the types of inputs to an operation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBinopReduction {
    /// The containing lowering instance.
    pub lowering_: *mut JSTypedLowering,
    /// The original node.
    pub node_: *mut Node,
}

impl JSBinopReduction {
    #[inline]
    pub unsafe fn new(lowering: *mut JSTypedLowering, node: *mut Node) -> Self {
        Self { lowering_: lowering, node_: node }
    }

    #[inline]
    pub unsafe fn GetCompareNumberOperationHint(this: *mut Self, hint: *mut NumberOperationHint) -> bool {
        match Self::GetCompareOperationHint(this, (*this).node_) {
            compare_operation_hint::kSignedSmall => {
                *hint = number_operation_hint::kSignedSmall;
                return true;
            }
            compare_operation_hint::kNumber => {
                *hint = number_operation_hint::kNumber;
                return true;
            }
            compare_operation_hint::kNumberOrBoolean => {
                *hint = number_operation_hint::kNumberOrBoolean;
                return true;
            }
            compare_operation_hint::kNumberOrOddball => {
                *hint = number_operation_hint::kNumberOrOddball;
                return true;
            }
            compare_operation_hint::kAny
            | compare_operation_hint::kNone
            | compare_operation_hint::kString
            | compare_operation_hint::kSymbol
            | compare_operation_hint::kBigInt
            | compare_operation_hint::kBigInt64
            | compare_operation_hint::kReceiver
            | compare_operation_hint::kReceiverOrNullOrUndefined
            | compare_operation_hint::kStringOrOddball
            | compare_operation_hint::kInternalizedString => {}
            _ => {}
        }
        false
    }

    #[inline]
    pub unsafe fn GetCompareBigIntOperationHint(this: *mut Self, hint: *mut BigIntOperationHint) -> bool {
        match Self::GetCompareOperationHint(this, (*this).node_) {
            compare_operation_hint::kSignedSmall
            | compare_operation_hint::kNumber
            | compare_operation_hint::kNumberOrBoolean
            | compare_operation_hint::kNumberOrOddball
            | compare_operation_hint::kAny
            | compare_operation_hint::kNone
            | compare_operation_hint::kString
            | compare_operation_hint::kSymbol
            | compare_operation_hint::kReceiver
            | compare_operation_hint::kReceiverOrNullOrUndefined
            | compare_operation_hint::kStringOrOddball
            | compare_operation_hint::kInternalizedString => return false,
            compare_operation_hint::kBigInt => {
                *hint = big_int_operation_hint::kBigInt;
                return true;
            }
            compare_operation_hint::kBigInt64 => {
                *hint = big_int_operation_hint::kBigInt64;
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn IsInternalizedStringCompareOperation(this: *mut Self) -> bool {
        Self::GetCompareOperationHint(this, (*this).node_) == compare_operation_hint::kInternalizedString
            && Self::BothInputsMaybe(this, Type::InternalizedString())
    }

    #[inline]
    pub unsafe fn IsReceiverCompareOperation(this: *mut Self) -> bool {
        Self::GetCompareOperationHint(this, (*this).node_) == compare_operation_hint::kReceiver
            && Self::BothInputsMaybe(this, Type::Receiver())
    }

    #[inline]
    pub unsafe fn IsReceiverOrNullOrUndefinedCompareOperation(this: *mut Self) -> bool {
        Self::GetCompareOperationHint(this, (*this).node_) == compare_operation_hint::kReceiverOrNullOrUndefined
            && Self::BothInputsMaybe(this, Type::ReceiverOrNullOrUndefined())
    }

    #[inline]
    pub unsafe fn IsStringCompareOperation(this: *mut Self) -> bool {
        Self::GetCompareOperationHint(this, (*this).node_) == compare_operation_hint::kString
            && Self::BothInputsMaybe(this, Type::String_())
    }

    #[inline]
    pub unsafe fn IsStringOrOddballCompareOperation(this: *mut Self) -> bool {
        Self::GetCompareOperationHint(this, (*this).node_) == compare_operation_hint::kStringOrOddball
            && Self::BothInputsMaybe(this, Type::StringOrOddball())
    }

    #[inline]
    pub unsafe fn IsSymbolCompareOperation(this: *mut Self) -> bool {
        Self::GetCompareOperationHint(this, (*this).node_) == compare_operation_hint::kSymbol
            && Self::BothInputsMaybe(this, Type::Symbol())
    }

    /// Check if a string addition will definitely result in creating a ConsString,
    /// i.e. if the combined length of the resulting string exceeds the ConsString
    /// minimum length.
    #[inline]
    pub unsafe fn ShouldCreateConsString(this: *mut Self) -> bool {
        if Node::opcode(Node::InputAt((*this).node_, 1)) == IrOpcode::kNewConsString {
            // If the right hand side is a ConsString, then we can create a
            // ConsString. This doesn't work with the left hand side, since the right
            // hand side of a ConsString cannot be the empty string except when the
            // left hand side is a SeqString or External string, but we don't know
            // that here.
            return true;
        }
        // We don't look inside JSStringWrappers, but if the other side is a long
        // enough string, that's enough to trigger cons string creation.
        if Self::BothInputsAre(this, Type::StringOrStringWrapper())
            || Self::GetBinaryOperationHint(this, (*this).node_) == binary_operation_hint::kString
        {
            rt::local!(m, BinopMatcher<HeapObjectMatcher, 9>);
            BinopMatcher::<HeapObjectMatcher, 9>::compiler_ctor_Node_ptr_03fa5(m, (*this).node_);
            let broker = JSTypedLowering::broker((*this).lowering_);
            if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(BinopMatcher::<
                HeapObjectMatcher,
                9,
            >::right(m)
                as *const ValueMatcher_Handle_HeapObject_25)
                && ObjectRef::IsString(
                    &HeapObjectMatcher::Ref(BinopMatcher::<HeapObjectMatcher, 9>::right(m), broker).base,
                )
            {
                let right_string = ObjectRef::AsString(
                    &HeapObjectMatcher::Ref(BinopMatcher::<HeapObjectMatcher, 9>::right(m), broker).base,
                );
                if StringRef::length(&raw const right_string) >= ConsString::kMinLength {
                    return true;
                }
                if StringRef::length(&raw const right_string) > 0
                    && (*BinopMatcher::<HeapObjectMatcher, 9>::left(m)).base.base.opcode() == IrOpcode::kNewConsString
                {
                    // Left is a ConsString and right is not the empty string, so we can
                    // create a ConsString.
                    return true;
                }
            }
            if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(BinopMatcher::<
                HeapObjectMatcher,
                9,
            >::left(m)
                as *const ValueMatcher_Handle_HeapObject_25)
                && ObjectRef::IsString(
                    &HeapObjectMatcher::Ref(BinopMatcher::<HeapObjectMatcher, 9>::left(m), broker).base,
                )
            {
                let left_string = ObjectRef::AsString(
                    &HeapObjectMatcher::Ref(BinopMatcher::<HeapObjectMatcher, 9>::left(m), broker).base,
                );
                if StringRef::length(&raw const left_string) >= ConsString::kMinLength {
                    // The invariant for ConsString requires the left hand side to be
                    // a sequential or external string if the right hand side is the
                    // empty string. Since we don't know anything about the right hand
                    // side here, we must ensure that the left hand side satisfy the
                    // constraints independent of the right hand side.
                    return StringRef::IsSeqString(&raw const left_string)
                        || StringRef::IsExternalString(&raw const left_string);
                }
            }
        }
        false
    }

    /// Inserts a CheckReceiver for the left input.
    #[inline]
    pub unsafe fn CheckLeftInputToReceiver(this: *mut Self) {
        let left_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            (*this).graph(),
            SimplifiedOperatorBuilder::CheckReceiver(Self::simplified(this)),
            Self::left(this),
            Self::effect(this),
            Self::control(this),
        );
        Node::ReplaceInput((*this).node_, 0, left_input);
        Self::update_effect(this, left_input);
    }

    /// Inserts a CheckReceiverOrNullOrUndefined for the left input.
    #[inline]
    pub unsafe fn CheckLeftInputToReceiverOrNullOrUndefined(this: *mut Self) {
        let left_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            (*this).graph(),
            SimplifiedOperatorBuilder::CheckReceiverOrNullOrUndefined(Self::simplified(this)),
            Self::left(this),
            Self::effect(this),
            Self::control(this),
        );
        Node::ReplaceInput((*this).node_, 0, left_input);
        Self::update_effect(this, left_input);
    }

    /// Checks that both inputs are Receiver, and if we don't know
    /// statically that one side is already a Receiver, insert a
    /// CheckReceiver node.
    #[inline]
    pub unsafe fn CheckInputsToReceiver(this: *mut Self) {
        if !Type::Is(&Self::left_type(this), Type::Receiver()) {
            Self::CheckLeftInputToReceiver(this);
        }
        if !Type::Is(&Self::right_type(this), Type::Receiver()) {
            let right_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                (*this).graph(),
                SimplifiedOperatorBuilder::CheckReceiver(Self::simplified(this)),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::ReplaceInput((*this).node_, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    /// Checks that both inputs are Receiver, Null or Undefined and if
    /// we don't know statically that one side is already a Receiver,
    /// Null or Undefined, insert CheckReceiverOrNullOrUndefined nodes.
    #[inline]
    pub unsafe fn CheckInputsToReceiverOrNullOrUndefined(this: *mut Self) {
        if !Type::Is(&Self::left_type(this), Type::ReceiverOrNullOrUndefined()) {
            Self::CheckLeftInputToReceiverOrNullOrUndefined(this);
        }
        if !Type::Is(&Self::right_type(this), Type::ReceiverOrNullOrUndefined()) {
            let right_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                (*this).graph(),
                SimplifiedOperatorBuilder::CheckReceiverOrNullOrUndefined(Self::simplified(this)),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::ReplaceInput((*this).node_, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    /// Inserts a CheckSymbol for the left input.
    #[inline]
    pub unsafe fn CheckLeftInputToSymbol(this: *mut Self) {
        let left_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            (*this).graph(),
            SimplifiedOperatorBuilder::CheckSymbol(Self::simplified(this)),
            Self::left(this),
            Self::effect(this),
            Self::control(this),
        );
        Node::ReplaceInput((*this).node_, 0, left_input);
        Self::update_effect(this, left_input);
    }

    /// Checks that both inputs are Symbol, and if we don't know
    /// statically that one side is already a Symbol, insert a
    /// CheckSymbol node.
    #[inline]
    pub unsafe fn CheckInputsToSymbol(this: *mut Self) {
        if !Type::Is(&Self::left_type(this), Type::Symbol()) {
            Self::CheckLeftInputToSymbol(this);
        }
        if !Type::Is(&Self::right_type(this), Type::Symbol()) {
            let right_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                (*this).graph(),
                SimplifiedOperatorBuilder::CheckSymbol(Self::simplified(this)),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::ReplaceInput((*this).node_, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    /// Checks that both inputs are String, and if we don't know
    /// statically that one side is already a String, insert a
    /// CheckString node.
    #[inline]
    pub unsafe fn CheckInputsToString(this: *mut Self) {
        if !Type::Is(&Self::left_type(this), Type::String_()) {
            let left_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                (*this).graph(),
                SimplifiedOperatorBuilder::CheckString(Self::simplified(this), &FeedbackSource::new()),
                Self::left(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::ReplaceInput((*this).node_, 0, left_input);
            Self::update_effect(this, left_input);
        }
        if !Type::Is(&Self::right_type(this), Type::String_()) {
            let right_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                (*this).graph(),
                SimplifiedOperatorBuilder::CheckString(Self::simplified(this), &FeedbackSource::new()),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::ReplaceInput((*this).node_, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    #[inline]
    pub unsafe fn CheckInputsToStringOrOddball(this: *mut Self) {
        if !Type::Is(&Self::left_type(this), Type::StringOrOddball()) {
            let left_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                (*this).graph(),
                SimplifiedOperatorBuilder::CheckStringOrOddball(Self::simplified(this), &FeedbackSource::new()),
                Self::left(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::ReplaceInput((*this).node_, 0, left_input);
            Self::update_effect(this, left_input);
        }
        if !Type::Is(&Self::right_type(this), Type::StringOrOddball()) {
            let right_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                (*this).graph(),
                SimplifiedOperatorBuilder::CheckStringOrOddball(Self::simplified(this), &FeedbackSource::new()),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::ReplaceInput((*this).node_, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    /// Checks that both inputs are String or string wrapper, and if we don't know
    /// statically that one side is already a String or a string wrapper, insert a
    /// CheckStringOrStringWrapper node.
    #[inline]
    pub unsafe fn CheckInputsToStringOrStringWrapper(this: *mut Self) {
        if !Type::Is(&Self::left_type(this), Type::StringOrStringWrapper()) {
            let left_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                (*this).graph(),
                SimplifiedOperatorBuilder::CheckStringOrStringWrapper(Self::simplified(this), &FeedbackSource::new()),
                Self::left(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::ReplaceInput((*this).node_, 0, left_input);
            Self::update_effect(this, left_input);
        }
        if !Type::Is(&Self::right_type(this), Type::StringOrStringWrapper()) {
            let right_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                (*this).graph(),
                SimplifiedOperatorBuilder::CheckStringOrStringWrapper(Self::simplified(this), &FeedbackSource::new()),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::ReplaceInput((*this).node_, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    /// Checks that both inputs are InternalizedString, and if we don't know
    /// statically that one side is already an InternalizedString, insert a
    /// CheckInternalizedString node.
    #[inline]
    pub unsafe fn CheckInputsToInternalizedString(this: *mut Self) {
        if !Type::Is(&Self::left_type(this), Type::UniqueName()) {
            let left_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                (*this).graph(),
                SimplifiedOperatorBuilder::CheckInternalizedString(Self::simplified(this)),
                Self::left(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::ReplaceInput((*this).node_, 0, left_input);
            Self::update_effect(this, left_input);
        }
        if !Type::Is(&Self::right_type(this), Type::UniqueName()) {
            let right_input = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                (*this).graph(),
                SimplifiedOperatorBuilder::CheckInternalizedString(Self::simplified(this)),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::ReplaceInput((*this).node_, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    #[inline]
    pub unsafe fn ConvertInputsToNumber(this: *mut Self) {
        Node::ReplaceInput((*this).node_, 0, Self::ConvertPlainPrimitiveToNumber(this, Self::left(this)));
        Node::ReplaceInput((*this).node_, 1, Self::ConvertPlainPrimitiveToNumber(this, Self::right(this)));
    }

    #[inline]
    pub unsafe fn ConvertInputsToUI32(this: *mut Self, left_signedness: Signedness, right_signedness: Signedness) {
        Node::ReplaceInput((*this).node_, 0, Self::ConvertToUI32(this, Self::left(this), left_signedness));
        Node::ReplaceInput((*this).node_, 1, Self::ConvertToUI32(this, Self::right(this), right_signedness));
    }

    #[inline]
    pub unsafe fn SwapInputs(this: *mut Self) {
        let l = Self::left(this);
        let r = Self::right(this);
        Node::ReplaceInput((*this).node_, 0, r);
        Node::ReplaceInput((*this).node_, 1, l);
    }

    /// Remove all effect and control inputs and outputs to this node and change
    /// to the pure operator {op}.
    #[inline]
    pub unsafe fn ChangeToPureOperator(this: *mut Self, op: *const Operator, type_: Type) -> Reduction {
        // Remove the effects from the node, and update its effect/control usages.
        if Operator::EffectInputCount(Node::op((*this).node_)) > 0 {
            AdvancedReducer::RelaxEffectsAndControls((*this).lowering_ as *mut AdvancedReducer, (*this).node_);
        }
        // Remove the inputs corresponding to context, effect, and control.
        NodeProperties::RemoveNonValueInputs((*this).node_);
        // Remove the feedback vector input, if applicable.
        if Operator::ValueInputCount(Node::op((*this).node_)) > 2 {
            Node::RemoveInput((*this).node_, JSBinaryOpNode::FeedbackVectorIndex());
        }
        // Finally, update the operator to the new one.
        NodeProperties::ChangeOp((*this).node_, op);
        // TODO(jarin): Replace the explicit typing hack with a call to some method
        // that encapsulates changing the operator and re-typing.
        let node_type = NodeProperties::GetType((*this).node_);
        NodeProperties::SetType((*this).node_, Type::Intersect(node_type, type_, (*this).zone()));
        Reducer::Changed((*this).node_)
    }

    #[inline]
    pub unsafe fn ChangeToSpeculativeOperator(this: *mut Self, op: *const Operator, upper_bound: Type) -> Reduction {
        // Reconnect the control output to bypass the IfSuccess node and
        // possibly disconnect from the IfException node.
        AdvancedReducer::RelaxControls(
            (*this).lowering_ as *mut AdvancedReducer,
            (*this).node_,
            std::ptr::null_mut::<Node>(),
        );
        // Remove the frame state and the context.
        if OperatorProperties::HasFrameStateInput(Node::op((*this).node_)) {
            Node::RemoveInput((*this).node_, NodeProperties::FirstFrameStateIndex((*this).node_));
        }
        Node::RemoveInput((*this).node_, NodeProperties::FirstContextIndex((*this).node_));
        // Remove the feedback vector input, if applicable.
        if Operator::ValueInputCount(Node::op((*this).node_)) > 2 {
            Node::RemoveInput((*this).node_, JSBinaryOpNode::FeedbackVectorIndex());
        }
        // Finally, update the operator to the new one.
        NodeProperties::ChangeOp((*this).node_, op);
        // Update the type to number.
        let node_type = NodeProperties::GetType((*this).node_);
        NodeProperties::SetType((*this).node_, Type::Intersect(node_type, upper_bound, (*this).zone()));
        Reducer::Changed((*this).node_)
    }

    #[inline]
    pub unsafe fn NumberOp(this: *mut Self) -> *const Operator {
        match Node::opcode((*this).node_) {
            IrOpcode::kJSAdd => return SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
            IrOpcode::kJSSubtract => return SimplifiedOperatorBuilder::NumberSubtract(Self::simplified(this)),
            IrOpcode::kJSMultiply => return SimplifiedOperatorBuilder::NumberMultiply(Self::simplified(this)),
            IrOpcode::kJSDivide => return SimplifiedOperatorBuilder::NumberDivide(Self::simplified(this)),
            IrOpcode::kJSModulus => return SimplifiedOperatorBuilder::NumberModulus(Self::simplified(this)),
            IrOpcode::kJSExponentiate => return SimplifiedOperatorBuilder::NumberPow(Self::simplified(this)),
            IrOpcode::kJSBitwiseAnd => return SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
            IrOpcode::kJSBitwiseOr => return SimplifiedOperatorBuilder::NumberBitwiseOr(Self::simplified(this)),
            IrOpcode::kJSBitwiseXor => return SimplifiedOperatorBuilder::NumberBitwiseXor(Self::simplified(this)),
            IrOpcode::kJSShiftLeft => return SimplifiedOperatorBuilder::NumberShiftLeft(Self::simplified(this)),
            IrOpcode::kJSShiftRight => return SimplifiedOperatorBuilder::NumberShiftRight(Self::simplified(this)),
            IrOpcode::kJSShiftRightLogical => {
                return SimplifiedOperatorBuilder::NumberShiftRightLogical(Self::simplified(this));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn LeftInputIs(this: *mut Self, t: Type) -> bool { Type::Is(&Self::left_type(this), t) }

    #[inline]
    pub unsafe fn RightInputIs(this: *mut Self, t: Type) -> bool { Type::Is(&Self::right_type(this), t) }

    #[inline]
    pub unsafe fn OneInputIs(this: *mut Self, t: Type) -> bool {
        Self::LeftInputIs(this, t) || Self::RightInputIs(this, t)
    }

    #[inline]
    pub unsafe fn BothInputsAre(this: *mut Self, t: Type) -> bool {
        Self::LeftInputIs(this, t) && Self::RightInputIs(this, t)
    }

    #[inline]
    pub unsafe fn BothInputsMaybe(this: *mut Self, t: Type) -> bool {
        Type::Maybe(&Self::left_type(this), t) && Type::Maybe(&Self::right_type(this), t)
    }

    #[inline]
    pub unsafe fn OneInputCannotBe(this: *mut Self, t: Type) -> bool {
        !Type::Maybe(&Self::left_type(this), t) || !Type::Maybe(&Self::right_type(this), t)
    }

    #[inline]
    pub unsafe fn NeitherInputCanBe(this: *mut Self, t: Type) -> bool {
        !Type::Maybe(&Self::left_type(this), t) && !Type::Maybe(&Self::right_type(this), t)
    }

    #[inline]
    pub unsafe fn GetBinaryOperationHint(this: *const Self, node: *mut Node) -> BinaryOperationHint {
        if Operator::ValueInputCount(Node::op(node)) == 2 {
            let p = EmbeddedHintParameterOf(Node::op(node));
            return *get_c176(EmbeddedHintParameter::hint(p));
        }
        let p = FeedbackParameterOf(Node::op(node));
        JSHeapBroker::GetFeedbackForBinaryOperation(
            JSTypedLowering::broker((*this).lowering_),
            FeedbackParameter::feedback(p),
        )
    }

    #[inline]
    pub unsafe fn effect(this: *mut Self) -> *mut Node { NodeProperties::GetEffectInput((*this).node_, 0) }

    #[inline]
    pub unsafe fn control(this: *mut Self) -> *mut Node { NodeProperties::GetControlInput((*this).node_, 0) }

    #[inline]
    pub unsafe fn left(this: *mut Self) -> *mut Node { NodeProperties::GetValueInput((*this).node_, 0) }

    #[inline]
    pub unsafe fn right(this: *mut Self) -> *mut Node { NodeProperties::GetValueInput((*this).node_, 1) }

    #[inline]
    pub unsafe fn left_type(this: *mut Self) -> Type { NodeProperties::GetType(Node::InputAt((*this).node_, 0)) }

    #[inline]
    pub unsafe fn right_type(this: *mut Self) -> Type { NodeProperties::GetType(Node::InputAt((*this).node_, 1)) }

    #[inline]
    pub unsafe fn type_(this: *mut Self) -> Type { NodeProperties::GetType((*this).node_) }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        JSTypedLowering::simplified((*this).lowering_)
    }

    #[inline]
    pub unsafe fn graph(self) -> *mut TFGraph { JSTypedLowering::graph(self.lowering_) }

    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { TFGraph::zone(self.graph()) }

    #[inline]
    pub unsafe fn ConvertPlainPrimitiveToNumber(this: *mut Self, node: *mut Node) -> *mut Node {
        // Avoid inserting too many eager ToNumber() operations.
        let reduction = JSTypedLowering::ReduceJSToNumberInput((*this).lowering_, node);
        if reduction.Changed() {
            return reduction.replacement();
        }
        if Type::Is(&NodeProperties::GetType(node), Type::Number()) {
            return node;
        }
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            (*this).graph(),
            SimplifiedOperatorBuilder::PlainPrimitiveToNumber(Self::simplified(this)),
            node,
        )
    }

    #[inline]
    pub unsafe fn ConvertToUI32(this: *mut Self, mut node: *mut Node, signedness: Signedness) -> *mut Node {
        // Avoid introducing too many eager NumberToXXnt32() operations.
        let type_ = NodeProperties::GetType(node);
        if signedness == kSigned {
            if !Type::Is(&raw const type_, Type::Signed32()) {
                node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    (*this).graph(),
                    SimplifiedOperatorBuilder::NumberToInt32(Self::simplified(this)),
                    node,
                );
            }
        } else if !Type::Is(&raw const type_, Type::Unsigned32()) {
            node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                (*this).graph(),
                SimplifiedOperatorBuilder::NumberToUint32(Self::simplified(this)),
                node,
            );
        }
        node
    }

    #[inline]
    pub unsafe fn GetCompareOperationHint(this: *const Self, node: *mut Node) -> CompareOperationHint {
        if Operator::ValueInputCount(Node::op(node)) == 2 {
            let p = EmbeddedHintParameterOf(Node::op(node));
            *get_09a7(EmbeddedHintParameter::hint(p))
        } else {
            let p = FeedbackParameterOf(Node::op(node));
            JSHeapBroker::GetFeedbackForCompareOperation(
                JSTypedLowering::broker((*this).lowering_),
                FeedbackParameter::feedback(p),
            )
        }
    }

    #[inline]
    pub unsafe fn update_effect(this: *mut Self, effect: *mut Node) {
        NodeProperties::ReplaceEffectInput((*this).node_, effect, 0);
    }
}

impl JSTypedLowering {
    // TODO(turbofan): js-typed-lowering improvements possible
    // - immediately put in type bounds for all new nodes
    // - relax effects from generic but not-side-effecting operations

    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JSTypedLowering_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
        (*this).empty_string_type_ = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
            broker,
            JSHeapBroker::empty_string(broker).base.base.base.base,
            TFGraph::zone(Self::graph(this)),
        );
        (*this).pointer_comparable_type_ = Type::Union(
            Type::Union(Type::BooleanOrNullOrUndefined(), Type::Hole(), TFGraph::zone(Self::graph(this))),
            Type::Union(Type::SymbolOrReceiver(), (*this).empty_string_type_, TFGraph::zone(Self::graph(this))),
            TFGraph::zone(Self::graph(this)),
        );
        (*this).type_cache_ = TypeCache::Get();
    }

    pub unsafe fn ReduceJSBitwiseNot(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::PlainPrimitive()) {
            // JSBitwiseNot(x) => NumberBitwiseXor(ToInt32(x), -1)
            let p = EmbeddedHintParameterOf(Node::op(node));
            Node::InsertInput(node, TFGraph::zone(Self::graph(this)), 1, JSGraph::SmiConstant(Self::jsgraph(this), -1));
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::BitwiseXor_BinaryOperationHint(
                    Self::javascript(this),
                    *get_c176(EmbeddedHintParameter::hint(p)),
                ),
            );
            let mut r = JSBinopReduction::new(this, node);
            JSBinopReduction::ConvertInputsToNumber(&raw mut r);
            JSBinopReduction::ConvertInputsToUI32(&raw mut r, kSigned, kSigned);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                JSBinopReduction::NumberOp(&raw mut r),
                Type::Signed32(),
            );
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSDecrement(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::PlainPrimitive()) {
            // JSDecrement(x) => NumberSubtract(ToNumber(x), 1)
            let p = EmbeddedHintParameterOf(Node::op(node));
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                1,
                JSGraph::OneConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::Subtract_BinaryOperationHint(
                    Self::javascript(this),
                    *get_c176(EmbeddedHintParameter::hint(p)),
                ),
            );
            let mut r = JSBinopReduction::new(this, node);
            JSBinopReduction::ConvertInputsToNumber(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                JSBinopReduction::NumberOp(&raw mut r),
                Type::Number(),
            );
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSIncrement(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::PlainPrimitive()) {
            // JSIncrement(x) => NumberAdd(ToNumber(x), 1)
            let p = EmbeddedHintParameterOf(Node::op(node));
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                1,
                JSGraph::OneConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::Add_BinaryOperationHint(
                    Self::javascript(this),
                    *get_c176(EmbeddedHintParameter::hint(p)),
                ),
            );
            let mut r = JSBinopReduction::new(this, node);
            JSBinopReduction::ConvertInputsToNumber(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                JSBinopReduction::NumberOp(&raw mut r),
                Type::Number(),
            );
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSNegate(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::PlainPrimitive()) {
            // JSNegate(x) => NumberMultiply(ToNumber(x), -1)
            let p = EmbeddedHintParameterOf(Node::op(node));
            Node::InsertInput(node, TFGraph::zone(Self::graph(this)), 1, JSGraph::SmiConstant(Self::jsgraph(this), -1));
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::Multiply_BinaryOperationHint(
                    Self::javascript(this),
                    *get_c176(EmbeddedHintParameter::hint(p)),
                ),
            );
            let mut r = JSBinopReduction::new(this, node);
            JSBinopReduction::ConvertInputsToNumber(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                JSBinopReduction::NumberOp(&raw mut r),
                Type::Number(),
            );
        }
        Reducer::NoChange()
    }

    /// Helpers for ReduceJSAdd.
    pub unsafe fn GenerateStringAddition(
        this: *mut Self,
        node: *mut Node,
        left: *mut Node,
        right: *mut Node,
        context: *mut Node,
        frame_state: *mut Node,
        effect: *mut *mut Node,
        control: *mut *mut Node,
        should_create_cons_string: bool,
    ) -> Reduction {
        // Compute the resulting length.
        let left_length = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
            left,
        );
        let right_length = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
            right,
        );
        let mut length = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
            left_length,
            right_length,
        );
        let string_length_protector =
            MakeRef_PropertyCell(Self::broker(this), Factory::string_length_protector(Self::factory(this)));
        PropertyCellRef::CacheAsProtector(&raw const string_length_protector, Self::broker(this));
        if ObjectRef::AsSmi(&PropertyCellRef::value(&raw const string_length_protector, Self::broker(this)))
            == Protectors::kProtectorValid
        {
            // We can just deoptimize if the {length} is out-of-bounds. Besides
            // generating a shorter code sequence than the version below, this
            // has the additional benefit of not holding on to the lazy {frame_state}
            // and thus potentially reduces the number of live ranges and allows for
            // more truncations.
            {
                let mut t_1 = rt::room!(FeedbackSource);
                *effect = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckBounds(
                        Self::simplified(this),
                        {
                            t_1 = FeedbackSource::new();
                            &raw const t_1
                        },
                        <Flags<u8>>::base_new_c7c33(),
                    ),
                    length,
                    JSGraph::ConstantNoHole(Self::jsgraph(this), (String_::kMaxLength + 1) as f64),
                    *effect,
                    *control,
                );
                length = *effect;
            }
        } else {
            // Check if we would overflow the allowed maximum string length.
            let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberLessThanOrEqual(Self::simplified(this)),
                length,
                JSGraph::ConstantNoHole(Self::jsgraph(this), String_::kMaxLength as f64),
            );
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
                check,
                *control,
            );
            let mut if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch,
            );
            let mut efalse = *effect;
            // Throw a RangeError in case of overflow.
            if_false = TFGraph::NewNode_Node_ptr_7d0a(
                Self::graph(this),
                JSOperatorBuilder::CallRuntime(Self::javascript(this), Runtime::kThrowInvalidStringLength),
                context,
                frame_state,
                efalse,
                if_false,
            );
            efalse = if_false;
            let vfalse = efalse;
            // Update potential {IfException} uses of {node} to point to the
            // %ThrowInvalidStringLength runtime call node instead.
            let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
            if NodeProperties::IsExceptionalCall(node, &raw mut on_exception) {
                NodeProperties::ReplaceControlInput(on_exception, vfalse, 0);
                NodeProperties::ReplaceEffectInput(on_exception, efalse, 0);
                if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfSuccess(Self::common(this)),
                    vfalse,
                );
                AdvancedReducer::Revisit(this as *mut AdvancedReducer, on_exception);
            }
            // The above %ThrowInvalidStringLength runtime call is an unconditional
            // throw, making it impossible to return a successful completion in this
            // case. We simply connect the successful completion to the graph end.
            if_false = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Throw(Self::common(this)),
                efalse,
                if_false,
            );
            AdvancedReducer::MergeControlToEnd(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                if_false,
            );
            *control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                branch,
            );
            *effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::TypeGuard(Self::common(this), (*(*this).type_cache_).kStringLengthType),
                length,
                *effect,
                *control,
            );
            length = *effect;
        }
        // TODO(bmeurer): Ideally this should always use StringConcat and decide to
        // optimize to NewConsString later during SimplifiedLowering, but for that
        // to work we need to know that it's safe to create a ConsString.
        let op: *const Operator = if should_create_cons_string {
            SimplifiedOperatorBuilder::NewConsString(Self::simplified(this))
        } else {
            SimplifiedOperatorBuilder::StringConcat(Self::simplified(this))
        };
        let value = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(Self::graph(this), op, length, left, right);
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, *effect, *control);
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn UnwrapStringWrapper(
        this: *mut Self,
        string_or_wrapper: *mut Node,
        effect: *mut *mut Node,
        control: *mut *mut Node,
    ) -> *mut Node {
        let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsString(Self::simplified(this)),
            string_or_wrapper,
        );
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            *control,
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        let mut etrue = *effect;
        let mut vtrue = string_or_wrapper;
        // We just checked that the value is a string.
        etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::String_()),
            vtrue,
            etrue,
            if_true,
        );
        vtrue = etrue;
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        let mut efalse = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSPrimitiveWrapperValue()),
            string_or_wrapper,
            *effect,
            if_false,
        );
        let mut vfalse = efalse;
        // The value read from a string wrapper is a string.
        efalse = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::String_()),
            vfalse,
            efalse,
            if_false,
        );
        vfalse = efalse;
        *control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            if_true,
            if_false,
        );
        *effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            etrue,
            efalse,
            *control,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            vtrue,
            vfalse,
            *control,
        )
    }

    pub unsafe fn ReduceJSAdd(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::Number()) {
            // JSAdd(x:number, y:number) => NumberAdd(x, y)
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                Type::Number(),
            );
        }
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::PlainPrimitive())
            && JSBinopReduction::NeitherInputCanBe(&raw mut r, Type::StringOrReceiver())
        {
            // JSAdd(x:-string, y:-string) => NumberAdd(ToNumber(x), ToNumber(y))
            JSBinopReduction::ConvertInputsToNumber(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                Type::Number(),
            );
        }
        // Strength-reduce if one input is already known to be a string.
        if JSBinopReduction::LeftInputIs(&raw mut r, Type::String_()) {
            // JSAdd(x:string, y) => JSAdd(x, JSToString(y))
            let reduction = Self::ReduceJSToStringInput(this, JSBinopReduction::right(&raw mut r));
            if reduction.Changed() {
                NodeProperties::ReplaceValueInput(node, reduction.replacement(), 1);
            }
        } else if JSBinopReduction::RightInputIs(&raw mut r, Type::String_()) {
            // JSAdd(x, y:string) => JSAdd(JSToString(x), y)
            let reduction = Self::ReduceJSToStringInput(this, JSBinopReduction::left(&raw mut r));
            if reduction.Changed() {
                NodeProperties::ReplaceValueInput(node, reduction.replacement(), 0);
            }
        }
        let to_primitive_protector = MakeRef_PropertyCell(
            Self::broker(this),
            Factory::string_wrapper_to_primitive_protector(Self::factory(this)),
        );
        PropertyCellRef::CacheAsProtector(&raw const to_primitive_protector, Self::broker(this));
        let mut can_inline_string_wrapper_add = false;
        // Always bake in String feedback into the graph.
        if JSBinopReduction::GetBinaryOperationHint(&raw const r, node) == binary_operation_hint::kString {
            JSBinopReduction::CheckInputsToString(&raw mut r);
        } else if JSBinopReduction::GetBinaryOperationHint(&raw const r, node)
            == binary_operation_hint::kStringOrStringWrapper
        {
            can_inline_string_wrapper_add =
                CompilationDependencies::DependOnProtector(Self::dependencies(this), to_primitive_protector);
            if can_inline_string_wrapper_add {
                JSBinopReduction::CheckInputsToStringOrStringWrapper(&raw mut r);
            }
        }
        // Strength-reduce concatenation of empty strings if both sides are
        // primitives, as in that case the ToPrimitive on the other side is
        // definitely going to be a no-op.
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::Primitive()) {
            if JSBinopReduction::LeftInputIs(&raw mut r, (*this).empty_string_type_) {
                // JSAdd("", x:primitive) => JSToString(x)
                NodeProperties::ReplaceValueInputs(node, JSBinopReduction::right(&raw mut r));
                NodeProperties::ChangeOp(node, JSOperatorBuilder::ToString(Self::javascript(this)));
                NodeProperties::SetType(
                    node,
                    Type::Intersect(
                        JSBinopReduction::type_(&raw mut r),
                        Type::String_(),
                        TFGraph::zone(Self::graph(this)),
                    ),
                );
                return Reducer::Changed(node).FollowedBy(Self::ReduceJSToString(this, node));
            } else if JSBinopReduction::RightInputIs(&raw mut r, (*this).empty_string_type_) {
                // JSAdd(x:primitive, "") => JSToString(x)
                NodeProperties::ReplaceValueInputs(node, JSBinopReduction::left(&raw mut r));
                NodeProperties::ChangeOp(node, JSOperatorBuilder::ToString(Self::javascript(this)));
                NodeProperties::SetType(
                    node,
                    Type::Intersect(
                        JSBinopReduction::type_(&raw mut r),
                        Type::String_(),
                        TFGraph::zone(Self::graph(this)),
                    ),
                );
                return Reducer::Changed(node).FollowedBy(Self::ReduceJSToString(this, node));
            }
        }
        let context = NodeProperties::GetContextInput(node);
        let frame_state = NodeProperties::GetFrameStateInput(node);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let mut control = NodeProperties::GetControlInput(node, 0);
        // Lower to string addition if both inputs are known to be strings.
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::String_()) {
            return Self::GenerateStringAddition(
                this,
                node,
                JSBinopReduction::left(&raw mut r),
                JSBinopReduction::right(&raw mut r),
                context,
                frame_state,
                &raw mut effect,
                &raw mut control,
                JSBinopReduction::ShouldCreateConsString(&raw mut r),
            );
        } else if JSBinopReduction::BothInputsAre(&raw mut r, Type::StringOrStringWrapper())
            && can_inline_string_wrapper_add
        {
            // If the left hand side is a string wrapper, unwrap it.
            let left_string =
                Self::UnwrapStringWrapper(this, JSBinopReduction::left(&raw mut r), &raw mut effect, &raw mut control);
            // If the right hand side is a string wrapper, unwrap it.
            let right_string =
                Self::UnwrapStringWrapper(this, JSBinopReduction::right(&raw mut r), &raw mut effect, &raw mut control);
            // Generate the string addition.
            return Self::GenerateStringAddition(
                this,
                node,
                left_string,
                right_string,
                context,
                frame_state,
                &raw mut effect,
                &raw mut control,
                JSBinopReduction::ShouldCreateConsString(&raw mut r),
            );
        }
        // We never get here when we had String feedback.
        if JSBinopReduction::OneInputIs(&raw mut r, Type::String_()) {
            let mut flags = STRING_ADD_CHECK_NONE;
            if !JSBinopReduction::LeftInputIs(&raw mut r, Type::String_()) {
                flags = STRING_ADD_CONVERT_LEFT;
            } else if !JSBinopReduction::RightInputIs(&raw mut r, Type::String_()) {
                flags = STRING_ADD_CONVERT_RIGHT;
            }
            let mut properties = Operator::properties(Node::op(node));
            if JSBinopReduction::NeitherInputCanBe(&raw mut r, Type::Receiver()) {
                // Both sides are already strings, so we know that the
                // string addition will not cause any observable side
                // effects; it can still throw obviously.
                properties = op_or(Operator::kNoWrite, Operator::kNoDeopt);
            }
            // JSAdd(x:string, y) => CallStub[StringAdd](x, y)
            // JSAdd(x, y:string) => CallStub[StringAdd](x, y)
            let callable = CodeFactory::StringAdd(Self::isolate(this), flags);
            let call_descriptor = Linkage::GetStubCallDescriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().GetStackParameterCount(),
                <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
                properties,
                stub_call_mode::kCallCodeObject,
            );
            if Operator::ValueInputCount(Node::op(node)) > 2 {
                Node::RemoveInput(node, JSBinaryOpNode::FeedbackVectorIndex());
            }
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                0,
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                ),
            );
            NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceNumberBinop(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::PlainPrimitive()) {
            JSBinopReduction::ConvertInputsToNumber(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                JSBinopReduction::NumberOp(&raw mut r),
                Type::Number(),
            );
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceInt32Binop(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::PlainPrimitive()) {
            JSBinopReduction::ConvertInputsToNumber(&raw mut r);
            JSBinopReduction::ConvertInputsToUI32(&raw mut r, kSigned, kSigned);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                JSBinopReduction::NumberOp(&raw mut r),
                Type::Signed32(),
            );
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceUI32Shift(this: *mut Self, node: *mut Node, signedness: Signedness) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::PlainPrimitive()) {
            JSBinopReduction::ConvertInputsToNumber(&raw mut r);
            JSBinopReduction::ConvertInputsToUI32(&raw mut r, signedness, kUnsigned);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                JSBinopReduction::NumberOp(&raw mut r),
                if signedness == kUnsigned { Type::Unsigned32() } else { Type::Signed32() },
            );
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSComparison(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::String_()) {
            // If both inputs are definitely strings, perform a string comparison.
            let stringOp: *const Operator;
            match Node::opcode(node) {
                IrOpcode::kJSLessThan => {
                    stringOp = SimplifiedOperatorBuilder::StringLessThan(Self::simplified(this));
                }
                IrOpcode::kJSGreaterThan => {
                    stringOp = SimplifiedOperatorBuilder::StringLessThan(Self::simplified(this));
                    JSBinopReduction::SwapInputs(&raw mut r); // a > b => b < a
                }
                IrOpcode::kJSLessThanOrEqual => {
                    stringOp = SimplifiedOperatorBuilder::StringLessThanOrEqual(Self::simplified(this));
                }
                IrOpcode::kJSGreaterThanOrEqual => {
                    stringOp = SimplifiedOperatorBuilder::StringLessThanOrEqual(Self::simplified(this));
                    JSBinopReduction::SwapInputs(&raw mut r); // a >= b => b <= a
                }
                _ => return Reducer::NoChange(),
            }
            JSBinopReduction::ChangeToPureOperator(&raw mut r, stringOp, Type::Any());
            return Reducer::Changed(node);
        }
        let less_than: *const Operator;
        let less_than_or_equal: *const Operator;
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::Signed32())
            || JSBinopReduction::BothInputsAre(&raw mut r, Type::Unsigned32())
        {
            less_than = SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this));
            less_than_or_equal = SimplifiedOperatorBuilder::NumberLessThanOrEqual(Self::simplified(this));
        } else if JSBinopReduction::OneInputCannotBe(&raw mut r, Type::StringOrReceiver())
            && JSBinopReduction::BothInputsAre(&raw mut r, Type::PlainPrimitive())
        {
            JSBinopReduction::ConvertInputsToNumber(&raw mut r);
            less_than = SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this));
            less_than_or_equal = SimplifiedOperatorBuilder::NumberLessThanOrEqual(Self::simplified(this));
        } else if JSBinopReduction::IsStringCompareOperation(&raw mut r) {
            JSBinopReduction::CheckInputsToString(&raw mut r);
            less_than = SimplifiedOperatorBuilder::StringLessThan(Self::simplified(this));
            less_than_or_equal = SimplifiedOperatorBuilder::StringLessThanOrEqual(Self::simplified(this));
        } else {
            return Reducer::NoChange();
        }
        let comparison: *const Operator;
        match Node::opcode(node) {
            IrOpcode::kJSLessThan => {
                comparison = less_than;
            }
            IrOpcode::kJSGreaterThan => {
                comparison = less_than;
                JSBinopReduction::SwapInputs(&raw mut r); // a > b => b < a
            }
            IrOpcode::kJSLessThanOrEqual => {
                comparison = less_than_or_equal;
            }
            IrOpcode::kJSGreaterThanOrEqual => {
                comparison = less_than_or_equal;
                JSBinopReduction::SwapInputs(&raw mut r); // a >= b => b <= a
            }
            _ => return Reducer::NoChange(),
        }
        JSBinopReduction::ChangeToPureOperator(&raw mut r, comparison, Type::Any())
    }

    pub unsafe fn ReduceJSEqual(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::UniqueName()) {
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        if JSBinopReduction::IsInternalizedStringCompareOperation(&raw mut r) {
            JSBinopReduction::CheckInputsToInternalizedString(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::String_()) {
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::StringEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::Boolean()) {
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::Receiver()) {
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        if JSBinopReduction::OneInputIs(&raw mut r, Type::NullOrUndefined()) {
            AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
            Node::RemoveInput(
                node,
                if JSBinopReduction::LeftInputIs(&raw mut r, Type::NullOrUndefined()) { 0 } else { 1 },
            );
            Node::TrimInputCount(node, 1);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::ObjectIsUndetectable(Self::simplified(this)));
            return Reducer::Changed(node);
        }
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::Signed32())
            || JSBinopReduction::BothInputsAre(&raw mut r, Type::Unsigned32())
        {
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                Type::Any(),
            );
        } else if JSBinopReduction::BothInputsAre(&raw mut r, Type::Number()) {
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                Type::Any(),
            );
        } else if JSBinopReduction::IsReceiverCompareOperation(&raw mut r) {
            JSBinopReduction::CheckInputsToReceiver(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        } else if JSBinopReduction::IsReceiverOrNullOrUndefinedCompareOperation(&raw mut r) {
            // Check that both inputs are Receiver, Null or Undefined.
            JSBinopReduction::CheckInputsToReceiverOrNullOrUndefined(&raw mut r);
            // If one side is known to be a detectable receiver now, we
            // can simply perform reference equality here, since this
            // known detectable receiver is going to only match itself.
            if JSBinopReduction::OneInputIs(&raw mut r, Type::DetectableReceiver()) {
                return JSBinopReduction::ChangeToPureOperator(
                    &raw mut r,
                    SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                    Type::Any(),
                );
            }
            // Known that both sides are Receiver, Null or Undefined, the
            // abstract equality operation can be performed like this:
            //
            // if left == undefined || left == null
            //    then ObjectIsUndetectable(right)
            // else if right == undefined || right == null
            //    then ObjectIsUndetectable(left)
            // else ReferenceEqual(left, right)

            rt::local!(gasm, JSGraphAssembler);
            JSGraphAssembler::ctor(
                gasm,
                Self::broker(this),
                Self::jsgraph(this),
                MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                branch_semantics::kJS,
                &mut rt::scoped(__Cr_optional_function_fn_e5b47::__Cr_new_nullopt_t_77985(nullopt)).0,
                false,
            );
            let _gasm = rt::guard(gasm);
            GraphAssembler::InitializeEffectControl(
                gasm as *mut GraphAssembler,
                JSBinopReduction::effect(&raw mut r),
                JSBinopReduction::control(&raw mut r),
            );
            let lhs = TNode::<Object>::UncheckedCast(JSBinopReduction::left(&raw mut r));
            let rhs = TNode::<Object>::UncheckedCast(JSBinopReduction::right(&raw mut r));
            let mut done = rt::room!(GraphAssemblerLabel_1);
            GraphAssembler::MakeLabel_MachineRepresentation(
                &raw mut done,
                gasm as *mut GraphAssembler,
                machine_representation::kTagged,
            );
            let mut check_undetectable = rt::room!(GraphAssemblerLabel_1);
            GraphAssembler::MakeLabel_MachineRepresentation(
                &raw mut check_undetectable,
                gasm as *mut GraphAssembler,
                machine_representation::kTagged,
            );
            GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_T_920::<Object>(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::ReferenceEqual(
                    gasm,
                    lhs,
                    TNode::<Object>::new_T::<Undefined>(JSGraphAssembler::UndefinedConstant(gasm)),
                )
                .to_Node_ptr(),
                &raw mut check_undetectable,
                rhs,
            );
            GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_T_920::<Object>(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::ReferenceEqual(
                    gasm,
                    lhs,
                    TNode::<Object>::new_T::<Null>(JSGraphAssembler::NullConstant(gasm)),
                )
                .to_Node_ptr(),
                &raw mut check_undetectable,
                rhs,
            );
            GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_T_920::<Object>(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::ReferenceEqual(
                    gasm,
                    rhs,
                    TNode::<Object>::new_T::<Undefined>(JSGraphAssembler::UndefinedConstant(gasm)),
                )
                .to_Node_ptr(),
                &raw mut check_undetectable,
                lhs,
            );
            GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_T_920::<Object>(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::ReferenceEqual(
                    gasm,
                    rhs,
                    TNode::<Object>::new_T::<Null>(JSGraphAssembler::NullConstant(gasm)),
                )
                .to_Node_ptr(),
                &raw mut check_undetectable,
                lhs,
            );
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Boolean>(
                gasm as *mut GraphAssembler,
                &raw mut done,
                JSGraphAssembler::ReferenceEqual(gasm, lhs, rhs),
            );
            GraphAssembler::Bind::<1>(gasm as *mut GraphAssembler, &raw mut check_undetectable);
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Boolean>(
                gasm as *mut GraphAssembler,
                &raw mut done,
                JSGraphAssembler::ObjectIsUndetectable(
                    gasm,
                    GraphAssemblerLabel_1::PhiAt_203::<Object>(&raw mut check_undetectable, 0),
                ),
            );
            GraphAssembler::Bind::<1>(gasm as *mut GraphAssembler, &raw mut done);
            let value = GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut done, 0);
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                GraphAssembler::effect(gasm as *const GraphAssembler).base.to_Node_ptr(),
                GraphAssembler::control(gasm as *const GraphAssembler).base.to_Node_ptr(),
            );
            return AdvancedReducer::Replace(value);
        } else if JSBinopReduction::IsStringCompareOperation(&raw mut r) {
            JSBinopReduction::CheckInputsToString(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::StringEqual(Self::simplified(this)),
                Type::Any(),
            );
        } else if JSBinopReduction::IsSymbolCompareOperation(&raw mut r) {
            JSBinopReduction::CheckInputsToSymbol(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSStrictEqual(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if Type::IsSingleton(&JSBinopReduction::type_(&raw mut r)) {
            // Let ConstantFoldingReducer handle this.
            return Reducer::NoChange();
        }
        if JSBinopReduction::left(&raw mut r) == JSBinopReduction::right(&raw mut r) {
            // x === x is always true if x != NaN
            let replacement = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ObjectIsNaN(Self::simplified(this)),
                    JSBinopReduction::left(&raw mut r),
                ),
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                replacement,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(replacement);
        }
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::Unique()) {
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        if JSBinopReduction::OneInputIs(&raw mut r, (*this).pointer_comparable_type_) {
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        if JSBinopReduction::IsInternalizedStringCompareOperation(&raw mut r) {
            JSBinopReduction::CheckInputsToInternalizedString(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::String_()) {
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::StringEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        if JSBinopReduction::IsStringOrOddballCompareOperation(&raw mut r) {
            JSBinopReduction::CheckInputsToStringOrOddball(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::StringOrOddballStrictEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        let mut hint: NumberOperationHint = 0;
        let mut hint_bigint: BigIntOperationHint = 0;
        if JSBinopReduction::BothInputsAre(&raw mut r, Type::Signed32())
            || JSBinopReduction::BothInputsAre(&raw mut r, Type::Unsigned32())
        {
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                Type::Any(),
            );
        } else if JSBinopReduction::GetCompareNumberOperationHint(&raw mut r, &raw mut hint)
            && hint != number_operation_hint::kNumberOrOddball
            && hint != number_operation_hint::kNumberOrBoolean
        {
            // SpeculativeNumberEqual performs implicit conversion of oddballs to
            // numbers, so me must not generate it for strict equality with respective
            // hint.
            return JSBinopReduction::ChangeToSpeculativeOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::SpeculativeNumberEqual(Self::simplified(this), hint),
                Type::Boolean(),
            );
        } else if JSBinopReduction::BothInputsAre(&raw mut r, Type::Number()) {
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                Type::Any(),
            );
        } else if JSBinopReduction::GetCompareBigIntOperationHint(&raw mut r, &raw mut hint_bigint) {
            return JSBinopReduction::ChangeToSpeculativeOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::SpeculativeBigIntEqual(Self::simplified(this), hint_bigint),
                Type::Boolean(),
            );
        } else if JSBinopReduction::IsReceiverCompareOperation(&raw mut r) {
            // For strict equality, it's enough to know that one input is a Receiver,
            // as a strict equality comparison with a Receiver can only yield true if
            // both sides refer to the same Receiver.
            JSBinopReduction::CheckLeftInputToReceiver(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        } else if JSBinopReduction::IsReceiverOrNullOrUndefinedCompareOperation(&raw mut r) {
            // For strict equality, it's enough to know that one input is a Receiver,
            // Null or Undefined, as a strict equality comparison with a Receiver,
            // Null or Undefined can only yield true if both sides refer to the same
            // instance.
            JSBinopReduction::CheckLeftInputToReceiverOrNullOrUndefined(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        } else if JSBinopReduction::IsStringCompareOperation(&raw mut r) {
            JSBinopReduction::CheckInputsToString(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::StringEqual(Self::simplified(this)),
                Type::Any(),
            );
        } else if JSBinopReduction::IsSymbolCompareOperation(&raw mut r) {
            // For strict equality, it's enough to know that one input is a Symbol,
            // as a strict equality comparison with a Symbol can only yield true if
            // both sides refer to the same Symbol.
            JSBinopReduction::CheckLeftInputToSymbol(&raw mut r);
            return JSBinopReduction::ChangeToPureOperator(
                &raw mut r,
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                Type::Any(),
            );
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSToName(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::Name()) {
            // JSToName(x:name) => x
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSToLength(this: *mut Self, node: *mut Node) -> Reduction {
        let mut input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, (*(*this).type_cache_).kIntegerOrMinusZero) {
            if input_type.IsNone() || Type::Max(&raw const input_type) <= 0.0 {
                input = JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr();
            } else if Type::Min(&raw const input_type) >= kMaxSafeInteger {
                input = JSGraph::ConstantNoHole(Self::jsgraph(this), kMaxSafeInteger);
            } else {
                if Type::Min(&raw const input_type) <= 0.0 {
                    input = TFGraph::NewNode_Operator_ptr_T_Node_ptr_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberMax(Self::simplified(this)),
                        JSGraph::ZeroConstant(Self::jsgraph(this)),
                        input,
                    );
                }
                if Type::Max(&raw const input_type) > kMaxSafeInteger {
                    input = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberMin(Self::simplified(this)),
                        JSGraph::ConstantNoHole(Self::jsgraph(this), kMaxSafeInteger),
                        input,
                    );
                }
            }
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSToNumberInput(this: *mut Self, input: *mut Node) -> Reduction {
        // Try constant-folding of JSToNumber with constant inputs.
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::String_()) {
            let m = HeapObjectMatcher::new(input);
            if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
                && ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
            {
                let mut input_value =
                    ObjectRef::AsString(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
                let mut number = StringRef::ToNumber(&raw mut input_value, Self::broker(this));
                if !number.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    return Reducer::NoChange();
                }
                return AdvancedReducer::Replace(JSGraph::ConstantNoHole(
                    Self::jsgraph(this),
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut number),
                ));
            }
        }
        if input_type.IsHeapConstant() {
            let mut input_value = HeapConstantType::Ref(Type::AsHeapConstant(&raw const input_type));
            let mut value = 0.0f64;
            if Maybe::<f64>::v8_To_T_const_78c1d(
                &ObjectRef::OddballToNumber(&raw const input_value.base, Self::broker(this)),
                &raw mut value,
            ) {
                return AdvancedReducer::Replace(JSGraph::ConstantNoHole(Self::jsgraph(this), value));
            }
        }
        if Type::Is(&raw const input_type, Type::Number()) {
            // JSToNumber(x:number) => x
            return Reducer::Changed(input);
        }
        if Type::Is(&raw const input_type, Type::Undefined()) {
            // JSToNumber(undefined) => #NaN
            return AdvancedReducer::Replace(JSGraph::NaNConstant(Self::jsgraph(this)).to_Node_ptr());
        }
        if Type::Is(&raw const input_type, Type::Null()) {
            // JSToNumber(null) => #0
            return AdvancedReducer::Replace(JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr());
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSToNumber(this: *mut Self, node: *mut Node) -> Reduction {
        // Try to reduce the input first.
        let input = Node::InputAt(node, 0);
        let reduction = Self::ReduceJSToNumberInput(this, input);
        if reduction.Changed() {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                reduction.replacement(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return reduction;
        }
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::PlainPrimitive()) {
            AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
            Node::TrimInputCount(node, 1);
            // For a PlainPrimitive, ToNumeric is the same as ToNumber.
            let node_type = NodeProperties::GetType(node);
            NodeProperties::SetType(node, Type::Intersect(node_type, Type::Number(), TFGraph::zone(Self::graph(this))));
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::PlainPrimitiveToNumber(Self::simplified(this)));
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSToBigInt(this: *mut Self, node: *mut Node) -> Reduction {
        // TODO(panq): Reduce constant inputs.
        let input = Node::InputAt(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::BigInt()) {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return Reducer::Changed(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSToBigIntConvertNumber(this: *mut Self, node: *mut Node) -> Reduction {
        // TODO(panq): Reduce constant inputs.
        let input = Node::InputAt(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::BigInt()) {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return Reducer::Changed(input);
        } else if Type::Is(&raw const input_type, Type::Signed32OrMinusZero())
            || Type::Is(&raw const input_type, Type::Unsigned32OrMinusZero())
        {
            AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
            Node::TrimInputCount(node, 1);
            let node_type = NodeProperties::GetType(node);
            NodeProperties::SetType(
                node,
                Type::Intersect(node_type, Type::SignedBigInt64(), TFGraph::zone(Self::graph(this))),
            );
            NodeProperties::ChangeOp(
                node,
                SimplifiedOperatorBuilder::Integral32OrMinusZeroToBigInt(Self::simplified(this)),
            );
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSToNumeric(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::NonBigIntPrimitive()) {
            // ToNumeric(x:primitive\bigint) => ToNumber(x)
            NodeProperties::ChangeOp(node, JSOperatorBuilder::ToNumber(Self::javascript(this)));
            let node_type = NodeProperties::GetType(node);
            NodeProperties::SetType(node, Type::Intersect(node_type, Type::Number(), TFGraph::zone(Self::graph(this))));
            return Reducer::Changed(node).FollowedBy(Self::ReduceJSToNumber(this, node));
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSToStringInput(this: *mut Self, input: *mut Node) -> Reduction {
        if Node::opcode(input) == IrOpcode::kJSToString {
            // Recursively try to reduce the input first.
            let result = Self::ReduceJSToString(this, input);
            if result.Changed() {
                return result;
            }
            // JSToString(JSToString(x)) => JSToString(x)
            return Reducer::Changed(input);
        }
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::String_()) {
            // JSToString(x:string) => x
            return Reducer::Changed(input);
        }
        if Type::Is(&raw const input_type, Type::Boolean()) {
            return AdvancedReducer::Replace(TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Select(
                    Self::common(this),
                    machine_representation::kTagged,
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                input,
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<InternalizedString>(
                        FactoryBase::<Factory>::internal_true_string_f8266(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                ),
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<InternalizedString>(
                        FactoryBase::<Factory>::internal_false_string_6386e(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                ),
            ));
        }
        if Type::Is(&raw const input_type, Type::Undefined()) {
            return AdvancedReducer::Replace(JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_undefined_string_21d3e(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            ));
        }
        if Type::Is(&raw const input_type, Type::Null()) {
            return AdvancedReducer::Replace(JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_null_string_26a5c(Self::factory(this) as *mut FactoryBase<Factory>),
                ),
            ));
        }
        if Type::Is(&raw const input_type, Type::NaN()) {
            return AdvancedReducer::Replace(JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_NaN_string_18e0c(Self::factory(this) as *mut FactoryBase<Factory>),
                ),
            ));
        }
        if Type::Is(&raw const input_type, Type::Number()) {
            return AdvancedReducer::Replace(TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberToString(Self::simplified(this)),
                input,
            ));
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSToString(this: *mut Self, node: *mut Node) -> Reduction {
        // Try to reduce the input first.
        let input = Node::InputAt(node, 0);
        let reduction = Self::ReduceJSToStringInput(this, input);
        if reduction.Changed() {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                reduction.replacement(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return reduction;
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSToObject(this: *mut Self, node: *mut Node) -> Reduction {
        let receiver = NodeProperties::GetValueInput(node, 0);
        let receiver_type = NodeProperties::GetType(receiver);
        let context = NodeProperties::GetContextInput(node);
        let frame_state = NodeProperties::GetFrameStateInput(node);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let mut control = NodeProperties::GetControlInput(node, 0);
        if Type::Is(&raw const receiver_type, Type::Receiver()) {
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, receiver, effect, control);
            return AdvancedReducer::Replace(receiver);
        }
        // Check whether {receiver} is a spec object.
        let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsReceiver(Self::simplified(this)),
            receiver,
        );
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
            check,
            control,
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        let etrue = effect;
        let rtrue = receiver;
        let mut if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        let mut efalse = effect;
        // Convert {receiver} using the ToObjectStub.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToObject);
        let call_descriptor = Linkage::GetStubCallDescriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            callable.descriptor().GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
            Operator::properties(Node::op(node)),
            stub_call_mode::kCallCodeObject,
        );
        if_false = TFGraph::NewNode_Node_ptr_8d33(
            Self::graph(this),
            CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code())),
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
        NodeProperties::SetType(call, NodeProperties::GetType(node));
        // Update potential {IfException} uses of {node} to point to the above
        // ToObject stub call node instead. Note that the stub can only throw on
        // receivers that can be null or undefined.
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if Type::Maybe(&raw const receiver_type, Type::NullOrUndefined())
            && NodeProperties::IsExceptionalCall(node, &raw mut on_exception)
        {
            NodeProperties::ReplaceControlInput(on_exception, if_false, 0);
            NodeProperties::ReplaceEffectInput(on_exception, efalse, 0);
            if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                if_false,
            );
            AdvancedReducer::Revisit(this as *mut AdvancedReducer, on_exception);
        }
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            if_true,
            if_false,
        );
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            etrue,
            efalse,
            control,
        );
        // Morph the {node} into an appropriate Phi.
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, node, effect, control);
        Node::ReplaceInput(node, 0, rtrue);
        Node::ReplaceInput(node, 1, rfalse);
        Node::ReplaceInput(node, 2, control);
        Node::TrimInputCount(node, 3);
        NodeProperties::ChangeOp(
            node,
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
        );
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSLoadNamed(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSLoadNamedNode::new(node);
        let receiver = n.object().to_Node_ptr();
        let receiver_type = NodeProperties::GetType(receiver);
        let name = NamedAccess::name(NamedAccessOf(Node::op(node)));
        let length_str = JSHeapBroker::length_string(Self::broker(this)).base.base;
        // Optimize "length" property of strings.
        if ObjectRef::equals(&raw const name.base.base, length_str.base.base)
            && Type::Is(&raw const receiver_type, Type::String_())
        {
            let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
                receiver,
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
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSHasInPrototypeChain(this: *mut Self, node: *mut Node) -> Reduction {
        let mut value = NodeProperties::GetValueInput(node, 0);
        let value_type = NodeProperties::GetType(value);
        let prototype = NodeProperties::GetValueInput(node, 1);
        let context = NodeProperties::GetContextInput(node);
        let frame_state = NodeProperties::GetFrameStateInput(node);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let mut control = NodeProperties::GetControlInput(node, 0);
        // If {value} cannot be a receiver, then it cannot have {prototype} in
        // it's prototype chain (all Primitive values have a null prototype).
        if Type::Is(&raw const value_type, Type::Primitive()) {
            value = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
            return AdvancedReducer::Replace(value);
        }
        let check0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
            value,
        );
        let branch0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
            check0,
            control,
        );
        let if_true0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch0,
        );
        let etrue0 = effect;
        let vtrue0 = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch0,
        );
        // Loop through the {value}s prototype chain looking for the {prototype}.
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
            control,
            control,
        );
        let loop_ = control;
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            effect,
            effect,
            loop_,
        );
        let eloop = effect;
        let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Terminate(Self::common(this)),
            eloop,
            loop_,
        );
        AdvancedReducer::MergeControlToEnd(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            terminate,
        );
        value = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            value,
            value,
            loop_,
        );
        let vloop = value;
        NodeProperties::SetType(vloop, Type::NonInternal());
        // Load the {value} map and instance type.
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                Self::simplified(this),
                &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            ),
            value,
            effect,
            control,
        );
        let value_map = effect;
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForMapInstanceType()),
            value_map,
            effect,
            control,
        );
        let value_instance_type = effect;
        // Check if the {value} is a special receiver, because for special
        // receivers, i.e. proxies or API values that need access checks,
        // we have to use the %HasInPrototypeChain runtime function instead.
        let check1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberLessThanOrEqual(Self::simplified(this)),
            value_instance_type,
            JSGraph::ConstantNoHole(Self::jsgraph(this), instance_types::LAST_SPECIAL_RECEIVER_TYPE as f64),
        );
        let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
            check1,
            control,
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch1,
        );
        let mut if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch1,
        );
        let etrue1 = effect;
        // Check if the {value} is not a receiver at all.
        let check10 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
            value_instance_type,
            JSGraph::ConstantNoHole(Self::jsgraph(this), instance_types::FIRST_JS_RECEIVER_TYPE as f64),
        );
        let branch10 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
            check10,
            if_true1,
        );
        // A primitive value cannot match the {prototype} we're looking for.
        if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch10,
        );
        let vtrue1 = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        let mut if_false1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch10,
        );
        let mut efalse1 = etrue1;
        // Slow path, need to call the %HasInPrototypeChain runtime function.
        if_false1 = TFGraph::NewNode_Node_ptr_8d33(
            Self::graph(this),
            JSOperatorBuilder::CallRuntime(Self::javascript(this), Runtime::kHasInPrototypeChain),
            value,
            prototype,
            context,
            frame_state,
            efalse1,
            if_false1,
        );
        efalse1 = if_false1;
        let vfalse1 = efalse1;
        // Replace any potential {IfException} uses of {node} to catch
        // exceptions from this %HasInPrototypeChain runtime call instead.
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(node, &raw mut on_exception) {
            NodeProperties::ReplaceControlInput(on_exception, vfalse1, 0);
            NodeProperties::ReplaceEffectInput(on_exception, efalse1, 0);
            if_false1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                vfalse1,
            );
            AdvancedReducer::Revisit(this as *mut AdvancedReducer, on_exception);
        }
        // Load the {value} prototype.
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForMapPrototype()),
            value_map,
            effect,
            control,
        );
        let value_prototype = effect;
        // Check if we reached the end of {value}s prototype chain.
        let check2 = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Null>(
            Self::graph(this),
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            value_prototype,
            JSGraph::NullConstant(Self::jsgraph(this)),
        );
        let branch2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check2,
            control,
        );
        let if_true2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch2,
        );
        let etrue2 = effect;
        let vtrue2 = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch2,
        );
        // Check if we reached the {prototype}.
        let check3 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            value_prototype,
            prototype,
        );
        let branch3 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check3,
            control,
        );
        let if_true3 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch3,
        );
        let etrue3 = effect;
        let vtrue3 = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch3,
        );
        // Close the loop.
        Node::ReplaceInput(vloop, 1, value_prototype);
        Node::ReplaceInput(eloop, 1, effect);
        Node::ReplaceInput(loop_, 1, control);
        control = TFGraph::NewNode_Node_ptr_6ece(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 5),
            if_true0,
            if_true1,
            if_true2,
            if_true3,
            if_false1,
        );
        effect = TFGraph::NewNode_Node_ptr_8d33(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 5),
            etrue0,
            etrue1,
            etrue2,
            etrue3,
            efalse1,
            control,
        );
        // Morph the {node} into an appropriate Phi.
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, node, effect, control);
        Node::ReplaceInput(node, 0, vtrue0);
        Node::ReplaceInput(node, 1, vtrue1);
        Node::ReplaceInput(node, 2, vtrue2);
        Node::ReplaceInput(node, 3, vtrue3);
        Node::ReplaceInput(node, 4, vfalse1);
        Node::ReplaceInput(node, 5, control);
        Node::TrimInputCount(node, 6);
        NodeProperties::ChangeOp(
            node,
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 5),
        );
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSOrdinaryHasInstance(this: *mut Self, node: *mut Node) -> Reduction {
        let constructor = NodeProperties::GetValueInput(node, 0);
        let constructor_type = NodeProperties::GetType(constructor);
        let object = NodeProperties::GetValueInput(node, 1);
        let object_type = NodeProperties::GetType(object);
        // Check if the {constructor} cannot be callable.
        // See ES6 section 7.3.19 OrdinaryHasInstance ( C, O ) step 1.
        if !Type::Maybe(&raw const constructor_type, Type::Callable()) {
            let value = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        // If the {constructor} cannot be a JSBoundFunction and then {object}
        // cannot be a JSReceiver, then this can be constant-folded to false.
        // See ES6 section 7.3.19 OrdinaryHasInstance ( C, O ) step 2 and 3.
        if !Type::Maybe(&raw const object_type, Type::Receiver())
            && !Type::Maybe(&raw const constructor_type, Type::BoundFunction())
        {
            let value = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSHasContextExtension(this: *mut Self, node: *mut Node) -> Reduction {
        let depth =
            *OpParameter::<usize, compiler_OpEqualTo_686cf<usize>, compiler_OpHash_b52b5<usize>>(Node::op(node));
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut context = TNode::<Context>::UncheckedCast(NodeProperties::GetContextInput(node));
        let control = NodeProperties::GetControlInput(node, 0);
        rt::local!(gasm, JSGraphAssembler);
        JSGraphAssembler::ctor(
            gasm,
            Self::broker(this),
            (*this).jsgraph_,
            MachineGraph::zone((*this).jsgraph_ as *const MachineGraph),
            branch_semantics::kJS,
            &mut rt::scoped(__Cr_optional_function_fn_e5b47::__Cr_new_nullopt_t_77985(nullopt)).0,
            false,
        );
        let _gasm = rt::guard(gasm);
        GraphAssembler::InitializeEffectControl(gasm as *mut GraphAssembler, effect, control);
        for _ in 0..depth {
            context = JSGraphAssembler::LoadField_TNode_HeapObject::<Context>(
                gasm,
                &AccessBuilder::ForContextSlotKnownPointer(Context::PREVIOUS_INDEX as usize),
                TNode::<HeapObject>::new_T::<Context>(context),
            );
        }
        let scope_info = JSGraphAssembler::LoadField_TNode_HeapObject::<ScopeInfo>(
            gasm,
            &AccessBuilder::ForContextSlot(Context::SCOPE_INFO_INDEX as usize),
            TNode::<HeapObject>::new_T::<Context>(context),
        );
        let scope_info_flags = JSGraphAssembler::EnterMachineGraph::<Word32T, Word32T>(
            gasm,
            JSGraphAssembler::LoadField_TNode_HeapObject::<Word32T>(
                gasm,
                &AccessBuilder::ForScopeInfoFlags(),
                TNode::<HeapObject>::new_T::<ScopeInfo>(scope_info),
            ),
            UseInfo::TruncatingWord32(),
        );
        let flags_masked = GraphAssembler::Word32And(
            gasm as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(scope_info_flags),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
                gasm as *mut GraphAssembler,
                BitField_bool_25_1::base_kMask_c768b,
            )),
        );
        let no_extension = TNode::<Word32T>::new_T::<BoolT>(GraphAssembler::Word32Equal(
            gasm as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(flags_masked),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
                gasm as *mut GraphAssembler,
                0,
            )),
        ));
        let has_extension = TNode::<Word32T>::new_T::<BoolT>(GraphAssembler::Word32Equal(
            gasm as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(no_extension),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
                gasm as *mut GraphAssembler,
                0,
            )),
        ));
        let has_extension_boolean = JSGraphAssembler::ExitMachineGraph::<Word32T, Boolean>(
            gasm,
            has_extension,
            machine_representation::kBit,
            Type::Boolean(),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            has_extension_boolean.to_Node_ptr(),
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_Node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_Node_ptr(),
        );
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSLoadContextNoCell(this: *mut Self, node: *mut Node) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let mut context = NodeProperties::GetContextInput(node);
        let control = NodeProperties::GetControlInput(node, 0);
        let mut i: usize = 0;
        while i < (*access).depth() {
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForContextSlotKnownPointer(Context::PREVIOUS_INDEX as usize),
                ),
                context,
                effect,
                control,
            );
            context = effect;
            i = i.wrapping_add(1);
        }
        Node::ReplaceInput(node, 0, context);
        Node::ReplaceInput(node, 1, effect);
        NodeProperties::ChangeOp(
            node,
            SimplifiedOperatorBuilder::LoadField(
                Self::simplified(this),
                &AccessBuilder::ForContextSlot((*access).index()),
            ),
        );
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSLoadContext(this: *mut Self, node: *mut Node) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        rt::local!(gasm, JSGraphAssembler);
        JSGraphAssembler::ctor(
            gasm,
            Self::broker(this),
            Self::jsgraph(this),
            MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
            branch_semantics::kJS,
            &mut rt::scoped(__Cr_optional_function_fn_e5b47::__Cr_new_nullopt_t_77985(nullopt)).0,
            false,
        );
        let _gasm = rt::guard(gasm);
        GraphAssembler::InitializeEffectControl(gasm as *mut GraphAssembler, effect, control);
        let mut context = TNode::<Context>::UncheckedCast(NodeProperties::GetContextInput(node));
        let mut i: usize = 0;
        while i < (*access).depth() {
            context = JSGraphAssembler::LoadField_TNode_HeapObject::<Context>(
                gasm,
                &AccessBuilder::ForContextSlotKnownPointer(Context::PREVIOUS_INDEX as usize),
                TNode::<HeapObject>::new_T::<Context>(context),
            );
            i = i.wrapping_add(1);
        }
        let mut value = JSGraphAssembler::LoadField_TNode_HeapObject::<Object>(
            gasm,
            &AccessBuilder::ForContextSlot((*access).index()),
            TNode::<HeapObject>::new_T::<Context>(context),
        );
        let result: TNode<Object> = {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<Object, Boolean>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<Object>>);
            JSGraphAssembler::SelectIf_Object(t_1.p(), gasm, JSGraphAssembler::ObjectIsSmi(gasm, value));
            JSGraphAssembler_IfBuilder1::<Object, Boolean>::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Object }>(
                JSGraphAssembler_IfBuilder1::<Object, Boolean>::compiler_Else_function_fn_ref_dc19d(
                    JSGraphAssembler_IfBuilder1::<Object, Boolean>::compiler_Then_function_fn_ref_c9da7(t_1.live(), {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_75544(
                            t_2.p(),
                            JSTypedLowering_ReduceJSLoadContext_Lambda_1665 { value: &raw mut value },
                        );
                        t_2.live()
                    }),
                    {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_17fae(
                            t_3.p(),
                            JSTypedLowering_ReduceJSLoadContext_Lambda_1666 { gasm, value: &raw mut value },
                        );
                        t_3.live()
                    },
                ),
            )
        };
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            result.to_Node_ptr(),
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_Node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_Node_ptr(),
        );
        Reducer::Changed(node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSLoadContext_Lambda_1665 {
    pub value: *mut TNode<Object>,
}

impl JSTypedLowering_ReduceJSLoadContext_Lambda_1665 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { *(*this).value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSLoadContext_Lambda_1666 {
    pub gasm: *mut JSGraphAssembler,
    pub value: *mut TNode<Object>,
}

impl JSTypedLowering_ReduceJSLoadContext_Lambda_1666 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let value_map =
            JSGraphAssembler::LoadMap((*this).gasm, TNode::<HeapObject>::UncheckedCast((*(*this).value).to_Node_ptr()));
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<Object, Boolean>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<Object>>);
            JSGraphAssembler::SelectIf_Object(
                t_1.p(),
                (*this).gasm,
                JSGraphAssembler::IsContextCellMap((*this).gasm, TNode::<Object>::new_T::<Map>(value_map)),
            );
            JSGraphAssembler_IfBuilder1::<Object, Boolean>::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Object }>(
                JSGraphAssembler_IfBuilder1::<Object, Boolean>::ExpectFalse(JSGraphAssembler_IfBuilder1::<
                    Object,
                    Boolean,
                >::compiler_Else_function_fn_ref_dc19d(
                    JSGraphAssembler_IfBuilder1::<Object, Boolean>::compiler_Then_function_fn_ref_c9da7(t_1.live(), {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_39327(
                            t_2.p(),
                            JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670 {
                                value: (*this).value,
                                gasm: (*this).gasm,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_f305c(
                            t_3.p(),
                            JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703 { value: (*this).value },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670 {
    pub value: *mut TNode<Object>,
    pub gasm: *mut JSGraphAssembler,
}

impl JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let mut heap_value = TNode::<HeapObject>::UncheckedCast((*(*this).value).to_Node_ptr());
        let mut state = JSGraphAssembler::LoadField_TNode_HeapObject::<Int32T>(
            (*this).gasm,
            &AccessBuilder::ForContextCellState(),
            heap_value,
        );
        const { assert!(ContextCell::kConst == 0) };
        const { assert!(ContextCell::kSmi == 1) };
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<Object, Word32T>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<Object>>);
            JSGraphAssembler::MachineSelectIf_Object(
                t_1.p(),
                (*this).gasm,
                TNode::<Word32T>::new_T::<BoolT>(GraphAssembler::Int32LessThanOrEqual(
                    (*this).gasm as *mut GraphAssembler,
                    SloppyTNode::<Int32T>::internal_new_T_456_79adf(state),
                    SloppyTNode::<Int32T>::new(GraphAssembler::Int32Constant(
                        (*this).gasm as *mut GraphAssembler,
                        ContextCell::kSmi,
                    )),
                )),
            );
            JSGraphAssembler_IfBuilder1::<Object, Word32T>::compiler_Value_74523::<{ PhiMachineRepresentationOf_Object }>(
                JSGraphAssembler_IfBuilder1::<Object, Word32T>::compiler_Else_function_fn_ref_dc19d(
                    JSGraphAssembler_IfBuilder1::<Object, Word32T>::compiler_Then_function_fn_ref_c9da7(t_1.live(), {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_25bbd(
                            t_2.p(),
                            JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680 {
                                gasm: (*this).gasm,
                                heap_value: &raw mut heap_value,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_c84b2(
                            t_3.p(),
                            JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685 {
                                gasm: (*this).gasm,
                                state: &raw mut state,
                                heap_value: &raw mut heap_value,
                            },
                        );
                        t_3.live()
                    },
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680 {
    pub gasm: *mut JSGraphAssembler,
    pub heap_value: *mut TNode<HeapObject>,
}

impl JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        JSGraphAssembler::LoadField_TNode_HeapObject::<Object>(
            (*this).gasm,
            &AccessBuilder::ForContextCellTaggedValue(),
            *(*this).heap_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685 {
    pub gasm: *mut JSGraphAssembler,
    pub state: *mut TNode<Int32T>,
    pub heap_value: *mut TNode<HeapObject>,
}

impl JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        rt::temp!(t_1, JSGraphAssembler_IfBuilder1<Object, Word32T>);
        rt::temp!(t_2, __Cr_function_7c2b3<TNode<Object>>);
        rt::temp!(t_3, __Cr_function_7c2b3<TNode<Object>>);
        JSGraphAssembler::MachineSelectIf_Object(
            t_1.p(),
            (*this).gasm,
            TNode::<Word32T>::new_T::<BoolT>(GraphAssembler::Word32Equal(
                (*this).gasm as *mut GraphAssembler,
                SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Int32T>(*(*this).state),
                SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                    (*this).gasm as *mut GraphAssembler,
                    ContextCell::kInt32,
                )),
            )),
        );
        JSGraphAssembler_IfBuilder1::<Object, Word32T>::compiler_Value_74523::<{ PhiMachineRepresentationOf_Object }>(
            JSGraphAssembler_IfBuilder1::<Object, Word32T>::compiler_Else_function_fn_ref_dc19d(
                JSGraphAssembler_IfBuilder1::<Object, Word32T>::compiler_Then_function_fn_ref_c9da7(t_1.live(), {
                    __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_4eb86(
                        t_2.p(),
                        JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689 {
                            gasm: (*this).gasm,
                            heap_value: (*this).heap_value,
                        },
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_b8b04(
                        t_3.p(),
                        JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694 {
                            gasm: (*this).gasm,
                            heap_value: (*this).heap_value,
                        },
                    );
                    t_3.live()
                },
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689 {
    pub gasm: *mut JSGraphAssembler,
    pub heap_value: *mut TNode<HeapObject>,
}

impl JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::LoadField_TNode_HeapObject::<internal_Union_e13b5<Smi, HeapNumber>>(
            (*this).gasm,
            &AccessBuilder::ForContextCellInt32Value(),
            *(*this).heap_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694 {
    pub gasm: *mut JSGraphAssembler,
    pub heap_value: *mut TNode<HeapObject>,
}

impl JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::LoadField_TNode_HeapObject::<internal_Union_e13b5<Smi, HeapNumber>>(
            (*this).gasm,
            &AccessBuilder::ForContextCellFloat64Value(),
            *(*this).heap_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703 {
    pub value: *mut TNode<Object>,
}

impl JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { *(*this).value }
}

impl JSTypedLowering {
    pub unsafe fn ReduceJSStoreContextNoCell(this: *mut Self, node: *mut Node) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let mut context = NodeProperties::GetContextInput(node);
        let control = NodeProperties::GetControlInput(node, 0);
        let value = NodeProperties::GetValueInput(node, 0);
        let mut i: usize = 0;
        while i < (*access).depth() {
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForContextSlotKnownPointer(Context::PREVIOUS_INDEX as usize),
                ),
                context,
                effect,
                control,
            );
            context = effect;
            i = i.wrapping_add(1);
        }
        Node::ReplaceInput(node, 0, context);
        Node::ReplaceInput(node, 1, value);
        Node::ReplaceInput(node, 2, effect);
        NodeProperties::ChangeOp(
            node,
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForContextSlot((*access).index()),
                true,
            ),
        );
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSStoreContext(this: *mut Self, node: *mut Node) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let mut frame_state = FrameState::new(NodeProperties::GetFrameStateInput(node));
        rt::local!(gasm, JSGraphAssembler);
        JSGraphAssembler::ctor(
            gasm,
            Self::broker(this),
            Self::jsgraph(this),
            MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
            branch_semantics::kJS,
            &mut rt::scoped(__Cr_optional_function_fn_e5b47::__Cr_new_nullopt_t_77985(nullopt)).0,
            false,
        );
        let _gasm = rt::guard(gasm);
        GraphAssembler::InitializeEffectControl(gasm as *mut GraphAssembler, effect, control);
        let mut context = TNode::<Context>::UncheckedCast(NodeProperties::GetContextInput(node));
        let mut i: usize = 0;
        while i < (*access).depth() {
            context = JSGraphAssembler::LoadField_TNode_HeapObject::<Context>(
                gasm,
                &AccessBuilder::ForContextSlotKnownPointer(Context::PREVIOUS_INDEX as usize),
                TNode::<HeapObject>::new_T::<Context>(context),
            );
            i = i.wrapping_add(1);
        }
        let mut old_value = JSGraphAssembler::LoadField_TNode_HeapObject::<Object>(
            gasm,
            &AccessBuilder::ForContextSlot((*access).index()),
            TNode::<HeapObject>::new_T::<Context>(context),
        );
        let mut new_value = TNode::<Object>::UncheckedCast(NodeProperties::GetValueInput(node, 0));
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder0_Boolean);
            rt::temp!(t_2, __Cr_function_fn_d0930);
            rt::temp!(t_3, __Cr_function_fn_d0930);
            JSGraphAssembler::If(t_1.p(), gasm, JSGraphAssembler::ObjectIsSmi(gasm, old_value));
            JSGraphAssembler_IfBuilder0_Boolean::Else(
                JSGraphAssembler_IfBuilder0_Boolean::Then(t_1.live(), {
                    __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_3182d(
                        t_2.p(),
                        JSTypedLowering_ReduceJSStoreContext_Lambda_1759 {
                            gasm,
                            access,
                            context: &raw mut context,
                            new_value: &raw mut new_value,
                        },
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_7204b(
                        t_3.p(),
                        JSTypedLowering_ReduceJSStoreContext_Lambda_1763 {
                            gasm,
                            old_value: &raw mut old_value,
                            context: &raw mut context,
                            new_value: &raw mut new_value,
                            access,
                            frame_state: &raw mut frame_state,
                        },
                    );
                    t_3.live()
                },
            );
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_Node_ptr(),
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_Node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_Node_ptr(),
        );
        Reducer::Changed(node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSStoreContext_Lambda_1759 {
    pub gasm: *mut JSGraphAssembler,
    pub access: *const ContextAccess,
    pub context: *mut TNode<Context>,
    pub new_value: *mut TNode<Object>,
}

impl JSTypedLowering_ReduceJSStoreContext_Lambda_1759 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        JSGraphAssembler::StoreField(
            (*this).gasm,
            &AccessBuilder::ForContextSlot((*(*this).access).index()),
            (*(*this).context).to_Node_ptr(),
            (*(*this).new_value).to_Node_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSStoreContext_Lambda_1763 {
    pub gasm: *mut JSGraphAssembler,
    pub old_value: *mut TNode<Object>,
    pub context: *mut TNode<Context>,
    pub new_value: *mut TNode<Object>,
    pub access: *const ContextAccess,
    pub frame_state: *mut FrameState,
}

impl JSTypedLowering_ReduceJSStoreContext_Lambda_1763 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let old_value_map = JSGraphAssembler::LoadMap(
            (*this).gasm,
            TNode::<HeapObject>::UncheckedCast((*(*this).old_value).to_Node_ptr()),
        );
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder0_Boolean);
            rt::temp!(t_2, __Cr_function_fn_d0930);
            rt::temp!(t_3, __Cr_function_fn_d0930);
            JSGraphAssembler::If(
                t_1.p(),
                (*this).gasm,
                JSGraphAssembler::IsContextCellMap((*this).gasm, TNode::<Object>::new_T::<Map>(old_value_map)),
            );
            JSGraphAssembler_IfBuilder0_Boolean::ExpectFalse(JSGraphAssembler_IfBuilder0_Boolean::Else(
                JSGraphAssembler_IfBuilder0_Boolean::Then(t_1.live(), {
                    __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_8a5f1(
                        t_2.p(),
                        JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767 {
                            gasm: (*this).gasm,
                            context: (*this).context,
                            new_value: (*this).new_value,
                            access: (*this).access,
                            frame_state: (*this).frame_state,
                        },
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_5b90b(
                        t_3.p(),
                        JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772 {
                            gasm: (*this).gasm,
                            access: (*this).access,
                            context: (*this).context,
                            new_value: (*this).new_value,
                        },
                    );
                    t_3.live()
                },
            ));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767 {
    pub gasm: *mut JSGraphAssembler,
    pub context: *mut TNode<Context>,
    pub new_value: *mut TNode<Object>,
    pub access: *const ContextAccess,
    pub frame_state: *mut FrameState,
}

impl JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        JSGraphAssembler::DetachContextCell(
            (*this).gasm,
            TNode::<Object>::new_T::<Context>(*(*this).context),
            *(*this).new_value,
            (*(*this).access).index() as i32,
            *(*this).frame_state,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772 {
    pub gasm: *mut JSGraphAssembler,
    pub access: *const ContextAccess,
    pub context: *mut TNode<Context>,
    pub new_value: *mut TNode<Object>,
}

impl JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        JSGraphAssembler::StoreField(
            (*this).gasm,
            &AccessBuilder::ForContextSlot((*(*this).access).index()),
            (*(*this).context).to_Node_ptr(),
            (*(*this).new_value).to_Node_ptr(),
        );
    }
}

impl JSTypedLowering {
    /// Helper for ReduceJSLoadModule and ReduceJSStoreModule.
    pub unsafe fn BuildGetModuleCell(this: *mut Self, node: *mut Node) -> *mut Node {
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let cell_index = *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node));
        let module = NodeProperties::GetValueInput(node, 0);
        let module_type = NodeProperties::GetType(module);
        if module_type.IsHeapConstant() {
            let module_constant = ObjectRef::AsSourceTextModule(
                &HeapConstantType::Ref(Type::AsHeapConstant(&raw const module_type)).base,
            );
            let cell_constant =
                SourceTextModuleRef::GetCell(&raw const module_constant, Self::broker(this), cell_index);
            if cell_constant.has_value() {
                return JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    cell_constant.compiler_op_deref_const_6ec55().base.base,
                    Self::broker(this),
                );
            }
        }
        let field_access: FieldAccess;
        let index: i32;
        if SourceTextModuleDescriptor::GetCellIndexKind(cell_index) == SourceTextModuleDescriptor::kExport {
            field_access = AccessBuilder::ForModuleRegularExports();
            index = cell_index.wrapping_sub(1);
        } else {
            field_access = AccessBuilder::ForModuleRegularImports();
            index = cell_index.wrapping_neg().wrapping_sub(1);
        }
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &raw const field_access),
            module,
            effect,
            control,
        );
        let array = effect;
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                Self::simplified(this),
                &AccessBuilder::ForFixedArraySlot(index as usize, kFullWriteBarrier),
            ),
            array,
            effect,
            control,
        )
    }

    pub unsafe fn ReduceJSLoadModule(this: *mut Self, node: *mut Node) -> Reduction {
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let cell = Self::BuildGetModuleCell(this, node);
        if Operator::EffectOutputCount(Node::op(cell)) > 0 {
            effect = cell;
        }
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForCellValue()),
            cell,
            effect,
            control,
        );
        let value = effect;
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
        Reducer::Changed(value)
    }

    pub unsafe fn ReduceJSStoreModule(this: *mut Self, node: *mut Node) -> Reduction {
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let value = NodeProperties::GetValueInput(node, 1);
        let cell = Self::BuildGetModuleCell(this, node);
        if Operator::EffectOutputCount(Node::op(cell)) > 0 {
            effect = cell;
        }
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(Self::simplified(this), &AccessBuilder::ForCellValue(), true),
            cell,
            value,
            effect,
            control,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, effect, effect, control);
        Reducer::Changed(value)
    }
}

pub unsafe fn ReduceBuiltin(jsgraph: *mut JSGraph, node: *mut Node, builtin: Builtin, arity: i32, flags: Flags<u32>) {
    // Patch {node} to a direct CEntry call.
    // ----------- A r g u m e n t s -----------
    // -- 0: CEntry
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
    rt::check!(
        Builtins::IsCpp(builtin) && Builtins::IsEnabledAndNotJSTrampoline(builtin),
        V8_Fatal,
        c"Builtins::IsCpp(builtin) && Builtins::IsEnabledAndNotJSTrampoline(builtin)"
    );
    let _cmp = CmpGEImpl_i32_i32(arity.wrapping_add(kJSArgcReceiverSlots), Builtins::GetFormalParameterCount(builtin));
    rt::check!(_cmp, V8_Fatal, c"arity + kJSArgcReceiverSlots >= Builtins::GetFormalParameterCount(builtin)");
    // The logic contained here is mirrored in Builtins::Generate_Adaptor.
    // Keep these in sync.

    let target = Node::InputAt(node, JSCallOrConstructNode::TargetIndex());
    // Unify representations between construct and call nodes. For construct
    // nodes, the receiver is undefined. For call nodes, the new_target is
    // undefined.
    let zone = MachineGraph::zone(jsgraph as *const MachineGraph);
    let new_target: *mut Node;
    if Node::opcode(node) == IrOpcode::kJSConstruct {
        new_target =
            JSConstructNodeBase::<1004>::new_target(&JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(node))
                .to_Node_ptr();
        Node::ReplaceInput(
            node,
            JSConstructNodeBase::<1004>::NewTargetIndex(),
            JSGraph::UndefinedConstant(jsgraph).to_Node_ptr(),
        );
        Node::RemoveInput(
            node,
            JSCallOrConstructNode::FeedbackVectorIndex(
                &JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(node).base,
            ),
        );
    } else {
        new_target = JSGraph::UndefinedConstant(jsgraph).to_Node_ptr();
        Node::RemoveInput(
            node,
            JSCallOrConstructNode::FeedbackVectorIndex(&JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node).base),
        );
    }
    // CPP builtins are implemented in C++, and we can inline it.
    // CPP builtins create a builtin exit frame.
    let has_builtin_exit_frame = true;
    let stub = JSGraph::CEntryStubConstant(jsgraph, 1, argv_mode::kStack, has_builtin_exit_frame);
    Node::ReplaceInput(node, 0, stub);
    let argc = arity.wrapping_add(BuiltinArguments::kNumExtraArgsWithReceiver);
    let argc_node = JSGraph::ConstantNoHole(jsgraph, argc as f64);
    const { assert!(BuiltinArguments::kNewTargetIndex == 0) };
    const { assert!(BuiltinArguments::kTargetIndex == 1) };
    Node::InsertInput(node, zone, 1, new_target);
    Node::InsertInput(node, zone, 2, target);
    Node::InsertInput(node, zone, 3, argc_node);
    // No padding required.
    const { assert!(BuiltinArguments::kNumExtraArgs == 3) };
    let mut cursor = arity.wrapping_add(ReduceBuiltin_kStub).wrapping_add(BuiltinArguments::kNumExtraArgsWithReceiver);
    let entry = Builtins::CppEntryOf(builtin);
    let entry_ref = ExternalReference::Create_usize(entry, ExternalReference::BUILTIN_CALL);
    let entry_node = MachineGraph::ExternalConstant_ExternalReference(jsgraph as *mut MachineGraph, entry_ref);
    Node::InsertInput(node, zone, cursor, entry_node);
    cursor = cursor.wrapping_add(1);
    Node::InsertInput(node, zone, cursor, argc_node);
    cursor = cursor.wrapping_add(1);
    let debug_name = Builtins::name(builtin);
    let properties = Operator::properties(Node::op(node));
    let call_descriptor = Linkage::GetCPPBuiltinCallDescriptor(zone, argc, debug_name, properties, flags);
    NodeProperties::ChangeOp(
        node,
        CommonOperatorBuilder::Call(MachineGraph::common(jsgraph as *const MachineGraph), call_descriptor),
    );
}

pub const ReduceBuiltin_kStub: i32 = 1;

impl JSTypedLowering {
    pub unsafe fn ReduceJSConstructForwardVarargs(this: *mut Self, node: *mut Node) -> Reduction {
        let p = *ConstructForwardVarargsParametersOf(Node::op(node));
        let arity = p.arity().wrapping_sub(2) as i32;
        let start_index = p.start_index() as i32;
        let target = NodeProperties::GetValueInput(node, 0);
        let target_type = NodeProperties::GetType(target);
        // Check if {target} is a JSFunction.
        if target_type.IsHeapConstant()
            && ObjectRef::IsJSFunction(&HeapConstantType::Ref(Type::AsHeapConstant(&raw const target_type)).base)
        {
            // Only optimize [[Construct]] here if {function} is a Constructor.
            let function =
                ObjectRef::AsJSFunction(&HeapConstantType::Ref(Type::AsHeapConstant(&raw const target_type)).base);
            if !MapRef::is_constructor(&HeapObjectRef::map(&raw const function.base.base.base, Self::broker(this))) {
                return Reducer::NoChange();
            }
            // Patch {node} to an indirect call via ConstructFunctionForwardVarargs.
            let callable = CodeFactory::ConstructFunctionForwardVarargs(Self::isolate(this));
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                0,
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                ),
            );
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                3,
                JSGraph::ConstantNoHole(Self::jsgraph(this), JSParameterCount(arity) as f64),
            );
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                4,
                JSGraph::ConstantNoHole(Self::jsgraph(this), start_index as f64),
            );
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                5,
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                node,
                CommonOperatorBuilder::Call(
                    Self::common(this),
                    Linkage::GetStubCallDescriptor(
                        TFGraph::zone(Self::graph(this)),
                        &callable.descriptor(),
                        arity.wrapping_add(1),
                        <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
                        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                        stub_call_mode::kCallCodeObject,
                    ),
                ),
            );
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSConstruct(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(node);
        let p = JSConstructNodeBase::<1004>::Parameters(&raw const n);
        let arity = ConstructParameters::arity_without_implicit_args(p);
        let target = JSConstructNodeBase::<1004>::target(&raw const n).to_Node_ptr();
        let target_type = NodeProperties::GetType(target);
        // Check if {target} is a known JSFunction.
        if target_type.IsHeapConstant()
            && ObjectRef::IsJSFunction(&HeapConstantType::Ref(Type::AsHeapConstant(&raw const target_type)).base)
        {
            let function =
                ObjectRef::AsJSFunction(&HeapConstantType::Ref(Type::AsHeapConstant(&raw const target_type)).base);
            // Only optimize [[Construct]] here if {function} is a Constructor.
            if !MapRef::is_constructor(&HeapObjectRef::map(&raw const function.base.base.base, Self::broker(this))) {
                return Reducer::NoChange();
            }
            // Patch {node} to an indirect call via the {function}s construct stub.
            let callable = Builtins::CallableFor(
                Self::isolate(this),
                if SharedFunctionInfoRef::construct_as_builtin(&JSFunctionRef::shared(
                    &raw const function,
                    Self::broker(this),
                )) {
                    builtin::JSBuiltinsConstructStub
                } else {
                    builtin::JSConstructStubGeneric
                },
            );
            Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                0,
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                ),
            );
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                3,
                JSGraph::ConstantNoHole(Self::jsgraph(this), JSParameterCount(arity) as f64),
            );
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                4,
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                node,
                CommonOperatorBuilder::Call(
                    Self::common(this),
                    Linkage::GetStubCallDescriptor(
                        TFGraph::zone(Self::graph(this)),
                        &callable.descriptor(),
                        1i32.wrapping_add(arity),
                        <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
                        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                        stub_call_mode::kCallCodeObject,
                    ),
                ),
            );
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSCallForwardVarargs(this: *mut Self, node: *mut Node) -> Reduction {
        let p = *CallForwardVarargsParametersOf(Node::op(node));
        let arity = p.arity().wrapping_sub(2) as i32;
        let start_index = p.start_index() as i32;
        let target = NodeProperties::GetValueInput(node, 0);
        let target_type = NodeProperties::GetType(target);
        // Check if {target} is a directly callable JSFunction.
        if Type::Is(&raw const target_type, Type::CallableFunction()) {
            // Compute flags for the call.
            let flags = <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState);
            // Patch {node} to an indirect call via CallFunctionForwardVarargs.
            let callable = CodeFactory::CallFunctionForwardVarargs(Self::isolate(this));
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                0,
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                ),
            );
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                2,
                JSGraph::ConstantNoHole(Self::jsgraph(this), JSParameterCount(arity) as f64),
            );
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                3,
                JSGraph::ConstantNoHole(Self::jsgraph(this), start_index as f64),
            );
            NodeProperties::ChangeOp(
                node,
                CommonOperatorBuilder::Call(
                    Self::common(this),
                    Linkage::GetStubCallDescriptor(
                        TFGraph::zone(Self::graph(this)),
                        &callable.descriptor(),
                        arity.wrapping_add(1),
                        flags,
                        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                        stub_call_mode::kCallCodeObject,
                    ),
                ),
            );
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSCall(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let arity = CallParameters::arity_without_implicit_args(p);
        let mut convert_mode = CallParameters::convert_mode(p);
        let target = JSCallNodeBase::<997>::target(&raw const n).to_Node_ptr();
        let target_type = NodeProperties::GetType(target);
        let mut receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let receiver_type = NodeProperties::GetType(receiver);
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // Try to infer receiver {convert_mode} from {receiver} type.
        if Type::Is(&raw const receiver_type, Type::NullOrUndefined()) {
            convert_mode = convert_receiver_mode::kNullOrUndefined;
        } else if !Type::Maybe(&raw const receiver_type, Type::NullOrUndefined()) {
            convert_mode = convert_receiver_mode::kNotNullOrUndefined;
        }
        // Check if we know the SharedFunctionInfo of {target}.
        let mut function = OptionalRef::<JSFunctionRef>::new();
        let mut shared = OptionalRef::<SharedFunctionInfoRef>::new();
        if target_type.IsHeapConstant()
            && ObjectRef::IsJSFunction(&HeapConstantType::Ref(Type::AsHeapConstant(&raw const target_type)).base)
        {
            function = OptionalRef::<JSFunctionRef>::new_JSFunctionRef(ObjectRef::AsJSFunction(
                &HeapConstantType::Ref(Type::AsHeapConstant(&raw const target_type)).base,
            ));
            shared = OptionalRef::<SharedFunctionInfoRef>::new_SharedFunctionInfoRef(JSFunctionRef::shared(
                OptionalRef_ArrowOperatorHelper::<JSFunctionRef>::op_arrow(
                    &mut function.compiler_op_arrow_const_4d239(),
                ),
                Self::broker(this),
            ));
        } else if Node::opcode(target) == IrOpcode::kJSCreateClosure {
            shared = OptionalRef::<SharedFunctionInfoRef>::new_SharedFunctionInfoRef(
                JSCreateClosureNode::new(target).shared_info(),
            );
        } else if Node::opcode(target) == IrOpcode::kCheckClosure {
            let cell = MakeRef_FeedbackCell(Self::broker(this), FeedbackCellOf(Node::op(target)));
            shared = FeedbackCellRef::shared_function_info(&raw const cell, Self::broker(this));
        }
        if shared.has_value() {
            // Do not inline the call if we need to check whether to break at entry.
            // If this state changes during background compilation, the compilation
            // job will be aborted from the main thread (see
            // Debug::PrepareFunctionForDebugExecution()).
            if SharedFunctionInfoRef::HasBreakInfo(
                OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                    &mut shared.compiler_op_arrow_const_f554e(),
                ),
                Self::broker(this),
            ) {
                return Reducer::NoChange();
            }
            // Class constructors are callable, but [[Call]] will raise an exception.
            // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
            // We need to check here in addition to JSCallReducer for Realms.
            // TODO(pthier): Consolidate all the class constructor checks.
            if IsClassConstructor(SharedFunctionInfoRef::kind(
                OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                    &mut shared.compiler_op_arrow_const_f554e(),
                ),
            )) {
                return Reducer::NoChange();
            }
            // Check if we need to convert the {receiver}, but bailout if it would
            // require data from a foreign native context.
            if is_sloppy(SharedFunctionInfoRef::language_mode(
                OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                    &mut shared.compiler_op_arrow_const_f554e(),
                ),
            )) && !SharedFunctionInfoRef::native(OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                &mut shared.compiler_op_arrow_const_f554e(),
            )) && !Type::Is(&raw const receiver_type, Type::Receiver())
            {
                if !function.has_value()
                    || !ObjectRef::equals(
                        &JSFunctionRef::native_context(
                            OptionalRef_ArrowOperatorHelper::<JSFunctionRef>::op_arrow(
                                &mut function.compiler_op_arrow_const_4d239(),
                            ),
                            Self::broker(this),
                        )
                        .base
                        .base
                        .base,
                        JSHeapBroker::target_native_context(Self::broker(this)).base.base.base,
                    )
                {
                    return Reducer::NoChange();
                }
                let native_context = JSFunctionRef::native_context(
                    OptionalRef_ArrowOperatorHelper::<JSFunctionRef>::op_arrow(
                        &mut function.compiler_op_arrow_const_4d239(),
                    ),
                    Self::broker(this),
                );
                let global_proxy = JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    NativeContextRef::global_proxy_object(&raw const native_context, Self::broker(this))
                        .base
                        .base
                        .base
                        .base,
                    Self::broker(this),
                );
                receiver = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_8bc6(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ConvertReceiver(Self::simplified(this), convert_mode),
                        receiver,
                        JSGraph::ConstantNoHole_ObjectRef(
                            Self::jsgraph(this),
                            native_context.base.base.base,
                            Self::broker(this),
                        ),
                        global_proxy,
                        effect,
                        control,
                    ),
                );
                NodeProperties::ReplaceValueInput(node, receiver, 1);
            }
            // Load the context from the {target}.
            if function.to_bool() {
                NodeProperties::ReplaceContextInput(
                    node,
                    JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        JSFunctionRef::context(
                            OptionalRef_ArrowOperatorHelper::<JSFunctionRef>::op_arrow(
                                &mut function.compiler_op_arrow_const_4d239(),
                            ),
                            Self::broker(this),
                        )
                        .base
                        .base,
                        Self::broker(this),
                    ),
                );
            } else {
                let context = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(
                            Self::simplified(this),
                            &AccessBuilder::ForJSFunctionContext(),
                        ),
                        target,
                        effect,
                        control,
                    ),
                );
                NodeProperties::ReplaceContextInput(node, context);
            }
            // Update the effect dependency for the {node}.
            NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
            // Compute flags for the call.
            let flags = <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState);
            let new_target = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            // TODO(412398354): use the dispatch handle here to avoid a runtime check.
            let expected_formal_parameter_count =
                SharedFunctionInfoRef::internal_formal_parameter_count_with_receiver_deprecated(
                    OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                        &mut shared.compiler_op_arrow_const_f554e(),
                    ),
                );
            if expected_formal_parameter_count > JSParameterCount(arity) {
                // Formal parameter count without receiver.
                let formal_count = expected_formal_parameter_count.wrapping_sub(kJSArgcReceiverSlots);
                Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
                // Underapplication. Massage the arguments to match the expected number of
                // arguments.
                for _ in arity..formal_count {
                    Node::InsertInput(
                        node,
                        TFGraph::zone(Self::graph(this)),
                        arity.wrapping_add(2),
                        JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
                    );
                }
                // Patch {node} to a direct call.
                Node::InsertInput(node, TFGraph::zone(Self::graph(this)), formal_count.wrapping_add(2), new_target);
                Node::InsertInput(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    formal_count.wrapping_add(3),
                    JSGraph::ConstantNoHole(Self::jsgraph(this), JSParameterCount(arity) as f64),
                );
                Node::InsertInput(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    formal_count.wrapping_add(4),
                    JSGraph::ConstantNoHole(
                        Self::jsgraph(this),
                        *StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(kPlaceholderDispatchHandle_.p())
                            as f64,
                    ),
                );
                NodeProperties::ChangeOp(
                    node,
                    CommonOperatorBuilder::Call(
                        Self::common(this),
                        Linkage::GetJSCallDescriptor_u16(
                            TFGraph::zone(Self::graph(this)),
                            false,
                            JSParameterCount(formal_count),
                            expected_formal_parameter_count as u16,
                            flags,
                            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                        ),
                    ),
                );
            } else if SharedFunctionInfoRef::HasBuiltinId(
                OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                    &mut shared.compiler_op_arrow_const_f554e(),
                ),
            ) && Builtins::IsCpp(SharedFunctionInfoRef::builtin_id(OptionalRef_ArrowOperatorHelper::<
                SharedFunctionInfoRef,
            >::op_arrow(
                &mut shared.compiler_op_arrow_const_f554e(),
            ))) {
                // Patch {node} to a direct CEntry call.
                ReduceBuiltin(
                    Self::jsgraph(this),
                    node,
                    SharedFunctionInfoRef::builtin_id(
                        OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                            &mut shared.compiler_op_arrow_const_f554e(),
                        ),
                    ),
                    arity,
                    flags,
                );
            } else if SharedFunctionInfoRef::HasBuiltinId(
                OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                    &mut shared.compiler_op_arrow_const_f554e(),
                ),
            ) {
                let builtin = SharedFunctionInfoRef::builtin_id(
                    OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                        &mut shared.compiler_op_arrow_const_f554e(),
                    ),
                );
                // This SBXCHECK is a defense-in-depth measure to ensure that we always
                // generate valid calls here (with matching signatures).
                let _cmp = CmpGEImpl_i32_i32(JSParameterCount(arity), Builtins::GetFormalParameterCount(builtin));
                rt::check!(_cmp, V8_Fatal, c"JSParameterCount(arity) >= Builtins::GetFormalParameterCount(builtin)");
                // Patch {node} to a direct code object call.
                let callable = Builtins::CallableFor(Self::isolate(this), builtin);
                let descriptor = callable.descriptor();
                let call_descriptor = Linkage::GetStubCallDescriptor(
                    TFGraph::zone(Self::graph(this)),
                    &raw const descriptor,
                    1i32.wrapping_add(arity),
                    flags,
                    <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                    stub_call_mode::kCallCodeObject,
                );
                let stub_code = JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                );
                Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
                Node::InsertInput(node, TFGraph::zone(Self::graph(this)), 0, stub_code); // Code object.
                Node::InsertInput(node, TFGraph::zone(Self::graph(this)), 2, new_target);
                Node::InsertInput(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    3,
                    JSGraph::ConstantNoHole(Self::jsgraph(this), JSParameterCount(arity) as f64),
                );
                Node::InsertInput(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    4,
                    JSGraph::ConstantNoHole(
                        Self::jsgraph(this),
                        *StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(kPlaceholderDispatchHandle_.p())
                            as f64,
                    ),
                );
                NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
            } else {
                // Patch {node} to a direct call.
                Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
                Node::InsertInput(node, TFGraph::zone(Self::graph(this)), arity.wrapping_add(2), new_target);
                Node::InsertInput(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    arity.wrapping_add(3),
                    JSGraph::ConstantNoHole(Self::jsgraph(this), JSParameterCount(arity) as f64),
                );
                Node::InsertInput(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    arity.wrapping_add(4),
                    JSGraph::ConstantNoHole(
                        Self::jsgraph(this),
                        *StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(kPlaceholderDispatchHandle_.p())
                            as f64,
                    ),
                );
                NodeProperties::ChangeOp(
                    node,
                    CommonOperatorBuilder::Call(
                        Self::common(this),
                        Linkage::GetJSCallDescriptor_u16(
                            TFGraph::zone(Self::graph(this)),
                            false,
                            JSParameterCount(arity),
                            expected_formal_parameter_count as u16,
                            flags,
                            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                        ),
                    ),
                );
            }
            return Reducer::Changed(node);
        }
        // Check if {target} is a directly callable JSFunction.
        if Type::Is(&raw const target_type, Type::CallableFunction()) {
            // The node will change operators, remove the feedback vector.
            Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
            // Compute flags for the call.
            let flags = <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState);
            // Patch {node} to an indirect call via the CallFunction builtin.
            let callable = CodeFactory::CallFunction(Self::isolate(this), convert_mode);
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                0,
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                ),
            );
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                2,
                JSGraph::ConstantNoHole(Self::jsgraph(this), JSParameterCount(arity) as f64),
            );
            NodeProperties::ChangeOp(
                node,
                CommonOperatorBuilder::Call(
                    Self::common(this),
                    Linkage::GetStubCallDescriptor(
                        TFGraph::zone(Self::graph(this)),
                        &callable.descriptor(),
                        1i32.wrapping_add(arity),
                        flags,
                        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                        stub_call_mode::kCallCodeObject,
                    ),
                ),
            );
            return Reducer::Changed(node);
        }
        // Maybe we did at least learn something about the {receiver}.
        if CallParameters::convert_mode(p) != convert_mode {
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::Call(
                    Self::javascript(this),
                    CallParameters::arity(p),
                    CallParameters::frequency(p),
                    CallParameters::feedback(p),
                    convert_mode,
                    CallParameters::speculation_mode(p),
                    CallParameters::feedback_relation(p),
                ),
            );
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSForInNext(this: *mut Self, node: *mut Node) -> Reduction {
        rt::check!(!(*v8_flags.p()).forin_enumerator_holder.to_bool(), V8_Fatal, c"!v8_flags.forin_enumerator_holder");
        let n = JSForInNextNode::new(node);
        let receiver = n.receiver().to_Node_ptr();
        let cache_array = n.cache_array().to_Node_ptr();
        let cache_type = n.cache_type().to_Node_ptr();
        let index = n.index().to_Node_ptr();
        let context = n.base.context().to_Node_ptr();
        let frame_state = n.base.frame_state();
        let mut effect = n.base.effect();
        let mut control = n.base.control();
        // Load the map of the {receiver}.
        let receiver_map = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForMap(
                        kMapWriteBarrier,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    ),
                ),
                receiver,
                effect,
                control,
            ),
        );
        match ForInParameters::mode(n.Parameters()) {
            for_in_mode::kUseEnumCacheKeys | for_in_mode::kUseEnumCacheKeysAndIndices => {
                // Ensure that the expected map still matches that of the {receiver}.
                let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                    receiver_map,
                    cache_type,
                );
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckIf(
                            Self::simplified(this),
                            deoptimize_reason::kWrongMap,
                            &FeedbackSource::new(),
                        ),
                        check,
                        effect,
                        control,
                    ),
                );
                // Since the change to LoadElement() below is effectful, we connect
                // node to all effect uses.
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    node,
                    node,
                    control.base.to_Node_ptr(),
                );
                // Morph the {node} into a LoadElement.
                Node::ReplaceInput(node, 0, cache_array);
                Node::ReplaceInput(node, 1, index);
                Node::ReplaceInput(node, 2, effect.base.to_Node_ptr());
                Node::ReplaceInput(node, 3, control.base.to_Node_ptr());
                Node::TrimInputCount(node, 4);
                let access = AccessBuilder::ForJSForInCacheArrayElement(ForInParameters::mode(n.Parameters()));
                NodeProperties::ChangeOp(
                    node,
                    SimplifiedOperatorBuilder::LoadElement(Self::simplified(this), &raw const access),
                );
                NodeProperties::SetType(node, access.type_);
            }
            for_in_mode::kGeneric => {
                // Load the next {key} from the {cache_array}.
                let key = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadElement(
                            Self::simplified(this),
                            &AccessBuilder::ForJSForInCacheArrayElement(ForInParameters::mode(n.Parameters())),
                        ),
                        cache_array,
                        index,
                        effect,
                        control,
                    ),
                );
                // Check if the expected map still matches that of the {receiver}.
                let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                    receiver_map,
                    cache_type,
                );
                let branch = TFGraph::NewNode_Node_ptr_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Branch(
                        Self::common(this),
                        branch_hint::kTrue,
                        branch_semantics::kUnspecified,
                    ),
                    check,
                    control,
                );
                let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfTrue(Self::common(this)),
                    branch,
                );
                // Don't need filtering since expected map still matches that of the
                // {receiver}.
                let etrue = effect.base.to_Node_ptr();
                let vtrue = key;
                let mut if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfFalse(Self::common(this)),
                    branch,
                );
                // Filter the {key} to check if it's still a valid property of the
                // {receiver} (does the ToName conversion implicitly).
                let callable = Builtins::CallableFor(Self::isolate(this), builtin::ForInFilter);
                let call_descriptor = Linkage::GetStubCallDescriptor(
                    TFGraph::zone(Self::graph(this)),
                    &callable.descriptor(),
                    callable.descriptor().GetStackParameterCount(),
                    <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
                    <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                    stub_call_mode::kCallCodeObject,
                );
                if_false = TFGraph::NewNode_Node_ptr_ca20(
                    Self::graph(this),
                    CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
                    JSGraph::HeapConstantNoHole(
                        Self::jsgraph(this),
                        Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                    ),
                    key,
                    receiver,
                    context,
                    frame_state,
                    effect,
                    if_false,
                );
                let efalse = if_false;
                let vfalse = efalse;
                NodeProperties::SetType(
                    vfalse,
                    Type::Union(Type::String_(), Type::Undefined(), TFGraph::zone(Self::graph(this))),
                );
                // Update potential {IfException} uses of {node} to point to the above
                // ForInFilter stub call node instead.
                let mut if_exception: *mut Node = std::ptr::null_mut::<Node>();
                if NodeProperties::IsExceptionalCall(node, &raw mut if_exception) {
                    if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfSuccess(Self::common(this)),
                        vfalse,
                    );
                    NodeProperties::ReplaceControlInput(if_exception, vfalse, 0);
                    NodeProperties::ReplaceEffectInput(if_exception, efalse, 0);
                    AdvancedReducer::Revisit(this as *mut AdvancedReducer, if_exception);
                }
                Control::op_assign(
                    &raw mut control,
                    TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Merge(Self::common(this), 2),
                        if_true,
                        if_false,
                    ),
                );
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    ),
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    node,
                    effect.base.to_Node_ptr(),
                    control.base.to_Node_ptr(),
                );
                // Morph the {node} into a Phi.
                Node::ReplaceInput(node, 0, vtrue);
                Node::ReplaceInput(node, 1, vfalse);
                Node::ReplaceInput(node, 2, control.base.to_Node_ptr());
                Node::TrimInputCount(node, 3);
                NodeProperties::ChangeOp(
                    node,
                    CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                );
            }
            _ => {}
        }
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSForInPrepare(this: *mut Self, node: *mut Node) -> Reduction {
        rt::check!(!(*v8_flags.p()).forin_enumerator_holder.to_bool(), V8_Fatal, c"!v8_flags.forin_enumerator_holder");
        let n = JSForInPrepareNode::new(node);
        let enumerator = n.enumerator().to_Node_ptr();
        let mut effect = n.base.effect();
        let mut control = n.base.control();
        let cache_type = enumerator;
        let mut cache_array: *mut Node = std::ptr::null_mut::<Node>();
        let mut cache_length: *mut Node = std::ptr::null_mut::<Node>();
        match ForInParameters::mode(n.Parameters()) {
            for_in_mode::kUseEnumCacheKeys | for_in_mode::kUseEnumCacheKeysAndIndices => {
                // Check that the {enumerator} is a Map.
                // The direct IsMap check requires reading of an instance type, so we
                // compare its map against fixed_array_map instead (by definition,
                // the {enumerator} is either the receiver's Map or a FixedArray).
                let check_for_fixed_array = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CompareMaps(
                            Self::simplified(this),
                            ZoneCompactSet::<MapRef>::new_MapRef(JSHeapBroker::fixed_array_map(Self::broker(this))),
                        ),
                        enumerator,
                        effect,
                        control,
                    ),
                );
                let check_for_not_fixed_array = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
                    check_for_fixed_array,
                );
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckIf(
                            Self::simplified(this),
                            deoptimize_reason::kWrongMap,
                            &FeedbackSource::new(),
                        ),
                        check_for_not_fixed_array,
                        effect,
                        control,
                    ),
                );
                // Load the enum cache from the {enumerator} map.
                let descriptor_array = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(
                            Self::simplified(this),
                            &AccessBuilder::ForMapDescriptors(),
                        ),
                        enumerator,
                        effect,
                        control,
                    ),
                );
                let enum_cache = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(
                            Self::simplified(this),
                            &AccessBuilder::ForDescriptorArrayEnumCache(),
                        ),
                        descriptor_array,
                        effect,
                        control,
                    ),
                );
                cache_array = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(
                            Self::simplified(this),
                            &AccessBuilder::ForEnumCacheKeys(),
                        ),
                        enum_cache,
                        effect,
                        control,
                    ),
                );
                // Load the enum length of the {enumerator} map.
                let bit_field3 = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForMapBitField3()),
                        enumerator,
                        effect,
                        control,
                    ),
                );
                cache_length = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                    bit_field3,
                    JSGraph::ConstantNoHole(Self::jsgraph(this), BitField_i32_0_10::base_kMask_8d526 as f64),
                );
            }
            for_in_mode::kGeneric => {
                // Check if the {enumerator} is a Map or a FixedArray.
                // The direct IsMap check requires reading of an instance type, so we
                // compare against fixed array map instead (by definition,
                // the {enumerator} is either the receiver's Map or a FixedArray).
                let check = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CompareMaps(
                            Self::simplified(this),
                            ZoneCompactSet::<MapRef>::new_MapRef(JSHeapBroker::fixed_array_map(Self::broker(this))),
                        ),
                        enumerator,
                        effect,
                        control,
                    ),
                );
                let branch = TFGraph::NewNode_Node_ptr_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Branch(
                        Self::common(this),
                        branch_hint::kFalse,
                        branch_semantics::kUnspecified,
                    ),
                    check,
                    control,
                );
                let if_map = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfFalse(Self::common(this)),
                    branch,
                );
                let mut etrue = effect.base.to_Node_ptr();
                // Load the enum cache from the {enumerator} map.
                etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForMapDescriptors()),
                    enumerator,
                    etrue,
                    if_map,
                );
                let descriptor_array = etrue;
                etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForDescriptorArrayEnumCache(),
                    ),
                    descriptor_array,
                    etrue,
                    if_map,
                );
                let enum_cache = etrue;
                etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForEnumCacheKeys()),
                    enum_cache,
                    etrue,
                    if_map,
                );
                let cache_array_true = etrue;
                // Load the enum length of the {enumerator} map.
                etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForMapBitField3()),
                    enumerator,
                    etrue,
                    if_map,
                );
                let bit_field3 = etrue;
                let cache_length_true = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                    bit_field3,
                    JSGraph::ConstantNoHole(Self::jsgraph(this), BitField_i32_0_10::base_kMask_8d526 as f64),
                );
                let if_fixed_array = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfTrue(Self::common(this)),
                    branch,
                );
                let mut efalse = effect.base.to_Node_ptr();
                // The {enumerator} is the FixedArray with the keys to iterate.
                let cache_array_false = enumerator;
                efalse = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForFixedArrayLengthLegacy(),
                    ),
                    cache_array_false,
                    efalse,
                    if_fixed_array,
                );
                let cache_length_false = efalse;
                // Rewrite the uses of the {node}.
                Control::op_assign(
                    &raw mut control,
                    TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Merge(Self::common(this), 2),
                        if_map,
                        if_fixed_array,
                    ),
                );
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    ),
                );
                cache_array = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                    cache_array_true,
                    cache_array_false,
                    control,
                );
                cache_length = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                    cache_length_true,
                    cache_length_false,
                    control,
                );
            }
            _ => {}
        }
        // Update the uses of {node}.
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let mut edge = begin_1.op_deref();
            let user = edge.from();
            if NodeProperties::IsEffectEdge(edge) {
                Edge::UpdateTo(&raw mut edge, effect.base.to_Node_ptr());
                AdvancedReducer::Revisit(this as *mut AdvancedReducer, user);
            } else if NodeProperties::IsControlEdge(edge) {
                Edge::UpdateTo(&raw mut edge, control.base.to_Node_ptr());
                AdvancedReducer::Revisit(this as *mut AdvancedReducer, user);
            } else {
                match ProjectionIndexOf(Node::op(user)) {
                    0 => {
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, user, cache_type);
                    }
                    1 => {
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, user, cache_array);
                    }
                    2 => {
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, user, cache_length);
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        Node::Kill(node);
        AdvancedReducer::Replace(effect.base.to_Node_ptr())
    }

    pub unsafe fn ReduceJSLoadMessage(this: *mut Self, node: *mut Node) -> Reduction {
        let ref_ = ExternalReference::Create_IsolateFieldId(isolate_field_id::kPendingMessage);
        Node::ReplaceInput(
            node,
            0,
            MachineGraph::ExternalConstant_ExternalReference(Self::jsgraph(this) as *mut MachineGraph, ref_),
        );
        NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::LoadMessage(Self::simplified(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSStoreMessage(this: *mut Self, node: *mut Node) -> Reduction {
        let ref_ = ExternalReference::Create_IsolateFieldId(isolate_field_id::kPendingMessage);
        let value = NodeProperties::GetValueInput(node, 0);
        Node::ReplaceInput(
            node,
            0,
            MachineGraph::ExternalConstant_ExternalReference(Self::jsgraph(this) as *mut MachineGraph, ref_),
        );
        Node::ReplaceInput(node, 1, value);
        NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::StoreMessage(Self::simplified(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSGeneratorStore(this: *mut Self, node: *mut Node) -> Reduction {
        let generator = NodeProperties::GetValueInput(node, 0);
        let continuation = NodeProperties::GetValueInput(node, 1);
        let offset = NodeProperties::GetValueInput(node, 2);
        let context = NodeProperties::GetContextInput(node);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let value_count = GeneratorStoreValueCountOf(Node::op(node));
        let array_field = AccessBuilder::ForJSGeneratorObjectParametersAndRegisters();
        let context_field = AccessBuilder::ForJSGeneratorObjectContext();
        let continuation_field = AccessBuilder::ForJSGeneratorObjectContinuation();
        let input_or_debug_pos_field = AccessBuilder::ForJSGeneratorObjectInputOrDebugPos();
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &raw const array_field),
            generator,
            effect,
            control,
        );
        let array = effect;
        for i in 0..value_count {
            let value = NodeProperties::GetValueInput(node, 3i32.wrapping_add(i));
            if value != JSGraph::OptimizedOutConstant(Self::jsgraph(this)).to_Node_ptr() {
                effect = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::StoreField(
                        Self::simplified(this),
                        &AccessBuilder::ForFixedArraySlot(i as usize, kFullWriteBarrier),
                        true,
                    ),
                    array,
                    value,
                    effect,
                    control,
                );
            }
        }
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(Self::simplified(this), &raw const context_field, true),
            generator,
            context,
            effect,
            control,
        );
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(Self::simplified(this), &raw const continuation_field, true),
            generator,
            continuation,
            effect,
            control,
        );
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(Self::simplified(this), &raw const input_or_debug_pos_field, true),
            generator,
            offset,
            effect,
            control,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, effect, effect, control);
        Reducer::Changed(effect)
    }

    pub unsafe fn ReduceJSGeneratorRestoreContinuation(this: *mut Self, node: *mut Node) -> Reduction {
        let generator = NodeProperties::GetValueInput(node, 0);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let continuation_field = AccessBuilder::ForJSGeneratorObjectContinuation();
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &raw const continuation_field),
            generator,
            effect,
            control,
        );
        let continuation = effect;
        let executing = JSGraph::ConstantNoHole(Self::jsgraph(this), JSGeneratorObject::kGeneratorExecuting as f64);
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(Self::simplified(this), &raw const continuation_field, true),
            generator,
            executing,
            effect,
            control,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, continuation, effect, control);
        Reducer::Changed(continuation)
    }

    pub unsafe fn ReduceJSGeneratorRestoreContextNoCell(this: *mut Self, node: *mut Node) -> Reduction {
        let new_op =
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSGeneratorObjectContext());
        // Mutate the node in-place.
        Node::RemoveInput(node, NodeProperties::FirstContextIndex(node));
        NodeProperties::ChangeOp(node, new_op);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSGeneratorRestoreRegister(this: *mut Self, node: *mut Node) -> Reduction {
        let generator = NodeProperties::GetValueInput(node, 0);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let index = RestoreRegisterIndexOf(Node::op(node));
        let array_field = AccessBuilder::ForJSGeneratorObjectParametersAndRegisters();
        let element_field = AccessBuilder::ForFixedArraySlot(index as usize, kFullWriteBarrier);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &raw const array_field),
            generator,
            effect,
            control,
        );
        let array = effect;
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &raw const element_field),
            array,
            effect,
            control,
        );
        let element = effect;
        let stale = JSGraph::StaleRegisterConstant(Self::jsgraph(this)).to_Node_ptr();
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(Self::simplified(this), &raw const element_field, true),
            array,
            stale,
            effect,
            control,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, element, effect, control);
        Reducer::Changed(element)
    }

    pub unsafe fn ReduceJSGeneratorRestoreInputOrDebugPos(this: *mut Self, node: *mut Node) -> Reduction {
        let input_or_debug_pos_field = AccessBuilder::ForJSGeneratorObjectInputOrDebugPos();
        let new_op = SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &raw const input_or_debug_pos_field);
        // Mutate the node in-place.
        Node::RemoveInput(node, NodeProperties::FirstContextIndex(node));
        NodeProperties::ChangeOp(node, new_op);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceObjectIsArray(this: *mut Self, node: *mut Node) -> Reduction {
        let mut value = NodeProperties::GetValueInput(node, 0);
        let value_type = NodeProperties::GetType(value);
        let context = NodeProperties::GetContextInput(node);
        let frame_state = NodeProperties::GetFrameStateInput(node);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let mut control = NodeProperties::GetControlInput(node, 0);
        // Constant-fold based on {value} type.
        if Type::Is(&raw const value_type, Type::Array()) {
            value = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        } else if !Type::Maybe(&raw const value_type, Type::ArrayOrProxy()) {
            value = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        let mut count: i32 = 0;
        rt::local!(values, [*mut Node; 5]);
        rt::local!(effects, [*mut Node; 5]);
        let mut controls = rt::room!([*mut Node; 4]);
        // Check if the {value} is a Smi.
        let mut check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
            value,
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
            check,
            control,
        );
        // The {value} is a Smi.
        *(&raw mut controls as *mut *mut Node).offset(count as isize) =
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            );
        *(effects as *mut *mut Node).offset(count as isize) = effect;
        *(values as *mut *mut Node).offset(count as isize) = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        count = count.wrapping_add(1);
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        // Load the {value}s instance type.
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                Self::simplified(this),
                &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            ),
            value,
            effect,
            control,
        );
        let value_map = effect;
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForMapInstanceType()),
            value_map,
            effect,
            control,
        );
        let value_instance_type = effect;
        // Check if the {value} is a JSArray.
        check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            value_instance_type,
            JSGraph::ConstantNoHole(Self::jsgraph(this), instance_types::JS_ARRAY_TYPE as f64),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        // The {value} is a JSArray.
        *(&raw mut controls as *mut *mut Node).offset(count as isize) =
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            );
        *(effects as *mut *mut Node).offset(count as isize) = effect;
        *(values as *mut *mut Node).offset(count as isize) = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
        count = count.wrapping_add(1);
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        // Check if the {value} is a JSProxy.
        check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            value_instance_type,
            JSGraph::ConstantNoHole(Self::jsgraph(this), instance_types::JS_PROXY_TYPE as f64),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
            check,
            control,
        );
        // The {value} is neither a JSArray nor a JSProxy.
        *(&raw mut controls as *mut *mut Node).offset(count as isize) =
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                control,
            );
        *(effects as *mut *mut Node).offset(count as isize) = effect;
        *(values as *mut *mut Node).offset(count as isize) = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        count = count.wrapping_add(1);
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            control,
        );
        // Let the %ArrayIsArray runtime function deal with the JSProxy {value}.
        control = TFGraph::NewNode_Node_ptr_6ece(
            Self::graph(this),
            JSOperatorBuilder::CallRuntime(Self::javascript(this), Runtime::kArrayIsArray),
            value,
            context,
            frame_state,
            effect,
            control,
        );
        effect = control;
        value = effect;
        NodeProperties::SetType(value, Type::Boolean());
        // Update potential {IfException} uses of {node} to point to the above
        // %ArrayIsArray runtime call node instead.
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(node, &raw mut on_exception) {
            NodeProperties::ReplaceControlInput(on_exception, control, 0);
            NodeProperties::ReplaceEffectInput(on_exception, effect, 0);
            control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                control,
            );
            AdvancedReducer::Revisit(this as *mut AdvancedReducer, on_exception);
        }
        // The {value} is neither a JSArray nor a JSProxy.
        *(&raw mut controls as *mut *mut Node).offset(count as isize) = control;
        *(effects as *mut *mut Node).offset(count as isize) = effect;
        *(values as *mut *mut Node).offset(count as isize) = value;
        count = count.wrapping_add(1);
        control = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), count),
            count,
            &raw mut controls as *const *mut Node,
            false,
        );
        *(effects as *mut *mut Node).offset(count as isize) = control;
        *(values as *mut *mut Node).offset(count as isize) = control;
        effect = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), count),
            count.wrapping_add(1),
            effects as *const *mut Node,
            false,
        );
        value = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, count),
            count.wrapping_add(1),
            values as *const *mut Node,
            false,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceJSParseInt(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::GetValueInput(node, 0);
        let value_type = NodeProperties::GetType(value);
        let radix = NodeProperties::GetValueInput(node, 1);
        let radix_type = NodeProperties::GetType(radix);
        // We need kTenOrUndefined and kZeroOrUndefined because
        // the type representing {0,10} would become the range 1-10.
        if Type::Is(&raw const value_type, (*(*this).type_cache_).kSafeInteger)
            && (Type::Is(&raw const radix_type, (*(*this).type_cache_).kTenOrUndefined)
                || Type::Is(&raw const radix_type, (*(*this).type_cache_).kZeroOrUndefined))
        {
            // Number.parseInt(a:safe-integer) -> a
            // Number.parseInt(a:safe-integer,b:#0\/undefined) -> a
            // Number.parseInt(a:safe-integer,b:#10\/undefined) -> a
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSAsyncFunctionAwait(this: *mut Self, node: *mut Node) -> Reduction {
        let async_function_object = NodeProperties::GetValueInput(node, 0);
        let value = NodeProperties::GetValueInput(node, 1);
        let context = NodeProperties::GetContextInput(node);
        let frame_state = NodeProperties::GetFrameStateInput(node);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // Only optimize when the awaited value is known to be a receiver.
        let value_type = NodeProperties::GetType(value);
        if !Type::Is(&raw const value_type, Type::Receiver()) {
            return Reducer::NoChange();
        }
        // We need promise-related protectors to be intact.
        if !CompilationDependencies::DependOnPromiseHookProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        if !CompilationDependencies::DependOnPromiseSpeciesProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        if !CompilationDependencies::DependOnPromiseThenProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        let promise_map = JSFunctionRef::initial_map(
            &NativeContextRef::promise_function(
                &JSHeapBroker::target_native_context(Self::broker(this)),
                Self::broker(this),
            ),
            Self::broker(this),
        );
        // Load outer promise before branching — it's the same on both paths
        // and the field never changes after AsyncFunctionEnter.
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                Self::simplified(this),
                &AccessBuilder::ForJSAsyncFunctionObjectPromise(),
            ),
            async_function_object,
            effect,
            control,
        );
        let outer_promise = effect;
        // Branch: is value's map the initial promise map?
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                Self::simplified(this),
                &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            ),
            value,
            effect,
            control,
        );
        let value_map = effect;
        let map_effect = effect;
        let is_promise = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            value_map,
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), promise_map.base.base, Self::broker(this)),
        );
        let branch_map = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
            is_promise,
            control,
        );
        let if_promise = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch_map,
        );
        let if_not_promise = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch_map,
        );
        // Branch: is the promise fulfilled (flags == Smi(kFulfilled))?
        // This is a strict check — if has_handler or other bits are set, we fall
        // through to the slow path.  The builtin path uses a masked check.
        let flags = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                Self::simplified(this),
                &AccessBuilder::ForJSObjectOffset(offset_of!(JSPromise, flags_) as i32, kFullWriteBarrier),
            ),
            value,
            map_effect,
            if_promise,
        );
        let is_fulfilled = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            flags,
            JSGraph::SmiConstant(Self::jsgraph(this), Promise::kFulfilled as i32),
        );
        let branch_fulfilled = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
            is_fulfilled,
            if_promise,
        );
        let if_fulfilled = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch_fulfilled,
        );
        let if_not_fulfilled = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch_fulfilled,
        );
        // === Fast path: fulfilled promise with initial map ===
        let mut fast_effect = flags; // LoadField is both value and effect.
        let fast_control = if_fulfilled;
        // Extract the fulfilled value.
        fast_effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                Self::simplified(this),
                &AccessBuilder::ForJSObjectOffset(
                    offset_of!(JSPromise, reactions_or_result_) as i32,
                    kFullWriteBarrier,
                ),
            ),
            value,
            fast_effect,
            fast_control,
        );
        let fulfilled_value = fast_effect;
        // Mark as handled.
        fast_effect = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForJSObjectOffset(offset_of!(JSPromise, flags_) as i32, kFullWriteBarrier),
                true,
            ),
            value,
            JSGraph::SmiConstant(
                Self::jsgraph(this),
                (Promise::kFulfilled | BitField_bool_3_1::base_kMask_5ca20) as i32,
            ),
            fast_effect,
            fast_control,
        );
        // Note: resume_mode is NOT set here — the AsyncResumeTask handler in
        // RunSingleMicrotask sets it to kNext before calling
        // ResumeGeneratorTrampoline.

        // Allocate AsyncResumeTask and enqueue.

        fast_effect = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::GetContinuationPreservedEmbedderData(Self::simplified(this)),
            fast_effect,
        );
        let cped = fast_effect;
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), fast_effect, fast_control);
        AllocationBuilder::Allocate(
            &raw mut ab,
            size_of::<AsyncResumeTask>() as i32,
            allocation_type::kYoung,
            Type::Any(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut ab,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            JSHeapBroker::async_resume_task_map(Self::broker(this)).base.base,
        );
        AllocationBuilder::Store(
            &raw mut ab,
            &AccessBuilder::ForJSObjectOffset(
                ObjectTraits_Microtask::kContinuationPreservedEmbedderDataOffset,
                kFullWriteBarrier,
            ),
            cped,
        );
        AllocationBuilder::Store(
            &raw mut ab,
            &AccessBuilder::ForJSObjectOffset(ObjectTraits_AsyncResumeTask::kGeneratorOffset, kFullWriteBarrier),
            async_function_object,
        );
        AllocationBuilder::Store(
            &raw mut ab,
            &AccessBuilder::ForJSObjectOffset(ObjectTraits_AsyncResumeTask::kValueOffset, kFullWriteBarrier),
            fulfilled_value,
        );
        AllocationBuilder::Store(
            &raw mut ab,
            &AccessBuilder::ForJSObjectOffset(ObjectTraits_AsyncResumeTask::kKindOffset, kFullWriteBarrier),
            JSGraph::SmiConstant(Self::jsgraph(this), AsyncResumeTask::kAsyncFunctionAwait as i32),
        );
        let task = AllocationBuilder::Finish(&raw mut ab);
        fast_effect = task;
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::EnqueueMicrotask);
        let call_descriptor = Linkage::GetStubCallDescriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            callable.descriptor().GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let stub_code =
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code()));
        fast_effect = TFGraph::NewNode_Node_ptr_6ece(
            Self::graph(this),
            CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
            stub_code,
            task,
            context,
            fast_effect,
            fast_control,
        );
        // === Slow path: call the AsyncFunctionAwait builtin ===
        // The builtin can call user-defined .then getters, which may throw or trigger
        // lazy deoptimization. A frame state is required so the deoptimizer can
        // reconstruct the frame at this call site.
        let mut slow_control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            if_not_promise,
            if_not_fulfilled,
        );
        let mut slow_effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            map_effect,
            flags,
            slow_control,
        );
        let await_callable = Builtins::CallableFor(Self::isolate(this), builtin::AsyncFunctionAwait);
        let await_descriptor = Linkage::GetStubCallDescriptor(
            TFGraph::zone(Self::graph(this)),
            &await_callable.descriptor(),
            await_callable.descriptor().GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let await_code = JSGraph::HeapConstantNoHole(
            Self::jsgraph(this),
            Handle::<HeapObject>::new_T_172::<Code>(await_callable.code()),
        );
        let call = TFGraph::NewNode_Node_ptr_c434(
            Self::graph(this),
            CommonOperatorBuilder::Call(Self::common(this), await_descriptor),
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
        // The slow-path builtin can throw (e.g. via PromiseResolve's .constructor
        // getter). Rewire any IfException user of {node} to the slow-path call.
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(node, &raw mut on_exception) {
            NodeProperties::ReplaceControlInput(on_exception, call, 0);
            NodeProperties::ReplaceEffectInput(on_exception, call, 0);
            slow_control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                call,
            );
            AdvancedReducer::Revisit(this as *mut AdvancedReducer, on_exception);
        }
        // === Merge ===
        let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            fast_control,
            slow_control,
        );
        let effect_phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            fast_effect,
            slow_effect,
            merge,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, outer_promise, effect_phi, merge);
        AdvancedReducer::Replace(outer_promise)
    }

    pub unsafe fn ReduceJSFulfillPromise(this: *mut Self, node: *mut Node) -> Reduction {
        let promise = NodeProperties::GetValueInput(node, 0);
        let value = NodeProperties::GetValueInput(node, 1);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // We can only inline FulfillPromise when the promise is freshly allocated
        // with no reactions attached.  This covers the inlined async-function
        // pattern where a trivial async function (no awaits) is inlined:
        //
        //   JSCreatePromise → JSCreateAsyncFunctionObject(promise) →
        //   ... body (no suspend) ... → LoadField[Promise] →
        //   JSResolvePromise(promise, primitive) → JSFulfillPromise(promise, value)
        //
        // At TypedLowering time, the promise input is typically
        // LoadField[Promise](JSCreateAsyncFunctionObject(_, _, JSCreatePromise)).
        // Trace through the value chain to verify the promise is freshly allocated.
        // If JSCreateLowering has already run, JSCreatePromise will have been
        // lowered to Allocate+StoreField+FinishRegion.  The promise then arrives
        // here as LoadField[Promise](FinishRegion(async_fn_object)), where the
        // promise was stored by a StoreField[Promise] with a FinishRegion from
        // the lowered JSCreatePromise.  We handle both the lowered and unlowered
        // cases.
        let mut promise_origin = promise;
        // Look through LoadField[JSAsyncFunctionObjectPromise].
        if Node::opcode(promise_origin) == IrOpcode::kLoadField {
            let access = FieldAccessOf(Node::op(promise_origin));
            if (*access).offset as usize == offset_of!(JSAsyncFunctionObject, promise_) {
                let async_fn = NodeProperties::GetValueInput(promise_origin, 0);
                // The async function object is a FinishRegion wrapping its Allocate.
                // Find the StoreField[Promise] that stored the promise into it.
                if Node::opcode(async_fn) == IrOpcode::kFinishRegion {
                    // Walk the effect chain of stores on the async function object to
                    // find the StoreField for the promise field.
                    let mut effect_scan = NodeProperties::GetEffectInput(async_fn, 0);
                    while Node::opcode(effect_scan) == IrOpcode::kStoreField {
                        let store_access = FieldAccessOf(Node::op(effect_scan));
                        if (*store_access).offset as usize == offset_of!(JSAsyncFunctionObject, promise_) {
                            promise_origin = NodeProperties::GetValueInput(effect_scan, 1);
                            break;
                        }
                        effect_scan = NodeProperties::GetEffectInput(effect_scan, 0);
                    }
                }
            }
        }
        // After tracing, promise_origin should be a FinishRegion wrapping the
        // Allocate from the lowered JSCreatePromise, or JSCreatePromise itself
        // if it hasn't been lowered yet.
        let mut is_fresh_promise = false;
        if Node::opcode(promise_origin) == IrOpcode::kJSCreatePromise {
            is_fresh_promise = true;
        } else if Node::opcode(promise_origin) == IrOpcode::kFinishRegion {
            // Check that the FinishRegion wraps an Allocate (lowered JSCreatePromise).
            let alloc_ = NodeProperties::GetValueInput(promise_origin, 0);
            if Node::opcode(alloc_) == IrOpcode::kAllocate {
                is_fresh_promise = true;
            }
        }
        if !is_fresh_promise {
            return Reducer::NoChange();
        }
        // The promise was freshly created by JSCreatePromise in the same
        // compilation unit.  A fresh promise has reactions_or_result = Zero and
        // flags = 0 (pending, no handler).  Since it was created inside an
        // inlined async function that completes synchronously (the resolution
        // was typed as Primitive, which is why JSResolvePromise was already
        // reduced to JSFulfillPromise), no user code could have called
        // PerformPromiseThen on it.

        // Replace JSFulfillPromise with inline field stores:
        //   promise.reactions_or_result = value
        //   promise.flags = Smi(kFulfilled)
        //
        // We skip RunContextPromiseHookResolve (promise hooks cause deopt before
        // reaching here) and TriggerPromiseReactions (no reactions on fresh
        // promise).

        effect = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForJSObjectOffset(
                    offset_of!(JSPromise, reactions_or_result_) as i32,
                    kFullWriteBarrier,
                ),
                true,
            ),
            promise,
            value,
            effect,
            control,
        );
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForJSObjectOffset(offset_of!(JSPromise, flags_) as i32, kFullWriteBarrier),
                true,
            ),
            promise,
            JSGraph::SmiConstant(Self::jsgraph(this), Promise::kFulfilled as i32),
            effect,
            control,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            effect,
            control,
        );
        AdvancedReducer::Replace(JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr())
    }

    pub unsafe fn ReduceJSResolvePromise(this: *mut Self, node: *mut Node) -> Reduction {
        let resolution = NodeProperties::GetValueInput(node, 1);
        let resolution_type = NodeProperties::GetType(resolution);
        // We can strength-reduce JSResolvePromise to JSFulfillPromise
        // if the {resolution} is known to be a primitive, as in that
        // case we don't perform the implicit chaining (via "then").
        if Type::Is(&raw const resolution_type, Type::Primitive()) {
            // JSResolvePromise(p,v:primitive) -> JSFulfillPromise(p,v)
            Node::RemoveInput(node, 3); // frame state
            NodeProperties::ChangeOp(node, JSOperatorBuilder::FulfillPromise(Self::javascript(this)));
            // Try to further reduce the newly-created JSFulfillPromise.
            let r = Self::ReduceJSFulfillPromise(this, node);
            return if r.Changed() { r } else { Reducer::Changed(node) };
        }
        Reducer::NoChange()
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kJSEqual => return Self::ReduceJSEqual(this, node),
            IrOpcode::kJSStrictEqual => return Self::ReduceJSStrictEqual(this, node),
            // fall through
            // fall through
            // fall through
            IrOpcode::kJSLessThan
            | IrOpcode::kJSGreaterThan
            | IrOpcode::kJSLessThanOrEqual
            | IrOpcode::kJSGreaterThanOrEqual => return Self::ReduceJSComparison(this, node),
            IrOpcode::kJSBitwiseOr | IrOpcode::kJSBitwiseXor | IrOpcode::kJSBitwiseAnd => {
                return Self::ReduceInt32Binop(this, node);
            }
            IrOpcode::kJSShiftLeft | IrOpcode::kJSShiftRight => return Self::ReduceUI32Shift(this, node, kSigned),
            IrOpcode::kJSShiftRightLogical => return Self::ReduceUI32Shift(this, node, kUnsigned),
            IrOpcode::kJSAdd => return Self::ReduceJSAdd(this, node),
            IrOpcode::kJSSubtract
            | IrOpcode::kJSMultiply
            | IrOpcode::kJSDivide
            | IrOpcode::kJSModulus
            | IrOpcode::kJSExponentiate => return Self::ReduceNumberBinop(this, node),
            IrOpcode::kJSBitwiseNot => return Self::ReduceJSBitwiseNot(this, node),
            IrOpcode::kJSDecrement => return Self::ReduceJSDecrement(this, node),
            IrOpcode::kJSIncrement => return Self::ReduceJSIncrement(this, node),
            IrOpcode::kJSNegate => return Self::ReduceJSNegate(this, node),
            IrOpcode::kJSHasInPrototypeChain => return Self::ReduceJSHasInPrototypeChain(this, node),
            IrOpcode::kJSOrdinaryHasInstance => return Self::ReduceJSOrdinaryHasInstance(this, node),
            IrOpcode::kJSToLength => return Self::ReduceJSToLength(this, node),
            IrOpcode::kJSToName => return Self::ReduceJSToName(this, node),
            IrOpcode::kJSToNumber | IrOpcode::kJSToNumberConvertBigInt => return Self::ReduceJSToNumber(this, node),
            IrOpcode::kJSToBigInt => return Self::ReduceJSToBigInt(this, node),
            IrOpcode::kJSToBigIntConvertNumber => return Self::ReduceJSToBigIntConvertNumber(this, node),
            IrOpcode::kJSToNumeric => return Self::ReduceJSToNumeric(this, node),
            IrOpcode::kJSToString => return Self::ReduceJSToString(this, node),
            IrOpcode::kJSToObject => return Self::ReduceJSToObject(this, node),
            IrOpcode::kJSLoadNamed => return Self::ReduceJSLoadNamed(this, node),
            IrOpcode::kJSLoadContextNoCell => return Self::ReduceJSLoadContextNoCell(this, node),
            IrOpcode::kJSLoadContext => return Self::ReduceJSLoadContext(this, node),
            IrOpcode::kJSStoreContextNoCell => return Self::ReduceJSStoreContextNoCell(this, node),
            IrOpcode::kJSStoreContext => return Self::ReduceJSStoreContext(this, node),
            IrOpcode::kJSLoadModule => return Self::ReduceJSLoadModule(this, node),
            IrOpcode::kJSStoreModule => return Self::ReduceJSStoreModule(this, node),
            IrOpcode::kJSConstructForwardVarargs => return Self::ReduceJSConstructForwardVarargs(this, node),
            IrOpcode::kJSConstruct => return Self::ReduceJSConstruct(this, node),
            IrOpcode::kJSCallForwardVarargs => return Self::ReduceJSCallForwardVarargs(this, node),
            IrOpcode::kJSCall => return Self::ReduceJSCall(this, node),
            IrOpcode::kJSForInPrepare => return Self::ReduceJSForInPrepare(this, node),
            IrOpcode::kJSForInNext => return Self::ReduceJSForInNext(this, node),
            IrOpcode::kJSHasContextExtension => return Self::ReduceJSHasContextExtension(this, node),
            IrOpcode::kJSLoadMessage => return Self::ReduceJSLoadMessage(this, node),
            IrOpcode::kJSStoreMessage => return Self::ReduceJSStoreMessage(this, node),
            IrOpcode::kJSGeneratorStore => return Self::ReduceJSGeneratorStore(this, node),
            IrOpcode::kJSGeneratorRestoreContinuation => return Self::ReduceJSGeneratorRestoreContinuation(this, node),
            IrOpcode::kJSGeneratorRestoreContextNoCell => {
                return Self::ReduceJSGeneratorRestoreContextNoCell(this, node);
            }
            IrOpcode::kJSGeneratorRestoreRegister => return Self::ReduceJSGeneratorRestoreRegister(this, node),
            IrOpcode::kJSGeneratorRestoreInputOrDebugPos => {
                return Self::ReduceJSGeneratorRestoreInputOrDebugPos(this, node);
            }
            IrOpcode::kJSObjectIsArray => return Self::ReduceObjectIsArray(this, node),
            IrOpcode::kJSParseInt => return Self::ReduceJSParseInt(this, node),
            IrOpcode::kJSAsyncFunctionAwait => return Self::ReduceJSAsyncFunctionAwait(this, node),
            IrOpcode::kJSFulfillPromise => return Self::ReduceJSFulfillPromise(this, node),
            IrOpcode::kJSResolvePromise => return Self::ReduceJSResolvePromise(this, node),
            _ => {}
        }
        Reducer::NoChange()
    }

    pub unsafe fn factory(this: *const Self) -> *mut Factory { JSGraph::factory(Self::jsgraph(this)) }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies {
        JSHeapBroker::dependencies(Self::broker(this))
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { JSGraph::javascript(Self::jsgraph(this)) }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}

pub type Signedness = u32;
pub const kSigned: Signedness = 0;
pub const kUnsigned: Signedness = 1;

/// Lowers JS-level operators to simplified operators based on types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering {
    pub base: AdvancedReducer,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub empty_string_type_: Type,
    pub pointer_comparable_type_: Type,
    pub type_cache_: *const TypeCache,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLowering_vtable {
    pub destroy: unsafe fn(*mut JSTypedLowering),
    pub delete: unsafe fn(*mut JSTypedLowering),
    pub reducer_name: unsafe fn(*const JSTypedLowering) -> *const i8,
    pub Finalize: unsafe fn(*mut JSTypedLowering),
    pub Reduce: unsafe fn(*mut JSTypedLowering, *mut Node) -> Reduction,
}

pub static JSTypedLowering_VTABLE: rt::Const<(rt::VTable<JSTypedLowering_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSTypedLowering_vtable {
        destroy: JSTypedLowering::dtor,
        delete: |p0| unsafe {
            JSTypedLowering::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: JSTypedLowering::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: JSTypedLowering::Reduce,
    },
},));

impl JSTypedLowering {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSTypedLowering".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }
}
