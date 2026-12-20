// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-typer.cc, src/compiler/turbofan-typer.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_fast_api_calls::{CFunctionInfo, c_function_info_int64_representation, c_type_info_type};
use crate::lib::__ostream::basic_ostream::{
    op_shl_StdoutStream___iom_t5_0, op_shl_StdoutStream_f64_0, op_shl_i8_array_ref, op_shl_i8_ptr_ref, op_shl_u32_ref,
};
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_f790, __tree_node_3004};
use crate::lib::__vector::vector::vector_WasmFunction;
use crate::lib::iomanip::__Cr_setprecision_i32_62ece;
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator, map_i32_3f10};
use crate::lib::set::set_u32_less_u32_ZoneAllocator_u32;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::src::base::bit_field::BitField_i32_0_10;
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5, base_op_and_T_T_da37f, base_op_or_T_T_53507};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{
    create_arguments_type, kExternalBigInt64Array, kExternalBigUint64Array, kExternalFloat16Array,
    kExternalFloat32Array, kExternalFloat64Array, kExternalInt16Array, kExternalInt32Array, kExternalInt8Array,
    kExternalUint16Array, kExternalUint32Array, kExternalUint8Array, kExternalUint8ClampedArray, kMaxSafeInteger,
    kMaxUInt16,
};
use crate::src::compiler::common_operator::{
    ExitMachineGraphParameters, ExitMachineGraphParametersOf, HeapConstantOf, OsrValueIndexOf, ParameterIndexOf,
    ProjectionIndexOf, StartNode,
};
use crate::src::compiler::graph_reducer::{GraphReducer, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    FeedbackCellRef, HeapObjectRef, JSFunctionRef, MapRef, ObjectRef, OptionalRef_ArrowOperatorHelper,
    SharedFunctionInfoRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_FeedbackCell};
use crate::src::compiler::js_operator::{
    CallRuntimeParametersOf, ContextAccessOf, CreateArgumentsTypeOf, JSCreateClosureNode, JSWasmCallNode,
    JSWasmCallParameters, JSWasmCallParametersOf,
};
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::loop_variable_optimizer::{InductionVariable, InductionVariable_Bound, LoopVariableOptimizer};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::{OpEqualTo_f64, OpHash_f64, OpParameter, Operator};
use crate::src::compiler::simplified_operator::{
    AllocateTypeOf, ElementAccessOf, ExternalArrayTypeOf, FastApiCallParameters, FastApiCallParametersOf,
    FeedbackCellOf, FieldAccessOf,
};
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::IsClassConstructor;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::runtime::runtime::Runtime;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneSet_u32, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Typer_Decorator {
    pub base: GraphDecorator,
    pub typer_: *mut Typer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Typer_Decorator_vtable {
    pub destroy: unsafe fn(*mut Typer_Decorator),
    pub delete: unsafe fn(*mut Typer_Decorator),
    pub Decorate: unsafe fn(*mut Typer_Decorator, *mut Node),
}

pub static Typer_Decorator_VTABLE: rt::Const<(rt::VTable<Typer_Decorator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Typer_Decorator_vtable {
        destroy: Typer_Decorator::dtor,
        delete: |p0| unsafe {
            Typer_Decorator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Typer_Decorator>());
        },
        Decorate: Typer_Decorator::Decorate,
    },
},));

impl Typer_Decorator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphDecorator::dtor(this as *mut GraphDecorator); }

    #[inline]
    pub unsafe fn new(typer: *mut Typer) -> Self {
        let mut this = Self { base: GraphDecorator::new(), typer_: typer };
        this.base.vptr = &raw const Typer_Decorator_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl Typer {
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        flags: Flags<u8>,
        graph: *mut TFGraph,
        tick_counter: *mut TickCounter,
    ) {
        (*this).flags_ = flags;
        (*this).graph_ = graph;
        (*this).decorator_ = std::ptr::null_mut::<Typer_Decorator>();
        (*this).cache_ = TypeCache::Get();
        (*this).broker_ = broker;
        OperationTyper::ctor(&raw mut (*this).operation_typer_, broker, Self::zone(this));
        (*this).tick_counter_ = tick_counter;
        (*this).singleton_false_ = Type::new();
        (*this).singleton_true_ = Type::new();
        (*this).singleton_false_ = OperationTyper::singleton_false(&raw const (*this).operation_typer_);
        (*this).singleton_true_ = OperationTyper::singleton_true(&raw const (*this).operation_typer_);
        (*this).decorator_ =
            Zone::internal_New_T_102_41a51::<Typer_Decorator>(Self::zone(this), Typer_Decorator::new(this));
        TFGraph::AddDecorator((*this).graph_, (*this).decorator_ as *mut GraphDecorator);
    }

    pub unsafe fn dtor(this: *mut Self) {
        TFGraph::RemoveDecorator((*this).graph_, (*this).decorator_ as *mut GraphDecorator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Typer_Visitor {
    pub base: Reducer,
    pub typer_: *mut Typer,
    pub induction_vars_: *mut LoopVariableOptimizer,
    pub weakened_nodes_: ZoneSet_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Typer_Visitor_vtable {
    pub destroy: unsafe fn(*mut Typer_Visitor),
    pub delete: unsafe fn(*mut Typer_Visitor),
    pub reducer_name: unsafe fn(*const Typer_Visitor) -> *const i8,
    pub Finalize: unsafe fn(*mut Typer_Visitor),
    pub Reduce: unsafe fn(*mut Typer_Visitor, *mut Node) -> Reduction,
}

impl rt::Destroy for Typer_Visitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Typer_Visitor) { Typer_Visitor::dtor(this) }
}

pub static Typer_Visitor_VTABLE: rt::Const<(rt::VTable<Typer_Visitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Typer_Visitor_vtable {
        destroy: Typer_Visitor::dtor,
        delete: |p0| unsafe {
            Typer_Visitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: Typer_Visitor::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: Typer_Visitor::Reduce,
    },
},));

impl Typer_Visitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Typer_Visitor_VTABLE.0.0.slots as *const rt::Table;
        ZoneSet_u32::internal_dtor_76297(&raw mut (*this).weakened_nodes_);
        Reducer::dtor(this as *mut Reducer);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, typer: *mut Typer, induction_vars: *mut LoopVariableOptimizer) {
        *(this as *mut Reducer) = Reducer::new();
        (*this).base.vptr = &raw const Typer_Visitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).typer_ = typer;
        (*this).induction_vars_ = induction_vars;
        ZoneSet_u32::ctor(&raw mut (*this).weakened_nodes_, Typer::zone(typer));
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"Typer".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if Operator::ValueOutputCount(Node::op(node)) == 0 {
            return Reducer::NoChange();
        }
        Self::UpdateType(this, node, Self::TypeNode(this, node))
    }

    #[inline]
    pub unsafe fn TypeNode(this: *mut Self, node: *mut Node) -> Type {
        match Node::opcode(node) {
            IrOpcode::kJSDecrement => return Self::TypeJSDecrement(this, Self::Operand(this, node, 0)),
            IrOpcode::kJSIncrement => return Self::TypeJSIncrement(this, Self::Operand(this, node, 0)),
            IrOpcode::kJSBitwiseNot => return Self::TypeJSBitwiseNot(this, Self::Operand(this, node, 0)),
            IrOpcode::kJSNegate => return Self::TypeJSNegate(this, Self::Operand(this, node, 0)),
            IrOpcode::kJSToLength => return Self::TypeJSToLength(this, Self::Operand(this, node, 0)),
            IrOpcode::kJSToName => return Self::TypeJSToName(this, Self::Operand(this, node, 0)),
            IrOpcode::kJSToNumber => return Self::TypeJSToNumber(this, Self::Operand(this, node, 0)),
            IrOpcode::kJSToNumberConvertBigInt => {
                return Self::TypeJSToNumberConvertBigInt(this, Self::Operand(this, node, 0));
            }
            IrOpcode::kJSToBigInt => return Self::TypeJSToBigInt(this, Self::Operand(this, node, 0)),
            IrOpcode::kJSToBigIntConvertNumber => {
                return Self::TypeJSToBigIntConvertNumber(this, Self::Operand(this, node, 0));
            }
            IrOpcode::kJSToNumeric => return Self::TypeJSToNumeric(this, Self::Operand(this, node, 0)),
            IrOpcode::kJSToObject => return Self::TypeJSToObject(this, Self::Operand(this, node, 0)),
            IrOpcode::kJSToString => return Self::TypeJSToString(this, Self::Operand(this, node, 0)),
            IrOpcode::kJSParseInt => return Self::TypeJSParseInt(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberAbs => return Self::TypeNumberAbs(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberAcos => return Self::TypeNumberAcos(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberAcosh => return Self::TypeNumberAcosh(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberAsin => return Self::TypeNumberAsin(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberAsinh => return Self::TypeNumberAsinh(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberAtan => return Self::TypeNumberAtan(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberAtanh => return Self::TypeNumberAtanh(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberCbrt => return Self::TypeNumberCbrt(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberCeil => return Self::TypeNumberCeil(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberClz32 => return Self::TypeNumberClz32(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberCos => return Self::TypeNumberCos(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberCosh => return Self::TypeNumberCosh(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberExp => return Self::TypeNumberExp(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberExpm1 => return Self::TypeNumberExpm1(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberFloor => return Self::TypeNumberFloor(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberFround => return Self::TypeNumberFround(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberLog => return Self::TypeNumberLog(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberLog1p => return Self::TypeNumberLog1p(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberLog2 => return Self::TypeNumberLog2(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberLog10 => return Self::TypeNumberLog10(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberRound => return Self::TypeNumberRound(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberSign => return Self::TypeNumberSign(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberSin => return Self::TypeNumberSin(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberSinh => return Self::TypeNumberSinh(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberSqrt => return Self::TypeNumberSqrt(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberTan => return Self::TypeNumberTan(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberTanh => return Self::TypeNumberTanh(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberTrunc => return Self::TypeNumberTrunc(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberToBoolean => return Self::TypeNumberToBoolean(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberToInt32 => return Self::TypeNumberToInt32(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberToString => return Self::TypeNumberToString(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberToUint32 => return Self::TypeNumberToUint32(this, Self::Operand(this, node, 0)),
            IrOpcode::kNumberToUint8Clamped => {
                return Self::TypeNumberToUint8Clamped(this, Self::Operand(this, node, 0));
            }
            IrOpcode::kIntegral32OrMinusZeroToBigInt => {
                return Self::TypeIntegral32OrMinusZeroToBigInt(this, Self::Operand(this, node, 0));
            }
            IrOpcode::kNumberSilenceNaN => return Self::TypeNumberSilenceNaN(this, Self::Operand(this, node, 0)),
            IrOpcode::kBigIntNegate => return Self::TypeBigIntNegate(this, Self::Operand(this, node, 0)),
            IrOpcode::kCheckBigInt => return Self::TypeCheckBigInt(this, Self::Operand(this, node, 0)),
            IrOpcode::kCheckedBigIntToBigInt64 => {
                return Self::TypeCheckedBigIntToBigInt64(this, Self::Operand(this, node, 0));
            }
            IrOpcode::kSpeculativeToNumber => return Self::TypeSpeculativeToNumber(this, Self::Operand(this, node, 0)),
            IrOpcode::kSpeculativeBigIntAsIntN => {
                return Self::TypeSpeculativeBigIntAsIntN(this, Self::Operand(this, node, 0));
            }
            IrOpcode::kSpeculativeBigIntAsUintN => {
                return Self::TypeSpeculativeBigIntAsUintN(this, Self::Operand(this, node, 0));
            }
            IrOpcode::kSpeculativeBigIntNegate => {
                return Self::TypeSpeculativeBigIntNegate(this, Self::Operand(this, node, 0));
            }
            IrOpcode::kSpeculativeToBigInt => return Self::TypeSpeculativeToBigInt(this, Self::Operand(this, node, 0)),
            IrOpcode::kChangeUint32ToUint64 => {
                return Self::TypeChangeUint32ToUint64(this, Self::Operand(this, node, 0));
            }
            IrOpcode::kJSEqual => {
                return Self::TypeJSEqual(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSStrictEqual => {
                return Self::TypeJSStrictEqual(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSLessThan => {
                return Self::TypeJSLessThan(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSGreaterThan => {
                return Self::TypeJSGreaterThan(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSLessThanOrEqual => {
                return Self::TypeJSLessThanOrEqual(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSGreaterThanOrEqual => {
                return Self::TypeJSGreaterThanOrEqual(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSBitwiseOr => {
                return Self::TypeJSBitwiseOr(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSBitwiseXor => {
                return Self::TypeJSBitwiseXor(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSBitwiseAnd => {
                return Self::TypeJSBitwiseAnd(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSShiftLeft => {
                return Self::TypeJSShiftLeft(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSShiftRight => {
                return Self::TypeJSShiftRight(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSShiftRightLogical => {
                return Self::TypeJSShiftRightLogical(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSAdd => {
                return Self::TypeJSAdd(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSSubtract => {
                return Self::TypeJSSubtract(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSMultiply => {
                return Self::TypeJSMultiply(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSDivide => {
                return Self::TypeJSDivide(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSModulus => {
                return Self::TypeJSModulus(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSExponentiate => {
                return Self::TypeJSExponentiate(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSHasInPrototypeChain => {
                return Self::TypeJSHasInPrototypeChain(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kJSInstanceOf => {
                return Self::TypeJSInstanceOf(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kJSOrdinaryHasInstance => {
                return Self::TypeJSOrdinaryHasInstance(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kNumberAdd => {
                return Self::TypeNumberAdd(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberSubtract => {
                return Self::TypeNumberSubtract(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberMultiply => {
                return Self::TypeNumberMultiply(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberDivide => {
                return Self::TypeNumberDivide(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberModulus => {
                return Self::TypeNumberModulus(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberBitwiseOr => {
                return Self::TypeNumberBitwiseOr(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberBitwiseXor => {
                return Self::TypeNumberBitwiseXor(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberBitwiseAnd => {
                return Self::TypeNumberBitwiseAnd(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberShiftLeft => {
                return Self::TypeNumberShiftLeft(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberShiftRight => {
                return Self::TypeNumberShiftRight(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberShiftRightLogical => {
                return Self::TypeNumberShiftRightLogical(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kNumberAtan2 => {
                return Self::TypeNumberAtan2(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberImul => {
                return Self::TypeNumberImul(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberMax => {
                return Self::TypeNumberMax(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberMin => {
                return Self::TypeNumberMin(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kNumberPow => {
                return Self::TypeNumberPow(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kBigIntAdd => {
                return Self::TypeBigIntAdd(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kBigIntSubtract => {
                return Self::TypeBigIntSubtract(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kBigIntMultiply => {
                return Self::TypeBigIntMultiply(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kBigIntDivide => {
                return Self::TypeBigIntDivide(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kBigIntModulus => {
                return Self::TypeBigIntModulus(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kBigIntBitwiseAnd => {
                return Self::TypeBigIntBitwiseAnd(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kBigIntBitwiseOr => {
                return Self::TypeBigIntBitwiseOr(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kBigIntBitwiseXor => {
                return Self::TypeBigIntBitwiseXor(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kBigIntShiftLeft => {
                return Self::TypeBigIntShiftLeft(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kBigIntShiftRight => {
                return Self::TypeBigIntShiftRight(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kSpeculativeNumberAdd => {
                return Self::TypeSpeculativeNumberAdd(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kSpeculativeNumberSubtract => {
                return Self::TypeSpeculativeNumberSubtract(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeNumberMultiply => {
                return Self::TypeSpeculativeNumberMultiply(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeNumberPow => {
                return Self::TypeSpeculativeNumberPow(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kSpeculativeNumberDivide => {
                return Self::TypeSpeculativeNumberDivide(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeNumberModulus => {
                return Self::TypeSpeculativeNumberModulus(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeNumberBitwiseAnd => {
                return Self::TypeSpeculativeNumberBitwiseAnd(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeNumberBitwiseOr => {
                return Self::TypeSpeculativeNumberBitwiseOr(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeNumberBitwiseXor => {
                return Self::TypeSpeculativeNumberBitwiseXor(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeNumberShiftLeft => {
                return Self::TypeSpeculativeNumberShiftLeft(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeNumberShiftRight => {
                return Self::TypeSpeculativeNumberShiftRight(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeNumberShiftRightLogical => {
                return Self::TypeSpeculativeNumberShiftRightLogical(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeAdditiveSafeIntegerAdd => {
                return Self::TypeSpeculativeAdditiveSafeIntegerAdd(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract => {
                return Self::TypeSpeculativeAdditiveSafeIntegerSubtract(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeSmallIntegerAdd => {
                return Self::TypeSpeculativeSmallIntegerAdd(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeSmallIntegerSubtract => {
                return Self::TypeSpeculativeSmallIntegerSubtract(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeBigIntAdd => {
                return Self::TypeSpeculativeBigIntAdd(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kSpeculativeBigIntSubtract => {
                return Self::TypeSpeculativeBigIntSubtract(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeBigIntMultiply => {
                return Self::TypeSpeculativeBigIntMultiply(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeBigIntDivide => {
                return Self::TypeSpeculativeBigIntDivide(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeBigIntModulus => {
                return Self::TypeSpeculativeBigIntModulus(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeBigIntBitwiseAnd => {
                return Self::TypeSpeculativeBigIntBitwiseAnd(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeBigIntBitwiseOr => {
                return Self::TypeSpeculativeBigIntBitwiseOr(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeBigIntBitwiseXor => {
                return Self::TypeSpeculativeBigIntBitwiseXor(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeBigIntShiftLeft => {
                return Self::TypeSpeculativeBigIntShiftLeft(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kSpeculativeBigIntShiftRight => {
                return Self::TypeSpeculativeBigIntShiftRight(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kInt32Add => {
                return Self::TypeInt32Add(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kInt32LessThanOrEqual => {
                return Self::TypeInt32LessThanOrEqual(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kInt64Add => {
                return Self::TypeInt64Add(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kInt32Sub => {
                return Self::TypeInt32Sub(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kInt64Sub => {
                return Self::TypeInt64Sub(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kLoad => return Self::TypeLoad(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1)),
            IrOpcode::kUint32Div => {
                return Self::TypeUint32Div(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kUint64Div => {
                return Self::TypeUint64Div(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kUint32LessThan => {
                return Self::TypeUint32LessThan(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kUint32LessThanOrEqual => {
                return Self::TypeUint32LessThanOrEqual(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kUint64LessThan => {
                return Self::TypeUint64LessThan(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kUint64LessThanOrEqual => {
                return Self::TypeUint64LessThanOrEqual(
                    this,
                    Self::Operand(this, node, 0),
                    Self::Operand(this, node, 1),
                );
            }
            IrOpcode::kWord32And => {
                return Self::TypeWord32And(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kWord32Equal => {
                return Self::TypeWord32Equal(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kWord32Or => {
                return Self::TypeWord32Or(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kWord32Shl => {
                return Self::TypeWord32Shl(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kWord32Shr => {
                return Self::TypeWord32Shr(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kWord64And => {
                return Self::TypeWord64And(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kWord64Shl => {
                return Self::TypeWord64Shl(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kWord64Shr => {
                return Self::TypeWord64Shr(this, Self::Operand(this, node, 0), Self::Operand(this, node, 1));
            }
            IrOpcode::kStart => return Self::TypeStart(this, node),
            IrOpcode::kIfException => return Self::TypeIfException(this, node),
            IrOpcode::kExternalConstant => return Self::TypeExternalConstant(this, node),
            IrOpcode::kNumberConstant => return Self::TypeNumberConstant(this, node),
            IrOpcode::kPointerConstant => return Self::TypePointerConstant(this, node),
            IrOpcode::kHeapConstant => return Self::TypeHeapConstant(this, node),
            IrOpcode::kTrustedHeapConstant => return Self::TypeTrustedHeapConstant(this, node),
            IrOpcode::kInt32Constant => return Self::TypeInt32Constant(this, node),
            IrOpcode::kInt64Constant => return Self::TypeInt64Constant(this, node),
            IrOpcode::kTaggedIndexConstant => return Self::TypeTaggedIndexConstant(this, node),
            IrOpcode::kFloat32Constant => return Self::TypeFloat32Constant(this, node),
            IrOpcode::kFloat64Constant => return Self::TypeFloat64Constant(this, node),
            IrOpcode::kCompressedHeapConstant => return Self::TypeCompressedHeapConstant(this, node),
            IrOpcode::kRelocatableInt32Constant => return Self::TypeRelocatableInt32Constant(this, node),
            IrOpcode::kRelocatableInt64Constant => return Self::TypeRelocatableInt64Constant(this, node),
            IrOpcode::kSelect => return Self::TypeSelect(this, node),
            IrOpcode::kPhi => return Self::TypePhi(this, node),
            IrOpcode::kEffectPhi => return Self::TypeEffectPhi(this, node),
            IrOpcode::kInductionVariablePhi => return Self::TypeInductionVariablePhi(this, node),
            IrOpcode::kCheckpoint => return Self::TypeCheckpoint(this, node),
            IrOpcode::kBeginRegion => return Self::TypeBeginRegion(this, node),
            IrOpcode::kFinishRegion => return Self::TypeFinishRegion(this, node),
            IrOpcode::kFrameState => return Self::TypeFrameState(this, node),
            IrOpcode::kStateValues => return Self::TypeStateValues(this, node),
            IrOpcode::kTypedStateValues => return Self::TypeTypedStateValues(this, node),
            IrOpcode::kArgumentsElementsState => return Self::TypeArgumentsElementsState(this, node),
            IrOpcode::kArgumentsLengthState => return Self::TypeArgumentsLengthState(this, node),
            IrOpcode::kObjectState => return Self::TypeObjectState(this, node),
            IrOpcode::kObjectId => return Self::TypeObjectId(this, node),
            IrOpcode::kTypedObjectState => return Self::TypeTypedObjectState(this, node),
            IrOpcode::kCall => return Self::TypeCall(this, node),
            IrOpcode::kParameter => return Self::TypeParameter(this, node),
            IrOpcode::kOsrValue => return Self::TypeOsrValue(this, node),
            IrOpcode::kLoopExit => return Self::TypeLoopExit(this, node),
            IrOpcode::kLoopExitValue => return Self::TypeLoopExitValue(this, node),
            IrOpcode::kLoopExitEffect => return Self::TypeLoopExitEffect(this, node),
            IrOpcode::kProjection => return Self::TypeProjection(this, node),
            IrOpcode::kRetain => return Self::TypeRetain(this, node),
            IrOpcode::kMapGuard => return Self::TypeMapGuard(this, node),
            IrOpcode::kTypeGuard => return Self::TypeTypeGuard(this, node),
            IrOpcode::kEnterMachineGraph => return Self::TypeEnterMachineGraph(this, node),
            IrOpcode::kExitMachineGraph => return Self::TypeExitMachineGraph(this, node),
            IrOpcode::kUnreachable => return Self::TypeUnreachable(this, node),
            IrOpcode::kDeadValue => return Self::TypeDeadValue(this, node),
            IrOpcode::kDead => return Self::TypeDead(this, node),
            IrOpcode::kPlug => return Self::TypePlug(this, node),
            IrOpcode::kSLVerifierHint => return Self::TypeSLVerifierHint(this, node),
            IrOpcode::kMajorGCForCompilerTesting => return Self::TypeMajorGCForCompilerTesting(this, node),
            IrOpcode::kLoadTrustedPointer => return Self::TypeLoadTrustedPointer(this, node),
            IrOpcode::kStaticAssert => return Self::TypeStaticAssert(this, node),
            IrOpcode::kNumberEqual => return Self::TypeNumberEqual(this, node),
            IrOpcode::kNumberLessThan => return Self::TypeNumberLessThan(this, node),
            IrOpcode::kNumberLessThanOrEqual => return Self::TypeNumberLessThanOrEqual(this, node),
            IrOpcode::kSpeculativeNumberEqual => return Self::TypeSpeculativeNumberEqual(this, node),
            IrOpcode::kSpeculativeNumberLessThan => return Self::TypeSpeculativeNumberLessThan(this, node),
            IrOpcode::kSpeculativeNumberLessThanOrEqual => {
                return Self::TypeSpeculativeNumberLessThanOrEqual(this, node);
            }
            IrOpcode::kReferenceEqual => return Self::TypeReferenceEqual(this, node),
            IrOpcode::kSameValue => return Self::TypeSameValue(this, node),
            IrOpcode::kSameValueNumbersOnly => return Self::TypeSameValueNumbersOnly(this, node),
            IrOpcode::kNumberSameValue => return Self::TypeNumberSameValue(this, node),
            IrOpcode::kStringEqual => return Self::TypeStringEqual(this, node),
            IrOpcode::kStringLessThan => return Self::TypeStringLessThan(this, node),
            IrOpcode::kStringLessThanOrEqual => return Self::TypeStringLessThanOrEqual(this, node),
            IrOpcode::kStringOrOddballStrictEqual => return Self::TypeStringOrOddballStrictEqual(this, node),
            IrOpcode::kBigIntEqual => return Self::TypeBigIntEqual(this, node),
            IrOpcode::kBigIntLessThan => return Self::TypeBigIntLessThan(this, node),
            IrOpcode::kBigIntLessThanOrEqual => return Self::TypeBigIntLessThanOrEqual(this, node),
            IrOpcode::kSpeculativeBigIntEqual => return Self::TypeSpeculativeBigIntEqual(this, node),
            IrOpcode::kSpeculativeBigIntLessThan => return Self::TypeSpeculativeBigIntLessThan(this, node),
            IrOpcode::kSpeculativeBigIntLessThanOrEqual => {
                return Self::TypeSpeculativeBigIntLessThanOrEqual(this, node);
            }
            IrOpcode::kAllocate => return Self::TypeAllocate(this, node),
            IrOpcode::kAllocateRaw => return Self::TypeAllocateRaw(this, node),
            IrOpcode::kArgumentsLength => return Self::TypeArgumentsLength(this, node),
            IrOpcode::kAssertType => return Self::TypeAssertType(this, node),
            IrOpcode::kBooleanNot => return Self::TypeBooleanNot(this, node),
            IrOpcode::kChangeFloat64HoleToTagged => return Self::TypeChangeFloat64HoleToTagged(this, node),
            IrOpcode::kChangeFloat64OrUndefinedOrHoleToTagged => {
                return Self::TypeChangeFloat64OrUndefinedOrHoleToTagged(this, node);
            }
            IrOpcode::kCheckBounds => return Self::TypeCheckBounds(this, node),
            IrOpcode::kCheckClosure => return Self::TypeCheckClosure(this, node),
            IrOpcode::kCheckEqualsInternalizedString => return Self::TypeCheckEqualsInternalizedString(this, node),
            IrOpcode::kCheckEqualsSymbol => return Self::TypeCheckEqualsSymbol(this, node),
            IrOpcode::kCheckFloat64Hole => return Self::TypeCheckFloat64Hole(this, node),
            IrOpcode::kCheckHeapObject => return Self::TypeCheckHeapObject(this, node),
            IrOpcode::kCheckIf => return Self::TypeCheckIf(this, node),
            IrOpcode::kCheckInternalizedString => return Self::TypeCheckInternalizedString(this, node),
            IrOpcode::kCheckMaps => return Self::TypeCheckMaps(this, node),
            IrOpcode::kCheckHomomorphic => return Self::TypeCheckHomomorphic(this, node),
            IrOpcode::kCheckNotTaggedHole => return Self::TypeCheckNotTaggedHole(this, node),
            IrOpcode::kCheckNumber => return Self::TypeCheckNumber(this, node),
            IrOpcode::kCheckNumberOrUndefined => return Self::TypeCheckNumberOrUndefined(this, node),
            IrOpcode::kCheckNumberFitsInt32 => return Self::TypeCheckNumberFitsInt32(this, node),
            IrOpcode::kCheckReceiver => return Self::TypeCheckReceiver(this, node),
            IrOpcode::kCheckReceiverOrNullOrUndefined => return Self::TypeCheckReceiverOrNullOrUndefined(this, node),
            IrOpcode::kCheckSmi => return Self::TypeCheckSmi(this, node),
            IrOpcode::kCheckString => return Self::TypeCheckString(this, node),
            IrOpcode::kCheckStringOrStringWrapper => return Self::TypeCheckStringOrStringWrapper(this, node),
            IrOpcode::kCheckStringOrOddball => return Self::TypeCheckStringOrOddball(this, node),
            IrOpcode::kCheckSymbol => return Self::TypeCheckSymbol(this, node),
            IrOpcode::kCheckTurboshaftTypeOf => return Self::TypeCheckTurboshaftTypeOf(this, node),
            IrOpcode::kCompareMaps => return Self::TypeCompareMaps(this, node),
            IrOpcode::kConvertReceiver => return Self::TypeConvertReceiver(this, node),
            IrOpcode::kConvertTaggedHoleToUndefined => return Self::TypeConvertTaggedHoleToUndefined(this, node),
            IrOpcode::kDateNow => return Self::TypeDateNow(this, node),
            IrOpcode::kDoubleArrayMax => return Self::TypeDoubleArrayMax(this, node),
            IrOpcode::kDoubleArrayMin => return Self::TypeDoubleArrayMin(this, node),
            IrOpcode::kEnsureWritableFastElements => return Self::TypeEnsureWritableFastElements(this, node),
            IrOpcode::kFastApiCall => return Self::TypeFastApiCall(this, node),
            IrOpcode::kFindOrderedHashMapEntry => return Self::TypeFindOrderedHashMapEntry(this, node),
            IrOpcode::kFindOrderedHashMapEntryForInt32Key => {
                return Self::TypeFindOrderedHashMapEntryForInt32Key(this, node);
            }
            IrOpcode::kFindOrderedHashSetEntry => return Self::TypeFindOrderedHashSetEntry(this, node),
            IrOpcode::kWeakCollectionGet => return Self::TypeWeakCollectionGet(this, node),
            IrOpcode::kInitializeImmutableInObject => return Self::TypeInitializeImmutableInObject(this, node),
            IrOpcode::kLoadDataViewElement => return Self::TypeLoadDataViewElement(this, node),
            IrOpcode::kLoadDictionaryField => return Self::TypeLoadDictionaryField(this, node),
            IrOpcode::kLoadElement => return Self::TypeLoadElement(this, node),
            IrOpcode::kLoadField => return Self::TypeLoadField(this, node),
            IrOpcode::kLoadFieldByIndex => return Self::TypeLoadFieldByIndex(this, node),
            IrOpcode::kLoadFromObject => return Self::TypeLoadFromObject(this, node),
            IrOpcode::kLoadImmutableFromObject => return Self::TypeLoadImmutableFromObject(this, node),
            IrOpcode::kLoadMessage => return Self::TypeLoadMessage(this, node),
            IrOpcode::kLoadStackArgument => return Self::TypeLoadStackArgument(this, node),
            IrOpcode::kLoadTypedElement => return Self::TypeLoadTypedElement(this, node),
            IrOpcode::kMaybeGrowFastElements => return Self::TypeMaybeGrowFastElements(this, node),
            IrOpcode::kNewArgumentsElements => return Self::TypeNewArgumentsElements(this, node),
            IrOpcode::kNewConsString => return Self::TypeNewConsString(this, node),
            IrOpcode::kNewDoubleElements => return Self::TypeNewDoubleElements(this, node),
            IrOpcode::kNewSmiOrObjectElements => return Self::TypeNewSmiOrObjectElements(this, node),
            IrOpcode::kNumberIsFinite => return Self::TypeNumberIsFinite(this, node),
            IrOpcode::kNumberIsFloat64Hole => return Self::TypeNumberIsFloat64Hole(this, node),
            IrOpcode::kNumberIsInteger => return Self::TypeNumberIsInteger(this, node),
            IrOpcode::kNumberIsMinusZero => return Self::TypeNumberIsMinusZero(this, node),
            IrOpcode::kNumberIsNaN => return Self::TypeNumberIsNaN(this, node),
            IrOpcode::kNumberIsSafeInteger => return Self::TypeNumberIsSafeInteger(this, node),
            IrOpcode::kObjectIsArrayBufferView => return Self::TypeObjectIsArrayBufferView(this, node),
            IrOpcode::kObjectIsBigInt => return Self::TypeObjectIsBigInt(this, node),
            IrOpcode::kObjectIsCallable => return Self::TypeObjectIsCallable(this, node),
            IrOpcode::kObjectIsConstructor => return Self::TypeObjectIsConstructor(this, node),
            IrOpcode::kObjectIsDetectableCallable => return Self::TypeObjectIsDetectableCallable(this, node),
            IrOpcode::kObjectIsFiniteNumber => return Self::TypeObjectIsFiniteNumber(this, node),
            IrOpcode::kObjectIsInteger => return Self::TypeObjectIsInteger(this, node),
            IrOpcode::kObjectIsMinusZero => return Self::TypeObjectIsMinusZero(this, node),
            IrOpcode::kObjectIsNaN => return Self::TypeObjectIsNaN(this, node),
            IrOpcode::kObjectIsNonCallable => return Self::TypeObjectIsNonCallable(this, node),
            IrOpcode::kObjectIsNumber => return Self::TypeObjectIsNumber(this, node),
            IrOpcode::kObjectIsReceiver => return Self::TypeObjectIsReceiver(this, node),
            IrOpcode::kObjectIsSafeInteger => return Self::TypeObjectIsSafeInteger(this, node),
            IrOpcode::kObjectIsSmi => return Self::TypeObjectIsSmi(this, node),
            IrOpcode::kObjectIsString => return Self::TypeObjectIsString(this, node),
            IrOpcode::kObjectIsSymbol => return Self::TypeObjectIsSymbol(this, node),
            IrOpcode::kObjectIsUndetectable => return Self::TypeObjectIsUndetectable(this, node),
            IrOpcode::kPlainPrimitiveToFloat64 => return Self::TypePlainPrimitiveToFloat64(this, node),
            IrOpcode::kPlainPrimitiveToNumber => return Self::TypePlainPrimitiveToNumber(this, node),
            IrOpcode::kPlainPrimitiveToWord32 => return Self::TypePlainPrimitiveToWord32(this, node),
            IrOpcode::kRestLength => return Self::TypeRestLength(this, node),
            IrOpcode::kRuntimeAbort => return Self::TypeRuntimeAbort(this, node),
            IrOpcode::kStoreDataViewElement => return Self::TypeStoreDataViewElement(this, node),
            IrOpcode::kStoreElement => return Self::TypeStoreElement(this, node),
            IrOpcode::kStoreField => return Self::TypeStoreField(this, node),
            IrOpcode::kStoreMessage => return Self::TypeStoreMessage(this, node),
            IrOpcode::kStoreSignedSmallElement => return Self::TypeStoreSignedSmallElement(this, node),
            IrOpcode::kStoreToObject => return Self::TypeStoreToObject(this, node),
            IrOpcode::kStoreTypedElement => return Self::TypeStoreTypedElement(this, node),
            IrOpcode::kStringCharCodeAt => return Self::TypeStringCharCodeAt(this, node),
            IrOpcode::kStringCodePointAt => return Self::TypeStringCodePointAt(this, node),
            IrOpcode::kStringConcat => return Self::TypeStringConcat(this, node),
            IrOpcode::kStringFromCodePointAt => return Self::TypeStringFromCodePointAt(this, node),
            IrOpcode::kStringFromSingleCharCode => return Self::TypeStringFromSingleCharCode(this, node),
            IrOpcode::kStringFromSingleCodePoint => return Self::TypeStringFromSingleCodePoint(this, node),
            IrOpcode::kStringIndexOf => return Self::TypeStringIndexOf(this, node),
            IrOpcode::kStringLength => return Self::TypeStringLength(this, node),
            IrOpcode::kStringWrapperLength => return Self::TypeStringWrapperLength(this, node),
            IrOpcode::kStringSubstring => return Self::TypeStringSubstring(this, node),
            IrOpcode::kStringLocaleCompareIntl => return Self::TypeStringLocaleCompareIntl(this, node),
            IrOpcode::kStringToLowerCaseIntl => return Self::TypeStringToLowerCaseIntl(this, node),
            IrOpcode::kStringToNumber => return Self::TypeStringToNumber(this, node),
            IrOpcode::kStringToUpperCaseIntl => return Self::TypeStringToUpperCaseIntl(this, node),
            IrOpcode::kToBoolean => return Self::TypeToBoolean(this, node),
            IrOpcode::kTransitionAndStoreElement => return Self::TypeTransitionAndStoreElement(this, node),
            IrOpcode::kTransitionAndStoreNonNumberElement => {
                return Self::TypeTransitionAndStoreNonNumberElement(this, node);
            }
            IrOpcode::kTransitionAndStoreNumberElement => return Self::TypeTransitionAndStoreNumberElement(this, node),
            IrOpcode::kTransitionElementsKind => return Self::TypeTransitionElementsKind(this, node),
            IrOpcode::kTransitionElementsKindOrCheckMap => {
                return Self::TypeTransitionElementsKindOrCheckMap(this, node);
            }
            IrOpcode::kTypedArrayLength => return Self::TypeTypedArrayLength(this, node),
            IrOpcode::kTypeOf => return Self::TypeTypeOf(this, node),
            IrOpcode::kUnsigned32Divide => return Self::TypeUnsigned32Divide(this, node),
            IrOpcode::kVerifyType => return Self::TypeVerifyType(this, node),
            IrOpcode::kGetContinuationPreservedEmbedderData => {
                return Self::TypeGetContinuationPreservedEmbedderData(this, node);
            }
            IrOpcode::kSetContinuationPreservedEmbedderData => {
                return Self::TypeSetContinuationPreservedEmbedderData(this, node);
            }
            IrOpcode::kJSCloneObject => return Self::TypeJSCloneObject(this, node),
            IrOpcode::kJSCreate => return Self::TypeJSCreate(this, node),
            IrOpcode::kJSCreateArguments => return Self::TypeJSCreateArguments(this, node),
            IrOpcode::kJSCreateArray => return Self::TypeJSCreateArray(this, node),
            IrOpcode::kJSCreateArrayFromIterable => return Self::TypeJSCreateArrayFromIterable(this, node),
            IrOpcode::kJSCreateArrayIterator => return Self::TypeJSCreateArrayIterator(this, node),
            IrOpcode::kJSCreateAsyncFunctionObject => return Self::TypeJSCreateAsyncFunctionObject(this, node),
            IrOpcode::kJSCreateBoundFunction => return Self::TypeJSCreateBoundFunction(this, node),
            IrOpcode::kJSCreateClosure => return Self::TypeJSCreateClosure(this, node),
            IrOpcode::kJSCreateCollectionIterator => return Self::TypeJSCreateCollectionIterator(this, node),
            IrOpcode::kJSCreateEmptyLiteralArray => return Self::TypeJSCreateEmptyLiteralArray(this, node),
            IrOpcode::kJSCreateEmptyLiteralObject => return Self::TypeJSCreateEmptyLiteralObject(this, node),
            IrOpcode::kJSCreateGeneratorObject => return Self::TypeJSCreateGeneratorObject(this, node),
            IrOpcode::kJSCreateIterResultObject => return Self::TypeJSCreateIterResultObject(this, node),
            IrOpcode::kJSCreateKeyValueArray => return Self::TypeJSCreateKeyValueArray(this, node),
            IrOpcode::kJSCreateLiteralArray => return Self::TypeJSCreateLiteralArray(this, node),
            IrOpcode::kJSCreateLiteralObject => return Self::TypeJSCreateLiteralObject(this, node),
            IrOpcode::kJSCreateLiteralRegExp => return Self::TypeJSCreateLiteralRegExp(this, node),
            IrOpcode::kJSCreateObject => return Self::TypeJSCreateObject(this, node),
            IrOpcode::kJSCreateStringWrapper => return Self::TypeJSCreateStringWrapper(this, node),
            IrOpcode::kJSCreatePromise => return Self::TypeJSCreatePromise(this, node),
            IrOpcode::kJSCreateStringIterator => return Self::TypeJSCreateStringIterator(this, node),
            IrOpcode::kJSCreateTypedArray => return Self::TypeJSCreateTypedArray(this, node),
            IrOpcode::kJSGetTemplateObject => return Self::TypeJSGetTemplateObject(this, node),
            IrOpcode::kJSLoadProperty => return Self::TypeJSLoadProperty(this, node),
            IrOpcode::kJSLoadNamed => return Self::TypeJSLoadNamed(this, node),
            IrOpcode::kJSLoadNamedFromSuper => return Self::TypeJSLoadNamedFromSuper(this, node),
            IrOpcode::kJSLoadGlobal => return Self::TypeJSLoadGlobal(this, node),
            IrOpcode::kJSSetKeyedProperty => return Self::TypeJSSetKeyedProperty(this, node),
            IrOpcode::kJSDefineKeyedOwnProperty => return Self::TypeJSDefineKeyedOwnProperty(this, node),
            IrOpcode::kJSSetNamedProperty => return Self::TypeJSSetNamedProperty(this, node),
            IrOpcode::kJSSetPrototypeProperties => return Self::TypeJSSetPrototypeProperties(this, node),
            IrOpcode::kJSDefineNamedOwnProperty => return Self::TypeJSDefineNamedOwnProperty(this, node),
            IrOpcode::kJSStoreGlobal => return Self::TypeJSStoreGlobal(this, node),
            IrOpcode::kJSDefineKeyedOwnPropertyInLiteral => {
                return Self::TypeJSDefineKeyedOwnPropertyInLiteral(this, node);
            }
            IrOpcode::kJSStoreInArrayLiteral => return Self::TypeJSStoreInArrayLiteral(this, node),
            IrOpcode::kJSDeleteProperty => return Self::TypeJSDeleteProperty(this, node),
            IrOpcode::kJSHasProperty => return Self::TypeJSHasProperty(this, node),
            IrOpcode::kJSGetSuperConstructor => return Self::TypeJSGetSuperConstructor(this, node),
            IrOpcode::kJSFindNonDefaultConstructorOrConstruct => {
                return Self::TypeJSFindNonDefaultConstructorOrConstruct(this, node);
            }
            IrOpcode::kJSHasContextExtension => return Self::TypeJSHasContextExtension(this, node),
            IrOpcode::kJSLoadContextNoCell => return Self::TypeJSLoadContextNoCell(this, node),
            IrOpcode::kJSLoadContext => return Self::TypeJSLoadContext(this, node),
            IrOpcode::kJSStoreContextNoCell => return Self::TypeJSStoreContextNoCell(this, node),
            IrOpcode::kJSStoreContext => return Self::TypeJSStoreContext(this, node),
            IrOpcode::kJSCreateFunctionContext => return Self::TypeJSCreateFunctionContext(this, node),
            IrOpcode::kJSCreateCatchContext => return Self::TypeJSCreateCatchContext(this, node),
            IrOpcode::kJSCreateWithContext => return Self::TypeJSCreateWithContext(this, node),
            IrOpcode::kJSCreateBlockContext => return Self::TypeJSCreateBlockContext(this, node),
            IrOpcode::kJSCall => return Self::TypeJSCall(this, node),
            IrOpcode::kJSCallForwardVarargs => return Self::TypeJSCallForwardVarargs(this, node),
            IrOpcode::kJSCallWithArrayLike => return Self::TypeJSCallWithArrayLike(this, node),
            IrOpcode::kJSCallWithSpread => return Self::TypeJSCallWithSpread(this, node),
            IrOpcode::kJSWasmCall => return Self::TypeJSWasmCall(this, node),
            IrOpcode::kJSConstructForwardVarargs => return Self::TypeJSConstructForwardVarargs(this, node),
            IrOpcode::kJSConstructForwardAllArgs => return Self::TypeJSConstructForwardAllArgs(this, node),
            IrOpcode::kJSConstruct => return Self::TypeJSConstruct(this, node),
            IrOpcode::kJSConstructWithArrayLike => return Self::TypeJSConstructWithArrayLike(this, node),
            IrOpcode::kJSConstructWithSpread => return Self::TypeJSConstructWithSpread(this, node),
            IrOpcode::kJSAsyncFunctionAwait => return Self::TypeJSAsyncFunctionAwait(this, node),
            IrOpcode::kJSAsyncFunctionEnter => return Self::TypeJSAsyncFunctionEnter(this, node),
            IrOpcode::kJSAsyncFunctionReject => return Self::TypeJSAsyncFunctionReject(this, node),
            IrOpcode::kJSAsyncFunctionResolve => return Self::TypeJSAsyncFunctionResolve(this, node),
            IrOpcode::kJSCallRuntime => return Self::TypeJSCallRuntime(this, node),
            IrOpcode::kJSDetachContextCell => return Self::TypeJSDetachContextCell(this, node),
            IrOpcode::kJSForInEnumerate => return Self::TypeJSForInEnumerate(this, node),
            IrOpcode::kJSForInNext => return Self::TypeJSForInNext(this, node),
            IrOpcode::kJSForInPrepare => return Self::TypeJSForInPrepare(this, node),
            IrOpcode::kJSGetIterator => return Self::TypeJSGetIterator(this, node),
            IrOpcode::kJSForOfNext => return Self::TypeJSForOfNext(this, node),
            IrOpcode::kJSLoadMessage => return Self::TypeJSLoadMessage(this, node),
            IrOpcode::kJSStoreMessage => return Self::TypeJSStoreMessage(this, node),
            IrOpcode::kJSLoadModule => return Self::TypeJSLoadModule(this, node),
            IrOpcode::kJSStoreModule => return Self::TypeJSStoreModule(this, node),
            IrOpcode::kJSGetImportMeta => return Self::TypeJSGetImportMeta(this, node),
            IrOpcode::kJSGeneratorStore => return Self::TypeJSGeneratorStore(this, node),
            IrOpcode::kJSGeneratorRestoreContinuation => return Self::TypeJSGeneratorRestoreContinuation(this, node),
            IrOpcode::kJSGeneratorRestoreContextNoCell => return Self::TypeJSGeneratorRestoreContextNoCell(this, node),
            IrOpcode::kJSGeneratorRestoreRegister => return Self::TypeJSGeneratorRestoreRegister(this, node),
            IrOpcode::kJSGeneratorRestoreInputOrDebugPos => {
                return Self::TypeJSGeneratorRestoreInputOrDebugPos(this, node);
            }
            IrOpcode::kJSFulfillPromise => return Self::TypeJSFulfillPromise(this, node),
            IrOpcode::kJSPerformPromiseThen => return Self::TypeJSPerformPromiseThen(this, node),
            IrOpcode::kJSPromiseResolve => return Self::TypeJSPromiseResolve(this, node),
            IrOpcode::kJSRejectPromise => return Self::TypeJSRejectPromise(this, node),
            IrOpcode::kJSResolvePromise => return Self::TypeJSResolvePromise(this, node),
            IrOpcode::kJSStackCheck => return Self::TypeJSStackCheck(this, node),
            IrOpcode::kJSObjectIsArray => return Self::TypeJSObjectIsArray(this, node),
            IrOpcode::kJSRegExpTest => return Self::TypeJSRegExpTest(this, node),
            IrOpcode::kJSDebugger => return Self::TypeJSDebugger(this, node),
            IrOpcode::kLoop
            | IrOpcode::kBranch
            | IrOpcode::kIfTrue
            | IrOpcode::kIfFalse
            | IrOpcode::kIfSuccess
            | IrOpcode::kSwitch
            | IrOpcode::kIfValue
            | IrOpcode::kIfDefault
            | IrOpcode::kMerge
            | IrOpcode::kDeoptimize
            | IrOpcode::kDeoptimizeIf
            | IrOpcode::kDeoptimizeUnless
            | IrOpcode::kTrapIf
            | IrOpcode::kTrapUnless
            | IrOpcode::kAssert
            | IrOpcode::kReturn
            | IrOpcode::kTailCall
            | IrOpcode::kTerminate
            | IrOpcode::kThrow
            | IrOpcode::kEnd
            | IrOpcode::kChangeTaggedSignedToInt32
            | IrOpcode::kChangeTaggedSignedToInt64
            | IrOpcode::kChangeTaggedToInt32
            | IrOpcode::kChangeTaggedToInt64
            | IrOpcode::kChangeTaggedToUint32
            | IrOpcode::kChangeTaggedToFloat64
            | IrOpcode::kChangeTaggedToTaggedSigned
            | IrOpcode::kChangeTaggedToTaggedPointer
            | IrOpcode::kChangeSmiOrHoleToFloat64
            | IrOpcode::kChangeNumberOrHoleToFloat64
            | IrOpcode::kChangeInt31ToTaggedSigned
            | IrOpcode::kChangeInt32ToTagged
            | IrOpcode::kChangeInt64ToTagged
            | IrOpcode::kChangeUint32ToTagged
            | IrOpcode::kChangeUint64ToTagged
            | IrOpcode::kChangeFloat64ToTagged
            | IrOpcode::kChangeFloat64ToTaggedPointer
            | IrOpcode::kChangeFloat64OrUndefinedToTagged
            | IrOpcode::kChangeTaggedToBit
            | IrOpcode::kChangeBitToTagged
            | IrOpcode::kChangeInt64ToBigInt
            | IrOpcode::kChangeUint64ToBigInt
            | IrOpcode::kTruncateBigIntToWord64
            | IrOpcode::kTruncateNumberOrOddballToWord32
            | IrOpcode::kTruncateSmiOrHoleToWord32
            | IrOpcode::kTruncateNumberOrOddballOrHoleToWord32
            | IrOpcode::kTruncateTaggedToFloat64
            | IrOpcode::kTruncateTaggedToFloat64PreserveUndefined
            | IrOpcode::kTruncateTaggedToBit
            | IrOpcode::kTruncateTaggedPointerToBit
            | IrOpcode::kCheckedInt32Add
            | IrOpcode::kCheckedInt32Sub
            | IrOpcode::kCheckedInt32Div
            | IrOpcode::kCheckedInt32Mod
            | IrOpcode::kCheckedUint32Div
            | IrOpcode::kCheckedUint32Mod
            | IrOpcode::kCheckedInt32Mul
            | IrOpcode::kCheckedInt64Add
            | IrOpcode::kCheckedAdditiveSafeIntegerAdd
            | IrOpcode::kCheckedAdditiveSafeIntegerSub
            | IrOpcode::kCheckedInt64Sub
            | IrOpcode::kCheckedInt64Mul
            | IrOpcode::kCheckedInt64Div
            | IrOpcode::kCheckedInt64Mod
            | IrOpcode::kCheckedInt32ToTaggedSigned
            | IrOpcode::kCheckedInt64ToInt32
            | IrOpcode::kCheckedInt64ToAdditiveSafeInteger
            | IrOpcode::kCheckedInt64ToTaggedSigned
            | IrOpcode::kCheckedUint32Bounds
            | IrOpcode::kCheckedUint32ToInt32
            | IrOpcode::kCheckedUint32ToTaggedSigned
            | IrOpcode::kCheckedUint64Bounds
            | IrOpcode::kCheckedUint64ToInt32
            | IrOpcode::kCheckedUint64ToInt64
            | IrOpcode::kCheckedUint64ToTaggedSigned
            | IrOpcode::kCheckedFloat64ToInt32
            | IrOpcode::kCheckedFloat64ToInt64
            | IrOpcode::kCheckedInt32ToUint64
            | IrOpcode::kCheckedInt64ToUint64
            | IrOpcode::kCheckedFloat64ToUint64
            | IrOpcode::kCheckedFloat64ToAdditiveSafeInteger
            | IrOpcode::kCheckedTaggedSignedToInt32
            | IrOpcode::kCheckedTaggedToInt32
            | IrOpcode::kCheckedTaggedToArrayIndex
            | IrOpcode::kCheckedTruncateTaggedToWord32
            | IrOpcode::kCheckedTaggedToFloat64
            | IrOpcode::kCheckedTaggedToAdditiveSafeInteger
            | IrOpcode::kCheckedTaggedToInt64
            | IrOpcode::kCheckedTaggedToUint64
            | IrOpcode::kCheckedTaggedToTaggedSigned
            | IrOpcode::kCheckedTaggedToTaggedPointer
            | IrOpcode::kAssertNotNull
            | IrOpcode::kIsNull
            | IrOpcode::kIsNotNull
            | IrOpcode::kNull
            | IrOpcode::kRttCanon
            | IrOpcode::kWasmTypeCast
            | IrOpcode::kWasmTypeCastAbstract
            | IrOpcode::kWasmTypeCheck
            | IrOpcode::kWasmTypeCheckAbstract
            | IrOpcode::kWasmAnyConvertExtern
            | IrOpcode::kWasmExternConvertAny
            | IrOpcode::kWasmStructGet
            | IrOpcode::kWasmStructSet
            | IrOpcode::kWasmArrayGet
            | IrOpcode::kWasmArraySet
            | IrOpcode::kWasmArrayLength
            | IrOpcode::kWasmArrayInitializeLength
            | IrOpcode::kStringAsWtf16
            | IrOpcode::kStringPrepareForGetCodeunit
            | IrOpcode::kF64x2Splat
            | IrOpcode::kF64x2ExtractLane
            | IrOpcode::kF64x2ReplaceLane
            | IrOpcode::kF64x2MoveLane
            | IrOpcode::kF64x2Abs
            | IrOpcode::kF64x2Neg
            | IrOpcode::kF64x2Sqrt
            | IrOpcode::kF64x2Add
            | IrOpcode::kF64x2Sub
            | IrOpcode::kF64x2Mul
            | IrOpcode::kF64x2Div
            | IrOpcode::kF64x2Min
            | IrOpcode::kF64x2Max
            | IrOpcode::kF64x2Eq
            | IrOpcode::kF64x2Ne
            | IrOpcode::kF64x2Lt
            | IrOpcode::kF64x2Le
            | IrOpcode::kF64x2Qfma
            | IrOpcode::kF64x2Qfms
            | IrOpcode::kF64x2Pmin
            | IrOpcode::kF64x2Pmax
            | IrOpcode::kF64x2Ceil
            | IrOpcode::kF64x2Floor
            | IrOpcode::kF64x2Trunc
            | IrOpcode::kF64x2NearestInt
            | IrOpcode::kF64x2ConvertLowI32x4S
            | IrOpcode::kF64x2ConvertLowI32x4U
            | IrOpcode::kF64x2PromoteLowF32x4
            | IrOpcode::kF32x4Splat
            | IrOpcode::kF32x4ExtractLane
            | IrOpcode::kF32x4ReplaceLane
            | IrOpcode::kF32x4MoveLane
            | IrOpcode::kF32x4SConvertI32x4
            | IrOpcode::kF32x4UConvertI32x4
            | IrOpcode::kF32x4Abs
            | IrOpcode::kF32x4Neg
            | IrOpcode::kF32x4Sqrt
            | IrOpcode::kF32x4Add
            | IrOpcode::kF32x4Sub
            | IrOpcode::kF32x4Mul
            | IrOpcode::kF32x4Div
            | IrOpcode::kF32x4Min
            | IrOpcode::kF32x4Max
            | IrOpcode::kF32x4Eq
            | IrOpcode::kF32x4Ne
            | IrOpcode::kF32x4Lt
            | IrOpcode::kF32x4Le
            | IrOpcode::kF32x4Gt
            | IrOpcode::kF32x4Ge
            | IrOpcode::kF32x4Qfma
            | IrOpcode::kF32x4Qfms
            | IrOpcode::kF32x4Pmin
            | IrOpcode::kF32x4Pmax
            | IrOpcode::kF32x4Ceil
            | IrOpcode::kF32x4Floor
            | IrOpcode::kF32x4Trunc
            | IrOpcode::kF32x4NearestInt
            | IrOpcode::kF32x4DemoteF64x2Zero
            | IrOpcode::kF16x8Splat
            | IrOpcode::kF16x8ExtractLane
            | IrOpcode::kF16x8ReplaceLane
            | IrOpcode::kF16x8MoveLane
            | IrOpcode::kF16x8Abs
            | IrOpcode::kF16x8Neg
            | IrOpcode::kF16x8Sqrt
            | IrOpcode::kF16x8Ceil
            | IrOpcode::kF16x8Floor
            | IrOpcode::kF16x8Trunc
            | IrOpcode::kF16x8NearestInt
            | IrOpcode::kF16x8Add
            | IrOpcode::kF16x8Sub
            | IrOpcode::kF16x8Mul
            | IrOpcode::kF16x8Div
            | IrOpcode::kF16x8Min
            | IrOpcode::kF16x8Max
            | IrOpcode::kF16x8Pmin
            | IrOpcode::kF16x8Pmax
            | IrOpcode::kF16x8Eq
            | IrOpcode::kF16x8Ne
            | IrOpcode::kF16x8Lt
            | IrOpcode::kF16x8Le
            | IrOpcode::kF16x8Gt
            | IrOpcode::kF16x8Ge
            | IrOpcode::kI16x8SConvertF16x8
            | IrOpcode::kI16x8UConvertF16x8
            | IrOpcode::kF16x8SConvertI16x8
            | IrOpcode::kF16x8UConvertI16x8
            | IrOpcode::kF16x8DemoteF32x4Zero
            | IrOpcode::kF16x8DemoteF64x2Zero
            | IrOpcode::kF32x4PromoteLowF16x8
            | IrOpcode::kF16x8Qfma
            | IrOpcode::kF16x8Qfms
            | IrOpcode::kI64x2Splat
            | IrOpcode::kI64x2SplatI32Pair
            | IrOpcode::kI64x2ExtractLane
            | IrOpcode::kI64x2ReplaceLane
            | IrOpcode::kI64x2MoveLane
            | IrOpcode::kI64x2ReplaceLaneI32Pair
            | IrOpcode::kI64x2Abs
            | IrOpcode::kI64x2Neg
            | IrOpcode::kI64x2SConvertI32x4Low
            | IrOpcode::kI64x2SConvertI32x4High
            | IrOpcode::kI64x2UConvertI32x4Low
            | IrOpcode::kI64x2UConvertI32x4High
            | IrOpcode::kI64x2BitMask
            | IrOpcode::kI64x2Shl
            | IrOpcode::kI64x2ShrS
            | IrOpcode::kI64x2Add
            | IrOpcode::kI64x2Sub
            | IrOpcode::kI64x2Mul
            | IrOpcode::kI64x2Eq
            | IrOpcode::kI64x2Ne
            | IrOpcode::kI64x2GtS
            | IrOpcode::kI64x2GeS
            | IrOpcode::kI64x2ShrU
            | IrOpcode::kI64x2ExtMulLowI32x4S
            | IrOpcode::kI64x2ExtMulHighI32x4S
            | IrOpcode::kI64x2ExtMulLowI32x4U
            | IrOpcode::kI64x2ExtMulHighI32x4U
            | IrOpcode::kI32x4Splat
            | IrOpcode::kI32x4ExtractLane
            | IrOpcode::kI32x4ReplaceLane
            | IrOpcode::kI32x4MoveLane
            | IrOpcode::kI32x4SConvertF32x4
            | IrOpcode::kI32x4SConvertI16x8Low
            | IrOpcode::kI32x4SConvertI16x8High
            | IrOpcode::kI32x4Neg
            | IrOpcode::kI32x4Shl
            | IrOpcode::kI32x4ShrS
            | IrOpcode::kI32x4Add
            | IrOpcode::kI32x4Sub
            | IrOpcode::kI32x4Mul
            | IrOpcode::kI32x4MinS
            | IrOpcode::kI32x4MaxS
            | IrOpcode::kI32x4Eq
            | IrOpcode::kI32x4Ne
            | IrOpcode::kI32x4LtS
            | IrOpcode::kI32x4LeS
            | IrOpcode::kI32x4GtS
            | IrOpcode::kI32x4GeS
            | IrOpcode::kI32x4UConvertF32x4
            | IrOpcode::kI32x4UConvertI16x8Low
            | IrOpcode::kI32x4UConvertI16x8High
            | IrOpcode::kI32x4ShrU
            | IrOpcode::kI32x4MinU
            | IrOpcode::kI32x4MaxU
            | IrOpcode::kI32x4LtU
            | IrOpcode::kI32x4LeU
            | IrOpcode::kI32x4GtU
            | IrOpcode::kI32x4GeU
            | IrOpcode::kI32x4Abs
            | IrOpcode::kI32x4BitMask
            | IrOpcode::kI32x4DotI16x8S
            | IrOpcode::kI32x4DotI8x16S
            | IrOpcode::kI32x4AddPairwise
            | IrOpcode::kI32x4ExtMulLowI16x8S
            | IrOpcode::kI32x4ExtMulHighI16x8S
            | IrOpcode::kI32x4ExtMulLowI16x8U
            | IrOpcode::kI32x4ExtMulHighI16x8U
            | IrOpcode::kI32x4ExtAddPairwiseI16x8S
            | IrOpcode::kI32x4ExtAddPairwiseI16x8U
            | IrOpcode::kI32x4TruncSatF64x2SZero
            | IrOpcode::kI32x4TruncSatF64x2UZero
            | IrOpcode::kI16x8Splat
            | IrOpcode::kI16x8ExtractLaneU
            | IrOpcode::kI16x8ExtractLaneS
            | IrOpcode::kI16x8ReplaceLane
            | IrOpcode::kI16x8MoveLane
            | IrOpcode::kI16x8SConvertI8x16Low
            | IrOpcode::kI16x8SConvertI8x16High
            | IrOpcode::kI16x8Neg
            | IrOpcode::kI16x8Shl
            | IrOpcode::kI16x8ShrS
            | IrOpcode::kI16x8SConvertI32x4
            | IrOpcode::kI16x8Add
            | IrOpcode::kI16x8AddSatS
            | IrOpcode::kI16x8Sub
            | IrOpcode::kI16x8SubSatS
            | IrOpcode::kI16x8Mul
            | IrOpcode::kI16x8MinS
            | IrOpcode::kI16x8MaxS
            | IrOpcode::kI16x8Eq
            | IrOpcode::kI16x8Ne
            | IrOpcode::kI16x8LtS
            | IrOpcode::kI16x8LeS
            | IrOpcode::kI16x8GtS
            | IrOpcode::kI16x8GeS
            | IrOpcode::kI16x8UConvertI8x16Low
            | IrOpcode::kI16x8UConvertI8x16High
            | IrOpcode::kI16x8ShrU
            | IrOpcode::kI16x8UConvertI32x4
            | IrOpcode::kI16x8AddSatU
            | IrOpcode::kI16x8SubSatU
            | IrOpcode::kI16x8MinU
            | IrOpcode::kI16x8MaxU
            | IrOpcode::kI16x8LtU
            | IrOpcode::kI16x8LeU
            | IrOpcode::kI16x8GtU
            | IrOpcode::kI16x8GeU
            | IrOpcode::kI16x8RoundingAverageU
            | IrOpcode::kI16x8Q15MulRSatS
            | IrOpcode::kI16x8Abs
            | IrOpcode::kI16x8BitMask
            | IrOpcode::kI16x8ExtMulLowI8x16S
            | IrOpcode::kI16x8ExtMulHighI8x16S
            | IrOpcode::kI16x8ExtMulLowI8x16U
            | IrOpcode::kI16x8ExtMulHighI8x16U
            | IrOpcode::kI16x8ExtAddPairwiseI8x16S
            | IrOpcode::kI16x8ExtAddPairwiseI8x16U
            | IrOpcode::kI8x16Splat
            | IrOpcode::kI8x16ExtractLaneU
            | IrOpcode::kI8x16ExtractLaneS
            | IrOpcode::kI8x16ReplaceLane
            | IrOpcode::kI8x16MoveLane
            | IrOpcode::kI8x16SConvertI16x8
            | IrOpcode::kI8x16Neg
            | IrOpcode::kI8x16Shl
            | IrOpcode::kI8x16ShrS
            | IrOpcode::kI8x16Add
            | IrOpcode::kI8x16AddSatS
            | IrOpcode::kI8x16Sub
            | IrOpcode::kI8x16SubSatS
            | IrOpcode::kI8x16MinS
            | IrOpcode::kI8x16MaxS
            | IrOpcode::kI8x16Eq
            | IrOpcode::kI8x16Ne
            | IrOpcode::kI8x16LtS
            | IrOpcode::kI8x16LeS
            | IrOpcode::kI8x16GtS
            | IrOpcode::kI8x16GeS
            | IrOpcode::kI8x16UConvertI16x8
            | IrOpcode::kI8x16AddSatU
            | IrOpcode::kI8x16SubSatU
            | IrOpcode::kI8x16ShrU
            | IrOpcode::kI8x16MinU
            | IrOpcode::kI8x16MaxU
            | IrOpcode::kI8x16LtU
            | IrOpcode::kI8x16LeU
            | IrOpcode::kI8x16GtU
            | IrOpcode::kI8x16GeU
            | IrOpcode::kI8x16RoundingAverageU
            | IrOpcode::kI8x16Popcnt
            | IrOpcode::kI8x16Abs
            | IrOpcode::kI8x16BitMask
            | IrOpcode::kS128Zero
            | IrOpcode::kS128Const
            | IrOpcode::kS128Not
            | IrOpcode::kS128And
            | IrOpcode::kS128Or
            | IrOpcode::kS128Xor
            | IrOpcode::kS128Select
            | IrOpcode::kS128AndNot
            | IrOpcode::kI8x16Swizzle
            | IrOpcode::kI8x16RelaxedLaneSelect
            | IrOpcode::kI16x8RelaxedLaneSelect
            | IrOpcode::kI32x4RelaxedLaneSelect
            | IrOpcode::kI64x2RelaxedLaneSelect
            | IrOpcode::kF32x4RelaxedMin
            | IrOpcode::kF32x4RelaxedMax
            | IrOpcode::kF64x2RelaxedMin
            | IrOpcode::kF64x2RelaxedMax
            | IrOpcode::kI32x4RelaxedTruncF32x4S
            | IrOpcode::kI32x4RelaxedTruncF32x4U
            | IrOpcode::kI32x4RelaxedTruncF64x2SZero
            | IrOpcode::kI32x4RelaxedTruncF64x2UZero
            | IrOpcode::kI16x8RelaxedQ15MulRS
            | IrOpcode::kI16x8DotI8x16I7x16S
            | IrOpcode::kI32x4DotI8x16I7x16AddS
            | IrOpcode::kI8x16AddReduce
            | IrOpcode::kI16x8AddReduce
            | IrOpcode::kI32x4AddReduce
            | IrOpcode::kI64x2AddReduce
            | IrOpcode::kF32x4AddReduce
            | IrOpcode::kF64x2AddReduce
            | IrOpcode::kI8x16Shuffle
            | IrOpcode::kI8x8Shuffle
            | IrOpcode::kI8x4Shuffle
            | IrOpcode::kI8x2Shuffle
            | IrOpcode::kI8x1Shuffle
            | IrOpcode::kV128AnyTrue
            | IrOpcode::kI64x2AllTrue
            | IrOpcode::kI32x4AllTrue
            | IrOpcode::kI16x8AllTrue
            | IrOpcode::kI8x16AllTrue
            | IrOpcode::kLoadTransform
            | IrOpcode::kLoadLane
            | IrOpcode::kStoreLane
            | IrOpcode::kWord32Clz
            | IrOpcode::kWord32Ctz
            | IrOpcode::kInt32AbsWithOverflow
            | IrOpcode::kWord32ReverseBits
            | IrOpcode::kWord32ReverseBytes
            | IrOpcode::kWord32Xor
            | IrOpcode::kWord32Sar
            | IrOpcode::kWord32Rol
            | IrOpcode::kWord32Ror
            | IrOpcode::kInt32AddWithOverflow
            | IrOpcode::kInt32SubWithOverflow
            | IrOpcode::kInt32Mul
            | IrOpcode::kInt32MulWithOverflow
            | IrOpcode::kInt32MulHigh
            | IrOpcode::kInt32Div
            | IrOpcode::kInt32Mod
            | IrOpcode::kUint32Mod
            | IrOpcode::kUint32MulHigh
            | IrOpcode::kWord64Or
            | IrOpcode::kWord64Xor
            | IrOpcode::kWord64Sar
            | IrOpcode::kWord64Rol
            | IrOpcode::kWord64Ror
            | IrOpcode::kWord64RolLowerable
            | IrOpcode::kWord64RorLowerable
            | IrOpcode::kInt64AddWithOverflow
            | IrOpcode::kInt64SubWithOverflow
            | IrOpcode::kInt64Mul
            | IrOpcode::kInt64MulHigh
            | IrOpcode::kInt64MulWithOverflow
            | IrOpcode::kInt64Div
            | IrOpcode::kInt64Mod
            | IrOpcode::kUint64Mod
            | IrOpcode::kUint64MulHigh
            | IrOpcode::kWord64Equal
            | IrOpcode::kInt32LessThan
            | IrOpcode::kInt64LessThan
            | IrOpcode::kInt64LessThanOrEqual
            | IrOpcode::kFloat32Equal
            | IrOpcode::kFloat32LessThan
            | IrOpcode::kFloat32LessThanOrEqual
            | IrOpcode::kFloat64Equal
            | IrOpcode::kFloat64LessThan
            | IrOpcode::kFloat64LessThanOrEqual
            | IrOpcode::kFloat32Add
            | IrOpcode::kFloat32Sub
            | IrOpcode::kFloat32Mul
            | IrOpcode::kFloat32Div
            | IrOpcode::kFloat32Max
            | IrOpcode::kFloat32Min
            | IrOpcode::kFloat32Abs
            | IrOpcode::kFloat32Neg
            | IrOpcode::kFloat32RoundDown
            | IrOpcode::kFloat32RoundTiesEven
            | IrOpcode::kFloat32RoundTruncate
            | IrOpcode::kFloat32RoundUp
            | IrOpcode::kFloat32Sqrt
            | IrOpcode::kFloat64Atan2
            | IrOpcode::kFloat64Max
            | IrOpcode::kFloat64Min
            | IrOpcode::kFloat64Add
            | IrOpcode::kFloat64Sub
            | IrOpcode::kFloat64Mul
            | IrOpcode::kFloat64Div
            | IrOpcode::kFloat64Mod
            | IrOpcode::kFloat64Pow
            | IrOpcode::kFloat64Abs
            | IrOpcode::kFloat64Acos
            | IrOpcode::kFloat64Acosh
            | IrOpcode::kFloat64Asin
            | IrOpcode::kFloat64Asinh
            | IrOpcode::kFloat64Atan
            | IrOpcode::kFloat64Atanh
            | IrOpcode::kFloat64Cbrt
            | IrOpcode::kFloat64Cos
            | IrOpcode::kFloat64Cosh
            | IrOpcode::kFloat64Exp
            | IrOpcode::kFloat64Expm1
            | IrOpcode::kFloat64Log
            | IrOpcode::kFloat64Log1p
            | IrOpcode::kFloat64Log10
            | IrOpcode::kFloat64Log2
            | IrOpcode::kFloat64Neg
            | IrOpcode::kFloat64RoundDown
            | IrOpcode::kFloat64RoundTiesAway
            | IrOpcode::kFloat64RoundTiesEven
            | IrOpcode::kFloat64RoundTruncate
            | IrOpcode::kFloat64RoundUp
            | IrOpcode::kFloat64Sin
            | IrOpcode::kFloat64Sinh
            | IrOpcode::kFloat64Sqrt
            | IrOpcode::kFloat64Tan
            | IrOpcode::kFloat64Tanh
            | IrOpcode::kWord32AtomicLoad
            | IrOpcode::kWord32AtomicStore
            | IrOpcode::kWord32AtomicExchange
            | IrOpcode::kWord32AtomicCompareExchange
            | IrOpcode::kWord32AtomicAdd
            | IrOpcode::kWord32AtomicSub
            | IrOpcode::kWord32AtomicAnd
            | IrOpcode::kWord32AtomicOr
            | IrOpcode::kWord32AtomicXor
            | IrOpcode::kWord32AtomicPairLoad
            | IrOpcode::kWord32AtomicPairStore
            | IrOpcode::kWord32AtomicPairAdd
            | IrOpcode::kWord32AtomicPairSub
            | IrOpcode::kWord32AtomicPairAnd
            | IrOpcode::kWord32AtomicPairOr
            | IrOpcode::kWord32AtomicPairXor
            | IrOpcode::kWord32AtomicPairExchange
            | IrOpcode::kWord32AtomicPairCompareExchange
            | IrOpcode::kWord64AtomicLoad
            | IrOpcode::kWord64AtomicStore
            | IrOpcode::kWord64AtomicAdd
            | IrOpcode::kWord64AtomicSub
            | IrOpcode::kWord64AtomicAnd
            | IrOpcode::kWord64AtomicOr
            | IrOpcode::kWord64AtomicXor
            | IrOpcode::kWord64AtomicExchange
            | IrOpcode::kWord64AtomicCompareExchange
            | IrOpcode::kAbortCSADcheck
            | IrOpcode::kDebugBreak
            | IrOpcode::kComment
            | IrOpcode::kLoadImmutable
            | IrOpcode::kStorePair
            | IrOpcode::kStore
            | IrOpcode::kStoreTrustedPointer
            | IrOpcode::kStackSlot
            | IrOpcode::kWord32Popcnt
            | IrOpcode::kWord64Popcnt
            | IrOpcode::kWord64Clz
            | IrOpcode::kWord64Ctz
            | IrOpcode::kWord64ClzLowerable
            | IrOpcode::kWord64CtzLowerable
            | IrOpcode::kWord64ReverseBits
            | IrOpcode::kWord64ReverseBytes
            | IrOpcode::kSimd128ReverseBytes
            | IrOpcode::kInt64AbsWithOverflow
            | IrOpcode::kBitcastTaggedToWord
            | IrOpcode::kBitcastTaggedToWordForTagAndSmiBits
            | IrOpcode::kBitcastWordToTagged
            | IrOpcode::kBitcastWordToTaggedSigned
            | IrOpcode::kTruncateFloat64ToWord32
            | IrOpcode::kChangeFloat32ToFloat64
            | IrOpcode::kChangeFloat64ToInt32
            | IrOpcode::kChangeFloat64ToInt64
            | IrOpcode::kChangeFloat64ToUint32
            | IrOpcode::kChangeFloat64ToUint64
            | IrOpcode::kFloat64SilenceNaN
            | IrOpcode::kTruncateFloat64ToInt64
            | IrOpcode::kTruncateFloat64ToUint32
            | IrOpcode::kTruncateFloat32ToInt32
            | IrOpcode::kTruncateFloat32ToUint32
            | IrOpcode::kTryTruncateFloat32ToInt64
            | IrOpcode::kTryTruncateFloat64ToInt64
            | IrOpcode::kTryTruncateFloat32ToUint64
            | IrOpcode::kTryTruncateFloat64ToUint64
            | IrOpcode::kTryTruncateFloat64ToInt32
            | IrOpcode::kTryTruncateFloat64ToUint32
            | IrOpcode::kChangeInt32ToFloat64
            | IrOpcode::kChangeInt32ToInt64
            | IrOpcode::kChangeInt64ToFloat64
            | IrOpcode::kChangeUint32ToFloat64
            | IrOpcode::kChangeFloat16RawBitsToFloat64
            | IrOpcode::kTruncateFloat64ToFloat32
            | IrOpcode::kTruncateFloat64ToFloat16RawBits
            | IrOpcode::kTruncateInt64ToInt32
            | IrOpcode::kRoundFloat64ToInt32
            | IrOpcode::kRoundInt32ToFloat32
            | IrOpcode::kRoundInt64ToFloat32
            | IrOpcode::kRoundInt64ToFloat64
            | IrOpcode::kRoundUint32ToFloat32
            | IrOpcode::kRoundUint64ToFloat32
            | IrOpcode::kRoundUint64ToFloat64
            | IrOpcode::kBitcastFloat32ToInt32
            | IrOpcode::kBitcastFloat64ToInt64
            | IrOpcode::kBitcastInt32ToFloat32
            | IrOpcode::kBitcastInt64ToFloat64
            | IrOpcode::kFloat64ExtractLowWord32
            | IrOpcode::kFloat64ExtractHighWord32
            | IrOpcode::kFloat64InsertLowWord32
            | IrOpcode::kFloat64InsertHighWord32
            | IrOpcode::kWord32Select
            | IrOpcode::kWord64Select
            | IrOpcode::kFloat32Select
            | IrOpcode::kFloat64Select
            | IrOpcode::kLoadStackCheckOffset
            | IrOpcode::kLoadFramePointer
            | IrOpcode::kLoadStackPointer
            | IrOpcode::kSetStackPointer
            | IrOpcode::kLoadParentFramePointer
            | IrOpcode::kLoadRootRegister
            | IrOpcode::kUnalignedLoad
            | IrOpcode::kUnalignedStore
            | IrOpcode::kInt32PairAdd
            | IrOpcode::kInt32PairSub
            | IrOpcode::kInt32PairMul
            | IrOpcode::kWord32PairShl
            | IrOpcode::kWord32PairShr
            | IrOpcode::kWord32PairSar
            | IrOpcode::kTrappingLoad
            | IrOpcode::kTrappingStore
            | IrOpcode::kLoadTrapOnNull
            | IrOpcode::kStoreTrapOnNull
            | IrOpcode::kMemoryBarrier
            | IrOpcode::kSignExtendWord8ToInt32
            | IrOpcode::kSignExtendWord16ToInt32
            | IrOpcode::kSignExtendWord8ToInt64
            | IrOpcode::kSignExtendWord16ToInt64
            | IrOpcode::kSignExtendWord32ToInt64
            | IrOpcode::kStackPointerGreaterThan
            | IrOpcode::kTraceInstruction => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeOrNone(this: *mut Self, node: *mut Node) -> Type {
        if NodeProperties::IsTyped(node) { NodeProperties::GetType(node) } else { Type::None_() }
    }

    #[inline]
    pub unsafe fn Operand(this: *mut Self, node: *mut Node, i: i32) -> Type {
        let operand_node = NodeProperties::GetValueInput(node, i);
        Self::TypeOrNone(this, operand_node)
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { Typer::zone((*this).typer_) }

    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { Typer::broker((*this).typer_) }

    #[inline]
    pub unsafe fn SetWeakened(this: *mut Self, node_id: u32) {
        set_u32_less_u32_ZoneAllocator_u32::__Cr_insert_u32_ref_f79f6(
            &raw mut (*this).weakened_nodes_.base,
            &raw const node_id,
        );
    }

    #[inline]
    pub unsafe fn IsWeakened(this: *mut Self, node_id: u32) -> bool {
        __Cr_op_ne_T_T_76893::<u32, __Cr___tree_node_51565<u32>>(
            set_u32_less_u32_ZoneAllocator_u32::find_u32_ref(&raw mut (*this).weakened_nodes_.base, &raw const node_id),
            set_u32_less_u32_ZoneAllocator_u32::__Cr_end_fab3b::<__Cr___tree_node_51565<u32>>(
                &raw mut (*this).weakened_nodes_.base,
            ),
        )
    }
}

pub type Typer_Visitor_ComparisonOutcomeFlags = u32;
impl Typer_Visitor {
    pub const kComparisonTrue: Typer_Visitor_ComparisonOutcomeFlags = 1;
    pub const kComparisonFalse: Typer_Visitor_ComparisonOutcomeFlags = 2;
    pub const kComparisonUndefined: Typer_Visitor_ComparisonOutcomeFlags = 4;

    #[inline]
    pub unsafe fn Integral32OrMinusZeroToBigInt(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::Integral32OrMinusZeroToBigInt(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn Integral32OrMinusZeroToBigInt_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::Integral32OrMinusZeroToBigInt(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn NumberAbs(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberAbs(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberAbs_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberAbs(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberAcos(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberAcos(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberAcos_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberAcos(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberAcosh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberAcosh(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberAcosh_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberAcosh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberAsin(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberAsin(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberAsin_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberAsin(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberAsinh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberAsinh(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberAsinh_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberAsinh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberAtan(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberAtan(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberAtan_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberAtan(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberAtanh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberAtanh(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberAtanh_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberAtanh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberCbrt(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberCbrt(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberCbrt_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberCbrt(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberCeil(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberCeil(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberCeil_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberCeil(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberClz32(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberClz32(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberClz32_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberClz32(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberCos(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberCos(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberCos_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberCos(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberCosh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberCosh(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberCosh_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberCosh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberExp(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberExp(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberExp_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberExp(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberExpm1(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberExpm1(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberExpm1_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberExpm1(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberFloor(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberFloor(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberFloor_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberFloor(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberFround(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberFround(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberFround_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberFround(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberLog(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberLog(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberLog_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberLog(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberLog10(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberLog10(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberLog10_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberLog10(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberLog1p(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberLog1p(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberLog1p_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberLog1p(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberLog2(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberLog2(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberLog2_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberLog2(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberRound(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberRound(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberRound_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberRound(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberSign(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberSign(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberSign_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberSign(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberSilenceNaN(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberSilenceNaN(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberSilenceNaN_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::NumberSilenceNaN(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn NumberSin(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberSin(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberSin_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberSin(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberSinh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberSinh(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberSinh_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberSinh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberSqrt(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberSqrt(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberSqrt_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberSqrt(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberTan(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberTan(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberTan_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberTan(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberTanh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberTanh(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberTanh_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberTanh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberToBoolean(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberToBoolean(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberToBoolean_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::NumberToBoolean(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn NumberToInt32(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberToInt32(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberToInt32_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberToInt32(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn NumberToString(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberToString(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberToString_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::NumberToString(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn NumberToUint32(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberToUint32(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberToUint32_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::NumberToUint32(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn NumberToUint8Clamped(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberToUint8Clamped(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberToUint8Clamped_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::NumberToUint8Clamped(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn NumberTrunc(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberTrunc(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn NumberTrunc_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberTrunc(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn BigIntNegate(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::BigIntNegate(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn BigIntNegate_plain(p0: usize, p1: *mut Typer) -> Type { Self::BigIntNegate(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn CheckBigInt(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::CheckBigInt(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn CheckBigInt_plain(p0: usize, p1: *mut Typer) -> Type { Self::CheckBigInt(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn CheckedBigIntToBigInt64(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::CheckedBigIntToBigInt64(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn CheckedBigIntToBigInt64_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::CheckedBigIntToBigInt64(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn SpeculativeToNumber(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeToNumber(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn SpeculativeToNumber_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::SpeculativeToNumber(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntAsIntN(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntAsIntN(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn SpeculativeBigIntAsIntN_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::SpeculativeBigIntAsIntN(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntAsUintN(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntAsUintN(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn SpeculativeBigIntAsUintN_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::SpeculativeBigIntAsUintN(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntNegate(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntNegate(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn SpeculativeBigIntNegate_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::SpeculativeBigIntNegate(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn SpeculativeToBigInt(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeToBigInt(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn SpeculativeToBigInt_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::SpeculativeToBigInt(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn ChangeUint32ToUint64(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::ChangeUint32ToUint64(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn ChangeUint32ToUint64_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ChangeUint32ToUint64(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn NumberAdd(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberAdd(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberAdd_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberAdd(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberAtan2(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberAtan2(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberAtan2_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberAtan2(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberBitwiseAnd(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberBitwiseAnd(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberBitwiseAnd_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberBitwiseAnd(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberBitwiseOr(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberBitwiseOr(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberBitwiseOr_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberBitwiseOr(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberBitwiseXor(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberBitwiseXor(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberBitwiseXor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberBitwiseXor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberDivide(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberDivide(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberDivide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberDivide(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberImul(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberImul(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberImul_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberImul(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberMax(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberMax(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberMax_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberMax(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberMin(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberMin(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberMin_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberMin(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberModulus(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberModulus(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberModulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberModulus(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberMultiply(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberMultiply(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberMultiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberMultiply(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberPow(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberPow(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberPow_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberPow(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberShiftLeft(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberShiftLeft(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberShiftLeft_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberShiftLeft(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberShiftRight(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberShiftRight(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberShiftRight_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberShiftRight(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberShiftRightLogical(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberShiftRightLogical(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberShiftRightLogical_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberShiftRightLogical(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NumberSubtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::NumberSubtract(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn NumberSubtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberSubtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn BigIntAdd(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::BigIntAdd(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn BigIntAdd_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::BigIntAdd(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn BigIntBitwiseAnd(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::BigIntBitwiseAnd(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn BigIntBitwiseAnd_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::BigIntBitwiseAnd(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn BigIntBitwiseOr(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::BigIntBitwiseOr(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn BigIntBitwiseOr_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::BigIntBitwiseOr(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn BigIntBitwiseXor(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::BigIntBitwiseXor(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn BigIntBitwiseXor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::BigIntBitwiseXor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn BigIntDivide(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::BigIntDivide(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn BigIntDivide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::BigIntDivide(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn BigIntModulus(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::BigIntModulus(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn BigIntModulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::BigIntModulus(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn BigIntMultiply(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::BigIntMultiply(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn BigIntMultiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::BigIntMultiply(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn BigIntShiftLeft(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::BigIntShiftLeft(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn BigIntShiftLeft_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::BigIntShiftLeft(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn BigIntShiftRight(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::BigIntShiftRight(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn BigIntShiftRight_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::BigIntShiftRight(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn BigIntSubtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::BigIntSubtract(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn BigIntSubtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::BigIntSubtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeAdditiveSafeIntegerAdd(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeAdditiveSafeIntegerAdd(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeAdditiveSafeIntegerAdd_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeAdditiveSafeIntegerAdd(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeAdditiveSafeIntegerSubtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeAdditiveSafeIntegerSubtract(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeAdditiveSafeIntegerSubtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeAdditiveSafeIntegerSubtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberAdd(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberAdd(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberAdd_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberAdd(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberBitwiseAnd(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberBitwiseAnd(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberBitwiseAnd_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberBitwiseAnd(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberBitwiseOr(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberBitwiseOr(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberBitwiseOr_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberBitwiseOr(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberBitwiseXor(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberBitwiseXor(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberBitwiseXor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberBitwiseXor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberDivide(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberDivide(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberDivide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberDivide(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberModulus(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberModulus(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberModulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberModulus(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberMultiply(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberMultiply(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberMultiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberMultiply(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberPow(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberPow(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberPow_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberPow(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberShiftLeft(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberShiftLeft(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberShiftLeft_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberShiftLeft(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberShiftRight(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberShiftRight(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberShiftRight_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberShiftRight(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberShiftRightLogical(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberShiftRightLogical(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberShiftRightLogical_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberShiftRightLogical(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeNumberSubtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeNumberSubtract(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeNumberSubtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeNumberSubtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeSmallIntegerAdd(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeSmallIntegerAdd(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeSmallIntegerAdd_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeSmallIntegerAdd(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeSmallIntegerSubtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeSmallIntegerSubtract(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeSmallIntegerSubtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeSmallIntegerSubtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntAdd(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntAdd(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeBigIntAdd_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeBigIntAdd(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntBitwiseAnd(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntBitwiseAnd(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeBigIntBitwiseAnd_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeBigIntBitwiseAnd(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntBitwiseOr(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntBitwiseOr(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeBigIntBitwiseOr_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeBigIntBitwiseOr(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntBitwiseXor(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntBitwiseXor(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeBigIntBitwiseXor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeBigIntBitwiseXor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntDivide(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntDivide(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeBigIntDivide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeBigIntDivide(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntModulus(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntModulus(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeBigIntModulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeBigIntModulus(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntMultiply(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntMultiply(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeBigIntMultiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeBigIntMultiply(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntShiftLeft(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntShiftLeft(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeBigIntShiftLeft_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeBigIntShiftLeft(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntShiftRight(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntShiftRight(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeBigIntShiftRight_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeBigIntShiftRight(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn SpeculativeBigIntSubtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SpeculativeBigIntSubtract(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn SpeculativeBigIntSubtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SpeculativeBigIntSubtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Int32Add(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Int32Add(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Int32Add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Int32Add(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Int32LessThanOrEqual(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Int32LessThanOrEqual(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Int32LessThanOrEqual_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Int32LessThanOrEqual(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Int32Sub(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Int32Sub(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Int32Sub_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Int32Sub(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Int64Add(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Int64Add(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Int64Add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Int64Add(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Int64Sub(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Int64Sub(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Int64Sub_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Int64Sub(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Load(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Load(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Load_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Load(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Uint32Div(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Uint32Div(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Uint32Div_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Uint32Div(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Uint32LessThan(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Uint32LessThan(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Uint32LessThan_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Uint32LessThan(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Uint32LessThanOrEqual(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Uint32LessThanOrEqual(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Uint32LessThanOrEqual_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Uint32LessThanOrEqual(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Uint64Div(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Uint64Div(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Uint64Div_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Uint64Div(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Uint64LessThan(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Uint64LessThan(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Uint64LessThan_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Uint64LessThan(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Uint64LessThanOrEqual(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Uint64LessThanOrEqual(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Uint64LessThanOrEqual_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Uint64LessThanOrEqual(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Word32And(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Word32And(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Word32And_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Word32And(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Word32Equal(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Word32Equal(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Word32Equal_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Word32Equal(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Word32Or(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Word32Or(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Word32Or_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Word32Or(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Word32Shl(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Word32Shl(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Word32Shl_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Word32Shl(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Word32Shr(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Word32Shr(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Word32Shr_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Word32Shr(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Word64And(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Word64And(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Word64And_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Word64And(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Word64Shl(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Word64Shl(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Word64Shl_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Word64Shl(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Word64Shr(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::Word64Shr(&raw mut (*t).operation_typer_, lhs, rhs)
    }

    pub unsafe fn Word64Shr_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::Word64Shr(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn TypeJSAdd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSAddTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSBitwiseAnd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSBitwiseAndTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSBitwiseOr(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSBitwiseOrTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSBitwiseXor(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSBitwiseXorTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSDivide(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSDivideTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSEqual(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSEqualTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSExponentiate(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSExponentiateTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSGreaterThan(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSGreaterThanTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSGreaterThanOrEqual(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSGreaterThanOrEqualTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSHasInPrototypeChain(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSHasInPrototypeChainTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSInstanceOf(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSInstanceOfTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSLessThan(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSLessThanTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSLessThanOrEqual(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSLessThanOrEqualTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSModulus(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSModulusTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSMultiply(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSMultiplyTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSOrdinaryHasInstance(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSOrdinaryHasInstanceTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSShiftLeft(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSShiftLeftTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSShiftRight(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSShiftRightTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSShiftRightLogical(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSShiftRightLogicalTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSStrictEqual(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSStrictEqualTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSSubtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::JSSubtractTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberAdd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberAdd_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberAtan2(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberAtan2_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberBitwiseAnd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberBitwiseAnd_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberBitwiseOr(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberBitwiseOr_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberBitwiseXor(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberBitwiseXor_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberDivide(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberDivide_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberImul(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberImul_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberMax(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberMax_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberMin(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberMin_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberModulus(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberModulus_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberMultiply(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberMultiply_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberPow(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberPow_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberShiftLeft(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberShiftLeft_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberShiftRight(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberShiftRight_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberShiftRightLogical(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberShiftRightLogical_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberSubtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::NumberSubtract_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntAdd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::BigIntAdd_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntBitwiseAnd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::BigIntBitwiseAnd_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntBitwiseOr(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::BigIntBitwiseOr_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntBitwiseXor(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::BigIntBitwiseXor_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntDivide(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::BigIntDivide_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntModulus(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::BigIntModulus_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntMultiply(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::BigIntMultiply_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntShiftLeft(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::BigIntShiftLeft_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntShiftRight(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::BigIntShiftRight_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntSubtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::BigIntSubtract_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeAdditiveSafeIntegerAdd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeAdditiveSafeIntegerAdd_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeAdditiveSafeIntegerSubtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeAdditiveSafeIntegerSubtract_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberAdd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberAdd_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberBitwiseAnd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberBitwiseAnd_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberBitwiseOr(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberBitwiseOr_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberBitwiseXor(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberBitwiseXor_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberDivide(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberDivide_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberModulus(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberModulus_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberMultiply(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberMultiply_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberPow(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberPow_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberShiftLeft(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberShiftLeft_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberShiftRight(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberShiftRight_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberShiftRightLogical(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberShiftRightLogical_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberSubtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeNumberSubtract_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeSmallIntegerAdd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeSmallIntegerAdd_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeSmallIntegerSubtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeSmallIntegerSubtract_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntAdd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeBigIntAdd_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntBitwiseAnd(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeBigIntBitwiseAnd_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntBitwiseOr(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeBigIntBitwiseOr_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntBitwiseXor(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeBigIntBitwiseXor_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntDivide(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeBigIntDivide_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntModulus(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeBigIntModulus_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntMultiply(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeBigIntMultiply_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntShiftLeft(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeBigIntShiftLeft_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntShiftRight(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeBigIntShiftRight_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntSubtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::SpeculativeBigIntSubtract_plain))
    }

    #[inline]
    pub unsafe fn TypeInt32Add(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Int32Add_plain))
    }

    #[inline]
    pub unsafe fn TypeInt32LessThanOrEqual(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Int32LessThanOrEqual_plain))
    }

    #[inline]
    pub unsafe fn TypeInt32Sub(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Int32Sub_plain))
    }

    #[inline]
    pub unsafe fn TypeInt64Add(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Int64Add_plain))
    }

    #[inline]
    pub unsafe fn TypeInt64Sub(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Int64Sub_plain))
    }

    #[inline]
    pub unsafe fn TypeLoad(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Load_plain))
    }

    #[inline]
    pub unsafe fn TypeUint32Div(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Uint32Div_plain))
    }

    #[inline]
    pub unsafe fn TypeUint32LessThan(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Uint32LessThan_plain))
    }

    #[inline]
    pub unsafe fn TypeUint32LessThanOrEqual(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Uint32LessThanOrEqual_plain))
    }

    #[inline]
    pub unsafe fn TypeUint64Div(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Uint64Div_plain))
    }

    #[inline]
    pub unsafe fn TypeUint64LessThan(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Uint64LessThan_plain))
    }

    #[inline]
    pub unsafe fn TypeUint64LessThanOrEqual(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Uint64LessThanOrEqual_plain))
    }

    #[inline]
    pub unsafe fn TypeWord32And(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Word32And_plain))
    }

    #[inline]
    pub unsafe fn TypeWord32Equal(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Word32Equal_plain))
    }

    #[inline]
    pub unsafe fn TypeWord32Or(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Word32Or_plain))
    }

    #[inline]
    pub unsafe fn TypeWord32Shl(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Word32Shl_plain))
    }

    #[inline]
    pub unsafe fn TypeWord32Shr(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Word32Shr_plain))
    }

    #[inline]
    pub unsafe fn TypeWord64And(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Word64And_plain))
    }

    #[inline]
    pub unsafe fn TypeWord64Shl(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Word64Shl_plain))
    }

    #[inline]
    pub unsafe fn TypeWord64Shr(this: *mut Self, left: Type, right: Type) -> Type {
        Self::TypeBinaryOp_Type(this, left, right, Some(Self::Word64Shr_plain))
    }

    #[inline]
    pub unsafe fn TypeIntegral32OrMinusZeroToBigInt(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::Integral32OrMinusZeroToBigInt_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberAbs(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberAbs_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberAcos(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberAcos_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberAcosh(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberAcosh_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberAsin(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberAsin_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberAsinh(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberAsinh_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberAtan(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberAtan_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberAtanh(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberAtanh_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberCbrt(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberCbrt_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberCeil(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberCeil_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberClz32(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberClz32_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberCos(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberCos_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberCosh(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberCosh_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberExp(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberExp_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberExpm1(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberExpm1_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberFloor(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberFloor_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberFround(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberFround_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberLog(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberLog_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberLog10(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberLog10_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberLog1p(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberLog1p_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberLog2(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberLog2_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberRound(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberRound_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberSign(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberSign_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberSilenceNaN(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberSilenceNaN_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberSin(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberSin_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberSinh(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberSinh_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberSqrt(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberSqrt_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberTan(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberTan_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberTanh(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberTanh_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberToBoolean(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberToBoolean_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberToInt32(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberToInt32_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberToString(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberToString_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberToUint32(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberToUint32_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberToUint8Clamped(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberToUint8Clamped_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberTrunc(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::NumberTrunc_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntNegate(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::BigIntNegate_plain))
    }

    #[inline]
    pub unsafe fn TypeCheckBigInt(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::CheckBigInt_plain))
    }

    #[inline]
    pub unsafe fn TypeCheckedBigIntToBigInt64(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::CheckedBigIntToBigInt64_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeToNumber(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::SpeculativeToNumber_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntAsIntN(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::SpeculativeBigIntAsIntN_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntAsUintN(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::SpeculativeBigIntAsUintN_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntNegate(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::SpeculativeBigIntNegate_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeToBigInt(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::SpeculativeToBigInt_plain))
    }

    #[inline]
    pub unsafe fn TypeChangeUint32ToUint64(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::ChangeUint32ToUint64_plain))
    }

    pub unsafe fn JSAddTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSAddTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSBitwiseAndTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSBitwiseAndTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSBitwiseOrTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSBitwiseOrTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSBitwiseXorTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSBitwiseXorTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSDivideTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSDivideTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSEqualTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSEqualTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSExponentiateTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSExponentiateTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSGreaterThanOrEqualTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSGreaterThanOrEqualTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSGreaterThanTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSGreaterThanTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSHasInPrototypeChainTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSHasInPrototypeChainTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSInstanceOfTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSInstanceOfTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSLessThanOrEqualTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSLessThanOrEqualTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSLessThanTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSLessThanTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSModulusTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSModulusTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSMultiplyTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSMultiplyTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSOrdinaryHasInstanceTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSOrdinaryHasInstanceTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSShiftLeftTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSShiftLeftTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSShiftRightLogicalTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSShiftRightLogicalTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSShiftRightTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSShiftRightTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSStrictEqualTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSStrictEqualTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn JSSubtractTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::JSSubtractTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn UpdateType(this: *mut Self, node: *mut Node, mut current: Type) -> Reduction {
        if NodeProperties::IsTyped(node) {
            // Widen the type of a previously typed node.
            let previous = NodeProperties::GetType(node);
            if Node::opcode(node) == IrOpcode::kPhi || Node::opcode(node) == IrOpcode::kInductionVariablePhi {
                // Speed up termination in the presence of range types:
                current = Self::Weaken(this, node, current, previous);
            }
            if !Type::Is(&raw const previous, current) {
                rt::local!(ostream, ostringstream);
                ostringstream::ctor(ostream);
                let _ostream = rt::guard(ostream);
                Node::Print_ostream_ref(node, ostream as *mut ostream, 1);
                {
                    rt::temp!(t_1, basic_string<i8>);
                    V8_Fatal(
                        c"UpdateType error for node %s".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                            ostringstream::str__const(t_1.p(), ostream);
                            t_1.live()
                        })),
                    )
                }
            }
            NodeProperties::SetType(node, current);
            if !Type::Is(&raw const current, previous) {
                // If something changed, revisit all uses.
                return Reducer::Changed(node);
            }
            Reducer::NoChange()
        } else {
            // No previous type, simply update the type.
            NodeProperties::SetType(node, current);
            Reducer::Changed(node)
        }
    }
}

impl Typer {
    pub unsafe fn Run(this: *mut Self) {
        Self::Run_ZoneVector_Node_ptr_ref(
            this,
            &ZoneVector::<*mut Node>::new(Self::zone(this)),
            std::ptr::null_mut::<LoopVariableOptimizer>(),
        );
    }

    /// TODO(bmeurer,jarin): Remove this once we have a notion of "roots" on
    /// TFGraph.
    pub unsafe fn Run_ZoneVector_Node_ptr_ref(
        this: *mut Self,
        roots: *const ZoneVector<*mut Node>,
        induction_vars: *mut LoopVariableOptimizer,
    ) {
        if !induction_vars.is_null() {
            LoopVariableOptimizer::ChangeToInductionVariablePhis(induction_vars);
        }
        rt::local!(visitor, Typer_Visitor);
        Typer_Visitor::ctor(visitor, this, induction_vars);
        let _visitor = rt::guard(visitor);
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            Self::zone(this),
            Self::graph(this),
            (*this).tick_counter_,
            Self::broker(this),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        GraphReducer::AddReducer(graph_reducer, visitor as *mut Reducer);
        for root in rt::values(ZoneVector::<*mut Node>::begin_const(roots), ZoneVector::<*mut Node>::end_const(roots)) {
            GraphReducer::ReduceNode(graph_reducer, root);
        }
        GraphReducer::ReduceGraph(graph_reducer);
        if !induction_vars.is_null() {
            // Validate the types computed by TypeInductionVariablePhi.
            let range_2 = LoopVariableOptimizer::induction_variables(induction_vars);
            let mut begin_2 = map_i32_3f10::begin_const(range_2 as *const map_i32_3f10);
            let end_2 = map_i32_3f10::end_const(range_2 as *const map_i32_3f10);
            while __Cr_op_ne_T_T_02a41::<i32, *mut InductionVariable, __tree_node_3004>(begin_2, end_2) {
                let entry =
                    *__map_const_iterator::<__tree_const_iterator_f790>::__Cr_op_deref_const_ff0ab(&raw const begin_2);
                let induction_var = entry.second;
                if Node::opcode(InductionVariable::phi(induction_var)) == IrOpcode::kInductionVariablePhi {
                    rt::check!(
                        Typer_Visitor::InductionVariablePhiTypeIsPrefixedPoint(visitor, induction_var),
                        V8_Fatal,
                        c"visitor.InductionVariablePhiTypeIsPrefixedPoint(induction_var)"
                    );
                }
                __map_const_iterator::<__tree_const_iterator_f790>::op_inc(&raw mut begin_2);
            }
            LoopVariableOptimizer::ChangeToPhisAndInsertGuards(induction_vars);
        }
    }
}

impl Typer_Decorator {
    pub unsafe fn Decorate(this: *mut Self, node: *mut Node) {
        if Operator::ValueOutputCount(Node::op(node)) > 0 {
            // Only eagerly type-decorate nodes with known input types.
            // Other cases will generally require a proper fixpoint iteration with Run.
            let is_typed = NodeProperties::IsTyped(node);
            if is_typed || NodeProperties::AllValueInputsAreTyped(node) {
                rt::local!(typing, Typer_Visitor);
                Typer_Visitor::ctor(typing, (*this).typer_, std::ptr::null_mut::<LoopVariableOptimizer>());
                let _typing = rt::guard(typing);
                let mut type_ = Typer_Visitor::TypeNode(typing, node);
                if is_typed {
                    type_ = Type::Intersect(type_, NodeProperties::GetType(node), Typer::zone((*this).typer_));
                }
                NodeProperties::SetType(node, type_);
            }
        }
    }
}

impl Typer_Visitor {
    // -----------------------------------------------------------------------------

    // Helper functions that lift a function f on types to a function on bounds,
    // and uses that to type the given node.  Note that f is never called with None
    // as an argument.

    #[inline]
    pub unsafe fn TypeUnaryOp_Node_ptr(
        this: *mut Self,
        node: *mut Node,
        f: Option<unsafe fn(usize, *mut Typer) -> Type>,
    ) -> Type {
        let input = Self::Operand(this, node, 0);
        Self::TypeUnaryOp(this, input, f)
    }

    #[inline]
    pub unsafe fn TypeUnaryOp(this: *mut Self, input: Type, f: Option<unsafe fn(usize, *mut Typer) -> Type>) -> Type {
        if input.IsNone() { Type::None_() } else { rt::known(f)(rt::same_bytes(input), (*this).typer_) }
    }

    #[inline]
    pub unsafe fn TypeBinaryOp(
        this: *mut Self,
        node: *mut Node,
        f: Option<unsafe fn(usize, usize, *mut Typer) -> Type>,
    ) -> Type {
        let left = Self::Operand(this, node, 0);
        let right = Self::Operand(this, node, 1);
        Self::TypeBinaryOp_Type(this, left, right, f)
    }

    #[inline]
    pub unsafe fn TypeBinaryOp_Type(
        this: *mut Self,
        left: Type,
        right: Type,
        f: Option<unsafe fn(usize, usize, *mut Typer) -> Type>,
    ) -> Type {
        if left.IsNone() || right.IsNone() {
            Type::None_()
        } else {
            rt::known(f)(rt::same_bytes(left), rt::same_bytes(right), (*this).typer_)
        }
    }

    pub unsafe fn BinaryNumberOpTyper(
        mut lhs: Type,
        mut rhs: Type,
        t: *mut Typer,
        f: Option<unsafe fn(usize, usize, *mut Typer) -> Type>,
    ) -> Type {
        lhs = Self::ToNumeric(lhs, t);
        rhs = Self::ToNumeric(rhs, t);
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        let lhs_is_number = Type::Is(&raw const lhs, Type::Number());
        let rhs_is_number = Type::Is(&raw const rhs, Type::Number());
        if lhs_is_number && rhs_is_number {
            return rt::known(f)(rt::same_bytes(lhs), rt::same_bytes(rhs), t);
        }
        // In order to maintain monotonicity, the following two conditions are
        // intentionally asymmetric.
        if lhs_is_number {
            return Type::Number();
        }
        if Type::Is(&raw const lhs, Type::BigInt()) {
            return Type::BigInt();
        }
        Type::Numeric()
    }

    pub unsafe fn Invert(outcome: Flags<u32>, t: *mut Typer) -> Flags<u32> {
        let mut result = <Flags<u32>>::base_new_T_8f479(0);
        if base_op_and_T_T_26ac5(outcome, Self::kComparisonUndefined).to_u32() != 0 {
            <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut result, Self::kComparisonUndefined);
        }
        if base_op_and_T_T_26ac5(outcome, Self::kComparisonTrue).to_u32() != 0 {
            <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut result, Self::kComparisonFalse);
        }
        if base_op_and_T_T_26ac5(outcome, Self::kComparisonFalse).to_u32() != 0 {
            <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut result, Self::kComparisonTrue);
        }
        result
    }

    pub unsafe fn FalsifyUndefined(outcome: Flags<u32>, t: *mut Typer) -> Type {
        if outcome.to_u32() == 0 {
            return Type::None_();
        }
        if base_op_and_T_T_26ac5(outcome, Self::kComparisonFalse).to_u32() != 0
            || base_op_and_T_T_26ac5(outcome, Self::kComparisonUndefined).to_u32() != 0
        {
            return if base_op_and_T_T_26ac5(outcome, Self::kComparisonTrue).to_u32() != 0 {
                Type::Boolean()
            } else {
                (*t).singleton_false_
            };
        }
        (*t).singleton_true_
    }

    pub unsafe fn BitwiseNot(mut type_: Type, t: *mut Typer) -> Type {
        type_ = Self::ToNumeric(type_, t);
        if Type::Is(&raw const type_, Type::Number()) {
            return Self::NumberBitwiseXor(type_, (*(*t).cache_).kSingletonMinusOne, t);
        }
        if Type::Is(&raw const type_, Type::BigInt()) {
            return Type::BigInt();
        }
        Type::Numeric()
    }

    pub unsafe fn BitwiseNot_plain(p0: usize, p1: *mut Typer) -> Type { Self::BitwiseNot(rt::same_bytes(p0), p1) }

    pub unsafe fn Decrement(mut type_: Type, t: *mut Typer) -> Type {
        type_ = Self::ToNumeric(type_, t);
        if Type::Is(&raw const type_, Type::Number()) {
            return Self::NumberSubtract(type_, (*(*t).cache_).kSingletonOne, t);
        }
        if Type::Is(&raw const type_, Type::BigInt()) {
            return Type::BigInt();
        }
        Type::Numeric()
    }

    pub unsafe fn Decrement_plain(p0: usize, p1: *mut Typer) -> Type { Self::Decrement(rt::same_bytes(p0), p1) }

    pub unsafe fn Increment(mut type_: Type, t: *mut Typer) -> Type {
        type_ = Self::ToNumeric(type_, t);
        if Type::Is(&raw const type_, Type::Number()) {
            return Self::NumberAdd(type_, (*(*t).cache_).kSingletonOne, t);
        }
        if Type::Is(&raw const type_, Type::BigInt()) {
            return Type::BigInt();
        }
        Type::Numeric()
    }

    pub unsafe fn Increment_plain(p0: usize, p1: *mut Typer) -> Type { Self::Increment(rt::same_bytes(p0), p1) }

    pub unsafe fn Negate(mut type_: Type, t: *mut Typer) -> Type {
        type_ = Self::ToNumeric(type_, t);
        if Type::Is(&raw const type_, Type::Number()) {
            return Self::NumberMultiply(type_, (*(*t).cache_).kSingletonMinusOne, t);
        }
        if Type::Is(&raw const type_, Type::BigInt()) {
            return Type::BigInt();
        }
        Type::Numeric()
    }

    pub unsafe fn Negate_plain(p0: usize, p1: *mut Typer) -> Type { Self::Negate(rt::same_bytes(p0), p1) }

    // Type conversion.

    pub unsafe fn ToPrimitive(type_: Type, t: *mut Typer) -> Type {
        if Type::Is(&raw const type_, Type::Primitive()) && !Type::Maybe(&raw const type_, Type::Receiver()) {
            return type_;
        }
        Type::Primitive()
    }

    pub unsafe fn ToBoolean_plain(p0: usize, p1: *mut Typer) -> Type { Self::ToBoolean(rt::same_bytes(p0), p1) }

    pub unsafe fn ToBoolean(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::ToBoolean(Typer::operation_typer(t), type_)
    }

    pub unsafe fn ToInteger(mut type_: Type, t: *mut Typer) -> Type {
        // ES6 section 7.1.4 ToInteger ( argument )
        type_ = Self::ToNumber(type_, t);
        if Type::Is(&raw const type_, (*(*t).cache_).kInteger) {
            return type_;
        }
        if Type::Is(&raw const type_, (*(*t).cache_).kIntegerOrMinusZeroOrNaN) {
            return Type::Union(
                Type::Intersect(type_, (*(*t).cache_).kInteger, Typer::zone(t)),
                (*(*t).cache_).kSingletonZero,
                Typer::zone(t),
            );
        }
        (*(*t).cache_).kInteger
    }

    pub unsafe fn ToLength(mut type_: Type, t: *mut Typer) -> Type {
        // ES6 section 7.1.15 ToLength ( argument )
        type_ = Self::ToInteger(type_, t);
        if type_.IsNone() {
            return type_;
        }
        let mut min = Type::Min(&raw const type_);
        let mut max = Type::Max(&raw const type_);
        if max <= 0.0 {
            return Type::Constant(0.0, Typer::zone(t));
        }
        if min >= kMaxSafeInteger {
            return Type::Constant(kMaxSafeInteger, Typer::zone(t));
        }
        if min <= 0.0 {
            min = 0.0;
        }
        if max >= kMaxSafeInteger {
            max = kMaxSafeInteger;
        }
        Type::Range_f64(min, max, Typer::zone(t))
    }

    pub unsafe fn ToLength_plain(p0: usize, p1: *mut Typer) -> Type { Self::ToLength(rt::same_bytes(p0), p1) }

    pub unsafe fn ToName(mut type_: Type, t: *mut Typer) -> Type {
        // ES6 section 7.1.14 ToPropertyKey ( argument )
        type_ = Self::ToPrimitive(type_, t);
        if Type::Is(&raw const type_, Type::Name()) {
            return type_;
        }
        if Type::Maybe(&raw const type_, Type::Symbol()) {
            return Type::Name();
        }
        Self::ToString(type_, t)
    }

    pub unsafe fn ToName_plain(p0: usize, p1: *mut Typer) -> Type { Self::ToName(rt::same_bytes(p0), p1) }

    pub unsafe fn ToNumber_plain(p0: usize, p1: *mut Typer) -> Type { Self::ToNumber(rt::same_bytes(p0), p1) }

    pub unsafe fn ToNumber(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::ToNumber(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn ToNumberConvertBigInt_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ToNumberConvertBigInt(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ToNumberConvertBigInt(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::ToNumberConvertBigInt(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn ToBigInt_plain(p0: usize, p1: *mut Typer) -> Type { Self::ToBigInt(rt::same_bytes(p0), p1) }

    pub unsafe fn ToBigInt(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::ToBigInt(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn ToBigIntConvertNumber_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ToBigIntConvertNumber(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ToBigIntConvertNumber(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::ToBigIntConvertNumber(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn ToNumeric_plain(p0: usize, p1: *mut Typer) -> Type { Self::ToNumeric(rt::same_bytes(p0), p1) }

    pub unsafe fn ToNumeric(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::ToNumeric(&raw mut (*t).operation_typer_, type_)
    }

    pub unsafe fn ToObject_plain(p0: usize, p1: *mut Typer) -> Type { Self::ToObject(rt::same_bytes(p0), p1) }

    pub unsafe fn ToObject(type_: Type, t: *mut Typer) -> Type {
        // ES6 section 7.1.13 ToObject ( argument )
        if Type::Is(&raw const type_, Type::Receiver()) {
            return type_;
        }
        if Type::Is(&raw const type_, Type::Primitive()) {
            return Type::StringWrapperOrOtherObject();
        }
        if !Type::Maybe(&raw const type_, Type::OtherUndetectable()) {
            return Type::DetectableReceiver();
        }
        Type::Receiver()
    }

    pub unsafe fn ToString(mut type_: Type, t: *mut Typer) -> Type {
        // ES6 section 7.1.12 ToString ( argument )
        type_ = Self::ToPrimitive(type_, t);
        if Type::Is(&raw const type_, Type::String_()) {
            return type_;
        }
        Type::String_()
    }

    pub unsafe fn ToString_plain(p0: usize, p1: *mut Typer) -> Type { Self::ToString(rt::same_bytes(p0), p1) }

    pub unsafe fn ObjectIsArrayBufferView_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsArrayBufferView(rt::same_bytes(p0), p1)
    }

    // Type checks.

    pub unsafe fn ObjectIsArrayBufferView(type_: Type, t: *mut Typer) -> Type {
        // TODO(turbofan): Introduce a Type::ArrayBufferView?
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::TypedArray()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::TypedArray()) && !Type::Maybe(&raw const type_, Type::OtherObject()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsBigInt_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsBigInt(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ObjectIsBigInt(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::BigInt()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::BigInt()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsCallable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsCallable(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ObjectIsCallable(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::Callable()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::Callable()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsConstructor_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsConstructor(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ObjectIsConstructor(type_: Type, t: *mut Typer) -> Type {
        // TODO(turbofan): Introduce a Type::Constructor?
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if type_.IsHeapConstant()
            && MapRef::is_constructor(&HeapObjectRef::map(
                &HeapConstantType::Ref(Type::AsHeapConstant(&raw const type_)),
                Typer::broker(t),
            ))
        {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::Callable()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsDetectableCallable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsDetectableCallable(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ObjectIsDetectableCallable(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::DetectableCallable()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::DetectableCallable()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsMinusZero_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsMinusZero(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ObjectIsMinusZero(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::MinusZero()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::MinusZero()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn NumberIsMinusZero_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::NumberIsMinusZero(rt::same_bytes(p0), p1)
    }

    pub unsafe fn NumberIsMinusZero(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::MinusZero()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::MinusZero()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsNaN_plain(p0: usize, p1: *mut Typer) -> Type { Self::ObjectIsNaN(rt::same_bytes(p0), p1) }

    pub unsafe fn ObjectIsNaN(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::NaN()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::NaN()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn NumberIsNaN_plain(p0: usize, p1: *mut Typer) -> Type { Self::NumberIsNaN(rt::same_bytes(p0), p1) }

    pub unsafe fn NumberIsNaN(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::NaN()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::NaN()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsNonCallable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsNonCallable(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ObjectIsNonCallable(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::NonCallable()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::NonCallable()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsNumber_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsNumber(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ObjectIsNumber(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::Number()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::Number()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsReceiver_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsReceiver(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ObjectIsReceiver(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::Receiver()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::Receiver()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsSmi_plain(p0: usize, p1: *mut Typer) -> Type { Self::ObjectIsSmi(rt::same_bytes(p0), p1) }

    pub unsafe fn ObjectIsSmi(type_: Type, t: *mut Typer) -> Type {
        if !Type::Maybe(&raw const type_, Type::SignedSmall()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsString_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsString(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ObjectIsString(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::String_()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::String_()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsSymbol_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsSymbol(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ObjectIsSymbol(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::Symbol()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::Symbol()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    pub unsafe fn ObjectIsUndetectable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::ObjectIsUndetectable(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ObjectIsUndetectable(type_: Type, t: *mut Typer) -> Type {
        rt::check!(!type_.IsNone(), V8_Fatal, c"!type.IsNone()");
        if Type::Is(&raw const type_, Type::Undetectable()) {
            return (*t).singleton_true_;
        }
        if !Type::Maybe(&raw const type_, Type::Undetectable()) {
            return (*t).singleton_false_;
        }
        Type::Boolean()
    }

    // -----------------------------------------------------------------------------

    // Control operators.

    #[inline]
    pub unsafe fn TypeStart(this: *mut Self, node: *mut Node) -> Type { Type::Internal() }

    #[inline]
    pub unsafe fn TypeIfException(this: *mut Self, node: *mut Node) -> Type { Type::NonInternal() }

    // Common operators.

    #[inline]
    pub unsafe fn TypeParameter(this: *mut Self, node: *mut Node) -> Type {
        let start = StartNode::new(Node::InputAt(node, 0));
        let index = ParameterIndexOf(Node::op(node));
        if index == Linkage::kJSCallClosureParamIndex {
            return Type::Function();
        } else if index == 0 {
            if base_op_and_T_T_da37f(Typer::flags((*this).typer_), Typer::kThisIsReceiver).base_to_u8_const_a53a3() != 0
            {
                return Type::Receiver();
            } else {
                // Parameter[this] can be a hole type for derived class constructors.
                return Type::Union(Type::Hole(), Type::NonInternal(), Typer::zone((*this).typer_));
            }
        } else if index == start.NewTargetParameterIndex() {
            if base_op_and_T_T_da37f(Typer::flags((*this).typer_), Typer::kNewTargetIsReceiver).base_to_u8_const_a53a3()
                != 0
            {
                return Type::Receiver();
            } else {
                return Type::Union(Type::Receiver(), Type::Undefined(), Typer::zone((*this).typer_));
            }
        } else if index == start.ArgCountParameterIndex() {
            return Type::Range_f64(0.0, FixedArray::kMaxLength as f64, Typer::zone((*this).typer_));
        } else if index == start.ContextParameterIndex() {
            return Type::OtherInternal();
        }
        // Maglev parameter elision can insert kOptimizedOut holes.
        Type::Union(Type::NonInternal(), Type::Hole(), Typer::zone((*this).typer_))
    }

    #[inline]
    pub unsafe fn TypeOsrValue(this: *mut Self, node: *mut Node) -> Type {
        if OsrValueIndexOf(Node::op(node)) == Linkage::kOsrContextSpillSlotIndex {
            Type::OtherInternal()
        } else {
            Type::Any()
        }
    }

    #[inline]
    pub unsafe fn TypeRetain(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeInt32Constant(this: *mut Self, node: *mut Node) -> Type { Type::Machine() }

    #[inline]
    pub unsafe fn TypeInt64Constant(this: *mut Self, node: *mut Node) -> Type { Type::Machine() }

    #[inline]
    pub unsafe fn TypeTaggedIndexConstant(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeRelocatableInt32Constant(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeRelocatableInt64Constant(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeFloat32Constant(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeFloat64Constant(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeNumberConstant(this: *mut Self, node: *mut Node) -> Type {
        let number = *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(node));
        Type::Constant(number, Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeHeapConstant(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeConstant(this, Handle::<Object>::new_T_172::<HeapObject>(HeapConstantOf(Node::op(node))))
    }

    #[inline]
    pub unsafe fn TypeCompressedHeapConstant(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeTrustedHeapConstant(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeConstant(this, Handle::<Object>::new_T_172::<HeapObject>(HeapConstantOf(Node::op(node))))
    }

    #[inline]
    pub unsafe fn TypeExternalConstant(this: *mut Self, node: *mut Node) -> Type { Type::ExternalPointer() }

    #[inline]
    pub unsafe fn TypePointerConstant(this: *mut Self, node: *mut Node) -> Type { Type::ExternalPointer() }

    #[inline]
    pub unsafe fn TypeSelect(this: *mut Self, node: *mut Node) -> Type {
        Type::Union(Self::Operand(this, node, 1), Self::Operand(this, node, 2), Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypePhi(this: *mut Self, node: *mut Node) -> Type {
        let arity = Operator::ValueInputCount(Node::op(node));
        let mut type_ = Self::Operand(this, node, 0);
        for i in 1..arity {
            type_ = Type::Union(type_, Self::Operand(this, node, i), Self::zone(this));
        }
        type_
    }

    #[inline]
    pub unsafe fn TypeEnterMachineGraph(this: *mut Self, node: *mut Node) -> Type { Type::Machine() }

    #[inline]
    pub unsafe fn TypeExitMachineGraph(this: *mut Self, node: *mut Node) -> Type {
        *ExitMachineGraphParameters::output_type(ExitMachineGraphParametersOf(Node::op(node)))
    }

    #[inline]
    pub unsafe fn TypeInductionVariablePhi(this: *mut Self, node: *mut Node) -> Type {
        let arity = Operator::ControlInputCount(Node::op(NodeProperties::GetControlInput(node, 0)));
        let initial_type = Self::Operand(this, node, 0);
        let increment_type = Self::Operand(this, node, 2);
        // Fallback to normal phi typing in a variety of cases:
        // - when the induction variable is not initially of type Integer, because we
        //   want to work with ranges in the algorithm below.
        // - when the increment is zero, because in that case normal phi typing will
        //   generally yield a more precise type.
        // - when the induction variable can become NaN (through addition/subtraction
        //   of opposing infinities), because the code below can't handle that case.
        if initial_type.IsNone()
            || Type::Is(&raw const increment_type, (*(*(*this).typer_).cache_).kSingletonZero)
            || !Type::Is(&raw const initial_type, (*(*(*this).typer_).cache_).kInteger)
            || !Type::Is(&raw const increment_type, (*(*(*this).typer_).cache_).kInteger)
            || Type::Min(&raw const increment_type) == -f64::INFINITY
            || Type::Max(&raw const increment_type) == f64::INFINITY
        {
            // Unfortunately, without baking in the previous type, monotonicity might be
            // violated because we might not yet have retyped the incrementing operation
            // even though the increment's type might been already reflected in the
            // induction variable phi.
            let mut type_: Type =
                if NodeProperties::IsTyped(node) { NodeProperties::GetType(node) } else { Type::None_() };
            for i in 0..arity {
                type_ = Type::Union(type_, Self::Operand(this, node, i), Self::zone(this));
            }
            return type_;
        }
        let res = map_i32_3f10::__Cr_find_i32_ref_const_f506b(
            LoopVariableOptimizer::induction_variables((*this).induction_vars_) as *const map_i32_3f10,
            &(Node::id(node) as i32),
        );
        let induction_var =
            (*__map_const_iterator::<__tree_const_iterator_f790>::__Cr_op_arrow_const_d574b(&raw const res)).second;
        let arithmetic_type = InductionVariable::Type(induction_var);
        let mut min: f64 = -f64::INFINITY;
        let mut max: f64 = f64::INFINITY;
        let increment_min: f64;
        let increment_max: f64;
        if arithmetic_type == InductionVariable::kAddition {
            increment_min = Type::Min(&raw const increment_type);
            increment_max = Type::Max(&raw const increment_type);
        } else {
            increment_min = -Type::Max(&raw const increment_type);
            increment_max = -Type::Min(&raw const increment_type);
        }
        if increment_min >= 0.0 {
            // Increasing sequence.
            min = Type::Min(&raw const initial_type);
            let range_1 = InductionVariable::upper_bounds(induction_var);
            for bound in rt::values(
                ZoneVector::<InductionVariable_Bound>::begin_const(range_1),
                ZoneVector::<InductionVariable_Bound>::end_const(range_1),
            ) {
                let bound_type = Self::TypeOrNone(this, bound.bound);
                // If the type is not an integer, just skip the bound.
                if !Type::Is(&raw const bound_type, (*(*(*this).typer_).cache_).kInteger) {
                    continue;
                }
                // If the type is not inhabited, then we can take the initial value.
                if bound_type.IsNone() {
                    max = Type::Max(&raw const initial_type);
                    break;
                }
                let mut bound_max = Type::Max(&raw const bound_type);
                if bound.kind == InductionVariable::kStrict {
                    bound_max -= 1.0;
                }
                max = rt::min(max, bound_max + increment_max);
            }
            // The upper bound must be at least the initial value's upper bound.
            max = rt::max(max, Type::Max(&raw const initial_type));
        } else if increment_max <= 0.0 {
            // Decreasing sequence.
            max = Type::Max(&raw const initial_type);
            let range_2 = InductionVariable::lower_bounds(induction_var);
            for bound in rt::values(
                ZoneVector::<InductionVariable_Bound>::begin_const(range_2),
                ZoneVector::<InductionVariable_Bound>::end_const(range_2),
            ) {
                let bound_type = Self::TypeOrNone(this, bound.bound);
                // If the type is not an integer, just skip the bound.
                if !Type::Is(&raw const bound_type, (*(*(*this).typer_).cache_).kInteger) {
                    continue;
                }
                // If the type is not inhabited, then we can take the initial value.
                if bound_type.IsNone() {
                    min = Type::Min(&raw const initial_type);
                    break;
                }
                let mut bound_min = Type::Min(&raw const bound_type);
                if bound.kind == InductionVariable::kStrict {
                    bound_min += 1.0;
                }
                min = rt::max(min, bound_min + increment_min);
            }
            // The lower bound must be at most the initial value's lower bound.
            min = rt::min(min, Type::Min(&raw const initial_type));
        } else {
            // If the increment can be both positive and negative, the variable can go
            // arbitrarily far. Use the maximal range in that case. Note that this may
            // be less precise than what ordinary typing would produce.
            min = -f64::INFINITY;
            max = f64::INFINITY;
        }
        if FlagValues::trace_turbo_loop.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_i8_array_ref::<StdoutStream, 3>(
                    op_shl_StdoutStream_f64_0(
                        op_shl_i8_array_ref::<StdoutStream, 3>(
                            op_shl_StdoutStream_f64_0(
                                op_shl_i8_array_ref::<StdoutStream, 4>(
                                    op_shl_u32_ref::<StdoutStream>(
                                        op_shl_i8_array_ref::<StdoutStream, 10>(
                                            op_shl_i8_ptr_ref::<StdoutStream>(
                                                op_shl_i8_array_ref::<StdoutStream, 22>(
                                                    op_shl_u32_ref::<StdoutStream>(
                                                        op_shl_i8_array_ref::<StdoutStream, 7>(
                                                            op_shl_StdoutStream___iom_t5_0(
                                                                t_1.live(),
                                                                __Cr_setprecision_i32_62ece(10),
                                                            ),
                                                            c"Loop (".as_ptr() as *const [i8; 7],
                                                        ),
                                                        Node::id(NodeProperties::GetControlInput(node, 0)),
                                                    ),
                                                    c") variable bounds in ".as_ptr() as *const [i8; 22],
                                                ),
                                                if arithmetic_type == InductionVariable::kAddition {
                                                    c"addition".as_ptr()
                                                } else {
                                                    c"subtraction".as_ptr()
                                                },
                                            ),
                                            c" for phi ".as_ptr() as *const [i8; 10],
                                        ),
                                        Node::id(node),
                                    ),
                                    c": (".as_ptr() as *const [i8; 4],
                                ),
                                min,
                            ),
                            c", ".as_ptr() as *const [i8; 3],
                        ),
                        max,
                    ),
                    c")\n".as_ptr() as *const [i8; 3],
                );
            }
        }
        Type::Range_f64(min, max, Typer::zone((*this).typer_))
    }

    pub unsafe fn InductionVariablePhiTypeIsPrefixedPoint(
        this: *mut Self,
        induction_var: *mut InductionVariable,
    ) -> bool {
        let node = InductionVariable::phi(induction_var);
        let arith = Node::InputAt(node, 1);
        let mut type_ = NodeProperties::GetType(node);
        let initial_type = Self::Operand(this, node, 0);
        let arith_type = Self::Operand(this, node, 1);
        let increment_type = Self::Operand(this, node, 2);
        // Intersect {type} with useful bounds.
        let range_1 = InductionVariable::upper_bounds(induction_var);
        for bound in rt::values(
            ZoneVector::<InductionVariable_Bound>::begin_const(range_1),
            ZoneVector::<InductionVariable_Bound>::end_const(range_1),
        ) {
            let mut bound_type = Self::TypeOrNone(this, bound.bound);
            if !Type::Is(&raw const bound_type, (*(*(*this).typer_).cache_).kInteger) {
                continue;
            }
            if !bound_type.IsNone() {
                bound_type = Type::Range_f64(
                    -f64::INFINITY,
                    Type::Max(&raw const bound_type) - (bound.kind == InductionVariable::kStrict) as i32 as f64,
                    Self::zone(this),
                );
            }
            type_ = Type::Intersect(type_, bound_type, Typer::zone((*this).typer_));
        }
        let range_2 = InductionVariable::lower_bounds(induction_var);
        for bound in rt::values(
            ZoneVector::<InductionVariable_Bound>::begin_const(range_2),
            ZoneVector::<InductionVariable_Bound>::end_const(range_2),
        ) {
            let mut bound_type = Self::TypeOrNone(this, bound.bound);
            if !Type::Is(&raw const bound_type, (*(*(*this).typer_).cache_).kInteger) {
                continue;
            }
            if !bound_type.IsNone() {
                bound_type = Type::Range_f64(
                    Type::Min(&raw const bound_type) + (bound.kind == InductionVariable::kStrict) as i32 as f64,
                    f64::INFINITY,
                    Typer::zone((*this).typer_),
                );
            }
            type_ = Type::Intersect(type_, bound_type, Typer::zone((*this).typer_));
        }
        if arith_type.IsNone() {
            type_ = Type::None_();
        } else {
            // We support a few additional type conversions on the lhs of the arithmetic
            // operation. This needs to be kept in sync with the corresponding code in
            // {LoopVariableOptimizer::TryGetInductionVariable}.
            let arith_input = Node::InputAt(arith, 0);
            match Node::opcode(arith_input) {
                IrOpcode::kSpeculativeToNumber => {
                    type_ = OperationTyper::SpeculativeToNumber(&raw mut (*(*this).typer_).operation_typer_, type_);
                }
                IrOpcode::kJSToNumber => {
                    type_ = OperationTyper::ToNumber(&raw mut (*(*this).typer_).operation_typer_, type_);
                }
                IrOpcode::kJSToNumberConvertBigInt => {
                    type_ = OperationTyper::ToNumberConvertBigInt(&raw mut (*(*this).typer_).operation_typer_, type_);
                }
                _ => {}
            }
            // Apply ordinary typing to the "increment" operation.
            // clang-format off
            match Node::opcode(arith) {
                IrOpcode::kJSAdd => {
                    type_ = Self::TypeJSAdd(this, type_, increment_type);
                }
                IrOpcode::kJSSubtract => {
                    type_ = Self::TypeJSSubtract(this, type_, increment_type);
                }
                IrOpcode::kNumberAdd => {
                    type_ = Self::TypeNumberAdd(this, type_, increment_type);
                }
                IrOpcode::kNumberSubtract => {
                    type_ = Self::TypeNumberSubtract(this, type_, increment_type);
                }
                IrOpcode::kSpeculativeNumberAdd => {
                    type_ = Self::TypeSpeculativeNumberAdd(this, type_, increment_type);
                }
                IrOpcode::kSpeculativeNumberSubtract => {
                    type_ = Self::TypeSpeculativeNumberSubtract(this, type_, increment_type);
                }
                IrOpcode::kSpeculativeAdditiveSafeIntegerAdd => {
                    type_ = Self::TypeSpeculativeAdditiveSafeIntegerAdd(this, type_, increment_type);
                }
                IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract => {
                    type_ = Self::TypeSpeculativeAdditiveSafeIntegerSubtract(this, type_, increment_type);
                }
                IrOpcode::kSpeculativeSmallIntegerAdd => {
                    type_ = Self::TypeSpeculativeSmallIntegerAdd(this, type_, increment_type);
                }
                IrOpcode::kSpeculativeSmallIntegerSubtract => {
                    type_ = Self::TypeSpeculativeSmallIntegerSubtract(this, type_, increment_type);
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            // clang-format on
        }
        type_ = Type::Union(initial_type, type_, Typer::zone((*this).typer_));
        Type::Is(&raw const type_, NodeProperties::GetType(node))
    }

    #[inline]
    pub unsafe fn TypeEffectPhi(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeLoopExit(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeLoopExitValue(this: *mut Self, node: *mut Node) -> Type { Self::Operand(this, node, 0) }

    #[inline]
    pub unsafe fn TypeLoopExitEffect(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeEnsureWritableFastElements(this: *mut Self, node: *mut Node) -> Type {
        Self::Operand(this, node, 1)
    }

    #[inline]
    pub unsafe fn TypeMaybeGrowFastElements(this: *mut Self, node: *mut Node) -> Type { Self::Operand(this, node, 1) }

    #[inline]
    pub unsafe fn TypeTransitionElementsKind(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeTransitionElementsKindOrCheckMap(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeCheckpoint(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeBeginRegion(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeFinishRegion(this: *mut Self, node: *mut Node) -> Type { Self::Operand(this, node, 0) }

    #[inline]
    pub unsafe fn TypeFrameState(this: *mut Self, node: *mut Node) -> Type {
        // TODO(rossberg): Ideally FrameState wouldn't have a value output.
        Type::Internal()
    }

    #[inline]
    pub unsafe fn TypeStateValues(this: *mut Self, node: *mut Node) -> Type { Type::Internal() }

    #[inline]
    pub unsafe fn TypeTypedStateValues(this: *mut Self, node: *mut Node) -> Type { Type::Internal() }

    #[inline]
    pub unsafe fn TypeObjectId(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeArgumentsElementsState(this: *mut Self, node: *mut Node) -> Type { Type::Internal() }

    #[inline]
    pub unsafe fn TypeArgumentsLengthState(this: *mut Self, node: *mut Node) -> Type { Type::Internal() }

    #[inline]
    pub unsafe fn TypeObjectState(this: *mut Self, node: *mut Node) -> Type { Type::Internal() }

    #[inline]
    pub unsafe fn TypeTypedObjectState(this: *mut Self, node: *mut Node) -> Type { Type::Internal() }

    #[inline]
    pub unsafe fn TypeCall(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeFastApiCall(this: *mut Self, node: *mut Node) -> Type {
        let op_params = FastApiCallParametersOf(Node::op(node));
        let c_signature = FastApiCallParameters::c_function(op_params).signature;
        let return_type = *CFunctionInfo::ReturnInfo(c_signature);
        match return_type.GetType() {
            c_type_info_type::kBool => return Type::Boolean(),
            c_type_info_type::kFloat32 | c_type_info_type::kFloat64 => return Type::Number(),
            c_type_info_type::kInt32 => return Type::Signed32(),
            c_type_info_type::kInt64 => {
                if (*c_signature).GetInt64Representation() == c_function_info_int64_representation::kBigInt {
                    return Type::SignedBigInt64();
                }
                return Type::Number();
            }
            c_type_info_type::kSeqOneByteString => return Type::String_(),
            c_type_info_type::kUint32 => return Type::Unsigned32(),
            c_type_info_type::kUint64 => {
                if (*c_signature).GetInt64Representation() == c_function_info_int64_representation::kBigInt {
                    return Type::UnsignedBigInt64();
                }
                return Type::Number();
            }
            c_type_info_type::kUint8 => return Type::UnsignedSmall(),
            c_type_info_type::kAny => {
                // This type is only supposed to be used for parameters, not returns.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            c_type_info_type::kPointer
            | c_type_info_type::kApiObject
            | c_type_info_type::kV8Value
            | c_type_info_type::kVoid => return Type::Any(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeGetContinuationPreservedEmbedderData(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeSetContinuationPreservedEmbedderData(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSWasmCall(this: *mut Self, node: *mut Node) -> Type {
        let op_params = JSWasmCallParametersOf(Node::op(node));
        let module = NativeModule::module(JSWasmCallParameters::native_module(op_params));
        let func = vector_WasmFunction::op_index_const(
            &raw const (*module).functions,
            JSWasmCallParameters::function_index(op_params) as usize,
        );
        if Signature::<ValueType>::return_count((*func).sig) == 0 {
            return Type::Any();
        }
        let return_type = Signature::<ValueType>::GetReturn((*func).sig, 0);
        JSWasmCallNode::TypeForWasmReturnKind(return_type.base.kind())
    }

    #[inline]
    pub unsafe fn TypeProjection(this: *mut Self, node: *mut Node) -> Type {
        let type_ = Self::Operand(this, node, 0);
        if Type::Is(&raw const type_, Type::None_()) {
            return Type::None_();
        }
        let index = ProjectionIndexOf(Node::op(node)) as i32;
        if type_.IsTuple() && index < (*Type::AsTuple(&raw const type_)).Arity() {
            return (*Type::AsTuple(&raw const type_)).Element(index);
        }
        Type::Any()
    }

    #[inline]
    pub unsafe fn TypeMapGuard(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeTypeGuard(this: *mut Self, node: *mut Node) -> Type {
        let type_ = Self::Operand(this, node, 0);
        OperationTyper::TypeTypeGuard(Typer::operation_typer((*this).typer_), Node::op(node), type_)
    }

    #[inline]
    pub unsafe fn TypeDead(this: *mut Self, node: *mut Node) -> Type { Type::None_() }

    #[inline]
    pub unsafe fn TypeDeadValue(this: *mut Self, node: *mut Node) -> Type { Type::None_() }

    #[inline]
    pub unsafe fn TypeUnreachable(this: *mut Self, node: *mut Node) -> Type { Type::None_() }

    #[inline]
    pub unsafe fn TypePlug(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeMajorGCForCompilerTesting(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeStaticAssert(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeLoadTrustedPointer(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeSLVerifierHint(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // JS comparison operators.

    pub unsafe fn JSEqualTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        if Type::Is(&raw const lhs, Type::NaN()) || Type::Is(&raw const rhs, Type::NaN()) {
            return (*t).singleton_false_;
        }
        if Type::Is(&raw const lhs, Type::NullOrUndefined()) && Type::Is(&raw const rhs, Type::NullOrUndefined()) {
            return (*t).singleton_true_;
        }
        if Type::Is(&raw const lhs, Type::Number())
            && Type::Is(&raw const rhs, Type::Number())
            && (Type::Max(&raw const lhs) < Type::Min(&raw const rhs)
                || Type::Min(&raw const lhs) > Type::Max(&raw const rhs))
        {
            return (*t).singleton_false_;
        }
        if Type::IsSingleton(&raw const lhs) && Type::Is(&raw const rhs, lhs) {
            // Types are equal and are inhabited only by a single semantic value,
            // which is not nan due to the earlier check.
            return (*t).singleton_true_;
        }
        Type::Boolean()
    }

    pub unsafe fn JSStrictEqualTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::StrictEqual(Typer::operation_typer(t), lhs, rhs)
    }

    /// The ECMAScript specification defines the four relational comparison operators
    /// (<, <=, >=, >) with the help of a single abstract one.  It behaves like <
    /// but returns undefined when the inputs cannot be compared.
    /// We implement the typing analogously.
    pub unsafe fn JSCompareTyper(mut lhs: Type, mut rhs: Type, t: *mut Typer) -> Flags<u32> {
        lhs = Self::ToPrimitive(lhs, t);
        rhs = Self::ToPrimitive(rhs, t);
        if Type::Maybe(&raw const lhs, Type::String_()) && Type::Maybe(&raw const rhs, Type::String_()) {
            return base_op_or_T_T_53507(
                <Flags<u32>>::base_new_T_a7beb(Self::kComparisonTrue),
                <Flags<u32>>::base_new_T_a7beb(Self::kComparisonFalse),
            );
        }
        lhs = Self::ToNumeric(lhs, t);
        rhs = Self::ToNumeric(rhs, t);
        if Type::Is(&raw const lhs, Type::Number()) && Type::Is(&raw const rhs, Type::Number()) {
            return Self::NumberCompareTyper(lhs, rhs, t);
        }
        base_op_or_T_T_53507(
            base_op_or_T_T_53507(
                <Flags<u32>>::base_new_T_a7beb(Self::kComparisonTrue),
                <Flags<u32>>::base_new_T_a7beb(Self::kComparisonFalse),
            ),
            <Flags<u32>>::base_new_T_a7beb(Self::kComparisonUndefined),
        )
    }

    pub unsafe fn NumberCompareTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Flags<u32> {
        if lhs.IsNone() || rhs.IsNone() {
            return <Flags<u32>>::base_new_fa6b1();
        }
        // Shortcut for NaNs.
        if Type::Is(&raw const lhs, Type::NaN()) || Type::Is(&raw const rhs, Type::NaN()) {
            return <Flags<u32>>::base_new_T_a7beb(Self::kComparisonUndefined);
        }
        let mut result: Flags<u32> = if lhs.IsHeapConstant() && Type::Is(&raw const rhs, lhs) {
            // Types are equal and are inhabited only by a single semantic value.
            <Flags<u32>>::base_new_T_a7beb(Self::kComparisonFalse)
        } else if Type::Min(&raw const lhs) >= Type::Max(&raw const rhs) {
            <Flags<u32>>::base_new_T_a7beb(Self::kComparisonFalse)
        } else if Type::Max(&raw const lhs) < Type::Min(&raw const rhs) {
            <Flags<u32>>::base_new_T_a7beb(Self::kComparisonTrue)
        } else {
            return base_op_or_T_T_53507(
                base_op_or_T_T_53507(
                    <Flags<u32>>::base_new_T_a7beb(Self::kComparisonTrue),
                    <Flags<u32>>::base_new_T_a7beb(Self::kComparisonFalse),
                ),
                <Flags<u32>>::base_new_T_a7beb(Self::kComparisonUndefined),
            );
        };
        // Add the undefined if we could see NaN.
        if Type::Maybe(&raw const lhs, Type::NaN()) || Type::Maybe(&raw const rhs, Type::NaN()) {
            <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut result, Self::kComparisonUndefined);
        }
        result
    }

    pub unsafe fn JSLessThanTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::FalsifyUndefined(Self::JSCompareTyper(lhs, rhs, t), t)
    }

    pub unsafe fn JSGreaterThanTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::FalsifyUndefined(Self::JSCompareTyper(rhs, lhs, t), t)
    }

    pub unsafe fn JSLessThanOrEqualTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::FalsifyUndefined(Self::Invert(Self::JSCompareTyper(rhs, lhs, t), t), t)
    }

    pub unsafe fn JSGreaterThanOrEqualTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::FalsifyUndefined(Self::Invert(Self::JSCompareTyper(lhs, rhs, t), t), t)
    }

    // JS bitwise operators.

    pub unsafe fn JSBitwiseOrTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::BinaryNumberOpTyper(lhs, rhs, t, Some(Self::NumberBitwiseOr_plain))
    }

    pub unsafe fn JSBitwiseAndTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::BinaryNumberOpTyper(lhs, rhs, t, Some(Self::NumberBitwiseAnd_plain))
    }

    pub unsafe fn JSBitwiseXorTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::BinaryNumberOpTyper(lhs, rhs, t, Some(Self::NumberBitwiseXor_plain))
    }

    pub unsafe fn JSShiftLeftTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::BinaryNumberOpTyper(lhs, rhs, t, Some(Self::NumberShiftLeft_plain))
    }

    pub unsafe fn JSShiftRightTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::BinaryNumberOpTyper(lhs, rhs, t, Some(Self::NumberShiftRight_plain))
    }

    pub unsafe fn JSShiftRightLogicalTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::NumberShiftRightLogical(Self::ToNumber(lhs, t), Self::ToNumber(rhs, t), t)
    }

    // JS arithmetic operators.

    pub unsafe fn JSAddTyper(mut lhs: Type, mut rhs: Type, t: *mut Typer) -> Type {
        lhs = Self::ToPrimitive(lhs, t);
        rhs = Self::ToPrimitive(rhs, t);
        if Type::Maybe(&raw const lhs, Type::String_()) || Type::Maybe(&raw const rhs, Type::String_()) {
            if Type::Is(&raw const lhs, Type::String_()) || Type::Is(&raw const rhs, Type::String_()) {
                return Type::String_();
            } else {
                return Type::NumericOrString();
            }
        }
        // The addition must be numeric.
        Self::BinaryNumberOpTyper(lhs, rhs, t, Some(Self::NumberAdd_plain))
    }

    pub unsafe fn JSSubtractTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::BinaryNumberOpTyper(lhs, rhs, t, Some(Self::NumberSubtract_plain))
    }

    pub unsafe fn JSMultiplyTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::BinaryNumberOpTyper(lhs, rhs, t, Some(Self::NumberMultiply_plain))
    }

    pub unsafe fn JSDivideTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::BinaryNumberOpTyper(lhs, rhs, t, Some(Self::NumberDivide_plain))
    }

    pub unsafe fn JSModulusTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::BinaryNumberOpTyper(lhs, rhs, t, Some(Self::NumberModulus_plain))
    }

    pub unsafe fn JSExponentiateTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        // TODO(neis): Refine using BinaryNumberOpTyper?
        Type::Numeric()
    }

    #[inline]
    pub unsafe fn TypeJSBitwiseNot(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::BitwiseNot_plain))
    }

    #[inline]
    pub unsafe fn TypeJSDecrement(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::Decrement_plain))
    }

    #[inline]
    pub unsafe fn TypeJSIncrement(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::Increment_plain))
    }

    #[inline]
    pub unsafe fn TypeJSNegate(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::Negate_plain))
    }

    #[inline]
    pub unsafe fn TypeJSToLength(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::ToLength_plain))
    }

    #[inline]
    pub unsafe fn TypeJSToName(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::ToName_plain))
    }

    #[inline]
    pub unsafe fn TypeJSToNumber(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::ToNumber_plain))
    }

    #[inline]
    pub unsafe fn TypeJSToNumberConvertBigInt(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::ToNumberConvertBigInt_plain))
    }

    #[inline]
    pub unsafe fn TypeJSToBigInt(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::ToBigInt_plain))
    }

    #[inline]
    pub unsafe fn TypeJSToBigIntConvertNumber(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::ToBigIntConvertNumber_plain))
    }

    #[inline]
    pub unsafe fn TypeJSToNumeric(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::ToNumeric_plain))
    }

    #[inline]
    pub unsafe fn TypeJSToObject(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::ToObject_plain))
    }

    #[inline]
    pub unsafe fn TypeJSToString(this: *mut Self, input: Type) -> Type {
        Self::TypeUnaryOp(this, input, Some(Self::ToString_plain))
    }

    #[inline]
    pub unsafe fn TypeTypeOf(this: *mut Self, node: *mut Node) -> Type { Type::InternalizedString() }

    // JS conversion operators.

    #[inline]
    pub unsafe fn TypeToBoolean(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ToBoolean_plain))
    }

    // JS object operators.

    #[inline]
    pub unsafe fn TypeJSCreate(this: *mut Self, node: *mut Node) -> Type { Type::Object() }

    #[inline]
    pub unsafe fn TypeJSCreateArguments(this: *mut Self, node: *mut Node) -> Type {
        match *CreateArgumentsTypeOf(Node::op(node)) {
            create_arguments_type::kRestParameter => return Type::Array(),
            create_arguments_type::kMappedArguments | create_arguments_type::kUnmappedArguments => {
                return Type::OtherObject();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSCreateArray(this: *mut Self, node: *mut Node) -> Type { Type::Array() }

    #[inline]
    pub unsafe fn TypeJSCreateArrayIterator(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSCreateAsyncFunctionObject(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSCreateCollectionIterator(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSCreateBoundFunction(this: *mut Self, node: *mut Node) -> Type { Type::BoundFunction() }

    #[inline]
    pub unsafe fn TypeJSCreateGeneratorObject(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSCreateClosure(this: *mut Self, node: *mut Node) -> Type {
        let shared = JSCreateClosureNode::new(node).shared_info();
        if IsClassConstructor(SharedFunctionInfoRef::kind(&raw const shared)) {
            Type::ClassConstructor()
        } else {
            Type::CallableFunction()
        }
    }

    #[inline]
    pub unsafe fn TypeJSCreateIterResultObject(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSCreateStringIterator(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSCreateKeyValueArray(this: *mut Self, node: *mut Node) -> Type { Type::Array() }

    #[inline]
    pub unsafe fn TypeJSCreateObject(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSCreateStringWrapper(this: *mut Self, node: *mut Node) -> Type { Type::StringWrapper() }

    #[inline]
    pub unsafe fn TypeJSCreatePromise(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSCreateTypedArray(this: *mut Self, node: *mut Node) -> Type { Type::TypedArray() }

    #[inline]
    pub unsafe fn TypeJSCreateLiteralArray(this: *mut Self, node: *mut Node) -> Type { Type::Array() }

    #[inline]
    pub unsafe fn TypeJSCreateEmptyLiteralArray(this: *mut Self, node: *mut Node) -> Type { Type::Array() }

    #[inline]
    pub unsafe fn TypeJSCreateArrayFromIterable(this: *mut Self, node: *mut Node) -> Type { Type::Array() }

    #[inline]
    pub unsafe fn TypeJSCreateLiteralObject(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSCreateEmptyLiteralObject(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSCloneObject(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSCreateLiteralRegExp(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSGetTemplateObject(this: *mut Self, node: *mut Node) -> Type { Type::Array() }

    #[inline]
    pub unsafe fn TypeJSLoadProperty(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeJSLoadNamed(this: *mut Self, node: *mut Node) -> Type { Type::NonInternal() }

    #[inline]
    pub unsafe fn TypeJSLoadNamedFromSuper(this: *mut Self, node: *mut Node) -> Type { Type::NonInternal() }

    #[inline]
    pub unsafe fn TypeJSLoadGlobal(this: *mut Self, node: *mut Node) -> Type { Type::NonInternal() }

    #[inline]
    pub unsafe fn TypeJSParseInt(this: *mut Self, input: Type) -> Type { Type::Number() }

    #[inline]
    pub unsafe fn TypeJSRegExpTest(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    /// Returns a somewhat larger range if we previously assigned
    /// a (smaller) range to this node. This is used  to speed up
    /// the fixpoint calculation in case there appears to be a loop
    /// in the graph. In the current implementation, we are
    /// increasing the limits to the closest power of two.
    pub unsafe fn Weaken(this: *mut Self, node: *mut Node, current_type: Type, previous_type: Type) -> Type {
        const {
            assert!(
                rt::len(Typer_Visitor_Weaken_kWeakenMinLimits.p())
                    == rt::len(Typer_Visitor_Weaken_kWeakenMaxLimits.p())
            )
        };
        // If the types have nothing to do with integers, return the types.
        let integer = (*(*(*this).typer_).cache_).kInteger;
        if !Type::Maybe(&raw const previous_type, integer) {
            return current_type;
        }
        let current_integer = Type::Intersect(current_type, integer, Self::zone(this));
        let previous_integer = Type::Intersect(previous_type, integer, Self::zone(this));
        // Once we start weakening a node, we should always weaken.
        if !Self::IsWeakened(this, Node::id(node)) {
            // Only weaken if there is range involved; we should converge quickly
            // for all other types (the exception is a union of many constants,
            // but we currently do not increase the number of constants in unions).
            let previous = Type::GetRange(&raw const previous_integer);
            let current = Type::GetRange(&raw const current_integer);
            if current.IsInvalid() || previous.IsInvalid() {
                return current_type;
            }
            // Range is involved => we are weakening.
            Self::SetWeakened(this, Node::id(node));
        }
        let current_min = Type::Min(&raw const current_integer);
        let mut new_min = current_min;
        // Find the closest lower entry in the list of allowed
        // minima (or negative infinity if there is no such entry).
        if current_min != Type::Min(&raw const previous_integer) {
            new_min = -f64::INFINITY;
            for min in rt::values_in(Typer_Visitor_Weaken_kWeakenMinLimits.p()) {
                if min <= current_min {
                    new_min = min;
                    break;
                }
            }
        }
        let current_max = Type::Max(&raw const current_integer);
        let mut new_max = current_max;
        // Find the closest greater entry in the list of allowed
        // maxima (or infinity if there is no such entry).
        if current_max != Type::Max(&raw const previous_integer) {
            new_max = f64::INFINITY;
            for max in rt::values_in(Typer_Visitor_Weaken_kWeakenMaxLimits.p()) {
                if max >= current_max {
                    new_max = max;
                    break;
                }
            }
        }
        Type::Union(
            current_type,
            Type::Range_f64(new_min, new_max, Typer::zone((*this).typer_)),
            Typer::zone((*this).typer_),
        )
    }
}

pub static Typer_Visitor_Weaken_kWeakenMinLimits: rt::Const<[f64; 21]> = rt::Const::new([
    0.0,
    -1073741824.0,
    -2147483648.0,
    -4294967296.0,
    -8589934592.0,
    -17179869184.0,
    -34359738368.0,
    -68719476736.0,
    -137438953472.0,
    -274877906944.0,
    -549755813888.0,
    -1099511627776.0,
    -2199023255552.0,
    -4398046511104.0,
    -8796093022208.0,
    -17592186044416.0,
    -35184372088832.0,
    -70368744177664.0,
    -140737488355328.0,
    -281474976710656.0,
    -562949953421312.0,
]);

pub static Typer_Visitor_Weaken_kWeakenMaxLimits: rt::Const<[f64; 21]> = rt::Const::new([
    0.0,
    1073741823.0,
    2147483647.0,
    4294967295.0,
    8589934591.0,
    17179869183.0,
    34359738367.0,
    68719476735.0,
    137438953471.0,
    274877906943.0,
    549755813887.0,
    1099511627775.0,
    2199023255551.0,
    4398046511103.0,
    8796093022207.0,
    17592186044415.0,
    35184372088831.0,
    70368744177663.0,
    140737488355327.0,
    281474976710655.0,
    562949953421311.0,
]);

impl Typer_Visitor {
    #[inline]
    pub unsafe fn TypeJSSetPrototypeProperties(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSSetKeyedProperty(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSDefineKeyedOwnProperty(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSSetNamedProperty(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSStoreGlobal(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSDefineNamedOwnProperty(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSDefineKeyedOwnPropertyInLiteral(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSStoreInArrayLiteral(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSDeleteProperty(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeJSHasProperty(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    // JS instanceof operator.

    pub unsafe fn JSHasInPrototypeChainTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type { Type::Boolean() }

    pub unsafe fn JSInstanceOfTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type { Type::Boolean() }

    pub unsafe fn JSOrdinaryHasInstanceTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeJSGetSuperConstructor(this: *mut Self, node: *mut Node) -> Type { Type::NonInternal() }

    #[inline]
    pub unsafe fn TypeJSFindNonDefaultConstructorOrConstruct(this: *mut Self, node: *mut Node) -> Type {
        Type::Tuple(Type::Boolean(), Type::ReceiverOrNull(), Self::zone(this))
    }

    /// JS context operators.
    #[inline]
    pub unsafe fn TypeJSHasContextExtension(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeJSLoadContextNoCell(this: *mut Self, node: *mut Node) -> Type {
        let access = ContextAccessOf(Node::op(node));
        match (*access).index() {
            1 /* PREVIOUS_INDEX */ | 0 /* SCOPE_INFO_INDEX */ => Type::OtherInternal(),
            _ => Type::Any(),
        }
    }

    #[inline]
    pub unsafe fn TypeJSLoadContext(this: *mut Self, node: *mut Node) -> Type {
        let access = ContextAccessOf(Node::op(node));
        match (*access).index() {
            1 /* PREVIOUS_INDEX */ | 0 /* SCOPE_INFO_INDEX */ => Type::OtherInternal(),
            _ => Type::Any(),
        }
    }

    #[inline]
    pub unsafe fn TypeJSStoreContextNoCell(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSStoreContext(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSCreateFunctionContext(this: *mut Self, node: *mut Node) -> Type { Type::OtherInternal() }

    #[inline]
    pub unsafe fn TypeJSCreateCatchContext(this: *mut Self, node: *mut Node) -> Type { Type::OtherInternal() }

    #[inline]
    pub unsafe fn TypeJSCreateWithContext(this: *mut Self, node: *mut Node) -> Type { Type::OtherInternal() }

    #[inline]
    pub unsafe fn TypeJSCreateBlockContext(this: *mut Self, node: *mut Node) -> Type { Type::OtherInternal() }

    // JS other operators.

    #[inline]
    pub unsafe fn TypeJSConstructForwardVarargs(this: *mut Self, node: *mut Node) -> Type { Type::Receiver() }

    #[inline]
    pub unsafe fn TypeJSConstructForwardAllArgs(this: *mut Self, node: *mut Node) -> Type { Type::Receiver() }

    #[inline]
    pub unsafe fn TypeJSConstruct(this: *mut Self, node: *mut Node) -> Type { Type::Receiver() }

    #[inline]
    pub unsafe fn TypeJSConstructWithArrayLike(this: *mut Self, node: *mut Node) -> Type { Type::Receiver() }

    #[inline]
    pub unsafe fn TypeJSConstructWithSpread(this: *mut Self, node: *mut Node) -> Type { Type::Receiver() }

    #[inline]
    pub unsafe fn TypeJSObjectIsArray(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeDateNow(this: *mut Self, node: *mut Node) -> Type { Type::Number() }

    #[inline]
    pub unsafe fn TypeDoubleArrayMin(this: *mut Self, node: *mut Node) -> Type { Type::Number() }

    #[inline]
    pub unsafe fn TypeDoubleArrayMax(this: *mut Self, node: *mut Node) -> Type { Type::Number() }

    #[inline]
    pub unsafe fn TypeUnsigned32Divide(this: *mut Self, node: *mut Node) -> Type {
        let lhs = Self::Operand(this, node, 0);
        Type::Range_f64(0.0, Type::Max(&raw const lhs), Self::zone(this))
    }

    pub unsafe fn JSCallTyper(fun: Type, t: *mut Typer) -> Type {
        if !fun.IsHeapConstant()
            || !ObjectRef::IsJSFunction(&HeapConstantType::Ref(Type::AsHeapConstant(&raw const fun)).base)
        {
            return Type::NonInternal();
        }
        let function = ObjectRef::AsJSFunction(&HeapConstantType::Ref(Type::AsHeapConstant(&raw const fun)).base);
        if !SharedFunctionInfoRef::HasBuiltinId(&JSFunctionRef::shared(&raw const function, Typer::broker(t))) {
            return Type::NonInternal();
        }
        match SharedFunctionInfoRef::builtin_id(&JSFunctionRef::shared(&raw const function, Typer::broker(t))) {
            builtin::MathRandom => Type::PlainNumber(),
            builtin::MathFloor | builtin::MathCeil | builtin::MathRound | builtin::MathTrunc => {
                (*(*t).cache_).kIntegerOrMinusZeroOrNaN
            }
            // Unary math functions.
            builtin::MathAbs | builtin::MathExp => Type::Union(Type::PlainNumber(), Type::NaN(), Typer::zone(t)),
            builtin::MathAcos
            | builtin::MathAcosh
            | builtin::MathAsin
            | builtin::MathAsinh
            | builtin::MathAtan
            | builtin::MathAtanh
            | builtin::MathCbrt
            | builtin::MathCos
            | builtin::MathExpm1
            | builtin::MathFround
            | builtin::MathLog
            | builtin::MathLog1p
            | builtin::MathLog10
            | builtin::MathLog2
            | builtin::MathSin
            | builtin::MathSqrt
            | builtin::MathTan => Type::Number(),
            builtin::MathSign => (*(*t).cache_).kMinusOneToOneOrMinusZeroOrNaN,
            // Binary math functions.
            builtin::MathAtan2 | builtin::MathPow | builtin::MathMax | builtin::MathMin | builtin::MathHypot => {
                Type::Number()
            }
            builtin::MathImul => Type::Signed32(),
            builtin::MathClz32 => (*(*t).cache_).kZeroToThirtyTwo,
            // Date functions.
            builtin::DateNow => (*(*t).cache_).kTimeValueType,
            builtin::DatePrototypeGetDate => (*(*t).cache_).kJSDateDayType,
            builtin::DatePrototypeGetDay => (*(*t).cache_).kJSDateWeekdayType,
            builtin::DatePrototypeGetFullYear => (*(*t).cache_).kJSDateYearType,
            builtin::DatePrototypeGetHours => (*(*t).cache_).kJSDateHourType,
            builtin::DatePrototypeGetMilliseconds => {
                Type::Union(Type::Range_f64(0.0, 999.0, Typer::zone(t)), Type::NaN(), Typer::zone(t))
            }
            builtin::DatePrototypeGetMinutes => (*(*t).cache_).kJSDateMinuteType,
            builtin::DatePrototypeGetMonth => (*(*t).cache_).kJSDateMonthType,
            builtin::DatePrototypeGetSeconds => (*(*t).cache_).kJSDateSecondType,
            builtin::DatePrototypeGetTime => (*(*t).cache_).kJSDateValueType,
            // Symbol functions.
            builtin::SymbolConstructor => Type::Symbol(),
            builtin::SymbolPrototypeToString => Type::String_(),
            builtin::SymbolPrototypeValueOf => Type::Symbol(),
            // BigInt functions.
            builtin::BigIntConstructor => Type::BigInt(),
            // Number functions.
            builtin::NumberConstructor => Type::Number(),
            builtin::NumberIsFinite
            | builtin::NumberIsInteger
            | builtin::NumberIsNaN
            | builtin::NumberIsSafeInteger => Type::Boolean(),
            builtin::NumberParseFloat => Type::Number(),
            builtin::NumberParseInt => (*(*t).cache_).kIntegerOrMinusZeroOrNaN,
            builtin::NumberToString => Type::String_(),
            // String functions.
            builtin::StringConstructor => Type::String_(),
            builtin::StringPrototypeCharCodeAt => {
                Type::Union(Type::Range_f64(0.0, kMaxUInt16 as f64, Typer::zone(t)), Type::NaN(), Typer::zone(t))
            }
            builtin::StringCharAt => Type::String_(),
            builtin::StringPrototypeCodePointAt => Type::Union(
                Type::Range_f64(0.0, String_::kMaxCodePoint as f64, Typer::zone(t)),
                Type::Undefined(),
                Typer::zone(t),
            ),
            builtin::StringPrototypeConcat | builtin::StringFromCharCode | builtin::StringFromCodePoint => {
                Type::String_()
            }
            builtin::StringPrototypeIndexOf | builtin::StringPrototypeLastIndexOf => {
                Type::Range_f64(-1.0, String_::kMaxLength as f64, Typer::zone(t))
            }
            builtin::StringPrototypeEndsWith | builtin::StringPrototypeIncludes => Type::Boolean(),
            builtin::StringRaw | builtin::StringRepeat | builtin::StringPrototypeSlice => Type::String_(),
            builtin::StringPrototypeStartsWith => Type::Boolean(),
            builtin::StringPrototypeSubstr
            | builtin::StringSubstring
            | builtin::StringPrototypeToString
            | builtin::StringPrototypeToLowerCaseIntl
            | builtin::StringPrototypeToUpperCaseIntl
            | builtin::StringPrototypeTrim
            | builtin::StringPrototypeTrimEnd
            | builtin::StringPrototypeTrimStart
            | builtin::StringPrototypeValueOf => Type::String_(),
            builtin::StringPrototypeIterator | builtin::StringIteratorPrototypeNext => Type::OtherObject(),
            builtin::ArrayPrototypeEntries
            | builtin::ArrayPrototypeKeys
            | builtin::ArrayPrototypeValues
            | builtin::TypedArrayPrototypeEntries
            | builtin::TypedArrayPrototypeKeys
            | builtin::TypedArrayPrototypeValues
            | builtin::ArrayIteratorPrototypeNext
            | builtin::MapIteratorPrototypeNext
            | builtin::SetIteratorPrototypeNext => Type::OtherObject(),
            builtin::TypedArrayPrototypeToStringTag => {
                Type::Union(Type::InternalizedString(), Type::Undefined(), Typer::zone(t))
            }
            // Array functions.
            builtin::ArrayIsArray => Type::Boolean(),
            builtin::ArrayConcat => Type::Receiver(),
            builtin::ArrayEvery => Type::Boolean(),
            builtin::ArrayPrototypeFill | builtin::ArrayFilter => Type::Receiver(),
            builtin::ArrayPrototypeFindIndex => Type::Range_f64(-1.0, kMaxSafeInteger, Typer::zone(t)),
            builtin::ArrayForEach => Type::Undefined(),
            builtin::ArrayIncludes => Type::Boolean(),
            builtin::ArrayIndexOf => Type::Range_f64(-1.0, kMaxSafeInteger, Typer::zone(t)),
            builtin::ArrayPrototypeJoin => Type::String_(),
            builtin::ArrayPrototypeLastIndexOf => Type::Range_f64(-1.0, kMaxSafeInteger, Typer::zone(t)),
            builtin::ArrayMap => Type::Receiver(),
            builtin::ArrayPush => (*(*t).cache_).kPositiveSafeInteger,
            builtin::ArrayPrototypeReverse | builtin::ArrayPrototypeSlice => Type::Receiver(),
            builtin::ArraySome => Type::Boolean(),
            builtin::ArrayPrototypeSplice => Type::Receiver(),
            builtin::ArrayUnshift => (*(*t).cache_).kPositiveSafeInteger,
            // ArrayBuffer functions.
            builtin::ArrayBufferIsView => Type::Boolean(),
            // Object functions.
            builtin::ObjectAssign => Type::Receiver(),
            builtin::ObjectCreate => Type::OtherObject(),
            builtin::ObjectIs
            | builtin::ObjectHasOwn
            | builtin::ObjectPrototypeHasOwnProperty
            | builtin::ObjectPrototypeIsPrototypeOf => Type::Boolean(),
            builtin::ObjectToString => Type::String_(),
            builtin::PromiseAll => Type::Receiver(),
            builtin::PromisePrototypeThen => Type::Receiver(),
            builtin::PromiseRace => Type::Receiver(),
            builtin::PromiseReject => Type::Receiver(),
            builtin::PromiseResolveTrampoline => Type::Receiver(),
            // RegExp functions.
            builtin::RegExpPrototypeCompile => Type::OtherObject(),
            builtin::RegExpPrototypeExec => Type::Union(Type::Array(), Type::Null(), Typer::zone(t)),
            builtin::RegExpPrototypeTest => Type::Boolean(),
            builtin::RegExpPrototypeToString => Type::String_(),
            // Function functions.
            builtin::FunctionPrototypeBind => Type::BoundFunction(),
            builtin::FunctionPrototypeHasInstance => Type::Boolean(),
            // Global functions.
            builtin::GlobalDecodeURI
            | builtin::GlobalDecodeURIComponent
            | builtin::GlobalEncodeURI
            | builtin::GlobalEncodeURIComponent
            | builtin::GlobalEscape
            | builtin::GlobalUnescape => Type::String_(),
            builtin::GlobalIsFinite | builtin::GlobalIsNaN => Type::Boolean(),
            // Map functions.
            builtin::MapPrototypeClear | builtin::MapPrototypeForEach => Type::Undefined(),
            builtin::MapPrototypeDelete | builtin::MapPrototypeHas => Type::Boolean(),
            builtin::MapPrototypeEntries
            | builtin::MapPrototypeKeys
            | builtin::MapPrototypeSet
            | builtin::MapPrototypeValues => Type::OtherObject(),
            // Set functions.
            builtin::SetPrototypeAdd | builtin::SetPrototypeEntries | builtin::SetPrototypeValues => {
                Type::OtherObject()
            }
            builtin::SetPrototypeClear | builtin::SetPrototypeForEach => Type::Undefined(),
            builtin::SetPrototypeDelete | builtin::SetPrototypeHas => Type::Boolean(),
            // WeakMap functions.
            builtin::WeakMapPrototypeDelete | builtin::WeakMapPrototypeHas => Type::Boolean(),
            builtin::WeakMapPrototypeSet => Type::OtherObject(),
            // WeakSet functions.
            builtin::WeakSetPrototypeAdd => Type::OtherObject(),
            builtin::WeakSetPrototypeDelete | builtin::WeakSetPrototypeHas => Type::Boolean(),
            _ => Type::NonInternal(),
        }
    }

    pub unsafe fn JSCallTyper_plain(p0: usize, p1: *mut Typer) -> Type { Self::JSCallTyper(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn TypeJSCallForwardVarargs(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::JSCallTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSCall(this: *mut Self, node: *mut Node) -> Type {
        // TODO(bmeurer): We could infer better types if we wouldn't ignore the
        // argument types for the JSCallTyper above.
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::JSCallTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSCallWithArrayLike(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::JSCallTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSCallWithSpread(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::JSCallTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeJSCallRuntime(this: *mut Self, node: *mut Node) -> Type {
        match (*CallRuntimeParametersOf(Node::op(node))).id() {
            Runtime::kInlineCreateIterResultObject | Runtime::kInlineGeneratorYieldResult => {
                return Type::OtherObject();
            }
            Runtime::kHasInPrototypeChain => return Type::Boolean(),
            _ => {}
        }
        // TODO(turbofan): This should be Type::NonInternal(), but unfortunately we
        // have a few weird runtime calls that return the hole or even FixedArrays;
        // change this once those weird runtime calls have been removed.
        Type::Any()
    }

    #[inline]
    pub unsafe fn TypeJSDetachContextCell(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSForInEnumerate(this: *mut Self, node: *mut Node) -> Type { Type::OtherInternal() }

    #[inline]
    pub unsafe fn TypeJSForInNext(this: *mut Self, node: *mut Node) -> Type {
        Type::Union(Type::String_(), Type::Undefined(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeJSForInPrepare(this: *mut Self, node: *mut Node) -> Type {
        const { assert!(BitField_i32_0_10::base_kMax_acc10 <= FixedArray::kMaxLength) };
        let cache_type = Type::Union(Type::SignedSmall(), Type::OtherInternal(), Self::zone(this));
        let cache_array = Type::OtherInternal();
        let cache_length = (*(*(*this).typer_).cache_).kFixedArrayLengthType;
        Type::Tuple_Type(cache_type, cache_array, cache_length, Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeJSForOfNext(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeJSLoadMessage(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeJSStoreMessage(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSLoadModule(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeJSStoreModule(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSGetImportMeta(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeJSGeneratorStore(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeJSGeneratorRestoreContinuation(this: *mut Self, node: *mut Node) -> Type { Type::SignedSmall() }

    #[inline]
    pub unsafe fn TypeJSGeneratorRestoreContextNoCell(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeJSGeneratorRestoreRegister(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeJSGeneratorRestoreInputOrDebugPos(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeJSStackCheck(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeJSDebugger(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeJSAsyncFunctionAwait(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSAsyncFunctionEnter(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSAsyncFunctionReject(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSAsyncFunctionResolve(this: *mut Self, node: *mut Node) -> Type { Type::OtherObject() }

    #[inline]
    pub unsafe fn TypeJSFulfillPromise(this: *mut Self, node: *mut Node) -> Type { Type::Undefined() }

    #[inline]
    pub unsafe fn TypeJSPerformPromiseThen(this: *mut Self, node: *mut Node) -> Type { Type::Receiver() }

    #[inline]
    pub unsafe fn TypeJSPromiseResolve(this: *mut Self, node: *mut Node) -> Type { Type::Receiver() }

    #[inline]
    pub unsafe fn TypeJSRejectPromise(this: *mut Self, node: *mut Node) -> Type { Type::Undefined() }

    #[inline]
    pub unsafe fn TypeJSResolvePromise(this: *mut Self, node: *mut Node) -> Type { Type::Undefined() }

    // Simplified operators.

    #[inline]
    pub unsafe fn TypeBooleanNot(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    pub unsafe fn NumberEqualTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::JSEqualTyper(Self::ToNumber(lhs, t), Self::ToNumber(rhs, t), t)
    }

    pub unsafe fn NumberEqualTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberEqualTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn NumberLessThanTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::FalsifyUndefined(Self::NumberCompareTyper(Self::ToNumber(lhs, t), Self::ToNumber(rhs, t), t), t)
    }

    pub unsafe fn NumberLessThanTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberLessThanTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn NumberLessThanOrEqualTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::FalsifyUndefined(
            Self::Invert(Self::JSCompareTyper(Self::ToNumber(rhs, t), Self::ToNumber(lhs, t), t), t),
            t,
        )
    }

    pub unsafe fn NumberLessThanOrEqualTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::NumberLessThanOrEqualTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn BigIntCompareTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        if lhs.IsNone() || rhs.IsNone() {
            return Type::None_();
        }
        Type::Boolean()
    }

    pub unsafe fn BigIntCompareTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::BigIntCompareTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn TypeNumberEqual(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::NumberEqualTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberLessThan(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::NumberLessThanTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberLessThanOrEqual(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::NumberLessThanOrEqualTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberEqual(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::NumberEqualTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberLessThan(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::NumberLessThanTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeNumberLessThanOrEqual(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::NumberLessThanOrEqualTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntEqual(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::BigIntCompareTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntLessThan(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::BigIntCompareTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeBigIntLessThanOrEqual(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::BigIntCompareTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntEqual(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::BigIntCompareTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntLessThan(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::BigIntCompareTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeSpeculativeBigIntLessThanOrEqual(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::BigIntCompareTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeStringConcat(this: *mut Self, node: *mut Node) -> Type { Type::String_() }

    #[inline]
    pub unsafe fn TypeStringToNumber(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ToNumber_plain))
    }

    #[inline]
    pub unsafe fn TypePlainPrimitiveToNumber(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ToNumber_plain))
    }

    #[inline]
    pub unsafe fn TypePlainPrimitiveToWord32(this: *mut Self, node: *mut Node) -> Type { Type::Integral32() }

    #[inline]
    pub unsafe fn TypePlainPrimitiveToFloat64(this: *mut Self, node: *mut Node) -> Type { Type::Number() }

    pub unsafe fn ReferenceEqualTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        if lhs.IsHeapConstant() && Type::Is(&raw const rhs, lhs) {
            return (*t).singleton_true_;
        }
        Type::Boolean()
    }

    pub unsafe fn ReferenceEqualTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::ReferenceEqualTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn TypeReferenceEqual(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::ReferenceEqualTyper_plain))
    }

    pub unsafe fn SameValueTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SameValue(Typer::operation_typer(t), lhs, rhs)
    }

    pub unsafe fn SameValueTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SameValueTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn SameValueNumbersOnlyTyper(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::SameValueNumbersOnly(Typer::operation_typer(t), lhs, rhs)
    }

    pub unsafe fn SameValueNumbersOnlyTyper_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::SameValueNumbersOnlyTyper(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn TypeSameValue(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::SameValueTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeSameValueNumbersOnly(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeBinaryOp(this, node, Some(Self::SameValueNumbersOnlyTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberSameValue(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeStringEqual(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeStringLessThan(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeStringLessThanOrEqual(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeStringOrOddballStrictEqual(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    pub unsafe fn StringFromSingleCharCodeTyper_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::StringFromSingleCharCodeTyper(rt::same_bytes(p0), p1)
    }

    pub unsafe fn StringFromSingleCharCodeTyper(type_: Type, t: *mut Typer) -> Type { Type::String_() }

    pub unsafe fn StringFromSingleCodePointTyper_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::StringFromSingleCodePointTyper(rt::same_bytes(p0), p1)
    }

    pub unsafe fn StringFromSingleCodePointTyper(type_: Type, t: *mut Typer) -> Type { Type::String_() }

    #[inline]
    pub unsafe fn TypeStringToLowerCaseIntl(this: *mut Self, node: *mut Node) -> Type { Type::String_() }

    #[inline]
    pub unsafe fn TypeStringToUpperCaseIntl(this: *mut Self, node: *mut Node) -> Type { Type::String_() }

    #[inline]
    pub unsafe fn TypeStringLocaleCompareIntl(this: *mut Self, node: *mut Node) -> Type {
        // ECMA-402 only requires negative/zero/positive; the tighter type
        // relies on V8's implementation always returning ICU's UCollationResult
        // enum {-1, 0, 1}. See DCHECKs in builtins-intl.cc.
        (*(*(*this).typer_).cache_).kMinusOneOrZeroOrOne
    }

    #[inline]
    pub unsafe fn TypeStringCharCodeAt(this: *mut Self, node: *mut Node) -> Type { (*(*(*this).typer_).cache_).kUint16 }

    #[inline]
    pub unsafe fn TypeStringCodePointAt(this: *mut Self, node: *mut Node) -> Type {
        Type::Range_f64(0.0, String_::kMaxCodePoint as f64, Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeStringFromSingleCharCode(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::StringFromSingleCharCodeTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeStringFromSingleCodePoint(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::StringFromSingleCodePointTyper_plain))
    }

    #[inline]
    pub unsafe fn TypeStringFromCodePointAt(this: *mut Self, node: *mut Node) -> Type { Type::String_() }

    #[inline]
    pub unsafe fn TypeStringIndexOf(this: *mut Self, node: *mut Node) -> Type {
        Type::Range_f64(-1.0, String_::kMaxLength as f64, Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeStringLength(this: *mut Self, node: *mut Node) -> Type {
        (*(*(*this).typer_).cache_).kStringLengthType
    }

    #[inline]
    pub unsafe fn TypeStringWrapperLength(this: *mut Self, node: *mut Node) -> Type {
        (*(*(*this).typer_).cache_).kStringLengthType
    }

    #[inline]
    pub unsafe fn TypeStringSubstring(this: *mut Self, node: *mut Node) -> Type { Type::String_() }

    #[inline]
    pub unsafe fn TypeCheckBounds(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::CheckBounds(
            &raw mut (*(*this).typer_).operation_typer_,
            Self::Operand(this, node, 0),
            Self::Operand(this, node, 1),
        )
    }

    #[inline]
    pub unsafe fn TypeCheckHeapObject(this: *mut Self, node: *mut Node) -> Type {
        let type_ = Self::Operand(this, node, 0);
        type_
    }

    #[inline]
    pub unsafe fn TypeCheckIf(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeCheckInternalizedString(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::Operand(this, node, 0);
        Type::Intersect(arg, Type::InternalizedString(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeCheckMaps(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeCheckHomomorphic(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeCompareMaps(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeCheckNumber(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::CheckNumber(&raw mut (*(*this).typer_).operation_typer_, Self::Operand(this, node, 0))
    }

    #[inline]
    pub unsafe fn TypeCheckNumberOrUndefined(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::CheckNumberOrUndefined(
            &raw mut (*(*this).typer_).operation_typer_,
            Self::Operand(this, node, 0),
        )
    }

    #[inline]
    pub unsafe fn TypeCheckNumberFitsInt32(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::CheckNumberFitsInt32(&raw mut (*(*this).typer_).operation_typer_, Self::Operand(this, node, 0))
    }

    #[inline]
    pub unsafe fn TypeCheckReceiver(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::Operand(this, node, 0);
        Type::Intersect(arg, Type::Receiver(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeCheckReceiverOrNullOrUndefined(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::Operand(this, node, 0);
        Type::Intersect(arg, Type::ReceiverOrNullOrUndefined(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeCheckSmi(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::Operand(this, node, 0);
        Type::Intersect(arg, Type::SignedSmall(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeCheckString(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::Operand(this, node, 0);
        Type::Intersect(arg, Type::String_(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeCheckStringOrStringWrapper(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::Operand(this, node, 0);
        Type::Intersect(arg, Type::StringOrStringWrapper(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeCheckStringOrOddball(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::Operand(this, node, 0);
        Type::Intersect(arg, Type::StringOrOddball(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeCheckSymbol(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::Operand(this, node, 0);
        Type::Intersect(arg, Type::Symbol(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeCheckFloat64Hole(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::CheckFloat64Hole(&raw mut (*(*this).typer_).operation_typer_, Self::Operand(this, node, 0))
    }

    #[inline]
    pub unsafe fn TypeChangeFloat64HoleToTagged(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::CheckFloat64Hole(&raw mut (*(*this).typer_).operation_typer_, Self::Operand(this, node, 0))
    }

    #[inline]
    pub unsafe fn TypeChangeFloat64OrUndefinedOrHoleToTagged(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::Operand(this, node, 0);
        Type::Intersect(arg, Type::NumberOrUndefinedOrHole(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeCheckNotTaggedHole(this: *mut Self, node: *mut Node) -> Type {
        let mut type_ = Self::Operand(this, node, 0);
        type_ = Type::Intersect(type_, Type::NonInternal(), Self::zone(this));
        type_
    }

    #[inline]
    pub unsafe fn TypeCheckClosure(this: *mut Self, node: *mut Node) -> Type {
        let cell = MakeRef_FeedbackCell(Typer::broker((*this).typer_), FeedbackCellOf(Node::op(node)));
        let shared = FeedbackCellRef::shared_function_info(&raw const cell, Self::broker(this));
        if !shared.has_value() {
            return Type::Function();
        }
        if IsClassConstructor(SharedFunctionInfoRef::kind(
            OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                &mut shared.compiler_op_arrow_const_f554e(),
            ),
        )) {
            Type::ClassConstructor()
        } else {
            Type::CallableFunction()
        }
    }

    #[inline]
    pub unsafe fn TypeConvertReceiver(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::Operand(this, node, 0);
        OperationTyper::ConvertReceiver(&raw mut (*(*this).typer_).operation_typer_, arg)
    }

    #[inline]
    pub unsafe fn TypeConvertTaggedHoleToUndefined(this: *mut Self, node: *mut Node) -> Type {
        let type_ = Self::Operand(this, node, 0);
        OperationTyper::ConvertTaggedHoleToUndefined(Typer::operation_typer((*this).typer_), type_)
    }

    #[inline]
    pub unsafe fn TypeCheckEqualsInternalizedString(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeCheckEqualsSymbol(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeAllocate(this: *mut Self, node: *mut Node) -> Type { AllocateTypeOf(Node::op(node)) }

    #[inline]
    pub unsafe fn TypeAllocateRaw(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeLoadFieldByIndex(this: *mut Self, node: *mut Node) -> Type { Type::NonInternal() }

    #[inline]
    pub unsafe fn TypeLoadDictionaryField(this: *mut Self, node: *mut Node) -> Type { Type::NonInternal() }

    #[inline]
    pub unsafe fn TypeLoadField(this: *mut Self, node: *mut Node) -> Type { (*FieldAccessOf(Node::op(node))).type_ }

    #[inline]
    pub unsafe fn TypeLoadMessage(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeLoadElement(this: *mut Self, node: *mut Node) -> Type { (*ElementAccessOf(Node::op(node))).type_ }

    #[inline]
    pub unsafe fn TypeLoadStackArgument(this: *mut Self, node: *mut Node) -> Type { Type::NonInternal() }

    #[inline]
    pub unsafe fn TypeLoadFromObject(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeLoadImmutableFromObject(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeLoadTypedElement(this: *mut Self, node: *mut Node) -> Type {
        match ExternalArrayTypeOf(Node::op(node)) {
            kExternalUint8Array => return (*(*(*this).typer_).cache_).kUint8,
            kExternalInt8Array => return (*(*(*this).typer_).cache_).kInt8,
            kExternalUint16Array => return (*(*(*this).typer_).cache_).kUint16,
            kExternalInt16Array => return (*(*(*this).typer_).cache_).kInt16,
            kExternalUint32Array => return (*(*(*this).typer_).cache_).kUint32,
            kExternalInt32Array => return (*(*(*this).typer_).cache_).kInt32,
            kExternalBigUint64Array => return (*(*(*this).typer_).cache_).kBigUint64,
            kExternalBigInt64Array => return (*(*(*this).typer_).cache_).kBigInt64,
            kExternalUint8ClampedArray => return (*(*(*this).typer_).cache_).kUint8Clamped,
            kExternalFloat32Array => return (*(*(*this).typer_).cache_).kFloat32,
            kExternalFloat64Array => return (*(*(*this).typer_).cache_).kFloat64,
            kExternalFloat16Array => return (*(*(*this).typer_).cache_).kFloat16,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeLoadDataViewElement(this: *mut Self, node: *mut Node) -> Type {
        match ExternalArrayTypeOf(Node::op(node)) {
            kExternalUint8Array => return (*(*(*this).typer_).cache_).kUint8,
            kExternalInt8Array => return (*(*(*this).typer_).cache_).kInt8,
            kExternalUint16Array => return (*(*(*this).typer_).cache_).kUint16,
            kExternalInt16Array => return (*(*(*this).typer_).cache_).kInt16,
            kExternalUint32Array => return (*(*(*this).typer_).cache_).kUint32,
            kExternalInt32Array => return (*(*(*this).typer_).cache_).kInt32,
            kExternalBigUint64Array => return (*(*(*this).typer_).cache_).kBigUint64,
            kExternalBigInt64Array => return (*(*(*this).typer_).cache_).kBigInt64,
            kExternalUint8ClampedArray => return (*(*(*this).typer_).cache_).kUint8Clamped,
            kExternalFloat32Array => return (*(*(*this).typer_).cache_).kFloat32,
            kExternalFloat64Array => return (*(*(*this).typer_).cache_).kFloat64,
            kExternalFloat16Array => return (*(*(*this).typer_).cache_).kFloat16,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeStoreField(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeStoreMessage(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeStoreElement(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeStoreToObject(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeInitializeImmutableInObject(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeTransitionAndStoreElement(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeTransitionAndStoreNumberElement(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeTransitionAndStoreNonNumberElement(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeStoreSignedSmallElement(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeStoreTypedElement(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeStoreDataViewElement(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeObjectIsArrayBufferView(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsArrayBufferView_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsBigInt(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsBigInt_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsCallable(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsCallable_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsConstructor(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsConstructor_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsDetectableCallable(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsDetectableCallable_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsMinusZero(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsMinusZero_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberIsMinusZero(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::NumberIsMinusZero_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberIsFloat64Hole(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeNumberIsFinite(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeObjectIsFiniteNumber(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeNumberIsInteger(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeObjectIsSafeInteger(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeNumberIsSafeInteger(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeObjectIsInteger(this: *mut Self, node: *mut Node) -> Type { Type::Boolean() }

    #[inline]
    pub unsafe fn TypeObjectIsNaN(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsNaN_plain))
    }

    #[inline]
    pub unsafe fn TypeNumberIsNaN(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::NumberIsNaN_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsNonCallable(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsNonCallable_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsNumber(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsNumber_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsReceiver(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsReceiver_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsSmi(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsSmi_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsString(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsString_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsSymbol(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsSymbol_plain))
    }

    #[inline]
    pub unsafe fn TypeObjectIsUndetectable(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeUnaryOp_Node_ptr(this, node, Some(Self::ObjectIsUndetectable_plain))
    }

    #[inline]
    pub unsafe fn TypeArgumentsLength(this: *mut Self, node: *mut Node) -> Type {
        (*TypeCache::Get()).kArgumentsLengthType
    }

    #[inline]
    pub unsafe fn TypeRestLength(this: *mut Self, node: *mut Node) -> Type { (*TypeCache::Get()).kArgumentsLengthType }

    #[inline]
    pub unsafe fn TypeTypedArrayLength(this: *mut Self, node: *mut Node) -> Type {
        (*(*(*this).typer_).cache_).kJSTypedArrayLengthType
    }

    #[inline]
    pub unsafe fn TypeNewDoubleElements(this: *mut Self, node: *mut Node) -> Type { Type::OtherInternal() }

    #[inline]
    pub unsafe fn TypeNewSmiOrObjectElements(this: *mut Self, node: *mut Node) -> Type { Type::OtherInternal() }

    #[inline]
    pub unsafe fn TypeNewArgumentsElements(this: *mut Self, node: *mut Node) -> Type { Type::OtherInternal() }

    #[inline]
    pub unsafe fn TypeNewConsString(this: *mut Self, node: *mut Node) -> Type { Type::String_() }

    #[inline]
    pub unsafe fn TypeFindOrderedHashMapEntry(this: *mut Self, node: *mut Node) -> Type {
        Type::Range_f64(-1.0, FixedArray::kMaxLength as f64, Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeFindOrderedHashMapEntryForInt32Key(this: *mut Self, node: *mut Node) -> Type {
        Type::Range_f64(-1.0, FixedArray::kMaxLength as f64, Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeFindOrderedHashSetEntry(this: *mut Self, node: *mut Node) -> Type {
        Type::Range_f64(-1.0, FixedArray::kMaxLength as f64, Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeWeakCollectionGet(this: *mut Self, node: *mut Node) -> Type { Type::Any() }

    #[inline]
    pub unsafe fn TypeRuntimeAbort(this: *mut Self, node: *mut Node) -> Type {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeAssertType(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeVerifyType(this: *mut Self, node: *mut Node) -> Type { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn TypeCheckTurboshaftTypeOf(this: *mut Self, node: *mut Node) -> Type {
        Self::TypeOrNone(this, Node::InputAt(node, 0))
    }

    // Heap constants.

    pub unsafe fn TypeConstant(this: *mut Self, value: Handle<Object>) -> Type {
        Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(Typer::broker((*this).typer_), value, Self::zone(this))
    }

    #[inline]
    pub unsafe fn TypeJSGetIterator(this: *mut Self, node: *mut Node) -> Type { Type::Any() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Typer {
    pub flags_: Flags<u8>,
    pub graph_: *mut TFGraph,
    pub decorator_: *mut Typer_Decorator,
    pub cache_: *const TypeCache,
    pub broker_: *mut JSHeapBroker,
    pub operation_typer_: OperationTyper,
    pub tick_counter_: *mut TickCounter,
    pub singleton_false_: Type,
    pub singleton_true_: Type,
}

impl rt::Destroy for Typer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Typer) { Typer::dtor(this) }
}

pub type Typer_Flag = u8;
impl Typer {
    pub const kNoFlags: Typer_Flag = 0;
    /// Parameter this is an Object.
    pub const kThisIsReceiver: Typer_Flag = 1 << 0;
    /// Parameter new.target is an Object.
    pub const kNewTargetIsReceiver: Typer_Flag = 1 << 1;

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<u8> { (*this).flags_ }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }

    #[inline]
    pub unsafe fn operation_typer(this: *mut Self) -> *mut OperationTyper { &raw mut (*this).operation_typer_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }
}
