// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-generic-lowering.cc, src/compiler/js-generic-lowering.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::src::ast::ast::AggregateLiteralFlags;
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::codegen::callable::Callable;
use crate::src::codegen::code_factory::CodeFactory;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::ArrayConstructorDescriptor;
use crate::src::common::globals::{ArgvMode, CreateArgumentsType, StubCallMode, js_parameter_count};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{AccessMode, ObjectBoilerplateDescriptionRef, OptionalNameRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{
    CallParameters, CloneObjectParameters, ConstructParameters, CreateArrayParameters, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, FeedbackParameter, ForOfNextParameters, GetIteratorParameters,
    GetTemplateObjectParameters, JSBinaryOpNode, JSCallNode, JSCallOrConstructNode, JSCallWithArrayLikeNode,
    JSCallWithSpreadNode, JSCloneObjectNode, JSConstructForwardAllArgsNode, JSConstructNode,
    JSConstructWithArrayLikeNode, JSConstructWithSpreadNode, JSCreateClosureNode, JSCreateEmptyLiteralArrayNode,
    JSCreateLiteralOpNode, JSDefineKeyedOwnPropertyInLiteralNode, JSDefineKeyedOwnPropertyNode,
    JSDefineNamedOwnPropertyNode, JSForOfNextNode, JSGetIteratorNode, JSGetTemplateObjectNode, JSHasPropertyNode,
    JSLoadGlobalNode, JSLoadNamedFromSuperNode, JSLoadNamedNode, JSLoadPropertyNode, JSSetKeyedPropertyNode,
    JSSetNamedPropertyNode, JSStoreGlobalNode, JSStoreInArrayLiteralNode, LoadGlobalParameters, NamedAccess,
    PropertyAccess, StoreGlobalParameters, call_forward_varargs_parameters_of, call_runtime_parameters_of,
    construct_forward_varargs_parameters_of, create_arguments_type_of, create_array_parameters_of,
    create_function_context_parameters_of, scope_info_of, set_prototype_properties_parameters_of,
};
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, OperatorProperty, bitor, op_parameter};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::processed_feedback::{
    ElementAccessFeedback, NamedAccessFeedback, ProcessedFeedback, ProcessedFeedbackKind,
};
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "dchecks")]
use crate::{src::compiler::common_operator::FrameState};

/// Lowers JS-level operators to runtime and IC calls in the "generic" case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGenericLowering {
    pub base: AdvancedReducer,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
}

impl JSGenericLowering {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSGenericLowering".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGenericLoweringVtable {
    pub destroy: unsafe fn(*mut JSGenericLowering),
    pub delete: unsafe fn(*mut JSGenericLowering),
    pub reducer_name: unsafe fn(*const JSGenericLowering) -> *const i8,
    pub finalize: unsafe fn(*mut JSGenericLowering),
    pub reduce: unsafe fn(*mut JSGenericLowering, *mut Node) -> Reduction,
}

impl rt::Destroy for JSGenericLowering {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGenericLowering) { JSGenericLowering::destroy(this) }
}

pub static JS_GENERIC_LOWERING_VTABLE: rt::Const<(rt::VTable<JSGenericLoweringVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSGenericLoweringVtable {
            destroy: JSGenericLowering::destroy,
            delete: |p0| unsafe {
                JSGenericLowering::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: JSGenericLowering::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: JSGenericLowering::reduce,
        },
    },));

pub unsafe fn frame_state_flag_for_call(node: *mut Node) -> Flags<CallDescriptorFlag, u32> {
    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
        if OperatorProperties::has_frame_state_input(Node::op(node)) {
            CallDescriptorFlag::NeedsFrameState
        } else {
            CallDescriptorFlag::NoFlags
        },
    )
}

impl JSGenericLowering {
    pub unsafe fn construct(
        this: *mut Self,
        jsgraph: *mut JSGraph,
        editor: *mut AdvancedReducerEditor,
        broker: *mut JSHeapBroker,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = rt::table!(JS_GENERIC_LOWERING_VTABLE);
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
    }

    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::JSEqual => {
                Self::lower_js_equal(this, node);
            }
            IrOpcodeValue::JSStrictEqual => {
                Self::lower_js_strict_equal(this, node);
            }
            IrOpcodeValue::JSLessThan => {
                Self::lower_js_less_than(this, node);
            }
            IrOpcodeValue::JSGreaterThan => {
                Self::lower_js_greater_than(this, node);
            }
            IrOpcodeValue::JSLessThanOrEqual => {
                Self::lower_js_less_than_or_equal(this, node);
            }
            IrOpcodeValue::JSGreaterThanOrEqual => {
                Self::lower_js_greater_than_or_equal(this, node);
            }
            IrOpcodeValue::JSBitwiseOr => {
                Self::lower_js_bitwise_or(this, node);
            }
            IrOpcodeValue::JSBitwiseXor => {
                Self::lower_js_bitwise_xor(this, node);
            }
            IrOpcodeValue::JSBitwiseAnd => {
                Self::lower_js_bitwise_and(this, node);
            }
            IrOpcodeValue::JSShiftLeft => {
                Self::lower_js_shift_left(this, node);
            }
            IrOpcodeValue::JSShiftRight => {
                Self::lower_js_shift_right(this, node);
            }
            IrOpcodeValue::JSShiftRightLogical => {
                Self::lower_js_shift_right_logical(this, node);
            }
            IrOpcodeValue::JSAdd => {
                Self::lower_js_add(this, node);
            }
            IrOpcodeValue::JSSubtract => {
                Self::lower_js_subtract(this, node);
            }
            IrOpcodeValue::JSMultiply => {
                Self::lower_js_multiply(this, node);
            }
            IrOpcodeValue::JSDivide => {
                Self::lower_js_divide(this, node);
            }
            IrOpcodeValue::JSModulus => {
                Self::lower_js_modulus(this, node);
            }
            IrOpcodeValue::JSExponentiate => {
                Self::lower_js_exponentiate(this, node);
            }
            IrOpcodeValue::JSHasInPrototypeChain => {
                Self::lower_js_has_in_prototype_chain(this, node);
            }
            IrOpcodeValue::JSInstanceOf => {
                Self::lower_js_instance_of(this, node);
            }
            IrOpcodeValue::JSOrdinaryHasInstance => {
                Self::lower_js_ordinary_has_instance(this, node);
            }
            IrOpcodeValue::JSDecrement => {
                Self::lower_js_decrement(this, node);
            }
            IrOpcodeValue::JSIncrement => {
                Self::lower_js_increment(this, node);
            }
            IrOpcodeValue::JSBitwiseNot => {
                Self::lower_js_bitwise_not(this, node);
            }
            IrOpcodeValue::JSNegate => {
                Self::lower_js_negate(this, node);
            }
            IrOpcodeValue::JSToLength => {
                Self::lower_js_to_length(this, node);
            }
            IrOpcodeValue::JSToName => {
                Self::lower_js_to_name(this, node);
            }
            IrOpcodeValue::JSToNumber => {
                Self::lower_js_to_number(this, node);
            }
            IrOpcodeValue::JSToNumberConvertBigInt => {
                Self::lower_js_to_number_convert_bigint(this, node);
            }
            IrOpcodeValue::JSToBigInt => {
                Self::lower_js_to_bigint(this, node);
            }
            IrOpcodeValue::JSToBigIntConvertNumber => {
                Self::lower_js_to_bigint_convert_number(this, node);
            }
            IrOpcodeValue::JSToNumeric => {
                Self::lower_js_to_numeric(this, node);
            }
            IrOpcodeValue::JSToObject => {
                Self::lower_js_to_object(this, node);
            }
            IrOpcodeValue::JSToString => {
                Self::lower_js_to_string(this, node);
            }
            IrOpcodeValue::JSParseInt => {
                Self::lower_js_parse_int(this, node);
            }
            IrOpcodeValue::JSCloneObject => {
                Self::lower_js_clone_object(this, node);
            }
            IrOpcodeValue::JSCreate => {
                Self::lower_js_create(this, node);
            }
            IrOpcodeValue::JSCreateArguments => {
                Self::lower_js_create_arguments(this, node);
            }
            IrOpcodeValue::JSCreateArray => {
                Self::lower_js_create_array(this, node);
            }
            IrOpcodeValue::JSCreateArrayFromIterable => {
                Self::lower_js_create_array_from_iterable(this, node);
            }
            IrOpcodeValue::JSCreateArrayIterator => {
                Self::lower_js_create_array_iterator(this, node);
            }
            IrOpcodeValue::JSCreateAsyncFunctionObject => {
                Self::lower_js_create_async_function_object(this, node);
            }
            IrOpcodeValue::JSCreateBoundFunction => {
                Self::lower_js_create_bound_function(this, node);
            }
            IrOpcodeValue::JSCreateClosure => {
                Self::lower_js_create_closure(this, node);
            }
            IrOpcodeValue::JSCreateCollectionIterator => {
                Self::lower_js_create_collection_iterator(this, node);
            }
            IrOpcodeValue::JSCreateEmptyLiteralArray => {
                Self::lower_js_create_empty_literal_array(this, node);
            }
            IrOpcodeValue::JSCreateEmptyLiteralObject => {
                Self::lower_js_create_empty_literal_object(this, node);
            }
            IrOpcodeValue::JSCreateGeneratorObject => {
                Self::lower_js_create_generator_object(this, node);
            }
            IrOpcodeValue::JSCreateIterResultObject => {
                Self::lower_js_create_iter_result_object(this, node);
            }
            IrOpcodeValue::JSCreateKeyValueArray => {
                Self::lower_js_create_key_value_array(this, node);
            }
            IrOpcodeValue::JSCreateLiteralArray => {
                Self::lower_js_create_literal_array(this, node);
            }
            IrOpcodeValue::JSCreateLiteralObject => {
                Self::lower_js_create_literal_object(this, node);
            }
            IrOpcodeValue::JSCreateLiteralRegExp => {
                Self::lower_js_create_literal_regexp(this, node);
            }
            IrOpcodeValue::JSCreateObject => {
                Self::lower_js_create_object(this, node);
            }
            IrOpcodeValue::JSCreateStringWrapper => {
                Self::lower_js_create_string_wrapper(this, node);
            }
            IrOpcodeValue::JSCreatePromise => {
                Self::lower_js_create_promise(this, node);
            }
            IrOpcodeValue::JSCreateStringIterator => {
                Self::lower_js_create_string_iterator(this, node);
            }
            IrOpcodeValue::JSCreateTypedArray => {
                Self::lower_js_create_typed_array(this, node);
            }
            IrOpcodeValue::JSGetTemplateObject => {
                Self::lower_js_get_template_object(this, node);
            }
            IrOpcodeValue::JSLoadProperty => {
                Self::lower_js_load_property(this, node);
            }
            IrOpcodeValue::JSLoadNamed => {
                Self::lower_js_load_named(this, node);
            }
            IrOpcodeValue::JSLoadNamedFromSuper => {
                Self::lower_js_load_named_from_super(this, node);
            }
            IrOpcodeValue::JSLoadGlobal => {
                Self::lower_js_load_global(this, node);
            }
            IrOpcodeValue::JSSetKeyedProperty => {
                Self::lower_js_set_keyed_property(this, node);
            }
            IrOpcodeValue::JSDefineKeyedOwnProperty => {
                Self::lower_js_define_keyed_own_property(this, node);
            }
            IrOpcodeValue::JSSetNamedProperty => {
                Self::lower_js_set_named_property(this, node);
            }
            IrOpcodeValue::JSSetPrototypeProperties => {
                Self::lower_js_set_prototype_properties(this, node);
            }
            IrOpcodeValue::JSDefineNamedOwnProperty => {
                Self::lower_js_define_named_own_property(this, node);
            }
            IrOpcodeValue::JSStoreGlobal => {
                Self::lower_js_store_global(this, node);
            }
            IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral => {
                Self::lower_js_define_keyed_own_property_in_literal(this, node);
            }
            IrOpcodeValue::JSStoreInArrayLiteral => {
                Self::lower_js_store_in_array_literal(this, node);
            }
            IrOpcodeValue::JSDeleteProperty => {
                Self::lower_js_delete_property(this, node);
            }
            IrOpcodeValue::JSHasProperty => {
                Self::lower_js_has_property(this, node);
            }
            IrOpcodeValue::JSGetSuperConstructor => {
                Self::lower_js_get_super_constructor(this, node);
            }
            IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct => {
                Self::lower_js_find_non_default_constructor_or_construct(this, node);
            }
            IrOpcodeValue::JSHasContextExtension => {
                Self::lower_js_has_context_extension(this, node);
            }
            IrOpcodeValue::JSLoadContextNoCell => {
                Self::lower_js_load_context_no_cell(this, node);
            }
            IrOpcodeValue::JSLoadContext => {
                Self::lower_js_load_context(this, node);
            }
            IrOpcodeValue::JSStoreContextNoCell => {
                Self::lower_js_store_context_no_cell(this, node);
            }
            IrOpcodeValue::JSStoreContext => {
                Self::lower_js_store_context(this, node);
            }
            IrOpcodeValue::JSCreateFunctionContext => {
                Self::lower_js_create_function_context(this, node);
            }
            IrOpcodeValue::JSCreateCatchContext => {
                Self::lower_js_create_catch_context(this, node);
            }
            IrOpcodeValue::JSCreateWithContext => {
                Self::lower_js_create_with_context(this, node);
            }
            IrOpcodeValue::JSCreateBlockContext => {
                Self::lower_js_create_block_context(this, node);
            }
            IrOpcodeValue::JSCall => {
                Self::lower_js_call(this, node);
            }
            IrOpcodeValue::JSCallForwardVarargs => {
                Self::lower_js_call_forward_varargs(this, node);
            }
            IrOpcodeValue::JSCallWithArrayLike => {
                Self::lower_js_call_with_array_like(this, node);
            }
            IrOpcodeValue::JSCallWithSpread => {
                Self::lower_js_call_with_spread(this, node);
            }
            IrOpcodeValue::JSWasmCall => {
                Self::lower_js_wasm_call(this, node);
            }
            IrOpcodeValue::JSConstructForwardVarargs => {
                Self::lower_js_construct_forward_varargs(this, node);
            }
            IrOpcodeValue::JSConstructForwardAllArgs => {
                Self::lower_js_construct_forward_all_args(this, node);
            }
            IrOpcodeValue::JSConstruct => {
                Self::lower_js_construct(this, node);
            }
            IrOpcodeValue::JSConstructWithArrayLike => {
                Self::lower_js_construct_with_array_like(this, node);
            }
            IrOpcodeValue::JSConstructWithSpread => {
                Self::lower_js_construct_with_spread(this, node);
            }
            IrOpcodeValue::JSAsyncFunctionAwait => {
                Self::lower_js_async_function_await(this, node);
            }
            IrOpcodeValue::JSAsyncFunctionEnter => {
                Self::lower_js_async_function_enter(this, node);
            }
            IrOpcodeValue::JSAsyncFunctionReject => {
                Self::lower_js_async_function_reject(this, node);
            }
            IrOpcodeValue::JSAsyncFunctionResolve => {
                Self::lower_js_async_function_resolve(this, node);
            }
            IrOpcodeValue::JSCallRuntime => {
                Self::lower_js_call_runtime(this, node);
            }
            IrOpcodeValue::JSDetachContextCell => {
                Self::lower_js_detach_context_cell(this, node);
            }
            IrOpcodeValue::JSForInEnumerate => {
                Self::lower_js_for_in_enumerate(this, node);
            }
            IrOpcodeValue::JSForInNext => {
                Self::lower_js_for_in_next(this, node);
            }
            IrOpcodeValue::JSForInPrepare => {
                Self::lower_js_for_in_prepare(this, node);
            }
            IrOpcodeValue::JSGetIterator => {
                Self::lower_js_get_iterator(this, node);
            }
            IrOpcodeValue::JSForOfNext => {
                Self::lower_js_for_of_next(this, node);
            }
            IrOpcodeValue::JSLoadMessage => {
                Self::lower_js_load_message(this, node);
            }
            IrOpcodeValue::JSStoreMessage => {
                Self::lower_js_store_message(this, node);
            }
            IrOpcodeValue::JSLoadModule => {
                Self::lower_js_load_module(this, node);
            }
            IrOpcodeValue::JSStoreModule => {
                Self::lower_js_store_module(this, node);
            }
            IrOpcodeValue::JSGetImportMeta => {
                Self::lower_js_get_import_meta(this, node);
            }
            IrOpcodeValue::JSGeneratorStore => {
                Self::lower_js_generator_store(this, node);
            }
            IrOpcodeValue::JSGeneratorRestoreContinuation => {
                Self::lower_js_generator_restore_continuation(this, node);
            }
            IrOpcodeValue::JSGeneratorRestoreContextNoCell => {
                Self::lower_js_generator_restore_context_no_cell(this, node);
            }
            IrOpcodeValue::JSGeneratorRestoreRegister => {
                Self::lower_js_generator_restore_register(this, node);
            }
            IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos => {
                Self::lower_js_generator_restore_input_or_debug_pos(this, node);
            }
            IrOpcodeValue::JSFulfillPromise => {
                Self::lower_js_fulfill_promise(this, node);
            }
            IrOpcodeValue::JSPerformPromiseThen => {
                Self::lower_js_perform_promise_then(this, node);
            }
            IrOpcodeValue::JSPromiseResolve => {
                Self::lower_js_promise_resolve(this, node);
            }
            IrOpcodeValue::JSRejectPromise => {
                Self::lower_js_reject_promise(this, node);
            }
            IrOpcodeValue::JSResolvePromise => {
                Self::lower_js_resolve_promise(this, node);
            }
            IrOpcodeValue::JSStackCheck => return Reducer::no_change(),
            IrOpcodeValue::JSObjectIsArray => {
                Self::lower_js_object_is_array(this, node);
            }
            IrOpcodeValue::JSRegExpTest => {
                Self::lower_js_regexp_test(this, node);
            }
            IrOpcodeValue::JSDebugger => {
                Self::lower_js_debugger(this, node);
            }
            _ => {
                // Nothing to see.
                return Reducer::no_change();
            }
        }
        Reducer::changed(node)
    }

    pub unsafe fn lower_js_to_length(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ToLength);
    }

    pub unsafe fn lower_js_to_number(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ToNumber);
    }

    pub unsafe fn lower_js_to_number_convert_bigint(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ToNumberConvertBigInt);
    }

    pub unsafe fn lower_js_to_bigint(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ToBigInt);
    }

    pub unsafe fn lower_js_to_bigint_convert_number(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ToBigIntConvertNumber);
    }

    pub unsafe fn lower_js_to_numeric(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ToNumeric);
    }

    pub unsafe fn lower_js_to_name(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ToName);
    }

    pub unsafe fn lower_js_to_object(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ToObject);
    }

    pub unsafe fn lower_js_to_string(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ToString);
    }

    pub unsafe fn lower_js_for_in_enumerate(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ForInEnumerate);
    }

    pub unsafe fn lower_js_async_function_enter(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::AsyncFunctionEnter);
    }

    pub unsafe fn lower_js_async_function_reject(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::AsyncFunctionReject);
    }

    pub unsafe fn lower_js_async_function_resolve(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::AsyncFunctionResolve);
    }

    pub unsafe fn lower_js_fulfill_promise(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::FulfillPromise);
    }

    pub unsafe fn lower_js_perform_promise_then(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::PerformPromiseThen);
    }

    pub unsafe fn lower_js_promise_resolve(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::PromiseResolve);
    }

    pub unsafe fn lower_js_reject_promise(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::RejectPromise);
    }

    pub unsafe fn lower_js_resolve_promise(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ResolvePromise);
    }

    pub unsafe fn lower_js_async_function_await(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::AsyncFunctionAwait);
    }

    /// Helpers to replace existing nodes with a generic call.
    pub unsafe fn replace_with_builtin_call(this: *mut Self, node: *mut Node, builtin: Builtin) {
        let flags = frame_state_flag_for_call(node);
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        Self::replace_with_builtin_call_callable(this, node, callable, flags);
    }

    pub unsafe fn replace_with_builtin_call_callable(
        this: *mut Self,
        node: *mut Node,
        callable: Callable,
        flags: Flags<CallDescriptorFlag, u32>,
    ) {
        Self::replace_with_builtin_call_callable_with_properties(
            this,
            node,
            callable,
            flags,
            Operator::properties(Node::op(node)),
        );
    }

    pub unsafe fn replace_with_builtin_call_callable_with_properties(
        this: *mut Self,
        node: *mut Node,
        callable: Callable,
        flags: Flags<CallDescriptorFlag, u32>,
        properties: Flags<OperatorProperty, u8>,
    ) {
        let descriptor = callable.descriptor();
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &raw const descriptor,
            descriptor.get_stack_parameter_count(),
            flags,
            properties,
            StubCallMode::CallCodeObject,
        );
        let stub_code = JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code()));
        Node::insert_input(node, Self::zone(this), 0, stub_code);
        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }

    pub unsafe fn replace_with_runtime_call(this: *mut Self, node: *mut Node, f: FunctionId, nargs_override: i32) {
        let flags = frame_state_flag_for_call(node);
        let properties = Operator::properties(Node::op(node));
        let fun = Runtime::function_for_id(f);
        let nargs: i32 = if nargs_override < 0 { (*fun).nargs as i32 } else { nargs_override };
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            Self::zone(this),
            f,
            nargs,
            properties,
            flags,
            LazyDeoptOnThrow::new(false),
        );
        let ref_ = MachineGraph::external_constant(
            Self::jsgraph(this) as *mut MachineGraph,
            ExternalReference::create_function_id(f),
        );
        let arity = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, nargs);
        Node::insert_input(
            node,
            Self::zone(this),
            0,
            JSGraph::c_entry_stub_constant(Self::jsgraph(this), (*fun).result_size as i32, ArgvMode::Stack, false),
        );
        Node::insert_input(node, Self::zone(this), nargs.wrapping_add(1), ref_);
        Node::insert_input(node, Self::zone(this), nargs.wrapping_add(2), arity);
        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }

    pub unsafe fn replace_unary_op_with_builtin_call(this: *mut Self, node: *mut Node, builtin: Builtin) {
        // DCHECK(JSOperator::IsUnaryWithEmbeddedFeedback(node->opcode()));
        Self::replace_with_builtin_call(this, node, builtin);
    }

    pub unsafe fn lower_js_bitwise_not(this: *mut Self, node: *mut Node) {
        Self::replace_unary_op_with_builtin_call(this, node, builtin::BitwiseNot);
    }

    pub unsafe fn lower_js_decrement(this: *mut Self, node: *mut Node) {
        Self::replace_unary_op_with_builtin_call(this, node, builtin::Decrement);
    }

    pub unsafe fn lower_js_increment(this: *mut Self, node: *mut Node) {
        Self::replace_unary_op_with_builtin_call(this, node, builtin::Increment);
    }

    pub unsafe fn lower_js_negate(this: *mut Self, node: *mut Node) {
        Self::replace_unary_op_with_builtin_call(this, node, builtin::Negate);
    }

    pub unsafe fn replace_binary_op_with_builtin_call(
        this: *mut Self,
        node: *mut Node,
        builtin_without_feedback: Builtin,
        builtin_with_feedback: Builtin,
    ) {
        // DCHECK(JSOperator::is_binary_with_feedback(node->opcode()) ||
        //     (JSOperator::IsBinaryWithEmbeddedFeedback(node->opcode())));
        if Operator::value_input_count(Node::op(node)) > 2 {
            Node::remove_input(node, JSBinaryOpNode::feedback_vector_index());
        }
        Self::replace_with_builtin_call(this, node, builtin_without_feedback);
    }

    /// Binary ops.
    pub unsafe fn lower_js_add(this: *mut Self, node: *mut Node) {
        // Binary ops.
        Self::replace_binary_op_with_builtin_call(this, node, builtin::Add, builtin::Add_WithFeedback);
    }

    pub unsafe fn lower_js_bitwise_and(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(this, node, builtin::BitwiseAnd, builtin::BitwiseAnd_WithFeedback);
    }

    pub unsafe fn lower_js_bitwise_or(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(this, node, builtin::BitwiseOr, builtin::BitwiseOr_WithFeedback);
    }

    pub unsafe fn lower_js_bitwise_xor(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(this, node, builtin::BitwiseXor, builtin::BitwiseXor_WithFeedback);
    }

    pub unsafe fn lower_js_divide(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(this, node, builtin::Divide, builtin::Divide_WithFeedback);
    }

    pub unsafe fn lower_js_exponentiate(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(
            this,
            node,
            builtin::Exponentiate,
            builtin::Exponentiate_WithFeedback,
        );
    }

    pub unsafe fn lower_js_modulus(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(this, node, builtin::Modulus, builtin::Modulus_WithFeedback);
    }

    pub unsafe fn lower_js_multiply(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(this, node, builtin::Multiply, builtin::Multiply_WithFeedback);
    }

    pub unsafe fn lower_js_shift_left(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(this, node, builtin::ShiftLeft, builtin::ShiftLeft_WithFeedback);
    }

    pub unsafe fn lower_js_shift_right(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(this, node, builtin::ShiftRight, builtin::ShiftRight_WithFeedback);
    }

    pub unsafe fn lower_js_shift_right_logical(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(
            this,
            node,
            builtin::ShiftRightLogical,
            builtin::ShiftRightLogical_WithFeedback,
        );
    }

    pub unsafe fn lower_js_subtract(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(this, node, builtin::Subtract, builtin::Subtract_WithFeedback);
    }

    /// Compare ops.
    pub unsafe fn lower_js_equal(this: *mut Self, node: *mut Node) {
        // Compare ops.
        Self::replace_binary_op_with_builtin_call(this, node, builtin::Equal, builtin::Equal_WithEmbeddedFeedback);
    }

    pub unsafe fn lower_js_greater_than(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(
            this,
            node,
            builtin::GreaterThan,
            builtin::GreaterThan_WithEmbeddedFeedback,
        );
    }

    pub unsafe fn lower_js_greater_than_or_equal(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(
            this,
            node,
            builtin::GreaterThanOrEqual,
            builtin::GreaterThanOrEqual_WithEmbeddedFeedback,
        );
    }

    pub unsafe fn lower_js_instance_of(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(this, node, builtin::InstanceOf, builtin::InstanceOf_WithFeedback);
    }

    pub unsafe fn lower_js_less_than(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(
            this,
            node,
            builtin::LessThan,
            builtin::LessThan_WithEmbeddedFeedback,
        );
    }

    pub unsafe fn lower_js_less_than_or_equal(this: *mut Self, node: *mut Node) {
        Self::replace_binary_op_with_builtin_call(
            this,
            node,
            builtin::LessThanOrEqual,
            builtin::LessThanOrEqual_WithEmbeddedFeedback,
        );
    }

    pub unsafe fn lower_js_strict_equal(this: *mut Self, node: *mut Node) {
        // The === operator doesn't need the current context.
        NodeProperties::replace_context_input(node, JSGraph::no_context_constant(Self::jsgraph(this)).to_node_ptr());
        rt::dcheck!(Operator::control_input_count(Node::op(node)) == 1);
        Node::remove_input(node, NodeProperties::first_control_index(node));
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::StrictEqual);
        Self::replace_with_builtin_call_callable_with_properties(
            this,
            node,
            callable,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
        );
    }
}

/// The megamorphic load/store builtin can be used as a performance optimization
/// in some cases - unlike the full builtin, the megamorphic builtin does fewer
/// checks and does not collect feedback.
pub unsafe fn should_use_megamorphic_access_builtin(
    source: *const FeedbackSource,
    name: OptionalNameRef,
    mode: AccessMode,
    broker: *mut JSHeapBroker,
) -> bool {
    let feedback = JSHeapBroker::get_feedback_for_property_access(broker, source, mode, name, false);
    if matches!((*feedback).kind(), ProcessedFeedbackKind::ElementAccess) {
        return ZoneVector::empty(ElementAccessFeedback::transition_groups(ProcessedFeedback::as_element_access(
            feedback,
        )));
    } else if matches!((*feedback).kind(), ProcessedFeedbackKind::NamedAccess) {
        return ZoneVector::empty(NamedAccessFeedback::maps(ProcessedFeedback::as_named_access(feedback)));
    } else if matches!((*feedback).kind(), ProcessedFeedbackKind::Insufficient)
        || matches!((*feedback).kind(), ProcessedFeedbackKind::Proxy)
    {
        return false;
    }
    unreachable!()
}

impl JSGenericLowering {
    pub unsafe fn lower_js_detach_context_cell(this: *mut Self, node: *mut Node) {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSDetachContextCell));
        let index = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node));
        Node::replace_input(
            node,
            2,
            MachineGraph::int_ptr_constant(Self::jsgraph(this) as *mut MachineGraph, index as isize),
        );
        Self::replace_with_builtin_call(this, node, builtin::DetachContextCell);
    }

    pub unsafe fn lower_js_has_property(this: *mut Self, node: *mut Node) {
        let n = JSHasPropertyNode::new(node);
        let p = n.parameters();
        if !(*PropertyAccess::feedback(p)).is_valid() {
            Node::remove_input(node, JSHasPropertyNode::feedback_vector_index());
            Self::replace_with_builtin_call(this, node, builtin::HasProperty);
        } else {
            Node::insert_input(
                n.base.base.arrow(),
                Self::zone(this),
                2,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::replace_with_builtin_call(this, node, builtin::KeyedHasIC);
        }
    }

    pub unsafe fn lower_js_load_property(this: *mut Self, node: *mut Node) {
        let n = JSLoadPropertyNode::new(node);
        let p = n.parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(Node::opcode(outer_state), IrOpcodeValue::FrameState) {
            Node::remove_input(n.base.base.arrow(), JSLoadPropertyNode::feedback_vector_index());
            Node::insert_input(
                n.base.base.arrow(),
                Self::zone(this),
                2,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::replace_with_builtin_call(
                this,
                node,
                if should_use_megamorphic_access_builtin(
                    PropertyAccess::feedback(p),
                    OptionalNameRef::new(),
                    AccessMode::Load,
                    Self::broker(this),
                ) {
                    builtin::KeyedLoadICTrampoline_Megamorphic
                } else {
                    builtin::KeyedLoadICTrampoline
                },
            );
        } else {
            Node::insert_input(
                n.base.base.arrow(),
                Self::zone(this),
                2,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::replace_with_builtin_call(
                this,
                node,
                if should_use_megamorphic_access_builtin(
                    PropertyAccess::feedback(p),
                    OptionalNameRef::new(),
                    AccessMode::Load,
                    Self::broker(this),
                ) {
                    builtin::KeyedLoadIC_Megamorphic
                } else {
                    builtin::KeyedLoadIC
                },
            );
        }
    }

    pub unsafe fn lower_js_load_named(this: *mut Self, node: *mut Node) {
        let n = JSLoadNamedNode::new(node);
        let p = n.parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !(*NamedAccess::feedback(p)).is_valid() {
            Node::remove_input(n.base.base.arrow(), JSLoadNamedNode::feedback_vector_index());
            Node::insert_input(
                node,
                Self::zone(this),
                1,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Self::replace_with_builtin_call(this, node, builtin::GetProperty);
        } else if !matches!(Node::opcode(outer_state), IrOpcodeValue::FrameState) {
            Node::remove_input(n.base.base.arrow(), JSLoadNamedNode::feedback_vector_index());
            Node::insert_input(
                node,
                Self::zone(this),
                1,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::insert_input(
                node,
                Self::zone(this),
                2,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(NamedAccess::feedback(p)) as isize,
                ),
            );
            Self::replace_with_builtin_call(
                this,
                node,
                if should_use_megamorphic_access_builtin(
                    NamedAccess::feedback(p),
                    OptionalNameRef::from_ref_name_ref(NamedAccess::name(p)),
                    AccessMode::Load,
                    Self::broker(this),
                ) {
                    builtin::LoadICTrampoline_Megamorphic
                } else {
                    builtin::LoadICTrampoline
                },
            );
        } else {
            Node::insert_input(
                node,
                Self::zone(this),
                1,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::insert_input(
                node,
                Self::zone(this),
                2,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(NamedAccess::feedback(p)) as isize,
                ),
            );
            Self::replace_with_builtin_call(
                this,
                node,
                if should_use_megamorphic_access_builtin(
                    NamedAccess::feedback(p),
                    OptionalNameRef::from_ref_name_ref(NamedAccess::name(p)),
                    AccessMode::Load,
                    Self::broker(this),
                ) {
                    builtin::LoadIC_Megamorphic
                } else {
                    builtin::LoadIC
                },
            );
        }
    }

    pub unsafe fn lower_js_load_named_from_super(this: *mut Self, node: *mut Node) {
        let n = JSLoadNamedFromSuperNode::new(node);
        let p = n.parameters();
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Node inputs: receiver, home object, FeedbackVector.
        // LoadSuperIC expects: receiver, lookup start object, name, slot,
        // FeedbackVector.
        effect = TFGraph::new_node_node_node_operator(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                JSGraph::simplified(Self::jsgraph(this)),
                &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            ),
            n.home_object(),
            effect,
            control,
        );
        let home_object_map = effect;
        effect = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                JSGraph::simplified(Self::jsgraph(this)),
                &AccessBuilder::for_map_prototype(),
            ),
            home_object_map,
            effect,
            control,
        );
        let home_object_proto = effect;
        Node::replace_input(n.base.base.arrow(), JSLoadNamedFromSuperNode::home_object_index(), home_object_proto);
        NodeProperties::replace_effect_input(node, effect, 0);
        // If the code below will be used for the invalid feedback case, it needs to
        // be double-checked that the FeedbackVector parameter will be the
        // UndefinedConstant.
        rt::dcheck!((*NamedAccess::feedback(p)).is_valid());
        Node::insert_input(
            node,
            Self::zone(this),
            2,
            JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                NamedAccess::name(p).base.base,
                Self::broker(this),
            ),
        );
        Node::insert_input(
            node,
            Self::zone(this),
            3,
            MachineGraph::tagged_index_constant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(NamedAccess::feedback(p)) as isize,
            ),
        );
        Self::replace_with_builtin_call(this, node, builtin::LoadSuperIC);
    }

    pub unsafe fn lower_js_load_global(this: *mut Self, node: *mut Node) {
        let n = JSLoadGlobalNode::new(node);
        let p = n.parameters();
        let flags = frame_state_flag_for_call(node);
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(Node::opcode(outer_state), IrOpcodeValue::FrameState) {
            Node::remove_input(n.base.base.arrow(), JSLoadGlobalNode::feedback_vector_index());
            Node::insert_input(
                node,
                Self::zone(this),
                0,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    LoadGlobalParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::insert_input(
                node,
                Self::zone(this),
                1,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(LoadGlobalParameters::feedback(p)) as isize,
                ),
            );
            let callable = CodeFactory::load_global_ic(Self::isolate(this), LoadGlobalParameters::typeof_mode(p));
            Self::replace_with_builtin_call_callable(this, node, callable, flags);
        } else {
            Node::insert_input(
                node,
                Self::zone(this),
                0,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    LoadGlobalParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::insert_input(
                node,
                Self::zone(this),
                1,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(LoadGlobalParameters::feedback(p)) as isize,
                ),
            );
            let callable = CodeFactory::load_global_ic_in_optimized_code(
                Self::isolate(this),
                LoadGlobalParameters::typeof_mode(p),
            );
            Self::replace_with_builtin_call_callable(this, node, callable, flags);
        }
    }

    pub unsafe fn lower_js_get_iterator(this: *mut Self, node: *mut Node) {
        // TODO(v8:9625): Currently, the GetIterator operator is desugared in the
        // native context specialization phase. Thus, the following generic lowering
        // is not reachable unless that phase is disabled (e.g. for
        // native-context-independent code).
        // We can add a check in native context specialization to avoid desugaring
        // the GetIterator operator when feedback is megamorphic. This would reduce
        // the size of the compiled code as it would insert 1 call to the builtin
        // instead of 2 calls resulting from the generic lowering of the load_named
        // and Call operators.

        let n = JSGetIteratorNode::new(node);
        let p = n.parameters();
        let load_slot = MachineGraph::tagged_index_constant(
            Self::jsgraph(this) as *mut MachineGraph,
            (*GetIteratorParameters::load_feedback(p)).slot.to_int() as isize,
        );
        let call_slot = MachineGraph::tagged_index_constant(
            Self::jsgraph(this) as *mut MachineGraph,
            (*GetIteratorParameters::call_feedback(p)).slot.to_int() as isize,
        );
        Node::insert_input(node, Self::zone(this), 1, load_slot);
        Node::insert_input(node, Self::zone(this), 2, call_slot);
        Self::replace_with_builtin_call(this, node, builtin::GetIteratorWithFeedback);
    }

    pub unsafe fn lower_js_set_keyed_property(this: *mut Self, node: *mut Node) {
        let n = JSSetKeyedPropertyNode::new(node);
        let p = n.parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(Node::opcode(outer_state), IrOpcodeValue::FrameState) {
            Node::remove_input(n.base.base.arrow(), JSSetKeyedPropertyNode::feedback_vector_index());
            Node::insert_input(
                node,
                Self::zone(this),
                3,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            // KeyedStoreIC is currently a base class for multiple keyed property store
            // operations and contains mixed logic for set and define operations,
            // the paths are controlled by feedback.
            // TODO(v8:12548): refactor SetKeyedIC as a subclass of KeyedStoreIC, which
            // can be called here.
            Self::replace_with_builtin_call(
                this,
                node,
                if should_use_megamorphic_access_builtin(
                    PropertyAccess::feedback(p),
                    OptionalNameRef::new(),
                    AccessMode::Store,
                    Self::broker(this),
                ) {
                    builtin::KeyedStoreICTrampoline_Megamorphic
                } else {
                    builtin::KeyedStoreICTrampoline
                },
            );
        } else {
            Node::insert_input(
                node,
                Self::zone(this),
                3,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::replace_with_builtin_call(
                this,
                node,
                if should_use_megamorphic_access_builtin(
                    PropertyAccess::feedback(p),
                    OptionalNameRef::new(),
                    AccessMode::Store,
                    Self::broker(this),
                ) {
                    builtin::KeyedStoreIC_Megamorphic
                } else {
                    builtin::KeyedStoreIC
                },
            );
        }
    }

    pub unsafe fn lower_js_define_keyed_own_property(this: *mut Self, node: *mut Node) {
        let n = JSDefineKeyedOwnPropertyNode::new(node);
        let p = n.parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(Node::opcode(outer_state), IrOpcodeValue::FrameState) {
            Node::remove_input(n.base.base.arrow(), JSDefineKeyedOwnPropertyNode::feedback_vector_index());
            Node::insert_input(
                node,
                Self::zone(this),
                4,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::replace_with_builtin_call(this, node, builtin::DefineKeyedOwnICTrampoline);
        } else {
            Node::insert_input(
                node,
                Self::zone(this),
                4,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::replace_with_builtin_call(this, node, builtin::DefineKeyedOwnIC);
        }
    }

    pub unsafe fn lower_js_set_named_property(this: *mut Self, node: *mut Node) {
        let n = JSSetNamedPropertyNode::new(node);
        let p = n.parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !(*NamedAccess::feedback(p)).is_valid() {
            Node::remove_input(n.base.base.arrow(), JSSetNamedPropertyNode::feedback_vector_index());
            Node::insert_input(
                node,
                Self::zone(this),
                1,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Self::replace_with_runtime_call(this, node, FunctionId::SetNamedProperty, -1);
        } else if !matches!(Node::opcode(outer_state), IrOpcodeValue::FrameState) {
            Node::remove_input(n.base.base.arrow(), JSSetNamedPropertyNode::feedback_vector_index());
            Node::insert_input(
                node,
                Self::zone(this),
                1,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::insert_input(
                node,
                Self::zone(this),
                3,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(NamedAccess::feedback(p)) as isize,
                ),
            );
            // StoreIC is currently a base class for multiple property store operations
            // and contains mixed logic for named and keyed, set and define operations,
            // the paths are controlled by feedback.
            // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can
            // be called here.
            Self::replace_with_builtin_call(
                this,
                node,
                if should_use_megamorphic_access_builtin(
                    NamedAccess::feedback(p),
                    OptionalNameRef::new(),
                    AccessMode::Store,
                    Self::broker(this),
                ) {
                    builtin::StoreICTrampoline_Megamorphic
                } else {
                    builtin::StoreICTrampoline
                },
            );
        } else {
            Node::insert_input(
                node,
                Self::zone(this),
                1,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::insert_input(
                node,
                Self::zone(this),
                3,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(NamedAccess::feedback(p)) as isize,
                ),
            );
            Self::replace_with_builtin_call(
                this,
                node,
                if should_use_megamorphic_access_builtin(
                    NamedAccess::feedback(p),
                    OptionalNameRef::new(),
                    AccessMode::Store,
                    Self::broker(this),
                ) {
                    builtin::StoreIC_Megamorphic
                } else {
                    builtin::StoreIC
                },
            );
        }
    }

    pub unsafe fn lower_js_define_named_own_property(this: *mut Self, node: *mut Node) {
        let flags = frame_state_flag_for_call(node);
        let n = JSDefineNamedOwnPropertyNode::new(node);
        let p = n.parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(Node::opcode(outer_state), IrOpcodeValue::FrameState) {
            Node::remove_input(n.base.base.arrow(), JSDefineNamedOwnPropertyNode::feedback_vector_index());
            Node::insert_input(
                node,
                Self::zone(this),
                1,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    DefineNamedOwnPropertyParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::insert_input(
                node,
                Self::zone(this),
                3,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(DefineNamedOwnPropertyParameters::feedback(p)) as isize,
                ),
            );
            let callable: Callable = if DefineNamedOwnPropertyParameters::in_literal(p) {
                CodeFactory::define_named_own_in_literal_ic(Self::isolate(this))
            } else {
                CodeFactory::define_named_own_ic(Self::isolate(this))
            };
            Self::replace_with_builtin_call_callable(this, node, callable, flags);
        } else {
            Node::insert_input(
                node,
                Self::zone(this),
                1,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    DefineNamedOwnPropertyParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::insert_input(
                node,
                Self::zone(this),
                3,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(DefineNamedOwnPropertyParameters::feedback(p)) as isize,
                ),
            );
            let callable: Callable = if DefineNamedOwnPropertyParameters::in_literal(p) {
                CodeFactory::define_named_own_in_literal_ic_in_optimized_code(Self::isolate(this))
            } else {
                CodeFactory::define_named_own_ic_in_optimized_code(Self::isolate(this))
            };
            Self::replace_with_builtin_call_callable(this, node, callable, flags);
        }
    }

    pub unsafe fn lower_js_store_global(this: *mut Self, node: *mut Node) {
        let n = JSStoreGlobalNode::new(node);
        let p = n.parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(Node::opcode(outer_state), IrOpcodeValue::FrameState) {
            Node::remove_input(n.base.base.arrow(), JSStoreGlobalNode::feedback_vector_index());
            Node::insert_input(
                node,
                Self::zone(this),
                0,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    StoreGlobalParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::insert_input(
                node,
                Self::zone(this),
                2,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(StoreGlobalParameters::feedback(p)) as isize,
                ),
            );
            Self::replace_with_builtin_call(this, node, builtin::StoreGlobalICTrampoline);
        } else {
            Node::insert_input(
                node,
                Self::zone(this),
                0,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    StoreGlobalParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::insert_input(
                node,
                Self::zone(this),
                2,
                MachineGraph::tagged_index_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(StoreGlobalParameters::feedback(p)) as isize,
                ),
            );
            Self::replace_with_builtin_call(this, node, builtin::StoreGlobalIC);
        }
    }

    pub unsafe fn lower_js_define_keyed_own_property_in_literal(this: *mut Self, node: *mut Node) {
        let n = JSDefineKeyedOwnPropertyInLiteralNode::new(node);
        let p = n.parameters();
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        Node::insert_input(
            node,
            Self::zone(this),
            5,
            MachineGraph::tagged_index_constant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(FeedbackParameter::feedback(p)) as isize,
            ),
        );
        Self::replace_with_runtime_call(this, node, FunctionId::DefineKeyedOwnPropertyInLiteral, -1);
    }

    pub unsafe fn lower_js_store_in_array_literal(this: *mut Self, node: *mut Node) {
        let n = JSStoreInArrayLiteralNode::new(node);
        let p = n.parameters();
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        Node::insert_input(
            node,
            Self::zone(this),
            3,
            MachineGraph::tagged_index_constant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(FeedbackParameter::feedback(p)) as isize,
            ),
        );
        Self::replace_with_builtin_call(this, node, builtin::StoreInArrayLiteralIC);
    }

    pub unsafe fn lower_js_delete_property(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::DeleteProperty);
    }

    pub unsafe fn lower_js_get_super_constructor(this: *mut Self, node: *mut Node) {
        let active_function = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                JSGraph::simplified(Self::jsgraph(this)),
                &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            ),
            active_function,
            effect,
            control,
        );
        let function_map = effect;
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        Node::replace_input(node, 0, function_map);
        Node::replace_input(node, 1, effect);
        Node::replace_input(node, 2, control);
        Node::trim_input_count(node, 3);
        NodeProperties::change_op(
            node,
            SimplifiedOperatorBuilder::load_field(
                JSGraph::simplified(Self::jsgraph(this)),
                &AccessBuilder::for_map_prototype(),
            ),
        );
    }

    pub unsafe fn lower_js_find_non_default_constructor_or_construct(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::FindNonDefaultConstructorOrConstruct);
    }

    pub unsafe fn lower_js_has_in_prototype_chain(this: *mut Self, node: *mut Node) {
        Self::replace_with_runtime_call(this, node, FunctionId::HasInPrototypeChain, -1);
    }

    pub unsafe fn lower_js_ordinary_has_instance(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::OrdinaryHasInstance);
    }

    pub unsafe fn lower_js_has_context_extension(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_load_context_no_cell(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_load_context(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_store_context_no_cell(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_store_context(this: *mut Self, node: *mut Node) {
        // Eliminated in context specialization.
        unreachable!()
    }

    pub unsafe fn lower_js_create(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::FastNewObject);
    }

    pub unsafe fn lower_js_create_arguments(this: *mut Self, node: *mut Node) {
        let type_ = *create_arguments_type_of(Node::op(node));
        match type_ {
            CreateArgumentsType::MappedArguments => {
                Self::replace_with_runtime_call(this, node, FunctionId::NewSloppyArguments, -1);
            }
            CreateArgumentsType::UnmappedArguments => {
                Self::replace_with_runtime_call(this, node, FunctionId::NewStrictArguments, -1);
            }
            CreateArgumentsType::RestParameter => {
                Self::replace_with_runtime_call(this, node, FunctionId::NewRestParameter, -1);
            }
        }
    }

    pub unsafe fn lower_js_create_array(this: *mut Self, node: *mut Node) {
        let p = create_array_parameters_of(Node::op(node));
        let arity = CreateArrayParameters::arity(p) as i32;
        let interface_descriptor = ArrayConstructorDescriptor::new();
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &raw const interface_descriptor.base.base.base,
            arity.wrapping_add(1),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            Operator::properties(Node::op(node)),
            StubCallMode::CallCodeObject,
        );
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        // DCHECK_EQ(interface_descriptor.get_stack_parameter_count(), 0);
        let stub_code = JSGraph::array_constructor_stub_constant(Self::jsgraph(this)).to_node_ptr();
        let stub_arity =
            MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, js_parameter_count(arity));
        let site = CreateArrayParameters::site(p);
        let type_info: *mut Node = if site.has_value() {
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), site.value().base.base, Self::broker(this))
        } else {
            JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr()
        };
        let receiver = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        Node::insert_input(node, Self::zone(this), 0, stub_code);
        Node::insert_input(node, Self::zone(this), 3, stub_arity);
        Node::insert_input(node, Self::zone(this), 4, type_info);
        Node::insert_input(node, Self::zone(this), 5, receiver);
        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }

    pub unsafe fn lower_js_create_array_iterator(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_async_function_object(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_collection_iterator(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_bound_function(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_object_is_array(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_object(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::CreateObjectWithoutProperties);
    }

    pub unsafe fn lower_js_create_string_wrapper(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_parse_int(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::ParseInt);
    }

    pub unsafe fn lower_js_regexp_test(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::RegExpPrototypeTestFast);
    }

    pub unsafe fn lower_js_create_closure(this: *mut Self, node: *mut Node) {
        let n = JSCreateClosureNode::new(node);
        let shared_info = n.shared_info();
        Node::insert_input(
            node,
            Self::zone(this),
            0,
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), shared_info.base.base, Self::broker(this)),
        );
        // Preserve the control input so the call cannot float above a resumable
        // loop's switch_on_generator_state where its context input may be undefined.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::FastNewClosure);
        Self::replace_with_builtin_call_callable_with_properties(
            this,
            node,
            callable,
            frame_state_flag_for_call(node),
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
        );
    }

    pub unsafe fn lower_js_create_function_context(this: *mut Self, node: *mut Node) {
        let parameters = create_function_context_parameters_of(Node::op(node));
        let scope_info = (*parameters).scope_info();
        let slot_count = (*parameters).slot_count();
        let scope_type = (*parameters).scope_type();
        let flags = frame_state_flag_for_call(node);
        if slot_count <= ConstructorBuiltins::maximum_function_context_slots() {
            let callable = CodeFactory::fast_new_function_context(Self::isolate(this), scope_type);
            Node::insert_input(
                node,
                Self::zone(this),
                0,
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), scope_info.base.base, Self::broker(this)),
            );
            Node::insert_input(
                node,
                Self::zone(this),
                1,
                MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, slot_count),
            );
            Self::replace_with_builtin_call_callable(this, node, callable, flags);
        } else {
            Node::insert_input(
                node,
                Self::zone(this),
                0,
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), scope_info.base.base, Self::broker(this)),
            );
            Self::replace_with_runtime_call(this, node, FunctionId::NewFunctionContext, -1);
        }
    }

    pub unsafe fn lower_js_create_generator_object(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::CreateGeneratorObject);
    }

    pub unsafe fn lower_js_create_iter_result_object(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::CreateIterResultObject);
    }

    pub unsafe fn lower_js_create_string_iterator(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_key_value_array(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_promise(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_typed_array(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::CreateTypedArray);
    }

    pub unsafe fn lower_js_create_literal_array(this: *mut Self, node: *mut Node) {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.parameters();
        Node::insert_input(
            node,
            Self::zone(this),
            1,
            MachineGraph::tagged_index_constant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(CreateLiteralParameters::feedback(p)) as isize,
            ),
        );
        Node::insert_input(
            node,
            Self::zone(this),
            2,
            JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                CreateLiteralParameters::constant(p).base,
                Self::broker(this),
            ),
        );
        Node::insert_input(
            node,
            Self::zone(this),
            3,
            JSGraph::smi_constant(Self::jsgraph(this), CreateLiteralParameters::flags(p)),
        );
        // Use the CreateShallowArrayLiteral builtin only for shallow boilerplates
        // without properties up to the number of elements that the stubs can handle.
        if (CreateLiteralParameters::flags(p) & AggregateLiteralFlags::IsShallow as i32) != 0
            && CreateLiteralParameters::length(p) < ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_ARRAY_ELEMENTS
        {
            Self::replace_with_builtin_call(this, node, builtin::CreateShallowArrayLiteral);
        } else {
            Self::replace_with_builtin_call(this, node, builtin::CreateArrayFromSlowBoilerplate);
        }
    }

    pub unsafe fn lower_js_get_template_object(this: *mut Self, node: *mut Node) {
        let n = JSGetTemplateObjectNode::new(node);
        let p = n.parameters();
        let shared = GetTemplateObjectParameters::shared(p);
        let description = GetTemplateObjectParameters::description(p);
        Node::insert_input(
            node,
            Self::zone(this),
            0,
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), shared.base.base, Self::broker(this)),
        );
        Node::insert_input(
            node,
            Self::zone(this),
            1,
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), description.base.base, Self::broker(this)),
        );
        Node::insert_input(
            node,
            Self::zone(this),
            2,
            MachineGraph::uint_ptr_constant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(GetTemplateObjectParameters::feedback(p)) as usize,
            ),
        );
        Self::replace_with_builtin_call(this, node, builtin::GetTemplateObject);
    }

    pub unsafe fn lower_js_create_empty_literal_array(this: *mut Self, node: *mut Node) {
        let n = JSCreateEmptyLiteralArrayNode::new(node);
        let p = n.parameters();
        Node::insert_input(
            node,
            Self::zone(this),
            1,
            MachineGraph::tagged_index_constant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(FeedbackParameter::feedback(p)) as isize,
            ),
        );
        // Preserve the control input so the call cannot float above a resumable
        // loop's switch_on_generator_state.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::CreateEmptyArrayLiteral);
        Self::replace_with_builtin_call_callable_with_properties(
            this,
            node,
            callable,
            frame_state_flag_for_call(node),
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
        );
    }

    pub unsafe fn lower_js_create_array_from_iterable(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::IterableToListWithSymbolLookup);
    }

    pub unsafe fn lower_js_set_prototype_properties(this: *mut Self, node: *mut Node) {
        let p = set_prototype_properties_parameters_of(Node::op(node));
        let boilerplate_desc = JSGraph::heap_constant_no_hole(
            Self::jsgraph(this),
            Handle::from_handle(ObjectBoilerplateDescriptionRef::object(&raw const p.constant)),
        );
        let feedback_array = JSGraph::heap_constant_no_hole(
            Self::jsgraph(this),
            Handle::from_handle(JSHeapBroker::canonical_persistent_handle(
                Self::broker(this),
                FeedbackVector::closure_feedback_cell_array(p.source.vector.arrow().arrow()),
            )),
        );
        let slot = JSGraph::smi_constant(Self::jsgraph(this), FeedbackSource::index(&raw const p.source));
        // Shuffling inputs.
        // Before (from BytecodeGraphBuilder): {acc}
        Node::insert_input(node, Self::zone(this), 1, boilerplate_desc);
        Node::insert_input(node, Self::zone(this), 2, feedback_array);
        Node::insert_input(node, Self::zone(this), 3, slot);
        // After: {acc, boileplate, feedback_array, slot_idx}
        Self::replace_with_runtime_call(this, node, FunctionId::SetPrototypeProperties, -1);
    }

    pub unsafe fn lower_js_create_literal_object(this: *mut Self, node: *mut Node) {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.parameters();
        Node::insert_input(
            node,
            Self::zone(this),
            1,
            MachineGraph::tagged_index_constant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(CreateLiteralParameters::feedback(p)) as isize,
            ),
        );
        Node::insert_input(
            node,
            Self::zone(this),
            2,
            JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                CreateLiteralParameters::constant(p).base,
                Self::broker(this),
            ),
        );
        Node::insert_input(
            node,
            Self::zone(this),
            3,
            JSGraph::smi_constant(Self::jsgraph(this), CreateLiteralParameters::flags(p)),
        );
        // Use the CreateShallowObjectLiteratal builtin only for shallow boilerplates
        // without elements up to the number of properties that the stubs can handle.
        if (CreateLiteralParameters::flags(p) & AggregateLiteralFlags::IsShallow as i32) != 0
            && CreateLiteralParameters::length(p) <= ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES
        {
            Self::replace_with_builtin_call(this, node, builtin::CreateShallowObjectLiteral);
        } else {
            Self::replace_with_builtin_call(this, node, builtin::CreateObjectFromSlowBoilerplate);
        }
    }

    pub unsafe fn lower_js_clone_object(this: *mut Self, node: *mut Node) {
        let n = JSCloneObjectNode::new(node);
        let p = n.parameters();
        Node::insert_input(
            node,
            Self::zone(this),
            1,
            JSGraph::smi_constant(Self::jsgraph(this), CloneObjectParameters::flags(p)),
        );
        Node::insert_input(
            node,
            Self::zone(this),
            2,
            MachineGraph::tagged_index_constant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(CloneObjectParameters::feedback(p)) as isize,
            ),
        );
        Self::replace_with_builtin_call(this, node, builtin::CloneObjectIC);
    }

    pub unsafe fn lower_js_create_empty_literal_object(this: *mut Self, node: *mut Node) {
        Self::replace_with_builtin_call(this, node, builtin::CreateEmptyLiteralObject);
    }

    pub unsafe fn lower_js_create_literal_regexp(this: *mut Self, node: *mut Node) {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.parameters();
        Node::insert_input(
            node,
            Self::zone(this),
            1,
            MachineGraph::tagged_index_constant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(CreateLiteralParameters::feedback(p)) as isize,
            ),
        );
        Node::insert_input(
            node,
            Self::zone(this),
            2,
            JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                CreateLiteralParameters::constant(p).base,
                Self::broker(this),
            ),
        );
        Node::insert_input(
            node,
            Self::zone(this),
            3,
            JSGraph::smi_constant(Self::jsgraph(this), CreateLiteralParameters::flags(p)),
        );
        Self::replace_with_builtin_call(this, node, builtin::CreateRegExpLiteral);
    }

    pub unsafe fn lower_js_create_catch_context(this: *mut Self, node: *mut Node) {
        let scope_info = scope_info_of(Node::op(node));
        Node::insert_input(
            node,
            Self::zone(this),
            1,
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), scope_info.base.base, Self::broker(this)),
        );
        Self::replace_with_runtime_call(this, node, FunctionId::PushCatchContext, -1);
    }

    pub unsafe fn lower_js_create_with_context(this: *mut Self, node: *mut Node) {
        let scope_info = scope_info_of(Node::op(node));
        Node::insert_input(
            node,
            Self::zone(this),
            1,
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), scope_info.base.base, Self::broker(this)),
        );
        Self::replace_with_runtime_call(this, node, FunctionId::PushWithContext, -1);
    }

    pub unsafe fn lower_js_create_block_context(this: *mut Self, node: *mut Node) {
        let scope_info = scope_info_of(Node::op(node));
        Node::insert_input(
            node,
            Self::zone(this),
            0,
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), scope_info.base.base, Self::broker(this)),
        );
        Self::replace_with_runtime_call(this, node, FunctionId::PushBlockContext, -1);
    }

    /// TODO(jgruber,v8:8888): Should this collect feedback?
    pub unsafe fn lower_js_construct_forward_varargs(this: *mut Self, node: *mut Node) {
        let p = *construct_forward_varargs_parameters_of(Node::op(node));
        let arg_count = p.arity().wrapping_sub(2) as i32;
        let flags = frame_state_flag_for_call(node);
        let callable = CodeFactory::construct_forward_varargs(Self::isolate(this));
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        rt::dcheck!(callable.descriptor().get_stack_parameter_count() == 0);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &callable.descriptor(),
            arg_count.wrapping_add(1),
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code()));
        let stub_arity =
            MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, js_parameter_count(arg_count));
        let start_index = MachineGraph::uint32_constant(Self::jsgraph(this) as *mut MachineGraph, p.start_index());
        let receiver = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        Node::insert_input(node, Self::zone(this), 0, stub_code);
        Node::insert_input(node, Self::zone(this), 3, stub_arity);
        Node::insert_input(node, Self::zone(this), 4, start_index);
        Node::insert_input(node, Self::zone(this), 5, receiver);
        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }

    pub unsafe fn lower_js_construct_forward_all_args(this: *mut Self, node: *mut Node) {
        // Inlined JSConstructForwardAllArgs are reduced earlier in the pipeline in
        // JSCallReducer.
        rt::dcheck!(!matches!(
            Node::opcode(FrameState::new(NodeProperties::get_frame_state_input(node)).outer_frame_state()),
            IrOpcodeValue::FrameState
        ));
        let n = JSConstructForwardAllArgsNode::new(node);
        // Call a builtin for forwarding the arguments of non-inlined (i.e. outermost)
        // frames.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::ConstructForwardAllArgs);
        rt::dcheck!(callable.descriptor().get_stack_parameter_count() == 0);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &callable.descriptor(),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code()));
        // Shuffling inputs.
        // Before: {target, new target, feedback vector}
        Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
        Node::insert_input(node, Self::zone(this), 0, stub_code);
        // After: {code, target, new target}
        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }

    pub unsafe fn lower_js_construct(this: *mut Self, node: *mut Node) {
        let n = JSConstructNode::new(node);
        let p = JSConstructNode::parameters(&raw const n);
        let arg_count = ConstructParameters::arity_without_implicit_args(p);
        let flags = frame_state_flag_for_call(node);
        let stack_argument_count = arg_count.wrapping_add(LOWER_JS_CONSTRUCT_RECEIVER);
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::Construct);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &callable.descriptor(),
            stack_argument_count,
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code()));
        let stub_arity =
            MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, js_parameter_count(arg_count));
        let receiver = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
        Node::insert_input(node, Self::zone(this), 0, stub_code);
        Node::insert_input(node, Self::zone(this), 3, stub_arity);
        Node::insert_input(node, Self::zone(this), 4, receiver);
        // After: {code, target, new_target, arity, receiver, ...args}.

        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }
}

pub const LOWER_JS_CONSTRUCT_RECEIVER: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn lower_js_construct_with_array_like(this: *mut Self, node: *mut Node) {
        let n = JSConstructWithArrayLikeNode::new(node);
        let p = JSConstructWithArrayLikeNode::parameters(&raw const n);
        let flags = frame_state_flag_for_call(node);
        let arg_count = ConstructParameters::arity_without_implicit_args(p);
        rt::dcheck!(arg_count == 1);
        let stack_argument_count =
            arg_count.wrapping_sub(ARGUMENT_LIST).wrapping_add(LOWER_JS_CONSTRUCT_WITH_ARRAY_LIKE_RECEIVER);
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::ConstructWithArrayLike);
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        rt::dcheck!(callable.descriptor().get_stack_parameter_count() == 0);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &callable.descriptor(),
            stack_argument_count,
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code()));
        let receiver = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
        Node::insert_input(node, Self::zone(this), 0, stub_code);
        Node::insert_input(node, Self::zone(this), 4, receiver);
        // After: {code, target, new_target, arguments_list, receiver}.

        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }
}

pub const LOWER_JS_CONSTRUCT_WITH_ARRAY_LIKE_RECEIVER: i32 = 1;

pub const ARGUMENT_LIST: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn lower_js_construct_with_spread(this: *mut Self, node: *mut Node) {
        let n = JSConstructWithSpreadNode::new(node);
        let p = JSConstructWithSpreadNode::parameters(&raw const n);
        let arg_count = ConstructParameters::arity_without_implicit_args(p);
        rt::dcheck!(arg_count >= 1);
        let flags = frame_state_flag_for_call(node);
        let stack_argument_count =
            arg_count.wrapping_add(LOWER_JS_CONSTRUCT_WITH_SPREAD_RECEIVER).wrapping_sub(THE_SPREAD);
        let callable = CodeFactory::construct_with_spread(Self::isolate(this));
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        rt::dcheck!(callable.descriptor().get_stack_parameter_count() == 0);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &callable.descriptor(),
            stack_argument_count,
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code()));
        // We pass the spread in a register, not on the stack.
        let stub_arity = MachineGraph::int32_constant(
            Self::jsgraph(this) as *mut MachineGraph,
            js_parameter_count(arg_count.wrapping_sub(THE_SPREAD)),
        );
        let receiver = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        rt::dcheck!(
            JSCallOrConstructNode::feedback_vector_index(&raw const n.base)
                > JSCallOrConstructNode::last_argument_index(&raw const n.base)
        );
        Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
        let spread = Node::remove_input(node, JSCallOrConstructNode::last_argument_index(&raw const n.base));
        Node::insert_input(node, Self::zone(this), 0, stub_code);
        Node::insert_input(node, Self::zone(this), 3, stub_arity);
        Node::insert_input(node, Self::zone(this), 4, spread);
        Node::insert_input(node, Self::zone(this), 5, receiver);
        // After: {code, target, new_target, arity, spread, receiver, ...args}.

        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }
}

pub const LOWER_JS_CONSTRUCT_WITH_SPREAD_RECEIVER: i32 = 1;

/// Included in `arg_count`.
pub const THE_SPREAD: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn lower_js_call_forward_varargs(this: *mut Self, node: *mut Node) {
        let p = *call_forward_varargs_parameters_of(Node::op(node));
        let arg_count = p.arity().wrapping_sub(2) as i32;
        let flags = frame_state_flag_for_call(node);
        let callable = CodeFactory::call_forward_varargs(Self::isolate(this));
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &callable.descriptor(),
            arg_count.wrapping_add(1),
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code()));
        let stub_arity =
            MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, js_parameter_count(arg_count));
        let start_index = MachineGraph::uint32_constant(Self::jsgraph(this) as *mut MachineGraph, p.start_index());
        Node::insert_input(node, Self::zone(this), 0, stub_code);
        Node::insert_input(node, Self::zone(this), 2, stub_arity);
        Node::insert_input(node, Self::zone(this), 3, start_index);
        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }

    pub unsafe fn lower_js_call(this: *mut Self, node: *mut Node) {
        let n = JSCallNode::new(node);
        let p = JSCallNode::parameters(&raw const n);
        let arg_count = CallParameters::arity_without_implicit_args(p);
        let mode = CallParameters::convert_mode(p);
        Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
        let callable = CodeFactory::call(Self::isolate(this), mode);
        let flags = frame_state_flag_for_call(node);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &callable.descriptor(),
            arg_count.wrapping_add(1),
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code()));
        let stub_arity =
            MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, js_parameter_count(arg_count));
        Node::insert_input(node, Self::zone(this), 0, stub_code);
        Node::insert_input(node, Self::zone(this), 2, stub_arity);
        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }

    pub unsafe fn lower_js_call_with_array_like(this: *mut Self, node: *mut Node) {
        let n = JSCallWithArrayLikeNode::new(node);
        let p = JSCallWithArrayLikeNode::parameters(&raw const n);
        let arg_count = CallParameters::arity_without_implicit_args(p);
        rt::dcheck!(arg_count == 1); // The arraylike object.
        let flags = frame_state_flag_for_call(node);
        let stack_argument_count =
            arg_count.wrapping_sub(ARGUMENTS_LIST).wrapping_add(LOWER_JS_CALL_WITH_ARRAY_LIKE_RECEIVER);
        let callable = CodeFactory::call_with_array_like(Self::isolate(this));
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &callable.descriptor(),
            stack_argument_count,
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code()));
        let receiver = JSCallWithArrayLikeNode::receiver(&raw const n).to_node_ptr();
        let arguments_list = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        // Shuffling inputs.
        // Before: {target, receiver, arguments_list, vector}.

        Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
        Node::insert_input(node, Self::zone(this), 0, stub_code);
        Node::replace_input(node, 2, arguments_list);
        Node::replace_input(node, 3, receiver);
        // After: {code, target, arguments_list, receiver}.

        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }
}

pub const ARGUMENTS_LIST: i32 = 1;

pub const LOWER_JS_CALL_WITH_ARRAY_LIKE_RECEIVER: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn lower_js_call_with_spread(this: *mut Self, node: *mut Node) {
        let n = JSCallWithSpreadNode::new(node);
        let p = JSCallWithSpreadNode::parameters(&raw const n);
        let arg_count = CallParameters::arity_without_implicit_args(p);
        rt::dcheck!(arg_count >= 1); // At least the spread.
        let flags = frame_state_flag_for_call(node);
        let stack_argument_count = arg_count
            .wrapping_sub(LOWER_JS_CALL_WITH_SPREAD_THE_SPREAD)
            .wrapping_add(LOWER_JS_CALL_WITH_SPREAD_RECEIVER);
        let callable = CodeFactory::call_with_spread(Self::isolate(this));
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        rt::dcheck!(callable.descriptor().get_stack_parameter_count() == 0);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &callable.descriptor(),
            stack_argument_count,
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code()));
        // We pass the spread in a register, not on the stack.
        let stub_arity = MachineGraph::int32_constant(
            Self::jsgraph(this) as *mut MachineGraph,
            js_parameter_count(arg_count.wrapping_sub(LOWER_JS_CALL_WITH_SPREAD_THE_SPREAD)),
        );
        // Shuffling inputs.
        // Before: {target, receiver, ...args, spread, vector}.

        Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
        let spread = Node::remove_input(node, JSCallOrConstructNode::last_argument_index(&raw const n.base));
        Node::insert_input(node, Self::zone(this), 0, stub_code);
        Node::insert_input(node, Self::zone(this), 2, stub_arity);
        Node::insert_input(node, Self::zone(this), 3, spread);
        // After: {code, target, arity, spread, receiver, ...args}.

        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
    }
}

pub const LOWER_JS_CALL_WITH_SPREAD_RECEIVER: i32 = 1;

pub const LOWER_JS_CALL_WITH_SPREAD_THE_SPREAD: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn lower_js_call_runtime(this: *mut Self, node: *mut Node) {
        let p = call_runtime_parameters_of(Node::op(node));
        Self::replace_with_runtime_call(this, node, (*p).id(), (*p).arity() as i32);
    }

    /// Will be lowered in SimplifiedLowering.
    pub unsafe fn lower_js_wasm_call(this: *mut Self, node: *mut Node) {}

    pub unsafe fn lower_js_for_in_prepare(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_for_in_next(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_for_of_next(this: *mut Self, node: *mut Node) {
        let n = JSForOfNextNode::new(node);
        let p = n.parameters();
        let call_slot =
            JSGraph::smi_constant(Self::jsgraph(this), (*ForOfNextParameters::call_feedback(p)).slot.to_int());
        Node::insert_input(node, Self::zone(this), 3, call_slot);
        Self::replace_with_builtin_call(this, node, builtin::ForOfNext);
    }

    pub unsafe fn lower_js_load_message(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_store_message(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_load_module(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_store_module(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_get_import_meta(this: *mut Self, node: *mut Node) {
        Self::replace_with_runtime_call(this, node, FunctionId::GetImportMetaObject, -1);
    }

    pub unsafe fn lower_js_generator_store(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_generator_restore_continuation(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_generator_restore_context_no_cell(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_generator_restore_input_or_debug_pos(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_generator_restore_register(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_stack_check(this: *mut Self, node: *mut Node) {
        // Lowered later in Turboshaft.
        unreachable!()
    }

    pub unsafe fn lower_js_debugger(this: *mut Self, node: *mut Node) {
        Self::replace_with_runtime_call(this, node, FunctionId::HandleDebuggerStatement, -1);
    }

    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder {
        MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)
    }
}
