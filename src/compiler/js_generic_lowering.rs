// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-generic-lowering.cc, src/compiler/js-generic-lowering.h

use crate::builtin_definitions::builtin;
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::ast::ast::AggregateLiteral;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::codegen::callable::Callable;
use crate::src::codegen::code_factory::CodeFactory;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::ArrayConstructorDescriptor;
use crate::src::common::globals::{JSParameterCount, argv_mode, create_arguments_type, stub_call_mode};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    AccessMode, MapRef, NameRef, ObjectBoilerplateDescriptionRef, OptionalRef, access_mode,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{
    CallForwardVarargsParametersOf, CallParameters, CallRuntimeParametersOf, CloneObjectParameters,
    ConstructForwardVarargsParametersOf, ConstructParameters, CreateArgumentsTypeOf, CreateArrayParameters,
    CreateArrayParametersOf, CreateFunctionContextParametersOf, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, FeedbackParameter, ForOfNextParameters, GetIteratorParameters,
    GetTemplateObjectParameters, JSBinaryOpNode, JSCallNodeBase, JSCallOrConstructNode, JSCloneObjectNode,
    JSConstructNodeBase, JSCreateClosureNode, JSCreateEmptyLiteralArrayNode, JSCreateLiteralOpNode,
    JSDefineKeyedOwnPropertyInLiteralNode, JSDefineKeyedOwnPropertyNode, JSDefineNamedOwnPropertyNode, JSForOfNextNode,
    JSGetIteratorNode, JSGetTemplateObjectNode, JSHasPropertyNode, JSLoadGlobalNode, JSLoadNamedFromSuperNode,
    JSLoadNamedNode, JSLoadPropertyNode, JSSetKeyedPropertyNode, JSSetNamedPropertyNode, JSStoreGlobalNode,
    JSStoreInArrayLiteralNode, LoadGlobalParameters, NamedAccess, PropertyAccess, ScopeInfoOf,
    SetPrototypePropertiesParametersOf, StoreGlobalParameters,
};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5, op_or};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::processed_feedback::{ElementAccessFeedback, NamedAccessFeedback, ProcessedFeedback};
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::kMapWriteBarrier;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::objects::Object;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

pub unsafe fn FrameStateFlagForCall(node: *mut Node) -> Flags<u32, u32> {
    Flags::<u32, u32>::base_new_T_a7beb(if OperatorProperties::HasFrameStateInput(Node::op(node)) {
        CallDescriptor::kNeedsFrameState
    } else {
        CallDescriptor::kNoFlags
    })
}

impl JSGenericLowering {
    pub unsafe fn ctor(
        this: *mut Self,
        jsgraph: *mut JSGraph,
        editor: *mut AdvancedReducer_Editor,
        broker: *mut JSHeapBroker,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JSGenericLowering_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
    }

    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kJSEqual => {
                Self::LowerJSEqual(this, node);
            }
            IrOpcode::kJSStrictEqual => {
                Self::LowerJSStrictEqual(this, node);
            }
            IrOpcode::kJSLessThan => {
                Self::LowerJSLessThan(this, node);
            }
            IrOpcode::kJSGreaterThan => {
                Self::LowerJSGreaterThan(this, node);
            }
            IrOpcode::kJSLessThanOrEqual => {
                Self::LowerJSLessThanOrEqual(this, node);
            }
            IrOpcode::kJSGreaterThanOrEqual => {
                Self::LowerJSGreaterThanOrEqual(this, node);
            }
            IrOpcode::kJSBitwiseOr => {
                Self::LowerJSBitwiseOr(this, node);
            }
            IrOpcode::kJSBitwiseXor => {
                Self::LowerJSBitwiseXor(this, node);
            }
            IrOpcode::kJSBitwiseAnd => {
                Self::LowerJSBitwiseAnd(this, node);
            }
            IrOpcode::kJSShiftLeft => {
                Self::LowerJSShiftLeft(this, node);
            }
            IrOpcode::kJSShiftRight => {
                Self::LowerJSShiftRight(this, node);
            }
            IrOpcode::kJSShiftRightLogical => {
                Self::LowerJSShiftRightLogical(this, node);
            }
            IrOpcode::kJSAdd => {
                Self::LowerJSAdd(this, node);
            }
            IrOpcode::kJSSubtract => {
                Self::LowerJSSubtract(this, node);
            }
            IrOpcode::kJSMultiply => {
                Self::LowerJSMultiply(this, node);
            }
            IrOpcode::kJSDivide => {
                Self::LowerJSDivide(this, node);
            }
            IrOpcode::kJSModulus => {
                Self::LowerJSModulus(this, node);
            }
            IrOpcode::kJSExponentiate => {
                Self::LowerJSExponentiate(this, node);
            }
            IrOpcode::kJSHasInPrototypeChain => {
                Self::LowerJSHasInPrototypeChain(this, node);
            }
            IrOpcode::kJSInstanceOf => {
                Self::LowerJSInstanceOf(this, node);
            }
            IrOpcode::kJSOrdinaryHasInstance => {
                Self::LowerJSOrdinaryHasInstance(this, node);
            }
            IrOpcode::kJSDecrement => {
                Self::LowerJSDecrement(this, node);
            }
            IrOpcode::kJSIncrement => {
                Self::LowerJSIncrement(this, node);
            }
            IrOpcode::kJSBitwiseNot => {
                Self::LowerJSBitwiseNot(this, node);
            }
            IrOpcode::kJSNegate => {
                Self::LowerJSNegate(this, node);
            }
            IrOpcode::kJSToLength => {
                Self::LowerJSToLength(this, node);
            }
            IrOpcode::kJSToName => {
                Self::LowerJSToName(this, node);
            }
            IrOpcode::kJSToNumber => {
                Self::LowerJSToNumber(this, node);
            }
            IrOpcode::kJSToNumberConvertBigInt => {
                Self::LowerJSToNumberConvertBigInt(this, node);
            }
            IrOpcode::kJSToBigInt => {
                Self::LowerJSToBigInt(this, node);
            }
            IrOpcode::kJSToBigIntConvertNumber => {
                Self::LowerJSToBigIntConvertNumber(this, node);
            }
            IrOpcode::kJSToNumeric => {
                Self::LowerJSToNumeric(this, node);
            }
            IrOpcode::kJSToObject => {
                Self::LowerJSToObject(this, node);
            }
            IrOpcode::kJSToString => {
                Self::LowerJSToString(this, node);
            }
            IrOpcode::kJSParseInt => {
                Self::LowerJSParseInt(this, node);
            }
            IrOpcode::kJSCloneObject => {
                Self::LowerJSCloneObject(this, node);
            }
            IrOpcode::kJSCreate => {
                Self::LowerJSCreate(this, node);
            }
            IrOpcode::kJSCreateArguments => {
                Self::LowerJSCreateArguments(this, node);
            }
            IrOpcode::kJSCreateArray => {
                Self::LowerJSCreateArray(this, node);
            }
            IrOpcode::kJSCreateArrayFromIterable => {
                Self::LowerJSCreateArrayFromIterable(this, node);
            }
            IrOpcode::kJSCreateArrayIterator => {
                Self::LowerJSCreateArrayIterator(this, node);
            }
            IrOpcode::kJSCreateAsyncFunctionObject => {
                Self::LowerJSCreateAsyncFunctionObject(this, node);
            }
            IrOpcode::kJSCreateBoundFunction => {
                Self::LowerJSCreateBoundFunction(this, node);
            }
            IrOpcode::kJSCreateClosure => {
                Self::LowerJSCreateClosure(this, node);
            }
            IrOpcode::kJSCreateCollectionIterator => {
                Self::LowerJSCreateCollectionIterator(this, node);
            }
            IrOpcode::kJSCreateEmptyLiteralArray => {
                Self::LowerJSCreateEmptyLiteralArray(this, node);
            }
            IrOpcode::kJSCreateEmptyLiteralObject => {
                Self::LowerJSCreateEmptyLiteralObject(this, node);
            }
            IrOpcode::kJSCreateGeneratorObject => {
                Self::LowerJSCreateGeneratorObject(this, node);
            }
            IrOpcode::kJSCreateIterResultObject => {
                Self::LowerJSCreateIterResultObject(this, node);
            }
            IrOpcode::kJSCreateKeyValueArray => {
                Self::LowerJSCreateKeyValueArray(this, node);
            }
            IrOpcode::kJSCreateLiteralArray => {
                Self::LowerJSCreateLiteralArray(this, node);
            }
            IrOpcode::kJSCreateLiteralObject => {
                Self::LowerJSCreateLiteralObject(this, node);
            }
            IrOpcode::kJSCreateLiteralRegExp => {
                Self::LowerJSCreateLiteralRegExp(this, node);
            }
            IrOpcode::kJSCreateObject => {
                Self::LowerJSCreateObject(this, node);
            }
            IrOpcode::kJSCreateStringWrapper => {
                Self::LowerJSCreateStringWrapper(this, node);
            }
            IrOpcode::kJSCreatePromise => {
                Self::LowerJSCreatePromise(this, node);
            }
            IrOpcode::kJSCreateStringIterator => {
                Self::LowerJSCreateStringIterator(this, node);
            }
            IrOpcode::kJSCreateTypedArray => {
                Self::LowerJSCreateTypedArray(this, node);
            }
            IrOpcode::kJSGetTemplateObject => {
                Self::LowerJSGetTemplateObject(this, node);
            }
            IrOpcode::kJSLoadProperty => {
                Self::LowerJSLoadProperty(this, node);
            }
            IrOpcode::kJSLoadNamed => {
                Self::LowerJSLoadNamed(this, node);
            }
            IrOpcode::kJSLoadNamedFromSuper => {
                Self::LowerJSLoadNamedFromSuper(this, node);
            }
            IrOpcode::kJSLoadGlobal => {
                Self::LowerJSLoadGlobal(this, node);
            }
            IrOpcode::kJSSetKeyedProperty => {
                Self::LowerJSSetKeyedProperty(this, node);
            }
            IrOpcode::kJSDefineKeyedOwnProperty => {
                Self::LowerJSDefineKeyedOwnProperty(this, node);
            }
            IrOpcode::kJSSetNamedProperty => {
                Self::LowerJSSetNamedProperty(this, node);
            }
            IrOpcode::kJSSetPrototypeProperties => {
                Self::LowerJSSetPrototypeProperties(this, node);
            }
            IrOpcode::kJSDefineNamedOwnProperty => {
                Self::LowerJSDefineNamedOwnProperty(this, node);
            }
            IrOpcode::kJSStoreGlobal => {
                Self::LowerJSStoreGlobal(this, node);
            }
            IrOpcode::kJSDefineKeyedOwnPropertyInLiteral => {
                Self::LowerJSDefineKeyedOwnPropertyInLiteral(this, node);
            }
            IrOpcode::kJSStoreInArrayLiteral => {
                Self::LowerJSStoreInArrayLiteral(this, node);
            }
            IrOpcode::kJSDeleteProperty => {
                Self::LowerJSDeleteProperty(this, node);
            }
            IrOpcode::kJSHasProperty => {
                Self::LowerJSHasProperty(this, node);
            }
            IrOpcode::kJSGetSuperConstructor => {
                Self::LowerJSGetSuperConstructor(this, node);
            }
            IrOpcode::kJSFindNonDefaultConstructorOrConstruct => {
                Self::LowerJSFindNonDefaultConstructorOrConstruct(this, node);
            }
            IrOpcode::kJSHasContextExtension => {
                Self::LowerJSHasContextExtension(this, node);
            }
            IrOpcode::kJSLoadContextNoCell => {
                Self::LowerJSLoadContextNoCell(this, node);
            }
            IrOpcode::kJSLoadContext => {
                Self::LowerJSLoadContext(this, node);
            }
            IrOpcode::kJSStoreContextNoCell => {
                Self::LowerJSStoreContextNoCell(this, node);
            }
            IrOpcode::kJSStoreContext => {
                Self::LowerJSStoreContext(this, node);
            }
            IrOpcode::kJSCreateFunctionContext => {
                Self::LowerJSCreateFunctionContext(this, node);
            }
            IrOpcode::kJSCreateCatchContext => {
                Self::LowerJSCreateCatchContext(this, node);
            }
            IrOpcode::kJSCreateWithContext => {
                Self::LowerJSCreateWithContext(this, node);
            }
            IrOpcode::kJSCreateBlockContext => {
                Self::LowerJSCreateBlockContext(this, node);
            }
            IrOpcode::kJSCall => {
                Self::LowerJSCall(this, node);
            }
            IrOpcode::kJSCallForwardVarargs => {
                Self::LowerJSCallForwardVarargs(this, node);
            }
            IrOpcode::kJSCallWithArrayLike => {
                Self::LowerJSCallWithArrayLike(this, node);
            }
            IrOpcode::kJSCallWithSpread => {
                Self::LowerJSCallWithSpread(this, node);
            }
            IrOpcode::kJSWasmCall => {
                Self::LowerJSWasmCall(this, node);
            }
            IrOpcode::kJSConstructForwardVarargs => {
                Self::LowerJSConstructForwardVarargs(this, node);
            }
            IrOpcode::kJSConstructForwardAllArgs => {
                Self::LowerJSConstructForwardAllArgs(this, node);
            }
            IrOpcode::kJSConstruct => {
                Self::LowerJSConstruct(this, node);
            }
            IrOpcode::kJSConstructWithArrayLike => {
                Self::LowerJSConstructWithArrayLike(this, node);
            }
            IrOpcode::kJSConstructWithSpread => {
                Self::LowerJSConstructWithSpread(this, node);
            }
            IrOpcode::kJSAsyncFunctionAwait => {
                Self::LowerJSAsyncFunctionAwait(this, node);
            }
            IrOpcode::kJSAsyncFunctionEnter => {
                Self::LowerJSAsyncFunctionEnter(this, node);
            }
            IrOpcode::kJSAsyncFunctionReject => {
                Self::LowerJSAsyncFunctionReject(this, node);
            }
            IrOpcode::kJSAsyncFunctionResolve => {
                Self::LowerJSAsyncFunctionResolve(this, node);
            }
            IrOpcode::kJSCallRuntime => {
                Self::LowerJSCallRuntime(this, node);
            }
            IrOpcode::kJSDetachContextCell => {
                Self::LowerJSDetachContextCell(this, node);
            }
            IrOpcode::kJSForInEnumerate => {
                Self::LowerJSForInEnumerate(this, node);
            }
            IrOpcode::kJSForInNext => {
                Self::LowerJSForInNext(this, node);
            }
            IrOpcode::kJSForInPrepare => {
                Self::LowerJSForInPrepare(this, node);
            }
            IrOpcode::kJSGetIterator => {
                Self::LowerJSGetIterator(this, node);
            }
            IrOpcode::kJSForOfNext => {
                Self::LowerJSForOfNext(this, node);
            }
            IrOpcode::kJSLoadMessage => {
                Self::LowerJSLoadMessage(this, node);
            }
            IrOpcode::kJSStoreMessage => {
                Self::LowerJSStoreMessage(this, node);
            }
            IrOpcode::kJSLoadModule => {
                Self::LowerJSLoadModule(this, node);
            }
            IrOpcode::kJSStoreModule => {
                Self::LowerJSStoreModule(this, node);
            }
            IrOpcode::kJSGetImportMeta => {
                Self::LowerJSGetImportMeta(this, node);
            }
            IrOpcode::kJSGeneratorStore => {
                Self::LowerJSGeneratorStore(this, node);
            }
            IrOpcode::kJSGeneratorRestoreContinuation => {
                Self::LowerJSGeneratorRestoreContinuation(this, node);
            }
            IrOpcode::kJSGeneratorRestoreContextNoCell => {
                Self::LowerJSGeneratorRestoreContextNoCell(this, node);
            }
            IrOpcode::kJSGeneratorRestoreRegister => {
                Self::LowerJSGeneratorRestoreRegister(this, node);
            }
            IrOpcode::kJSGeneratorRestoreInputOrDebugPos => {
                Self::LowerJSGeneratorRestoreInputOrDebugPos(this, node);
            }
            IrOpcode::kJSFulfillPromise => {
                Self::LowerJSFulfillPromise(this, node);
            }
            IrOpcode::kJSPerformPromiseThen => {
                Self::LowerJSPerformPromiseThen(this, node);
            }
            IrOpcode::kJSPromiseResolve => {
                Self::LowerJSPromiseResolve(this, node);
            }
            IrOpcode::kJSRejectPromise => {
                Self::LowerJSRejectPromise(this, node);
            }
            IrOpcode::kJSResolvePromise => {
                Self::LowerJSResolvePromise(this, node);
            }
            IrOpcode::kJSStackCheck => return Reducer::NoChange(),
            IrOpcode::kJSObjectIsArray => {
                Self::LowerJSObjectIsArray(this, node);
            }
            IrOpcode::kJSRegExpTest => {
                Self::LowerJSRegExpTest(this, node);
            }
            IrOpcode::kJSDebugger => {
                Self::LowerJSDebugger(this, node);
            }
            _ => {
                // Nothing to see.
                return Reducer::NoChange();
            }
        }
        Reducer::Changed(node)
    }

    pub unsafe fn LowerJSToLength(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ToLength);
    }

    pub unsafe fn LowerJSToNumber(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ToNumber);
    }

    pub unsafe fn LowerJSToNumberConvertBigInt(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ToNumberConvertBigInt);
    }

    pub unsafe fn LowerJSToBigInt(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ToBigInt);
    }

    pub unsafe fn LowerJSToBigIntConvertNumber(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ToBigIntConvertNumber);
    }

    pub unsafe fn LowerJSToNumeric(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ToNumeric);
    }

    pub unsafe fn LowerJSToName(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ToName);
    }

    pub unsafe fn LowerJSToObject(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ToObject);
    }

    pub unsafe fn LowerJSToString(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ToString);
    }

    pub unsafe fn LowerJSForInEnumerate(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ForInEnumerate);
    }

    pub unsafe fn LowerJSAsyncFunctionEnter(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::AsyncFunctionEnter);
    }

    pub unsafe fn LowerJSAsyncFunctionReject(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::AsyncFunctionReject);
    }

    pub unsafe fn LowerJSAsyncFunctionResolve(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::AsyncFunctionResolve);
    }

    pub unsafe fn LowerJSFulfillPromise(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::FulfillPromise);
    }

    pub unsafe fn LowerJSPerformPromiseThen(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::PerformPromiseThen);
    }

    pub unsafe fn LowerJSPromiseResolve(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::PromiseResolve);
    }

    pub unsafe fn LowerJSRejectPromise(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::RejectPromise);
    }

    pub unsafe fn LowerJSResolvePromise(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ResolvePromise);
    }

    pub unsafe fn LowerJSAsyncFunctionAwait(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::AsyncFunctionAwait);
    }

    /// Helpers to replace existing nodes with a generic call.
    pub unsafe fn ReplaceWithBuiltinCall(this: *mut Self, node: *mut Node, builtin: Builtin) {
        let flags = FrameStateFlagForCall(node);
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        Self::ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32(this, node, callable, flags);
    }

    pub unsafe fn ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32(
        this: *mut Self,
        node: *mut Node,
        callable: Callable,
        flags: Flags<u32, u32>,
    ) {
        Self::ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32_Flags_Property(
            this,
            node,
            callable,
            flags,
            Operator::properties(Node::op(node)),
        );
    }

    pub unsafe fn ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32_Flags_Property(
        this: *mut Self,
        node: *mut Node,
        callable: Callable,
        flags: Flags<u32, u32>,
        properties: Flags<u8, u8>,
    ) {
        let descriptor = callable.descriptor();
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &raw const descriptor,
            descriptor.GetStackParameterCount(),
            flags,
            properties,
            stub_call_mode::kCallCodeObject,
        );
        let stub_code =
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code()));
        Node::InsertInput(node, Self::zone(this), 0, stub_code);
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }

    pub unsafe fn ReplaceWithRuntimeCall(this: *mut Self, node: *mut Node, f: Runtime_FunctionId, nargs_override: i32) {
        let flags = FrameStateFlagForCall(node);
        let properties = Operator::properties(Node::op(node));
        let fun = Runtime::FunctionForId(f);
        let nargs: i32 = if nargs_override < 0 { (*fun).nargs as i32 } else { nargs_override };
        let call_descriptor = Linkage::GetRuntimeCallDescriptor(
            Self::zone(this),
            f,
            nargs,
            properties,
            flags,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let ref_ = MachineGraph::ExternalConstant_ExternalReference(
            Self::jsgraph(this) as *mut MachineGraph,
            ExternalReference::Create(f),
        );
        let arity = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, nargs);
        Node::InsertInput(
            node,
            Self::zone(this),
            0,
            JSGraph::CEntryStubConstant(Self::jsgraph(this), (*fun).result_size as i32, argv_mode::kStack, false),
        );
        Node::InsertInput(node, Self::zone(this), nargs.wrapping_add(1), ref_);
        Node::InsertInput(node, Self::zone(this), nargs.wrapping_add(2), arity);
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }

    pub unsafe fn ReplaceUnaryOpWithBuiltinCall(this: *mut Self, node: *mut Node, builtin: Builtin) {
        Self::ReplaceWithBuiltinCall(this, node, builtin);
    }

    pub unsafe fn LowerJSBitwiseNot(this: *mut Self, node: *mut Node) {
        Self::ReplaceUnaryOpWithBuiltinCall(this, node, builtin::BitwiseNot);
    }

    pub unsafe fn LowerJSDecrement(this: *mut Self, node: *mut Node) {
        Self::ReplaceUnaryOpWithBuiltinCall(this, node, builtin::Decrement);
    }

    pub unsafe fn LowerJSIncrement(this: *mut Self, node: *mut Node) {
        Self::ReplaceUnaryOpWithBuiltinCall(this, node, builtin::Increment);
    }

    pub unsafe fn LowerJSNegate(this: *mut Self, node: *mut Node) {
        Self::ReplaceUnaryOpWithBuiltinCall(this, node, builtin::Negate);
    }

    pub unsafe fn ReplaceBinaryOpWithBuiltinCall(
        this: *mut Self,
        node: *mut Node,
        builtin_without_feedback: Builtin,
        builtin_with_feedback: Builtin,
    ) {
        if Operator::ValueInputCount(Node::op(node)) > 2 {
            Node::RemoveInput(node, JSBinaryOpNode::FeedbackVectorIndex());
        }
        Self::ReplaceWithBuiltinCall(this, node, builtin_without_feedback);
    }

    /// Binary ops.
    pub unsafe fn LowerJSAdd(this: *mut Self, node: *mut Node) {
        // Binary ops.
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::Add, builtin::Add_WithFeedback);
    }

    pub unsafe fn LowerJSBitwiseAnd(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::BitwiseAnd, builtin::BitwiseAnd_WithFeedback);
    }

    pub unsafe fn LowerJSBitwiseOr(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::BitwiseOr, builtin::BitwiseOr_WithFeedback);
    }

    pub unsafe fn LowerJSBitwiseXor(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::BitwiseXor, builtin::BitwiseXor_WithFeedback);
    }

    pub unsafe fn LowerJSDivide(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::Divide, builtin::Divide_WithFeedback);
    }

    pub unsafe fn LowerJSExponentiate(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::Exponentiate, builtin::Exponentiate_WithFeedback);
    }

    pub unsafe fn LowerJSModulus(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::Modulus, builtin::Modulus_WithFeedback);
    }

    pub unsafe fn LowerJSMultiply(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::Multiply, builtin::Multiply_WithFeedback);
    }

    pub unsafe fn LowerJSShiftLeft(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::ShiftLeft, builtin::ShiftLeft_WithFeedback);
    }

    pub unsafe fn LowerJSShiftRight(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::ShiftRight, builtin::ShiftRight_WithFeedback);
    }

    pub unsafe fn LowerJSShiftRightLogical(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(
            this,
            node,
            builtin::ShiftRightLogical,
            builtin::ShiftRightLogical_WithFeedback,
        );
    }

    pub unsafe fn LowerJSSubtract(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::Subtract, builtin::Subtract_WithFeedback);
    }

    /// Compare ops.
    pub unsafe fn LowerJSEqual(this: *mut Self, node: *mut Node) {
        // Compare ops.
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::Equal, builtin::Equal_WithEmbeddedFeedback);
    }

    pub unsafe fn LowerJSGreaterThan(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(
            this,
            node,
            builtin::GreaterThan,
            builtin::GreaterThan_WithEmbeddedFeedback,
        );
    }

    pub unsafe fn LowerJSGreaterThanOrEqual(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(
            this,
            node,
            builtin::GreaterThanOrEqual,
            builtin::GreaterThanOrEqual_WithEmbeddedFeedback,
        );
    }

    pub unsafe fn LowerJSInstanceOf(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::InstanceOf, builtin::InstanceOf_WithFeedback);
    }

    pub unsafe fn LowerJSLessThan(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(this, node, builtin::LessThan, builtin::LessThan_WithEmbeddedFeedback);
    }

    pub unsafe fn LowerJSLessThanOrEqual(this: *mut Self, node: *mut Node) {
        Self::ReplaceBinaryOpWithBuiltinCall(
            this,
            node,
            builtin::LessThanOrEqual,
            builtin::LessThanOrEqual_WithEmbeddedFeedback,
        );
    }

    pub unsafe fn LowerJSStrictEqual(this: *mut Self, node: *mut Node) {
        // The === operator doesn't need the current context.
        NodeProperties::ReplaceContextInput(node, JSGraph::NoContextConstant(Self::jsgraph(this)).to_Node_ptr());
        Node::RemoveInput(node, NodeProperties::FirstControlIndex(node));
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::StrictEqual);
        Self::ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32_Flags_Property(
            this,
            node,
            callable,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kEliminatable),
        );
    }
}

/// The megamorphic load/store builtin can be used as a performance optimization
/// in some cases - unlike the full builtin, the megamorphic builtin does fewer
/// checks and does not collect feedback.
pub unsafe fn ShouldUseMegamorphicAccessBuiltin(
    source: *const FeedbackSource,
    name: OptionalRef<NameRef>,
    mode: AccessMode,
    broker: *mut JSHeapBroker,
) -> bool {
    let feedback = JSHeapBroker::GetFeedbackForPropertyAccess(broker, source, mode, name, false);
    if (*feedback).kind() == ProcessedFeedback::kElementAccess {
        return ZoneVector::<ZoneVector<MapRef>>::empty(ElementAccessFeedback::transition_groups(
            ProcessedFeedback::AsElementAccess(feedback),
        ));
    } else if (*feedback).kind() == ProcessedFeedback::kNamedAccess {
        return ZoneVector::<MapRef>::empty(NamedAccessFeedback::maps(ProcessedFeedback::AsNamedAccess(feedback)));
    } else if (*feedback).kind() == ProcessedFeedback::kInsufficient || (*feedback).kind() == ProcessedFeedback::kProxy
    {
        return false;
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSGenericLowering {
    pub unsafe fn LowerJSDetachContextCell(this: *mut Self, node: *mut Node) {
        let index = *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node));
        Node::ReplaceInput(
            node,
            2,
            MachineGraph::IntPtrConstant(Self::jsgraph(this) as *mut MachineGraph, index as isize),
        );
        Self::ReplaceWithBuiltinCall(this, node, builtin::DetachContextCell);
    }

    pub unsafe fn LowerJSHasProperty(this: *mut Self, node: *mut Node) {
        let n = JSHasPropertyNode::new(node);
        let p = n.Parameters();
        if !(*PropertyAccess::feedback(p)).IsValid() {
            Node::RemoveInput(node, JSHasPropertyNode::FeedbackVectorIndex());
            Self::ReplaceWithBuiltinCall(this, node, builtin::HasProperty);
        } else {
            Node::InsertInput(
                n.base.base.op_arrow(),
                Self::zone(this),
                2,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::ReplaceWithBuiltinCall(this, node, builtin::KeyedHasIC);
        }
    }

    pub unsafe fn LowerJSLoadProperty(this: *mut Self, node: *mut Node) {
        let n = JSLoadPropertyNode::new(node);
        let p = n.Parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if Node::opcode(outer_state) != IrOpcode::kFrameState {
            Node::RemoveInput(n.base.base.op_arrow(), JSLoadPropertyNode::FeedbackVectorIndex());
            Node::InsertInput(
                n.base.base.op_arrow(),
                Self::zone(this),
                2,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::ReplaceWithBuiltinCall(
                this,
                node,
                if ShouldUseMegamorphicAccessBuiltin(
                    PropertyAccess::feedback(p),
                    OptionalRef::<NameRef>::new(),
                    access_mode::kLoad,
                    Self::broker(this),
                ) {
                    builtin::KeyedLoadICTrampoline_Megamorphic
                } else {
                    builtin::KeyedLoadICTrampoline
                },
            );
        } else {
            Node::InsertInput(
                n.base.base.op_arrow(),
                Self::zone(this),
                2,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::ReplaceWithBuiltinCall(
                this,
                node,
                if ShouldUseMegamorphicAccessBuiltin(
                    PropertyAccess::feedback(p),
                    OptionalRef::<NameRef>::new(),
                    access_mode::kLoad,
                    Self::broker(this),
                ) {
                    builtin::KeyedLoadIC_Megamorphic
                } else {
                    builtin::KeyedLoadIC
                },
            );
        }
    }

    pub unsafe fn LowerJSLoadNamed(this: *mut Self, node: *mut Node) {
        let n = JSLoadNamedNode::new(node);
        let p = n.Parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !(*NamedAccess::feedback(p)).IsValid() {
            Node::RemoveInput(n.base.base.op_arrow(), JSLoadNamedNode::FeedbackVectorIndex());
            Node::InsertInput(
                node,
                Self::zone(this),
                1,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Self::ReplaceWithBuiltinCall(this, node, builtin::GetProperty);
        } else if Node::opcode(outer_state) != IrOpcode::kFrameState {
            Node::RemoveInput(n.base.base.op_arrow(), JSLoadNamedNode::FeedbackVectorIndex());
            Node::InsertInput(
                node,
                Self::zone(this),
                1,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::InsertInput(
                node,
                Self::zone(this),
                2,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(NamedAccess::feedback(p)) as isize,
                ),
            );
            Self::ReplaceWithBuiltinCall(
                this,
                node,
                if ShouldUseMegamorphicAccessBuiltin(
                    NamedAccess::feedback(p),
                    OptionalRef::<NameRef>::new_NameRef(NamedAccess::name(p)),
                    access_mode::kLoad,
                    Self::broker(this),
                ) {
                    builtin::LoadICTrampoline_Megamorphic
                } else {
                    builtin::LoadICTrampoline
                },
            );
        } else {
            Node::InsertInput(
                node,
                Self::zone(this),
                1,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::InsertInput(
                node,
                Self::zone(this),
                2,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(NamedAccess::feedback(p)) as isize,
                ),
            );
            Self::ReplaceWithBuiltinCall(
                this,
                node,
                if ShouldUseMegamorphicAccessBuiltin(
                    NamedAccess::feedback(p),
                    OptionalRef::<NameRef>::new_NameRef(NamedAccess::name(p)),
                    access_mode::kLoad,
                    Self::broker(this),
                ) {
                    builtin::LoadIC_Megamorphic
                } else {
                    builtin::LoadIC
                },
            );
        }
    }

    pub unsafe fn LowerJSLoadNamedFromSuper(this: *mut Self, node: *mut Node) {
        let n = JSLoadNamedFromSuperNode::new(node);
        let p = n.Parameters();
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // Node inputs: receiver, home object, FeedbackVector.
        // LoadSuperIC expects: receiver, lookup start object, name, slot,
        // FeedbackVector.
        effect = TFGraph::NewNode_Operator_ptr_T_Node_ptr_Node_ptr_70::<Object>(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                JSGraph::simplified(Self::jsgraph(this)),
                &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            ),
            n.home_object(),
            effect,
            control,
        );
        let home_object_map = effect;
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                JSGraph::simplified(Self::jsgraph(this)),
                &AccessBuilder::ForMapPrototype(),
            ),
            home_object_map,
            effect,
            control,
        );
        let home_object_proto = effect;
        Node::ReplaceInput(n.base.base.op_arrow(), JSLoadNamedFromSuperNode::HomeObjectIndex(), home_object_proto);
        NodeProperties::ReplaceEffectInput(node, effect, 0);
        // If the code below will be used for the invalid feedback case, it needs to
        // be double-checked that the FeedbackVector parameter will be the
        // UndefinedConstant.
        Node::InsertInput(
            node,
            Self::zone(this),
            2,
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), NamedAccess::name(p).base.base, Self::broker(this)),
        );
        Node::InsertInput(
            node,
            Self::zone(this),
            3,
            MachineGraph::TaggedIndexConstant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(NamedAccess::feedback(p)) as isize,
            ),
        );
        Self::ReplaceWithBuiltinCall(this, node, builtin::LoadSuperIC);
    }

    pub unsafe fn LowerJSLoadGlobal(this: *mut Self, node: *mut Node) {
        let n = JSLoadGlobalNode::new(node);
        let p = n.Parameters();
        let flags = FrameStateFlagForCall(node);
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if Node::opcode(outer_state) != IrOpcode::kFrameState {
            Node::RemoveInput(n.base.base.op_arrow(), JSLoadGlobalNode::FeedbackVectorIndex());
            Node::InsertInput(
                node,
                Self::zone(this),
                0,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    LoadGlobalParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::InsertInput(
                node,
                Self::zone(this),
                1,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(LoadGlobalParameters::feedback(p)) as isize,
                ),
            );
            let callable = CodeFactory::LoadGlobalIC(Self::isolate(this), LoadGlobalParameters::typeof_mode(p));
            Self::ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32(this, node, callable, flags);
        } else {
            Node::InsertInput(
                node,
                Self::zone(this),
                0,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    LoadGlobalParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::InsertInput(
                node,
                Self::zone(this),
                1,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(LoadGlobalParameters::feedback(p)) as isize,
                ),
            );
            let callable =
                CodeFactory::LoadGlobalICInOptimizedCode(Self::isolate(this), LoadGlobalParameters::typeof_mode(p));
            Self::ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32(this, node, callable, flags);
        }
    }

    pub unsafe fn LowerJSGetIterator(this: *mut Self, node: *mut Node) {
        // TODO(v8:9625): Currently, the GetIterator operator is desugared in the
        // native context specialization phase. Thus, the following generic lowering
        // is not reachable unless that phase is disabled (e.g. for
        // native-context-independent code).
        // We can add a check in native context specialization to avoid desugaring
        // the GetIterator operator when feedback is megamorphic. This would reduce
        // the size of the compiled code as it would insert 1 call to the builtin
        // instead of 2 calls resulting from the generic lowering of the LoadNamed
        // and Call operators.

        let n = JSGetIteratorNode::new(node);
        let p = n.Parameters();
        let load_slot = MachineGraph::TaggedIndexConstant(
            Self::jsgraph(this) as *mut MachineGraph,
            (*GetIteratorParameters::loadFeedback(p)).slot.ToInt() as isize,
        );
        let call_slot = MachineGraph::TaggedIndexConstant(
            Self::jsgraph(this) as *mut MachineGraph,
            (*GetIteratorParameters::callFeedback(p)).slot.ToInt() as isize,
        );
        Node::InsertInput(node, Self::zone(this), 1, load_slot);
        Node::InsertInput(node, Self::zone(this), 2, call_slot);
        Self::ReplaceWithBuiltinCall(this, node, builtin::GetIteratorWithFeedback);
    }

    pub unsafe fn LowerJSSetKeyedProperty(this: *mut Self, node: *mut Node) {
        let n = JSSetKeyedPropertyNode::new(node);
        let p = n.Parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if Node::opcode(outer_state) != IrOpcode::kFrameState {
            Node::RemoveInput(n.base.base.op_arrow(), JSSetKeyedPropertyNode::FeedbackVectorIndex());
            Node::InsertInput(
                node,
                Self::zone(this),
                3,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            // KeyedStoreIC is currently a base class for multiple keyed property store
            // operations and contains mixed logic for set and define operations,
            // the paths are controlled by feedback.
            // TODO(v8:12548): refactor SetKeyedIC as a subclass of KeyedStoreIC, which
            // can be called here.
            Self::ReplaceWithBuiltinCall(
                this,
                node,
                if ShouldUseMegamorphicAccessBuiltin(
                    PropertyAccess::feedback(p),
                    OptionalRef::<NameRef>::new(),
                    access_mode::kStore,
                    Self::broker(this),
                ) {
                    builtin::KeyedStoreICTrampoline_Megamorphic
                } else {
                    builtin::KeyedStoreICTrampoline
                },
            );
        } else {
            Node::InsertInput(
                node,
                Self::zone(this),
                3,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::ReplaceWithBuiltinCall(
                this,
                node,
                if ShouldUseMegamorphicAccessBuiltin(
                    PropertyAccess::feedback(p),
                    OptionalRef::<NameRef>::new(),
                    access_mode::kStore,
                    Self::broker(this),
                ) {
                    builtin::KeyedStoreIC_Megamorphic
                } else {
                    builtin::KeyedStoreIC
                },
            );
        }
    }

    pub unsafe fn LowerJSDefineKeyedOwnProperty(this: *mut Self, node: *mut Node) {
        let n = JSDefineKeyedOwnPropertyNode::new(node);
        let p = n.Parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if Node::opcode(outer_state) != IrOpcode::kFrameState {
            Node::RemoveInput(n.base.base.op_arrow(), JSDefineKeyedOwnPropertyNode::FeedbackVectorIndex());
            Node::InsertInput(
                node,
                Self::zone(this),
                4,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::ReplaceWithBuiltinCall(this, node, builtin::DefineKeyedOwnICTrampoline);
        } else {
            Node::InsertInput(
                node,
                Self::zone(this),
                4,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(PropertyAccess::feedback(p)) as isize,
                ),
            );
            Self::ReplaceWithBuiltinCall(this, node, builtin::DefineKeyedOwnIC);
        }
    }

    pub unsafe fn LowerJSSetNamedProperty(this: *mut Self, node: *mut Node) {
        let n = JSSetNamedPropertyNode::new(node);
        let p = n.Parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if !(*NamedAccess::feedback(p)).IsValid() {
            Node::RemoveInput(n.base.base.op_arrow(), JSSetNamedPropertyNode::FeedbackVectorIndex());
            Node::InsertInput(
                node,
                Self::zone(this),
                1,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Self::ReplaceWithRuntimeCall(this, node, Runtime::kSetNamedProperty, -1);
        } else if Node::opcode(outer_state) != IrOpcode::kFrameState {
            Node::RemoveInput(n.base.base.op_arrow(), JSSetNamedPropertyNode::FeedbackVectorIndex());
            Node::InsertInput(
                node,
                Self::zone(this),
                1,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::InsertInput(
                node,
                Self::zone(this),
                3,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(NamedAccess::feedback(p)) as isize,
                ),
            );
            // StoreIC is currently a base class for multiple property store operations
            // and contains mixed logic for named and keyed, set and define operations,
            // the paths are controlled by feedback.
            // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can
            // be called here.
            Self::ReplaceWithBuiltinCall(
                this,
                node,
                if ShouldUseMegamorphicAccessBuiltin(
                    NamedAccess::feedback(p),
                    OptionalRef::<NameRef>::new(),
                    access_mode::kStore,
                    Self::broker(this),
                ) {
                    builtin::StoreICTrampoline_Megamorphic
                } else {
                    builtin::StoreICTrampoline
                },
            );
        } else {
            Node::InsertInput(
                node,
                Self::zone(this),
                1,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    NamedAccess::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::InsertInput(
                node,
                Self::zone(this),
                3,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(NamedAccess::feedback(p)) as isize,
                ),
            );
            Self::ReplaceWithBuiltinCall(
                this,
                node,
                if ShouldUseMegamorphicAccessBuiltin(
                    NamedAccess::feedback(p),
                    OptionalRef::<NameRef>::new(),
                    access_mode::kStore,
                    Self::broker(this),
                ) {
                    builtin::StoreIC_Megamorphic
                } else {
                    builtin::StoreIC
                },
            );
        }
    }

    pub unsafe fn LowerJSDefineNamedOwnProperty(this: *mut Self, node: *mut Node) {
        let flags = FrameStateFlagForCall(node);
        let n = JSDefineNamedOwnPropertyNode::new(node);
        let p = n.Parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if Node::opcode(outer_state) != IrOpcode::kFrameState {
            Node::RemoveInput(n.base.base.op_arrow(), JSDefineNamedOwnPropertyNode::FeedbackVectorIndex());
            Node::InsertInput(
                node,
                Self::zone(this),
                1,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    DefineNamedOwnPropertyParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::InsertInput(
                node,
                Self::zone(this),
                3,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(DefineNamedOwnPropertyParameters::feedback(p)) as isize,
                ),
            );
            let callable: Callable = if DefineNamedOwnPropertyParameters::in_literal(p) {
                CodeFactory::DefineNamedOwnInLiteralIC(Self::isolate(this))
            } else {
                CodeFactory::DefineNamedOwnIC(Self::isolate(this))
            };
            Self::ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32(this, node, callable, flags);
        } else {
            Node::InsertInput(
                node,
                Self::zone(this),
                1,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    DefineNamedOwnPropertyParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::InsertInput(
                node,
                Self::zone(this),
                3,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(DefineNamedOwnPropertyParameters::feedback(p)) as isize,
                ),
            );
            let callable: Callable = if DefineNamedOwnPropertyParameters::in_literal(p) {
                CodeFactory::DefineNamedOwnInLiteralICInOptimizedCode(Self::isolate(this))
            } else {
                CodeFactory::DefineNamedOwnICInOptimizedCode(Self::isolate(this))
            };
            Self::ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32(this, node, callable, flags);
        }
    }

    pub unsafe fn LowerJSStoreGlobal(this: *mut Self, node: *mut Node) {
        let n = JSStoreGlobalNode::new(node);
        let p = n.Parameters();
        let frame_state = n.base.frame_state();
        let outer_state = frame_state.outer_frame_state();
        if Node::opcode(outer_state) != IrOpcode::kFrameState {
            Node::RemoveInput(n.base.base.op_arrow(), JSStoreGlobalNode::FeedbackVectorIndex());
            Node::InsertInput(
                node,
                Self::zone(this),
                0,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    StoreGlobalParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::InsertInput(
                node,
                Self::zone(this),
                2,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(StoreGlobalParameters::feedback(p)) as isize,
                ),
            );
            Self::ReplaceWithBuiltinCall(this, node, builtin::StoreGlobalICTrampoline);
        } else {
            Node::InsertInput(
                node,
                Self::zone(this),
                0,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    StoreGlobalParameters::name(p).base.base,
                    Self::broker(this),
                ),
            );
            Node::InsertInput(
                node,
                Self::zone(this),
                2,
                MachineGraph::TaggedIndexConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    FeedbackSource::index(StoreGlobalParameters::feedback(p)) as isize,
                ),
            );
            Self::ReplaceWithBuiltinCall(this, node, builtin::StoreGlobalIC);
        }
    }

    pub unsafe fn LowerJSDefineKeyedOwnPropertyInLiteral(this: *mut Self, node: *mut Node) {
        let n = JSDefineKeyedOwnPropertyInLiteralNode::new(node);
        let p = n.Parameters();
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        Node::InsertInput(
            node,
            Self::zone(this),
            5,
            MachineGraph::TaggedIndexConstant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(FeedbackParameter::feedback(p)) as isize,
            ),
        );
        Self::ReplaceWithRuntimeCall(this, node, Runtime::kDefineKeyedOwnPropertyInLiteral, -1);
    }

    pub unsafe fn LowerJSStoreInArrayLiteral(this: *mut Self, node: *mut Node) {
        let n = JSStoreInArrayLiteralNode::new(node);
        let p = n.Parameters();
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        Node::InsertInput(
            node,
            Self::zone(this),
            3,
            MachineGraph::TaggedIndexConstant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(FeedbackParameter::feedback(p)) as isize,
            ),
        );
        Self::ReplaceWithBuiltinCall(this, node, builtin::StoreInArrayLiteralIC);
    }

    pub unsafe fn LowerJSDeleteProperty(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::DeleteProperty);
    }

    pub unsafe fn LowerJSGetSuperConstructor(this: *mut Self, node: *mut Node) {
        let active_function = NodeProperties::GetValueInput(node, 0);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                JSGraph::simplified(Self::jsgraph(this)),
                &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            ),
            active_function,
            effect,
            control,
        );
        let function_map = effect;
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        Node::ReplaceInput(node, 0, function_map);
        Node::ReplaceInput(node, 1, effect);
        Node::ReplaceInput(node, 2, control);
        Node::TrimInputCount(node, 3);
        NodeProperties::ChangeOp(
            node,
            SimplifiedOperatorBuilder::LoadField(
                JSGraph::simplified(Self::jsgraph(this)),
                &AccessBuilder::ForMapPrototype(),
            ),
        );
    }

    pub unsafe fn LowerJSFindNonDefaultConstructorOrConstruct(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::FindNonDefaultConstructorOrConstruct);
    }

    pub unsafe fn LowerJSHasInPrototypeChain(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithRuntimeCall(this, node, Runtime::kHasInPrototypeChain, -1);
    }

    pub unsafe fn LowerJSOrdinaryHasInstance(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::OrdinaryHasInstance);
    }

    pub unsafe fn LowerJSHasContextExtension(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSLoadContextNoCell(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSLoadContext(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSStoreContextNoCell(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSStoreContext(this: *mut Self, node: *mut Node) {
        // Eliminated in context specialization.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSCreate(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::FastNewObject);
    }

    pub unsafe fn LowerJSCreateArguments(this: *mut Self, node: *mut Node) {
        let type_ = *CreateArgumentsTypeOf(Node::op(node));
        match type_ {
            create_arguments_type::kMappedArguments => {
                Self::ReplaceWithRuntimeCall(this, node, Runtime::kNewSloppyArguments, -1);
            }
            create_arguments_type::kUnmappedArguments => {
                Self::ReplaceWithRuntimeCall(this, node, Runtime::kNewStrictArguments, -1);
            }
            create_arguments_type::kRestParameter => {
                Self::ReplaceWithRuntimeCall(this, node, Runtime::kNewRestParameter, -1);
            }
            _ => {}
        }
    }

    pub unsafe fn LowerJSCreateArray(this: *mut Self, node: *mut Node) {
        let p = CreateArrayParametersOf(Node::op(node));
        let arity = CreateArrayParameters::arity(p) as i32;
        let interface_descriptor = ArrayConstructorDescriptor::new();
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &raw const interface_descriptor.base.base.base,
            arity.wrapping_add(1),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
            Operator::properties(Node::op(node)),
            stub_call_mode::kCallCodeObject,
        );
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        let stub_code = JSGraph::ArrayConstructorStubConstant(Self::jsgraph(this)).to_Node_ptr();
        let stub_arity = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, JSParameterCount(arity));
        let site = CreateArrayParameters::site(p);
        let type_info: *mut Node = if site.has_value() {
            JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                site.compiler_value_const_e3572().base.base,
                Self::broker(this),
            )
        } else {
            JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr()
        };
        let receiver = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        Node::InsertInput(node, Self::zone(this), 0, stub_code);
        Node::InsertInput(node, Self::zone(this), 3, stub_arity);
        Node::InsertInput(node, Self::zone(this), 4, type_info);
        Node::InsertInput(node, Self::zone(this), 5, receiver);
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }

    pub unsafe fn LowerJSCreateArrayIterator(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSCreateAsyncFunctionObject(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSCreateCollectionIterator(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSCreateBoundFunction(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSObjectIsArray(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSCreateObject(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::CreateObjectWithoutProperties);
    }

    pub unsafe fn LowerJSCreateStringWrapper(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSParseInt(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::ParseInt);
    }

    pub unsafe fn LowerJSRegExpTest(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::RegExpPrototypeTestFast);
    }

    pub unsafe fn LowerJSCreateClosure(this: *mut Self, node: *mut Node) {
        let n = JSCreateClosureNode::new(node);
        let shared_info = n.shared_info();
        Node::InsertInput(
            node,
            Self::zone(this),
            0,
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), shared_info.base.base, Self::broker(this)),
        );
        // Preserve the control input so the call cannot float above a resumable
        // loop's SwitchOnGeneratorState where its context input may be undefined.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::FastNewClosure);
        Self::ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32_Flags_Property(
            this,
            node,
            callable,
            FrameStateFlagForCall(node),
            op_or(Operator::kNoDeopt, Operator::kNoThrow),
        );
    }

    pub unsafe fn LowerJSCreateFunctionContext(this: *mut Self, node: *mut Node) {
        let parameters = CreateFunctionContextParametersOf(Node::op(node));
        let scope_info = (*parameters).scope_info();
        let slot_count = (*parameters).slot_count();
        let scope_type = (*parameters).scope_type();
        let flags = FrameStateFlagForCall(node);
        if slot_count <= ConstructorBuiltins::MaximumFunctionContextSlots() {
            let callable = CodeFactory::FastNewFunctionContext(Self::isolate(this), scope_type);
            Node::InsertInput(
                node,
                Self::zone(this),
                0,
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), scope_info.base.base, Self::broker(this)),
            );
            Node::InsertInput(
                node,
                Self::zone(this),
                1,
                MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, slot_count),
            );
            Self::ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32(this, node, callable, flags);
        } else {
            Node::InsertInput(
                node,
                Self::zone(this),
                0,
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), scope_info.base.base, Self::broker(this)),
            );
            Self::ReplaceWithRuntimeCall(this, node, Runtime::kNewFunctionContext, -1);
        }
    }

    pub unsafe fn LowerJSCreateGeneratorObject(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::CreateGeneratorObject);
    }

    pub unsafe fn LowerJSCreateIterResultObject(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::CreateIterResultObject);
    }

    pub unsafe fn LowerJSCreateStringIterator(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSCreateKeyValueArray(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSCreatePromise(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSCreateTypedArray(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::CreateTypedArray);
    }

    pub unsafe fn LowerJSCreateLiteralArray(this: *mut Self, node: *mut Node) {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.Parameters();
        Node::InsertInput(
            node,
            Self::zone(this),
            1,
            MachineGraph::TaggedIndexConstant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(CreateLiteralParameters::feedback(p)) as isize,
            ),
        );
        Node::InsertInput(
            node,
            Self::zone(this),
            2,
            JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                CreateLiteralParameters::constant(p).base,
                Self::broker(this),
            ),
        );
        Node::InsertInput(
            node,
            Self::zone(this),
            3,
            JSGraph::SmiConstant(Self::jsgraph(this), CreateLiteralParameters::flags(p)),
        );
        // Use the CreateShallowArrayLiteral builtin only for shallow boilerplates
        // without properties up to the number of elements that the stubs can handle.
        if (CreateLiteralParameters::flags(p) & AggregateLiteral::kIsShallow as i32) != 0
            && CreateLiteralParameters::length(p) < ConstructorBuiltins::kMaximumClonedShallowArrayElements
        {
            Self::ReplaceWithBuiltinCall(this, node, builtin::CreateShallowArrayLiteral);
        } else {
            Self::ReplaceWithBuiltinCall(this, node, builtin::CreateArrayFromSlowBoilerplate);
        }
    }

    pub unsafe fn LowerJSGetTemplateObject(this: *mut Self, node: *mut Node) {
        let n = JSGetTemplateObjectNode::new(node);
        let p = n.Parameters();
        let shared = GetTemplateObjectParameters::shared(p);
        let description = GetTemplateObjectParameters::description(p);
        Node::InsertInput(
            node,
            Self::zone(this),
            0,
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), shared.base.base, Self::broker(this)),
        );
        Node::InsertInput(
            node,
            Self::zone(this),
            1,
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), description.base.base, Self::broker(this)),
        );
        Node::InsertInput(
            node,
            Self::zone(this),
            2,
            MachineGraph::UintPtrConstant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(GetTemplateObjectParameters::feedback(p)) as usize,
            ),
        );
        Self::ReplaceWithBuiltinCall(this, node, builtin::GetTemplateObject);
    }

    pub unsafe fn LowerJSCreateEmptyLiteralArray(this: *mut Self, node: *mut Node) {
        let n = JSCreateEmptyLiteralArrayNode::new(node);
        let p = n.Parameters();
        Node::InsertInput(
            node,
            Self::zone(this),
            1,
            MachineGraph::TaggedIndexConstant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(FeedbackParameter::feedback(p)) as isize,
            ),
        );
        // Preserve the control input so the call cannot float above a resumable
        // loop's SwitchOnGeneratorState.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::CreateEmptyArrayLiteral);
        Self::ReplaceWithBuiltinCall_Node_ptr_Callable_Flags_Flag_u32_Flags_Property(
            this,
            node,
            callable,
            FrameStateFlagForCall(node),
            op_or(Operator::kNoDeopt, Operator::kNoThrow),
        );
    }

    pub unsafe fn LowerJSCreateArrayFromIterable(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::IterableToListWithSymbolLookup);
    }

    pub unsafe fn LowerJSSetPrototypeProperties(this: *mut Self, node: *mut Node) {
        let p = SetPrototypePropertiesParametersOf(Node::op(node));
        let boilerplate_desc = JSGraph::HeapConstantNoHole(
            Self::jsgraph(this),
            Handle::<HeapObject>::new_T_172::<ObjectBoilerplateDescription>(ObjectBoilerplateDescriptionRef::object(
                &raw const p.constant,
            )),
        );
        let feedback_array = JSGraph::HeapConstantNoHole(
            Self::jsgraph(this),
            Handle::<HeapObject>::new_T_172::<ClosureFeedbackCellArray>(
                JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<ClosureFeedbackCellArray>(
                    Self::broker(this),
                    FeedbackVector::closure_feedback_cell_array(
                        p.source.vector.internal_op_arrow_const_e867b().op_arrow(),
                    ),
                ),
            ),
        );
        let slot = JSGraph::SmiConstant(Self::jsgraph(this), FeedbackSource::index(&raw const p.source));
        // Shuffling inputs.
        // Before (from BytecodeGraphBuilder): {acc}
        Node::InsertInput(node, Self::zone(this), 1, boilerplate_desc);
        Node::InsertInput(node, Self::zone(this), 2, feedback_array);
        Node::InsertInput(node, Self::zone(this), 3, slot);
        // After: {acc, boileplate, feedback_array, slot_idx}
        Self::ReplaceWithRuntimeCall(this, node, Runtime::kSetPrototypeProperties, -1);
    }

    pub unsafe fn LowerJSCreateLiteralObject(this: *mut Self, node: *mut Node) {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.Parameters();
        Node::InsertInput(
            node,
            Self::zone(this),
            1,
            MachineGraph::TaggedIndexConstant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(CreateLiteralParameters::feedback(p)) as isize,
            ),
        );
        Node::InsertInput(
            node,
            Self::zone(this),
            2,
            JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                CreateLiteralParameters::constant(p).base,
                Self::broker(this),
            ),
        );
        Node::InsertInput(
            node,
            Self::zone(this),
            3,
            JSGraph::SmiConstant(Self::jsgraph(this), CreateLiteralParameters::flags(p)),
        );
        // Use the CreateShallowObjectLiteratal builtin only for shallow boilerplates
        // without elements up to the number of properties that the stubs can handle.
        if (CreateLiteralParameters::flags(p) & AggregateLiteral::kIsShallow as i32) != 0
            && CreateLiteralParameters::length(p) <= ConstructorBuiltins::kMaximumClonedShallowObjectProperties
        {
            Self::ReplaceWithBuiltinCall(this, node, builtin::CreateShallowObjectLiteral);
        } else {
            Self::ReplaceWithBuiltinCall(this, node, builtin::CreateObjectFromSlowBoilerplate);
        }
    }

    pub unsafe fn LowerJSCloneObject(this: *mut Self, node: *mut Node) {
        let n = JSCloneObjectNode::new(node);
        let p = n.Parameters();
        Node::InsertInput(
            node,
            Self::zone(this),
            1,
            JSGraph::SmiConstant(Self::jsgraph(this), CloneObjectParameters::flags(p)),
        );
        Node::InsertInput(
            node,
            Self::zone(this),
            2,
            MachineGraph::TaggedIndexConstant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(CloneObjectParameters::feedback(p)) as isize,
            ),
        );
        Self::ReplaceWithBuiltinCall(this, node, builtin::CloneObjectIC);
    }

    pub unsafe fn LowerJSCreateEmptyLiteralObject(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithBuiltinCall(this, node, builtin::CreateEmptyLiteralObject);
    }

    pub unsafe fn LowerJSCreateLiteralRegExp(this: *mut Self, node: *mut Node) {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.Parameters();
        Node::InsertInput(
            node,
            Self::zone(this),
            1,
            MachineGraph::TaggedIndexConstant(
                Self::jsgraph(this) as *mut MachineGraph,
                FeedbackSource::index(CreateLiteralParameters::feedback(p)) as isize,
            ),
        );
        Node::InsertInput(
            node,
            Self::zone(this),
            2,
            JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                CreateLiteralParameters::constant(p).base,
                Self::broker(this),
            ),
        );
        Node::InsertInput(
            node,
            Self::zone(this),
            3,
            JSGraph::SmiConstant(Self::jsgraph(this), CreateLiteralParameters::flags(p)),
        );
        Self::ReplaceWithBuiltinCall(this, node, builtin::CreateRegExpLiteral);
    }

    pub unsafe fn LowerJSCreateCatchContext(this: *mut Self, node: *mut Node) {
        let scope_info = ScopeInfoOf(Node::op(node));
        Node::InsertInput(
            node,
            Self::zone(this),
            1,
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), scope_info.base.base, Self::broker(this)),
        );
        Self::ReplaceWithRuntimeCall(this, node, Runtime::kPushCatchContext, -1);
    }

    pub unsafe fn LowerJSCreateWithContext(this: *mut Self, node: *mut Node) {
        let scope_info = ScopeInfoOf(Node::op(node));
        Node::InsertInput(
            node,
            Self::zone(this),
            1,
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), scope_info.base.base, Self::broker(this)),
        );
        Self::ReplaceWithRuntimeCall(this, node, Runtime::kPushWithContext, -1);
    }

    pub unsafe fn LowerJSCreateBlockContext(this: *mut Self, node: *mut Node) {
        let scope_info = ScopeInfoOf(Node::op(node));
        Node::InsertInput(
            node,
            Self::zone(this),
            0,
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), scope_info.base.base, Self::broker(this)),
        );
        Self::ReplaceWithRuntimeCall(this, node, Runtime::kPushBlockContext, -1);
    }

    /// TODO(jgruber,v8:8888): Should this collect feedback?
    pub unsafe fn LowerJSConstructForwardVarargs(this: *mut Self, node: *mut Node) {
        let p = *ConstructForwardVarargsParametersOf(Node::op(node));
        let arg_count = p.arity().wrapping_sub(2) as i32;
        let flags = FrameStateFlagForCall(node);
        let callable = CodeFactory::ConstructForwardVarargs(Self::isolate(this));
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &callable.descriptor(),
            arg_count.wrapping_add(1),
            flags,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let stub_code =
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code()));
        let stub_arity =
            MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, JSParameterCount(arg_count));
        let start_index = MachineGraph::Uint32Constant(Self::jsgraph(this) as *mut MachineGraph, p.start_index());
        let receiver = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        Node::InsertInput(node, Self::zone(this), 0, stub_code);
        Node::InsertInput(node, Self::zone(this), 3, stub_arity);
        Node::InsertInput(node, Self::zone(this), 4, start_index);
        Node::InsertInput(node, Self::zone(this), 5, receiver);
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }

    pub unsafe fn LowerJSConstructForwardAllArgs(this: *mut Self, node: *mut Node) {
        // Inlined JSConstructForwardAllArgs are reduced earlier in the pipeline in
        // JSCallReducer.
        let n = JSConstructNodeBase::<1003>::compiler_new_Node_ptr_a5509(node);
        // Call a builtin for forwarding the arguments of non-inlined (i.e. outermost)
        // frames.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::ConstructForwardAllArgs);
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &callable.descriptor(),
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let stub_code =
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code()));
        // Shuffling inputs.
        // Before: {target, new target, feedback vector}
        Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
        Node::InsertInput(node, Self::zone(this), 0, stub_code);
        // After: {code, target, new target}
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }

    pub unsafe fn LowerJSConstruct(this: *mut Self, node: *mut Node) {
        let n = JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(node);
        let p = JSConstructNodeBase::<1004>::Parameters(&raw const n);
        let arg_count = ConstructParameters::arity_without_implicit_args(p);
        let flags = FrameStateFlagForCall(node);
        let stack_argument_count = arg_count.wrapping_add(JSGenericLowering_LowerJSConstruct_kReceiver);
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::Construct);
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &callable.descriptor(),
            stack_argument_count,
            flags,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let stub_code =
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code()));
        let stub_arity =
            MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, JSParameterCount(arg_count));
        let receiver = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
        Node::InsertInput(node, Self::zone(this), 0, stub_code);
        Node::InsertInput(node, Self::zone(this), 3, stub_arity);
        Node::InsertInput(node, Self::zone(this), 4, receiver);
        // After: {code, target, new_target, arity, receiver, ...args}.

        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }
}

pub const JSGenericLowering_LowerJSConstruct_kReceiver: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn LowerJSConstructWithArrayLike(this: *mut Self, node: *mut Node) {
        let n = JSConstructNodeBase::<1005>::compiler_new_Node_ptr_e9986(node);
        let p = JSConstructNodeBase::<1005>::Parameters(&raw const n);
        let flags = FrameStateFlagForCall(node);
        let arg_count = ConstructParameters::arity_without_implicit_args(p);
        let stack_argument_count = arg_count
            .wrapping_sub(JSGenericLowering_LowerJSConstructWithArrayLike_kArgumentList)
            .wrapping_add(JSGenericLowering_LowerJSConstructWithArrayLike_kReceiver);
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::ConstructWithArrayLike);
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &callable.descriptor(),
            stack_argument_count,
            flags,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let stub_code =
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code()));
        let receiver = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
        Node::InsertInput(node, Self::zone(this), 0, stub_code);
        Node::InsertInput(node, Self::zone(this), 4, receiver);
        // After: {code, target, new_target, arguments_list, receiver}.

        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }
}

pub const JSGenericLowering_LowerJSConstructWithArrayLike_kReceiver: i32 = 1;

pub const JSGenericLowering_LowerJSConstructWithArrayLike_kArgumentList: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn LowerJSConstructWithSpread(this: *mut Self, node: *mut Node) {
        let n = JSConstructNodeBase::<1006>::compiler_new_Node_ptr_e2dc7(node);
        let p = JSConstructNodeBase::<1006>::Parameters(&raw const n);
        let arg_count = ConstructParameters::arity_without_implicit_args(p);
        let flags = FrameStateFlagForCall(node);
        let stack_argument_count = arg_count
            .wrapping_add(JSGenericLowering_LowerJSConstructWithSpread_kReceiver)
            .wrapping_sub(JSGenericLowering_LowerJSConstructWithSpread_kTheSpread);
        let callable = CodeFactory::ConstructWithSpread(Self::isolate(this));
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &callable.descriptor(),
            stack_argument_count,
            flags,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let stub_code =
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code()));
        // We pass the spread in a register, not on the stack.
        let stub_arity = MachineGraph::Int32Constant(
            Self::jsgraph(this) as *mut MachineGraph,
            JSParameterCount(arg_count.wrapping_sub(JSGenericLowering_LowerJSConstructWithSpread_kTheSpread)),
        );
        let receiver = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
        let spread = Node::RemoveInput(node, JSCallOrConstructNode::LastArgumentIndex(&raw const n.base));
        Node::InsertInput(node, Self::zone(this), 0, stub_code);
        Node::InsertInput(node, Self::zone(this), 3, stub_arity);
        Node::InsertInput(node, Self::zone(this), 4, spread);
        Node::InsertInput(node, Self::zone(this), 5, receiver);
        // After: {code, target, new_target, arity, spread, receiver, ...args}.

        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }
}

pub const JSGenericLowering_LowerJSConstructWithSpread_kReceiver: i32 = 1;

/// Included in `arg_count`.
pub const JSGenericLowering_LowerJSConstructWithSpread_kTheSpread: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn LowerJSCallForwardVarargs(this: *mut Self, node: *mut Node) {
        let p = *CallForwardVarargsParametersOf(Node::op(node));
        let arg_count = p.arity().wrapping_sub(2) as i32;
        let flags = FrameStateFlagForCall(node);
        let callable = CodeFactory::CallForwardVarargs(Self::isolate(this));
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &callable.descriptor(),
            arg_count.wrapping_add(1),
            flags,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let stub_code =
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code()));
        let stub_arity =
            MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, JSParameterCount(arg_count));
        let start_index = MachineGraph::Uint32Constant(Self::jsgraph(this) as *mut MachineGraph, p.start_index());
        Node::InsertInput(node, Self::zone(this), 0, stub_code);
        Node::InsertInput(node, Self::zone(this), 2, stub_arity);
        Node::InsertInput(node, Self::zone(this), 3, start_index);
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }

    pub unsafe fn LowerJSCall(this: *mut Self, node: *mut Node) {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let arg_count = CallParameters::arity_without_implicit_args(p);
        let mode = CallParameters::convert_mode(p);
        Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
        let callable = CodeFactory::Call(Self::isolate(this), mode);
        let flags = FrameStateFlagForCall(node);
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &callable.descriptor(),
            arg_count.wrapping_add(1),
            flags,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let stub_code =
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code()));
        let stub_arity =
            MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, JSParameterCount(arg_count));
        Node::InsertInput(node, Self::zone(this), 0, stub_code);
        Node::InsertInput(node, Self::zone(this), 2, stub_arity);
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }

    pub unsafe fn LowerJSCallWithArrayLike(this: *mut Self, node: *mut Node) {
        let n = JSCallNodeBase::<999>::compiler_new_Node_ptr_3024e(node);
        let p = JSCallNodeBase::<999>::Parameters(&raw const n);
        let arg_count = CallParameters::arity_without_implicit_args(p);
        let flags = FrameStateFlagForCall(node);
        let stack_argument_count = arg_count
            .wrapping_sub(JSGenericLowering_LowerJSCallWithArrayLike_kArgumentsList)
            .wrapping_add(JSGenericLowering_LowerJSCallWithArrayLike_kReceiver);
        let callable = CodeFactory::CallWithArrayLike(Self::isolate(this));
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &callable.descriptor(),
            stack_argument_count,
            flags,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let stub_code =
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code()));
        let receiver = JSCallNodeBase::<999>::receiver(&raw const n).to_Node_ptr();
        let arguments_list = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        // Shuffling inputs.
        // Before: {target, receiver, arguments_list, vector}.

        Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
        Node::InsertInput(node, Self::zone(this), 0, stub_code);
        Node::ReplaceInput(node, 2, arguments_list);
        Node::ReplaceInput(node, 3, receiver);
        // After: {code, target, arguments_list, receiver}.

        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }
}

pub const JSGenericLowering_LowerJSCallWithArrayLike_kArgumentsList: i32 = 1;

pub const JSGenericLowering_LowerJSCallWithArrayLike_kReceiver: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn LowerJSCallWithSpread(this: *mut Self, node: *mut Node) {
        let n = JSCallNodeBase::<1000>::compiler_new_Node_ptr_f0610(node);
        let p = JSCallNodeBase::<1000>::Parameters(&raw const n);
        let arg_count = CallParameters::arity_without_implicit_args(p);
        let flags = FrameStateFlagForCall(node);
        let stack_argument_count = arg_count
            .wrapping_sub(JSGenericLowering_LowerJSCallWithSpread_kTheSpread)
            .wrapping_add(JSGenericLowering_LowerJSCallWithSpread_kReceiver);
        let callable = CodeFactory::CallWithSpread(Self::isolate(this));
        // If this fails, we might need to update the parameter reordering code
        // to ensure that the additional arguments passed via stack are pushed
        // between top of stack and JS arguments.
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &callable.descriptor(),
            stack_argument_count,
            flags,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let stub_code =
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code()));
        // We pass the spread in a register, not on the stack.
        let stub_arity = MachineGraph::Int32Constant(
            Self::jsgraph(this) as *mut MachineGraph,
            JSParameterCount(arg_count.wrapping_sub(JSGenericLowering_LowerJSCallWithSpread_kTheSpread)),
        );
        // Shuffling inputs.
        // Before: {target, receiver, ...args, spread, vector}.

        Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
        let spread = Node::RemoveInput(node, JSCallOrConstructNode::LastArgumentIndex(&raw const n.base));
        Node::InsertInput(node, Self::zone(this), 0, stub_code);
        Node::InsertInput(node, Self::zone(this), 2, stub_arity);
        Node::InsertInput(node, Self::zone(this), 3, spread);
        // After: {code, target, arity, spread, receiver, ...args}.

        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
    }
}

pub const JSGenericLowering_LowerJSCallWithSpread_kReceiver: i32 = 1;

pub const JSGenericLowering_LowerJSCallWithSpread_kTheSpread: i32 = 1;

impl JSGenericLowering {
    pub unsafe fn LowerJSCallRuntime(this: *mut Self, node: *mut Node) {
        let p = CallRuntimeParametersOf(Node::op(node));
        Self::ReplaceWithRuntimeCall(this, node, (*p).id(), (*p).arity() as i32);
    }

    /// Will be lowered in SimplifiedLowering.
    pub unsafe fn LowerJSWasmCall(this: *mut Self, node: *mut Node) {}

    pub unsafe fn LowerJSForInPrepare(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSForInNext(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSForOfNext(this: *mut Self, node: *mut Node) {
        let n = JSForOfNextNode::new(node);
        let p = n.Parameters();
        let call_slot = JSGraph::SmiConstant(Self::jsgraph(this), (*ForOfNextParameters::callFeedback(p)).slot.ToInt());
        Node::InsertInput(node, Self::zone(this), 3, call_slot);
        Self::ReplaceWithBuiltinCall(this, node, builtin::ForOfNext);
    }

    pub unsafe fn LowerJSLoadMessage(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSStoreMessage(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSLoadModule(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSStoreModule(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSGetImportMeta(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithRuntimeCall(this, node, Runtime::kGetImportMetaObject, -1);
    }

    pub unsafe fn LowerJSGeneratorStore(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSGeneratorRestoreContinuation(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSGeneratorRestoreContextNoCell(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSGeneratorRestoreInputOrDebugPos(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSGeneratorRestoreRegister(this: *mut Self, node: *mut Node) {
        // Eliminated in typed lowering.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSStackCheck(this: *mut Self, node: *mut Node) {
        // Lowered later in Turboshaft.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LowerJSDebugger(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithRuntimeCall(this, node, Runtime::kHandleDebuggerStatement, -1);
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

/// Lowers JS-level operators to runtime and IC calls in the "generic" case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGenericLowering {
    pub base: AdvancedReducer,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGenericLowering_vtable {
    pub destroy: unsafe fn(*mut JSGenericLowering),
    pub delete: unsafe fn(*mut JSGenericLowering),
    pub reducer_name: unsafe fn(*const JSGenericLowering) -> *const i8,
    pub Finalize: unsafe fn(*mut JSGenericLowering),
    pub Reduce: unsafe fn(*mut JSGenericLowering, *mut Node) -> Reduction,
}

impl rt::Destroy for JSGenericLowering {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGenericLowering) { JSGenericLowering::dtor(this) }
}

pub static JSGenericLowering_VTABLE: rt::Const<(rt::VTable<JSGenericLowering_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSGenericLowering_vtable {
            destroy: JSGenericLowering::dtor,
            delete: |p0| unsafe {
                JSGenericLowering::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: JSGenericLowering::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: JSGenericLowering::Reduce,
        },
    },));

impl JSGenericLowering {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSGenericLowering".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }
}
