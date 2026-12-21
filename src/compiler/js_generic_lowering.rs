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
use crate::src::compiler::heap_refs::{AccessMode, OptionalNameRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{
    JSBinaryOpNode, JSCallNode, JSCallOrConstructNode, JSCallWithArrayLikeNode, JSCallWithSpreadNode,
    JSCloneObjectNode, JSConstructForwardAllArgsNode, JSConstructNode, JSConstructWithArrayLikeNode,
    JSConstructWithSpreadNode, JSCreateClosureNode, JSCreateEmptyLiteralArrayNode, JSCreateLiteralOpNode,
    JSDefineKeyedOwnPropertyInLiteralNode, JSDefineKeyedOwnPropertyNode, JSDefineNamedOwnPropertyNode, JSForOfNextNode,
    JSGetIteratorNode, JSGetTemplateObjectNode, JSHasPropertyNode, JSLoadGlobalNode, JSLoadNamedFromSuperNode,
    JSLoadNamedNode, JSLoadPropertyNode, JSSetKeyedPropertyNode, JSSetNamedPropertyNode, JSStoreGlobalNode,
    JSStoreInArrayLiteralNode, call_forward_varargs_parameters_of, call_runtime_parameters_of,
    construct_forward_varargs_parameters_of, create_arguments_type_of, create_array_parameters_of,
    create_function_context_parameters_of, scope_info_of, set_prototype_properties_parameters_of,
};
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, OperatorProperty, bitor, op_parameter};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::processed_feedback::ProcessedFeedbackKind;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::common_operator::FrameState};

/// Lowers JS-level operators to runtime and IC calls in the "generic" case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGenericLowering {
    pub base: AdvancedReducer,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
}

rt::derives!(JSGenericLowering, base: AdvancedReducer);

impl JSGenericLowering {
    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"JSGenericLowering".p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }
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
    unsafe fn destroy(this: *mut JSGenericLowering) { JSGenericLowering::destroy(&*this) }
}

pub static JS_GENERIC_LOWERING_VTABLE: rt::Const<(rt::VTable<JSGenericLoweringVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSGenericLoweringVtable {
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

pub unsafe fn frame_state_flag_for_call(node: Ptr<Node>) -> Flags<CallDescriptorFlag, u32> {
    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
        if OperatorProperties::has_frame_state_input(node.op()) {
            CallDescriptorFlag::NeedsFrameState
        } else {
            CallDescriptorFlag::NoFlags
        },
    )
}

impl JSGenericLowering {
    pub unsafe fn construct(
        &self,
        jsgraph: Ptr<JSGraph>,
        editor: Ptr<AdvancedReducerEditor>,
        broker: Ptr<JSHeapBroker>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(JS_GENERIC_LOWERING_VTABLE));
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
    }

    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::JSEqual => {
                self.lower_js_equal(node);
            }
            IrOpcodeValue::JSStrictEqual => {
                self.lower_js_strict_equal(node);
            }
            IrOpcodeValue::JSLessThan => {
                self.lower_js_less_than(node);
            }
            IrOpcodeValue::JSGreaterThan => {
                self.lower_js_greater_than(node);
            }
            IrOpcodeValue::JSLessThanOrEqual => {
                self.lower_js_less_than_or_equal(node);
            }
            IrOpcodeValue::JSGreaterThanOrEqual => {
                self.lower_js_greater_than_or_equal(node);
            }
            IrOpcodeValue::JSBitwiseOr => {
                self.lower_js_bitwise_or(node);
            }
            IrOpcodeValue::JSBitwiseXor => {
                self.lower_js_bitwise_xor(node);
            }
            IrOpcodeValue::JSBitwiseAnd => {
                self.lower_js_bitwise_and(node);
            }
            IrOpcodeValue::JSShiftLeft => {
                self.lower_js_shift_left(node);
            }
            IrOpcodeValue::JSShiftRight => {
                self.lower_js_shift_right(node);
            }
            IrOpcodeValue::JSShiftRightLogical => {
                self.lower_js_shift_right_logical(node);
            }
            IrOpcodeValue::JSAdd => {
                self.lower_js_add(node);
            }
            IrOpcodeValue::JSSubtract => {
                self.lower_js_subtract(node);
            }
            IrOpcodeValue::JSMultiply => {
                self.lower_js_multiply(node);
            }
            IrOpcodeValue::JSDivide => {
                self.lower_js_divide(node);
            }
            IrOpcodeValue::JSModulus => {
                self.lower_js_modulus(node);
            }
            IrOpcodeValue::JSExponentiate => {
                self.lower_js_exponentiate(node);
            }
            IrOpcodeValue::JSHasInPrototypeChain => {
                self.lower_js_has_in_prototype_chain(node);
            }
            IrOpcodeValue::JSInstanceOf => {
                self.lower_js_instance_of(node);
            }
            IrOpcodeValue::JSOrdinaryHasInstance => {
                self.lower_js_ordinary_has_instance(node);
            }
            IrOpcodeValue::JSDecrement => {
                self.lower_js_decrement(node);
            }
            IrOpcodeValue::JSIncrement => {
                self.lower_js_increment(node);
            }
            IrOpcodeValue::JSBitwiseNot => {
                self.lower_js_bitwise_not(node);
            }
            IrOpcodeValue::JSNegate => {
                self.lower_js_negate(node);
            }
            IrOpcodeValue::JSToLength => {
                self.lower_js_to_length(node);
            }
            IrOpcodeValue::JSToName => {
                self.lower_js_to_name(node);
            }
            IrOpcodeValue::JSToNumber => {
                self.lower_js_to_number(node);
            }
            IrOpcodeValue::JSToNumberConvertBigInt => {
                self.lower_js_to_number_convert_bigint(node);
            }
            IrOpcodeValue::JSToBigInt => {
                self.lower_js_to_bigint(node);
            }
            IrOpcodeValue::JSToBigIntConvertNumber => {
                self.lower_js_to_bigint_convert_number(node);
            }
            IrOpcodeValue::JSToNumeric => {
                self.lower_js_to_numeric(node);
            }
            IrOpcodeValue::JSToObject => {
                self.lower_js_to_object(node);
            }
            IrOpcodeValue::JSToString => {
                self.lower_js_to_string(node);
            }
            IrOpcodeValue::JSParseInt => {
                self.lower_js_parse_int(node);
            }
            IrOpcodeValue::JSCloneObject => {
                self.lower_js_clone_object(node);
            }
            IrOpcodeValue::JSCreate => {
                self.lower_js_create(node);
            }
            IrOpcodeValue::JSCreateArguments => {
                self.lower_js_create_arguments(node);
            }
            IrOpcodeValue::JSCreateArray => {
                self.lower_js_create_array(node);
            }
            IrOpcodeValue::JSCreateArrayFromIterable => {
                self.lower_js_create_array_from_iterable(node);
            }
            IrOpcodeValue::JSCreateArrayIterator => {
                self.lower_js_create_array_iterator(node);
            }
            IrOpcodeValue::JSCreateAsyncFunctionObject => {
                self.lower_js_create_async_function_object(node);
            }
            IrOpcodeValue::JSCreateBoundFunction => {
                self.lower_js_create_bound_function(node);
            }
            IrOpcodeValue::JSCreateClosure => {
                self.lower_js_create_closure(node);
            }
            IrOpcodeValue::JSCreateCollectionIterator => {
                self.lower_js_create_collection_iterator(node);
            }
            IrOpcodeValue::JSCreateEmptyLiteralArray => {
                self.lower_js_create_empty_literal_array(node);
            }
            IrOpcodeValue::JSCreateEmptyLiteralObject => {
                self.lower_js_create_empty_literal_object(node);
            }
            IrOpcodeValue::JSCreateGeneratorObject => {
                self.lower_js_create_generator_object(node);
            }
            IrOpcodeValue::JSCreateIterResultObject => {
                self.lower_js_create_iter_result_object(node);
            }
            IrOpcodeValue::JSCreateKeyValueArray => {
                self.lower_js_create_key_value_array(node);
            }
            IrOpcodeValue::JSCreateLiteralArray => {
                self.lower_js_create_literal_array(node);
            }
            IrOpcodeValue::JSCreateLiteralObject => {
                self.lower_js_create_literal_object(node);
            }
            IrOpcodeValue::JSCreateLiteralRegExp => {
                self.lower_js_create_literal_regexp(node);
            }
            IrOpcodeValue::JSCreateObject => {
                self.lower_js_create_object(node);
            }
            IrOpcodeValue::JSCreateStringWrapper => {
                self.lower_js_create_string_wrapper(node);
            }
            IrOpcodeValue::JSCreatePromise => {
                self.lower_js_create_promise(node);
            }
            IrOpcodeValue::JSCreateStringIterator => {
                self.lower_js_create_string_iterator(node);
            }
            IrOpcodeValue::JSCreateTypedArray => {
                self.lower_js_create_typed_array(node);
            }
            IrOpcodeValue::JSGetTemplateObject => {
                self.lower_js_get_template_object(node);
            }
            IrOpcodeValue::JSLoadProperty => {
                self.lower_js_load_property(node);
            }
            IrOpcodeValue::JSLoadNamed => {
                self.lower_js_load_named(node);
            }
            IrOpcodeValue::JSLoadNamedFromSuper => {
                self.lower_js_load_named_from_super(node);
            }
            IrOpcodeValue::JSLoadGlobal => {
                self.lower_js_load_global(node);
            }
            IrOpcodeValue::JSSetKeyedProperty => {
                self.lower_js_set_keyed_property(node);
            }
            IrOpcodeValue::JSDefineKeyedOwnProperty => {
                self.lower_js_define_keyed_own_property(node);
            }
            IrOpcodeValue::JSSetNamedProperty => {
                self.lower_js_set_named_property(node);
            }
            IrOpcodeValue::JSSetPrototypeProperties => {
                self.lower_js_set_prototype_properties(node);
            }
            IrOpcodeValue::JSDefineNamedOwnProperty => {
                self.lower_js_define_named_own_property(node);
            }
            IrOpcodeValue::JSStoreGlobal => {
                self.lower_js_store_global(node);
            }
            IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral => {
                self.lower_js_define_keyed_own_property_in_literal(node);
            }
            IrOpcodeValue::JSStoreInArrayLiteral => {
                self.lower_js_store_in_array_literal(node);
            }
            IrOpcodeValue::JSDeleteProperty => {
                self.lower_js_delete_property(node);
            }
            IrOpcodeValue::JSHasProperty => {
                self.lower_js_has_property(node);
            }
            IrOpcodeValue::JSGetSuperConstructor => {
                self.lower_js_get_super_constructor(node);
            }
            IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct => {
                self.lower_js_find_non_default_constructor_or_construct(node);
            }
            IrOpcodeValue::JSHasContextExtension => {
                self.lower_js_has_context_extension(node);
            }
            IrOpcodeValue::JSLoadContextNoCell => {
                self.lower_js_load_context_no_cell(node);
            }
            IrOpcodeValue::JSLoadContext => {
                self.lower_js_load_context(node);
            }
            IrOpcodeValue::JSStoreContextNoCell => {
                self.lower_js_store_context_no_cell(node);
            }
            IrOpcodeValue::JSStoreContext => {
                self.lower_js_store_context(node);
            }
            IrOpcodeValue::JSCreateFunctionContext => {
                self.lower_js_create_function_context(node);
            }
            IrOpcodeValue::JSCreateCatchContext => {
                self.lower_js_create_catch_context(node);
            }
            IrOpcodeValue::JSCreateWithContext => {
                self.lower_js_create_with_context(node);
            }
            IrOpcodeValue::JSCreateBlockContext => {
                self.lower_js_create_block_context(node);
            }
            IrOpcodeValue::JSCall => {
                self.lower_js_call(node);
            }
            IrOpcodeValue::JSCallForwardVarargs => {
                self.lower_js_call_forward_varargs(node);
            }
            IrOpcodeValue::JSCallWithArrayLike => {
                self.lower_js_call_with_array_like(node);
            }
            IrOpcodeValue::JSCallWithSpread => {
                self.lower_js_call_with_spread(node);
            }
            IrOpcodeValue::JSWasmCall => {
                self.lower_js_wasm_call(node);
            }
            IrOpcodeValue::JSConstructForwardVarargs => {
                self.lower_js_construct_forward_varargs(node);
            }
            IrOpcodeValue::JSConstructForwardAllArgs => {
                self.lower_js_construct_forward_all_args(node);
            }
            IrOpcodeValue::JSConstruct => {
                self.lower_js_construct(node);
            }
            IrOpcodeValue::JSConstructWithArrayLike => {
                self.lower_js_construct_with_array_like(node);
            }
            IrOpcodeValue::JSConstructWithSpread => {
                self.lower_js_construct_with_spread(node);
            }
            IrOpcodeValue::JSAsyncFunctionAwait => {
                self.lower_js_async_function_await(node);
            }
            IrOpcodeValue::JSAsyncFunctionEnter => {
                self.lower_js_async_function_enter(node);
            }
            IrOpcodeValue::JSAsyncFunctionReject => {
                self.lower_js_async_function_reject(node);
            }
            IrOpcodeValue::JSAsyncFunctionResolve => {
                self.lower_js_async_function_resolve(node);
            }
            IrOpcodeValue::JSCallRuntime => {
                self.lower_js_call_runtime(node);
            }
            IrOpcodeValue::JSDetachContextCell => {
                self.lower_js_detach_context_cell(node);
            }
            IrOpcodeValue::JSForInEnumerate => {
                self.lower_js_for_in_enumerate(node);
            }
            IrOpcodeValue::JSForInNext => {
                self.lower_js_for_in_next(node);
            }
            IrOpcodeValue::JSForInPrepare => {
                self.lower_js_for_in_prepare(node);
            }
            IrOpcodeValue::JSGetIterator => {
                self.lower_js_get_iterator(node);
            }
            IrOpcodeValue::JSForOfNext => {
                self.lower_js_for_of_next(node);
            }
            IrOpcodeValue::JSLoadMessage => {
                self.lower_js_load_message(node);
            }
            IrOpcodeValue::JSStoreMessage => {
                self.lower_js_store_message(node);
            }
            IrOpcodeValue::JSLoadModule => {
                self.lower_js_load_module(node);
            }
            IrOpcodeValue::JSStoreModule => {
                self.lower_js_store_module(node);
            }
            IrOpcodeValue::JSGetImportMeta => {
                self.lower_js_get_import_meta(node);
            }
            IrOpcodeValue::JSGeneratorStore => {
                self.lower_js_generator_store(node);
            }
            IrOpcodeValue::JSGeneratorRestoreContinuation => {
                self.lower_js_generator_restore_continuation(node);
            }
            IrOpcodeValue::JSGeneratorRestoreContextNoCell => {
                self.lower_js_generator_restore_context_no_cell(node);
            }
            IrOpcodeValue::JSGeneratorRestoreRegister => {
                self.lower_js_generator_restore_register(node);
            }
            IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos => {
                self.lower_js_generator_restore_input_or_debug_pos(node);
            }
            IrOpcodeValue::JSFulfillPromise => {
                self.lower_js_fulfill_promise(node);
            }
            IrOpcodeValue::JSPerformPromiseThen => {
                self.lower_js_perform_promise_then(node);
            }
            IrOpcodeValue::JSPromiseResolve => {
                self.lower_js_promise_resolve(node);
            }
            IrOpcodeValue::JSRejectPromise => {
                self.lower_js_reject_promise(node);
            }
            IrOpcodeValue::JSResolvePromise => {
                self.lower_js_resolve_promise(node);
            }
            IrOpcodeValue::JSStackCheck => return Reducer::no_change(),
            IrOpcodeValue::JSObjectIsArray => {
                self.lower_js_object_is_array(node);
            }
            IrOpcodeValue::JSRegExpTest => {
                self.lower_js_regexp_test(node);
            }
            IrOpcodeValue::JSDebugger => {
                self.lower_js_debugger(node);
            }
            _ => {
                // Nothing to see.
                return Reducer::no_change();
            }
        }
        Reducer::changed(node)
    }

    pub unsafe fn lower_js_to_length(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::ToLength);
    }

    pub unsafe fn lower_js_to_number(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::ToNumber);
    }

    pub unsafe fn lower_js_to_number_convert_bigint(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::ToNumberConvertBigInt);
    }

    pub unsafe fn lower_js_to_bigint(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::ToBigInt);
    }

    pub unsafe fn lower_js_to_bigint_convert_number(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::ToBigIntConvertNumber);
    }

    pub unsafe fn lower_js_to_numeric(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::ToNumeric);
    }

    pub unsafe fn lower_js_to_name(&self, node: Ptr<Node>) { self.replace_with_builtin_call(node, builtin::ToName); }

    pub unsafe fn lower_js_to_object(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::ToObject);
    }

    pub unsafe fn lower_js_to_string(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::ToString);
    }

    pub unsafe fn lower_js_for_in_enumerate(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::ForInEnumerate);
    }

    pub unsafe fn lower_js_async_function_enter(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::AsyncFunctionEnter);
    }

    pub unsafe fn lower_js_async_function_reject(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::AsyncFunctionReject);
    }

    pub unsafe fn lower_js_async_function_resolve(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::AsyncFunctionResolve);
    }

    pub unsafe fn lower_js_fulfill_promise(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::FulfillPromise);
    }

    pub unsafe fn lower_js_perform_promise_then(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::PerformPromiseThen);
    }

    pub unsafe fn lower_js_promise_resolve(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::PromiseResolve);
    }

    pub unsafe fn lower_js_reject_promise(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::RejectPromise);
    }

    pub unsafe fn lower_js_resolve_promise(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::ResolvePromise);
    }

    pub unsafe fn lower_js_async_function_await(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::AsyncFunctionAwait);
    }

    /// Helpers to replace existing nodes with a generic call.
    pub unsafe fn replace_with_builtin_call(&self, node: Ptr<Node>, builtin: Builtin) {
        let flags = frame_state_flag_for_call(node);
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        self.replace_with_builtin_call_callable(node, callable, flags);
    }

    pub unsafe fn replace_with_builtin_call_callable(
        &self,
        node: Ptr<Node>,
        callable: Callable,
        flags: Flags<CallDescriptorFlag, u32>,
    ) {
        self.replace_with_builtin_call_callable_with_properties(node, callable, flags, node.op().properties());
    }

    pub unsafe fn replace_with_builtin_call_callable_with_properties(
        &self,
        node: Ptr<Node>,
        callable: Callable,
        flags: Flags<CallDescriptorFlag, u32>,
        properties: Flags<OperatorProperty, u8>,
    ) {
        let descriptor = callable.descriptor();
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            descriptor.p(),
            descriptor.get_stack_parameter_count(),
            flags,
            properties,
            StubCallMode::CallCodeObject,
        );
        let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
        node.insert_input(self.zone(), 0, stub_code);
        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }

    pub unsafe fn replace_with_runtime_call(&self, node: Ptr<Node>, f: FunctionId, nargs_override: i32) {
        let flags = frame_state_flag_for_call(node);
        let properties = node.op().properties();
        let fun = Runtime::function_for_id(f);
        let nargs: i32 = if nargs_override < 0 { fun.nargs as i32 } else { nargs_override };
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            self.zone(),
            f,
            nargs,
            properties,
            flags,
            LazyDeoptOnThrow::new(false),
        );
        let ref_ = self.jsgraph().external_constant(ExternalReference::create_function_id(f));
        let arity = self.jsgraph().int32_constant(nargs);
        node.insert_input(
            self.zone(),
            0,
            self.jsgraph().c_entry_stub_constant(fun.result_size as i32, ArgvMode::Stack, false),
        );
        node.insert_input(self.zone(), nargs.wrapping_add(1), ref_);
        node.insert_input(self.zone(), nargs.wrapping_add(2), arity);
        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }

    pub unsafe fn replace_unary_op_with_builtin_call(&self, node: Ptr<Node>, builtin: Builtin) {
        // DCHECK(JSOperator::IsUnaryWithEmbeddedFeedback(node->opcode()));
        self.replace_with_builtin_call(node, builtin);
    }

    pub unsafe fn lower_js_bitwise_not(&self, node: Ptr<Node>) {
        self.replace_unary_op_with_builtin_call(node, builtin::BitwiseNot);
    }

    pub unsafe fn lower_js_decrement(&self, node: Ptr<Node>) {
        self.replace_unary_op_with_builtin_call(node, builtin::Decrement);
    }

    pub unsafe fn lower_js_increment(&self, node: Ptr<Node>) {
        self.replace_unary_op_with_builtin_call(node, builtin::Increment);
    }

    pub unsafe fn lower_js_negate(&self, node: Ptr<Node>) {
        self.replace_unary_op_with_builtin_call(node, builtin::Negate);
    }

    pub unsafe fn replace_binary_op_with_builtin_call(
        &self,
        node: Ptr<Node>,
        builtin_without_feedback: Builtin,
        builtin_with_feedback: Builtin,
    ) {
        // DCHECK(JSOperator::is_binary_with_feedback(node->opcode()) ||
        //     (JSOperator::IsBinaryWithEmbeddedFeedback(node->opcode())));
        if node.op().value_input_count() > 2 {
            node.remove_input(JSBinaryOpNode::feedback_vector_index());
        }
        self.replace_with_builtin_call(node, builtin_without_feedback);
    }

    /// Binary ops.
    pub unsafe fn lower_js_add(&self, node: Ptr<Node>) {
        // Binary ops.
        self.replace_binary_op_with_builtin_call(node, builtin::Add, builtin::Add_WithFeedback);
    }

    pub unsafe fn lower_js_bitwise_and(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::BitwiseAnd, builtin::BitwiseAnd_WithFeedback);
    }

    pub unsafe fn lower_js_bitwise_or(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::BitwiseOr, builtin::BitwiseOr_WithFeedback);
    }

    pub unsafe fn lower_js_bitwise_xor(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::BitwiseXor, builtin::BitwiseXor_WithFeedback);
    }

    pub unsafe fn lower_js_divide(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::Divide, builtin::Divide_WithFeedback);
    }

    pub unsafe fn lower_js_exponentiate(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::Exponentiate, builtin::Exponentiate_WithFeedback);
    }

    pub unsafe fn lower_js_modulus(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::Modulus, builtin::Modulus_WithFeedback);
    }

    pub unsafe fn lower_js_multiply(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::Multiply, builtin::Multiply_WithFeedback);
    }

    pub unsafe fn lower_js_shift_left(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::ShiftLeft, builtin::ShiftLeft_WithFeedback);
    }

    pub unsafe fn lower_js_shift_right(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::ShiftRight, builtin::ShiftRight_WithFeedback);
    }

    pub unsafe fn lower_js_shift_right_logical(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(
            node,
            builtin::ShiftRightLogical,
            builtin::ShiftRightLogical_WithFeedback,
        );
    }

    pub unsafe fn lower_js_subtract(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::Subtract, builtin::Subtract_WithFeedback);
    }

    /// Compare ops.
    pub unsafe fn lower_js_equal(&self, node: Ptr<Node>) {
        // Compare ops.
        self.replace_binary_op_with_builtin_call(node, builtin::Equal, builtin::Equal_WithEmbeddedFeedback);
    }

    pub unsafe fn lower_js_greater_than(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::GreaterThan, builtin::GreaterThan_WithEmbeddedFeedback);
    }

    pub unsafe fn lower_js_greater_than_or_equal(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(
            node,
            builtin::GreaterThanOrEqual,
            builtin::GreaterThanOrEqual_WithEmbeddedFeedback,
        );
    }

    pub unsafe fn lower_js_instance_of(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::InstanceOf, builtin::InstanceOf_WithFeedback);
    }

    pub unsafe fn lower_js_less_than(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(node, builtin::LessThan, builtin::LessThan_WithEmbeddedFeedback);
    }

    pub unsafe fn lower_js_less_than_or_equal(&self, node: Ptr<Node>) {
        self.replace_binary_op_with_builtin_call(
            node,
            builtin::LessThanOrEqual,
            builtin::LessThanOrEqual_WithEmbeddedFeedback,
        );
    }

    pub unsafe fn lower_js_strict_equal(&self, node: Ptr<Node>) {
        // The === operator doesn't need the current context.
        NodeProperties::replace_context_input(node, self.jsgraph().no_context_constant().to_node_ptr());
        rt::dcheck!(node.op().control_input_count() == 1);
        node.remove_input(NodeProperties::first_control_index(node));
        let callable = Builtins::CallableFor(self.isolate(), builtin::StrictEqual);
        self.replace_with_builtin_call_callable_with_properties(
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
    source: Ptr<FeedbackSource>,
    name: OptionalNameRef,
    mode: AccessMode,
    broker: Ptr<JSHeapBroker>,
) -> bool {
    let feedback = broker.get_feedback_for_property_access(source, mode, name, false);
    if matches!(feedback.kind(), ProcessedFeedbackKind::ElementAccess) {
        return feedback.as_element_access().transition_groups().empty();
    } else if matches!(feedback.kind(), ProcessedFeedbackKind::NamedAccess) {
        return feedback.as_named_access().maps().empty();
    } else if matches!(feedback.kind(), ProcessedFeedbackKind::Insufficient)
        || matches!(feedback.kind(), ProcessedFeedbackKind::Proxy)
    {
        return false;
    }
    unreachable!()
}

impl JSGenericLowering {
    pub unsafe fn lower_js_detach_context_cell(&self, node: Ptr<Node>) {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSDetachContextCell));
        let index = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op());
        node.replace_input(2, self.jsgraph().int_ptr_constant(index as isize));
        self.replace_with_builtin_call(node, builtin::DetachContextCell);
    }

    pub unsafe fn lower_js_has_property(&self, node: Ptr<Node>) {
        let n = JSHasPropertyNode::new(node);
        let p = n.parameters();
        if !p.feedback().is_valid() {
            node.remove_input(JSHasPropertyNode::feedback_vector_index());
            self.replace_with_builtin_call(node, builtin::HasProperty);
        } else {
            n.base.base.insert_input(
                self.zone(),
                2,
                self.jsgraph().tagged_index_constant(p.feedback().index() as isize),
            );
            self.replace_with_builtin_call(node, builtin::KeyedHasIC);
        }
    }

    pub unsafe fn lower_js_load_property(&self, node: Ptr<Node>) {
        let n = JSLoadPropertyNode::new(node);
        let p = n.parameters();
        let frame_state = n.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(outer_state.opcode(), IrOpcodeValue::FrameState) {
            n.base.base.remove_input(JSLoadPropertyNode::feedback_vector_index());
            n.base.base.insert_input(
                self.zone(),
                2,
                self.jsgraph().tagged_index_constant(p.feedback().index() as isize),
            );
            self.replace_with_builtin_call(
                node,
                if should_use_megamorphic_access_builtin(
                    p.feedback(),
                    OptionalNameRef::new(),
                    AccessMode::Load,
                    self.broker(),
                ) {
                    builtin::KeyedLoadICTrampoline_Megamorphic
                } else {
                    builtin::KeyedLoadICTrampoline
                },
            );
        } else {
            n.base.base.insert_input(
                self.zone(),
                2,
                self.jsgraph().tagged_index_constant(p.feedback().index() as isize),
            );
            self.replace_with_builtin_call(
                node,
                if should_use_megamorphic_access_builtin(
                    p.feedback(),
                    OptionalNameRef::new(),
                    AccessMode::Load,
                    self.broker(),
                ) {
                    builtin::KeyedLoadIC_Megamorphic
                } else {
                    builtin::KeyedLoadIC
                },
            );
        }
    }

    pub unsafe fn lower_js_load_named(&self, node: Ptr<Node>) {
        let n = JSLoadNamedNode::new(node);
        let p = n.parameters();
        let frame_state = n.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !p.feedback().is_valid() {
            n.base.base.remove_input(JSLoadNamedNode::feedback_vector_index());
            node.insert_input(
                self.zone(),
                1,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            self.replace_with_builtin_call(node, builtin::GetProperty);
        } else if !matches!(outer_state.opcode(), IrOpcodeValue::FrameState) {
            n.base.base.remove_input(JSLoadNamedNode::feedback_vector_index());
            node.insert_input(
                self.zone(),
                1,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            node.insert_input(self.zone(), 2, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            self.replace_with_builtin_call(
                node,
                if should_use_megamorphic_access_builtin(
                    p.feedback(),
                    OptionalNameRef::from_ref_name_ref(p.name()),
                    AccessMode::Load,
                    self.broker(),
                ) {
                    builtin::LoadICTrampoline_Megamorphic
                } else {
                    builtin::LoadICTrampoline
                },
            );
        } else {
            node.insert_input(
                self.zone(),
                1,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            node.insert_input(self.zone(), 2, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            self.replace_with_builtin_call(
                node,
                if should_use_megamorphic_access_builtin(
                    p.feedback(),
                    OptionalNameRef::from_ref_name_ref(p.name()),
                    AccessMode::Load,
                    self.broker(),
                ) {
                    builtin::LoadIC_Megamorphic
                } else {
                    builtin::LoadIC
                },
            );
        }
    }

    pub unsafe fn lower_js_load_named_from_super(&self, node: Ptr<Node>) {
        let n = JSLoadNamedFromSuperNode::new(node);
        let p = n.parameters();
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Node inputs: receiver, home object, FeedbackVector.
        // LoadSuperIC expects: receiver, lookup start object, name, slot,
        // FeedbackVector.
        effect = self.graph().new_node_node_node_operator(
            self.jsgraph().simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                SharedFlag::new(false),
            ))),
            n.home_object(),
            effect,
            control,
        );
        let home_object_map = effect;
        effect = self.graph().new_node_with_3_nodes(
            self.jsgraph().simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_prototype())),
            home_object_map,
            effect,
            control,
        );
        let home_object_proto = effect;
        n.base.base.replace_input(JSLoadNamedFromSuperNode::home_object_index(), home_object_proto);
        NodeProperties::replace_effect_input(node, effect, 0);
        // If the code below will be used for the invalid feedback case, it needs to
        // be double-checked that the FeedbackVector parameter will be the
        // UndefinedConstant.
        rt::dcheck!(p.feedback().is_valid());
        node.insert_input(
            self.zone(),
            2,
            self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
        );
        node.insert_input(self.zone(), 3, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
        self.replace_with_builtin_call(node, builtin::LoadSuperIC);
    }

    pub unsafe fn lower_js_load_global(&self, node: Ptr<Node>) {
        let n = JSLoadGlobalNode::new(node);
        let p = n.parameters();
        let flags = frame_state_flag_for_call(node);
        let frame_state = n.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(outer_state.opcode(), IrOpcodeValue::FrameState) {
            n.base.base.remove_input(JSLoadGlobalNode::feedback_vector_index());
            node.insert_input(
                self.zone(),
                0,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            node.insert_input(self.zone(), 1, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            let callable = CodeFactory::load_global_ic(self.isolate(), p.typeof_mode());
            self.replace_with_builtin_call_callable(node, callable, flags);
        } else {
            node.insert_input(
                self.zone(),
                0,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            node.insert_input(self.zone(), 1, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            let callable = CodeFactory::load_global_ic_in_optimized_code(self.isolate(), p.typeof_mode());
            self.replace_with_builtin_call_callable(node, callable, flags);
        }
    }

    pub unsafe fn lower_js_get_iterator(&self, node: Ptr<Node>) {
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
        let load_slot = self.jsgraph().tagged_index_constant(p.load_feedback().slot.to_int() as isize);
        let call_slot = self.jsgraph().tagged_index_constant(p.call_feedback().slot.to_int() as isize);
        node.insert_input(self.zone(), 1, load_slot);
        node.insert_input(self.zone(), 2, call_slot);
        self.replace_with_builtin_call(node, builtin::GetIteratorWithFeedback);
    }

    pub unsafe fn lower_js_set_keyed_property(&self, node: Ptr<Node>) {
        let n = JSSetKeyedPropertyNode::new(node);
        let p = n.parameters();
        let frame_state = n.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(outer_state.opcode(), IrOpcodeValue::FrameState) {
            n.base.base.remove_input(JSSetKeyedPropertyNode::feedback_vector_index());
            node.insert_input(self.zone(), 3, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            // KeyedStoreIC is currently a base class for multiple keyed property store
            // operations and contains mixed logic for set and define operations,
            // the paths are controlled by feedback.
            // TODO(v8:12548): refactor SetKeyedIC as a subclass of KeyedStoreIC, which
            // can be called here.
            self.replace_with_builtin_call(
                node,
                if should_use_megamorphic_access_builtin(
                    p.feedback(),
                    OptionalNameRef::new(),
                    AccessMode::Store,
                    self.broker(),
                ) {
                    builtin::KeyedStoreICTrampoline_Megamorphic
                } else {
                    builtin::KeyedStoreICTrampoline
                },
            );
        } else {
            node.insert_input(self.zone(), 3, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            self.replace_with_builtin_call(
                node,
                if should_use_megamorphic_access_builtin(
                    p.feedback(),
                    OptionalNameRef::new(),
                    AccessMode::Store,
                    self.broker(),
                ) {
                    builtin::KeyedStoreIC_Megamorphic
                } else {
                    builtin::KeyedStoreIC
                },
            );
        }
    }

    pub unsafe fn lower_js_define_keyed_own_property(&self, node: Ptr<Node>) {
        let n = JSDefineKeyedOwnPropertyNode::new(node);
        let p = n.parameters();
        let frame_state = n.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(outer_state.opcode(), IrOpcodeValue::FrameState) {
            n.base.base.remove_input(JSDefineKeyedOwnPropertyNode::feedback_vector_index());
            node.insert_input(self.zone(), 4, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            self.replace_with_builtin_call(node, builtin::DefineKeyedOwnICTrampoline);
        } else {
            node.insert_input(self.zone(), 4, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            self.replace_with_builtin_call(node, builtin::DefineKeyedOwnIC);
        }
    }

    pub unsafe fn lower_js_set_named_property(&self, node: Ptr<Node>) {
        let n = JSSetNamedPropertyNode::new(node);
        let p = n.parameters();
        let frame_state = n.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !p.feedback().is_valid() {
            n.base.base.remove_input(JSSetNamedPropertyNode::feedback_vector_index());
            node.insert_input(
                self.zone(),
                1,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            self.replace_with_runtime_call(node, FunctionId::SetNamedProperty, -1);
        } else if !matches!(outer_state.opcode(), IrOpcodeValue::FrameState) {
            n.base.base.remove_input(JSSetNamedPropertyNode::feedback_vector_index());
            node.insert_input(
                self.zone(),
                1,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            node.insert_input(self.zone(), 3, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            // StoreIC is currently a base class for multiple property store operations
            // and contains mixed logic for named and keyed, set and define operations,
            // the paths are controlled by feedback.
            // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can
            // be called here.
            self.replace_with_builtin_call(
                node,
                if should_use_megamorphic_access_builtin(
                    p.feedback(),
                    OptionalNameRef::new(),
                    AccessMode::Store,
                    self.broker(),
                ) {
                    builtin::StoreICTrampoline_Megamorphic
                } else {
                    builtin::StoreICTrampoline
                },
            );
        } else {
            node.insert_input(
                self.zone(),
                1,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            node.insert_input(self.zone(), 3, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            self.replace_with_builtin_call(
                node,
                if should_use_megamorphic_access_builtin(
                    p.feedback(),
                    OptionalNameRef::new(),
                    AccessMode::Store,
                    self.broker(),
                ) {
                    builtin::StoreIC_Megamorphic
                } else {
                    builtin::StoreIC
                },
            );
        }
    }

    pub unsafe fn lower_js_define_named_own_property(&self, node: Ptr<Node>) {
        let flags = frame_state_flag_for_call(node);
        let n = JSDefineNamedOwnPropertyNode::new(node);
        let p = n.parameters();
        let frame_state = n.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(outer_state.opcode(), IrOpcodeValue::FrameState) {
            n.base.base.remove_input(JSDefineNamedOwnPropertyNode::feedback_vector_index());
            node.insert_input(
                self.zone(),
                1,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            node.insert_input(self.zone(), 3, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            let callable: Callable = if p.in_literal() {
                CodeFactory::define_named_own_in_literal_ic(self.isolate())
            } else {
                CodeFactory::define_named_own_ic(self.isolate())
            };
            self.replace_with_builtin_call_callable(node, callable, flags);
        } else {
            node.insert_input(
                self.zone(),
                1,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            node.insert_input(self.zone(), 3, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            let callable: Callable = if p.in_literal() {
                CodeFactory::define_named_own_in_literal_ic_in_optimized_code(self.isolate())
            } else {
                CodeFactory::define_named_own_ic_in_optimized_code(self.isolate())
            };
            self.replace_with_builtin_call_callable(node, callable, flags);
        }
    }

    pub unsafe fn lower_js_store_global(&self, node: Ptr<Node>) {
        let n = JSStoreGlobalNode::new(node);
        let p = n.parameters();
        let frame_state = n.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !matches!(outer_state.opcode(), IrOpcodeValue::FrameState) {
            n.base.base.remove_input(JSStoreGlobalNode::feedback_vector_index());
            node.insert_input(
                self.zone(),
                0,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            node.insert_input(self.zone(), 2, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            self.replace_with_builtin_call(node, builtin::StoreGlobalICTrampoline);
        } else {
            node.insert_input(
                self.zone(),
                0,
                self.jsgraph().constant_no_hole_object_ref(p.name().base.base, self.broker()),
            );
            node.insert_input(self.zone(), 2, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
            self.replace_with_builtin_call(node, builtin::StoreGlobalIC);
        }
    }

    pub unsafe fn lower_js_define_keyed_own_property_in_literal(&self, node: Ptr<Node>) {
        let n = JSDefineKeyedOwnPropertyInLiteralNode::new(node);
        let p = n.parameters();
        self.relax_controls(node, Ptr::null());
        node.insert_input(self.zone(), 5, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
        self.replace_with_runtime_call(node, FunctionId::DefineKeyedOwnPropertyInLiteral, -1);
    }

    pub unsafe fn lower_js_store_in_array_literal(&self, node: Ptr<Node>) {
        let n = JSStoreInArrayLiteralNode::new(node);
        let p = n.parameters();
        self.relax_controls(node, Ptr::null());
        node.insert_input(self.zone(), 3, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
        self.replace_with_builtin_call(node, builtin::StoreInArrayLiteralIC);
    }

    pub unsafe fn lower_js_delete_property(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::DeleteProperty);
    }

    pub unsafe fn lower_js_get_super_constructor(&self, node: Ptr<Node>) {
        let active_function = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = self.graph().new_node_with_3_nodes(
            self.jsgraph().simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                SharedFlag::new(false),
            ))),
            active_function,
            effect,
            control,
        );
        let function_map = effect;
        self.relax_controls(node, Ptr::null());
        node.replace_input(0, function_map);
        node.replace_input(1, effect);
        node.replace_input(2, control);
        node.trim_input_count(3);
        NodeProperties::change_op(
            node,
            self.jsgraph().simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_prototype())),
        );
    }

    pub unsafe fn lower_js_find_non_default_constructor_or_construct(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::FindNonDefaultConstructorOrConstruct);
    }

    pub unsafe fn lower_js_has_in_prototype_chain(&self, node: Ptr<Node>) {
        self.replace_with_runtime_call(node, FunctionId::HasInPrototypeChain, -1);
    }

    pub unsafe fn lower_js_ordinary_has_instance(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::OrdinaryHasInstance);
    }

    pub unsafe fn lower_js_has_context_extension(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_load_context_no_cell(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_load_context(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_store_context_no_cell(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_store_context(&self, node: Ptr<Node>) {
        // Eliminated in context specialization.
        unreachable!()
    }

    pub unsafe fn lower_js_create(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::FastNewObject);
    }

    pub unsafe fn lower_js_create_arguments(&self, node: Ptr<Node>) {
        let type_ = *create_arguments_type_of(node.op());
        match type_ {
            CreateArgumentsType::MappedArguments => {
                self.replace_with_runtime_call(node, FunctionId::NewSloppyArguments, -1);
            }
            CreateArgumentsType::UnmappedArguments => {
                self.replace_with_runtime_call(node, FunctionId::NewStrictArguments, -1);
            }
            CreateArgumentsType::RestParameter => {
                self.replace_with_runtime_call(node, FunctionId::NewRestParameter, -1);
            }
        }
    }

    pub unsafe fn lower_js_create_array(&self, node: Ptr<Node>) {
        let p = create_array_parameters_of(node.op());
        let arity = p.arity() as i32;
        let interface_descriptor = ArrayConstructorDescriptor::new();
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            interface_descriptor.base.base.base.p(),
            arity.wrapping_add(1),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            node.op().properties(),
            StubCallMode::CallCodeObject,
        );
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        // DCHECK_EQ(interface_descriptor.get_stack_parameter_count(), 0);
        let stub_code = self.jsgraph().array_constructor_stub_constant().to_node_ptr();
        let stub_arity = self.jsgraph().int32_constant(js_parameter_count(arity));
        let site = p.site();
        let type_info: Ptr<Node> = if site.has_value() {
            self.jsgraph().constant_no_hole_object_ref(site.value().base.base, self.broker())
        } else {
            self.jsgraph().undefined_constant().to_node_ptr()
        };
        let receiver = self.jsgraph().undefined_constant().to_node_ptr();
        node.insert_input(self.zone(), 0, stub_code);
        node.insert_input(self.zone(), 3, stub_arity);
        node.insert_input(self.zone(), 4, type_info);
        node.insert_input(self.zone(), 5, receiver);
        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }

    pub unsafe fn lower_js_create_array_iterator(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_async_function_object(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_collection_iterator(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_bound_function(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_object_is_array(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_object(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::CreateObjectWithoutProperties);
    }

    pub unsafe fn lower_js_create_string_wrapper(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_parse_int(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::ParseInt);
    }

    pub unsafe fn lower_js_regexp_test(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::RegExpPrototypeTestFast);
    }

    pub unsafe fn lower_js_create_closure(&self, node: Ptr<Node>) {
        let n = JSCreateClosureNode::new(node);
        let shared_info = n.shared_info();
        node.insert_input(
            self.zone(),
            0,
            self.jsgraph().constant_no_hole_object_ref(shared_info.base.base, self.broker()),
        );
        // Preserve the control input so the call cannot float above a resumable
        // loop's switch_on_generator_state where its context input may be undefined.
        let callable = Builtins::CallableFor(self.isolate(), builtin::FastNewClosure);
        self.replace_with_builtin_call_callable_with_properties(
            node,
            callable,
            frame_state_flag_for_call(node),
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
        );
    }

    pub unsafe fn lower_js_create_function_context(&self, node: Ptr<Node>) {
        let parameters = create_function_context_parameters_of(node.op());
        let scope_info = parameters.scope_info();
        let slot_count = parameters.slot_count();
        let scope_type = parameters.scope_type();
        let flags = frame_state_flag_for_call(node);
        if slot_count <= ConstructorBuiltins::maximum_function_context_slots() {
            let callable = CodeFactory::fast_new_function_context(self.isolate(), scope_type);
            node.insert_input(
                self.zone(),
                0,
                self.jsgraph().constant_no_hole_object_ref(scope_info.base.base, self.broker()),
            );
            node.insert_input(self.zone(), 1, self.jsgraph().int32_constant(slot_count));
            self.replace_with_builtin_call_callable(node, callable, flags);
        } else {
            node.insert_input(
                self.zone(),
                0,
                self.jsgraph().constant_no_hole_object_ref(scope_info.base.base, self.broker()),
            );
            self.replace_with_runtime_call(node, FunctionId::NewFunctionContext, -1);
        }
    }

    pub unsafe fn lower_js_create_generator_object(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::CreateGeneratorObject);
    }

    pub unsafe fn lower_js_create_iter_result_object(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::CreateIterResultObject);
    }

    pub unsafe fn lower_js_create_string_iterator(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_key_value_array(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_promise(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_create_typed_array(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::CreateTypedArray);
    }

    pub unsafe fn lower_js_create_literal_array(&self, node: Ptr<Node>) {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.parameters();
        node.insert_input(self.zone(), 1, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
        node.insert_input(self.zone(), 2, self.jsgraph().constant_no_hole_object_ref(p.constant().base, self.broker()));
        node.insert_input(self.zone(), 3, self.jsgraph().smi_constant(p.flags()));
        // Use the CreateShallowArrayLiteral builtin only for shallow boilerplates
        // without properties up to the number of elements that the stubs can handle.
        if (p.flags() & AggregateLiteralFlags::IsShallow as i32) != 0
            && p.length() < ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_ARRAY_ELEMENTS
        {
            self.replace_with_builtin_call(node, builtin::CreateShallowArrayLiteral);
        } else {
            self.replace_with_builtin_call(node, builtin::CreateArrayFromSlowBoilerplate);
        }
    }

    pub unsafe fn lower_js_get_template_object(&self, node: Ptr<Node>) {
        let n = JSGetTemplateObjectNode::new(node);
        let p = n.parameters();
        let shared = p.shared();
        let description = p.description();
        node.insert_input(self.zone(), 0, self.jsgraph().constant_no_hole_object_ref(shared.base.base, self.broker()));
        node.insert_input(
            self.zone(),
            1,
            self.jsgraph().constant_no_hole_object_ref(description.base.base, self.broker()),
        );
        node.insert_input(self.zone(), 2, self.jsgraph().uint_ptr_constant(p.feedback().index() as usize));
        self.replace_with_builtin_call(node, builtin::GetTemplateObject);
    }

    pub unsafe fn lower_js_create_empty_literal_array(&self, node: Ptr<Node>) {
        let n = JSCreateEmptyLiteralArrayNode::new(node);
        let p = n.parameters();
        node.insert_input(self.zone(), 1, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
        // Preserve the control input so the call cannot float above a resumable
        // loop's switch_on_generator_state.
        let callable = Builtins::CallableFor(self.isolate(), builtin::CreateEmptyArrayLiteral);
        self.replace_with_builtin_call_callable_with_properties(
            node,
            callable,
            frame_state_flag_for_call(node),
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
        );
    }

    pub unsafe fn lower_js_create_array_from_iterable(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::IterableToListWithSymbolLookup);
    }

    pub unsafe fn lower_js_set_prototype_properties(&self, node: Ptr<Node>) {
        let p = set_prototype_properties_parameters_of(node.op());
        let boilerplate_desc = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(p.constant.object()));
        let feedback_array = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(
            self.broker()
                .canonical_persistent_handle::<ClosureFeedbackCellArray, _, Handle_2<ClosureFeedbackCellArray>>(
                    p.source.vector.closure_feedback_cell_array(),
                ),
        ));
        let slot = self.jsgraph().smi_constant(p.source.index());
        // Shuffling inputs.
        // Before (from BytecodeGraphBuilder): {acc}
        node.insert_input(self.zone(), 1, boilerplate_desc);
        node.insert_input(self.zone(), 2, feedback_array);
        node.insert_input(self.zone(), 3, slot);
        // After: {acc, boileplate, feedback_array, slot_idx}
        self.replace_with_runtime_call(node, FunctionId::SetPrototypeProperties, -1);
    }

    pub unsafe fn lower_js_create_literal_object(&self, node: Ptr<Node>) {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.parameters();
        node.insert_input(self.zone(), 1, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
        node.insert_input(self.zone(), 2, self.jsgraph().constant_no_hole_object_ref(p.constant().base, self.broker()));
        node.insert_input(self.zone(), 3, self.jsgraph().smi_constant(p.flags()));
        // Use the CreateShallowObjectLiteratal builtin only for shallow boilerplates
        // without elements up to the number of properties that the stubs can handle.
        if (p.flags() & AggregateLiteralFlags::IsShallow as i32) != 0
            && p.length() <= ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES
        {
            self.replace_with_builtin_call(node, builtin::CreateShallowObjectLiteral);
        } else {
            self.replace_with_builtin_call(node, builtin::CreateObjectFromSlowBoilerplate);
        }
    }

    pub unsafe fn lower_js_clone_object(&self, node: Ptr<Node>) {
        let n = JSCloneObjectNode::new(node);
        let p = n.parameters();
        node.insert_input(self.zone(), 1, self.jsgraph().smi_constant(p.flags()));
        node.insert_input(self.zone(), 2, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
        self.replace_with_builtin_call(node, builtin::CloneObjectIC);
    }

    pub unsafe fn lower_js_create_empty_literal_object(&self, node: Ptr<Node>) {
        self.replace_with_builtin_call(node, builtin::CreateEmptyLiteralObject);
    }

    pub unsafe fn lower_js_create_literal_regexp(&self, node: Ptr<Node>) {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.parameters();
        node.insert_input(self.zone(), 1, self.jsgraph().tagged_index_constant(p.feedback().index() as isize));
        node.insert_input(self.zone(), 2, self.jsgraph().constant_no_hole_object_ref(p.constant().base, self.broker()));
        node.insert_input(self.zone(), 3, self.jsgraph().smi_constant(p.flags()));
        self.replace_with_builtin_call(node, builtin::CreateRegExpLiteral);
    }

    pub unsafe fn lower_js_create_catch_context(&self, node: Ptr<Node>) {
        let scope_info = scope_info_of(node.op());
        node.insert_input(
            self.zone(),
            1,
            self.jsgraph().constant_no_hole_object_ref(scope_info.base.base, self.broker()),
        );
        self.replace_with_runtime_call(node, FunctionId::PushCatchContext, -1);
    }

    pub unsafe fn lower_js_create_with_context(&self, node: Ptr<Node>) {
        let scope_info = scope_info_of(node.op());
        node.insert_input(
            self.zone(),
            1,
            self.jsgraph().constant_no_hole_object_ref(scope_info.base.base, self.broker()),
        );
        self.replace_with_runtime_call(node, FunctionId::PushWithContext, -1);
    }

    pub unsafe fn lower_js_create_block_context(&self, node: Ptr<Node>) {
        let scope_info = scope_info_of(node.op());
        node.insert_input(
            self.zone(),
            0,
            self.jsgraph().constant_no_hole_object_ref(scope_info.base.base, self.broker()),
        );
        self.replace_with_runtime_call(node, FunctionId::PushBlockContext, -1);
    }

    /// TODO(jgruber,v8:8888): Should this collect feedback?
    pub unsafe fn lower_js_construct_forward_varargs(&self, node: Ptr<Node>) {
        let p = *construct_forward_varargs_parameters_of(node.op());
        let arg_count = p.arity().wrapping_sub(2) as i32;
        let flags = frame_state_flag_for_call(node);
        let callable = CodeFactory::construct_forward_varargs(self.isolate());
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        rt::dcheck!(callable.descriptor().get_stack_parameter_count() == 0);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            Ptr::to(&mut callable.descriptor()),
            arg_count.wrapping_add(1),
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
        let stub_arity = self.jsgraph().int32_constant(js_parameter_count(arg_count));
        let start_index = self.jsgraph().uint32_constant(p.start_index());
        let receiver = self.jsgraph().undefined_constant().to_node_ptr();
        node.insert_input(self.zone(), 0, stub_code);
        node.insert_input(self.zone(), 3, stub_arity);
        node.insert_input(self.zone(), 4, start_index);
        node.insert_input(self.zone(), 5, receiver);
        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }

    pub unsafe fn lower_js_construct_forward_all_args(&self, node: Ptr<Node>) {
        // Inlined JSConstructForwardAllArgs are reduced earlier in the pipeline in
        // JSCallReducer.
        rt::dcheck!(!matches!(
            FrameState::new(NodeProperties::get_frame_state_input(node)).outer_frame_state().opcode(),
            IrOpcodeValue::FrameState
        ));
        let n = JSConstructForwardAllArgsNode::new(node);
        // Call a builtin for forwarding the arguments of non-inlined (i.e. outermost)
        // frames.
        let callable = Builtins::CallableFor(self.isolate(), builtin::ConstructForwardAllArgs);
        rt::dcheck!(callable.descriptor().get_stack_parameter_count() == 0);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            Ptr::to(&mut callable.descriptor()),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
        // Shuffling inputs.
        // Before: {target, new target, feedback vector}
        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
        node.insert_input(self.zone(), 0, stub_code);
        // After: {code, target, new target}
        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }

    pub unsafe fn lower_js_construct(&self, node: Ptr<Node>) {
        let n = JSConstructNode::new(node);
        let p = n.parameters();
        let arg_count = p.arity_without_implicit_args();
        let flags = frame_state_flag_for_call(node);
        let stack_argument_count = arg_count.wrapping_add(LOWER_JS_CONSTRUCT_RECEIVER);
        let callable = Builtins::CallableFor(self.isolate(), builtin::Construct);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            Ptr::to(&mut callable.descriptor()),
            stack_argument_count,
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
        let stub_arity = self.jsgraph().int32_constant(js_parameter_count(arg_count));
        let receiver = self.jsgraph().undefined_constant().to_node_ptr();
        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
        node.insert_input(self.zone(), 0, stub_code);
        node.insert_input(self.zone(), 3, stub_arity);
        node.insert_input(self.zone(), 4, receiver);
        // After: {code, target, new_target, arity, receiver, ...args}.

        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }
}

pub const LOWER_JS_CONSTRUCT_RECEIVER: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn lower_js_construct_with_array_like(&self, node: Ptr<Node>) {
        let n = JSConstructWithArrayLikeNode::new(node);
        let p = n.parameters();
        let flags = frame_state_flag_for_call(node);
        let arg_count = p.arity_without_implicit_args();
        rt::dcheck!(arg_count == 1);
        let stack_argument_count =
            arg_count.wrapping_sub(ARGUMENT_LIST).wrapping_add(LOWER_JS_CONSTRUCT_WITH_ARRAY_LIKE_RECEIVER);
        let callable = Builtins::CallableFor(self.isolate(), builtin::ConstructWithArrayLike);
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        rt::dcheck!(callable.descriptor().get_stack_parameter_count() == 0);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            Ptr::to(&mut callable.descriptor()),
            stack_argument_count,
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
        let receiver = self.jsgraph().undefined_constant().to_node_ptr();
        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
        node.insert_input(self.zone(), 0, stub_code);
        node.insert_input(self.zone(), 4, receiver);
        // After: {code, target, new_target, arguments_list, receiver}.

        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }
}

pub const LOWER_JS_CONSTRUCT_WITH_ARRAY_LIKE_RECEIVER: i32 = 1;

pub const ARGUMENT_LIST: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn lower_js_construct_with_spread(&self, node: Ptr<Node>) {
        let n = JSConstructWithSpreadNode::new(node);
        let p = n.parameters();
        let arg_count = p.arity_without_implicit_args();
        rt::dcheck!(arg_count >= 1);
        let flags = frame_state_flag_for_call(node);
        let stack_argument_count =
            arg_count.wrapping_add(LOWER_JS_CONSTRUCT_WITH_SPREAD_RECEIVER).wrapping_sub(THE_SPREAD);
        let callable = CodeFactory::construct_with_spread(self.isolate());
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        rt::dcheck!(callable.descriptor().get_stack_parameter_count() == 0);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            Ptr::to(&mut callable.descriptor()),
            stack_argument_count,
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
        // We pass the spread in a register, not on the stack.
        let stub_arity = self.jsgraph().int32_constant(js_parameter_count(arg_count.wrapping_sub(THE_SPREAD)));
        let receiver = self.jsgraph().undefined_constant().to_node_ptr();
        rt::dcheck!(JSCallOrConstructNode::feedback_vector_index(&n) > JSCallOrConstructNode::last_argument_index(&n));
        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
        let spread = node.remove_input(JSCallOrConstructNode::last_argument_index(&n));
        node.insert_input(self.zone(), 0, stub_code);
        node.insert_input(self.zone(), 3, stub_arity);
        node.insert_input(self.zone(), 4, spread);
        node.insert_input(self.zone(), 5, receiver);
        // After: {code, target, new_target, arity, spread, receiver, ...args}.

        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }
}

pub const LOWER_JS_CONSTRUCT_WITH_SPREAD_RECEIVER: i32 = 1;

/// Included in `arg_count`.
pub const THE_SPREAD: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn lower_js_call_forward_varargs(&self, node: Ptr<Node>) {
        let p = *call_forward_varargs_parameters_of(node.op());
        let arg_count = p.arity().wrapping_sub(2) as i32;
        let flags = frame_state_flag_for_call(node);
        let callable = CodeFactory::call_forward_varargs(self.isolate());
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            Ptr::to(&mut callable.descriptor()),
            arg_count.wrapping_add(1),
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
        let stub_arity = self.jsgraph().int32_constant(js_parameter_count(arg_count));
        let start_index = self.jsgraph().uint32_constant(p.start_index());
        node.insert_input(self.zone(), 0, stub_code);
        node.insert_input(self.zone(), 2, stub_arity);
        node.insert_input(self.zone(), 3, start_index);
        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }

    pub unsafe fn lower_js_call(&self, node: Ptr<Node>) {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let arg_count = p.arity_without_implicit_args();
        let mode = p.convert_mode();
        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
        let callable = CodeFactory::call(self.isolate(), mode);
        let flags = frame_state_flag_for_call(node);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            Ptr::to(&mut callable.descriptor()),
            arg_count.wrapping_add(1),
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
        let stub_arity = self.jsgraph().int32_constant(js_parameter_count(arg_count));
        node.insert_input(self.zone(), 0, stub_code);
        node.insert_input(self.zone(), 2, stub_arity);
        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }

    pub unsafe fn lower_js_call_with_array_like(&self, node: Ptr<Node>) {
        let n = JSCallWithArrayLikeNode::new(node);
        let p = n.parameters();
        let arg_count = p.arity_without_implicit_args();
        rt::dcheck!(arg_count == 1); // The arraylike object.
        let flags = frame_state_flag_for_call(node);
        let stack_argument_count =
            arg_count.wrapping_sub(ARGUMENTS_LIST).wrapping_add(LOWER_JS_CALL_WITH_ARRAY_LIKE_RECEIVER);
        let callable = CodeFactory::call_with_array_like(self.isolate());
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            Ptr::to(&mut callable.descriptor()),
            stack_argument_count,
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
        let receiver = n.receiver().to_node_ptr();
        let arguments_list = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        // Shuffling inputs.
        // Before: {target, receiver, arguments_list, vector}.

        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
        node.insert_input(self.zone(), 0, stub_code);
        node.replace_input(2, arguments_list);
        node.replace_input(3, receiver);
        // After: {code, target, arguments_list, receiver}.

        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }
}

pub const ARGUMENTS_LIST: i32 = 1;

pub const LOWER_JS_CALL_WITH_ARRAY_LIKE_RECEIVER: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn lower_js_call_with_spread(&self, node: Ptr<Node>) {
        let n = JSCallWithSpreadNode::new(node);
        let p = n.parameters();
        let arg_count = p.arity_without_implicit_args();
        rt::dcheck!(arg_count >= 1); // At least the spread.
        let flags = frame_state_flag_for_call(node);
        let stack_argument_count = arg_count
            .wrapping_sub(LOWER_JS_CALL_WITH_SPREAD_THE_SPREAD)
            .wrapping_add(LOWER_JS_CALL_WITH_SPREAD_RECEIVER);
        let callable = CodeFactory::call_with_spread(self.isolate());
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        rt::dcheck!(callable.descriptor().get_stack_parameter_count() == 0);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            Ptr::to(&mut callable.descriptor()),
            stack_argument_count,
            flags,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
        // We pass the spread in a register, not on the stack.
        let stub_arity = self
            .jsgraph()
            .int32_constant(js_parameter_count(arg_count.wrapping_sub(LOWER_JS_CALL_WITH_SPREAD_THE_SPREAD)));
        // Shuffling inputs.
        // Before: {target, receiver, ...args, spread, vector}.

        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
        let spread = node.remove_input(JSCallOrConstructNode::last_argument_index(&n));
        node.insert_input(self.zone(), 0, stub_code);
        node.insert_input(self.zone(), 2, stub_arity);
        node.insert_input(self.zone(), 3, spread);
        // After: {code, target, arity, spread, receiver, ...args}.

        NodeProperties::change_op(node, self.common().call(call_descriptor));
    }
}

pub const LOWER_JS_CALL_WITH_SPREAD_RECEIVER: i32 = 1;

pub const LOWER_JS_CALL_WITH_SPREAD_THE_SPREAD: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn lower_js_call_runtime(&self, node: Ptr<Node>) {
        let p = call_runtime_parameters_of(node.op());
        self.replace_with_runtime_call(node, p.id(), p.arity() as i32);
    }

    /// Will be lowered in SimplifiedLowering.
    pub unsafe fn lower_js_wasm_call(&self, node: Ptr<Node>) {}

    pub unsafe fn lower_js_for_in_prepare(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_for_in_next(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_for_of_next(&self, node: Ptr<Node>) {
        let n = JSForOfNextNode::new(node);
        let p = n.parameters();
        let call_slot = self.jsgraph().smi_constant(p.call_feedback().slot.to_int());
        node.insert_input(self.zone(), 3, call_slot);
        self.replace_with_builtin_call(node, builtin::ForOfNext);
    }

    pub unsafe fn lower_js_load_message(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_store_message(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_load_module(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_store_module(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_get_import_meta(&self, node: Ptr<Node>) {
        self.replace_with_runtime_call(node, FunctionId::GetImportMetaObject, -1);
    }

    pub unsafe fn lower_js_generator_store(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_generator_restore_continuation(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_generator_restore_context_no_cell(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_generator_restore_input_or_debug_pos(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_generator_restore_register(&self, node: Ptr<Node>) {
        // Eliminated in typed lowering.
        unreachable!()
    }

    pub unsafe fn lower_js_stack_check(&self, node: Ptr<Node>) {
        // Lowered later in Turboshaft.
        unreachable!()
    }

    pub unsafe fn lower_js_debugger(&self, node: Ptr<Node>) {
        self.replace_with_runtime_call(node, FunctionId::HandleDebuggerStatement, -1);
    }

    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph().zone() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.jsgraph().machine() }
}
