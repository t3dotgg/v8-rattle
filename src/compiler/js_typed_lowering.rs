// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-typed-lowering.cc, src/compiler/js-typed-lowering.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::roundtrip_command;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_promise::PromiseState;
use crate::lib::array::array;
use crate::lib::functional::{function_2, function_6};
use crate::lib::optional::{NULLOPT, OptionalFn_20, optional};
use crate::lib::variant::get_v_monostate_2;
use crate::opaque::{JSDispatchHandleAliasTag, SharedFlagTag};
use crate::src::ast::modules::{CellIndexKind, SourceTextModuleDescriptor};
use crate::src::base::bit_field::{BitFieldBool25, BitFieldBool3U32, BitFieldI32_0_10};
use crate::src::base::flags::{Flags, FlagsBytecodeGraphBuilderFlag};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::code_factory::CodeFactory;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::{
    Int32T, PHI_MACHINE_REPRESENTATION_OF_OBJECT, SloppyTNode, TNode, TNodeNumber, Uint32T, Word32T,
};
use crate::src::common::globals::{
    AllocationType, ArgvMode, BranchHint, ConvertReceiverMode, MAX_SAFE_INTEGER, PLACEHOLDER_DISPATCH_HANDLE_STATIC,
    StubCallMode, is_sloppy, js_parameter_count, kJSArgcReceiverSlots,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::allocation_builder::AllocationBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState, projection_index_of};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_assembler::{
    GraphAssembler, GraphAssemblerLabel, IfBuilder0, JSGraphAssembler, JSGraphAssemblerIfBuilder1,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, FeedbackCellRef, HeapObjectRef, JSFunctionRef, MapRef, NativeContextRef, ObjectRef,
    OptionalRef, PropertyCellRef, SharedFunctionInfoRef, SourceTextModuleRef, StringRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_operator::{
    CallParameters, ConstructParameters, ContextAccess, EmbeddedHintParameter, FeedbackParameter, ForInMode,
    ForInParameters, JSBinaryOpNode, JSCallNodeBaseVtable, JSCallOrConstructNode, JSConstructNodeBaseVtable,
    JSCreateClosureNode, JSForInNextNode, JSForInPrepareNode, JSLoadNamedNode, JSOperatorBuilder, NamedAccess,
    call_forward_varargs_parameters_of, construct_forward_varargs_parameters_of, context_access_of,
    embedded_hint_parameter_of, feedback_parameter_of, generator_store_value_count_of, named_access_of,
    restore_register_index_of,
};
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Control, Edge, Effect, Node, UseEdgesIterator};
use crate::src::compiler::node_matchers::{BinopMatcher, HeapObjectMatcherImpl, ValueMatcherHeapObject};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, OperatorProperty, bitor, op_parameter};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{
    BigIntOperationHint, FieldAccess, NumberOperationHint, SimplifiedOperatorBuilder, feedback_cell_of, field_access_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCellState, ContextField};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::function_kind::is_class_constructor;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::{
    AsyncResumeTask, AsyncResumeTaskKind, ObjectTraitsAsyncResumeTask, ObjectTraitsMicrotask,
};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, InternalizedString, String};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint, StringAddFlags};
use crate::src::objects::union::Union;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_ge};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::offset_of;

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
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub empty_string_type: Type,
    pub pointer_comparable_type: Type,
    pub type_cache: *const TypeCache,
}

impl JSTypedLowering {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSTypedLowering".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }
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
    type_info: std::ptr::null(),
    slots: JSTypedLoweringVtable {
        destroy: JSTypedLowering::destroy,
        delete: |p0| unsafe {
            JSTypedLowering::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: JSTypedLowering::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: JSTypedLowering::reduce,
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
    pub lowering: *mut JSTypedLowering,
    /// The original node.
    pub node: *mut Node,
}

impl JSBinopReduction {
    #[inline]
    pub unsafe fn new(lowering: *mut JSTypedLowering, node: *mut Node) -> Self { Self { lowering, node } }

    #[inline]
    pub unsafe fn get_compare_number_operation_hint(this: *mut Self, hint: *mut NumberOperationHint) -> bool {
        match Self::get_compare_operation_hint(this, (*this).node) {
            CompareOperationHint::SignedSmall => {
                *hint = NumberOperationHint::SignedSmall;
                return true;
            }
            CompareOperationHint::Number => {
                *hint = NumberOperationHint::Number;
                return true;
            }
            CompareOperationHint::NumberOrBoolean => {
                *hint = NumberOperationHint::NumberOrBoolean;
                return true;
            }
            CompareOperationHint::NumberOrOddball => {
                *hint = NumberOperationHint::NumberOrOddball;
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
    pub unsafe fn get_compare_bigint_operation_hint(this: *mut Self, hint: *mut BigIntOperationHint) -> bool {
        match Self::get_compare_operation_hint(this, (*this).node) {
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
                *hint = BigIntOperationHint::BigInt;
                true
            }
            CompareOperationHint::BigInt64 => {
                *hint = BigIntOperationHint::BigInt64;
                true
            }
        }
    }

    #[inline]
    pub unsafe fn is_internalized_string_compare_operation(this: *mut Self) -> bool {
        matches!(Self::get_compare_operation_hint(this, (*this).node), CompareOperationHint::InternalizedString)
            && Self::both_inputs_maybe(this, Type::internalized_string())
    }

    #[inline]
    pub unsafe fn is_receiver_compare_operation(this: *mut Self) -> bool {
        matches!(Self::get_compare_operation_hint(this, (*this).node), CompareOperationHint::Receiver)
            && Self::both_inputs_maybe(this, Type::receiver())
    }

    #[inline]
    pub unsafe fn is_receiver_or_null_or_undefined_compare_operation(this: *mut Self) -> bool {
        matches!(Self::get_compare_operation_hint(this, (*this).node), CompareOperationHint::ReceiverOrNullOrUndefined)
            && Self::both_inputs_maybe(this, Type::receiver_or_null_or_undefined())
    }

    #[inline]
    pub unsafe fn is_string_compare_operation(this: *mut Self) -> bool {
        matches!(Self::get_compare_operation_hint(this, (*this).node), CompareOperationHint::String)
            && Self::both_inputs_maybe(this, Type::string())
    }

    #[inline]
    pub unsafe fn is_string_or_oddball_compare_operation(this: *mut Self) -> bool {
        matches!(Self::get_compare_operation_hint(this, (*this).node), CompareOperationHint::StringOrOddball)
            && Self::both_inputs_maybe(this, Type::string_or_oddball())
    }

    #[inline]
    pub unsafe fn is_symbol_compare_operation(this: *mut Self) -> bool {
        matches!(Self::get_compare_operation_hint(this, (*this).node), CompareOperationHint::Symbol)
            && Self::both_inputs_maybe(this, Type::symbol())
    }

    /// Check if a string addition will definitely result in creating a ConsString,
    /// i.e. if the combined length of the resulting string exceeds the ConsString
    /// minimum length.
    #[inline]
    pub unsafe fn should_create_cons_string(this: *mut Self) -> bool {
        if matches!(Node::opcode(Node::input_at((*this).node, 1)), IrOpcodeValue::NewConsString) {
            // If the right hand side is a ConsString, then we can create a
            // ConsString. This doesn't work with the left hand side, since the right
            // hand side of a ConsString cannot be the empty string except when the
            // left hand side is a SeqString or External string, but we don't know
            // that here.
            return true;
        }
        // We don't look inside JSStringWrappers, but if the other side is a long
        // enough string, that's enough to trigger cons string creation.
        if Self::both_inputs_are(this, Type::string_or_string_wrapper())
            || matches!(Self::get_binary_operation_hint(this, (*this).node), BinaryOperationHint::String)
        {
            rt::local!(
                m = BinopMatcher::<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }>::construct(
                    (*this).node
                )
            );
            let broker = JSTypedLowering::broker((*this).lowering);
            if ValueMatcherHeapObject::has_resolved_value(BinopMatcher::<
                HeapObjectMatcherImpl,
                { MachineRepresentation::Tagged as u8 },
            >::right(m) as *const ValueMatcherHeapObject)
                && ObjectRef::is_string(
                    &HeapObjectMatcherImpl::ref_(
                        BinopMatcher::<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }>::right(m),
                        broker,
                    )
                    .base,
                )
            {
                let right_string = ObjectRef::as_string(
                    &HeapObjectMatcherImpl::ref_(
                        BinopMatcher::<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }>::right(m),
                        broker,
                    )
                    .base,
                );
                if StringRef::length(&raw const right_string) >= ConsString::MIN_LENGTH {
                    return true;
                }
                if StringRef::length(&raw const right_string) > 0
                    && matches!(
                        (*BinopMatcher::<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }>::left(m))
                            .base
                            .base
                            .opcode(),
                        IrOpcodeValue::NewConsString
                    )
                {
                    // Left is a ConsString and right is not the empty string, so we can
                    // create a ConsString.
                    return true;
                }
            }
            if ValueMatcherHeapObject::has_resolved_value(BinopMatcher::<
                HeapObjectMatcherImpl,
                { MachineRepresentation::Tagged as u8 },
            >::left(m) as *const ValueMatcherHeapObject)
                && ObjectRef::is_string(
                    &HeapObjectMatcherImpl::ref_(
                        BinopMatcher::<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }>::left(m),
                        broker,
                    )
                    .base,
                )
            {
                let left_string = ObjectRef::as_string(
                    &HeapObjectMatcherImpl::ref_(
                        BinopMatcher::<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }>::left(m),
                        broker,
                    )
                    .base,
                );
                if StringRef::length(&raw const left_string) >= ConsString::MIN_LENGTH {
                    // The invariant for ConsString requires the left hand side to be
                    // a sequential or external string if the right hand side is the
                    // empty string. Since we don't know anything about the right hand
                    // side here, we must ensure that the left hand side satisfy the
                    // constraints independent of the right hand side.
                    return StringRef::is_seq_string(&raw const left_string)
                        || StringRef::is_external_string(&raw const left_string);
                }
            }
        }
        false
    }

    /// Inserts a check_receiver for the left input.
    #[inline]
    pub unsafe fn check_left_input_to_receiver(this: *mut Self) {
        let left_input = TFGraph::new_node_node_node_operator_3(
            (*this).graph(),
            SimplifiedOperatorBuilder::check_receiver(Self::simplified(this)),
            Self::left(this),
            Self::effect(this),
            Self::control(this),
        );
        Node::replace_input((*this).node, 0, left_input);
        Self::update_effect(this, left_input);
    }

    /// Inserts a check_receiver_or_null_or_undefined for the left input.
    #[inline]
    pub unsafe fn check_left_input_to_receiver_or_null_or_undefined(this: *mut Self) {
        let left_input = TFGraph::new_node_node_node_operator_3(
            (*this).graph(),
            SimplifiedOperatorBuilder::check_receiver_or_null_or_undefined(Self::simplified(this)),
            Self::left(this),
            Self::effect(this),
            Self::control(this),
        );
        Node::replace_input((*this).node, 0, left_input);
        Self::update_effect(this, left_input);
    }

    /// Checks that both inputs are Receiver, and if we don't know
    /// statically that one side is already a Receiver, insert a
    /// check_receiver node.
    #[inline]
    pub unsafe fn check_inputs_to_receiver(this: *mut Self) {
        if !Type::is(&Self::left_type(this), Type::receiver()) {
            Self::check_left_input_to_receiver(this);
        }
        if !Type::is(&Self::right_type(this), Type::receiver()) {
            let right_input = TFGraph::new_node_node_node_operator_3(
                (*this).graph(),
                SimplifiedOperatorBuilder::check_receiver(Self::simplified(this)),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::replace_input((*this).node, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    /// Checks that both inputs are Receiver, Null or Undefined and if
    /// we don't know statically that one side is already a Receiver,
    /// Null or Undefined, insert check_receiver_or_null_or_undefined nodes.
    #[inline]
    pub unsafe fn check_inputs_to_receiver_or_null_or_undefined(this: *mut Self) {
        if !Type::is(&Self::left_type(this), Type::receiver_or_null_or_undefined()) {
            Self::check_left_input_to_receiver_or_null_or_undefined(this);
        }
        if !Type::is(&Self::right_type(this), Type::receiver_or_null_or_undefined()) {
            let right_input = TFGraph::new_node_node_node_operator_3(
                (*this).graph(),
                SimplifiedOperatorBuilder::check_receiver_or_null_or_undefined(Self::simplified(this)),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::replace_input((*this).node, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    /// Inserts a CheckSymbol for the left input.
    #[inline]
    pub unsafe fn check_left_input_to_symbol(this: *mut Self) {
        let left_input = TFGraph::new_node_node_node_operator_3(
            (*this).graph(),
            SimplifiedOperatorBuilder::check_symbol(Self::simplified(this)),
            Self::left(this),
            Self::effect(this),
            Self::control(this),
        );
        Node::replace_input((*this).node, 0, left_input);
        Self::update_effect(this, left_input);
    }

    /// Checks that both inputs are Symbol, and if we don't know
    /// statically that one side is already a Symbol, insert a
    /// CheckSymbol node.
    #[inline]
    pub unsafe fn check_inputs_to_symbol(this: *mut Self) {
        if !Type::is(&Self::left_type(this), Type::symbol()) {
            Self::check_left_input_to_symbol(this);
        }
        if !Type::is(&Self::right_type(this), Type::symbol()) {
            let right_input = TFGraph::new_node_node_node_operator_3(
                (*this).graph(),
                SimplifiedOperatorBuilder::check_symbol(Self::simplified(this)),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::replace_input((*this).node, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    /// Checks that both inputs are String, and if we don't know
    /// statically that one side is already a String, insert a
    /// CheckString node.
    #[inline]
    pub unsafe fn check_inputs_to_string(this: *mut Self) {
        if !Type::is(&Self::left_type(this), Type::string()) {
            let left_input = TFGraph::new_node_node_node_operator_3(
                (*this).graph(),
                SimplifiedOperatorBuilder::check_string(Self::simplified(this), &FeedbackSource::new()),
                Self::left(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::replace_input((*this).node, 0, left_input);
            Self::update_effect(this, left_input);
        }
        if !Type::is(&Self::right_type(this), Type::string()) {
            let right_input = TFGraph::new_node_node_node_operator_3(
                (*this).graph(),
                SimplifiedOperatorBuilder::check_string(Self::simplified(this), &FeedbackSource::new()),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::replace_input((*this).node, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    #[inline]
    pub unsafe fn check_inputs_to_string_or_oddball(this: *mut Self) {
        if !Type::is(&Self::left_type(this), Type::string_or_oddball()) {
            let left_input = TFGraph::new_node_node_node_operator_3(
                (*this).graph(),
                SimplifiedOperatorBuilder::check_string_or_oddball(Self::simplified(this), &FeedbackSource::new()),
                Self::left(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::replace_input((*this).node, 0, left_input);
            Self::update_effect(this, left_input);
        }
        if !Type::is(&Self::right_type(this), Type::string_or_oddball()) {
            let right_input = TFGraph::new_node_node_node_operator_3(
                (*this).graph(),
                SimplifiedOperatorBuilder::check_string_or_oddball(Self::simplified(this), &FeedbackSource::new()),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::replace_input((*this).node, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    /// Checks that both inputs are String or string wrapper, and if we don't know
    /// statically that one side is already a String or a string wrapper, insert a
    /// CheckStringOrStringWrapper node.
    #[inline]
    pub unsafe fn check_inputs_to_string_or_string_wrapper(this: *mut Self) {
        if !Type::is(&Self::left_type(this), Type::string_or_string_wrapper()) {
            let left_input = TFGraph::new_node_node_node_operator_3(
                (*this).graph(),
                SimplifiedOperatorBuilder::check_string_or_string_wrapper(
                    Self::simplified(this),
                    &FeedbackSource::new(),
                ),
                Self::left(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::replace_input((*this).node, 0, left_input);
            Self::update_effect(this, left_input);
        }
        if !Type::is(&Self::right_type(this), Type::string_or_string_wrapper()) {
            let right_input = TFGraph::new_node_node_node_operator_3(
                (*this).graph(),
                SimplifiedOperatorBuilder::check_string_or_string_wrapper(
                    Self::simplified(this),
                    &FeedbackSource::new(),
                ),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::replace_input((*this).node, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    /// Checks that both inputs are InternalizedString, and if we don't know
    /// statically that one side is already an InternalizedString, insert a
    /// check_internalized_string node.
    #[inline]
    pub unsafe fn check_inputs_to_internalized_string(this: *mut Self) {
        if !Type::is(&Self::left_type(this), Type::unique_name()) {
            let left_input = TFGraph::new_node_node_node_operator_3(
                (*this).graph(),
                SimplifiedOperatorBuilder::check_internalized_string(Self::simplified(this)),
                Self::left(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::replace_input((*this).node, 0, left_input);
            Self::update_effect(this, left_input);
        }
        if !Type::is(&Self::right_type(this), Type::unique_name()) {
            let right_input = TFGraph::new_node_node_node_operator_3(
                (*this).graph(),
                SimplifiedOperatorBuilder::check_internalized_string(Self::simplified(this)),
                Self::right(this),
                Self::effect(this),
                Self::control(this),
            );
            Node::replace_input((*this).node, 1, right_input);
            Self::update_effect(this, right_input);
        }
    }

    #[inline]
    pub unsafe fn convert_inputs_to_number(this: *mut Self) {
        Node::replace_input((*this).node, 0, Self::convert_plain_primitive_to_number(this, Self::left(this)));
        Node::replace_input((*this).node, 1, Self::convert_plain_primitive_to_number(this, Self::right(this)));
    }

    #[inline]
    pub unsafe fn convert_inputs_to_ui32(this: *mut Self, left_signedness: Signedness, right_signedness: Signedness) {
        Node::replace_input((*this).node, 0, Self::convert_to_ui32(this, Self::left(this), left_signedness));
        Node::replace_input((*this).node, 1, Self::convert_to_ui32(this, Self::right(this), right_signedness));
    }

    #[inline]
    pub unsafe fn swap_inputs(this: *mut Self) {
        let l = Self::left(this);
        let r = Self::right(this);
        Node::replace_input((*this).node, 0, r);
        Node::replace_input((*this).node, 1, l);
    }

    /// Remove all effect and control inputs and outputs to this node and change
    /// to the pure operator {op}.
    #[inline]
    pub unsafe fn change_to_pure_operator(this: *mut Self, op: *const Operator, type_: Type) -> Reduction {
        // Remove the effects from the node, and update its effect/control usages.
        if Operator::effect_input_count(Node::op((*this).node)) > 0 {
            AdvancedReducer::relax_effects_and_controls((*this).lowering as *mut AdvancedReducer, (*this).node);
        }
        // Remove the inputs corresponding to context, effect, and control.
        NodeProperties::remove_non_value_inputs((*this).node);
        // Remove the feedback vector input, if applicable.
        if Operator::value_input_count(Node::op((*this).node)) > 2 {
            Node::remove_input((*this).node, JSBinaryOpNode::feedback_vector_index());
        }
        // Finally, update the operator to the new one.
        NodeProperties::change_op((*this).node, op);
        // TODO(jarin): Replace the explicit typing hack with a call to some method
        // that encapsulates changing the operator and re-typing.
        let node_type = NodeProperties::get_type((*this).node);
        NodeProperties::set_type((*this).node, Type::intersect(node_type, type_, (*this).zone()));
        Reducer::changed((*this).node)
    }

    #[inline]
    pub unsafe fn change_to_speculative_operator(this: *mut Self, op: *const Operator, upper_bound: Type) -> Reduction {
        // Reconnect the control output to bypass the if_success node and
        // possibly disconnect from the if_exception node.
        AdvancedReducer::relax_controls(
            (*this).lowering as *mut AdvancedReducer,
            (*this).node,
            std::ptr::null_mut::<Node>(),
        );
        // Remove the frame state and the context.
        if OperatorProperties::has_frame_state_input(Node::op((*this).node)) {
            Node::remove_input((*this).node, NodeProperties::first_frame_state_index((*this).node));
        }
        Node::remove_input((*this).node, NodeProperties::first_context_index((*this).node));
        // Remove the feedback vector input, if applicable.
        if Operator::value_input_count(Node::op((*this).node)) > 2 {
            Node::remove_input((*this).node, JSBinaryOpNode::feedback_vector_index());
        }
        // Finally, update the operator to the new one.
        NodeProperties::change_op((*this).node, op);
        // Update the type to number.
        let node_type = NodeProperties::get_type((*this).node);
        NodeProperties::set_type((*this).node, Type::intersect(node_type, upper_bound, (*this).zone()));
        Reducer::changed((*this).node)
    }

    #[inline]
    pub unsafe fn number_op(this: *mut Self) -> *const Operator {
        match Node::opcode((*this).node) {
            IrOpcodeValue::JSAdd => return SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
            IrOpcodeValue::JSSubtract => return SimplifiedOperatorBuilder::number_subtract(Self::simplified(this)),
            IrOpcodeValue::JSMultiply => return SimplifiedOperatorBuilder::number_multiply(Self::simplified(this)),
            IrOpcodeValue::JSDivide => return SimplifiedOperatorBuilder::number_divide(Self::simplified(this)),
            IrOpcodeValue::JSModulus => return SimplifiedOperatorBuilder::number_modulus(Self::simplified(this)),
            IrOpcodeValue::JSExponentiate => return SimplifiedOperatorBuilder::number_pow(Self::simplified(this)),
            IrOpcodeValue::JSBitwiseAnd => {
                return SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this));
            }
            IrOpcodeValue::JSBitwiseOr => return SimplifiedOperatorBuilder::number_bitwise_or(Self::simplified(this)),
            IrOpcodeValue::JSBitwiseXor => {
                return SimplifiedOperatorBuilder::number_bitwise_xor(Self::simplified(this));
            }
            IrOpcodeValue::JSShiftLeft => return SimplifiedOperatorBuilder::number_shift_left(Self::simplified(this)),
            IrOpcodeValue::JSShiftRight => {
                return SimplifiedOperatorBuilder::number_shift_right(Self::simplified(this));
            }
            IrOpcodeValue::JSShiftRightLogical => {
                return SimplifiedOperatorBuilder::number_shift_right_logical(Self::simplified(this));
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn left_input_is(this: *mut Self, t: Type) -> bool { Type::is(&Self::left_type(this), t) }

    #[inline]
    pub unsafe fn right_input_is(this: *mut Self, t: Type) -> bool { Type::is(&Self::right_type(this), t) }

    #[inline]
    pub unsafe fn one_input_is(this: *mut Self, t: Type) -> bool {
        Self::left_input_is(this, t) || Self::right_input_is(this, t)
    }

    #[inline]
    pub unsafe fn both_inputs_are(this: *mut Self, t: Type) -> bool {
        Self::left_input_is(this, t) && Self::right_input_is(this, t)
    }

    #[inline]
    pub unsafe fn both_inputs_maybe(this: *mut Self, t: Type) -> bool {
        Type::maybe(&Self::left_type(this), t) && Type::maybe(&Self::right_type(this), t)
    }

    #[inline]
    pub unsafe fn one_input_cannot_be(this: *mut Self, t: Type) -> bool {
        !Type::maybe(&Self::left_type(this), t) || !Type::maybe(&Self::right_type(this), t)
    }

    #[inline]
    pub unsafe fn neither_input_can_be(this: *mut Self, t: Type) -> bool {
        !Type::maybe(&Self::left_type(this), t) && !Type::maybe(&Self::right_type(this), t)
    }

    #[inline]
    pub unsafe fn get_binary_operation_hint(this: *const Self, node: *mut Node) -> BinaryOperationHint {
        if Operator::value_input_count(Node::op(node)) == 2 {
            let p = embedded_hint_parameter_of(Node::op(node));
            return *get_v_monostate_2::<BinaryOperationHint, 2>(EmbeddedHintParameter::hint(p));
        }
        let p = feedback_parameter_of(Node::op(node));
        JSHeapBroker::get_feedback_for_binary_operation(
            JSTypedLowering::broker((*this).lowering),
            FeedbackParameter::feedback(p),
        )
    }

    #[inline]
    pub unsafe fn effect(this: *mut Self) -> *mut Node { NodeProperties::get_effect_input((*this).node, 0) }

    #[inline]
    pub unsafe fn control(this: *mut Self) -> *mut Node { NodeProperties::get_control_input((*this).node, 0) }

    #[inline]
    pub unsafe fn left(this: *mut Self) -> *mut Node { NodeProperties::get_value_input((*this).node, 0) }

    #[inline]
    pub unsafe fn right(this: *mut Self) -> *mut Node { NodeProperties::get_value_input((*this).node, 1) }

    #[inline]
    pub unsafe fn left_type(this: *mut Self) -> Type { NodeProperties::get_type(Node::input_at((*this).node, 0)) }

    #[inline]
    pub unsafe fn right_type(this: *mut Self) -> Type { NodeProperties::get_type(Node::input_at((*this).node, 1)) }

    #[inline]
    pub unsafe fn type_(this: *mut Self) -> Type { NodeProperties::get_type((*this).node) }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        JSTypedLowering::simplified((*this).lowering)
    }

    #[inline]
    pub unsafe fn graph(self) -> *mut TFGraph { JSTypedLowering::graph(self.lowering) }

    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { TFGraph::zone(self.graph()) }

    #[inline]
    pub unsafe fn convert_plain_primitive_to_number(this: *mut Self, node: *mut Node) -> *mut Node {
        // Avoid inserting too many eager ToNumber() operations.
        let reduction = JSTypedLowering::reduce_js_to_number_input((*this).lowering, node);
        if reduction.changed() {
            return reduction.replacement();
        }
        if Type::is(&NodeProperties::get_type(node), Type::number()) {
            return node;
        }
        TFGraph::new_node_operator_node(
            (*this).graph(),
            SimplifiedOperatorBuilder::plain_primitive_to_number(Self::simplified(this)),
            node,
        )
    }

    #[inline]
    pub unsafe fn convert_to_ui32(this: *mut Self, mut node: *mut Node, signedness: Signedness) -> *mut Node {
        // Avoid introducing too many eager NumberToXXnt32() operations.
        let type_ = NodeProperties::get_type(node);
        if matches!(signedness, Signedness::Signed) {
            if !Type::is(&raw const type_, Type::signed32()) {
                node = TFGraph::new_node_operator_node(
                    (*this).graph(),
                    SimplifiedOperatorBuilder::number_to_int32(Self::simplified(this)),
                    node,
                );
            }
        } else if !Type::is(&raw const type_, Type::unsigned32()) {
            node = TFGraph::new_node_operator_node(
                (*this).graph(),
                SimplifiedOperatorBuilder::number_to_uint32(Self::simplified(this)),
                node,
            );
        }
        node
    }

    #[inline]
    pub unsafe fn get_compare_operation_hint(this: *const Self, node: *mut Node) -> CompareOperationHint {
        if Operator::value_input_count(Node::op(node)) == 2 {
            let p = embedded_hint_parameter_of(Node::op(node));
            *get_v_monostate_2::<CompareOperationHint, 1>(EmbeddedHintParameter::hint(p))
        } else {
            let p = feedback_parameter_of(Node::op(node));
            JSHeapBroker::get_feedback_for_compare_operation(
                JSTypedLowering::broker((*this).lowering),
                FeedbackParameter::feedback(p),
            )
        }
    }

    #[inline]
    pub unsafe fn update_effect(this: *mut Self, effect: *mut Node) {
        NodeProperties::replace_effect_input((*this).node, effect, 0);
    }
}

impl JSTypedLowering {
    // TODO(turbofan): js-typed-lowering improvements possible
    // - immediately put in type bounds for all new nodes
    // - relax effects from generic but not-side-effecting operations

    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JS_TYPED_LOWERING_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
        (*this).empty_string_type = Type::constant_js_heap_broker_object_ref(
            broker,
            JSHeapBroker::empty_string(broker).base.base.base.base,
            TFGraph::zone(Self::graph(this)),
        );
        (*this).pointer_comparable_type = Type::union_(
            Type::union_(Type::boolean_or_null_or_undefined(), Type::hole(), TFGraph::zone(Self::graph(this))),
            Type::union_(Type::symbol_or_receiver(), (*this).empty_string_type, TFGraph::zone(Self::graph(this))),
            TFGraph::zone(Self::graph(this)),
        );
        (*this).type_cache = TypeCache::get();
    }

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
                    *get_v_monostate_2::<BinaryOperationHint, 2>(EmbeddedHintParameter::hint(p)),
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
                    *get_v_monostate_2::<BinaryOperationHint, 2>(EmbeddedHintParameter::hint(p)),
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
                    *get_v_monostate_2::<BinaryOperationHint, 2>(EmbeddedHintParameter::hint(p)),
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
                    *get_v_monostate_2::<BinaryOperationHint, 2>(EmbeddedHintParameter::hint(p)),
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

    /// Helpers for reduce_js_add.
    pub unsafe fn generate_string_addition(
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
        let left_length = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
            left,
        );
        let right_length = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
            right,
        );
        let mut length = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
            left_length,
            right_length,
        );
        let string_length_protector = make_ref_handle::<PropertyCell, PropertyCellRef>(
            Self::broker(this),
            Factory::string_length_protector(Self::factory(this)),
        );
        PropertyCellRef::cache_as_protector(&raw const string_length_protector, Self::broker(this));
        if ObjectRef::as_smi(&PropertyCellRef::value(&raw const string_length_protector, Self::broker(this)))
            == Protectors::PROTECTOR_VALID
        {
            // We can just deoptimize if the {length} is out-of-bounds. Besides
            // generating a shorter code sequence than the version below, this
            // has the additional benefit of not holding on to the lazy {frame_state}
            // and thus potentially reduces the number of live ranges and allows for
            // more truncations.
            {
                let mut t = rt::room!(FeedbackSource);
                *effect = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_bounds(
                        Self::simplified(this),
                        {
                            t = FeedbackSource::new();
                            &raw const t
                        },
                        FlagsBytecodeGraphBuilderFlag::new_3(),
                    ),
                    length,
                    JSGraph::constant_no_hole(Self::jsgraph(this), (String::MAX_LENGTH + 1) as f64),
                    *effect,
                    *control,
                );
                length = *effect;
            }
        } else {
            // Check if we would overflow the allowed maximum string length.
            let check = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_less_than_or_equal(Self::simplified(this)),
                length,
                JSGraph::constant_no_hole(Self::jsgraph(this), String::MAX_LENGTH as f64),
            );
            let branch = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
                check,
                *control,
            );
            let mut if_false = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            );
            let mut efalse = *effect;
            // Throw a range_error in case of overflow.
            if_false = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                JSOperatorBuilder::call_runtime(Self::javascript(this), FunctionId::ThrowInvalidStringLength),
                context,
                frame_state,
                efalse,
                if_false,
            );
            efalse = if_false;
            let vfalse = efalse;
            // Update potential {if_exception} uses of {node} to point to the
            // %ThrowInvalidStringLength runtime call node instead.
            let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
            if NodeProperties::is_exceptional_call(node, &raw mut on_exception) {
                NodeProperties::replace_control_input(on_exception, vfalse, 0);
                NodeProperties::replace_effect_input(on_exception, efalse, 0);
                if_false = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_success(Self::common(this)),
                    vfalse,
                );
                AdvancedReducer::revisit(this as *mut AdvancedReducer, on_exception);
            }
            // The above %ThrowInvalidStringLength runtime call is an unconditional
            // throw, making it impossible to return a successful completion in this
            // case. We simply connect the successful completion to the graph end.
            if_false = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::throw(Self::common(this)),
                efalse,
                if_false,
            );
            AdvancedReducer::merge_control_to_end(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                if_false,
            );
            *control = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                branch,
            );
            *effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::type_guard(Self::common(this), (*(*this).type_cache).string_length_type),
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
            SimplifiedOperatorBuilder::new_cons_string(Self::simplified(this))
        } else {
            SimplifiedOperatorBuilder::string_concat(Self::simplified(this))
        };
        let value = TFGraph::new_node_node_node_operator_3(Self::graph(this), op, length, left, right);
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, *effect, *control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn unwrap_string_wrapper(
        this: *mut Self,
        string_or_wrapper: *mut Node,
        effect: *mut *mut Node,
        control: *mut *mut Node,
    ) -> *mut Node {
        let check = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_string(Self::simplified(this)),
            string_or_wrapper,
        );
        let branch = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            *control,
        );
        let if_true = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        let mut etrue = *effect;
        let mut vtrue = string_or_wrapper;
        // We just checked that the value is a string.
        etrue = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::type_guard(Self::common(this), Type::string()),
            vtrue,
            etrue,
            if_true,
        );
        vtrue = etrue;
        let if_false = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        let mut efalse = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_js_primitive_wrapper_value(),
            ),
            string_or_wrapper,
            *effect,
            if_false,
        );
        let mut vfalse = efalse;
        // The value read from a string wrapper is a string.
        efalse = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::type_guard(Self::common(this), Type::string()),
            vfalse,
            efalse,
            if_false,
        );
        vfalse = efalse;
        *control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            if_true,
            if_false,
        );
        *effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            etrue,
            efalse,
            *control,
        );
        TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            vtrue,
            vfalse,
            *control,
        )
    }

    pub unsafe fn reduce_js_add(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::number()) {
            // JSAdd(x:number, y:number) => NumberAdd(x, y)
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                Type::number(),
            );
        }
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::plain_primitive())
            && JSBinopReduction::neither_input_can_be(&raw mut r, Type::string_or_receiver())
        {
            // JSAdd(x:-string, y:-string) => NumberAdd(ToNumber(x), ToNumber(y))
            JSBinopReduction::convert_inputs_to_number(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                Type::number(),
            );
        }
        // Strength-reduce if one input is already known to be a string.
        if JSBinopReduction::left_input_is(&raw mut r, Type::string()) {
            // JSAdd(x:string, y) => JSAdd(x, JSToString(y))
            let reduction = Self::reduce_js_to_string_input(this, JSBinopReduction::right(&raw mut r));
            if reduction.changed() {
                NodeProperties::replace_value_input(node, reduction.replacement(), 1);
            }
        } else if JSBinopReduction::right_input_is(&raw mut r, Type::string()) {
            // JSAdd(x, y:string) => JSAdd(JSToString(x), y)
            let reduction = Self::reduce_js_to_string_input(this, JSBinopReduction::left(&raw mut r));
            if reduction.changed() {
                NodeProperties::replace_value_input(node, reduction.replacement(), 0);
            }
        }
        let to_primitive_protector = make_ref_handle::<PropertyCell, PropertyCellRef>(
            Self::broker(this),
            Factory::string_wrapper_to_primitive_protector(Self::factory(this)),
        );
        PropertyCellRef::cache_as_protector(&raw const to_primitive_protector, Self::broker(this));
        let mut can_inline_string_wrapper_add = false;
        // Always bake in String feedback into the graph.
        if matches!(JSBinopReduction::get_binary_operation_hint(&raw const r, node), BinaryOperationHint::String) {
            JSBinopReduction::check_inputs_to_string(&raw mut r);
        } else if matches!(
            JSBinopReduction::get_binary_operation_hint(&raw const r, node),
            BinaryOperationHint::StringOrStringWrapper
        ) {
            can_inline_string_wrapper_add =
                CompilationDependencies::depend_on_protector(Self::dependencies(this), to_primitive_protector);
            if can_inline_string_wrapper_add {
                JSBinopReduction::check_inputs_to_string_or_string_wrapper(&raw mut r);
            }
        }
        // Strength-reduce concatenation of empty strings if both sides are
        // primitives, as in that case the to_primitive on the other side is
        // definitely going to be a no-op.
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::primitive()) {
            if JSBinopReduction::left_input_is(&raw mut r, (*this).empty_string_type) {
                // JSAdd("", x:primitive) => JSToString(x)
                NodeProperties::replace_value_inputs(node, JSBinopReduction::right(&raw mut r));
                NodeProperties::change_op(node, JSOperatorBuilder::to_string(Self::javascript(this)));
                NodeProperties::set_type(
                    node,
                    Type::intersect(
                        JSBinopReduction::type_(&raw mut r),
                        Type::string(),
                        TFGraph::zone(Self::graph(this)),
                    ),
                );
                return Reducer::changed(node).followed_by(Self::reduce_js_to_string(this, node));
            } else if JSBinopReduction::right_input_is(&raw mut r, (*this).empty_string_type) {
                // JSAdd(x:primitive, "") => JSToString(x)
                NodeProperties::replace_value_inputs(node, JSBinopReduction::left(&raw mut r));
                NodeProperties::change_op(node, JSOperatorBuilder::to_string(Self::javascript(this)));
                NodeProperties::set_type(
                    node,
                    Type::intersect(
                        JSBinopReduction::type_(&raw mut r),
                        Type::string(),
                        TFGraph::zone(Self::graph(this)),
                    ),
                );
                return Reducer::changed(node).followed_by(Self::reduce_js_to_string(this, node));
            }
        }
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        // Lower to string addition if both inputs are known to be strings.
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::string()) {
            return Self::generate_string_addition(
                this,
                node,
                JSBinopReduction::left(&raw mut r),
                JSBinopReduction::right(&raw mut r),
                context,
                frame_state,
                &raw mut effect,
                &raw mut control,
                JSBinopReduction::should_create_cons_string(&raw mut r),
            );
        } else if JSBinopReduction::both_inputs_are(&raw mut r, Type::string_or_string_wrapper())
            && can_inline_string_wrapper_add
        {
            // If the left hand side is a string wrapper, unwrap it.
            let left_string = Self::unwrap_string_wrapper(
                this,
                JSBinopReduction::left(&raw mut r),
                &raw mut effect,
                &raw mut control,
            );
            // If the right hand side is a string wrapper, unwrap it.
            let right_string = Self::unwrap_string_wrapper(
                this,
                JSBinopReduction::right(&raw mut r),
                &raw mut effect,
                &raw mut control,
            );
            // Generate the string addition.
            return Self::generate_string_addition(
                this,
                node,
                left_string,
                right_string,
                context,
                frame_state,
                &raw mut effect,
                &raw mut control,
                JSBinopReduction::should_create_cons_string(&raw mut r),
            );
        }
        // We never get here when we had String feedback.
        if JSBinopReduction::one_input_is(&raw mut r, Type::string()) {
            let mut flags = StringAddFlags::STRING_ADD_CHECK_NONE;
            if !JSBinopReduction::left_input_is(&raw mut r, Type::string()) {
                flags = StringAddFlags::STRING_ADD_CONVERT_LEFT;
            } else if !JSBinopReduction::right_input_is(&raw mut r, Type::string()) {
                flags = StringAddFlags::STRING_ADD_CONVERT_RIGHT;
            }
            let mut properties = Operator::properties(Node::op(node));
            if JSBinopReduction::neither_input_can_be(&raw mut r, Type::receiver()) {
                // Both sides are already strings, so we know that the
                // string addition will not cause any observable side
                // effects; it can still throw obviously.
                properties = bitor(OperatorProperty::NoWrite, OperatorProperty::NoDeopt);
            }
            // JSAdd(x:string, y) => call_stub[string_add](x, y)
            // JSAdd(x, y:string) => call_stub[string_add](x, y)
            let callable = CodeFactory::string_add(Self::isolate(this), flags);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().get_stack_parameter_count(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
                properties,
                StubCallMode::CallCodeObject,
            );
            if Operator::value_input_count(Node::op(node)) > 2 {
                Node::remove_input(node, JSBinaryOpNode::feedback_vector_index());
            }
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                0,
                JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<Code>(callable.code()),
                ),
            );
            NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_number_binop(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::plain_primitive()) {
            JSBinopReduction::convert_inputs_to_number(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                JSBinopReduction::number_op(&raw mut r),
                Type::number(),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int32_binop(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::plain_primitive()) {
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

    pub unsafe fn reduce_ui32_shift(this: *mut Self, node: *mut Node, signedness: Signedness) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::plain_primitive()) {
            JSBinopReduction::convert_inputs_to_number(&raw mut r);
            JSBinopReduction::convert_inputs_to_ui32(&raw mut r, signedness, Signedness::Unsigned);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                JSBinopReduction::number_op(&raw mut r),
                if matches!(signedness, Signedness::Unsigned) { Type::unsigned32() } else { Type::signed32() },
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_comparison(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::string()) {
            // If both inputs are definitely strings, perform a string comparison.
            let string_op: *const Operator;
            match Node::opcode(node) {
                IrOpcodeValue::JSLessThan => {
                    string_op = SimplifiedOperatorBuilder::string_less_than(Self::simplified(this));
                }
                IrOpcodeValue::JSGreaterThan => {
                    string_op = SimplifiedOperatorBuilder::string_less_than(Self::simplified(this));
                    JSBinopReduction::swap_inputs(&raw mut r); // a > b => b < a
                }
                IrOpcodeValue::JSLessThanOrEqual => {
                    string_op = SimplifiedOperatorBuilder::string_less_than_or_equal(Self::simplified(this));
                }
                IrOpcodeValue::JSGreaterThanOrEqual => {
                    string_op = SimplifiedOperatorBuilder::string_less_than_or_equal(Self::simplified(this));
                    JSBinopReduction::swap_inputs(&raw mut r); // a >= b => b <= a
                }
                _ => return Reducer::no_change(),
            }
            JSBinopReduction::change_to_pure_operator(&raw mut r, string_op, Type::any());
            return Reducer::changed(node);
        }
        let less_than: *const Operator;
        let less_than_or_equal: *const Operator;
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::signed32())
            || JSBinopReduction::both_inputs_are(&raw mut r, Type::unsigned32())
        {
            less_than = SimplifiedOperatorBuilder::number_less_than(Self::simplified(this));
            less_than_or_equal = SimplifiedOperatorBuilder::number_less_than_or_equal(Self::simplified(this));
        } else if JSBinopReduction::one_input_cannot_be(&raw mut r, Type::string_or_receiver())
            && JSBinopReduction::both_inputs_are(&raw mut r, Type::plain_primitive())
        {
            JSBinopReduction::convert_inputs_to_number(&raw mut r);
            less_than = SimplifiedOperatorBuilder::number_less_than(Self::simplified(this));
            less_than_or_equal = SimplifiedOperatorBuilder::number_less_than_or_equal(Self::simplified(this));
        } else if JSBinopReduction::is_string_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_string(&raw mut r);
            less_than = SimplifiedOperatorBuilder::string_less_than(Self::simplified(this));
            less_than_or_equal = SimplifiedOperatorBuilder::string_less_than_or_equal(Self::simplified(this));
        } else {
            return Reducer::no_change();
        }
        let comparison: *const Operator;
        match Node::opcode(node) {
            IrOpcodeValue::JSLessThan => {
                comparison = less_than;
            }
            IrOpcodeValue::JSGreaterThan => {
                comparison = less_than;
                JSBinopReduction::swap_inputs(&raw mut r); // a > b => b < a
            }
            IrOpcodeValue::JSLessThanOrEqual => {
                comparison = less_than_or_equal;
            }
            IrOpcodeValue::JSGreaterThanOrEqual => {
                comparison = less_than_or_equal;
                JSBinopReduction::swap_inputs(&raw mut r); // a >= b => b <= a
            }
            _ => return Reducer::no_change(),
        }
        JSBinopReduction::change_to_pure_operator(&raw mut r, comparison, Type::any())
    }

    pub unsafe fn reduce_js_equal(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::unique_name()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::is_internalized_string_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_internalized_string(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::string()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::string_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::boolean()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::receiver()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::one_input_is(&raw mut r, Type::null_or_undefined()) {
            AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
            Node::remove_input(
                node,
                if JSBinopReduction::left_input_is(&raw mut r, Type::null_or_undefined()) { 0 } else { 1 },
            );
            Node::trim_input_count(node, 1);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::object_is_undetectable(Self::simplified(this)));
            return Reducer::changed(node);
        }
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::signed32())
            || JSBinopReduction::both_inputs_are(&raw mut r, Type::unsigned32())
        {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::both_inputs_are(&raw mut r, Type::number()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::is_receiver_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_receiver(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::is_receiver_or_null_or_undefined_compare_operation(&raw mut r) {
            // Check that both inputs are Receiver, Null or Undefined.
            JSBinopReduction::check_inputs_to_receiver_or_null_or_undefined(&raw mut r);
            // If one side is known to be a detectable receiver now, we
            // can simply perform reference equality here, since this
            // known detectable receiver is going to only match itself.
            if JSBinopReduction::one_input_is(&raw mut r, Type::detectable_receiver()) {
                return JSBinopReduction::change_to_pure_operator(
                    &raw mut r,
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    Type::any(),
                );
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
                    Self::broker(this),
                    Self::jsgraph(this),
                    MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                    BranchSemantics::JS,
                    &mut rt::scoped(OptionalFn_20::from_nullopt_t(NULLOPT)).0,
                    false
                )
            );
            GraphAssembler::initialize_effect_control(
                gasm as *mut GraphAssembler,
                JSBinopReduction::effect(&raw mut r),
                JSBinopReduction::control(&raw mut r),
            );
            let lhs = TNode::<Object>::unchecked_cast(JSBinopReduction::left(&raw mut r));
            let rhs = TNode::<Object>::unchecked_cast(JSBinopReduction::right(&raw mut r));
            let mut done = rt::room!(GraphAssemblerLabel<1>);
            GraphAssembler::make_label_machine_representation(
                &raw mut done,
                gasm as *mut GraphAssembler,
                MachineRepresentation::Tagged,
            );
            let mut check_undetectable = rt::room!(GraphAssemblerLabel<1>);
            GraphAssembler::make_label_machine_representation(
                &raw mut check_undetectable,
                gasm as *mut GraphAssembler,
                MachineRepresentation::Tagged,
            );
            GraphAssembler::goto_if::<TNode<Object>>(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::reference_equal(
                    gasm,
                    lhs,
                    TNode::<Object>::from_t_node_undefined(JSGraphAssembler::undefined_constant(gasm)),
                )
                .to_node_ptr(),
                &raw mut check_undetectable,
                rhs,
            );
            GraphAssembler::goto_if::<TNode<Object>>(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::reference_equal(
                    gasm,
                    lhs,
                    TNode::<Object>::from_t_node_null(JSGraphAssembler::null_constant(gasm)),
                )
                .to_node_ptr(),
                &raw mut check_undetectable,
                rhs,
            );
            GraphAssembler::goto_if::<TNode<Object>>(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::reference_equal(
                    gasm,
                    rhs,
                    TNode::<Object>::from_t_node_undefined(JSGraphAssembler::undefined_constant(gasm)),
                )
                .to_node_ptr(),
                &raw mut check_undetectable,
                lhs,
            );
            GraphAssembler::goto_if::<TNode<Object>>(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::reference_equal(
                    gasm,
                    rhs,
                    TNode::<Object>::from_t_node_null(JSGraphAssembler::null_constant(gasm)),
                )
                .to_node_ptr(),
                &raw mut check_undetectable,
                lhs,
            );
            GraphAssembler::goto::<TNode<Boolean>>(
                gasm as *mut GraphAssembler,
                &raw mut done,
                JSGraphAssembler::reference_equal(gasm, lhs, rhs),
            );
            GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
                gasm as *mut GraphAssembler,
                &raw mut check_undetectable,
            );
            GraphAssembler::goto::<TNode<Boolean>>(
                gasm as *mut GraphAssembler,
                &raw mut done,
                JSGraphAssembler::object_is_undetectable(
                    gasm,
                    <GraphAssemblerLabel<1>>::phi_at::<Object>(&raw mut check_undetectable, 0),
                ),
            );
            GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
                gasm as *mut GraphAssembler,
                &raw mut done,
            );
            let value = <GraphAssemblerLabel<1>>::phi_at_2(&raw mut done, 0);
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
                GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
            );
            return AdvancedReducer::replace(value);
        } else if JSBinopReduction::is_string_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_string(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::string_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::is_symbol_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_symbol(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_strict_equal(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if Type::is_singleton(&JSBinopReduction::type_(&raw mut r)) {
            // Let ConstantFoldingReducer handle this.
            return Reducer::no_change();
        }
        if JSBinopReduction::left(&raw mut r) == JSBinopReduction::right(&raw mut r) {
            // x === x is always true if x != NaN
            let replacement = TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)),
                TFGraph::new_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::object_is_nan(Self::simplified(this)),
                    JSBinopReduction::left(&raw mut r),
                ),
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                replacement,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(replacement);
        }
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::unique()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::one_input_is(&raw mut r, (*this).pointer_comparable_type) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::is_internalized_string_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_internalized_string(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::string()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::string_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::is_string_or_oddball_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_string_or_oddball(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::string_or_oddball_strict_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        let mut hint = NumberOperationHint::SignedSmall;
        let mut hint_bigint = BigIntOperationHint::BigInt;
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::signed32())
            || JSBinopReduction::both_inputs_are(&raw mut r, Type::unsigned32())
        {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::get_compare_number_operation_hint(&raw mut r, &raw mut hint)
            && !matches!(hint, NumberOperationHint::NumberOrOddball | NumberOperationHint::NumberOrBoolean)
        {
            // speculative_number_equal performs implicit conversion of oddballs to
            // numbers, so me must not generate it for strict equality with respective
            // hint.
            return JSBinopReduction::change_to_speculative_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::speculative_number_equal(Self::simplified(this), hint),
                Type::boolean(),
            );
        } else if JSBinopReduction::both_inputs_are(&raw mut r, Type::number()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::get_compare_bigint_operation_hint(&raw mut r, &raw mut hint_bigint) {
            return JSBinopReduction::change_to_speculative_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::speculative_bigint_equal(Self::simplified(this), hint_bigint),
                Type::boolean(),
            );
        } else if JSBinopReduction::is_receiver_compare_operation(&raw mut r) {
            // For strict equality, it's enough to know that one input is a Receiver,
            // as a strict equality comparison with a Receiver can only yield true if
            // both sides refer to the same Receiver.
            JSBinopReduction::check_left_input_to_receiver(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::is_receiver_or_null_or_undefined_compare_operation(&raw mut r) {
            // For strict equality, it's enough to know that one input is a Receiver,
            // Null or Undefined, as a strict equality comparison with a Receiver,
            // Null or Undefined can only yield true if both sides refer to the same
            // instance.
            JSBinopReduction::check_left_input_to_receiver_or_null_or_undefined(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::is_string_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_string(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::string_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::is_symbol_compare_operation(&raw mut r) {
            // For strict equality, it's enough to know that one input is a Symbol,
            // as a strict equality comparison with a Symbol can only yield true if
            // both sides refer to the same Symbol.
            JSBinopReduction::check_left_input_to_symbol(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_name(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::name()) {
            // JSToName(x:name) => x
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_length(this: *mut Self, node: *mut Node) -> Reduction {
        let mut input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, (*(*this).type_cache).integer_or_minus_zero) {
            if input_type.is_none() || Type::max(&raw const input_type) <= 0.0 {
                input = JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr();
            } else if Type::min(&raw const input_type) >= MAX_SAFE_INTEGER {
                input = JSGraph::constant_no_hole(Self::jsgraph(this), MAX_SAFE_INTEGER);
            } else {
                if Type::min(&raw const input_type) <= 0.0 {
                    input = TFGraph::new_node_node_operator_t_node::<Union<Smi, HeapNumber>>(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_max(Self::simplified(this)),
                        JSGraph::zero_constant(Self::jsgraph(this)),
                        input,
                    );
                }
                if Type::max(&raw const input_type) > MAX_SAFE_INTEGER {
                    input = TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_min(Self::simplified(this)),
                        JSGraph::constant_no_hole(Self::jsgraph(this), MAX_SAFE_INTEGER),
                        input,
                    );
                }
            }
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_number_input(this: *mut Self, input: *mut Node) -> Reduction {
        // Try constant-folding of JSToNumber with constant inputs.
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::string()) {
            let m = HeapObjectMatcherImpl::new(input);
            if ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
                && ObjectRef::is_string(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
            {
                let mut input_value =
                    ObjectRef::as_string(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base);
                let mut number = StringRef::to_number(&raw mut input_value, Self::broker(this));
                if !number.base.base.base.base.base.has_value() {
                    return Reducer::no_change();
                }
                return AdvancedReducer::replace(JSGraph::constant_no_hole(
                    Self::jsgraph(this),
                    *optional::<f64>::value_mut(&raw mut number),
                ));
            }
        }
        if input_type.is_heap_constant() {
            let mut input_value = HeapConstantType::ref_(Type::as_heap_constant(&raw const input_type));
            let mut value = 0.0f64;
            if Maybe::<f64>::to(
                &ObjectRef::oddball_to_number(&raw const input_value.base, Self::broker(this)),
                &raw mut value,
            ) {
                return AdvancedReducer::replace(JSGraph::constant_no_hole(Self::jsgraph(this), value));
            }
        }
        if Type::is(&raw const input_type, Type::number()) {
            // JSToNumber(x:number) => x
            return Reducer::changed(input);
        }
        if Type::is(&raw const input_type, Type::undefined()) {
            // JSToNumber(undefined) => #NaN
            return AdvancedReducer::replace(JSGraph::nan_constant(Self::jsgraph(this)).to_node_ptr());
        }
        if Type::is(&raw const input_type, Type::null()) {
            // JSToNumber(null) => #0
            return AdvancedReducer::replace(JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr());
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_number(this: *mut Self, node: *mut Node) -> Reduction {
        // Try to reduce the input first.
        let input = Node::input_at(node, 0);
        let reduction = Self::reduce_js_to_number_input(this, input);
        if reduction.changed() {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                reduction.replacement(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return reduction;
        }
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::plain_primitive()) {
            AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
            Node::trim_input_count(node, 1);
            // For a plain_primitive, ToNumeric is the same as ToNumber.
            let node_type = NodeProperties::get_type(node);
            NodeProperties::set_type(
                node,
                Type::intersect(node_type, Type::number(), TFGraph::zone(Self::graph(this))),
            );
            NodeProperties::change_op(
                node,
                SimplifiedOperatorBuilder::plain_primitive_to_number(Self::simplified(this)),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_bigint(this: *mut Self, node: *mut Node) -> Reduction {
        // TODO(panq): Reduce constant inputs.
        let input = Node::input_at(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::bigint()) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return Reducer::changed(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_bigint_convert_number(this: *mut Self, node: *mut Node) -> Reduction {
        // TODO(panq): Reduce constant inputs.
        let input = Node::input_at(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::bigint()) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return Reducer::changed(input);
        } else if Type::is(&raw const input_type, Type::signed32_or_minus_zero())
            || Type::is(&raw const input_type, Type::unsigned32_or_minus_zero())
        {
            AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
            Node::trim_input_count(node, 1);
            let node_type = NodeProperties::get_type(node);
            NodeProperties::set_type(
                node,
                Type::intersect(node_type, Type::signed_bigint64(), TFGraph::zone(Self::graph(this))),
            );
            NodeProperties::change_op(
                node,
                SimplifiedOperatorBuilder::integral32_or_minus_zero_to_bigint(Self::simplified(this)),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_numeric(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::non_bigint_primitive()) {
            // ToNumeric(x:primitive\bigint) => ToNumber(x)
            NodeProperties::change_op(node, JSOperatorBuilder::to_number(Self::javascript(this)));
            let node_type = NodeProperties::get_type(node);
            NodeProperties::set_type(
                node,
                Type::intersect(node_type, Type::number(), TFGraph::zone(Self::graph(this))),
            );
            return Reducer::changed(node).followed_by(Self::reduce_js_to_number(this, node));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_string_input(this: *mut Self, input: *mut Node) -> Reduction {
        if matches!(Node::opcode(input), IrOpcodeValue::JSToString) {
            // Recursively try to reduce the input first.
            let result = Self::reduce_js_to_string(this, input);
            if result.changed() {
                return result;
            }
            // JSToString(JSToString(x)) => JSToString(x)
            return Reducer::changed(input);
        }
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::string()) {
            // JSToString(x:string) => x
            return Reducer::changed(input);
        }
        if Type::is(&raw const input_type, Type::boolean()) {
            return AdvancedReducer::replace(TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::select(
                    Self::common(this),
                    MachineRepresentation::Tagged,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                input,
                JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<InternalizedString>(FactoryBase::<Factory>::true_string::<
                        Isolate,
                    >(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    )),
                ),
                JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<InternalizedString>(FactoryBase::<Factory>::false_string::<
                        Isolate,
                    >(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    )),
                ),
            ));
        }
        if Type::is(&raw const input_type, Type::undefined()) {
            return AdvancedReducer::replace(JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<InternalizedString>(FactoryBase::<Factory>::undefined_string(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            ));
        }
        if Type::is(&raw const input_type, Type::null()) {
            return AdvancedReducer::replace(JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<InternalizedString>(
                    FactoryBase::<Factory>::null_string::<Isolate>(Self::factory(this) as *mut FactoryBase<Factory>),
                ),
            ));
        }
        if Type::is(&raw const input_type, Type::nan()) {
            return AdvancedReducer::replace(JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<InternalizedString>(FactoryBase::<Factory>::nan_string::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            ));
        }
        if Type::is(&raw const input_type, Type::number()) {
            return AdvancedReducer::replace(TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_to_string(Self::simplified(this)),
                input,
            ));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_string(this: *mut Self, node: *mut Node) -> Reduction {
        // Try to reduce the input first.
        let input = Node::input_at(node, 0);
        let reduction = Self::reduce_js_to_string_input(this, input);
        if reduction.changed() {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                reduction.replacement(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return reduction;
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_object(this: *mut Self, node: *mut Node) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 0);
        let receiver_type = NodeProperties::get_type(receiver);
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        if Type::is(&raw const receiver_type, Type::receiver()) {
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, receiver, effect, control);
            return AdvancedReducer::replace(receiver);
        }
        // Check whether {receiver} is a spec object.
        let check = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_receiver(Self::simplified(this)),
            receiver,
        );
        let branch = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        let etrue = effect;
        let rtrue = receiver;
        let mut if_false = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        let mut efalse = effect;
        // Convert {receiver} using the ToObjectStub.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToObject);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            Operator::properties(Node::op(node)),
            StubCallMode::CallCodeObject,
        );
        if_false = TFGraph::new_node_node_node_node_14(
            Self::graph(this),
            CommonOperatorBuilder::call(Self::common(this), call_descriptor),
            JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<Code>(callable.code()),
            ),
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
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if Type::maybe(&raw const receiver_type, Type::null_or_undefined())
            && NodeProperties::is_exceptional_call(node, &raw mut on_exception)
        {
            NodeProperties::replace_control_input(on_exception, if_false, 0);
            NodeProperties::replace_effect_input(on_exception, efalse, 0);
            if_false = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                if_false,
            );
            AdvancedReducer::revisit(this as *mut AdvancedReducer, on_exception);
        }
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            if_true,
            if_false,
        );
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            etrue,
            efalse,
            control,
        );
        // Morph the {node} into an appropriate Phi.
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, node, effect, control);
        Node::replace_input(node, 0, rtrue);
        Node::replace_input(node, 1, rfalse);
        Node::replace_input(node, 2, control);
        Node::trim_input_count(node, 3);
        NodeProperties::change_op(
            node,
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
        );
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_load_named(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSLoadNamedNode::new(node);
        let receiver = n.object().to_node_ptr();
        let receiver_type = NodeProperties::get_type(receiver);
        let name = NamedAccess::name(named_access_of(Node::op(node)));
        let length_str = JSHeapBroker::length_string(Self::broker(this)).base.base;
        // Optimize "length" property of strings.
        if ObjectRef::equals(&raw const name.base.base, length_str.base.base)
            && Type::is(&raw const receiver_type, Type::string())
        {
            let value = TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
                receiver,
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_has_in_prototype_chain(this: *mut Self, node: *mut Node) -> Reduction {
        let mut value = NodeProperties::get_value_input(node, 0);
        let value_type = NodeProperties::get_type(value);
        let prototype = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        // If {value} cannot be a receiver, then it cannot have {prototype} in
        // it's prototype chain (all Primitive values have a null prototype).
        if Type::is(&raw const value_type, Type::primitive()) {
            value = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
            return AdvancedReducer::replace(value);
        }
        let check0 = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
            value,
        );
        let branch0 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
            check0,
            control,
        );
        let if_true0 = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch0,
        );
        let etrue0 = effect;
        let vtrue0 = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch0,
        );
        // Loop through the {value}s prototype chain looking for the {prototype}.
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
            control,
            control,
        );
        let loop_ = control;
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            effect,
            effect,
            loop_,
        );
        let eloop = effect;
        let terminate = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::terminate(Self::common(this)),
            eloop,
            loop_,
        );
        AdvancedReducer::merge_control_to_end(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            terminate,
        );
        value = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            value,
            value,
            loop_,
        );
        let vloop = value;
        NodeProperties::set_type(vloop, Type::non_internal());
        // Load the {value} map and instance type.
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            ),
            value,
            effect,
            control,
        );
        let value_map = effect;
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_map_instance_type()),
            value_map,
            effect,
            control,
        );
        let value_instance_type = effect;
        // Check if the {value} is a special receiver, because for special
        // receivers, i.e. proxies or API values that need access checks,
        // we have to use the %HasInPrototypeChain runtime function instead.
        let check1 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_less_than_or_equal(Self::simplified(this)),
            value_instance_type,
            JSGraph::constant_no_hole(Self::jsgraph(this), instance_types::LAST_SPECIAL_RECEIVER_TYPE as f64),
        );
        let branch1 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
            check1,
            control,
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch1,
        );
        let mut if_true1 = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch1,
        );
        let etrue1 = effect;
        // Check if the {value} is not a receiver at all.
        let check10 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
            value_instance_type,
            JSGraph::constant_no_hole(Self::jsgraph(this), instance_types::FIRST_JS_RECEIVER_TYPE as f64),
        );
        let branch10 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
            check10,
            if_true1,
        );
        // A primitive value cannot match the {prototype} we're looking for.
        if_true1 = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch10,
        );
        let vtrue1 = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        let mut if_false1 = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch10,
        );
        let mut efalse1 = etrue1;
        // Slow path, need to call the %HasInPrototypeChain runtime function.
        if_false1 = TFGraph::new_node_node_node_node_14(
            Self::graph(this),
            JSOperatorBuilder::call_runtime(Self::javascript(this), FunctionId::HasInPrototypeChain),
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
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::is_exceptional_call(node, &raw mut on_exception) {
            NodeProperties::replace_control_input(on_exception, vfalse1, 0);
            NodeProperties::replace_effect_input(on_exception, efalse1, 0);
            if_false1 = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                vfalse1,
            );
            AdvancedReducer::revisit(this as *mut AdvancedReducer, on_exception);
        }
        // Load the {value} prototype.
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_map_prototype()),
            value_map,
            effect,
            control,
        );
        let value_prototype = effect;
        // Check if we reached the end of {value}s prototype chain.
        let check2 = TFGraph::new_node::<Null>(
            Self::graph(this),
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            value_prototype,
            JSGraph::null_constant(Self::jsgraph(this)),
        );
        let branch2 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check2,
            control,
        );
        let if_true2 = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch2,
        );
        let etrue2 = effect;
        let vtrue2 = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch2,
        );
        // Check if we reached the {prototype}.
        let check3 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            value_prototype,
            prototype,
        );
        let branch3 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check3,
            control,
        );
        let if_true3 = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch3,
        );
        let etrue3 = effect;
        let vtrue3 = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch3,
        );
        // Close the loop.
        Node::replace_input(vloop, 1, value_prototype);
        Node::replace_input(eloop, 1, effect);
        Node::replace_input(loop_, 1, control);
        control = TFGraph::new_node_node_node_node_15(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 5),
            if_true0,
            if_true1,
            if_true2,
            if_true3,
            if_false1,
        );
        effect = TFGraph::new_node_node_node_node_14(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 5),
            etrue0,
            etrue1,
            etrue2,
            etrue3,
            efalse1,
            control,
        );
        // Morph the {node} into an appropriate Phi.
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, node, effect, control);
        Node::replace_input(node, 0, vtrue0);
        Node::replace_input(node, 1, vtrue1);
        Node::replace_input(node, 2, vtrue2);
        Node::replace_input(node, 3, vtrue3);
        Node::replace_input(node, 4, vfalse1);
        Node::replace_input(node, 5, control);
        Node::trim_input_count(node, 6);
        NodeProperties::change_op(
            node,
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 5),
        );
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_ordinary_has_instance(this: *mut Self, node: *mut Node) -> Reduction {
        let constructor = NodeProperties::get_value_input(node, 0);
        let constructor_type = NodeProperties::get_type(constructor);
        let object = NodeProperties::get_value_input(node, 1);
        let object_type = NodeProperties::get_type(object);
        // Check if the {constructor} cannot be callable.
        // See ES6 section 7.3.19 OrdinaryHasInstance ( C, O ) step 1.
        if !Type::maybe(&raw const constructor_type, Type::callable()) {
            let value = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        // If the {constructor} cannot be a JSBoundFunction and then {object}
        // cannot be a JSReceiver, then this can be constant-folded to false.
        // See ES6 section 7.3.19 OrdinaryHasInstance ( C, O ) step 2 and 3.
        if !Type::maybe(&raw const object_type, Type::receiver())
            && !Type::maybe(&raw const constructor_type, Type::bound_function())
        {
            let value = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_has_context_extension(this: *mut Self, node: *mut Node) -> Reduction {
        let depth = *op_parameter::<usize, OpEqualTo<usize>, OpHash<usize>>(Node::op(node));
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut context = TNode::<Context>::unchecked_cast(NodeProperties::get_context_input(node));
        let control = NodeProperties::get_control_input(node, 0);
        rt::object!(
            gasm = JSGraphAssembler::construct(
                Self::broker(this),
                (*this).jsgraph,
                MachineGraph::zone((*this).jsgraph as *const MachineGraph),
                BranchSemantics::JS,
                &mut rt::scoped(OptionalFn_20::from_nullopt_t(NULLOPT)).0,
                false
            )
        );
        GraphAssembler::initialize_effect_control(gasm as *mut GraphAssembler, effect, control);
        for _ in 0..depth {
            context = JSGraphAssembler::load_field::<Context>(
                gasm,
                &AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize),
                TNode::<HeapObject>::from_t_node_context(context),
            );
        }
        let scope_info = JSGraphAssembler::load_field::<ScopeInfo>(
            gasm,
            &AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize),
            TNode::<HeapObject>::from_t_node_context(context),
        );
        let scope_info_flags = JSGraphAssembler::enter_machine_graph::<Word32T, Word32T>(
            gasm,
            JSGraphAssembler::load_field::<Word32T>(
                gasm,
                &AccessBuilder::for_scope_info_flags(),
                TNode::<HeapObject>::from_t_node_scope_info(scope_info),
            ),
            UseInfo::truncating_word32(),
        );
        let flags_masked = GraphAssembler::word32_and(
            gasm as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(scope_info_flags),
            SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                gasm as *mut GraphAssembler,
                BitFieldBool25::MASK_BOOL,
            )),
        );
        let no_extension = TNode::<Word32T>::from_t_node(GraphAssembler::word32_equal(
            gasm as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(flags_masked),
            SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                gasm as *mut GraphAssembler,
                0,
            )),
        ));
        let has_extension = TNode::<Word32T>::from_t_node(GraphAssembler::word32_equal(
            gasm as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(no_extension),
            SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                gasm as *mut GraphAssembler,
                0,
            )),
        ));
        let has_extension_boolean = JSGraphAssembler::exit_machine_graph::<Word32T, Boolean>(
            gasm,
            has_extension,
            MachineRepresentation::Bit,
            Type::boolean(),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            has_extension_boolean.to_node_ptr(),
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
        );
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_load_context_no_cell(this: *mut Self, node: *mut Node) -> Reduction {
        let access = context_access_of(Node::op(node));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut context = NodeProperties::get_context_input(node);
        let control = NodeProperties::get_control_input(node, 0);
        let mut i: usize = 0;
        while i < (*access).depth() {
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize),
                ),
                context,
                effect,
                control,
            );
            context = effect;
            i += 1;
        }
        Node::replace_input(node, 0, context);
        Node::replace_input(node, 1, effect);
        NodeProperties::change_op(
            node,
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_context_slot((*access).index()),
            ),
        );
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_load_context(this: *mut Self, node: *mut Node) -> Reduction {
        let access = context_access_of(Node::op(node));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        rt::object!(
            gasm = JSGraphAssembler::construct(
                Self::broker(this),
                Self::jsgraph(this),
                MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                BranchSemantics::JS,
                &mut rt::scoped(OptionalFn_20::from_nullopt_t(NULLOPT)).0,
                false
            )
        );
        GraphAssembler::initialize_effect_control(gasm as *mut GraphAssembler, effect, control);
        let mut context = TNode::<Context>::unchecked_cast(NodeProperties::get_context_input(node));
        let mut i: usize = 0;
        while i < (*access).depth() {
            context = JSGraphAssembler::load_field::<Context>(
                gasm,
                &AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize),
                TNode::<HeapObject>::from_t_node_context(context),
            );
            i += 1;
        }
        let mut value = JSGraphAssembler::load_field::<Object>(
            gasm,
            &AccessBuilder::for_context_slot((*access).index()),
            TNode::<HeapObject>::from_t_node_context(context),
        );
        let result: TNode<Object> = {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<Object, Boolean>);
            rt::temp!(t_2, function_2<TNode<Object>>);
            rt::temp!(t_3, function_2<TNode<Object>>);
            JSGraphAssembler::select_if::<Object>(t.p(), gasm, JSGraphAssembler::object_is_smi(gasm, value));
            JSGraphAssemblerIfBuilder1::<Object, Boolean>::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                JSGraphAssemblerIfBuilder1::<Object, Boolean>::else_(
                    JSGraphAssemblerIfBuilder1::<Object, Boolean>::then(t.live(), {
                        function_2::<TNode<Object>>::construct::<JSTypedLoweringReduceJSLoadContextClosure_2>(
                            t_2.p(),
                            JSTypedLoweringReduceJSLoadContextClosure_2 { value: &raw mut value },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<Object>>::construct::<JSTypedLoweringReduceJSLoadContextClosure_3>(
                            t_3.p(),
                            JSTypedLoweringReduceJSLoadContextClosure_3 { gasm, value: &raw mut value },
                        );
                        t_3.live()
                    },
                ),
            )
        };
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            result.to_node_ptr(),
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
        );
        Reducer::changed(node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringReduceJSLoadContextClosure_2 {
    pub value: *mut TNode<Object>,
}

impl JSTypedLoweringReduceJSLoadContextClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { *(*this).value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringReduceJSLoadContextClosure_3 {
    pub gasm: *mut JSGraphAssembler,
    pub value: *mut TNode<Object>,
}

impl JSTypedLoweringReduceJSLoadContextClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let value_map = JSGraphAssembler::load_map(
            (*this).gasm,
            TNode::<HeapObject>::unchecked_cast((*(*this).value).to_node_ptr()),
        );
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<Object, Boolean>);
            rt::temp!(t_2, function_2<TNode<Object>>);
            rt::temp!(t_3, function_2<TNode<Object>>);
            JSGraphAssembler::select_if::<Object>(
                t.p(),
                (*this).gasm,
                JSGraphAssembler::is_context_cell_map((*this).gasm, TNode::<Object>::from_t_node_map(value_map)),
            );
            JSGraphAssemblerIfBuilder1::<Object, Boolean>::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                JSGraphAssemblerIfBuilder1::<Object, Boolean>::expect_false(JSGraphAssemblerIfBuilder1::<
                    Object,
                    Boolean,
                >::else_(
                    JSGraphAssemblerIfBuilder1::<Object, Boolean>::then(t.live(), {
                        function_2::<TNode<Object>>::construct::<JSTypedLoweringReduceJSLoadContextClosure_4>(
                            t_2.p(),
                            JSTypedLoweringReduceJSLoadContextClosure_4 { value: (*this).value, gasm: (*this).gasm },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<Object>>::construct::<JSTypedLoweringReduceJSLoadContextClosure_6>(
                            t_3.p(),
                            JSTypedLoweringReduceJSLoadContextClosure_6 { value: (*this).value },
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
pub struct JSTypedLoweringReduceJSLoadContextClosure_4 {
    pub value: *mut TNode<Object>,
    pub gasm: *mut JSGraphAssembler,
}

impl JSTypedLoweringReduceJSLoadContextClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let mut heap_value = TNode::<HeapObject>::unchecked_cast((*(*this).value).to_node_ptr());
        let mut state =
            JSGraphAssembler::load_field::<Int32T>((*this).gasm, &AccessBuilder::for_context_cell_state(), heap_value);
        const { assert!(ContextCellState::Const as i32 == 0) };
        const { assert!(ContextCellState::Smi as i32 == 1) };
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<Object, Word32T>);
            rt::temp!(t_2, function_2<TNode<Object>>);
            rt::temp!(t_3, function_2<TNode<Object>>);
            JSGraphAssembler::machine_select_if::<Object>(
                t.p(),
                (*this).gasm,
                TNode::<Word32T>::from_t_node(GraphAssembler::int32_less_than_or_equal(
                    (*this).gasm as *mut GraphAssembler,
                    SloppyTNode::<Int32T>::from_t_node(state),
                    SloppyTNode::<Int32T>::new(GraphAssembler::int32_constant(
                        (*this).gasm as *mut GraphAssembler,
                        ContextCellState::Smi as i32,
                    )),
                )),
            );
            JSGraphAssemblerIfBuilder1::<Object, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                JSGraphAssemblerIfBuilder1::<Object, Word32T>::else_(
                    JSGraphAssemblerIfBuilder1::<Object, Word32T>::then(t.live(), {
                        function_2::<TNode<Object>>::construct::<JSTypedLoweringReduceJSLoadContextClosure_5>(
                            t_2.p(),
                            JSTypedLoweringReduceJSLoadContextClosure_5 {
                                gasm: (*this).gasm,
                                heap_value: &raw mut heap_value,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<Object>>::construct::<JSTypedLoweringReduceJSLoadContextClosure>(
                            t_3.p(),
                            JSTypedLoweringReduceJSLoadContextClosure {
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
pub struct JSTypedLoweringReduceJSLoadContextClosure_5 {
    pub gasm: *mut JSGraphAssembler,
    pub heap_value: *mut TNode<HeapObject>,
}

impl JSTypedLoweringReduceJSLoadContextClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        JSGraphAssembler::load_field::<Object>(
            (*this).gasm,
            &AccessBuilder::for_context_cell_tagged_value(),
            *(*this).heap_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringReduceJSLoadContextClosure {
    pub gasm: *mut JSGraphAssembler,
    pub state: *mut TNode<Int32T>,
    pub heap_value: *mut TNode<HeapObject>,
}

impl JSTypedLoweringReduceJSLoadContextClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        rt::temp!(t, JSGraphAssemblerIfBuilder1<Object, Word32T>);
        rt::temp!(t_2, function_2<TNode<Object>>);
        rt::temp!(t_3, function_2<TNode<Object>>);
        JSGraphAssembler::machine_select_if::<Object>(
            t.p(),
            (*this).gasm,
            TNode::<Word32T>::from_t_node(GraphAssembler::word32_equal(
                (*this).gasm as *mut GraphAssembler,
                SloppyTNode::<Word32T>::from_t_node_2::<Int32T>(*(*this).state),
                SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                    (*this).gasm as *mut GraphAssembler,
                    ContextCellState::Int32 as i32,
                )),
            )),
        );
        JSGraphAssemblerIfBuilder1::<Object, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
            JSGraphAssemblerIfBuilder1::<Object, Word32T>::else_(
                JSGraphAssemblerIfBuilder1::<Object, Word32T>::then(t.live(), {
                    function_2::<TNode<Object>>::construct::<JSTypedLoweringReduceJSLoadContextClosure_7>(
                        t_2.p(),
                        JSTypedLoweringReduceJSLoadContextClosure_7 {
                            gasm: (*this).gasm,
                            heap_value: (*this).heap_value,
                        },
                    );
                    t_2.live()
                }),
                {
                    function_2::<TNode<Object>>::construct::<JSTypedLoweringReduceJSLoadContextClosure_8>(
                        t_3.p(),
                        JSTypedLoweringReduceJSLoadContextClosure_8 {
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
pub struct JSTypedLoweringReduceJSLoadContextClosure_7 {
    pub gasm: *mut JSGraphAssembler,
    pub heap_value: *mut TNode<HeapObject>,
}

impl JSTypedLoweringReduceJSLoadContextClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::load_field::<Union<Smi, HeapNumber>>(
            (*this).gasm,
            &AccessBuilder::for_context_cell_int32_value(),
            *(*this).heap_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringReduceJSLoadContextClosure_8 {
    pub gasm: *mut JSGraphAssembler,
    pub heap_value: *mut TNode<HeapObject>,
}

impl JSTypedLoweringReduceJSLoadContextClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::load_field::<Union<Smi, HeapNumber>>(
            (*this).gasm,
            &AccessBuilder::for_context_cell_float64_value(),
            *(*this).heap_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringReduceJSLoadContextClosure_6 {
    pub value: *mut TNode<Object>,
}

impl JSTypedLoweringReduceJSLoadContextClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { *(*this).value }
}

impl Call<TNode<Object>, 0> for JSTypedLoweringReduceJSLoadContextClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { JSTypedLoweringReduceJSLoadContextClosure_2::call(this) }
}

impl Call<TNode<Object>, 0> for JSTypedLoweringReduceJSLoadContextClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { JSTypedLoweringReduceJSLoadContextClosure_3::call(this) }
}

impl Call<TNode<Object>, 0> for JSTypedLoweringReduceJSLoadContextClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { JSTypedLoweringReduceJSLoadContextClosure_4::call(this) }
}

impl Call<TNode<Object>, 0> for JSTypedLoweringReduceJSLoadContextClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { JSTypedLoweringReduceJSLoadContextClosure_5::call(this) }
}

impl Call<TNode<Object>, 0> for JSTypedLoweringReduceJSLoadContextClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { JSTypedLoweringReduceJSLoadContextClosure::call(this) }
}

impl Call<TNodeNumber, 0> for JSTypedLoweringReduceJSLoadContextClosure_7 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber { JSTypedLoweringReduceJSLoadContextClosure_7::call(this) }
}

impl Call<TNodeNumber, 0> for JSTypedLoweringReduceJSLoadContextClosure_8 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber { JSTypedLoweringReduceJSLoadContextClosure_8::call(this) }
}

impl Call<TNode<Object>, 0> for JSTypedLoweringReduceJSLoadContextClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { JSTypedLoweringReduceJSLoadContextClosure_6::call(this) }
}

impl JSTypedLowering {
    pub unsafe fn reduce_js_store_context_no_cell(this: *mut Self, node: *mut Node) -> Reduction {
        let access = context_access_of(Node::op(node));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut context = NodeProperties::get_context_input(node);
        let control = NodeProperties::get_control_input(node, 0);
        let value = NodeProperties::get_value_input(node, 0);
        let mut i: usize = 0;
        while i < (*access).depth() {
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize),
                ),
                context,
                effect,
                control,
            );
            context = effect;
            i += 1;
        }
        Node::replace_input(node, 0, context);
        Node::replace_input(node, 1, value);
        Node::replace_input(node, 2, effect);
        NodeProperties::change_op(
            node,
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_context_slot((*access).index()),
                true,
            ),
        );
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_store_context(this: *mut Self, node: *mut Node) -> Reduction {
        let access = context_access_of(Node::op(node));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let mut frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        rt::object!(
            gasm = JSGraphAssembler::construct(
                Self::broker(this),
                Self::jsgraph(this),
                MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                BranchSemantics::JS,
                &mut rt::scoped(OptionalFn_20::from_nullopt_t(NULLOPT)).0,
                false
            )
        );
        GraphAssembler::initialize_effect_control(gasm as *mut GraphAssembler, effect, control);
        let mut context = TNode::<Context>::unchecked_cast(NodeProperties::get_context_input(node));
        let mut i: usize = 0;
        while i < (*access).depth() {
            context = JSGraphAssembler::load_field::<Context>(
                gasm,
                &AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize),
                TNode::<HeapObject>::from_t_node_context(context),
            );
            i += 1;
        }
        let mut old_value = JSGraphAssembler::load_field::<Object>(
            gasm,
            &AccessBuilder::for_context_slot((*access).index()),
            TNode::<HeapObject>::from_t_node_context(context),
        );
        let mut new_value = TNode::<Object>::unchecked_cast(NodeProperties::get_value_input(node, 0));
        {
            rt::temp!(t, IfBuilder0);
            rt::temp!(t_2, function_6);
            rt::temp!(t_3, function_6);
            JSGraphAssembler::if_(t.p(), gasm, JSGraphAssembler::object_is_smi(gasm, old_value));
            IfBuilder0::else_(
                IfBuilder0::then(t.live(), {
                    function_6::construct::<JSTypedLoweringReduceJSStoreContextClosure>(
                        t_2.p(),
                        JSTypedLoweringReduceJSStoreContextClosure {
                            gasm,
                            access,
                            context: &raw mut context,
                            new_value: &raw mut new_value,
                        },
                    );
                    t_2.live()
                }),
                {
                    function_6::construct::<JSTypedLoweringReduceJSStoreContextClosure_2>(
                        t_3.p(),
                        JSTypedLoweringReduceJSStoreContextClosure_2 {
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
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
        );
        Reducer::changed(node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringReduceJSStoreContextClosure {
    pub gasm: *mut JSGraphAssembler,
    pub access: *const ContextAccess,
    pub context: *mut TNode<Context>,
    pub new_value: *mut TNode<Object>,
}

impl JSTypedLoweringReduceJSStoreContextClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        JSGraphAssembler::store_field(
            (*this).gasm,
            &AccessBuilder::for_context_slot((*(*this).access).index()),
            (*(*this).context).to_node_ptr(),
            (*(*this).new_value).to_node_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringReduceJSStoreContextClosure_2 {
    pub gasm: *mut JSGraphAssembler,
    pub old_value: *mut TNode<Object>,
    pub context: *mut TNode<Context>,
    pub new_value: *mut TNode<Object>,
    pub access: *const ContextAccess,
    pub frame_state: *mut FrameState,
}

impl JSTypedLoweringReduceJSStoreContextClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let old_value_map = JSGraphAssembler::load_map(
            (*this).gasm,
            TNode::<HeapObject>::unchecked_cast((*(*this).old_value).to_node_ptr()),
        );
        {
            rt::temp!(t, IfBuilder0);
            rt::temp!(t_2, function_6);
            rt::temp!(t_3, function_6);
            JSGraphAssembler::if_(
                t.p(),
                (*this).gasm,
                JSGraphAssembler::is_context_cell_map((*this).gasm, TNode::<Object>::from_t_node_map(old_value_map)),
            );
            IfBuilder0::expect_false(IfBuilder0::else_(
                IfBuilder0::then(t.live(), {
                    function_6::construct::<JSTypedLoweringReduceJSStoreContextClosure_3>(
                        t_2.p(),
                        JSTypedLoweringReduceJSStoreContextClosure_3 {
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
                    function_6::construct::<JSTypedLoweringReduceJSStoreContextClosure_4>(
                        t_3.p(),
                        JSTypedLoweringReduceJSStoreContextClosure_4 {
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
pub struct JSTypedLoweringReduceJSStoreContextClosure_3 {
    pub gasm: *mut JSGraphAssembler,
    pub context: *mut TNode<Context>,
    pub new_value: *mut TNode<Object>,
    pub access: *const ContextAccess,
    pub frame_state: *mut FrameState,
}

impl JSTypedLoweringReduceJSStoreContextClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        JSGraphAssembler::detach_context_cell(
            (*this).gasm,
            TNode::<Object>::from_t_node_context(*(*this).context),
            *(*this).new_value,
            (*(*this).access).index() as i32,
            *(*this).frame_state,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringReduceJSStoreContextClosure_4 {
    pub gasm: *mut JSGraphAssembler,
    pub access: *const ContextAccess,
    pub context: *mut TNode<Context>,
    pub new_value: *mut TNode<Object>,
}

impl JSTypedLoweringReduceJSStoreContextClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        JSGraphAssembler::store_field(
            (*this).gasm,
            &AccessBuilder::for_context_slot((*(*this).access).index()),
            (*(*this).context).to_node_ptr(),
            (*(*this).new_value).to_node_ptr(),
        );
    }
}

impl roundtrip_command::Call for JSTypedLoweringReduceJSStoreContextClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { JSTypedLoweringReduceJSStoreContextClosure::call(this) }
}

impl roundtrip_command::Call for JSTypedLoweringReduceJSStoreContextClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { JSTypedLoweringReduceJSStoreContextClosure_2::call(this) }
}

impl roundtrip_command::Call for JSTypedLoweringReduceJSStoreContextClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { JSTypedLoweringReduceJSStoreContextClosure_3::call(this) }
}

impl roundtrip_command::Call for JSTypedLoweringReduceJSStoreContextClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { JSTypedLoweringReduceJSStoreContextClosure_4::call(this) }
}

impl JSTypedLowering {
    /// Helper for reduce_js_load_module and reduce_js_store_module.
    pub unsafe fn build_get_module_cell(this: *mut Self, node: *mut Node) -> *mut Node {
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let cell_index = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node));
        let module = NodeProperties::get_value_input(node, 0);
        let module_type = NodeProperties::get_type(module);
        if module_type.is_heap_constant() {
            let module_constant = ObjectRef::as_source_text_module(
                &HeapConstantType::ref_(Type::as_heap_constant(&raw const module_type)).base,
            );
            let cell_constant =
                SourceTextModuleRef::get_cell(&raw const module_constant, Self::broker(this), cell_index);
            if cell_constant.has_value() {
                return JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    cell_constant.deref().base.base,
                    Self::broker(this),
                );
            }
        }
        let field_access: FieldAccess;
        let index: i32;
        if matches!(SourceTextModuleDescriptor::get_cell_index_kind(cell_index), CellIndexKind::Export) {
            field_access = AccessBuilder::for_module_regular_exports();
            index = cell_index.wrapping_sub(1);
        } else {
            field_access = AccessBuilder::for_module_regular_imports();
            index = cell_index.wrapping_neg().wrapping_sub(1);
        }
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &raw const field_access),
            module,
            effect,
            control,
        );
        let array = effect;
        TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_fixed_array_slot(index as usize, WriteBarrierKind::FullWriteBarrier),
            ),
            array,
            effect,
            control,
        )
    }

    pub unsafe fn reduce_js_load_module(this: *mut Self, node: *mut Node) -> Reduction {
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let cell = Self::build_get_module_cell(this, node);
        if Operator::effect_output_count(Node::op(cell)) > 0 {
            effect = cell;
        }
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_cell_value()),
            cell,
            effect,
            control,
        );
        let value = effect;
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
        Reducer::changed(value)
    }

    pub unsafe fn reduce_js_store_module(this: *mut Self, node: *mut Node) -> Reduction {
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let cell = Self::build_get_module_cell(this, node);
        if Operator::effect_output_count(Node::op(cell)) > 0 {
            effect = cell;
        }
        effect = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(Self::simplified(this), &AccessBuilder::for_cell_value(), true),
            cell,
            value,
            effect,
            control,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, effect, effect, control);
        Reducer::changed(value)
    }
}

pub unsafe fn reduce_builtin(
    jsgraph: *mut JSGraph,
    node: *mut Node,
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

    let target = Node::input_at(node, JSCallOrConstructNode::target_index());
    // Unify representations between construct and call nodes. For construct
    // nodes, the receiver is undefined. For call nodes, the new_target is
    // undefined.
    let zone = MachineGraph::zone(jsgraph as *const MachineGraph);
    let new_target: *mut Node;
    if matches!(Node::opcode(node), IrOpcodeValue::JSConstruct) {
        new_target =
            JSConstructNodeBaseVtable::<1004>::new_target(&JSConstructNodeBaseVtable::<1004>::new(node)).to_node_ptr();
        Node::replace_input(
            node,
            JSConstructNodeBaseVtable::<1004>::new_target_index(),
            JSGraph::undefined_constant(jsgraph).to_node_ptr(),
        );
        Node::remove_input(
            node,
            JSCallOrConstructNode::feedback_vector_index(&JSConstructNodeBaseVtable::<1004>::new(node).base),
        );
    } else {
        new_target = JSGraph::undefined_constant(jsgraph).to_node_ptr();
        Node::remove_input(
            node,
            JSCallOrConstructNode::feedback_vector_index(&JSCallNodeBaseVtable::<997>::new(node).base),
        );
    }
    // CPP builtins are implemented in C++, and we can inline it.
    // CPP builtins create a builtin exit frame.
    let has_builtin_exit_frame = true;
    let stub = JSGraph::c_entry_stub_constant(jsgraph, 1, ArgvMode::Stack, has_builtin_exit_frame);
    Node::replace_input(node, 0, stub);
    let argc = arity.wrapping_add(BuiltinArguments::NUM_EXTRA_ARGS_WITH_RECEIVER);
    let argc_node = JSGraph::constant_no_hole(jsgraph, argc as f64);
    const { assert!(BuiltinArguments::NEW_TARGET_INDEX == 0) };
    const { assert!(BuiltinArguments::TARGET_INDEX == 1) };
    Node::insert_input(node, zone, 1, new_target);
    Node::insert_input(node, zone, 2, target);
    Node::insert_input(node, zone, 3, argc_node);
    // No padding required.
    const { assert!(BuiltinArguments::NUM_EXTRA_ARGS == 3) };
    let mut cursor =
        arity.wrapping_add(REDUCE_BUILTIN_STUB).wrapping_add(BuiltinArguments::NUM_EXTRA_ARGS_WITH_RECEIVER);
    let entry = Builtins::CppEntryOf(builtin);
    let entry_ref = ExternalReference::create_usize(entry, ExternalReferenceType::BUILTIN_CALL);
    let entry_node = MachineGraph::external_constant(jsgraph as *mut MachineGraph, entry_ref);
    Node::insert_input(node, zone, cursor, entry_node);
    cursor = cursor.wrapping_add(1);
    Node::insert_input(node, zone, cursor, argc_node);
    cursor = cursor.wrapping_add(1);
    let debug_name = Builtins::name(builtin);
    let properties = Operator::properties(Node::op(node));
    let call_descriptor = Linkage::get_cpp_builtin_call_descriptor(zone, argc, debug_name, properties, flags);
    NodeProperties::change_op(
        node,
        CommonOperatorBuilder::call(MachineGraph::common(jsgraph as *const MachineGraph), call_descriptor),
    );
}

pub const REDUCE_BUILTIN_STUB: i32 = 1;

impl JSTypedLowering {
    pub unsafe fn reduce_js_construct_forward_varargs(this: *mut Self, node: *mut Node) -> Reduction {
        let p = *construct_forward_varargs_parameters_of(Node::op(node));
        let arity = p.arity().wrapping_sub(2) as i32;
        let start_index = p.start_index() as i32;
        let target = NodeProperties::get_value_input(node, 0);
        let target_type = NodeProperties::get_type(target);
        // Check if {target} is a JSFunction.
        if target_type.is_heap_constant()
            && ObjectRef::is_js_function(&HeapConstantType::ref_(Type::as_heap_constant(&raw const target_type)).base)
        {
            // Only optimize [[Construct]] here if {function} is a Constructor.
            let function =
                ObjectRef::as_js_function(&HeapConstantType::ref_(Type::as_heap_constant(&raw const target_type)).base);
            if !MapRef::is_constructor(&HeapObjectRef::map(&raw const function.base.base.base, Self::broker(this))) {
                return Reducer::no_change();
            }
            // Patch {node} to an indirect call via construct_function_forward_varargs.
            let callable = CodeFactory::construct_function_forward_varargs(Self::isolate(this));
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                0,
                JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<Code>(callable.code()),
                ),
            );
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                3,
                JSGraph::constant_no_hole(Self::jsgraph(this), js_parameter_count(arity) as f64),
            );
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                4,
                JSGraph::constant_no_hole(Self::jsgraph(this), start_index as f64),
            );
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                5,
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            NodeProperties::change_op(
                node,
                CommonOperatorBuilder::call(
                    Self::common(this),
                    Linkage::get_stub_call_descriptor(
                        TFGraph::zone(Self::graph(this)),
                        &callable.descriptor(),
                        arity.wrapping_add(1),
                        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                            CallDescriptorFlag::NeedsFrameState,
                        ),
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        StubCallMode::CallCodeObject,
                    ),
                ),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_construct(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSConstructNodeBaseVtable::<1004>::new(node);
        let p = JSConstructNodeBaseVtable::<1004>::parameters(&raw const n);
        let arity = ConstructParameters::arity_without_implicit_args(p);
        let target = JSConstructNodeBaseVtable::<1004>::target(&raw const n).to_node_ptr();
        let target_type = NodeProperties::get_type(target);
        // Check if {target} is a known JSFunction.
        if target_type.is_heap_constant()
            && ObjectRef::is_js_function(&HeapConstantType::ref_(Type::as_heap_constant(&raw const target_type)).base)
        {
            let function =
                ObjectRef::as_js_function(&HeapConstantType::ref_(Type::as_heap_constant(&raw const target_type)).base);
            // Only optimize [[Construct]] here if {function} is a Constructor.
            if !MapRef::is_constructor(&HeapObjectRef::map(&raw const function.base.base.base, Self::broker(this))) {
                return Reducer::no_change();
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
            Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                0,
                JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<Code>(callable.code()),
                ),
            );
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                3,
                JSGraph::constant_no_hole(Self::jsgraph(this), js_parameter_count(arity) as f64),
            );
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                4,
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            NodeProperties::change_op(
                node,
                CommonOperatorBuilder::call(
                    Self::common(this),
                    Linkage::get_stub_call_descriptor(
                        TFGraph::zone(Self::graph(this)),
                        &callable.descriptor(),
                        1i32.wrapping_add(arity),
                        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                            CallDescriptorFlag::NeedsFrameState,
                        ),
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        StubCallMode::CallCodeObject,
                    ),
                ),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_call_forward_varargs(this: *mut Self, node: *mut Node) -> Reduction {
        let p = *call_forward_varargs_parameters_of(Node::op(node));
        let arity = p.arity().wrapping_sub(2) as i32;
        let start_index = p.start_index() as i32;
        let target = NodeProperties::get_value_input(node, 0);
        let target_type = NodeProperties::get_type(target);
        // Check if {target} is a directly callable JSFunction.
        if Type::is(&raw const target_type, Type::callable_function()) {
            // Compute flags for the call.
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            // Patch {node} to an indirect call via call_function_forward_varargs.
            let callable = CodeFactory::call_function_forward_varargs(Self::isolate(this));
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                0,
                JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<Code>(callable.code()),
                ),
            );
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                2,
                JSGraph::constant_no_hole(Self::jsgraph(this), js_parameter_count(arity) as f64),
            );
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                3,
                JSGraph::constant_no_hole(Self::jsgraph(this), start_index as f64),
            );
            NodeProperties::change_op(
                node,
                CommonOperatorBuilder::call(
                    Self::common(this),
                    Linkage::get_stub_call_descriptor(
                        TFGraph::zone(Self::graph(this)),
                        &callable.descriptor(),
                        arity.wrapping_add(1),
                        flags,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        StubCallMode::CallCodeObject,
                    ),
                ),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_call(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let arity = CallParameters::arity_without_implicit_args(p);
        let mut convert_mode = CallParameters::convert_mode(p);
        let target = JSCallNodeBaseVtable::<997>::target(&raw const n).to_node_ptr();
        let target_type = NodeProperties::get_type(target);
        let mut receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let receiver_type = NodeProperties::get_type(receiver);
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // Try to infer receiver {convert_mode} from {receiver} type.
        if Type::is(&raw const receiver_type, Type::null_or_undefined()) {
            convert_mode = ConvertReceiverMode::NullOrUndefined;
        } else if !Type::maybe(&raw const receiver_type, Type::null_or_undefined()) {
            convert_mode = ConvertReceiverMode::NotNullOrUndefined;
        }
        // Check if we know the SharedFunctionInfo of {target}.
        let mut function = OptionalRef::<JSFunctionRef>::new();
        let mut shared = OptionalRef::<SharedFunctionInfoRef>::new();
        if target_type.is_heap_constant()
            && ObjectRef::is_js_function(&HeapConstantType::ref_(Type::as_heap_constant(&raw const target_type)).base)
        {
            function = OptionalRef::<JSFunctionRef>::from_ref_js_function_ref(ObjectRef::as_js_function(
                &HeapConstantType::ref_(Type::as_heap_constant(&raw const target_type)).base,
            ));
            shared = OptionalRef::<SharedFunctionInfoRef>::from_ref_shared_function_info_ref(JSFunctionRef::shared(
                ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut function.arrow()),
                Self::broker(this),
            ));
        } else if matches!(Node::opcode(target), IrOpcodeValue::JSCreateClosure) {
            shared = OptionalRef::<SharedFunctionInfoRef>::from_ref_shared_function_info_ref(
                JSCreateClosureNode::new(target).shared_info(),
            );
        } else if matches!(Node::opcode(target), IrOpcodeValue::CheckClosure) {
            let cell = make_ref_handle::<FeedbackCell, FeedbackCellRef>(
                Self::broker(this),
                feedback_cell_of(Node::op(target)),
            );
            shared = FeedbackCellRef::shared_function_info(&raw const cell, Self::broker(this));
        }
        if shared.has_value() {
            // Do not inline the call if we need to check whether to break at entry.
            // If this state changes during background compilation, the compilation
            // job will be aborted from the main thread (see
            // Debug::prepare_function_for_debug_execution()).
            if SharedFunctionInfoRef::has_break_info(
                ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(&mut shared.arrow()),
                Self::broker(this),
            ) {
                return Reducer::no_change();
            }
            // Class constructors are callable, but [[Call]] will raise an exception.
            // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
            // We need to check here in addition to JSCallReducer for Realms.
            // TODO(pthier): Consolidate all the class constructor checks.
            if is_class_constructor(SharedFunctionInfoRef::kind(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                &mut shared.arrow(),
            ))) {
                return Reducer::no_change();
            }
            // Check if we need to convert the {receiver}, but bailout if it would
            // require data from a foreign native context.
            if is_sloppy(SharedFunctionInfoRef::language_mode(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                &mut shared.arrow(),
            ))) && !SharedFunctionInfoRef::native(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                &mut shared.arrow(),
            )) && !Type::is(&raw const receiver_type, Type::receiver())
            {
                if !function.has_value()
                    || !ObjectRef::equals(
                        &JSFunctionRef::native_context(
                            ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut function.arrow()),
                            Self::broker(this),
                        )
                        .base
                        .base
                        .base,
                        JSHeapBroker::target_native_context(Self::broker(this)).base.base.base,
                    )
                {
                    return Reducer::no_change();
                }
                let native_context = JSFunctionRef::native_context(
                    ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut function.arrow()),
                    Self::broker(this),
                );
                let global_proxy = JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    NativeContextRef::global_proxy_object(&raw const native_context, Self::broker(this))
                        .base
                        .base
                        .base
                        .base,
                    Self::broker(this),
                );
                receiver = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_node_effect_2(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::convert_receiver(Self::simplified(this), convert_mode),
                        receiver,
                        JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            native_context.base.base.base,
                            Self::broker(this),
                        ),
                        global_proxy,
                        effect,
                        control,
                    ),
                );
                NodeProperties::replace_value_input(node, receiver, 1);
            }
            // Load the context from the {target}.
            if function.to_bool() {
                NodeProperties::replace_context_input(
                    node,
                    JSGraph::constant_no_hole_object_ref(
                        Self::jsgraph(this),
                        JSFunctionRef::context(
                            ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut function.arrow()),
                            Self::broker(this),
                        )
                        .base
                        .base,
                        Self::broker(this),
                    ),
                );
            } else {
                let context = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_field(
                            Self::simplified(this),
                            &AccessBuilder::for_js_function_context(),
                        ),
                        target,
                        effect,
                        control,
                    ),
                );
                NodeProperties::replace_context_input(node, context);
            }
            // Update the effect dependency for the {node}.
            NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
            // Compute flags for the call.
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            let new_target = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            // TODO(412398354): use the dispatch handle here to avoid a runtime check.
            let expected_formal_parameter_count =
                SharedFunctionInfoRef::internal_formal_parameter_count_with_receiver_deprecated(ArrowOperatorHelper::<
                    SharedFunctionInfoRef,
                >::arrow(
                    &mut shared.arrow()
                ));
            if expected_formal_parameter_count > js_parameter_count(arity) {
                // Formal parameter count without receiver.
                let formal_count = expected_formal_parameter_count - kJSArgcReceiverSlots;
                Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
                // Underapplication. Massage the arguments to match the expected number of
                // arguments.
                for _ in arity..formal_count {
                    Node::insert_input(
                        node,
                        TFGraph::zone(Self::graph(this)),
                        arity.wrapping_add(2),
                        JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
                    );
                }
                // Patch {node} to a direct call.
                Node::insert_input(node, TFGraph::zone(Self::graph(this)), formal_count.wrapping_add(2), new_target);
                Node::insert_input(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    formal_count.wrapping_add(3),
                    JSGraph::constant_no_hole(Self::jsgraph(this), js_parameter_count(arity) as f64),
                );
                Node::insert_input(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    formal_count.wrapping_add(4),
                    JSGraph::constant_no_hole(
                        Self::jsgraph(this),
                        *StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(
                            PLACEHOLDER_DISPATCH_HANDLE_STATIC.p(),
                        ) as f64,
                    ),
                );
                NodeProperties::change_op(
                    node,
                    CommonOperatorBuilder::call(
                        Self::common(this),
                        Linkage::get_js_call_descriptor_u16(
                            TFGraph::zone(Self::graph(this)),
                            false,
                            js_parameter_count(formal_count),
                            expected_formal_parameter_count as u16,
                            flags,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ),
                    ),
                );
            } else if SharedFunctionInfoRef::has_builtin_id(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                &mut shared.arrow(),
            )) && Builtins::IsCpp(SharedFunctionInfoRef::builtin_id(ArrowOperatorHelper::<
                SharedFunctionInfoRef,
            >::arrow(&mut shared.arrow())))
            {
                // Patch {node} to a direct c_entry call.
                reduce_builtin(
                    Self::jsgraph(this),
                    node,
                    SharedFunctionInfoRef::builtin_id(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                        &mut shared.arrow(),
                    )),
                    arity,
                    flags,
                );
            } else if SharedFunctionInfoRef::has_builtin_id(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                &mut shared.arrow(),
            )) {
                let builtin = SharedFunctionInfoRef::builtin_id(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
                    &mut shared.arrow(),
                ));
                // This SBXCHECK is a defense-in-depth measure to ensure that we always
                // generate valid calls here (with matching signatures).
                sbxcheck_ge!(
                    js_parameter_count(arity),
                    Builtins::GetFormalParameterCount(builtin),
                    c"JSParameterCount(arity) >= Builtins::GetFormalParameterCount(builtin)"
                );
                // Patch {node} to a direct code object call.
                let callable = Builtins::CallableFor(Self::isolate(this), builtin);
                let descriptor = callable.descriptor();
                let call_descriptor = Linkage::get_stub_call_descriptor(
                    TFGraph::zone(Self::graph(this)),
                    &raw const descriptor,
                    1i32.wrapping_add(arity),
                    flags,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallCodeObject,
                );
                let stub_code = JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<Code>(callable.code()),
                );
                Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
                Node::insert_input(node, TFGraph::zone(Self::graph(this)), 0, stub_code); // Code object.
                Node::insert_input(node, TFGraph::zone(Self::graph(this)), 2, new_target);
                Node::insert_input(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    3,
                    JSGraph::constant_no_hole(Self::jsgraph(this), js_parameter_count(arity) as f64),
                );
                Node::insert_input(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    4,
                    JSGraph::constant_no_hole(
                        Self::jsgraph(this),
                        *StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(
                            PLACEHOLDER_DISPATCH_HANDLE_STATIC.p(),
                        ) as f64,
                    ),
                );
                NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
            } else {
                // Patch {node} to a direct call.
                Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
                Node::insert_input(node, TFGraph::zone(Self::graph(this)), arity.wrapping_add(2), new_target);
                Node::insert_input(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    arity.wrapping_add(3),
                    JSGraph::constant_no_hole(Self::jsgraph(this), js_parameter_count(arity) as f64),
                );
                Node::insert_input(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    arity.wrapping_add(4),
                    JSGraph::constant_no_hole(
                        Self::jsgraph(this),
                        *StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(
                            PLACEHOLDER_DISPATCH_HANDLE_STATIC.p(),
                        ) as f64,
                    ),
                );
                NodeProperties::change_op(
                    node,
                    CommonOperatorBuilder::call(
                        Self::common(this),
                        Linkage::get_js_call_descriptor_u16(
                            TFGraph::zone(Self::graph(this)),
                            false,
                            js_parameter_count(arity),
                            expected_formal_parameter_count as u16,
                            flags,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ),
                    ),
                );
            }
            return Reducer::changed(node);
        }
        // Check if {target} is a directly callable JSFunction.
        if Type::is(&raw const target_type, Type::callable_function()) {
            // The node will change operators, remove the feedback vector.
            Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
            // Compute flags for the call.
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            // Patch {node} to an indirect call via the call_function builtin.
            let callable = CodeFactory::call_function(Self::isolate(this), convert_mode);
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                0,
                JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<Code>(callable.code()),
                ),
            );
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                2,
                JSGraph::constant_no_hole(Self::jsgraph(this), js_parameter_count(arity) as f64),
            );
            NodeProperties::change_op(
                node,
                CommonOperatorBuilder::call(
                    Self::common(this),
                    Linkage::get_stub_call_descriptor(
                        TFGraph::zone(Self::graph(this)),
                        &callable.descriptor(),
                        1i32.wrapping_add(arity),
                        flags,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        StubCallMode::CallCodeObject,
                    ),
                ),
            );
            return Reducer::changed(node);
        }
        // Maybe we did at least learn something about the {receiver}.
        if CallParameters::convert_mode(p) != convert_mode {
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::call(
                    Self::javascript(this),
                    CallParameters::arity(p),
                    CallParameters::frequency(p),
                    CallParameters::feedback(p),
                    convert_mode,
                    CallParameters::speculation_mode(p),
                    CallParameters::feedback_relation(p),
                ),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_for_in_next(this: *mut Self, node: *mut Node) -> Reduction {
        check!(!(*V8_FLAGS.p()).forin_enumerator_holder.to_bool(), c"!v8_flags.forin_enumerator_holder");
        let n = JSForInNextNode::new(node);
        let receiver = n.receiver().to_node_ptr();
        let cache_array = n.cache_array().to_node_ptr();
        let cache_type = n.cache_type().to_node_ptr();
        let index = n.index().to_node_ptr();
        let context = n.base.context().to_node_ptr();
        let frame_state = n.base.frame_state();
        let mut effect = n.base.effect();
        let mut control = n.base.control();
        // Load the map of the {receiver}.
        let receiver_map = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_map(
                        WriteBarrierKind::MapWriteBarrier,
                        StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    ),
                ),
                receiver,
                effect,
                control,
            ),
        );
        match ForInParameters::mode(n.parameters()) {
            ForInMode::UseEnumCacheKeys | ForInMode::UseEnumCacheKeysAndIndices => {
                // Ensure that the expected map still matches that of the {receiver}.
                let check = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    receiver_map,
                    cache_type,
                );
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_if(
                            Self::simplified(this),
                            DeoptimizeReason::WrongMap,
                            &FeedbackSource::new(),
                        ),
                        check,
                        effect,
                        control,
                    ),
                );
                // Since the change to load_element() below is effectful, we connect
                // node to all effect uses.
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    node,
                    node,
                    control.base.to_node_ptr(),
                );
                // Morph the {node} into a load_element.
                Node::replace_input(node, 0, cache_array);
                Node::replace_input(node, 1, index);
                Node::replace_input(node, 2, effect.base.to_node_ptr());
                Node::replace_input(node, 3, control.base.to_node_ptr());
                Node::trim_input_count(node, 4);
                let access = AccessBuilder::for_js_for_in_cache_array_element(ForInParameters::mode(n.parameters()));
                NodeProperties::change_op(
                    node,
                    SimplifiedOperatorBuilder::load_element(Self::simplified(this), &raw const access),
                );
                NodeProperties::set_type(node, access.type_);
            }
            ForInMode::Generic => {
                // Load the next {key} from the {cache_array}.
                let key = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_effect(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_element(
                            Self::simplified(this),
                            &AccessBuilder::for_js_for_in_cache_array_element(ForInParameters::mode(n.parameters())),
                        ),
                        cache_array,
                        index,
                        effect,
                        control,
                    ),
                );
                // Check if the expected map still matches that of the {receiver}.
                let check = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    receiver_map,
                    cache_type,
                );
                let branch = TFGraph::new_node_control_node(
                    Self::graph(this),
                    CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
                    check,
                    control,
                );
                let if_true = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_true(Self::common(this)),
                    branch,
                );
                // Don't need filtering since expected map still matches that of the
                // {receiver}.
                let etrue = effect.base.to_node_ptr();
                let vtrue = key;
                let mut if_false = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_false(Self::common(this)),
                    branch,
                );
                // Filter the {key} to check if it's still a valid property of the
                // {receiver} (does the ToName conversion implicitly).
                let callable = Builtins::CallableFor(Self::isolate(this), builtin::ForInFilter);
                let call_descriptor = Linkage::get_stub_call_descriptor(
                    TFGraph::zone(Self::graph(this)),
                    &callable.descriptor(),
                    callable.descriptor().get_stack_parameter_count(),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                        CallDescriptorFlag::NeedsFrameState,
                    ),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallCodeObject,
                );
                if_false = TFGraph::new_node_node_node_node_2(
                    Self::graph(this),
                    CommonOperatorBuilder::call(Self::common(this), call_descriptor),
                    JSGraph::heap_constant_no_hole(
                        Self::jsgraph(this),
                        Handle::<HeapObject>::from_handle::<Code>(callable.code()),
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
                NodeProperties::set_type(
                    vfalse,
                    Type::union_(Type::string(), Type::undefined(), TFGraph::zone(Self::graph(this))),
                );
                // Update potential {if_exception} uses of {node} to point to the above
                // ForInFilter stub call node instead.
                let mut if_exception: *mut Node = std::ptr::null_mut::<Node>();
                if NodeProperties::is_exceptional_call(node, &raw mut if_exception) {
                    if_false = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_success(Self::common(this)),
                        vfalse,
                    );
                    NodeProperties::replace_control_input(if_exception, vfalse, 0);
                    NodeProperties::replace_effect_input(if_exception, efalse, 0);
                    AdvancedReducer::revisit(this as *mut AdvancedReducer, if_exception);
                }
                Control::assign(
                    &raw mut control,
                    TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::merge(Self::common(this), 2),
                        if_true,
                        if_false,
                    ),
                );
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    ),
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    node,
                    effect.base.to_node_ptr(),
                    control.base.to_node_ptr(),
                );
                // Morph the {node} into a Phi.
                Node::replace_input(node, 0, vtrue);
                Node::replace_input(node, 1, vfalse);
                Node::replace_input(node, 2, control.base.to_node_ptr());
                Node::trim_input_count(node, 3);
                NodeProperties::change_op(
                    node,
                    CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                );
            }
        }
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_for_in_prepare(this: *mut Self, node: *mut Node) -> Reduction {
        check!(!(*V8_FLAGS.p()).forin_enumerator_holder.to_bool(), c"!v8_flags.forin_enumerator_holder");
        let n = JSForInPrepareNode::new(node);
        let enumerator = n.enumerator().to_node_ptr();
        let mut effect = n.base.effect();
        let mut control = n.base.control();
        let cache_type = enumerator;
        let cache_array: *mut Node;
        let cache_length: *mut Node;
        match ForInParameters::mode(n.parameters()) {
            ForInMode::UseEnumCacheKeys | ForInMode::UseEnumCacheKeysAndIndices => {
                // Check that the {enumerator} is a Map.
                // The direct is_map check requires reading of an instance type, so we
                // compare its map against fixed_array_map instead (by definition,
                // the {enumerator} is either the receiver's Map or a FixedArray).
                let check_for_fixed_array = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::compare_maps(
                            Self::simplified(this),
                            ZoneCompactSet::<MapRef>::with_handle(JSHeapBroker::fixed_array_map(Self::broker(this))),
                        ),
                        enumerator,
                        effect,
                        control,
                    ),
                );
                let check_for_not_fixed_array = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)),
                    check_for_fixed_array,
                );
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_if(
                            Self::simplified(this),
                            DeoptimizeReason::WrongMap,
                            &FeedbackSource::new(),
                        ),
                        check_for_not_fixed_array,
                        effect,
                        control,
                    ),
                );
                // Load the enum cache from the {enumerator} map.
                let descriptor_array = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_field(
                            Self::simplified(this),
                            &AccessBuilder::for_map_descriptors(),
                        ),
                        enumerator,
                        effect,
                        control,
                    ),
                );
                let enum_cache = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_field(
                            Self::simplified(this),
                            &AccessBuilder::for_descriptor_array_enum_cache(),
                        ),
                        descriptor_array,
                        effect,
                        control,
                    ),
                );
                cache_array = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_field(
                            Self::simplified(this),
                            &AccessBuilder::for_enum_cache_keys(),
                        ),
                        enum_cache,
                        effect,
                        control,
                    ),
                );
                // Load the enum length of the {enumerator} map.
                let bit_field3 = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_field(
                            Self::simplified(this),
                            &AccessBuilder::for_map_bit_field3(),
                        ),
                        enumerator,
                        effect,
                        control,
                    ),
                );
                cache_length = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                    bit_field3,
                    JSGraph::constant_no_hole(Self::jsgraph(this), BitFieldI32_0_10::MASK_I32 as f64),
                );
            }
            ForInMode::Generic => {
                // Check if the {enumerator} is a Map or a FixedArray.
                // The direct is_map check requires reading of an instance type, so we
                // compare against fixed array map instead (by definition,
                // the {enumerator} is either the receiver's Map or a FixedArray).
                let check = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::compare_maps(
                            Self::simplified(this),
                            ZoneCompactSet::<MapRef>::with_handle(JSHeapBroker::fixed_array_map(Self::broker(this))),
                        ),
                        enumerator,
                        effect,
                        control,
                    ),
                );
                let branch = TFGraph::new_node_control_node(
                    Self::graph(this),
                    CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
                    check,
                    control,
                );
                let if_map = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_false(Self::common(this)),
                    branch,
                );
                let mut etrue = effect.base.to_node_ptr();
                // Load the enum cache from the {enumerator} map.
                etrue = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_map_descriptors(),
                    ),
                    enumerator,
                    etrue,
                    if_map,
                );
                let descriptor_array = etrue;
                etrue = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_descriptor_array_enum_cache(),
                    ),
                    descriptor_array,
                    etrue,
                    if_map,
                );
                let enum_cache = etrue;
                etrue = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_enum_cache_keys(),
                    ),
                    enum_cache,
                    etrue,
                    if_map,
                );
                let cache_array_true = etrue;
                // Load the enum length of the {enumerator} map.
                etrue = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_map_bit_field3()),
                    enumerator,
                    etrue,
                    if_map,
                );
                let bit_field3 = etrue;
                let cache_length_true = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                    bit_field3,
                    JSGraph::constant_no_hole(Self::jsgraph(this), BitFieldI32_0_10::MASK_I32 as f64),
                );
                let if_fixed_array = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_true(Self::common(this)),
                    branch,
                );
                let mut efalse = effect.base.to_node_ptr();
                // The {enumerator} is the FixedArray with the keys to iterate.
                let cache_array_false = enumerator;
                efalse = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_fixed_array_length_legacy(),
                    ),
                    cache_array_false,
                    efalse,
                    if_fixed_array,
                );
                let cache_length_false = efalse;
                // Rewrite the uses of the {node}.
                Control::assign(
                    &raw mut control,
                    TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::merge(Self::common(this), 2),
                        if_map,
                        if_fixed_array,
                    ),
                );
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    ),
                );
                cache_array = TFGraph::new_node_node_control_node(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                    cache_array_true,
                    cache_array_false,
                    control,
                );
                cache_length = TFGraph::new_node_node_control_node(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                    cache_length_true,
                    cache_length_false,
                    control,
                );
            }
        }
        // Update the uses of {node}.
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let mut edge = begin.deref();
            let user = edge.from();
            if NodeProperties::is_effect_edge(edge) {
                Edge::update_to(&raw mut edge, effect.base.to_node_ptr());
                AdvancedReducer::revisit(this as *mut AdvancedReducer, user);
            } else if NodeProperties::is_control_edge(edge) {
                Edge::update_to(&raw mut edge, control.base.to_node_ptr());
                AdvancedReducer::revisit(this as *mut AdvancedReducer, user);
            } else {
                match projection_index_of(Node::op(user)) {
                    0 => {
                        AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, user, cache_type);
                    }
                    1 => {
                        AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, user, cache_array);
                    }
                    2 => {
                        AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, user, cache_length);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        Node::kill(node);
        AdvancedReducer::replace(effect.base.to_node_ptr())
    }

    pub unsafe fn reduce_js_load_message(this: *mut Self, node: *mut Node) -> Reduction {
        let ref_ = ExternalReference::create(IsolateFieldId::PendingMessage);
        Node::replace_input(node, 0, MachineGraph::external_constant(Self::jsgraph(this) as *mut MachineGraph, ref_));
        NodeProperties::change_op(node, SimplifiedOperatorBuilder::load_message(Self::simplified(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_store_message(this: *mut Self, node: *mut Node) -> Reduction {
        let ref_ = ExternalReference::create(IsolateFieldId::PendingMessage);
        let value = NodeProperties::get_value_input(node, 0);
        Node::replace_input(node, 0, MachineGraph::external_constant(Self::jsgraph(this) as *mut MachineGraph, ref_));
        Node::replace_input(node, 1, value);
        NodeProperties::change_op(node, SimplifiedOperatorBuilder::store_message(Self::simplified(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_generator_store(this: *mut Self, node: *mut Node) -> Reduction {
        let generator = NodeProperties::get_value_input(node, 0);
        let continuation = NodeProperties::get_value_input(node, 1);
        let offset = NodeProperties::get_value_input(node, 2);
        let context = NodeProperties::get_context_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let value_count = generator_store_value_count_of(Node::op(node));
        let array_field = AccessBuilder::for_js_generator_object_parameters_and_registers();
        let context_field = AccessBuilder::for_js_generator_object_context();
        let continuation_field = AccessBuilder::for_js_generator_object_continuation();
        let input_or_debug_pos_field = AccessBuilder::for_js_generator_object_input_or_debug_pos();
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &raw const array_field),
            generator,
            effect,
            control,
        );
        let array = effect;
        for i in 0..value_count {
            let value = NodeProperties::get_value_input(node, 3i32.wrapping_add(i));
            if value != JSGraph::optimized_out_constant(Self::jsgraph(this)).to_node_ptr() {
                effect = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::store_field(
                        Self::simplified(this),
                        &AccessBuilder::for_fixed_array_slot(i as usize, WriteBarrierKind::FullWriteBarrier),
                        true,
                    ),
                    array,
                    value,
                    effect,
                    control,
                );
            }
        }
        effect = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(Self::simplified(this), &raw const context_field, true),
            generator,
            context,
            effect,
            control,
        );
        effect = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(Self::simplified(this), &raw const continuation_field, true),
            generator,
            continuation,
            effect,
            control,
        );
        effect = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(Self::simplified(this), &raw const input_or_debug_pos_field, true),
            generator,
            offset,
            effect,
            control,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, effect, effect, control);
        Reducer::changed(effect)
    }

    pub unsafe fn reduce_js_generator_restore_continuation(this: *mut Self, node: *mut Node) -> Reduction {
        let generator = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let continuation_field = AccessBuilder::for_js_generator_object_continuation();
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &raw const continuation_field),
            generator,
            effect,
            control,
        );
        let continuation = effect;
        let executing = JSGraph::constant_no_hole(Self::jsgraph(this), JSGeneratorObject::GENERATOR_EXECUTING as f64);
        effect = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(Self::simplified(this), &raw const continuation_field, true),
            generator,
            executing,
            effect,
            control,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, continuation, effect, control);
        Reducer::changed(continuation)
    }

    pub unsafe fn reduce_js_generator_restore_context_no_cell(this: *mut Self, node: *mut Node) -> Reduction {
        let new_op = SimplifiedOperatorBuilder::load_field(
            Self::simplified(this),
            &AccessBuilder::for_js_generator_object_context(),
        );
        // Mutate the node in-place.
        Node::remove_input(node, NodeProperties::first_context_index(node));
        NodeProperties::change_op(node, new_op);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_generator_restore_register(this: *mut Self, node: *mut Node) -> Reduction {
        let generator = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let index = restore_register_index_of(Node::op(node));
        let array_field = AccessBuilder::for_js_generator_object_parameters_and_registers();
        let element_field = AccessBuilder::for_fixed_array_slot(index as usize, WriteBarrierKind::FullWriteBarrier);
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &raw const array_field),
            generator,
            effect,
            control,
        );
        let array = effect;
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &raw const element_field),
            array,
            effect,
            control,
        );
        let element = effect;
        let stale = JSGraph::stale_register_constant(Self::jsgraph(this)).to_node_ptr();
        effect = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(Self::simplified(this), &raw const element_field, true),
            array,
            stale,
            effect,
            control,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, element, effect, control);
        Reducer::changed(element)
    }

    pub unsafe fn reduce_js_generator_restore_input_or_debug_pos(this: *mut Self, node: *mut Node) -> Reduction {
        let input_or_debug_pos_field = AccessBuilder::for_js_generator_object_input_or_debug_pos();
        let new_op = SimplifiedOperatorBuilder::load_field(Self::simplified(this), &raw const input_or_debug_pos_field);
        // Mutate the node in-place.
        Node::remove_input(node, NodeProperties::first_context_index(node));
        NodeProperties::change_op(node, new_op);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_object_is_array(this: *mut Self, node: *mut Node) -> Reduction {
        let mut value = NodeProperties::get_value_input(node, 0);
        let value_type = NodeProperties::get_type(value);
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        // Constant-fold based on {value} type.
        if Type::is(&raw const value_type, Type::array()) {
            value = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        } else if !Type::maybe(&raw const value_type, Type::array_or_proxy()) {
            value = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        let mut count: i32 = 0;
        rt::local!(values, [*mut Node; 5]);
        rt::local!(effects, [*mut Node; 5]);
        let mut controls = rt::room!([*mut Node; 4]);
        // Check if the {value} is a Smi.
        let mut check = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
            value,
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
            check,
            control,
        );
        // The {value} is a Smi.
        *(&raw mut controls as *mut *mut Node).offset(count as isize) = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            control,
        );
        *(effects as *mut *mut Node).offset(count as isize) = effect;
        *(values as *mut *mut Node).offset(count as isize) = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        count = count.wrapping_add(1);
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        // Load the {value}s instance type.
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            ),
            value,
            effect,
            control,
        );
        let value_map = effect;
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_map_instance_type()),
            value_map,
            effect,
            control,
        );
        let value_instance_type = effect;
        // Check if the {value} is a JSArray.
        check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            value_instance_type,
            JSGraph::constant_no_hole(Self::jsgraph(this), instance_types::JS_ARRAY_TYPE as f64),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        // The {value} is a JSArray.
        *(&raw mut controls as *mut *mut Node).offset(count as isize) = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            control,
        );
        *(effects as *mut *mut Node).offset(count as isize) = effect;
        *(values as *mut *mut Node).offset(count as isize) = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
        count = count.wrapping_add(1);
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        // Check if the {value} is a JSProxy.
        check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            value_instance_type,
            JSGraph::constant_no_hole(Self::jsgraph(this), instance_types::JS_PROXY_TYPE as f64),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
            check,
            control,
        );
        // The {value} is neither a JSArray nor a JSProxy.
        *(&raw mut controls as *mut *mut Node).offset(count as isize) = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        *(effects as *mut *mut Node).offset(count as isize) = effect;
        *(values as *mut *mut Node).offset(count as isize) = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        count = count.wrapping_add(1);
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            control,
        );
        // Let the %ArrayIsArray runtime function deal with the JSProxy {value}.
        control = TFGraph::new_node_node_node_node_15(
            Self::graph(this),
            JSOperatorBuilder::call_runtime(Self::javascript(this), FunctionId::ArrayIsArray),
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
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::is_exceptional_call(node, &raw mut on_exception) {
            NodeProperties::replace_control_input(on_exception, control, 0);
            NodeProperties::replace_effect_input(on_exception, effect, 0);
            control = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                control,
            );
            AdvancedReducer::revisit(this as *mut AdvancedReducer, on_exception);
        }
        // The {value} is neither a JSArray nor a JSProxy.
        *(&raw mut controls as *mut *mut Node).offset(count as isize) = control;
        *(effects as *mut *mut Node).offset(count as isize) = effect;
        *(values as *mut *mut Node).offset(count as isize) = value;
        count = count.wrapping_add(1);
        control = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), count),
            count,
            &raw mut controls as *const *mut Node,
            false,
        );
        *(effects as *mut *mut Node).offset(count as isize) = control;
        *(values as *mut *mut Node).offset(count as isize) = control;
        effect = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), count),
            count.wrapping_add(1),
            effects as *const *mut Node,
            false,
        );
        value = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, count),
            count.wrapping_add(1),
            values as *const *mut Node,
            false,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_js_parse_int(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let value_type = NodeProperties::get_type(value);
        let radix = NodeProperties::get_value_input(node, 1);
        let radix_type = NodeProperties::get_type(radix);
        // We need kTenOrUndefined and kZeroOrUndefined because
        // the type representing {0,10} would become the range 1-10.
        if Type::is(&raw const value_type, (*(*this).type_cache).safe_integer)
            && (Type::is(&raw const radix_type, (*(*this).type_cache).ten_or_undefined)
                || Type::is(&raw const radix_type, (*(*this).type_cache).zero_or_undefined))
        {
            // Number.parseInt(a:safe-integer) -> a
            // Number.parseInt(a:safe-integer,b:#0\/undefined) -> a
            // Number.parseInt(a:safe-integer,b:#10\/undefined) -> a
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_async_function_await(this: *mut Self, node: *mut Node) -> Reduction {
        let async_function_object = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Only optimize when the awaited value is known to be a receiver.
        let value_type = NodeProperties::get_type(value);
        if !Type::is(&raw const value_type, Type::receiver()) {
            return Reducer::no_change();
        }
        // We need promise-related protectors to be intact.
        if !CompilationDependencies::depend_on_promise_hook_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        if !CompilationDependencies::depend_on_promise_species_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        if !CompilationDependencies::depend_on_promise_then_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        let promise_map = JSFunctionRef::initial_map(
            &NativeContextRef::promise_function(
                &JSHeapBroker::target_native_context(Self::broker(this)),
                Self::broker(this),
            ),
            Self::broker(this),
        );
        // Load outer promise before branching — it's the same on both paths
        // and the field never changes after async_function_enter.
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_js_async_function_object_promise(),
            ),
            async_function_object,
            effect,
            control,
        );
        let outer_promise = effect;
        // Branch: is value's map the initial promise map?
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            ),
            value,
            effect,
            control,
        );
        let value_map = effect;
        let map_effect = effect;
        let is_promise = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            value_map,
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), promise_map.base.base, Self::broker(this)),
        );
        let branch_map = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
            is_promise,
            control,
        );
        let if_promise = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch_map,
        );
        let if_not_promise = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch_map,
        );
        // Branch: is the promise fulfilled (flags == Smi(Fulfilled))?
        // This is a strict check — if has_handler or other bits are set, we fall
        // through to the slow path.  The builtin path uses a masked check.
        let flags = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_js_object_offset(
                    offset_of!(JSPromise, flags) as i32,
                    WriteBarrierKind::FullWriteBarrier,
                ),
            ),
            value,
            map_effect,
            if_promise,
        );
        let is_fulfilled = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            flags,
            JSGraph::smi_constant(Self::jsgraph(this), PromiseState::Fulfilled as i32),
        );
        let branch_fulfilled = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
            is_fulfilled,
            if_promise,
        );
        let if_fulfilled = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch_fulfilled,
        );
        let if_not_fulfilled = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch_fulfilled,
        );
        // === Fast path: fulfilled promise with initial map ===
        let mut fast_effect = flags; // load_field is both value and effect.
        let fast_control = if_fulfilled;
        // Extract the fulfilled value.
        fast_effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_js_object_offset(
                    offset_of!(JSPromise, reactions_or_result) as i32,
                    WriteBarrierKind::FullWriteBarrier,
                ),
            ),
            value,
            fast_effect,
            fast_control,
        );
        let fulfilled_value = fast_effect;
        // Mark as handled.
        fast_effect = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_js_object_offset(
                    offset_of!(JSPromise, flags) as i32,
                    WriteBarrierKind::FullWriteBarrier,
                ),
                true,
            ),
            value,
            JSGraph::smi_constant(
                Self::jsgraph(this),
                (PromiseState::Fulfilled as u32 | BitFieldBool3U32::MASK_BOOL) as i32,
            ),
            fast_effect,
            fast_control,
        );
        // Note: resume_mode is NOT set here — the AsyncResumeTask handler in
        // run_single_microtask sets it to kNext before calling
        // ResumeGeneratorTrampoline.

        // Allocate AsyncResumeTask and enqueue.

        fast_effect = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::get_continuation_preserved_embedder_data(Self::simplified(this)),
            fast_effect,
        );
        let cped = fast_effect;
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), fast_effect, fast_control);
        AllocationBuilder::allocate(
            &raw mut ab,
            size_of::<AsyncResumeTask>() as i32,
            AllocationType::Young,
            Type::any(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut ab,
            &AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            JSHeapBroker::async_resume_task_map(Self::broker(this)).base.base,
        );
        AllocationBuilder::store(
            &raw mut ab,
            &AccessBuilder::for_js_object_offset(
                ObjectTraitsMicrotask::CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET,
                WriteBarrierKind::FullWriteBarrier,
            ),
            cped,
        );
        AllocationBuilder::store(
            &raw mut ab,
            &AccessBuilder::for_js_object_offset(
                ObjectTraitsAsyncResumeTask::GENERATOR_OFFSET,
                WriteBarrierKind::FullWriteBarrier,
            ),
            async_function_object,
        );
        AllocationBuilder::store(
            &raw mut ab,
            &AccessBuilder::for_js_object_offset(
                ObjectTraitsAsyncResumeTask::VALUE_OFFSET,
                WriteBarrierKind::FullWriteBarrier,
            ),
            fulfilled_value,
        );
        AllocationBuilder::store(
            &raw mut ab,
            &AccessBuilder::for_js_object_offset(
                ObjectTraitsAsyncResumeTask::KIND_OFFSET,
                WriteBarrierKind::FullWriteBarrier,
            ),
            JSGraph::smi_constant(Self::jsgraph(this), AsyncResumeTaskKind::AsyncFunctionAwait as i32),
        );
        let task = AllocationBuilder::finish(&raw mut ab);
        fast_effect = task;
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::EnqueueMicrotask);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = JSGraph::heap_constant_no_hole(
            Self::jsgraph(this),
            Handle::<HeapObject>::from_handle::<Code>(callable.code()),
        );
        fast_effect = TFGraph::new_node_node_node_node_15(
            Self::graph(this),
            CommonOperatorBuilder::call(Self::common(this), call_descriptor),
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
        let mut slow_control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            if_not_promise,
            if_not_fulfilled,
        );
        let mut slow_effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            map_effect,
            flags,
            slow_control,
        );
        let await_callable = Builtins::CallableFor(Self::isolate(this), builtin::AsyncFunctionAwait);
        let await_descriptor = Linkage::get_stub_call_descriptor(
            TFGraph::zone(Self::graph(this)),
            &await_callable.descriptor(),
            await_callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let await_code = JSGraph::heap_constant_no_hole(
            Self::jsgraph(this),
            Handle::<HeapObject>::from_handle::<Code>(await_callable.code()),
        );
        let call = TFGraph::new_node_node_node_node_13(
            Self::graph(this),
            CommonOperatorBuilder::call(Self::common(this), await_descriptor),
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
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::is_exceptional_call(node, &raw mut on_exception) {
            NodeProperties::replace_control_input(on_exception, call, 0);
            NodeProperties::replace_effect_input(on_exception, call, 0);
            slow_control = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                call,
            );
            AdvancedReducer::revisit(this as *mut AdvancedReducer, on_exception);
        }
        // === Merge ===
        let merge = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            fast_control,
            slow_control,
        );
        let effect_phi = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            fast_effect,
            slow_effect,
            merge,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, outer_promise, effect_phi, merge);
        AdvancedReducer::replace(outer_promise)
    }

    pub unsafe fn reduce_js_fulfill_promise(this: *mut Self, node: *mut Node) -> Reduction {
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
        if matches!(Node::opcode(promise_origin), IrOpcodeValue::LoadField) {
            let access = field_access_of(Node::op(promise_origin));
            if (*access).offset as usize == offset_of!(JSAsyncFunctionObject, promise) {
                let async_fn = NodeProperties::get_value_input(promise_origin, 0);
                // The async function object is a finish_region wrapping its Allocate.
                // Find the store_field[Promise] that stored the promise into it.
                if matches!(Node::opcode(async_fn), IrOpcodeValue::FinishRegion) {
                    // Walk the effect chain of stores on the async function object to
                    // find the store_field for the promise field.
                    let mut effect_scan = NodeProperties::get_effect_input(async_fn, 0);
                    while matches!(Node::opcode(effect_scan), IrOpcodeValue::StoreField) {
                        let store_access = field_access_of(Node::op(effect_scan));
                        if (*store_access).offset as usize == offset_of!(JSAsyncFunctionObject, promise) {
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
        if matches!(Node::opcode(promise_origin), IrOpcodeValue::JSCreatePromise) {
            is_fresh_promise = true;
        } else if matches!(Node::opcode(promise_origin), IrOpcodeValue::FinishRegion) {
            // Check that the finish_region wraps an Allocate (lowered JSCreatePromise).
            let alloc_ = NodeProperties::get_value_input(promise_origin, 0);
            if matches!(Node::opcode(alloc_), IrOpcodeValue::Allocate) {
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

        effect = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_js_object_offset(
                    offset_of!(JSPromise, reactions_or_result) as i32,
                    WriteBarrierKind::FullWriteBarrier,
                ),
                true,
            ),
            promise,
            value,
            effect,
            control,
        );
        effect = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_js_object_offset(
                    offset_of!(JSPromise, flags) as i32,
                    WriteBarrierKind::FullWriteBarrier,
                ),
                true,
            ),
            promise,
            JSGraph::smi_constant(Self::jsgraph(this), PromiseState::Fulfilled as i32),
            effect,
            control,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            effect,
            control,
        );
        AdvancedReducer::replace(JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr())
    }

    pub unsafe fn reduce_js_resolve_promise(this: *mut Self, node: *mut Node) -> Reduction {
        let resolution = NodeProperties::get_value_input(node, 1);
        let resolution_type = NodeProperties::get_type(resolution);
        // We can strength-reduce JSResolvePromise to JSFulfillPromise
        // if the {resolution} is known to be a primitive, as in that
        // case we don't perform the implicit chaining (via "then").
        if Type::is(&raw const resolution_type, Type::primitive()) {
            // JSResolvePromise(p,v:primitive) -> JSFulfillPromise(p,v)
            Node::remove_input(node, 3); // frame state
            NodeProperties::change_op(node, JSOperatorBuilder::fulfill_promise(Self::javascript(this)));
            // Try to further reduce the newly-created JSFulfillPromise.
            let r = Self::reduce_js_fulfill_promise(this, node);
            return if r.changed() { r } else { Reducer::changed(node) };
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::JSEqual => return Self::reduce_js_equal(this, node),
            IrOpcodeValue::JSStrictEqual => return Self::reduce_js_strict_equal(this, node),
            // fall through
            // fall through
            // fall through
            IrOpcodeValue::JSLessThan
            | IrOpcodeValue::JSGreaterThan
            | IrOpcodeValue::JSLessThanOrEqual
            | IrOpcodeValue::JSGreaterThanOrEqual => return Self::reduce_js_comparison(this, node),
            IrOpcodeValue::JSBitwiseOr | IrOpcodeValue::JSBitwiseXor | IrOpcodeValue::JSBitwiseAnd => {
                return Self::reduce_int32_binop(this, node);
            }
            IrOpcodeValue::JSShiftLeft | IrOpcodeValue::JSShiftRight => {
                return Self::reduce_ui32_shift(this, node, Signedness::Signed);
            }
            IrOpcodeValue::JSShiftRightLogical => return Self::reduce_ui32_shift(this, node, Signedness::Unsigned),
            IrOpcodeValue::JSAdd => return Self::reduce_js_add(this, node),
            IrOpcodeValue::JSSubtract
            | IrOpcodeValue::JSMultiply
            | IrOpcodeValue::JSDivide
            | IrOpcodeValue::JSModulus
            | IrOpcodeValue::JSExponentiate => return Self::reduce_number_binop(this, node),
            IrOpcodeValue::JSBitwiseNot => return Self::reduce_js_bitwise_not(this, node),
            IrOpcodeValue::JSDecrement => return Self::reduce_js_decrement(this, node),
            IrOpcodeValue::JSIncrement => return Self::reduce_js_increment(this, node),
            IrOpcodeValue::JSNegate => return Self::reduce_js_negate(this, node),
            IrOpcodeValue::JSHasInPrototypeChain => return Self::reduce_js_has_in_prototype_chain(this, node),
            IrOpcodeValue::JSOrdinaryHasInstance => return Self::reduce_js_ordinary_has_instance(this, node),
            IrOpcodeValue::JSToLength => return Self::reduce_js_to_length(this, node),
            IrOpcodeValue::JSToName => return Self::reduce_js_to_name(this, node),
            IrOpcodeValue::JSToNumber | IrOpcodeValue::JSToNumberConvertBigInt => {
                return Self::reduce_js_to_number(this, node);
            }
            IrOpcodeValue::JSToBigInt => return Self::reduce_js_to_bigint(this, node),
            IrOpcodeValue::JSToBigIntConvertNumber => return Self::reduce_js_to_bigint_convert_number(this, node),
            IrOpcodeValue::JSToNumeric => return Self::reduce_js_to_numeric(this, node),
            IrOpcodeValue::JSToString => return Self::reduce_js_to_string(this, node),
            IrOpcodeValue::JSToObject => return Self::reduce_js_to_object(this, node),
            IrOpcodeValue::JSLoadNamed => return Self::reduce_js_load_named(this, node),
            IrOpcodeValue::JSLoadContextNoCell => return Self::reduce_js_load_context_no_cell(this, node),
            IrOpcodeValue::JSLoadContext => return Self::reduce_js_load_context(this, node),
            IrOpcodeValue::JSStoreContextNoCell => return Self::reduce_js_store_context_no_cell(this, node),
            IrOpcodeValue::JSStoreContext => return Self::reduce_js_store_context(this, node),
            IrOpcodeValue::JSLoadModule => return Self::reduce_js_load_module(this, node),
            IrOpcodeValue::JSStoreModule => return Self::reduce_js_store_module(this, node),
            IrOpcodeValue::JSConstructForwardVarargs => return Self::reduce_js_construct_forward_varargs(this, node),
            IrOpcodeValue::JSConstruct => return Self::reduce_js_construct(this, node),
            IrOpcodeValue::JSCallForwardVarargs => return Self::reduce_js_call_forward_varargs(this, node),
            IrOpcodeValue::JSCall => return Self::reduce_js_call(this, node),
            IrOpcodeValue::JSForInPrepare => return Self::reduce_js_for_in_prepare(this, node),
            IrOpcodeValue::JSForInNext => return Self::reduce_js_for_in_next(this, node),
            IrOpcodeValue::JSHasContextExtension => return Self::reduce_js_has_context_extension(this, node),
            IrOpcodeValue::JSLoadMessage => return Self::reduce_js_load_message(this, node),
            IrOpcodeValue::JSStoreMessage => return Self::reduce_js_store_message(this, node),
            IrOpcodeValue::JSGeneratorStore => return Self::reduce_js_generator_store(this, node),
            IrOpcodeValue::JSGeneratorRestoreContinuation => {
                return Self::reduce_js_generator_restore_continuation(this, node);
            }
            IrOpcodeValue::JSGeneratorRestoreContextNoCell => {
                return Self::reduce_js_generator_restore_context_no_cell(this, node);
            }
            IrOpcodeValue::JSGeneratorRestoreRegister => return Self::reduce_js_generator_restore_register(this, node),
            IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos => {
                return Self::reduce_js_generator_restore_input_or_debug_pos(this, node);
            }
            IrOpcodeValue::JSObjectIsArray => return Self::reduce_object_is_array(this, node),
            IrOpcodeValue::JSParseInt => return Self::reduce_js_parse_int(this, node),
            IrOpcodeValue::JSAsyncFunctionAwait => return Self::reduce_js_async_function_await(this, node),
            IrOpcodeValue::JSFulfillPromise => return Self::reduce_js_fulfill_promise(this, node),
            IrOpcodeValue::JSResolvePromise => return Self::reduce_js_resolve_promise(this, node),
            _ => {}
        }
        Reducer::no_change()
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
