// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-typer.cc, src/compiler/turbofan-typer.h

use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::{CFunctionInfo, Int64Representation, c_type_info_type};
use crate::lib::map;
use crate::lib::iomanip::{__iom_t5, setprecision_2};
use crate::lib::map::{MapInductionVariable, __map_const_iterator};
use crate::lib::ostream::{basic_ostream, shl, shl_2, shl_3, shl_stdout_stream};
use crate::lib::set::SetU32ZoneAllocator;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::tree::{
    TreeConstIteratorI32ValueTypeInductionVariable, TreeNodeInductionVariable, __tree_node_2, ne_tree_const_iterator,
};
use crate::lib::vector::VectorWasmFunction;
use crate::src::base::bit_field::BitFieldI32_0_10;
use crate::src::base::flags::{Flags, FlagsFooEnum, bitand_4, bitor_2};
use crate::src::base::logging::{check, fatal_2, unreachable};
use crate::src::codegen::signature::Signature;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{
    CreateArgumentsType, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY,
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY, MAX_SAFE_INTEGER,
    MAX_UINT16,
};
use crate::src::compiler::common_operator::{
    ExitMachineGraphParameters, StartNode, exit_machine_graph_parameters_of, heap_constant_of, osr_value_index_of,
    parameter_index_of, projection_index_of,
};
use crate::src::compiler::graph_reducer::{GraphReducer, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, FeedbackCellRef, HeapObjectRef, JSFunctionRef, MapRef, ObjectRef, SharedFunctionInfoRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_operator::{
    JSCreateClosureNode, JSWasmCallNode, JSWasmCallParameters, call_runtime_parameters_of, context_access_of,
    create_arguments_type_of, js_wasm_call_parameters_of,
};
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::loop_variable_optimizer::{
    ArithmeticType, ConstraintKind, InductionVariable, InductionVariableBound, LoopVariableOptimizer,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::{OpEqualToF64, OpHashF64, Operator, op_parameter};
use crate::src::compiler::simplified_operator::{
    FastApiCallParameters, allocate_type_of, element_access_of, external_array_type_of, fast_api_call_parameters_of,
    feedback_cell_of, field_access_of,
};
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::is_class_constructor;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneSetU32, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Typer {
    pub flags: Flags<TyperFlag, u8>,
    pub graph: *mut TFGraph,
    pub decorator: *mut TyperDecorator,
    pub cache: *const TypeCache,
    pub broker: *mut JSHeapBroker,
    pub operation_typer: OperationTyper,
    pub tick_counter: *mut TickCounter,
    pub singleton_false: Type,
    pub singleton_true: Type,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TyperFlag {
    NoFlags = 0,
    /// Parameter this is an Object.
    ThisIsReceiver = 1 << 0,
    /// Parameter new.target is an Object.
    NewTargetIsReceiver = 1 << 1,
}

impl Typer {
    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<TyperFlag, u8> { (*this).flags }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }

    #[inline]
    pub unsafe fn operation_typer(this: *mut Self) -> *mut OperationTyper { &raw mut (*this).operation_typer }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }
}

impl rt::Destroy for Typer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Typer) { Typer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperDecorator {
    pub base: GraphDecorator,
    pub typer: *mut Typer,
}

impl TyperDecorator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphDecorator::destroy(this as *mut GraphDecorator); }

    #[inline]
    pub unsafe fn new(typer: *mut Typer) -> Self {
        let mut this = Self { base: GraphDecorator::new(), typer };
        this.base.vptr = &raw const TYPER_DECORATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperDecoratorVtable {
    pub destroy: unsafe fn(*mut TyperDecorator),
    pub delete: unsafe fn(*mut TyperDecorator),
    pub decorate: unsafe fn(*mut TyperDecorator, *mut Node),
}

pub static TYPER_DECORATOR_VTABLE: rt::Const<(rt::VTable<TyperDecoratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperDecoratorVtable {
        destroy: TyperDecorator::destroy,
        delete: |p0| unsafe {
            TyperDecorator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TyperDecorator>());
        },
        decorate: TyperDecorator::decorate,
    },
},));

impl Typer {
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        flags: Flags<TyperFlag, u8>,
        graph: *mut TFGraph,
        tick_counter: *mut TickCounter,
    ) {
        (*this).flags = flags;
        (*this).graph = graph;
        (*this).decorator = std::ptr::null_mut::<TyperDecorator>();
        (*this).cache = TypeCache::get();
        (*this).broker = broker;
        OperationTyper::construct(&raw mut (*this).operation_typer, broker, Self::zone(this));
        (*this).tick_counter = tick_counter;
        (*this).singleton_false = Type::new();
        (*this).singleton_true = Type::new();
        (*this).singleton_false = OperationTyper::singleton_false(&raw const (*this).operation_typer);
        (*this).singleton_true = OperationTyper::singleton_true(&raw const (*this).operation_typer);
        (*this).decorator = Zone::make::<TyperDecorator>(Self::zone(this), TyperDecorator::new(this));
        TFGraph::add_decorator((*this).graph, (*this).decorator as *mut GraphDecorator);
    }

    pub unsafe fn destroy(this: *mut Self) {
        TFGraph::remove_decorator((*this).graph, (*this).decorator as *mut GraphDecorator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperVisitor {
    pub base: Reducer,
    pub typer: *mut Typer,
    pub induction_vars: *mut LoopVariableOptimizer,
    pub weakened_nodes: ZoneSetU32,
}

impl TyperVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPER_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        ZoneSetU32::destroy_2(&raw mut (*this).weakened_nodes);
        Reducer::destroy(this as *mut Reducer);
    }
}

pub type VisitorComparisonOutcomeFlags = u32;
impl TyperVisitor {
    pub const COMPARISON_TRUE: VisitorComparisonOutcomeFlags = 1;
    pub const COMPARISON_FALSE: VisitorComparisonOutcomeFlags = 2;
    pub const COMPARISON_UNDEFINED: VisitorComparisonOutcomeFlags = 4;

    #[inline]
    pub unsafe fn construct(this: *mut Self, typer: *mut Typer, induction_vars: *mut LoopVariableOptimizer) {
        *(this as *mut Reducer) = Reducer::new();
        (*this).base.vptr = &raw const TYPER_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).typer = typer;
        (*this).induction_vars = induction_vars;
        ZoneSetU32::construct(&raw mut (*this).weakened_nodes, Typer::zone(typer));
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"Typer".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if Operator::value_output_count(Node::op(node)) == 0 {
            return Reducer::no_change();
        }
        Self::update_type(this, node, Self::type_node(this, node))
    }

    #[inline]
    pub unsafe fn type_node(this: *mut Self, node: *mut Node) -> Type {
        match Node::opcode(node) {
            IrOpcodeValue::JSDecrement => Self::type_js_decrement(this, Self::operand(this, node, 0)),
            IrOpcodeValue::JSIncrement => Self::type_js_increment(this, Self::operand(this, node, 0)),
            IrOpcodeValue::JSBitwiseNot => Self::type_js_bitwise_not(this, Self::operand(this, node, 0)),
            IrOpcodeValue::JSNegate => Self::type_js_negate(this, Self::operand(this, node, 0)),
            IrOpcodeValue::JSToLength => Self::type_js_to_length(this, Self::operand(this, node, 0)),
            IrOpcodeValue::JSToName => Self::type_js_to_name(this, Self::operand(this, node, 0)),
            IrOpcodeValue::JSToNumber => Self::type_js_to_number(this, Self::operand(this, node, 0)),
            IrOpcodeValue::JSToNumberConvertBigInt => {
                Self::type_js_to_number_convert_bigint(this, Self::operand(this, node, 0))
            }
            IrOpcodeValue::JSToBigInt => Self::type_js_to_bigint(this, Self::operand(this, node, 0)),
            IrOpcodeValue::JSToBigIntConvertNumber => {
                Self::type_js_to_bigint_convert_number(this, Self::operand(this, node, 0))
            }
            IrOpcodeValue::JSToNumeric => Self::type_js_to_numeric(this, Self::operand(this, node, 0)),
            IrOpcodeValue::JSToObject => Self::type_js_to_object(this, Self::operand(this, node, 0)),
            IrOpcodeValue::JSToString => Self::type_js_to_string(this, Self::operand(this, node, 0)),
            IrOpcodeValue::JSParseInt => Self::type_js_parse_int(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberAbs => Self::type_number_abs(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberAcos => Self::type_number_acos(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberAcosh => Self::type_number_acosh(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberAsin => Self::type_number_asin(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberAsinh => Self::type_number_asinh(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberAtan => Self::type_number_atan(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberAtanh => Self::type_number_atanh(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberCbrt => Self::type_number_cbrt(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberCeil => Self::type_number_ceil(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberClz32 => Self::type_number_clz32(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberCos => Self::type_number_cos(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberCosh => Self::type_number_cosh(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberExp => Self::type_number_exp(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberExpm1 => Self::type_number_expm1(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberFloor => Self::type_number_floor(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberFround => Self::type_number_fround(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberLog => Self::type_number_log(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberLog1p => Self::type_number_log1p(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberLog2 => Self::type_number_log2(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberLog10 => Self::type_number_log10(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberRound => Self::type_number_round(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberSign => Self::type_number_sign(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberSin => Self::type_number_sin(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberSinh => Self::type_number_sinh(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberSqrt => Self::type_number_sqrt(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberTan => Self::type_number_tan(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberTanh => Self::type_number_tanh(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberTrunc => Self::type_number_trunc(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberToBoolean => Self::type_number_to_boolean(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberToInt32 => Self::type_number_to_int32(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberToString => Self::type_number_to_string(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberToUint32 => Self::type_number_to_uint32(this, Self::operand(this, node, 0)),
            IrOpcodeValue::NumberToUint8Clamped => {
                Self::type_number_to_uint8_clamped(this, Self::operand(this, node, 0))
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                Self::type_integral32_or_minus_zero_to_bigint(this, Self::operand(this, node, 0))
            }
            IrOpcodeValue::NumberSilenceNaN => Self::type_number_silence_nan(this, Self::operand(this, node, 0)),
            IrOpcodeValue::BigIntNegate => Self::type_bigint_negate(this, Self::operand(this, node, 0)),
            IrOpcodeValue::CheckBigInt => Self::type_check_bigint(this, Self::operand(this, node, 0)),
            IrOpcodeValue::CheckedBigIntToBigInt64 => {
                Self::type_checked_bigint_to_bigint64(this, Self::operand(this, node, 0))
            }
            IrOpcodeValue::SpeculativeToNumber => Self::type_speculative_to_number(this, Self::operand(this, node, 0)),
            IrOpcodeValue::SpeculativeBigIntAsIntN => {
                Self::type_speculative_bigint_as_int_n(this, Self::operand(this, node, 0))
            }
            IrOpcodeValue::SpeculativeBigIntAsUintN => {
                Self::type_speculative_bigint_as_uint_n(this, Self::operand(this, node, 0))
            }
            IrOpcodeValue::SpeculativeBigIntNegate => {
                Self::type_speculative_bigint_negate(this, Self::operand(this, node, 0))
            }
            IrOpcodeValue::SpeculativeToBigInt => Self::type_speculative_to_bigint(this, Self::operand(this, node, 0)),
            IrOpcodeValue::ChangeUint32ToUint64 => {
                Self::type_change_uint32_to_uint64(this, Self::operand(this, node, 0))
            }
            IrOpcodeValue::JSEqual => {
                Self::type_js_equal(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSStrictEqual => {
                Self::type_js_strict_equal(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSLessThan => {
                Self::type_js_less_than(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSGreaterThan => {
                Self::type_js_greater_than(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSLessThanOrEqual => {
                Self::type_js_less_than_or_equal(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSGreaterThanOrEqual => {
                Self::type_js_greater_than_or_equal(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSBitwiseOr => {
                Self::type_js_bitwise_or(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSBitwiseXor => {
                Self::type_js_bitwise_xor(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSBitwiseAnd => {
                Self::type_js_bitwise_and(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSShiftLeft => {
                Self::type_js_shift_left(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSShiftRight => {
                Self::type_js_shift_right(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSShiftRightLogical => {
                Self::type_js_shift_right_logical(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSAdd => Self::type_js_add(this, Self::operand(this, node, 0), Self::operand(this, node, 1)),
            IrOpcodeValue::JSSubtract => {
                Self::type_js_subtract(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSMultiply => {
                Self::type_js_multiply(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSDivide => {
                Self::type_js_divide(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSModulus => {
                Self::type_js_modulus(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSExponentiate => {
                Self::type_js_exponentiate(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSHasInPrototypeChain => {
                Self::type_js_has_in_prototype_chain(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSInstanceOf => {
                Self::type_js_instance_of(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::JSOrdinaryHasInstance => {
                Self::type_js_ordinary_has_instance(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberAdd => {
                Self::type_number_add(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberSubtract => {
                Self::type_number_subtract(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberMultiply => {
                Self::type_number_multiply(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberDivide => {
                Self::type_number_divide(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberModulus => {
                Self::type_number_modulus(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberBitwiseOr => {
                Self::type_number_bitwise_or(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberBitwiseXor => {
                Self::type_number_bitwise_xor(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberBitwiseAnd => {
                Self::type_number_bitwise_and(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberShiftLeft => {
                Self::type_number_shift_left(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberShiftRight => {
                Self::type_number_shift_right(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                Self::type_number_shift_right_logical(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberAtan2 => {
                Self::type_number_atan2(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberImul => {
                Self::type_number_imul(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberMax => {
                Self::type_number_max(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberMin => {
                Self::type_number_min(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::NumberPow => {
                Self::type_number_pow(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::BigIntAdd => {
                Self::type_bigint_add(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::BigIntSubtract => {
                Self::type_bigint_subtract(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::BigIntMultiply => {
                Self::type_bigint_multiply(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::BigIntDivide => {
                Self::type_bigint_divide(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::BigIntModulus => {
                Self::type_bigint_modulus(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::BigIntBitwiseAnd => {
                Self::type_bigint_bitwise_and(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::BigIntBitwiseOr => {
                Self::type_bigint_bitwise_or(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::BigIntBitwiseXor => {
                Self::type_bigint_bitwise_xor(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::BigIntShiftLeft => {
                Self::type_bigint_shift_left(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::BigIntShiftRight => {
                Self::type_bigint_shift_right(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeNumberAdd => {
                Self::type_speculative_number_add(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeNumberSubtract => {
                Self::type_speculative_number_subtract(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeNumberMultiply => {
                Self::type_speculative_number_multiply(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeNumberPow => {
                Self::type_speculative_number_pow(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeNumberDivide => {
                Self::type_speculative_number_divide(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                Self::type_speculative_number_modulus(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeNumberBitwiseAnd => Self::type_speculative_number_bitwise_and(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeNumberBitwiseOr => Self::type_speculative_number_bitwise_or(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeNumberBitwiseXor => Self::type_speculative_number_bitwise_xor(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeNumberShiftLeft => Self::type_speculative_number_shift_left(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeNumberShiftRight => Self::type_speculative_number_shift_right(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => Self::type_speculative_number_shift_right_logical(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd => Self::type_speculative_additive_safe_integer_add(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract => {
                Self::type_speculative_additive_safe_integer_subtract(
                    this,
                    Self::operand(this, node, 0),
                    Self::operand(this, node, 1),
                )
            }
            IrOpcodeValue::SpeculativeSmallIntegerAdd => Self::type_speculative_small_integer_add(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeSmallIntegerSubtract => Self::type_speculative_small_integer_subtract(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeBigIntAdd => {
                Self::type_speculative_bigint_add(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntSubtract => {
                Self::type_speculative_bigint_subtract(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntMultiply => {
                Self::type_speculative_bigint_multiply(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntDivide => {
                Self::type_speculative_bigint_divide(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntModulus => {
                Self::type_speculative_bigint_modulus(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd => Self::type_speculative_bigint_bitwise_and(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeBigIntBitwiseOr => Self::type_speculative_bigint_bitwise_or(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeBigIntBitwiseXor => Self::type_speculative_bigint_bitwise_xor(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeBigIntShiftLeft => Self::type_speculative_bigint_shift_left(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::SpeculativeBigIntShiftRight => Self::type_speculative_bigint_shift_right(
                this,
                Self::operand(this, node, 0),
                Self::operand(this, node, 1),
            ),
            IrOpcodeValue::Int32Add => {
                Self::type_int32_add(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Int32LessThanOrEqual => {
                Self::type_int32_less_than_or_equal(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Int64Add => {
                Self::type_int64_add(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Int32Sub => {
                Self::type_int32_sub(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Int64Sub => {
                Self::type_int64_sub(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Load => Self::type_load(this, Self::operand(this, node, 0), Self::operand(this, node, 1)),
            IrOpcodeValue::Uint32Div => {
                Self::type_uint32_div(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Uint64Div => {
                Self::type_uint64_div(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Uint32LessThan => {
                Self::type_uint32_less_than(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Uint32LessThanOrEqual => {
                Self::type_uint32_less_than_or_equal(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Uint64LessThan => {
                Self::type_uint64_less_than(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Uint64LessThanOrEqual => {
                Self::type_uint64_less_than_or_equal(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Word32And => {
                Self::type_word32_and(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Word32Equal => {
                Self::type_word32_equal(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Word32Or => {
                Self::type_word32_or(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Word32Shl => {
                Self::type_word32_shl(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Word32Shr => {
                Self::type_word32_shr(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Word64And => {
                Self::type_word64_and(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Word64Shl => {
                Self::type_word64_shl(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Word64Shr => {
                Self::type_word64_shr(this, Self::operand(this, node, 0), Self::operand(this, node, 1))
            }
            IrOpcodeValue::Start => Self::type_start(this, node),
            IrOpcodeValue::IfException => Self::type_if_exception(this, node),
            IrOpcodeValue::ExternalConstant => Self::type_external_constant(this, node),
            IrOpcodeValue::NumberConstant => Self::type_number_constant(this, node),
            IrOpcodeValue::PointerConstant => Self::type_pointer_constant(this, node),
            IrOpcodeValue::HeapConstant => Self::type_heap_constant(this, node),
            IrOpcodeValue::TrustedHeapConstant => Self::type_trusted_heap_constant(this, node),
            IrOpcodeValue::Int32Constant => Self::type_int32_constant(this, node),
            IrOpcodeValue::Int64Constant => Self::type_int64_constant(this, node),
            IrOpcodeValue::TaggedIndexConstant => Self::type_tagged_index_constant(this, node),
            IrOpcodeValue::Float32Constant => Self::type_float32_constant(this, node),
            IrOpcodeValue::Float64Constant => Self::type_float64_constant(this, node),
            IrOpcodeValue::CompressedHeapConstant => Self::type_compressed_heap_constant(this, node),
            IrOpcodeValue::RelocatableInt32Constant => Self::type_relocatable_int32_constant(this, node),
            IrOpcodeValue::RelocatableInt64Constant => Self::type_relocatable_int64_constant(this, node),
            IrOpcodeValue::Select => Self::type_select(this, node),
            IrOpcodeValue::Phi => Self::type_phi(this, node),
            IrOpcodeValue::EffectPhi => Self::type_effect_phi(this, node),
            IrOpcodeValue::InductionVariablePhi => Self::type_induction_variable_phi(this, node),
            IrOpcodeValue::Checkpoint => Self::type_checkpoint(this, node),
            IrOpcodeValue::BeginRegion => Self::type_begin_region(this, node),
            IrOpcodeValue::FinishRegion => Self::type_finish_region(this, node),
            IrOpcodeValue::FrameState => Self::type_frame_state(this, node),
            IrOpcodeValue::StateValues => Self::type_state_values(this, node),
            IrOpcodeValue::TypedStateValues => Self::type_typed_state_values(this, node),
            IrOpcodeValue::ArgumentsElementsState => Self::type_arguments_elements_state(this, node),
            IrOpcodeValue::ArgumentsLengthState => Self::type_arguments_length_state(this, node),
            IrOpcodeValue::ObjectState => Self::type_object_state(this, node),
            IrOpcodeValue::ObjectId => Self::type_object_id(this, node),
            IrOpcodeValue::TypedObjectState => Self::type_typed_object_state(this, node),
            IrOpcodeValue::Call => Self::type_call(this, node),
            IrOpcodeValue::Parameter => Self::type_parameter(this, node),
            IrOpcodeValue::OsrValue => Self::type_osr_value(this, node),
            IrOpcodeValue::LoopExit => Self::type_loop_exit(this, node),
            IrOpcodeValue::LoopExitValue => Self::type_loop_exit_value(this, node),
            IrOpcodeValue::LoopExitEffect => Self::type_loop_exit_effect(this, node),
            IrOpcodeValue::Projection => Self::type_projection(this, node),
            IrOpcodeValue::Retain => Self::type_retain(this, node),
            IrOpcodeValue::MapGuard => Self::type_map_guard(this, node),
            IrOpcodeValue::TypeGuard => Self::type_type_guard(this, node),
            IrOpcodeValue::EnterMachineGraph => Self::type_enter_machine_graph(this, node),
            IrOpcodeValue::ExitMachineGraph => Self::type_exit_machine_graph(this, node),
            IrOpcodeValue::Unreachable => Self::type_unreachable(this, node),
            IrOpcodeValue::DeadValue => Self::type_dead_value(this, node),
            IrOpcodeValue::Dead => Self::type_dead(this, node),
            IrOpcodeValue::Plug => Self::type_plug(this, node),
            IrOpcodeValue::SLVerifierHint => Self::type_sl_verifier_hint(this, node),
            IrOpcodeValue::MajorGCForCompilerTesting => Self::type_major_gc_for_compiler_testing(this, node),
            IrOpcodeValue::LoadTrustedPointer => Self::type_load_trusted_pointer(this, node),
            IrOpcodeValue::StaticAssert => Self::type_static_assert(this, node),
            IrOpcodeValue::NumberEqual => Self::type_number_equal(this, node),
            IrOpcodeValue::NumberLessThan => Self::type_number_less_than(this, node),
            IrOpcodeValue::NumberLessThanOrEqual => Self::type_number_less_than_or_equal(this, node),
            IrOpcodeValue::SpeculativeNumberEqual => Self::type_speculative_number_equal(this, node),
            IrOpcodeValue::SpeculativeNumberLessThan => Self::type_speculative_number_less_than(this, node),
            IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                Self::type_speculative_number_less_than_or_equal(this, node)
            }
            IrOpcodeValue::ReferenceEqual => Self::type_reference_equal(this, node),
            IrOpcodeValue::SameValue => Self::type_same_value(this, node),
            IrOpcodeValue::SameValueNumbersOnly => Self::type_same_value_numbers_only(this, node),
            IrOpcodeValue::NumberSameValue => Self::type_number_same_value(this, node),
            IrOpcodeValue::StringEqual => Self::type_string_equal(this, node),
            IrOpcodeValue::StringLessThan => Self::type_string_less_than(this, node),
            IrOpcodeValue::StringLessThanOrEqual => Self::type_string_less_than_or_equal(this, node),
            IrOpcodeValue::StringOrOddballStrictEqual => Self::type_string_or_oddball_strict_equal(this, node),
            IrOpcodeValue::BigIntEqual => Self::type_bigint_equal(this, node),
            IrOpcodeValue::BigIntLessThan => Self::type_bigint_less_than(this, node),
            IrOpcodeValue::BigIntLessThanOrEqual => Self::type_bigint_less_than_or_equal(this, node),
            IrOpcodeValue::SpeculativeBigIntEqual => Self::type_speculative_bigint_equal(this, node),
            IrOpcodeValue::SpeculativeBigIntLessThan => Self::type_speculative_bigint_less_than(this, node),
            IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => {
                Self::type_speculative_bigint_less_than_or_equal(this, node)
            }
            IrOpcodeValue::Allocate => Self::type_allocate(this, node),
            IrOpcodeValue::AllocateRaw => Self::type_allocate_raw(this, node),
            IrOpcodeValue::ArgumentsLength => Self::type_arguments_length(this, node),
            IrOpcodeValue::AssertType => Self::type_assert_type(this, node),
            IrOpcodeValue::BooleanNot => Self::type_boolean_not(this, node),
            IrOpcodeValue::ChangeFloat64HoleToTagged => Self::type_change_float64_hole_to_tagged(this, node),
            IrOpcodeValue::ChangeFloat64OrUndefinedOrHoleToTagged => {
                Self::type_change_float64_or_undefined_or_hole_to_tagged(this, node)
            }
            IrOpcodeValue::CheckBounds => Self::type_check_bounds(this, node),
            IrOpcodeValue::CheckClosure => Self::type_check_closure(this, node),
            IrOpcodeValue::CheckEqualsInternalizedString => Self::type_check_equals_internalized_string(this, node),
            IrOpcodeValue::CheckEqualsSymbol => Self::type_check_equals_symbol(this, node),
            IrOpcodeValue::CheckFloat64Hole => Self::type_check_float64_hole(this, node),
            IrOpcodeValue::CheckHeapObject => Self::type_check_heap_object(this, node),
            IrOpcodeValue::CheckIf => Self::type_check_if(this, node),
            IrOpcodeValue::CheckInternalizedString => Self::type_check_internalized_string(this, node),
            IrOpcodeValue::CheckMaps => Self::type_check_maps(this, node),
            IrOpcodeValue::CheckHomomorphic => Self::type_check_homomorphic(this, node),
            IrOpcodeValue::CheckNotTaggedHole => Self::type_check_not_tagged_hole(this, node),
            IrOpcodeValue::CheckNumber => Self::type_check_number(this, node),
            IrOpcodeValue::CheckNumberOrUndefined => Self::type_check_number_or_undefined(this, node),
            IrOpcodeValue::CheckNumberFitsInt32 => Self::type_check_number_fits_int32(this, node),
            IrOpcodeValue::CheckReceiver => Self::type_check_receiver(this, node),
            IrOpcodeValue::CheckReceiverOrNullOrUndefined => Self::type_check_receiver_or_null_or_undefined(this, node),
            IrOpcodeValue::CheckSmi => Self::type_check_smi(this, node),
            IrOpcodeValue::CheckString => Self::type_check_string(this, node),
            IrOpcodeValue::CheckStringOrStringWrapper => Self::type_check_string_or_string_wrapper(this, node),
            IrOpcodeValue::CheckStringOrOddball => Self::type_check_string_or_oddball(this, node),
            IrOpcodeValue::CheckSymbol => Self::type_check_symbol(this, node),
            IrOpcodeValue::CheckTurboshaftTypeOf => Self::type_check_turboshaft_type_of(this, node),
            IrOpcodeValue::CompareMaps => Self::type_compare_maps(this, node),
            IrOpcodeValue::ConvertReceiver => Self::type_convert_receiver(this, node),
            IrOpcodeValue::ConvertTaggedHoleToUndefined => Self::type_convert_tagged_hole_to_undefined(this, node),
            IrOpcodeValue::DateNow => Self::type_date_now(this, node),
            IrOpcodeValue::DoubleArrayMax => Self::type_double_array_max(this, node),
            IrOpcodeValue::DoubleArrayMin => Self::type_double_array_min(this, node),
            IrOpcodeValue::EnsureWritableFastElements => Self::type_ensure_writable_fast_elements(this, node),
            IrOpcodeValue::FastApiCall => Self::type_fast_api_call(this, node),
            IrOpcodeValue::FindOrderedHashMapEntry => Self::type_find_ordered_hash_map_entry(this, node),
            IrOpcodeValue::FindOrderedHashMapEntryForInt32Key => {
                Self::type_find_ordered_hash_map_entry_for_int32_key(this, node)
            }
            IrOpcodeValue::FindOrderedHashSetEntry => Self::type_find_ordered_hash_set_entry(this, node),
            IrOpcodeValue::WeakCollectionGet => Self::type_weak_collection_get(this, node),
            IrOpcodeValue::InitializeImmutableInObject => Self::type_initialize_immutable_in_object(this, node),
            IrOpcodeValue::LoadDataViewElement => Self::type_load_data_view_element(this, node),
            IrOpcodeValue::LoadDictionaryField => Self::type_load_dictionary_field(this, node),
            IrOpcodeValue::LoadElement => Self::type_load_element(this, node),
            IrOpcodeValue::LoadField => Self::type_load_field(this, node),
            IrOpcodeValue::LoadFieldByIndex => Self::type_load_field_by_index(this, node),
            IrOpcodeValue::LoadFromObject => Self::type_load_from_object(this, node),
            IrOpcodeValue::LoadImmutableFromObject => Self::type_load_immutable_from_object(this, node),
            IrOpcodeValue::LoadMessage => Self::type_load_message(this, node),
            IrOpcodeValue::LoadStackArgument => Self::type_load_stack_argument(this, node),
            IrOpcodeValue::LoadTypedElement => Self::type_load_typed_element(this, node),
            IrOpcodeValue::MaybeGrowFastElements => Self::type_maybe_grow_fast_elements(this, node),
            IrOpcodeValue::NewArgumentsElements => Self::type_new_arguments_elements(this, node),
            IrOpcodeValue::NewConsString => Self::type_new_cons_string(this, node),
            IrOpcodeValue::NewDoubleElements => Self::type_new_double_elements(this, node),
            IrOpcodeValue::NewSmiOrObjectElements => Self::type_new_smi_or_object_elements(this, node),
            IrOpcodeValue::NumberIsFinite => Self::type_number_is_finite(this, node),
            IrOpcodeValue::NumberIsFloat64Hole => Self::type_number_is_float64_hole(this, node),
            IrOpcodeValue::NumberIsInteger => Self::type_number_is_integer(this, node),
            IrOpcodeValue::NumberIsMinusZero => Self::type_number_is_minus_zero(this, node),
            IrOpcodeValue::NumberIsNaN => Self::type_number_is_nan(this, node),
            IrOpcodeValue::NumberIsSafeInteger => Self::type_number_is_safe_integer(this, node),
            IrOpcodeValue::ObjectIsArrayBufferView => Self::type_object_is_array_buffer_view(this, node),
            IrOpcodeValue::ObjectIsBigInt => Self::type_object_is_bigint(this, node),
            IrOpcodeValue::ObjectIsCallable => Self::type_object_is_callable(this, node),
            IrOpcodeValue::ObjectIsConstructor => Self::type_object_is_constructor(this, node),
            IrOpcodeValue::ObjectIsDetectableCallable => Self::type_object_is_detectable_callable(this, node),
            IrOpcodeValue::ObjectIsFiniteNumber => Self::type_object_is_finite_number(this, node),
            IrOpcodeValue::ObjectIsInteger => Self::type_object_is_integer(this, node),
            IrOpcodeValue::ObjectIsMinusZero => Self::type_object_is_minus_zero(this, node),
            IrOpcodeValue::ObjectIsNaN => Self::type_object_is_nan(this, node),
            IrOpcodeValue::ObjectIsNonCallable => Self::type_object_is_non_callable(this, node),
            IrOpcodeValue::ObjectIsNumber => Self::type_object_is_number(this, node),
            IrOpcodeValue::ObjectIsReceiver => Self::type_object_is_receiver(this, node),
            IrOpcodeValue::ObjectIsSafeInteger => Self::type_object_is_safe_integer(this, node),
            IrOpcodeValue::ObjectIsSmi => Self::type_object_is_smi(this, node),
            IrOpcodeValue::ObjectIsString => Self::type_object_is_string(this, node),
            IrOpcodeValue::ObjectIsSymbol => Self::type_object_is_symbol(this, node),
            IrOpcodeValue::ObjectIsUndetectable => Self::type_object_is_undetectable(this, node),
            IrOpcodeValue::PlainPrimitiveToFloat64 => Self::type_plain_primitive_to_float64(this, node),
            IrOpcodeValue::PlainPrimitiveToNumber => Self::type_plain_primitive_to_number(this, node),
            IrOpcodeValue::PlainPrimitiveToWord32 => Self::type_plain_primitive_to_word32(this, node),
            IrOpcodeValue::RestLength => Self::type_rest_length(this, node),
            IrOpcodeValue::RuntimeAbort => Self::type_runtime_abort(this, node),
            IrOpcodeValue::StoreDataViewElement => Self::type_store_data_view_element(this, node),
            IrOpcodeValue::StoreElement => Self::type_store_element(this, node),
            IrOpcodeValue::StoreField => Self::type_store_field(this, node),
            IrOpcodeValue::StoreMessage => Self::type_store_message(this, node),
            IrOpcodeValue::StoreSignedSmallElement => Self::type_store_signed_small_element(this, node),
            IrOpcodeValue::StoreToObject => Self::type_store_to_object(this, node),
            IrOpcodeValue::StoreTypedElement => Self::type_store_typed_element(this, node),
            IrOpcodeValue::StringCharCodeAt => Self::type_string_char_code_at(this, node),
            IrOpcodeValue::StringCodePointAt => Self::type_string_code_point_at(this, node),
            IrOpcodeValue::StringConcat => Self::type_string_concat(this, node),
            IrOpcodeValue::StringFromCodePointAt => Self::type_string_from_code_point_at(this, node),
            IrOpcodeValue::StringFromSingleCharCode => Self::type_string_from_single_char_code(this, node),
            IrOpcodeValue::StringFromSingleCodePoint => Self::type_string_from_single_code_point(this, node),
            IrOpcodeValue::StringIndexOf => Self::type_string_index_of(this, node),
            IrOpcodeValue::StringLength => Self::type_string_length(this, node),
            IrOpcodeValue::StringWrapperLength => Self::type_string_wrapper_length(this, node),
            IrOpcodeValue::StringSubstring => Self::type_string_substring(this, node),
            IrOpcodeValue::StringLocaleCompareIntl => Self::type_string_locale_compare_intl(this, node),
            IrOpcodeValue::StringToLowerCaseIntl => Self::type_string_to_lower_case_intl(this, node),
            IrOpcodeValue::StringToNumber => Self::type_string_to_number(this, node),
            IrOpcodeValue::StringToUpperCaseIntl => Self::type_string_to_upper_case_intl(this, node),
            IrOpcodeValue::ToBoolean => Self::type_to_boolean(this, node),
            IrOpcodeValue::TransitionAndStoreElement => Self::type_transition_and_store_element(this, node),
            IrOpcodeValue::TransitionAndStoreNonNumberElement => {
                Self::type_transition_and_store_non_number_element(this, node)
            }
            IrOpcodeValue::TransitionAndStoreNumberElement => {
                Self::type_transition_and_store_number_element(this, node)
            }
            IrOpcodeValue::TransitionElementsKind => Self::type_transition_elements_kind(this, node),
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                Self::type_transition_elements_kind_or_check_map(this, node)
            }
            IrOpcodeValue::TypedArrayLength => Self::type_typed_array_length(this, node),
            IrOpcodeValue::TypeOf => Self::type_type_of(this, node),
            IrOpcodeValue::Unsigned32Divide => Self::type_unsigned32_divide(this, node),
            IrOpcodeValue::VerifyType => Self::type_verify_type(this, node),
            IrOpcodeValue::GetContinuationPreservedEmbedderData => {
                Self::type_get_continuation_preserved_embedder_data(this, node)
            }
            IrOpcodeValue::SetContinuationPreservedEmbedderData => {
                Self::type_set_continuation_preserved_embedder_data(this, node)
            }
            IrOpcodeValue::JSCloneObject => Self::type_js_clone_object(this, node),
            IrOpcodeValue::JSCreate => Self::type_js_create(this, node),
            IrOpcodeValue::JSCreateArguments => Self::type_js_create_arguments(this, node),
            IrOpcodeValue::JSCreateArray => Self::type_js_create_array(this, node),
            IrOpcodeValue::JSCreateArrayFromIterable => Self::type_js_create_array_from_iterable(this, node),
            IrOpcodeValue::JSCreateArrayIterator => Self::type_js_create_array_iterator(this, node),
            IrOpcodeValue::JSCreateAsyncFunctionObject => Self::type_js_create_async_function_object(this, node),
            IrOpcodeValue::JSCreateBoundFunction => Self::type_js_create_bound_function(this, node),
            IrOpcodeValue::JSCreateClosure => Self::type_js_create_closure(this, node),
            IrOpcodeValue::JSCreateCollectionIterator => Self::type_js_create_collection_iterator(this, node),
            IrOpcodeValue::JSCreateEmptyLiteralArray => Self::type_js_create_empty_literal_array(this, node),
            IrOpcodeValue::JSCreateEmptyLiteralObject => Self::type_js_create_empty_literal_object(this, node),
            IrOpcodeValue::JSCreateGeneratorObject => Self::type_js_create_generator_object(this, node),
            IrOpcodeValue::JSCreateIterResultObject => Self::type_js_create_iter_result_object(this, node),
            IrOpcodeValue::JSCreateKeyValueArray => Self::type_js_create_key_value_array(this, node),
            IrOpcodeValue::JSCreateLiteralArray => Self::type_js_create_literal_array(this, node),
            IrOpcodeValue::JSCreateLiteralObject => Self::type_js_create_literal_object(this, node),
            IrOpcodeValue::JSCreateLiteralRegExp => Self::type_js_create_literal_regexp(this, node),
            IrOpcodeValue::JSCreateObject => Self::type_js_create_object(this, node),
            IrOpcodeValue::JSCreateStringWrapper => Self::type_js_create_string_wrapper(this, node),
            IrOpcodeValue::JSCreatePromise => Self::type_js_create_promise(this, node),
            IrOpcodeValue::JSCreateStringIterator => Self::type_js_create_string_iterator(this, node),
            IrOpcodeValue::JSCreateTypedArray => Self::type_js_create_typed_array(this, node),
            IrOpcodeValue::JSGetTemplateObject => Self::type_js_get_template_object(this, node),
            IrOpcodeValue::JSLoadProperty => Self::type_js_load_property(this, node),
            IrOpcodeValue::JSLoadNamed => Self::type_js_load_named(this, node),
            IrOpcodeValue::JSLoadNamedFromSuper => Self::type_js_load_named_from_super(this, node),
            IrOpcodeValue::JSLoadGlobal => Self::type_js_load_global(this, node),
            IrOpcodeValue::JSSetKeyedProperty => Self::type_js_set_keyed_property(this, node),
            IrOpcodeValue::JSDefineKeyedOwnProperty => Self::type_js_define_keyed_own_property(this, node),
            IrOpcodeValue::JSSetNamedProperty => Self::type_js_set_named_property(this, node),
            IrOpcodeValue::JSSetPrototypeProperties => Self::type_js_set_prototype_properties(this, node),
            IrOpcodeValue::JSDefineNamedOwnProperty => Self::type_js_define_named_own_property(this, node),
            IrOpcodeValue::JSStoreGlobal => Self::type_js_store_global(this, node),
            IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral => {
                Self::type_js_define_keyed_own_property_in_literal(this, node)
            }
            IrOpcodeValue::JSStoreInArrayLiteral => Self::type_js_store_in_array_literal(this, node),
            IrOpcodeValue::JSDeleteProperty => Self::type_js_delete_property(this, node),
            IrOpcodeValue::JSHasProperty => Self::type_js_has_property(this, node),
            IrOpcodeValue::JSGetSuperConstructor => Self::type_js_get_super_constructor(this, node),
            IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct => {
                Self::type_js_find_non_default_constructor_or_construct(this, node)
            }
            IrOpcodeValue::JSHasContextExtension => Self::type_js_has_context_extension(this, node),
            IrOpcodeValue::JSLoadContextNoCell => Self::type_js_load_context_no_cell(this, node),
            IrOpcodeValue::JSLoadContext => Self::type_js_load_context(this, node),
            IrOpcodeValue::JSStoreContextNoCell => Self::type_js_store_context_no_cell(this, node),
            IrOpcodeValue::JSStoreContext => Self::type_js_store_context(this, node),
            IrOpcodeValue::JSCreateFunctionContext => Self::type_js_create_function_context(this, node),
            IrOpcodeValue::JSCreateCatchContext => Self::type_js_create_catch_context(this, node),
            IrOpcodeValue::JSCreateWithContext => Self::type_js_create_with_context(this, node),
            IrOpcodeValue::JSCreateBlockContext => Self::type_js_create_block_context(this, node),
            IrOpcodeValue::JSCall => Self::type_js_call(this, node),
            IrOpcodeValue::JSCallForwardVarargs => Self::type_js_call_forward_varargs(this, node),
            IrOpcodeValue::JSCallWithArrayLike => Self::type_js_call_with_array_like(this, node),
            IrOpcodeValue::JSCallWithSpread => Self::type_js_call_with_spread(this, node),
            IrOpcodeValue::JSWasmCall => Self::type_js_wasm_call(this, node),
            IrOpcodeValue::JSConstructForwardVarargs => Self::type_js_construct_forward_varargs(this, node),
            IrOpcodeValue::JSConstructForwardAllArgs => Self::type_js_construct_forward_all_args(this, node),
            IrOpcodeValue::JSConstruct => Self::type_js_construct(this, node),
            IrOpcodeValue::JSConstructWithArrayLike => Self::type_js_construct_with_array_like(this, node),
            IrOpcodeValue::JSConstructWithSpread => Self::type_js_construct_with_spread(this, node),
            IrOpcodeValue::JSAsyncFunctionAwait => Self::type_js_async_function_await(this, node),
            IrOpcodeValue::JSAsyncFunctionEnter => Self::type_js_async_function_enter(this, node),
            IrOpcodeValue::JSAsyncFunctionReject => Self::type_js_async_function_reject(this, node),
            IrOpcodeValue::JSAsyncFunctionResolve => Self::type_js_async_function_resolve(this, node),
            IrOpcodeValue::JSCallRuntime => Self::type_js_call_runtime(this, node),
            IrOpcodeValue::JSDetachContextCell => Self::type_js_detach_context_cell(this, node),
            IrOpcodeValue::JSForInEnumerate => Self::type_js_for_in_enumerate(this, node),
            IrOpcodeValue::JSForInNext => Self::type_js_for_in_next(this, node),
            IrOpcodeValue::JSForInPrepare => Self::type_js_for_in_prepare(this, node),
            IrOpcodeValue::JSGetIterator => Self::type_js_get_iterator(this, node),
            IrOpcodeValue::JSForOfNext => Self::type_js_for_of_next(this, node),
            IrOpcodeValue::JSLoadMessage => Self::type_js_load_message(this, node),
            IrOpcodeValue::JSStoreMessage => Self::type_js_store_message(this, node),
            IrOpcodeValue::JSLoadModule => Self::type_js_load_module(this, node),
            IrOpcodeValue::JSStoreModule => Self::type_js_store_module(this, node),
            IrOpcodeValue::JSGetImportMeta => Self::type_js_get_import_meta(this, node),
            IrOpcodeValue::JSGeneratorStore => Self::type_js_generator_store(this, node),
            IrOpcodeValue::JSGeneratorRestoreContinuation => Self::type_js_generator_restore_continuation(this, node),
            IrOpcodeValue::JSGeneratorRestoreContextNoCell => {
                Self::type_js_generator_restore_context_no_cell(this, node)
            }
            IrOpcodeValue::JSGeneratorRestoreRegister => Self::type_js_generator_restore_register(this, node),
            IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos => {
                Self::type_js_generator_restore_input_or_debug_pos(this, node)
            }
            IrOpcodeValue::JSFulfillPromise => Self::type_js_fulfill_promise(this, node),
            IrOpcodeValue::JSPerformPromiseThen => Self::type_js_perform_promise_then(this, node),
            IrOpcodeValue::JSPromiseResolve => Self::type_js_promise_resolve(this, node),
            IrOpcodeValue::JSRejectPromise => Self::type_js_reject_promise(this, node),
            IrOpcodeValue::JSResolvePromise => Self::type_js_resolve_promise(this, node),
            IrOpcodeValue::JSStackCheck => Self::type_js_stack_check(this, node),
            IrOpcodeValue::JSObjectIsArray => Self::type_js_object_is_array(this, node),
            IrOpcodeValue::JSRegExpTest => Self::type_js_regexp_test(this, node),
            IrOpcodeValue::JSDebugger => Self::type_js_debugger(this, node),
            IrOpcodeValue::Loop
            | IrOpcodeValue::Branch
            | IrOpcodeValue::IfTrue
            | IrOpcodeValue::IfFalse
            | IrOpcodeValue::IfSuccess
            | IrOpcodeValue::Switch
            | IrOpcodeValue::IfValue
            | IrOpcodeValue::IfDefault
            | IrOpcodeValue::Merge
            | IrOpcodeValue::Deoptimize
            | IrOpcodeValue::DeoptimizeIf
            | IrOpcodeValue::DeoptimizeUnless
            | IrOpcodeValue::TrapIf
            | IrOpcodeValue::TrapUnless
            | IrOpcodeValue::Assert
            | IrOpcodeValue::Return
            | IrOpcodeValue::TailCall
            | IrOpcodeValue::Terminate
            | IrOpcodeValue::Throw
            | IrOpcodeValue::End
            | IrOpcodeValue::ChangeTaggedSignedToInt32
            | IrOpcodeValue::ChangeTaggedSignedToInt64
            | IrOpcodeValue::ChangeTaggedToInt32
            | IrOpcodeValue::ChangeTaggedToInt64
            | IrOpcodeValue::ChangeTaggedToUint32
            | IrOpcodeValue::ChangeTaggedToFloat64
            | IrOpcodeValue::ChangeTaggedToTaggedSigned
            | IrOpcodeValue::ChangeTaggedToTaggedPointer
            | IrOpcodeValue::ChangeSmiOrHoleToFloat64
            | IrOpcodeValue::ChangeNumberOrHoleToFloat64
            | IrOpcodeValue::ChangeInt31ToTaggedSigned
            | IrOpcodeValue::ChangeInt32ToTagged
            | IrOpcodeValue::ChangeInt64ToTagged
            | IrOpcodeValue::ChangeUint32ToTagged
            | IrOpcodeValue::ChangeUint64ToTagged
            | IrOpcodeValue::ChangeFloat64ToTagged
            | IrOpcodeValue::ChangeFloat64ToTaggedPointer
            | IrOpcodeValue::ChangeFloat64OrUndefinedToTagged
            | IrOpcodeValue::ChangeTaggedToBit
            | IrOpcodeValue::ChangeBitToTagged
            | IrOpcodeValue::ChangeInt64ToBigInt
            | IrOpcodeValue::ChangeUint64ToBigInt
            | IrOpcodeValue::TruncateBigIntToWord64
            | IrOpcodeValue::TruncateNumberOrOddballToWord32
            | IrOpcodeValue::TruncateSmiOrHoleToWord32
            | IrOpcodeValue::TruncateNumberOrOddballOrHoleToWord32
            | IrOpcodeValue::TruncateTaggedToFloat64
            | IrOpcodeValue::TruncateTaggedToFloat64PreserveUndefined
            | IrOpcodeValue::TruncateTaggedToBit
            | IrOpcodeValue::TruncateTaggedPointerToBit
            | IrOpcodeValue::CheckedInt32Add
            | IrOpcodeValue::CheckedInt32Sub
            | IrOpcodeValue::CheckedInt32Div
            | IrOpcodeValue::CheckedInt32Mod
            | IrOpcodeValue::CheckedUint32Div
            | IrOpcodeValue::CheckedUint32Mod
            | IrOpcodeValue::CheckedInt32Mul
            | IrOpcodeValue::CheckedInt64Add
            | IrOpcodeValue::CheckedAdditiveSafeIntegerAdd
            | IrOpcodeValue::CheckedAdditiveSafeIntegerSub
            | IrOpcodeValue::CheckedInt64Sub
            | IrOpcodeValue::CheckedInt64Mul
            | IrOpcodeValue::CheckedInt64Div
            | IrOpcodeValue::CheckedInt64Mod
            | IrOpcodeValue::CheckedInt32ToTaggedSigned
            | IrOpcodeValue::CheckedInt64ToInt32
            | IrOpcodeValue::CheckedInt64ToAdditiveSafeInteger
            | IrOpcodeValue::CheckedInt64ToTaggedSigned
            | IrOpcodeValue::CheckedUint32Bounds
            | IrOpcodeValue::CheckedUint32ToInt32
            | IrOpcodeValue::CheckedUint32ToTaggedSigned
            | IrOpcodeValue::CheckedUint64Bounds
            | IrOpcodeValue::CheckedUint64ToInt32
            | IrOpcodeValue::CheckedUint64ToInt64
            | IrOpcodeValue::CheckedUint64ToTaggedSigned
            | IrOpcodeValue::CheckedFloat64ToInt32
            | IrOpcodeValue::CheckedFloat64ToInt64
            | IrOpcodeValue::CheckedInt32ToUint64
            | IrOpcodeValue::CheckedInt64ToUint64
            | IrOpcodeValue::CheckedFloat64ToUint64
            | IrOpcodeValue::CheckedFloat64ToAdditiveSafeInteger
            | IrOpcodeValue::CheckedTaggedSignedToInt32
            | IrOpcodeValue::CheckedTaggedToInt32
            | IrOpcodeValue::CheckedTaggedToArrayIndex
            | IrOpcodeValue::CheckedTruncateTaggedToWord32
            | IrOpcodeValue::CheckedTaggedToFloat64
            | IrOpcodeValue::CheckedTaggedToAdditiveSafeInteger
            | IrOpcodeValue::CheckedTaggedToInt64
            | IrOpcodeValue::CheckedTaggedToUint64
            | IrOpcodeValue::CheckedTaggedToTaggedSigned
            | IrOpcodeValue::CheckedTaggedToTaggedPointer
            | IrOpcodeValue::AssertNotNull
            | IrOpcodeValue::IsNull
            | IrOpcodeValue::IsNotNull
            | IrOpcodeValue::Null
            | IrOpcodeValue::RttCanon
            | IrOpcodeValue::WasmTypeCast
            | IrOpcodeValue::WasmTypeCastAbstract
            | IrOpcodeValue::WasmTypeCheck
            | IrOpcodeValue::WasmTypeCheckAbstract
            | IrOpcodeValue::WasmAnyConvertExtern
            | IrOpcodeValue::WasmExternConvertAny
            | IrOpcodeValue::WasmStructGet
            | IrOpcodeValue::WasmStructSet
            | IrOpcodeValue::WasmArrayGet
            | IrOpcodeValue::WasmArraySet
            | IrOpcodeValue::WasmArrayLength
            | IrOpcodeValue::WasmArrayInitializeLength
            | IrOpcodeValue::StringAsWtf16
            | IrOpcodeValue::StringPrepareForGetCodeunit
            | IrOpcodeValue::F64x2Splat
            | IrOpcodeValue::F64x2ExtractLane
            | IrOpcodeValue::F64x2ReplaceLane
            | IrOpcodeValue::F64x2MoveLane
            | IrOpcodeValue::F64x2Abs
            | IrOpcodeValue::F64x2Neg
            | IrOpcodeValue::F64x2Sqrt
            | IrOpcodeValue::F64x2Add
            | IrOpcodeValue::F64x2Sub
            | IrOpcodeValue::F64x2Mul
            | IrOpcodeValue::F64x2Div
            | IrOpcodeValue::F64x2Min
            | IrOpcodeValue::F64x2Max
            | IrOpcodeValue::F64x2Eq
            | IrOpcodeValue::F64x2Ne
            | IrOpcodeValue::F64x2Lt
            | IrOpcodeValue::F64x2Le
            | IrOpcodeValue::F64x2Qfma
            | IrOpcodeValue::F64x2Qfms
            | IrOpcodeValue::F64x2Pmin
            | IrOpcodeValue::F64x2Pmax
            | IrOpcodeValue::F64x2Ceil
            | IrOpcodeValue::F64x2Floor
            | IrOpcodeValue::F64x2Trunc
            | IrOpcodeValue::F64x2NearestInt
            | IrOpcodeValue::F64x2ConvertLowI32x4S
            | IrOpcodeValue::F64x2ConvertLowI32x4U
            | IrOpcodeValue::F64x2PromoteLowF32x4
            | IrOpcodeValue::F32x4Splat
            | IrOpcodeValue::F32x4ExtractLane
            | IrOpcodeValue::F32x4ReplaceLane
            | IrOpcodeValue::F32x4MoveLane
            | IrOpcodeValue::F32x4SConvertI32x4
            | IrOpcodeValue::F32x4UConvertI32x4
            | IrOpcodeValue::F32x4Abs
            | IrOpcodeValue::F32x4Neg
            | IrOpcodeValue::F32x4Sqrt
            | IrOpcodeValue::F32x4Add
            | IrOpcodeValue::F32x4Sub
            | IrOpcodeValue::F32x4Mul
            | IrOpcodeValue::F32x4Div
            | IrOpcodeValue::F32x4Min
            | IrOpcodeValue::F32x4Max
            | IrOpcodeValue::F32x4Eq
            | IrOpcodeValue::F32x4Ne
            | IrOpcodeValue::F32x4Lt
            | IrOpcodeValue::F32x4Le
            | IrOpcodeValue::F32x4Gt
            | IrOpcodeValue::F32x4Ge
            | IrOpcodeValue::F32x4Qfma
            | IrOpcodeValue::F32x4Qfms
            | IrOpcodeValue::F32x4Pmin
            | IrOpcodeValue::F32x4Pmax
            | IrOpcodeValue::F32x4Ceil
            | IrOpcodeValue::F32x4Floor
            | IrOpcodeValue::F32x4Trunc
            | IrOpcodeValue::F32x4NearestInt
            | IrOpcodeValue::F32x4DemoteF64x2Zero
            | IrOpcodeValue::F16x8Splat
            | IrOpcodeValue::F16x8ExtractLane
            | IrOpcodeValue::F16x8ReplaceLane
            | IrOpcodeValue::F16x8MoveLane
            | IrOpcodeValue::F16x8Abs
            | IrOpcodeValue::F16x8Neg
            | IrOpcodeValue::F16x8Sqrt
            | IrOpcodeValue::F16x8Ceil
            | IrOpcodeValue::F16x8Floor
            | IrOpcodeValue::F16x8Trunc
            | IrOpcodeValue::F16x8NearestInt
            | IrOpcodeValue::F16x8Add
            | IrOpcodeValue::F16x8Sub
            | IrOpcodeValue::F16x8Mul
            | IrOpcodeValue::F16x8Div
            | IrOpcodeValue::F16x8Min
            | IrOpcodeValue::F16x8Max
            | IrOpcodeValue::F16x8Pmin
            | IrOpcodeValue::F16x8Pmax
            | IrOpcodeValue::F16x8Eq
            | IrOpcodeValue::F16x8Ne
            | IrOpcodeValue::F16x8Lt
            | IrOpcodeValue::F16x8Le
            | IrOpcodeValue::F16x8Gt
            | IrOpcodeValue::F16x8Ge
            | IrOpcodeValue::I16x8SConvertF16x8
            | IrOpcodeValue::I16x8UConvertF16x8
            | IrOpcodeValue::F16x8SConvertI16x8
            | IrOpcodeValue::F16x8UConvertI16x8
            | IrOpcodeValue::F16x8DemoteF32x4Zero
            | IrOpcodeValue::F16x8DemoteF64x2Zero
            | IrOpcodeValue::F32x4PromoteLowF16x8
            | IrOpcodeValue::F16x8Qfma
            | IrOpcodeValue::F16x8Qfms
            | IrOpcodeValue::I64x2Splat
            | IrOpcodeValue::I64x2SplatI32Pair
            | IrOpcodeValue::I64x2ExtractLane
            | IrOpcodeValue::I64x2ReplaceLane
            | IrOpcodeValue::I64x2MoveLane
            | IrOpcodeValue::I64x2ReplaceLaneI32Pair
            | IrOpcodeValue::I64x2Abs
            | IrOpcodeValue::I64x2Neg
            | IrOpcodeValue::I64x2SConvertI32x4Low
            | IrOpcodeValue::I64x2SConvertI32x4High
            | IrOpcodeValue::I64x2UConvertI32x4Low
            | IrOpcodeValue::I64x2UConvertI32x4High
            | IrOpcodeValue::I64x2BitMask
            | IrOpcodeValue::I64x2Shl
            | IrOpcodeValue::I64x2ShrS
            | IrOpcodeValue::I64x2Add
            | IrOpcodeValue::I64x2Sub
            | IrOpcodeValue::I64x2Mul
            | IrOpcodeValue::I64x2Eq
            | IrOpcodeValue::I64x2Ne
            | IrOpcodeValue::I64x2GtS
            | IrOpcodeValue::I64x2GeS
            | IrOpcodeValue::I64x2ShrU
            | IrOpcodeValue::I64x2ExtMulLowI32x4S
            | IrOpcodeValue::I64x2ExtMulHighI32x4S
            | IrOpcodeValue::I64x2ExtMulLowI32x4U
            | IrOpcodeValue::I64x2ExtMulHighI32x4U
            | IrOpcodeValue::I32x4Splat
            | IrOpcodeValue::I32x4ExtractLane
            | IrOpcodeValue::I32x4ReplaceLane
            | IrOpcodeValue::I32x4MoveLane
            | IrOpcodeValue::I32x4SConvertF32x4
            | IrOpcodeValue::I32x4SConvertI16x8Low
            | IrOpcodeValue::I32x4SConvertI16x8High
            | IrOpcodeValue::I32x4Neg
            | IrOpcodeValue::I32x4Shl
            | IrOpcodeValue::I32x4ShrS
            | IrOpcodeValue::I32x4Add
            | IrOpcodeValue::I32x4Sub
            | IrOpcodeValue::I32x4Mul
            | IrOpcodeValue::I32x4MinS
            | IrOpcodeValue::I32x4MaxS
            | IrOpcodeValue::I32x4Eq
            | IrOpcodeValue::I32x4Ne
            | IrOpcodeValue::I32x4LtS
            | IrOpcodeValue::I32x4LeS
            | IrOpcodeValue::I32x4GtS
            | IrOpcodeValue::I32x4GeS
            | IrOpcodeValue::I32x4UConvertF32x4
            | IrOpcodeValue::I32x4UConvertI16x8Low
            | IrOpcodeValue::I32x4UConvertI16x8High
            | IrOpcodeValue::I32x4ShrU
            | IrOpcodeValue::I32x4MinU
            | IrOpcodeValue::I32x4MaxU
            | IrOpcodeValue::I32x4LtU
            | IrOpcodeValue::I32x4LeU
            | IrOpcodeValue::I32x4GtU
            | IrOpcodeValue::I32x4GeU
            | IrOpcodeValue::I32x4Abs
            | IrOpcodeValue::I32x4BitMask
            | IrOpcodeValue::I32x4DotI16x8S
            | IrOpcodeValue::I32x4DotI8x16S
            | IrOpcodeValue::I32x4AddPairwise
            | IrOpcodeValue::I32x4ExtMulLowI16x8S
            | IrOpcodeValue::I32x4ExtMulHighI16x8S
            | IrOpcodeValue::I32x4ExtMulLowI16x8U
            | IrOpcodeValue::I32x4ExtMulHighI16x8U
            | IrOpcodeValue::I32x4ExtAddPairwiseI16x8S
            | IrOpcodeValue::I32x4ExtAddPairwiseI16x8U
            | IrOpcodeValue::I32x4TruncSatF64x2SZero
            | IrOpcodeValue::I32x4TruncSatF64x2UZero
            | IrOpcodeValue::I16x8Splat
            | IrOpcodeValue::I16x8ExtractLaneU
            | IrOpcodeValue::I16x8ExtractLaneS
            | IrOpcodeValue::I16x8ReplaceLane
            | IrOpcodeValue::I16x8MoveLane
            | IrOpcodeValue::I16x8SConvertI8x16Low
            | IrOpcodeValue::I16x8SConvertI8x16High
            | IrOpcodeValue::I16x8Neg
            | IrOpcodeValue::I16x8Shl
            | IrOpcodeValue::I16x8ShrS
            | IrOpcodeValue::I16x8SConvertI32x4
            | IrOpcodeValue::I16x8Add
            | IrOpcodeValue::I16x8AddSatS
            | IrOpcodeValue::I16x8Sub
            | IrOpcodeValue::I16x8SubSatS
            | IrOpcodeValue::I16x8Mul
            | IrOpcodeValue::I16x8MinS
            | IrOpcodeValue::I16x8MaxS
            | IrOpcodeValue::I16x8Eq
            | IrOpcodeValue::I16x8Ne
            | IrOpcodeValue::I16x8LtS
            | IrOpcodeValue::I16x8LeS
            | IrOpcodeValue::I16x8GtS
            | IrOpcodeValue::I16x8GeS
            | IrOpcodeValue::I16x8UConvertI8x16Low
            | IrOpcodeValue::I16x8UConvertI8x16High
            | IrOpcodeValue::I16x8ShrU
            | IrOpcodeValue::I16x8UConvertI32x4
            | IrOpcodeValue::I16x8AddSatU
            | IrOpcodeValue::I16x8SubSatU
            | IrOpcodeValue::I16x8MinU
            | IrOpcodeValue::I16x8MaxU
            | IrOpcodeValue::I16x8LtU
            | IrOpcodeValue::I16x8LeU
            | IrOpcodeValue::I16x8GtU
            | IrOpcodeValue::I16x8GeU
            | IrOpcodeValue::I16x8RoundingAverageU
            | IrOpcodeValue::I16x8Q15MulRSatS
            | IrOpcodeValue::I16x8Abs
            | IrOpcodeValue::I16x8BitMask
            | IrOpcodeValue::I16x8ExtMulLowI8x16S
            | IrOpcodeValue::I16x8ExtMulHighI8x16S
            | IrOpcodeValue::I16x8ExtMulLowI8x16U
            | IrOpcodeValue::I16x8ExtMulHighI8x16U
            | IrOpcodeValue::I16x8ExtAddPairwiseI8x16S
            | IrOpcodeValue::I16x8ExtAddPairwiseI8x16U
            | IrOpcodeValue::I8x16Splat
            | IrOpcodeValue::I8x16ExtractLaneU
            | IrOpcodeValue::I8x16ExtractLaneS
            | IrOpcodeValue::I8x16ReplaceLane
            | IrOpcodeValue::I8x16MoveLane
            | IrOpcodeValue::I8x16SConvertI16x8
            | IrOpcodeValue::I8x16Neg
            | IrOpcodeValue::I8x16Shl
            | IrOpcodeValue::I8x16ShrS
            | IrOpcodeValue::I8x16Add
            | IrOpcodeValue::I8x16AddSatS
            | IrOpcodeValue::I8x16Sub
            | IrOpcodeValue::I8x16SubSatS
            | IrOpcodeValue::I8x16MinS
            | IrOpcodeValue::I8x16MaxS
            | IrOpcodeValue::I8x16Eq
            | IrOpcodeValue::I8x16Ne
            | IrOpcodeValue::I8x16LtS
            | IrOpcodeValue::I8x16LeS
            | IrOpcodeValue::I8x16GtS
            | IrOpcodeValue::I8x16GeS
            | IrOpcodeValue::I8x16UConvertI16x8
            | IrOpcodeValue::I8x16AddSatU
            | IrOpcodeValue::I8x16SubSatU
            | IrOpcodeValue::I8x16ShrU
            | IrOpcodeValue::I8x16MinU
            | IrOpcodeValue::I8x16MaxU
            | IrOpcodeValue::I8x16LtU
            | IrOpcodeValue::I8x16LeU
            | IrOpcodeValue::I8x16GtU
            | IrOpcodeValue::I8x16GeU
            | IrOpcodeValue::I8x16RoundingAverageU
            | IrOpcodeValue::I8x16Popcnt
            | IrOpcodeValue::I8x16Abs
            | IrOpcodeValue::I8x16BitMask
            | IrOpcodeValue::S128Zero
            | IrOpcodeValue::S128Const
            | IrOpcodeValue::S128Not
            | IrOpcodeValue::S128And
            | IrOpcodeValue::S128Or
            | IrOpcodeValue::S128Xor
            | IrOpcodeValue::S128Select
            | IrOpcodeValue::S128AndNot
            | IrOpcodeValue::I8x16Swizzle
            | IrOpcodeValue::I8x16RelaxedLaneSelect
            | IrOpcodeValue::I16x8RelaxedLaneSelect
            | IrOpcodeValue::I32x4RelaxedLaneSelect
            | IrOpcodeValue::I64x2RelaxedLaneSelect
            | IrOpcodeValue::F32x4RelaxedMin
            | IrOpcodeValue::F32x4RelaxedMax
            | IrOpcodeValue::F64x2RelaxedMin
            | IrOpcodeValue::F64x2RelaxedMax
            | IrOpcodeValue::I32x4RelaxedTruncF32x4S
            | IrOpcodeValue::I32x4RelaxedTruncF32x4U
            | IrOpcodeValue::I32x4RelaxedTruncF64x2SZero
            | IrOpcodeValue::I32x4RelaxedTruncF64x2UZero
            | IrOpcodeValue::I16x8RelaxedQ15MulRS
            | IrOpcodeValue::I16x8DotI8x16I7x16S
            | IrOpcodeValue::I32x4DotI8x16I7x16AddS
            | IrOpcodeValue::I8x16AddReduce
            | IrOpcodeValue::I16x8AddReduce
            | IrOpcodeValue::I32x4AddReduce
            | IrOpcodeValue::I64x2AddReduce
            | IrOpcodeValue::F32x4AddReduce
            | IrOpcodeValue::F64x2AddReduce
            | IrOpcodeValue::I8x16Shuffle
            | IrOpcodeValue::I8x8Shuffle
            | IrOpcodeValue::I8x4Shuffle
            | IrOpcodeValue::I8x2Shuffle
            | IrOpcodeValue::I8x1Shuffle
            | IrOpcodeValue::V128AnyTrue
            | IrOpcodeValue::I64x2AllTrue
            | IrOpcodeValue::I32x4AllTrue
            | IrOpcodeValue::I16x8AllTrue
            | IrOpcodeValue::I8x16AllTrue
            | IrOpcodeValue::LoadTransform
            | IrOpcodeValue::LoadLane
            | IrOpcodeValue::StoreLane
            | IrOpcodeValue::Word32Clz
            | IrOpcodeValue::Word32Ctz
            | IrOpcodeValue::Int32AbsWithOverflow
            | IrOpcodeValue::Word32ReverseBits
            | IrOpcodeValue::Word32ReverseBytes
            | IrOpcodeValue::Word32Xor
            | IrOpcodeValue::Word32Sar
            | IrOpcodeValue::Word32Rol
            | IrOpcodeValue::Word32Ror
            | IrOpcodeValue::Int32AddWithOverflow
            | IrOpcodeValue::Int32SubWithOverflow
            | IrOpcodeValue::Int32Mul
            | IrOpcodeValue::Int32MulWithOverflow
            | IrOpcodeValue::Int32MulHigh
            | IrOpcodeValue::Int32Div
            | IrOpcodeValue::Int32Mod
            | IrOpcodeValue::Uint32Mod
            | IrOpcodeValue::Uint32MulHigh
            | IrOpcodeValue::Word64Or
            | IrOpcodeValue::Word64Xor
            | IrOpcodeValue::Word64Sar
            | IrOpcodeValue::Word64Rol
            | IrOpcodeValue::Word64Ror
            | IrOpcodeValue::Word64RolLowerable
            | IrOpcodeValue::Word64RorLowerable
            | IrOpcodeValue::Int64AddWithOverflow
            | IrOpcodeValue::Int64SubWithOverflow
            | IrOpcodeValue::Int64Mul
            | IrOpcodeValue::Int64MulHigh
            | IrOpcodeValue::Int64MulWithOverflow
            | IrOpcodeValue::Int64Div
            | IrOpcodeValue::Int64Mod
            | IrOpcodeValue::Uint64Mod
            | IrOpcodeValue::Uint64MulHigh
            | IrOpcodeValue::Word64Equal
            | IrOpcodeValue::Int32LessThan
            | IrOpcodeValue::Int64LessThan
            | IrOpcodeValue::Int64LessThanOrEqual
            | IrOpcodeValue::Float32Equal
            | IrOpcodeValue::Float32LessThan
            | IrOpcodeValue::Float32LessThanOrEqual
            | IrOpcodeValue::Float64Equal
            | IrOpcodeValue::Float64LessThan
            | IrOpcodeValue::Float64LessThanOrEqual
            | IrOpcodeValue::Float32Add
            | IrOpcodeValue::Float32Sub
            | IrOpcodeValue::Float32Mul
            | IrOpcodeValue::Float32Div
            | IrOpcodeValue::Float32Max
            | IrOpcodeValue::Float32Min
            | IrOpcodeValue::Float32Abs
            | IrOpcodeValue::Float32Neg
            | IrOpcodeValue::Float32RoundDown
            | IrOpcodeValue::Float32RoundTiesEven
            | IrOpcodeValue::Float32RoundTruncate
            | IrOpcodeValue::Float32RoundUp
            | IrOpcodeValue::Float32Sqrt
            | IrOpcodeValue::Float64Atan2
            | IrOpcodeValue::Float64Max
            | IrOpcodeValue::Float64Min
            | IrOpcodeValue::Float64Add
            | IrOpcodeValue::Float64Sub
            | IrOpcodeValue::Float64Mul
            | IrOpcodeValue::Float64Div
            | IrOpcodeValue::Float64Mod
            | IrOpcodeValue::Float64Pow
            | IrOpcodeValue::Float64Abs
            | IrOpcodeValue::Float64Acos
            | IrOpcodeValue::Float64Acosh
            | IrOpcodeValue::Float64Asin
            | IrOpcodeValue::Float64Asinh
            | IrOpcodeValue::Float64Atan
            | IrOpcodeValue::Float64Atanh
            | IrOpcodeValue::Float64Cbrt
            | IrOpcodeValue::Float64Cos
            | IrOpcodeValue::Float64Cosh
            | IrOpcodeValue::Float64Exp
            | IrOpcodeValue::Float64Expm1
            | IrOpcodeValue::Float64Log
            | IrOpcodeValue::Float64Log1p
            | IrOpcodeValue::Float64Log10
            | IrOpcodeValue::Float64Log2
            | IrOpcodeValue::Float64Neg
            | IrOpcodeValue::Float64RoundDown
            | IrOpcodeValue::Float64RoundTiesAway
            | IrOpcodeValue::Float64RoundTiesEven
            | IrOpcodeValue::Float64RoundTruncate
            | IrOpcodeValue::Float64RoundUp
            | IrOpcodeValue::Float64Sin
            | IrOpcodeValue::Float64Sinh
            | IrOpcodeValue::Float64Sqrt
            | IrOpcodeValue::Float64Tan
            | IrOpcodeValue::Float64Tanh
            | IrOpcodeValue::Word32AtomicLoad
            | IrOpcodeValue::Word32AtomicStore
            | IrOpcodeValue::Word32AtomicExchange
            | IrOpcodeValue::Word32AtomicCompareExchange
            | IrOpcodeValue::Word32AtomicAdd
            | IrOpcodeValue::Word32AtomicSub
            | IrOpcodeValue::Word32AtomicAnd
            | IrOpcodeValue::Word32AtomicOr
            | IrOpcodeValue::Word32AtomicXor
            | IrOpcodeValue::Word32AtomicPairLoad
            | IrOpcodeValue::Word32AtomicPairStore
            | IrOpcodeValue::Word32AtomicPairAdd
            | IrOpcodeValue::Word32AtomicPairSub
            | IrOpcodeValue::Word32AtomicPairAnd
            | IrOpcodeValue::Word32AtomicPairOr
            | IrOpcodeValue::Word32AtomicPairXor
            | IrOpcodeValue::Word32AtomicPairExchange
            | IrOpcodeValue::Word32AtomicPairCompareExchange
            | IrOpcodeValue::Word64AtomicLoad
            | IrOpcodeValue::Word64AtomicStore
            | IrOpcodeValue::Word64AtomicAdd
            | IrOpcodeValue::Word64AtomicSub
            | IrOpcodeValue::Word64AtomicAnd
            | IrOpcodeValue::Word64AtomicOr
            | IrOpcodeValue::Word64AtomicXor
            | IrOpcodeValue::Word64AtomicExchange
            | IrOpcodeValue::Word64AtomicCompareExchange
            | IrOpcodeValue::AbortCSADcheck
            | IrOpcodeValue::DebugBreak
            | IrOpcodeValue::Comment
            | IrOpcodeValue::LoadImmutable
            | IrOpcodeValue::StorePair
            | IrOpcodeValue::Store
            | IrOpcodeValue::StoreTrustedPointer
            | IrOpcodeValue::StackSlot
            | IrOpcodeValue::Word32Popcnt
            | IrOpcodeValue::Word64Popcnt
            | IrOpcodeValue::Word64Clz
            | IrOpcodeValue::Word64Ctz
            | IrOpcodeValue::Word64ClzLowerable
            | IrOpcodeValue::Word64CtzLowerable
            | IrOpcodeValue::Word64ReverseBits
            | IrOpcodeValue::Word64ReverseBytes
            | IrOpcodeValue::Simd128ReverseBytes
            | IrOpcodeValue::Int64AbsWithOverflow
            | IrOpcodeValue::BitcastTaggedToWord
            | IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits
            | IrOpcodeValue::BitcastWordToTagged
            | IrOpcodeValue::BitcastWordToTaggedSigned
            | IrOpcodeValue::TruncateFloat64ToWord32
            | IrOpcodeValue::ChangeFloat32ToFloat64
            | IrOpcodeValue::ChangeFloat64ToInt32
            | IrOpcodeValue::ChangeFloat64ToInt64
            | IrOpcodeValue::ChangeFloat64ToUint32
            | IrOpcodeValue::ChangeFloat64ToUint64
            | IrOpcodeValue::Float64SilenceNaN
            | IrOpcodeValue::TruncateFloat64ToInt64
            | IrOpcodeValue::TruncateFloat64ToUint32
            | IrOpcodeValue::TruncateFloat32ToInt32
            | IrOpcodeValue::TruncateFloat32ToUint32
            | IrOpcodeValue::TryTruncateFloat32ToInt64
            | IrOpcodeValue::TryTruncateFloat64ToInt64
            | IrOpcodeValue::TryTruncateFloat32ToUint64
            | IrOpcodeValue::TryTruncateFloat64ToUint64
            | IrOpcodeValue::TryTruncateFloat64ToInt32
            | IrOpcodeValue::TryTruncateFloat64ToUint32
            | IrOpcodeValue::ChangeInt32ToFloat64
            | IrOpcodeValue::ChangeInt32ToInt64
            | IrOpcodeValue::ChangeInt64ToFloat64
            | IrOpcodeValue::ChangeUint32ToFloat64
            | IrOpcodeValue::ChangeFloat16RawBitsToFloat64
            | IrOpcodeValue::TruncateFloat64ToFloat32
            | IrOpcodeValue::TruncateFloat64ToFloat16RawBits
            | IrOpcodeValue::TruncateInt64ToInt32
            | IrOpcodeValue::RoundFloat64ToInt32
            | IrOpcodeValue::RoundInt32ToFloat32
            | IrOpcodeValue::RoundInt64ToFloat32
            | IrOpcodeValue::RoundInt64ToFloat64
            | IrOpcodeValue::RoundUint32ToFloat32
            | IrOpcodeValue::RoundUint64ToFloat32
            | IrOpcodeValue::RoundUint64ToFloat64
            | IrOpcodeValue::BitcastFloat32ToInt32
            | IrOpcodeValue::BitcastFloat64ToInt64
            | IrOpcodeValue::BitcastInt32ToFloat32
            | IrOpcodeValue::BitcastInt64ToFloat64
            | IrOpcodeValue::Float64ExtractLowWord32
            | IrOpcodeValue::Float64ExtractHighWord32
            | IrOpcodeValue::Float64InsertLowWord32
            | IrOpcodeValue::Float64InsertHighWord32
            | IrOpcodeValue::Word32Select
            | IrOpcodeValue::Word64Select
            | IrOpcodeValue::Float32Select
            | IrOpcodeValue::Float64Select
            | IrOpcodeValue::LoadStackCheckOffset
            | IrOpcodeValue::LoadFramePointer
            | IrOpcodeValue::LoadStackPointer
            | IrOpcodeValue::SetStackPointer
            | IrOpcodeValue::LoadParentFramePointer
            | IrOpcodeValue::LoadRootRegister
            | IrOpcodeValue::UnalignedLoad
            | IrOpcodeValue::UnalignedStore
            | IrOpcodeValue::Int32PairAdd
            | IrOpcodeValue::Int32PairSub
            | IrOpcodeValue::Int32PairMul
            | IrOpcodeValue::Word32PairShl
            | IrOpcodeValue::Word32PairShr
            | IrOpcodeValue::Word32PairSar
            | IrOpcodeValue::TrappingLoad
            | IrOpcodeValue::TrappingStore
            | IrOpcodeValue::LoadTrapOnNull
            | IrOpcodeValue::StoreTrapOnNull
            | IrOpcodeValue::MemoryBarrier
            | IrOpcodeValue::SignExtendWord8ToInt32
            | IrOpcodeValue::SignExtendWord16ToInt32
            | IrOpcodeValue::SignExtendWord8ToInt64
            | IrOpcodeValue::SignExtendWord16ToInt64
            | IrOpcodeValue::SignExtendWord32ToInt64
            | IrOpcodeValue::StackPointerGreaterThan
            | IrOpcodeValue::TraceInstruction => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn type_or_none(this: *mut Self, node: *mut Node) -> Type {
        if NodeProperties::is_typed(node) { NodeProperties::get_type(node) } else { Type::none() }
    }

    #[inline]
    pub unsafe fn operand(this: *mut Self, node: *mut Node, i: i32) -> Type {
        let operand_node = NodeProperties::get_value_input(node, i);
        Self::type_or_none(this, operand_node)
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { Typer::zone((*this).typer) }

    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { Typer::broker((*this).typer) }

    #[inline]
    pub unsafe fn set_weakened(this: *mut Self, node_id: u32) {
        SetU32ZoneAllocator::insert::<__tree_node_2<u32>, (), (), ()>(
            &raw mut (*this).weakened_nodes.base,
            &raw const node_id,
        );
    }

    #[inline]
    pub unsafe fn is_weakened(this: *mut Self, node_id: u32) -> bool {
        ne_tree_const_iterator::<u32, __tree_node_2<u32>>(
            SetU32ZoneAllocator::find::<__tree_node_2<u32>, (), ()>(
                &raw mut (*this).weakened_nodes.base,
                &raw const node_id,
            ),
            SetU32ZoneAllocator::end_2(&raw mut (*this).weakened_nodes.base),
        )
    }

    #[inline]
    pub unsafe fn integral32_or_minus_zero_to_bigint(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::integral32_or_minus_zero_to_bigint(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn integral32_or_minus_zero_to_bigint_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::integral32_or_minus_zero_to_bigint(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn number_abs(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_abs(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_abs_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_abs(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_acos(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_acos(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_acos_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_acos(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_acosh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_acosh(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_acosh_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_acosh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_asin(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_asin(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_asin_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_asin(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_asinh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_asinh(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_asinh_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_asinh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_atan(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_atan(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_atan_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_atan(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_atanh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_atanh(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_atanh_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_atanh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_cbrt(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_cbrt(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_cbrt_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_cbrt(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_ceil(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_ceil(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_ceil_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_ceil(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_clz32(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_clz32(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_clz32_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_clz32(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_cos(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_cos(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_cos_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_cos(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_cosh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_cosh(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_cosh_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_cosh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_exp(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_exp(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_exp_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_exp(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_expm1(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_expm1(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_expm1_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_expm1(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_floor(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_floor(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_floor_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_floor(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_fround(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_fround(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_fround_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_fround(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_log(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_log(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_log_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_log(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_log10(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_log10(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_log10_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_log10(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_log1p(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_log1p(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_log1p_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_log1p(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_log2(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_log2(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_log2_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_log2(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_round(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_round(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_round_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_round(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_sign(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_sign(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_sign_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_sign(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_silence_nan(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_silence_nan(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_silence_nan_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_silence_nan(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn number_sin(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_sin(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_sin_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_sin(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_sinh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_sinh(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_sinh_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_sinh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_sqrt(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_sqrt(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_sqrt_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_sqrt(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_tan(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_tan(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_tan_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_tan(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_tanh(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_tanh(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_tanh_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_tanh(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn number_to_boolean(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_to_boolean(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_to_boolean_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_to_boolean(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn number_to_int32(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_to_int32(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_to_int32_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_to_int32(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn number_to_string(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_to_string(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_to_string_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_to_string(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn number_to_uint32(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_to_uint32(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_to_uint32_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_to_uint32(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn number_to_uint8_clamped(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_to_uint8_clamped(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_to_uint8_clamped_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_to_uint8_clamped(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn number_trunc(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::number_trunc(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn number_trunc_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_trunc(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn bigint_negate(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::bigint_negate(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn bigint_negate_plain(p0: usize, p1: *mut Typer) -> Type { Self::bigint_negate(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn check_bigint(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::check_bigint(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn check_bigint_plain(p0: usize, p1: *mut Typer) -> Type { Self::check_bigint(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn checked_bigint_to_bigint64(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::checked_bigint_to_bigint64(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn checked_bigint_to_bigint64_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::checked_bigint_to_bigint64(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn speculative_to_number(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_to_number(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn speculative_to_number_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::speculative_to_number(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn speculative_bigint_as_int_n(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_as_int_n(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn speculative_bigint_as_int_n_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::speculative_bigint_as_int_n(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn speculative_bigint_as_uint_n(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_as_uint_n(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn speculative_bigint_as_uint_n_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::speculative_bigint_as_uint_n(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn speculative_bigint_negate(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_negate(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn speculative_bigint_negate_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::speculative_bigint_negate(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn speculative_to_bigint(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_to_bigint(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn speculative_to_bigint_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::speculative_to_bigint(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn change_uint32_to_uint64(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::change_uint32_to_uint64(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn change_uint32_to_uint64_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::change_uint32_to_uint64(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn number_add(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_add(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_add(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_atan2(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_atan2(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_atan2_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_atan2(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_bitwise_and(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_bitwise_and(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_bitwise_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_bitwise_and(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_bitwise_or(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_bitwise_or(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_bitwise_or_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_bitwise_or(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_bitwise_xor(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_bitwise_xor(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_bitwise_xor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_bitwise_xor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_divide(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_divide(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_divide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_divide(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_imul(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_imul(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_imul_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_imul(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_max(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_max(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_max_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_max(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_min(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_min(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_min_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_min(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_modulus(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_modulus(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_modulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_modulus(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_multiply(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_multiply(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_multiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_multiply(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_pow(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_pow(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_pow_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_pow(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_shift_left(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_shift_left(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_shift_left_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_shift_left(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_shift_right(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_shift_right(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_shift_right_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_shift_right(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_shift_right_logical(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_shift_right_logical(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_shift_right_logical_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_shift_right_logical(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn number_subtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::number_subtract(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn number_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_subtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn bigint_add(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::bigint_add(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn bigint_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_add(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn bigint_bitwise_and(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::bigint_bitwise_and(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn bigint_bitwise_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_bitwise_and(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn bigint_bitwise_or(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::bigint_bitwise_or(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn bigint_bitwise_or_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_bitwise_or(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn bigint_bitwise_xor(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::bigint_bitwise_xor(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn bigint_bitwise_xor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_bitwise_xor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn bigint_divide(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::bigint_divide(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn bigint_divide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_divide(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn bigint_modulus(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::bigint_modulus(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn bigint_modulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_modulus(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn bigint_multiply(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::bigint_multiply(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn bigint_multiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_multiply(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn bigint_shift_left(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::bigint_shift_left(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn bigint_shift_left_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_shift_left(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn bigint_shift_right(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::bigint_shift_right(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn bigint_shift_right_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_shift_right(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn bigint_subtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::bigint_subtract(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn bigint_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_subtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_additive_safe_integer_add(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_additive_safe_integer_add(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_additive_safe_integer_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_additive_safe_integer_add(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_additive_safe_integer_subtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_additive_safe_integer_subtract(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_additive_safe_integer_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_additive_safe_integer_subtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_add(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_add(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_add(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_bitwise_and(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_bitwise_and(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_bitwise_and(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_bitwise_or(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_bitwise_or(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_or_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_bitwise_or(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_bitwise_xor(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_bitwise_xor(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_xor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_bitwise_xor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_divide(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_divide(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_divide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_divide(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_modulus(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_modulus(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_modulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_modulus(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_multiply(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_multiply(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_multiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_multiply(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_pow(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_pow(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_pow_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_pow(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_shift_left(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_shift_left(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_left_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_shift_left(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_shift_right(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_shift_right(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_right_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_shift_right(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_shift_right_logical(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_shift_right_logical(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_right_logical_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_shift_right_logical(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_number_subtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_number_subtract(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_number_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_subtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_small_integer_add(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_small_integer_add(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_small_integer_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_small_integer_add(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_small_integer_subtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_small_integer_subtract(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_small_integer_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_small_integer_subtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_bigint_add(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_add(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_bigint_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_add(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_bigint_bitwise_and(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_bitwise_and(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_bigint_bitwise_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_bitwise_and(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_bigint_bitwise_or(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_bitwise_or(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_bigint_bitwise_or_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_bitwise_or(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_bigint_bitwise_xor(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_bitwise_xor(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_bigint_bitwise_xor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_bitwise_xor(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_bigint_divide(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_divide(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_bigint_divide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_divide(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_bigint_modulus(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_modulus(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_bigint_modulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_modulus(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_bigint_multiply(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_multiply(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_bigint_multiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_multiply(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_bigint_shift_left(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_shift_left(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_bigint_shift_left_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_shift_left(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_bigint_shift_right(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_shift_right(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_bigint_shift_right_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_shift_right(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn speculative_bigint_subtract(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::speculative_bigint_subtract(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn speculative_bigint_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_subtract(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn int32_add(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::int32_add(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn int32_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::int32_add(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn int32_less_than_or_equal(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::int32_less_than_or_equal(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn int32_less_than_or_equal_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::int32_less_than_or_equal(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn int32_sub(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::int32_sub(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn int32_sub_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::int32_sub(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn int64_add(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::int64_add(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn int64_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::int64_add(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn int64_sub(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::int64_sub(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn int64_sub_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::int64_sub(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn load(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::load(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn load_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::load(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn uint32_div(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::uint32_div(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn uint32_div_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint32_div(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn uint32_less_than(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::uint32_less_than(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn uint32_less_than_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint32_less_than(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn uint32_less_than_or_equal(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::uint32_less_than_or_equal(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn uint32_less_than_or_equal_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint32_less_than_or_equal(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn uint64_div(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::uint64_div(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn uint64_div_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint64_div(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn uint64_less_than(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::uint64_less_than(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn uint64_less_than_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint64_less_than(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn uint64_less_than_or_equal(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::uint64_less_than_or_equal(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn uint64_less_than_or_equal_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint64_less_than_or_equal(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn word32_and(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::word32_and(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn word32_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word32_and(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn word32_equal(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::word32_equal(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn word32_equal_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word32_equal(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn word32_or(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::word32_or(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn word32_or_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word32_or(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn word32_shl(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::word32_shl(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn word32_shl_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word32_shl(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn word32_shr(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::word32_shr(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn word32_shr_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word32_shr(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn word64_and(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::word64_and(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn word64_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word64_and(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn word64_shl(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::word64_shl(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn word64_shl_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word64_shl(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn word64_shr(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::word64_shr(&raw mut (*t).operation_typer, lhs, rhs)
    }

    pub unsafe fn word64_shr_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word64_shr(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn type_js_add(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_add_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_bitwise_and(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_bitwise_and_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_bitwise_or(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_bitwise_or_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_bitwise_xor(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_bitwise_xor_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_divide(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_divide_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_equal(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_exponentiate(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_exponentiate_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_greater_than(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_greater_than_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_greater_than_or_equal(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_greater_than_or_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_has_in_prototype_chain(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_has_in_prototype_chain_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_instance_of(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_instance_of_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_less_than(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_less_than_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_less_than_or_equal(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_less_than_or_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_modulus(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_modulus_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_multiply(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_multiply_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_ordinary_has_instance(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_ordinary_has_instance_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_shift_left(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_shift_left_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_shift_right(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_shift_right_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_shift_right_logical(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_shift_right_logical_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_strict_equal(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_strict_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_subtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::js_subtract_typer_plain))
    }

    #[inline]
    pub unsafe fn type_number_add(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_add_plain))
    }

    #[inline]
    pub unsafe fn type_number_atan2(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_atan2_plain))
    }

    #[inline]
    pub unsafe fn type_number_bitwise_and(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_bitwise_and_plain))
    }

    #[inline]
    pub unsafe fn type_number_bitwise_or(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_bitwise_or_plain))
    }

    #[inline]
    pub unsafe fn type_number_bitwise_xor(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_bitwise_xor_plain))
    }

    #[inline]
    pub unsafe fn type_number_divide(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_divide_plain))
    }

    #[inline]
    pub unsafe fn type_number_imul(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_imul_plain))
    }

    #[inline]
    pub unsafe fn type_number_max(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_max_plain))
    }

    #[inline]
    pub unsafe fn type_number_min(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_min_plain))
    }

    #[inline]
    pub unsafe fn type_number_modulus(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_modulus_plain))
    }

    #[inline]
    pub unsafe fn type_number_multiply(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_multiply_plain))
    }

    #[inline]
    pub unsafe fn type_number_pow(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_pow_plain))
    }

    #[inline]
    pub unsafe fn type_number_shift_left(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_shift_left_plain))
    }

    #[inline]
    pub unsafe fn type_number_shift_right(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_shift_right_plain))
    }

    #[inline]
    pub unsafe fn type_number_shift_right_logical(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_shift_right_logical_plain))
    }

    #[inline]
    pub unsafe fn type_number_subtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::number_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_add(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::bigint_add_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_bitwise_and(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::bigint_bitwise_and_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_bitwise_or(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::bigint_bitwise_or_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_bitwise_xor(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::bigint_bitwise_xor_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_divide(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::bigint_divide_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_modulus(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::bigint_modulus_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_multiply(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::bigint_multiply_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_shift_left(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::bigint_shift_left_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_shift_right(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::bigint_shift_right_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_subtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::bigint_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_additive_safe_integer_add(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_additive_safe_integer_add_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_additive_safe_integer_subtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_additive_safe_integer_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_add(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_add_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_bitwise_and(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_bitwise_and_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_bitwise_or(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_bitwise_or_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_bitwise_xor(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_bitwise_xor_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_divide(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_divide_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_modulus(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_modulus_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_multiply(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_multiply_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_pow(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_pow_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_shift_left(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_shift_left_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_shift_right(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_shift_right_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_shift_right_logical(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_shift_right_logical_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_subtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_number_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_small_integer_add(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_small_integer_add_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_small_integer_subtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_small_integer_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_add(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_bigint_add_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_bitwise_and(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_bigint_bitwise_and_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_bitwise_or(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_bigint_bitwise_or_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_bitwise_xor(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_bigint_bitwise_xor_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_divide(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_bigint_divide_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_modulus(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_bigint_modulus_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_multiply(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_bigint_multiply_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_shift_left(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_bigint_shift_left_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_shift_right(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_bigint_shift_right_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_subtract(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::speculative_bigint_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_int32_add(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::int32_add_plain))
    }

    #[inline]
    pub unsafe fn type_int32_less_than_or_equal(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::int32_less_than_or_equal_plain))
    }

    #[inline]
    pub unsafe fn type_int32_sub(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::int32_sub_plain))
    }

    #[inline]
    pub unsafe fn type_int64_add(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::int64_add_plain))
    }

    #[inline]
    pub unsafe fn type_int64_sub(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::int64_sub_plain))
    }

    #[inline]
    pub unsafe fn type_load(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::load_plain))
    }

    #[inline]
    pub unsafe fn type_uint32_div(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::uint32_div_plain))
    }

    #[inline]
    pub unsafe fn type_uint32_less_than(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::uint32_less_than_plain))
    }

    #[inline]
    pub unsafe fn type_uint32_less_than_or_equal(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::uint32_less_than_or_equal_plain))
    }

    #[inline]
    pub unsafe fn type_uint64_div(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::uint64_div_plain))
    }

    #[inline]
    pub unsafe fn type_uint64_less_than(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::uint64_less_than_plain))
    }

    #[inline]
    pub unsafe fn type_uint64_less_than_or_equal(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::uint64_less_than_or_equal_plain))
    }

    #[inline]
    pub unsafe fn type_word32_and(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::word32_and_plain))
    }

    #[inline]
    pub unsafe fn type_word32_equal(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::word32_equal_plain))
    }

    #[inline]
    pub unsafe fn type_word32_or(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::word32_or_plain))
    }

    #[inline]
    pub unsafe fn type_word32_shl(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::word32_shl_plain))
    }

    #[inline]
    pub unsafe fn type_word32_shr(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::word32_shr_plain))
    }

    #[inline]
    pub unsafe fn type_word64_and(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::word64_and_plain))
    }

    #[inline]
    pub unsafe fn type_word64_shl(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::word64_shl_plain))
    }

    #[inline]
    pub unsafe fn type_word64_shr(this: *mut Self, left: Type, right: Type) -> Type {
        Self::type_binary_op_type(this, left, right, Some(Self::word64_shr_plain))
    }

    #[inline]
    pub unsafe fn type_integral32_or_minus_zero_to_bigint(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::integral32_or_minus_zero_to_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_number_abs(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_abs_plain))
    }

    #[inline]
    pub unsafe fn type_number_acos(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_acos_plain))
    }

    #[inline]
    pub unsafe fn type_number_acosh(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_acosh_plain))
    }

    #[inline]
    pub unsafe fn type_number_asin(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_asin_plain))
    }

    #[inline]
    pub unsafe fn type_number_asinh(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_asinh_plain))
    }

    #[inline]
    pub unsafe fn type_number_atan(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_atan_plain))
    }

    #[inline]
    pub unsafe fn type_number_atanh(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_atanh_plain))
    }

    #[inline]
    pub unsafe fn type_number_cbrt(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_cbrt_plain))
    }

    #[inline]
    pub unsafe fn type_number_ceil(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_ceil_plain))
    }

    #[inline]
    pub unsafe fn type_number_clz32(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_clz32_plain))
    }

    #[inline]
    pub unsafe fn type_number_cos(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_cos_plain))
    }

    #[inline]
    pub unsafe fn type_number_cosh(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_cosh_plain))
    }

    #[inline]
    pub unsafe fn type_number_exp(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_exp_plain))
    }

    #[inline]
    pub unsafe fn type_number_expm1(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_expm1_plain))
    }

    #[inline]
    pub unsafe fn type_number_floor(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_floor_plain))
    }

    #[inline]
    pub unsafe fn type_number_fround(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_fround_plain))
    }

    #[inline]
    pub unsafe fn type_number_log(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_log_plain))
    }

    #[inline]
    pub unsafe fn type_number_log10(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_log10_plain))
    }

    #[inline]
    pub unsafe fn type_number_log1p(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_log1p_plain))
    }

    #[inline]
    pub unsafe fn type_number_log2(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_log2_plain))
    }

    #[inline]
    pub unsafe fn type_number_round(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_round_plain))
    }

    #[inline]
    pub unsafe fn type_number_sign(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_sign_plain))
    }

    #[inline]
    pub unsafe fn type_number_silence_nan(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_silence_nan_plain))
    }

    #[inline]
    pub unsafe fn type_number_sin(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_sin_plain))
    }

    #[inline]
    pub unsafe fn type_number_sinh(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_sinh_plain))
    }

    #[inline]
    pub unsafe fn type_number_sqrt(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_sqrt_plain))
    }

    #[inline]
    pub unsafe fn type_number_tan(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_tan_plain))
    }

    #[inline]
    pub unsafe fn type_number_tanh(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_tanh_plain))
    }

    #[inline]
    pub unsafe fn type_number_to_boolean(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_to_boolean_plain))
    }

    #[inline]
    pub unsafe fn type_number_to_int32(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_to_int32_plain))
    }

    #[inline]
    pub unsafe fn type_number_to_string(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_to_string_plain))
    }

    #[inline]
    pub unsafe fn type_number_to_uint32(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_to_uint32_plain))
    }

    #[inline]
    pub unsafe fn type_number_to_uint8_clamped(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_to_uint8_clamped_plain))
    }

    #[inline]
    pub unsafe fn type_number_trunc(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::number_trunc_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_negate(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::bigint_negate_plain))
    }

    #[inline]
    pub unsafe fn type_check_bigint(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::check_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_checked_bigint_to_bigint64(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::checked_bigint_to_bigint64_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_to_number(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::speculative_to_number_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_as_int_n(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::speculative_bigint_as_int_n_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_as_uint_n(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::speculative_bigint_as_uint_n_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_negate(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::speculative_bigint_negate_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_to_bigint(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::speculative_to_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_change_uint32_to_uint64(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::change_uint32_to_uint64_plain))
    }

    pub unsafe fn js_add_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_add_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_bitwise_and_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_bitwise_and_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_bitwise_or_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_bitwise_or_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_bitwise_xor_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_bitwise_xor_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_divide_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_divide_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_exponentiate_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_exponentiate_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_greater_than_or_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_greater_than_or_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_greater_than_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_greater_than_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_has_in_prototype_chain_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_has_in_prototype_chain_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_instance_of_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_instance_of_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_less_than_or_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_less_than_or_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_less_than_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_less_than_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_modulus_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_modulus_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_multiply_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_multiply_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_ordinary_has_instance_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_ordinary_has_instance_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_shift_left_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_shift_left_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_shift_right_logical_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_shift_right_logical_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_shift_right_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_shift_right_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_strict_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_strict_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn js_subtract_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_subtract_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn update_type(this: *mut Self, node: *mut Node, mut current: Type) -> Reduction {
        if NodeProperties::is_typed(node) {
            // Widen the type of a previously typed node.
            let previous = NodeProperties::get_type(node);
            if matches!(Node::opcode(node), IrOpcodeValue::Phi)
                || matches!(Node::opcode(node), IrOpcodeValue::InductionVariablePhi)
            {
                // Speed up termination in the presence of range types:
                current = Self::weaken(this, node, current, previous);
            }
            if !Type::is(&raw const previous, current) {
                rt::object!(ostream = basic_ostringstream::construct());
                Node::print_with_os(node, ostream as *mut basic_ostream, 1);
                fatal_2!(
                    t,
                    c"UpdateType error for node %s".as_ptr(),
                    <basic_string<i8>>::c_str({
                        basic_ostringstream::str(t.p(), ostream);
                        t.live()
                    })
                );
            }
            NodeProperties::set_type(node, current);
            if !Type::is(&raw const current, previous) {
                // If something changed, revisit all uses.
                return Reducer::changed(node);
            }
            Reducer::no_change()
        } else {
            // No previous type, simply update the type.
            NodeProperties::set_type(node, current);
            Reducer::changed(node)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperVisitorVtable {
    pub destroy: unsafe fn(*mut TyperVisitor),
    pub delete: unsafe fn(*mut TyperVisitor),
    pub reducer_name: unsafe fn(*const TyperVisitor) -> *const i8,
    pub finalize: unsafe fn(*mut TyperVisitor),
    pub reduce: unsafe fn(*mut TyperVisitor, *mut Node) -> Reduction,
}

impl rt::Destroy for TyperVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut TyperVisitor) { TyperVisitor::destroy(this) }
}

pub static TYPER_VISITOR_VTABLE: rt::Const<(rt::VTable<TyperVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TyperVisitorVtable {
        destroy: TyperVisitor::destroy,
        delete: |p0| unsafe {
            TyperVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: TyperVisitor::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: TyperVisitor::reduce,
    },
},));

impl Typer {
    pub unsafe fn run(this: *mut Self) {
        Self::run_with_roots(
            this,
            &ZoneVector::<*mut Node>::new(Self::zone(this)),
            std::ptr::null_mut::<LoopVariableOptimizer>(),
        );
    }

    /// TODO(bmeurer,jarin): Remove this once we have a notion of "roots" on
    /// TFGraph.
    pub unsafe fn run_with_roots(
        this: *mut Self,
        roots: *const ZoneVector<*mut Node>,
        induction_vars: *mut LoopVariableOptimizer,
    ) {
        if !induction_vars.is_null() {
            LoopVariableOptimizer::change_to_induction_variable_phis(induction_vars);
        }
        rt::object!(visitor = TyperVisitor::construct(this, induction_vars));
        rt::object!(
            graph_reducer = GraphReducer::construct(
                Self::zone(this),
                Self::graph(this),
                (*this).tick_counter,
                Self::broker(this),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        GraphReducer::add_reducer(graph_reducer, visitor as *mut Reducer);
        for root in rt::values(ZoneVector::<*mut Node>::begin_const(roots), ZoneVector::<*mut Node>::end_const(roots)) {
            GraphReducer::reduce_node(graph_reducer, root);
        }
        GraphReducer::reduce_graph(graph_reducer);
        if !induction_vars.is_null() {
            // Validate the types computed by type_induction_variable_phi.
            let range = LoopVariableOptimizer::induction_variables(induction_vars);
            let mut begin = MapInductionVariable::begin_const(range as *const MapInductionVariable);
            let end = MapInductionVariable::end_const(range as *const MapInductionVariable);
            while map::ne_tree_const_iterator::<i32, *mut InductionVariable, TreeNodeInductionVariable>(begin, end) {
                let entry =
                    *__map_const_iterator::<TreeConstIteratorI32ValueTypeInductionVariable>::deref(&raw const begin);
                let induction_var = entry.second;
                if matches!(Node::opcode(InductionVariable::phi(induction_var)), IrOpcodeValue::InductionVariablePhi) {
                    check!(
                        TyperVisitor::induction_variable_phi_type_is_prefixed_point(visitor, induction_var),
                        c"visitor.InductionVariablePhiTypeIsPrefixedPoint(induction_var)"
                    );
                }
                __map_const_iterator::<TreeConstIteratorI32ValueTypeInductionVariable>::inc(&raw mut begin);
            }
            LoopVariableOptimizer::change_to_phis_and_insert_guards(induction_vars);
        }
    }
}

impl TyperDecorator {
    pub unsafe fn decorate(this: *mut Self, node: *mut Node) {
        if Operator::value_output_count(Node::op(node)) > 0 {
            // Only eagerly type-decorate nodes with known input types.
            // Other cases will generally require a proper fixpoint iteration with Run.
            let is_typed = NodeProperties::is_typed(node);
            if is_typed || NodeProperties::all_value_inputs_are_typed(node) {
                rt::object!(
                    typing = TyperVisitor::construct((*this).typer, std::ptr::null_mut::<LoopVariableOptimizer>())
                );
                let mut type_ = TyperVisitor::type_node(typing, node);
                if is_typed {
                    type_ = Type::intersect(type_, NodeProperties::get_type(node), Typer::zone((*this).typer));
                }
                NodeProperties::set_type(node, type_);
            }
        }
    }
}

impl TyperVisitor {
    // -----------------------------------------------------------------------------

    // Helper functions that lift a function f on types to a function on bounds,
    // and uses that to type the given node.  Note that f is never called with None
    // as an argument.

    #[inline]
    pub unsafe fn type_unary_op(
        this: *mut Self,
        node: *mut Node,
        f: Option<unsafe fn(usize, *mut Typer) -> Type>,
    ) -> Type {
        let input = Self::operand(this, node, 0);
        Self::type_unary_op_type(this, input, f)
    }

    #[inline]
    pub unsafe fn type_unary_op_type(
        this: *mut Self,
        input: Type,
        f: Option<unsafe fn(usize, *mut Typer) -> Type>,
    ) -> Type {
        if input.is_none() { Type::none() } else { rt::known(f)(rt::same_bytes(input), (*this).typer) }
    }

    #[inline]
    pub unsafe fn type_binary_op(
        this: *mut Self,
        node: *mut Node,
        f: Option<unsafe fn(usize, usize, *mut Typer) -> Type>,
    ) -> Type {
        let left = Self::operand(this, node, 0);
        let right = Self::operand(this, node, 1);
        Self::type_binary_op_type(this, left, right, f)
    }

    #[inline]
    pub unsafe fn type_binary_op_type(
        this: *mut Self,
        left: Type,
        right: Type,
        f: Option<unsafe fn(usize, usize, *mut Typer) -> Type>,
    ) -> Type {
        if left.is_none() || right.is_none() {
            Type::none()
        } else {
            rt::known(f)(rt::same_bytes(left), rt::same_bytes(right), (*this).typer)
        }
    }

    pub unsafe fn binary_number_op_typer(
        mut lhs: Type,
        mut rhs: Type,
        t: *mut Typer,
        f: Option<unsafe fn(usize, usize, *mut Typer) -> Type>,
    ) -> Type {
        lhs = Self::to_numeric(lhs, t);
        rhs = Self::to_numeric(rhs, t);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let lhs_is_number = Type::is(&raw const lhs, Type::number());
        let rhs_is_number = Type::is(&raw const rhs, Type::number());
        if lhs_is_number && rhs_is_number {
            return rt::known(f)(rt::same_bytes(lhs), rt::same_bytes(rhs), t);
        }
        // In order to maintain monotonicity, the following two conditions are
        // intentionally asymmetric.
        if lhs_is_number {
            return Type::number();
        }
        if Type::is(&raw const lhs, Type::bigint()) {
            return Type::bigint();
        }
        Type::numeric()
    }

    pub unsafe fn invert(outcome: FlagsFooEnum, t: *mut Typer) -> FlagsFooEnum {
        let mut result = FlagsFooEnum::with_mask(0);
        if bitand_4::<VisitorComparisonOutcomeFlags, u32>(outcome, Self::COMPARISON_UNDEFINED).to_u32() != 0 {
            FlagsFooEnum::bitor_assign(&raw mut result, Self::COMPARISON_UNDEFINED);
        }
        if bitand_4::<VisitorComparisonOutcomeFlags, u32>(outcome, Self::COMPARISON_TRUE).to_u32() != 0 {
            FlagsFooEnum::bitor_assign(&raw mut result, Self::COMPARISON_FALSE);
        }
        if bitand_4::<VisitorComparisonOutcomeFlags, u32>(outcome, Self::COMPARISON_FALSE).to_u32() != 0 {
            FlagsFooEnum::bitor_assign(&raw mut result, Self::COMPARISON_TRUE);
        }
        result
    }

    pub unsafe fn falsify_undefined(outcome: FlagsFooEnum, t: *mut Typer) -> Type {
        if outcome.to_u32() == 0 {
            return Type::none();
        }
        if bitand_4::<VisitorComparisonOutcomeFlags, u32>(outcome, Self::COMPARISON_FALSE).to_u32() != 0
            || bitand_4::<VisitorComparisonOutcomeFlags, u32>(outcome, Self::COMPARISON_UNDEFINED).to_u32() != 0
        {
            return if bitand_4::<VisitorComparisonOutcomeFlags, u32>(outcome, Self::COMPARISON_TRUE).to_u32() != 0 {
                Type::boolean()
            } else {
                (*t).singleton_false
            };
        }
        (*t).singleton_true
    }

    pub unsafe fn bitwise_not(mut type_: Type, t: *mut Typer) -> Type {
        type_ = Self::to_numeric(type_, t);
        if Type::is(&raw const type_, Type::number()) {
            return Self::number_bitwise_xor(type_, (*(*t).cache).singleton_minus_one, t);
        }
        if Type::is(&raw const type_, Type::bigint()) {
            return Type::bigint();
        }
        Type::numeric()
    }

    pub unsafe fn bitwise_not_plain(p0: usize, p1: *mut Typer) -> Type { Self::bitwise_not(rt::same_bytes(p0), p1) }

    pub unsafe fn decrement(mut type_: Type, t: *mut Typer) -> Type {
        type_ = Self::to_numeric(type_, t);
        if Type::is(&raw const type_, Type::number()) {
            return Self::number_subtract(type_, (*(*t).cache).singleton_one, t);
        }
        if Type::is(&raw const type_, Type::bigint()) {
            return Type::bigint();
        }
        Type::numeric()
    }

    pub unsafe fn decrement_plain(p0: usize, p1: *mut Typer) -> Type { Self::decrement(rt::same_bytes(p0), p1) }

    pub unsafe fn increment(mut type_: Type, t: *mut Typer) -> Type {
        type_ = Self::to_numeric(type_, t);
        if Type::is(&raw const type_, Type::number()) {
            return Self::number_add(type_, (*(*t).cache).singleton_one, t);
        }
        if Type::is(&raw const type_, Type::bigint()) {
            return Type::bigint();
        }
        Type::numeric()
    }

    pub unsafe fn increment_plain(p0: usize, p1: *mut Typer) -> Type { Self::increment(rt::same_bytes(p0), p1) }

    pub unsafe fn negate(mut type_: Type, t: *mut Typer) -> Type {
        type_ = Self::to_numeric(type_, t);
        if Type::is(&raw const type_, Type::number()) {
            return Self::number_multiply(type_, (*(*t).cache).singleton_minus_one, t);
        }
        if Type::is(&raw const type_, Type::bigint()) {
            return Type::bigint();
        }
        Type::numeric()
    }

    pub unsafe fn negate_plain(p0: usize, p1: *mut Typer) -> Type { Self::negate(rt::same_bytes(p0), p1) }

    // Type conversion.

    pub unsafe fn to_primitive(type_: Type, t: *mut Typer) -> Type {
        if Type::is(&raw const type_, Type::primitive()) && !Type::maybe(&raw const type_, Type::receiver()) {
            return type_;
        }
        Type::primitive()
    }

    pub unsafe fn to_boolean_plain(p0: usize, p1: *mut Typer) -> Type { Self::to_boolean(rt::same_bytes(p0), p1) }

    pub unsafe fn to_boolean(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::to_boolean(Typer::operation_typer(t), type_)
    }

    pub unsafe fn to_integer(mut type_: Type, t: *mut Typer) -> Type {
        // ES6 section 7.1.4 ToInteger ( argument )
        type_ = Self::to_number(type_, t);
        if Type::is(&raw const type_, (*(*t).cache).integer) {
            return type_;
        }
        if Type::is(&raw const type_, (*(*t).cache).integer_or_minus_zero_or_nan) {
            return Type::union_(
                Type::intersect(type_, (*(*t).cache).integer, Typer::zone(t)),
                (*(*t).cache).singleton_zero,
                Typer::zone(t),
            );
        }
        (*(*t).cache).integer
    }

    pub unsafe fn to_length(mut type_: Type, t: *mut Typer) -> Type {
        // ES6 section 7.1.15 ToLength ( argument )
        type_ = Self::to_integer(type_, t);
        if type_.is_none() {
            return type_;
        }
        let mut min = Type::min(&raw const type_);
        let mut max = Type::max(&raw const type_);
        if max <= 0.0 {
            return Type::constant(0.0, Typer::zone(t));
        }
        if min >= MAX_SAFE_INTEGER {
            return Type::constant(MAX_SAFE_INTEGER, Typer::zone(t));
        }
        if min <= 0.0 {
            min = 0.0;
        }
        if max >= MAX_SAFE_INTEGER {
            max = MAX_SAFE_INTEGER;
        }
        Type::range_f64(min, max, Typer::zone(t))
    }

    pub unsafe fn to_length_plain(p0: usize, p1: *mut Typer) -> Type { Self::to_length(rt::same_bytes(p0), p1) }

    pub unsafe fn to_name(mut type_: Type, t: *mut Typer) -> Type {
        // ES6 section 7.1.14 ToPropertyKey ( argument )
        type_ = Self::to_primitive(type_, t);
        if Type::is(&raw const type_, Type::name()) {
            return type_;
        }
        if Type::maybe(&raw const type_, Type::symbol()) {
            return Type::name();
        }
        Self::to_string(type_, t)
    }

    pub unsafe fn to_name_plain(p0: usize, p1: *mut Typer) -> Type { Self::to_name(rt::same_bytes(p0), p1) }

    pub unsafe fn to_number_plain(p0: usize, p1: *mut Typer) -> Type { Self::to_number(rt::same_bytes(p0), p1) }

    pub unsafe fn to_number(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::to_number(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn to_number_convert_bigint_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::to_number_convert_bigint(rt::same_bytes(p0), p1)
    }

    pub unsafe fn to_number_convert_bigint(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::to_number_convert_bigint(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn to_bigint_plain(p0: usize, p1: *mut Typer) -> Type { Self::to_bigint(rt::same_bytes(p0), p1) }

    pub unsafe fn to_bigint(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::to_bigint(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn to_bigint_convert_number_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::to_bigint_convert_number(rt::same_bytes(p0), p1)
    }

    pub unsafe fn to_bigint_convert_number(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::to_bigint_convert_number(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn to_numeric_plain(p0: usize, p1: *mut Typer) -> Type { Self::to_numeric(rt::same_bytes(p0), p1) }

    pub unsafe fn to_numeric(type_: Type, t: *mut Typer) -> Type {
        OperationTyper::to_numeric(&raw mut (*t).operation_typer, type_)
    }

    pub unsafe fn to_object_plain(p0: usize, p1: *mut Typer) -> Type { Self::to_object(rt::same_bytes(p0), p1) }

    pub unsafe fn to_object(type_: Type, t: *mut Typer) -> Type {
        // ES6 section 7.1.13 ToObject ( argument )
        if Type::is(&raw const type_, Type::receiver()) {
            return type_;
        }
        if Type::is(&raw const type_, Type::primitive()) {
            return Type::string_wrapper_or_other_object();
        }
        if !Type::maybe(&raw const type_, Type::other_undetectable()) {
            return Type::detectable_receiver();
        }
        Type::receiver()
    }

    pub unsafe fn to_string(mut type_: Type, t: *mut Typer) -> Type {
        // ES6 section 7.1.12 ToString ( argument )
        type_ = Self::to_primitive(type_, t);
        if Type::is(&raw const type_, Type::string()) {
            return type_;
        }
        Type::string()
    }

    pub unsafe fn to_string_plain(p0: usize, p1: *mut Typer) -> Type { Self::to_string(rt::same_bytes(p0), p1) }

    pub unsafe fn object_is_array_buffer_view_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_array_buffer_view(rt::same_bytes(p0), p1)
    }

    // Type checks.

    pub unsafe fn object_is_array_buffer_view(type_: Type, t: *mut Typer) -> Type {
        // TODO(turbofan): Introduce a Type::ArrayBufferView?
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::typed_array()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::typed_array()) && !Type::maybe(&raw const type_, Type::other_object()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_bigint_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_bigint(rt::same_bytes(p0), p1)
    }

    pub unsafe fn object_is_bigint(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::bigint()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::bigint()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_callable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_callable(rt::same_bytes(p0), p1)
    }

    pub unsafe fn object_is_callable(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::callable()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::callable()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_constructor_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_constructor(rt::same_bytes(p0), p1)
    }

    pub unsafe fn object_is_constructor(type_: Type, t: *mut Typer) -> Type {
        // TODO(turbofan): Introduce a Type::Constructor?
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is_heap_constant()
            && MapRef::is_constructor(&HeapObjectRef::map(
                &HeapConstantType::ref_(Type::as_heap_constant(&raw const type_)),
                Typer::broker(t),
            ))
        {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::callable()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_detectable_callable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_detectable_callable(rt::same_bytes(p0), p1)
    }

    pub unsafe fn object_is_detectable_callable(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::detectable_callable()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::detectable_callable()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_minus_zero_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_minus_zero(rt::same_bytes(p0), p1)
    }

    pub unsafe fn object_is_minus_zero(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::minus_zero()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::minus_zero()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn number_is_minus_zero_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_is_minus_zero(rt::same_bytes(p0), p1)
    }

    pub unsafe fn number_is_minus_zero(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::minus_zero()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::minus_zero()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_nan_plain(p0: usize, p1: *mut Typer) -> Type { Self::object_is_nan(rt::same_bytes(p0), p1) }

    pub unsafe fn object_is_nan(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::nan()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::nan()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn number_is_nan_plain(p0: usize, p1: *mut Typer) -> Type { Self::number_is_nan(rt::same_bytes(p0), p1) }

    pub unsafe fn number_is_nan(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::nan()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::nan()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_non_callable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_non_callable(rt::same_bytes(p0), p1)
    }

    pub unsafe fn object_is_non_callable(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::non_callable()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::non_callable()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_number_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_number(rt::same_bytes(p0), p1)
    }

    pub unsafe fn object_is_number(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::number()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::number()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_receiver_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_receiver(rt::same_bytes(p0), p1)
    }

    pub unsafe fn object_is_receiver(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::receiver()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::receiver()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_smi_plain(p0: usize, p1: *mut Typer) -> Type { Self::object_is_smi(rt::same_bytes(p0), p1) }

    pub unsafe fn object_is_smi(type_: Type, t: *mut Typer) -> Type {
        if !Type::maybe(&raw const type_, Type::signed_small()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_string_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_string(rt::same_bytes(p0), p1)
    }

    pub unsafe fn object_is_string(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::string()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::string()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_symbol_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_symbol(rt::same_bytes(p0), p1)
    }

    pub unsafe fn object_is_symbol(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::symbol()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::symbol()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_undetectable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_undetectable(rt::same_bytes(p0), p1)
    }

    pub unsafe fn object_is_undetectable(type_: Type, t: *mut Typer) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if Type::is(&raw const type_, Type::undetectable()) {
            return (*t).singleton_true;
        }
        if !Type::maybe(&raw const type_, Type::undetectable()) {
            return (*t).singleton_false;
        }
        Type::boolean()
    }

    // -----------------------------------------------------------------------------

    // Control operators.

    #[inline]
    pub unsafe fn type_start(this: *mut Self, node: *mut Node) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_if_exception(this: *mut Self, node: *mut Node) -> Type { Type::non_internal() }

    // Common operators.

    #[inline]
    pub unsafe fn type_parameter(this: *mut Self, node: *mut Node) -> Type {
        let start = StartNode::new(Node::input_at(node, 0));
        let index = parameter_index_of(Node::op(node));
        if index == Linkage::JS_CALL_CLOSURE_PARAM_INDEX {
            return Type::function();
        } else if index == 0 {
            if bitand_4::<TyperFlag, u8>(Typer::flags((*this).typer), TyperFlag::ThisIsReceiver).to_u8() != 0 {
                return Type::receiver();
            } else {
                // Parameter[this] can be a hole type for derived class constructors.
                return Type::union_(Type::hole(), Type::non_internal(), Typer::zone((*this).typer));
            }
        } else if index == start.new_target_parameter_index() {
            if bitand_4::<TyperFlag, u8>(Typer::flags((*this).typer), TyperFlag::NewTargetIsReceiver).to_u8() != 0 {
                return Type::receiver();
            } else {
                return Type::union_(Type::receiver(), Type::undefined(), Typer::zone((*this).typer));
            }
        } else if index == start.arg_count_parameter_index() {
            return Type::range_f64(0.0, FixedArray::MAX_LENGTH as f64, Typer::zone((*this).typer));
        } else if index == start.context_parameter_index() {
            return Type::other_internal();
        }
        // Maglev parameter elision can insert OptimizedOut holes.
        Type::union_(Type::non_internal(), Type::hole(), Typer::zone((*this).typer))
    }

    #[inline]
    pub unsafe fn type_osr_value(this: *mut Self, node: *mut Node) -> Type {
        if osr_value_index_of(Node::op(node)) == Linkage::OSR_CONTEXT_SPILL_SLOT_INDEX {
            Type::other_internal()
        } else {
            Type::any()
        }
    }

    #[inline]
    pub unsafe fn type_retain(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_int32_constant(this: *mut Self, node: *mut Node) -> Type { Type::machine() }

    #[inline]
    pub unsafe fn type_int64_constant(this: *mut Self, node: *mut Node) -> Type { Type::machine() }

    #[inline]
    pub unsafe fn type_tagged_index_constant(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_relocatable_int32_constant(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_relocatable_int64_constant(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_float32_constant(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_float64_constant(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_number_constant(this: *mut Self, node: *mut Node) -> Type {
        let number = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(node));
        Type::constant(number, Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_heap_constant(this: *mut Self, node: *mut Node) -> Type {
        Self::type_constant(this, Handle::<Object>::from_handle::<HeapObject>(heap_constant_of(Node::op(node))))
    }

    #[inline]
    pub unsafe fn type_compressed_heap_constant(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_trusted_heap_constant(this: *mut Self, node: *mut Node) -> Type {
        Self::type_constant(this, Handle::<Object>::from_handle::<HeapObject>(heap_constant_of(Node::op(node))))
    }

    #[inline]
    pub unsafe fn type_external_constant(this: *mut Self, node: *mut Node) -> Type { Type::external_pointer() }

    #[inline]
    pub unsafe fn type_pointer_constant(this: *mut Self, node: *mut Node) -> Type { Type::external_pointer() }

    #[inline]
    pub unsafe fn type_select(this: *mut Self, node: *mut Node) -> Type {
        Type::union_(Self::operand(this, node, 1), Self::operand(this, node, 2), Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_phi(this: *mut Self, node: *mut Node) -> Type {
        let arity = Operator::value_input_count(Node::op(node));
        let mut type_ = Self::operand(this, node, 0);
        for i in 1..arity {
            type_ = Type::union_(type_, Self::operand(this, node, i), Self::zone(this));
        }
        type_
    }

    #[inline]
    pub unsafe fn type_enter_machine_graph(this: *mut Self, node: *mut Node) -> Type { Type::machine() }

    #[inline]
    pub unsafe fn type_exit_machine_graph(this: *mut Self, node: *mut Node) -> Type {
        *ExitMachineGraphParameters::output_type(exit_machine_graph_parameters_of(Node::op(node)))
    }

    #[inline]
    pub unsafe fn type_induction_variable_phi(this: *mut Self, node: *mut Node) -> Type {
        let arity = Operator::control_input_count(Node::op(NodeProperties::get_control_input(node, 0)));
        let initial_type = Self::operand(this, node, 0);
        let increment_type = Self::operand(this, node, 2);
        // Fallback to normal phi typing in a variety of cases:
        // - when the induction variable is not initially of type Integer, because we
        //   want to work with ranges in the algorithm below.
        // - when the increment is zero, because in that case normal phi typing will
        //   generally yield a more precise type.
        // - when the induction variable can become NaN (through addition/subtraction
        //   of opposing infinities), because the code below can't handle that case.
        if initial_type.is_none()
            || Type::is(&raw const increment_type, (*(*(*this).typer).cache).singleton_zero)
            || !Type::is(&raw const initial_type, (*(*(*this).typer).cache).integer)
            || !Type::is(&raw const increment_type, (*(*(*this).typer).cache).integer)
            || Type::min(&raw const increment_type) == -f64::INFINITY
            || Type::max(&raw const increment_type) == f64::INFINITY
        {
            // Unfortunately, without baking in the previous type, monotonicity might be
            // violated because we might not yet have retyped the incrementing operation
            // even though the increment's type might been already reflected in the
            // induction variable phi.
            let mut type_: Type =
                if NodeProperties::is_typed(node) { NodeProperties::get_type(node) } else { Type::none() };
            for i in 0..arity {
                type_ = Type::union_(type_, Self::operand(this, node, i), Self::zone(this));
            }
            return type_;
        }
        let res = MapInductionVariable::find_const::<(), ()>(
            LoopVariableOptimizer::induction_variables((*this).induction_vars) as *const MapInductionVariable,
            &(Node::id(node) as i32),
        );
        let induction_var =
            (*__map_const_iterator::<TreeConstIteratorI32ValueTypeInductionVariable>::arrow(&raw const res)).second;
        let arithmetic_type = InductionVariable::type_(induction_var);
        let mut min: f64 = -f64::INFINITY;
        let mut max: f64 = f64::INFINITY;
        let increment_min: f64;
        let increment_max: f64;
        if matches!(arithmetic_type, ArithmeticType::Addition) {
            increment_min = Type::min(&raw const increment_type);
            increment_max = Type::max(&raw const increment_type);
        } else {
            increment_min = -Type::max(&raw const increment_type);
            increment_max = -Type::min(&raw const increment_type);
        }
        if increment_min >= 0.0 {
            // Increasing sequence.
            min = Type::min(&raw const initial_type);
            let range = InductionVariable::upper_bounds(induction_var);
            for bound in rt::values(
                ZoneVector::<InductionVariableBound>::begin_const(range),
                ZoneVector::<InductionVariableBound>::end_const(range),
            ) {
                let bound_type = Self::type_or_none(this, bound.bound);
                // If the type is not an integer, just skip the bound.
                if !Type::is(&raw const bound_type, (*(*(*this).typer).cache).integer) {
                    continue;
                }
                // If the type is not inhabited, then we can take the initial value.
                if bound_type.is_none() {
                    max = Type::max(&raw const initial_type);
                    break;
                }
                let mut bound_max = Type::max(&raw const bound_type);
                if matches!(bound.kind, ConstraintKind::Strict) {
                    bound_max -= 1.0;
                }
                max = rt::min(max, bound_max + increment_max);
            }
            // The upper bound must be at least the initial value's upper bound.
            max = rt::max(max, Type::max(&raw const initial_type));
        } else if increment_max <= 0.0 {
            // Decreasing sequence.
            max = Type::max(&raw const initial_type);
            let range = InductionVariable::lower_bounds(induction_var);
            for bound in rt::values(
                ZoneVector::<InductionVariableBound>::begin_const(range),
                ZoneVector::<InductionVariableBound>::end_const(range),
            ) {
                let bound_type = Self::type_or_none(this, bound.bound);
                // If the type is not an integer, just skip the bound.
                if !Type::is(&raw const bound_type, (*(*(*this).typer).cache).integer) {
                    continue;
                }
                // If the type is not inhabited, then we can take the initial value.
                if bound_type.is_none() {
                    min = Type::min(&raw const initial_type);
                    break;
                }
                let mut bound_min = Type::min(&raw const bound_type);
                if matches!(bound.kind, ConstraintKind::Strict) {
                    bound_min += 1.0;
                }
                min = rt::max(min, bound_min + increment_min);
            }
            // The lower bound must be at most the initial value's lower bound.
            min = rt::min(min, Type::min(&raw const initial_type));
        } else {
            // If the increment can be both positive and negative, the variable can go
            // arbitrarily far. Use the maximal range in that case. Note that this may
            // be less precise than what ordinary typing would produce.
            min = -f64::INFINITY;
            max = f64::INFINITY;
        }
        if FlagValues::TRACE_TURBO_LOOP.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 3>(
                    shl_3::<StdoutStream, f64>(
                        shl::<StdoutStream, 3>(
                            shl_3::<StdoutStream, f64>(
                                shl::<StdoutStream, 4>(
                                    shl_3::<StdoutStream, u32>(
                                        shl::<StdoutStream, 10>(
                                            shl_2::<StdoutStream, *const i8, CharTraitsI8>(
                                                shl::<StdoutStream, 22>(
                                                    shl_3::<StdoutStream, u32>(
                                                        shl::<StdoutStream, 7>(
                                                            shl_stdout_stream::<__iom_t5, i8, CharTraitsI8>(
                                                                t.live(),
                                                                setprecision_2(10),
                                                            ),
                                                            rt::literal(b"Loop (\0"),
                                                        ),
                                                        Node::id(NodeProperties::get_control_input(node, 0)),
                                                    ),
                                                    rt::literal(b") variable bounds in \0"),
                                                ),
                                                if matches!(arithmetic_type, ArithmeticType::Addition) {
                                                    c"addition".as_ptr()
                                                } else {
                                                    c"subtraction".as_ptr()
                                                },
                                            ),
                                            rt::literal(b" for phi \0"),
                                        ),
                                        Node::id(node),
                                    ),
                                    rt::literal(b": (\0"),
                                ),
                                min,
                            ),
                            rt::literal(b", \0"),
                        ),
                        max,
                    ),
                    rt::literal(b")\n\0"),
                );
            }
        }
        Type::range_f64(min, max, Typer::zone((*this).typer))
    }

    pub unsafe fn induction_variable_phi_type_is_prefixed_point(
        this: *mut Self,
        induction_var: *mut InductionVariable,
    ) -> bool {
        let node = InductionVariable::phi(induction_var);
        let arith = Node::input_at(node, 1);
        let mut type_ = NodeProperties::get_type(node);
        let initial_type = Self::operand(this, node, 0);
        let arith_type = Self::operand(this, node, 1);
        let increment_type = Self::operand(this, node, 2);
        // Intersect {type} with useful bounds.
        let range = InductionVariable::upper_bounds(induction_var);
        for bound in rt::values(
            ZoneVector::<InductionVariableBound>::begin_const(range),
            ZoneVector::<InductionVariableBound>::end_const(range),
        ) {
            let mut bound_type = Self::type_or_none(this, bound.bound);
            if !Type::is(&raw const bound_type, (*(*(*this).typer).cache).integer) {
                continue;
            }
            if !bound_type.is_none() {
                bound_type = Type::range_f64(
                    -f64::INFINITY,
                    Type::max(&raw const bound_type) - matches!(bound.kind, ConstraintKind::Strict) as i32 as f64,
                    Self::zone(this),
                );
            }
            type_ = Type::intersect(type_, bound_type, Typer::zone((*this).typer));
        }
        let range_2 = InductionVariable::lower_bounds(induction_var);
        for bound in rt::values(
            ZoneVector::<InductionVariableBound>::begin_const(range_2),
            ZoneVector::<InductionVariableBound>::end_const(range_2),
        ) {
            let mut bound_type = Self::type_or_none(this, bound.bound);
            if !Type::is(&raw const bound_type, (*(*(*this).typer).cache).integer) {
                continue;
            }
            if !bound_type.is_none() {
                bound_type = Type::range_f64(
                    Type::min(&raw const bound_type) + matches!(bound.kind, ConstraintKind::Strict) as i32 as f64,
                    f64::INFINITY,
                    Typer::zone((*this).typer),
                );
            }
            type_ = Type::intersect(type_, bound_type, Typer::zone((*this).typer));
        }
        if arith_type.is_none() {
            type_ = Type::none();
        } else {
            // We support a few additional type conversions on the lhs of the arithmetic
            // operation. This needs to be kept in sync with the corresponding code in
            // {LoopVariableOptimizer::try_get_induction_variable}.
            let arith_input = Node::input_at(arith, 0);
            match Node::opcode(arith_input) {
                IrOpcodeValue::SpeculativeToNumber => {
                    type_ = OperationTyper::speculative_to_number(&raw mut (*(*this).typer).operation_typer, type_);
                }
                IrOpcodeValue::JSToNumber => {
                    type_ = OperationTyper::to_number(&raw mut (*(*this).typer).operation_typer, type_);
                }
                IrOpcodeValue::JSToNumberConvertBigInt => {
                    type_ = OperationTyper::to_number_convert_bigint(&raw mut (*(*this).typer).operation_typer, type_);
                }
                _ => {}
            }
            // Apply ordinary typing to the "increment" operation.
            // clang-format off
            match Node::opcode(arith) {
                IrOpcodeValue::JSAdd => {
                    type_ = Self::type_js_add(this, type_, increment_type);
                }
                IrOpcodeValue::JSSubtract => {
                    type_ = Self::type_js_subtract(this, type_, increment_type);
                }
                IrOpcodeValue::NumberAdd => {
                    type_ = Self::type_number_add(this, type_, increment_type);
                }
                IrOpcodeValue::NumberSubtract => {
                    type_ = Self::type_number_subtract(this, type_, increment_type);
                }
                IrOpcodeValue::SpeculativeNumberAdd => {
                    type_ = Self::type_speculative_number_add(this, type_, increment_type);
                }
                IrOpcodeValue::SpeculativeNumberSubtract => {
                    type_ = Self::type_speculative_number_subtract(this, type_, increment_type);
                }
                IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd => {
                    type_ = Self::type_speculative_additive_safe_integer_add(this, type_, increment_type);
                }
                IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract => {
                    type_ = Self::type_speculative_additive_safe_integer_subtract(this, type_, increment_type);
                }
                IrOpcodeValue::SpeculativeSmallIntegerAdd => {
                    type_ = Self::type_speculative_small_integer_add(this, type_, increment_type);
                }
                IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                    type_ = Self::type_speculative_small_integer_subtract(this, type_, increment_type);
                }
                _ => {
                    unreachable!();
                }
            }
            // clang-format on
        }
        type_ = Type::union_(initial_type, type_, Typer::zone((*this).typer));
        Type::is(&raw const type_, NodeProperties::get_type(node))
    }

    #[inline]
    pub unsafe fn type_effect_phi(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_loop_exit(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_loop_exit_value(this: *mut Self, node: *mut Node) -> Type { Self::operand(this, node, 0) }

    #[inline]
    pub unsafe fn type_loop_exit_effect(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_ensure_writable_fast_elements(this: *mut Self, node: *mut Node) -> Type {
        Self::operand(this, node, 1)
    }

    #[inline]
    pub unsafe fn type_maybe_grow_fast_elements(this: *mut Self, node: *mut Node) -> Type {
        Self::operand(this, node, 1)
    }

    #[inline]
    pub unsafe fn type_transition_elements_kind(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_transition_elements_kind_or_check_map(this: *mut Self, node: *mut Node) -> Type {
        unreachable!()
    }

    #[inline]
    pub unsafe fn type_checkpoint(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_begin_region(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_finish_region(this: *mut Self, node: *mut Node) -> Type { Self::operand(this, node, 0) }

    #[inline]
    pub unsafe fn type_frame_state(this: *mut Self, node: *mut Node) -> Type {
        // TODO(rossberg): Ideally FrameState wouldn't have a value output.
        Type::internal()
    }

    #[inline]
    pub unsafe fn type_state_values(this: *mut Self, node: *mut Node) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_typed_state_values(this: *mut Self, node: *mut Node) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_object_id(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_arguments_elements_state(this: *mut Self, node: *mut Node) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_arguments_length_state(this: *mut Self, node: *mut Node) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_object_state(this: *mut Self, node: *mut Node) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_typed_object_state(this: *mut Self, node: *mut Node) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_call(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_fast_api_call(this: *mut Self, node: *mut Node) -> Type {
        let op_params = fast_api_call_parameters_of(Node::op(node));
        let c_signature = FastApiCallParameters::c_function(op_params).signature;
        let return_type = *CFunctionInfo::return_info(c_signature);
        match return_type.get_type() {
            c_type_info_type::BOOL => return Type::boolean(),
            c_type_info_type::FLOAT32 | c_type_info_type::FLOAT64 => return Type::number(),
            c_type_info_type::INT32 => return Type::signed32(),
            c_type_info_type::INT64 => {
                if matches!((*c_signature).get_int64_representation(), Int64Representation::BigInt) {
                    return Type::signed_bigint64();
                }
                return Type::number();
            }
            c_type_info_type::SEQ_ONE_BYTE_STRING => return Type::string(),
            c_type_info_type::UINT32 => return Type::unsigned32(),
            c_type_info_type::UINT64 => {
                if matches!((*c_signature).get_int64_representation(), Int64Representation::BigInt) {
                    return Type::unsigned_bigint64();
                }
                return Type::number();
            }
            c_type_info_type::UINT8 => return Type::unsigned_small(),
            c_type_info_type::ANY => {
                // This type is only supposed to be used for parameters, not returns.
                unreachable!();
            }
            c_type_info_type::POINTER
            | c_type_info_type::API_OBJECT
            | c_type_info_type::V8_VALUE
            | c_type_info_type::VOID => return Type::any(),
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn type_get_continuation_preserved_embedder_data(this: *mut Self, node: *mut Node) -> Type {
        Type::any()
    }

    #[inline]
    pub unsafe fn type_set_continuation_preserved_embedder_data(this: *mut Self, node: *mut Node) -> Type {
        unreachable!()
    }

    #[inline]
    pub unsafe fn type_js_wasm_call(this: *mut Self, node: *mut Node) -> Type {
        let op_params = js_wasm_call_parameters_of(Node::op(node));
        let module = NativeModule::module(JSWasmCallParameters::native_module(op_params));
        let func = VectorWasmFunction::index_const(
            &raw const (*module).functions,
            JSWasmCallParameters::function_index(op_params) as usize,
        );
        if Signature::<ValueType>::return_count((*func).sig) == 0 {
            return Type::any();
        }
        let return_type = Signature::<ValueType>::get_return((*func).sig, 0);
        JSWasmCallNode::type_for_wasm_return_kind(return_type.base.kind())
    }

    #[inline]
    pub unsafe fn type_projection(this: *mut Self, node: *mut Node) -> Type {
        let type_ = Self::operand(this, node, 0);
        if Type::is(&raw const type_, Type::none()) {
            return Type::none();
        }
        let index = projection_index_of(Node::op(node)) as i32;
        if type_.is_tuple() && index < (*Type::as_tuple(&raw const type_)).arity() {
            return (*Type::as_tuple(&raw const type_)).element(index);
        }
        Type::any()
    }

    #[inline]
    pub unsafe fn type_map_guard(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_type_guard(this: *mut Self, node: *mut Node) -> Type {
        let type_ = Self::operand(this, node, 0);
        OperationTyper::type_type_guard(Typer::operation_typer((*this).typer), Node::op(node), type_)
    }

    #[inline]
    pub unsafe fn type_dead(this: *mut Self, node: *mut Node) -> Type { Type::none() }

    #[inline]
    pub unsafe fn type_dead_value(this: *mut Self, node: *mut Node) -> Type { Type::none() }

    #[inline]
    pub unsafe fn type_unreachable(this: *mut Self, node: *mut Node) -> Type { Type::none() }

    #[inline]
    pub unsafe fn type_plug(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_major_gc_for_compiler_testing(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_static_assert(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_load_trusted_pointer(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_sl_verifier_hint(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    // JS comparison operators.

    pub unsafe fn js_equal_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if Type::is(&raw const lhs, Type::nan()) || Type::is(&raw const rhs, Type::nan()) {
            return (*t).singleton_false;
        }
        if Type::is(&raw const lhs, Type::null_or_undefined()) && Type::is(&raw const rhs, Type::null_or_undefined()) {
            return (*t).singleton_true;
        }
        if Type::is(&raw const lhs, Type::number())
            && Type::is(&raw const rhs, Type::number())
            && (Type::max(&raw const lhs) < Type::min(&raw const rhs)
                || Type::min(&raw const lhs) > Type::max(&raw const rhs))
        {
            return (*t).singleton_false;
        }
        if Type::is_singleton(&raw const lhs) && Type::is(&raw const rhs, lhs) {
            // Types are equal and are inhabited only by a single semantic value,
            // which is not nan due to the earlier check.
            return (*t).singleton_true;
        }
        Type::boolean()
    }

    pub unsafe fn js_strict_equal_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::strict_equal(Typer::operation_typer(t), lhs, rhs)
    }

    /// The ECMA_SCRIPT specification defines the four relational comparison operators
    /// (<, <=, >=, >) with the help of a single abstract one.  It behaves like <
    /// but returns undefined when the inputs cannot be compared.
    /// We implement the typing analogously.
    pub unsafe fn js_compare_typer(mut lhs: Type, mut rhs: Type, t: *mut Typer) -> FlagsFooEnum {
        lhs = Self::to_primitive(lhs, t);
        rhs = Self::to_primitive(rhs, t);
        if Type::maybe(&raw const lhs, Type::string()) && Type::maybe(&raw const rhs, Type::string()) {
            return bitor_2::<VisitorComparisonOutcomeFlags>(
                FlagsFooEnum::from_flag(Self::COMPARISON_TRUE),
                FlagsFooEnum::from_flag(Self::COMPARISON_FALSE),
            );
        }
        lhs = Self::to_numeric(lhs, t);
        rhs = Self::to_numeric(rhs, t);
        if Type::is(&raw const lhs, Type::number()) && Type::is(&raw const rhs, Type::number()) {
            return Self::number_compare_typer(lhs, rhs, t);
        }
        bitor_2::<VisitorComparisonOutcomeFlags>(
            bitor_2::<VisitorComparisonOutcomeFlags>(
                FlagsFooEnum::from_flag(Self::COMPARISON_TRUE),
                FlagsFooEnum::from_flag(Self::COMPARISON_FALSE),
            ),
            FlagsFooEnum::from_flag(Self::COMPARISON_UNDEFINED),
        )
    }

    pub unsafe fn number_compare_typer(lhs: Type, rhs: Type, t: *mut Typer) -> FlagsFooEnum {
        if lhs.is_none() || rhs.is_none() {
            return FlagsFooEnum::new();
        }
        // Shortcut for NaNs.
        if Type::is(&raw const lhs, Type::nan()) || Type::is(&raw const rhs, Type::nan()) {
            return FlagsFooEnum::from_flag(Self::COMPARISON_UNDEFINED);
        }
        let mut result: FlagsFooEnum = if lhs.is_heap_constant() && Type::is(&raw const rhs, lhs) {
            // Types are equal and are inhabited only by a single semantic value.
            FlagsFooEnum::from_flag(Self::COMPARISON_FALSE)
        } else if Type::min(&raw const lhs) >= Type::max(&raw const rhs) {
            FlagsFooEnum::from_flag(Self::COMPARISON_FALSE)
        } else if Type::max(&raw const lhs) < Type::min(&raw const rhs) {
            FlagsFooEnum::from_flag(Self::COMPARISON_TRUE)
        } else {
            return bitor_2::<VisitorComparisonOutcomeFlags>(
                bitor_2::<VisitorComparisonOutcomeFlags>(
                    FlagsFooEnum::from_flag(Self::COMPARISON_TRUE),
                    FlagsFooEnum::from_flag(Self::COMPARISON_FALSE),
                ),
                FlagsFooEnum::from_flag(Self::COMPARISON_UNDEFINED),
            );
        };
        // Add the undefined if we could see NaN.
        if Type::maybe(&raw const lhs, Type::nan()) || Type::maybe(&raw const rhs, Type::nan()) {
            FlagsFooEnum::bitor_assign(&raw mut result, Self::COMPARISON_UNDEFINED);
        }
        result
    }

    pub unsafe fn js_less_than_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::falsify_undefined(Self::js_compare_typer(lhs, rhs, t), t)
    }

    pub unsafe fn js_greater_than_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::falsify_undefined(Self::js_compare_typer(rhs, lhs, t), t)
    }

    pub unsafe fn js_less_than_or_equal_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::falsify_undefined(Self::invert(Self::js_compare_typer(rhs, lhs, t), t), t)
    }

    pub unsafe fn js_greater_than_or_equal_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::falsify_undefined(Self::invert(Self::js_compare_typer(lhs, rhs, t), t), t)
    }

    // JS bitwise operators.

    pub unsafe fn js_bitwise_or_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_bitwise_or_plain))
    }

    pub unsafe fn js_bitwise_and_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_bitwise_and_plain))
    }

    pub unsafe fn js_bitwise_xor_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_bitwise_xor_plain))
    }

    pub unsafe fn js_shift_left_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_shift_left_plain))
    }

    pub unsafe fn js_shift_right_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_shift_right_plain))
    }

    pub unsafe fn js_shift_right_logical_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::number_shift_right_logical(Self::to_number(lhs, t), Self::to_number(rhs, t), t)
    }

    // JS arithmetic operators.

    pub unsafe fn js_add_typer(mut lhs: Type, mut rhs: Type, t: *mut Typer) -> Type {
        lhs = Self::to_primitive(lhs, t);
        rhs = Self::to_primitive(rhs, t);
        if Type::maybe(&raw const lhs, Type::string()) || Type::maybe(&raw const rhs, Type::string()) {
            if Type::is(&raw const lhs, Type::string()) || Type::is(&raw const rhs, Type::string()) {
                return Type::string();
            } else {
                return Type::numeric_or_string();
            }
        }
        // The addition must be numeric.
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_add_plain))
    }

    pub unsafe fn js_subtract_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_subtract_plain))
    }

    pub unsafe fn js_multiply_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_multiply_plain))
    }

    pub unsafe fn js_divide_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_divide_plain))
    }

    pub unsafe fn js_modulus_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_modulus_plain))
    }

    pub unsafe fn js_exponentiate_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        // TODO(neis): Refine using binary_number_op_typer?
        Type::numeric()
    }

    #[inline]
    pub unsafe fn type_js_bitwise_not(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::bitwise_not_plain))
    }

    #[inline]
    pub unsafe fn type_js_decrement(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::decrement_plain))
    }

    #[inline]
    pub unsafe fn type_js_increment(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::increment_plain))
    }

    #[inline]
    pub unsafe fn type_js_negate(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::negate_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_length(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::to_length_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_name(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::to_name_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_number(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::to_number_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_number_convert_bigint(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::to_number_convert_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_bigint(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::to_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_bigint_convert_number(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::to_bigint_convert_number_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_numeric(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::to_numeric_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_object(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::to_object_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_string(this: *mut Self, input: Type) -> Type {
        Self::type_unary_op_type(this, input, Some(Self::to_string_plain))
    }

    #[inline]
    pub unsafe fn type_type_of(this: *mut Self, node: *mut Node) -> Type { Type::internalized_string() }

    // JS conversion operators.

    #[inline]
    pub unsafe fn type_to_boolean(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::to_boolean_plain))
    }

    // JS object operators.

    #[inline]
    pub unsafe fn type_js_create(this: *mut Self, node: *mut Node) -> Type { Type::object() }

    #[inline]
    pub unsafe fn type_js_create_arguments(this: *mut Self, node: *mut Node) -> Type {
        match *create_arguments_type_of(Node::op(node)) {
            CreateArgumentsType::RestParameter => Type::array(),
            CreateArgumentsType::MappedArguments | CreateArgumentsType::UnmappedArguments => Type::other_object(),
        }
    }

    #[inline]
    pub unsafe fn type_js_create_array(this: *mut Self, node: *mut Node) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_create_array_iterator(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_async_function_object(this: *mut Self, node: *mut Node) -> Type {
        Type::other_object()
    }

    #[inline]
    pub unsafe fn type_js_create_collection_iterator(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_bound_function(this: *mut Self, node: *mut Node) -> Type { Type::bound_function() }

    #[inline]
    pub unsafe fn type_js_create_generator_object(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_closure(this: *mut Self, node: *mut Node) -> Type {
        let shared = JSCreateClosureNode::new(node).shared_info();
        if is_class_constructor(SharedFunctionInfoRef::kind(&raw const shared)) {
            Type::class_constructor()
        } else {
            Type::callable_function()
        }
    }

    #[inline]
    pub unsafe fn type_js_create_iter_result_object(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_string_iterator(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_key_value_array(this: *mut Self, node: *mut Node) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_create_object(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_string_wrapper(this: *mut Self, node: *mut Node) -> Type { Type::string_wrapper() }

    #[inline]
    pub unsafe fn type_js_create_promise(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_typed_array(this: *mut Self, node: *mut Node) -> Type { Type::typed_array() }

    #[inline]
    pub unsafe fn type_js_create_literal_array(this: *mut Self, node: *mut Node) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_create_empty_literal_array(this: *mut Self, node: *mut Node) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_create_array_from_iterable(this: *mut Self, node: *mut Node) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_create_literal_object(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_empty_literal_object(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_clone_object(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_literal_regexp(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_get_template_object(this: *mut Self, node: *mut Node) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_load_property(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_load_named(this: *mut Self, node: *mut Node) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_js_load_named_from_super(this: *mut Self, node: *mut Node) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_js_load_global(this: *mut Self, node: *mut Node) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_js_parse_int(this: *mut Self, input: Type) -> Type { Type::number() }

    #[inline]
    pub unsafe fn type_js_regexp_test(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    /// Returns a somewhat larger range if we previously assigned
    /// a (smaller) range to this node. This is used  to speed up
    /// the fixpoint calculation in case there appears to be a loop
    /// in the graph. In the current implementation, we are
    /// increasing the limits to the closest power of two.
    pub unsafe fn weaken(this: *mut Self, node: *mut Node, current_type: Type, previous_type: Type) -> Type {
        const { assert!(rt::len(WEAKEN_MIN_LIMITS.p()) == rt::len(WEAKEN_MAX_LIMITS.p())) };
        // If the types have nothing to do with integers, return the types.
        let integer = (*(*(*this).typer).cache).integer;
        if !Type::maybe(&raw const previous_type, integer) {
            return current_type;
        }
        let current_integer = Type::intersect(current_type, integer, Self::zone(this));
        let previous_integer = Type::intersect(previous_type, integer, Self::zone(this));
        // Once we start weakening a node, we should always weaken.
        if !Self::is_weakened(this, Node::id(node)) {
            // Only weaken if there is range involved; we should converge quickly
            // for all other types (the exception is a union of many constants,
            // but we currently do not increase the number of constants in unions).
            let previous = Type::get_range(&raw const previous_integer);
            let current = Type::get_range(&raw const current_integer);
            if current.is_invalid() || previous.is_invalid() {
                return current_type;
            }
            // Range is involved => we are weakening.
            Self::set_weakened(this, Node::id(node));
        }
        let current_min = Type::min(&raw const current_integer);
        let mut new_min = current_min;
        // Find the closest lower entry in the list of allowed
        // minima (or negative infinity if there is no such entry).
        if current_min != Type::min(&raw const previous_integer) {
            new_min = -f64::INFINITY;
            for min in rt::values_in(WEAKEN_MIN_LIMITS.p()) {
                if min <= current_min {
                    new_min = min;
                    break;
                }
            }
        }
        let current_max = Type::max(&raw const current_integer);
        let mut new_max = current_max;
        // Find the closest greater entry in the list of allowed
        // maxima (or infinity if there is no such entry).
        if current_max != Type::max(&raw const previous_integer) {
            new_max = f64::INFINITY;
            for max in rt::values_in(WEAKEN_MAX_LIMITS.p()) {
                if max >= current_max {
                    new_max = max;
                    break;
                }
            }
        }
        Type::union_(
            current_type,
            Type::range_f64(new_min, new_max, Typer::zone((*this).typer)),
            Typer::zone((*this).typer),
        )
    }
}

pub static WEAKEN_MIN_LIMITS: rt::Const<[f64; 21]> = rt::Const::new([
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

pub static WEAKEN_MAX_LIMITS: rt::Const<[f64; 21]> = rt::Const::new([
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

impl TyperVisitor {
    #[inline]
    pub unsafe fn type_js_set_prototype_properties(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_set_keyed_property(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_define_keyed_own_property(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_set_named_property(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_store_global(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_define_named_own_property(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_define_keyed_own_property_in_literal(this: *mut Self, node: *mut Node) -> Type {
        unreachable!()
    }

    #[inline]
    pub unsafe fn type_js_store_in_array_literal(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_delete_property(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_js_has_property(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    // JS instanceof operator.

    pub unsafe fn js_has_in_prototype_chain_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type { Type::boolean() }

    pub unsafe fn js_instance_of_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type { Type::boolean() }

    pub unsafe fn js_ordinary_has_instance_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_js_get_super_constructor(this: *mut Self, node: *mut Node) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_js_find_non_default_constructor_or_construct(this: *mut Self, node: *mut Node) -> Type {
        Type::tuple(Type::boolean(), Type::receiver_or_null(), Self::zone(this))
    }

    /// JS context operators.
    #[inline]
    pub unsafe fn type_js_has_context_extension(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_js_load_context_no_cell(this: *mut Self, node: *mut Node) -> Type {
        let access = context_access_of(Node::op(node));
        match (*access).index() {
            1 /* PREVIOUS_INDEX */ | 0 /* SCOPE_INFO_INDEX */ => Type::other_internal(),
            _ => Type::any(),
        }
    }

    #[inline]
    pub unsafe fn type_js_load_context(this: *mut Self, node: *mut Node) -> Type {
        let access = context_access_of(Node::op(node));
        match (*access).index() {
            1 /* PREVIOUS_INDEX */ | 0 /* SCOPE_INFO_INDEX */ => Type::other_internal(),
            _ => Type::any(),
        }
    }

    #[inline]
    pub unsafe fn type_js_store_context_no_cell(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_store_context(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_create_function_context(this: *mut Self, node: *mut Node) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_js_create_catch_context(this: *mut Self, node: *mut Node) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_js_create_with_context(this: *mut Self, node: *mut Node) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_js_create_block_context(this: *mut Self, node: *mut Node) -> Type { Type::other_internal() }

    // JS other operators.

    #[inline]
    pub unsafe fn type_js_construct_forward_varargs(this: *mut Self, node: *mut Node) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_construct_forward_all_args(this: *mut Self, node: *mut Node) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_construct(this: *mut Self, node: *mut Node) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_construct_with_array_like(this: *mut Self, node: *mut Node) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_construct_with_spread(this: *mut Self, node: *mut Node) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_object_is_array(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_date_now(this: *mut Self, node: *mut Node) -> Type { Type::number() }

    #[inline]
    pub unsafe fn type_double_array_min(this: *mut Self, node: *mut Node) -> Type { Type::number() }

    #[inline]
    pub unsafe fn type_double_array_max(this: *mut Self, node: *mut Node) -> Type { Type::number() }

    #[inline]
    pub unsafe fn type_unsigned32_divide(this: *mut Self, node: *mut Node) -> Type {
        let lhs = Self::operand(this, node, 0);
        Type::range_f64(0.0, Type::max(&raw const lhs), Self::zone(this))
    }

    pub unsafe fn js_call_typer(fun: Type, t: *mut Typer) -> Type {
        if !fun.is_heap_constant()
            || !ObjectRef::is_js_function(&HeapConstantType::ref_(Type::as_heap_constant(&raw const fun)).base)
        {
            return Type::non_internal();
        }
        let function = ObjectRef::as_js_function(&HeapConstantType::ref_(Type::as_heap_constant(&raw const fun)).base);
        if !SharedFunctionInfoRef::has_builtin_id(&JSFunctionRef::shared(&raw const function, Typer::broker(t))) {
            return Type::non_internal();
        }
        match SharedFunctionInfoRef::builtin_id(&JSFunctionRef::shared(&raw const function, Typer::broker(t))) {
            builtin::MathRandom => Type::plain_number(),
            builtin::MathFloor | builtin::MathCeil | builtin::MathRound | builtin::MathTrunc => {
                (*(*t).cache).integer_or_minus_zero_or_nan
            }
            // Unary math functions.
            builtin::MathAbs | builtin::MathExp => Type::union_(Type::plain_number(), Type::nan(), Typer::zone(t)),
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
            | builtin::MathTan => Type::number(),
            builtin::MathSign => (*(*t).cache).minus_one_to_one_or_minus_zero_or_nan,
            // Binary math functions.
            builtin::MathAtan2 | builtin::MathPow | builtin::MathMax | builtin::MathMin | builtin::MathHypot => {
                Type::number()
            }
            builtin::MathImul => Type::signed32(),
            builtin::MathClz32 => (*(*t).cache).zero_to_thirty_two,
            // Date functions.
            builtin::DateNow => (*(*t).cache).time_value_type,
            builtin::DatePrototypeGetDate => (*(*t).cache).js_date_day_type,
            builtin::DatePrototypeGetDay => (*(*t).cache).js_date_weekday_type,
            builtin::DatePrototypeGetFullYear => (*(*t).cache).js_date_year_type,
            builtin::DatePrototypeGetHours => (*(*t).cache).js_date_hour_type,
            builtin::DatePrototypeGetMilliseconds => {
                Type::union_(Type::range_f64(0.0, 999.0, Typer::zone(t)), Type::nan(), Typer::zone(t))
            }
            builtin::DatePrototypeGetMinutes => (*(*t).cache).js_date_minute_type,
            builtin::DatePrototypeGetMonth => (*(*t).cache).js_date_month_type,
            builtin::DatePrototypeGetSeconds => (*(*t).cache).js_date_second_type,
            builtin::DatePrototypeGetTime => (*(*t).cache).js_date_value_type,
            // Symbol functions.
            builtin::SymbolConstructor => Type::symbol(),
            builtin::SymbolPrototypeToString => Type::string(),
            builtin::SymbolPrototypeValueOf => Type::symbol(),
            // BigInt functions.
            builtin::BigIntConstructor => Type::bigint(),
            // Number functions.
            builtin::NumberConstructor => Type::number(),
            builtin::NumberIsFinite
            | builtin::NumberIsInteger
            | builtin::NumberIsNaN
            | builtin::NumberIsSafeInteger => Type::boolean(),
            builtin::NumberParseFloat => Type::number(),
            builtin::NumberParseInt => (*(*t).cache).integer_or_minus_zero_or_nan,
            builtin::NumberToString => Type::string(),
            // String functions.
            builtin::StringConstructor => Type::string(),
            builtin::StringPrototypeCharCodeAt => {
                Type::union_(Type::range_f64(0.0, MAX_UINT16 as f64, Typer::zone(t)), Type::nan(), Typer::zone(t))
            }
            builtin::StringCharAt => Type::string(),
            builtin::StringPrototypeCodePointAt => Type::union_(
                Type::range_f64(0.0, String::MAX_CODE_POINT as f64, Typer::zone(t)),
                Type::undefined(),
                Typer::zone(t),
            ),
            builtin::StringPrototypeConcat | builtin::StringFromCharCode | builtin::StringFromCodePoint => {
                Type::string()
            }
            builtin::StringPrototypeIndexOf | builtin::StringPrototypeLastIndexOf => {
                Type::range_f64(-1.0, String::MAX_LENGTH as f64, Typer::zone(t))
            }
            builtin::StringPrototypeEndsWith | builtin::StringPrototypeIncludes => Type::boolean(),
            builtin::StringRaw | builtin::StringRepeat | builtin::StringPrototypeSlice => Type::string(),
            builtin::StringPrototypeStartsWith => Type::boolean(),
            builtin::StringPrototypeSubstr
            | builtin::StringSubstring
            | builtin::StringPrototypeToString
            | builtin::StringPrototypeToLowerCaseIntl
            | builtin::StringPrototypeToUpperCaseIntl
            | builtin::StringPrototypeTrim
            | builtin::StringPrototypeTrimEnd
            | builtin::StringPrototypeTrimStart
            | builtin::StringPrototypeValueOf => Type::string(),
            builtin::StringPrototypeIterator | builtin::StringIteratorPrototypeNext => Type::other_object(),
            builtin::ArrayPrototypeEntries
            | builtin::ArrayPrototypeKeys
            | builtin::ArrayPrototypeValues
            | builtin::TypedArrayPrototypeEntries
            | builtin::TypedArrayPrototypeKeys
            | builtin::TypedArrayPrototypeValues
            | builtin::ArrayIteratorPrototypeNext
            | builtin::MapIteratorPrototypeNext
            | builtin::SetIteratorPrototypeNext => Type::other_object(),
            builtin::TypedArrayPrototypeToStringTag => {
                Type::union_(Type::internalized_string(), Type::undefined(), Typer::zone(t))
            }
            // Array functions.
            builtin::ArrayIsArray => Type::boolean(),
            builtin::ArrayConcat => Type::receiver(),
            builtin::ArrayEvery => Type::boolean(),
            builtin::ArrayPrototypeFill | builtin::ArrayFilter => Type::receiver(),
            builtin::ArrayPrototypeFindIndex => Type::range_f64(-1.0, MAX_SAFE_INTEGER, Typer::zone(t)),
            builtin::ArrayForEach => Type::undefined(),
            builtin::ArrayIncludes => Type::boolean(),
            builtin::ArrayIndexOf => Type::range_f64(-1.0, MAX_SAFE_INTEGER, Typer::zone(t)),
            builtin::ArrayPrototypeJoin => Type::string(),
            builtin::ArrayPrototypeLastIndexOf => Type::range_f64(-1.0, MAX_SAFE_INTEGER, Typer::zone(t)),
            builtin::ArrayMap => Type::receiver(),
            builtin::ArrayPush => (*(*t).cache).positive_safe_integer,
            builtin::ArrayPrototypeReverse | builtin::ArrayPrototypeSlice => Type::receiver(),
            builtin::ArraySome => Type::boolean(),
            builtin::ArrayPrototypeSplice => Type::receiver(),
            builtin::ArrayUnshift => (*(*t).cache).positive_safe_integer,
            // ArrayBuffer functions.
            builtin::ArrayBufferIsView => Type::boolean(),
            // Object functions.
            builtin::ObjectAssign => Type::receiver(),
            builtin::ObjectCreate => Type::other_object(),
            builtin::ObjectIs
            | builtin::ObjectHasOwn
            | builtin::ObjectPrototypeHasOwnProperty
            | builtin::ObjectPrototypeIsPrototypeOf => Type::boolean(),
            builtin::ObjectToString => Type::string(),
            builtin::PromiseAll => Type::receiver(),
            builtin::PromisePrototypeThen => Type::receiver(),
            builtin::PromiseRace => Type::receiver(),
            builtin::PromiseReject => Type::receiver(),
            builtin::PromiseResolveTrampoline => Type::receiver(),
            // RegExp functions.
            builtin::RegExpPrototypeCompile => Type::other_object(),
            builtin::RegExpPrototypeExec => Type::union_(Type::array(), Type::null(), Typer::zone(t)),
            builtin::RegExpPrototypeTest => Type::boolean(),
            builtin::RegExpPrototypeToString => Type::string(),
            // Function functions.
            builtin::FunctionPrototypeBind => Type::bound_function(),
            builtin::FunctionPrototypeHasInstance => Type::boolean(),
            // Global functions.
            builtin::GlobalDecodeURI
            | builtin::GlobalDecodeURIComponent
            | builtin::GlobalEncodeURI
            | builtin::GlobalEncodeURIComponent
            | builtin::GlobalEscape
            | builtin::GlobalUnescape => Type::string(),
            builtin::GlobalIsFinite | builtin::GlobalIsNaN => Type::boolean(),
            // Map functions.
            builtin::MapPrototypeClear | builtin::MapPrototypeForEach => Type::undefined(),
            builtin::MapPrototypeDelete | builtin::MapPrototypeHas => Type::boolean(),
            builtin::MapPrototypeEntries
            | builtin::MapPrototypeKeys
            | builtin::MapPrototypeSet
            | builtin::MapPrototypeValues => Type::other_object(),
            // Set functions.
            builtin::SetPrototypeAdd | builtin::SetPrototypeEntries | builtin::SetPrototypeValues => {
                Type::other_object()
            }
            builtin::SetPrototypeClear | builtin::SetPrototypeForEach => Type::undefined(),
            builtin::SetPrototypeDelete | builtin::SetPrototypeHas => Type::boolean(),
            // WeakMap functions.
            builtin::WeakMapPrototypeDelete | builtin::WeakMapPrototypeHas => Type::boolean(),
            builtin::WeakMapPrototypeSet => Type::other_object(),
            // WeakSet functions.
            builtin::WeakSetPrototypeAdd => Type::other_object(),
            builtin::WeakSetPrototypeDelete | builtin::WeakSetPrototypeHas => Type::boolean(),
            _ => Type::non_internal(),
        }
    }

    pub unsafe fn js_call_typer_plain(p0: usize, p1: *mut Typer) -> Type { Self::js_call_typer(rt::same_bytes(p0), p1) }

    #[inline]
    pub unsafe fn type_js_call_forward_varargs(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::js_call_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_call(this: *mut Self, node: *mut Node) -> Type {
        // TODO(bmeurer): We could infer better types if we wouldn't ignore the
        // argument types for the js_call_typer above.
        Self::type_unary_op(this, node, Some(Self::js_call_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_call_with_array_like(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::js_call_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_call_with_spread(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::js_call_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_call_runtime(this: *mut Self, node: *mut Node) -> Type {
        match (*call_runtime_parameters_of(Node::op(node))).id() {
            FunctionId::InlineCreateIterResultObject | FunctionId::InlineGeneratorYieldResult => {
                return Type::other_object();
            }
            FunctionId::HasInPrototypeChain => return Type::boolean(),
            _ => {}
        }
        // TODO(turbofan): This should be Type::non_internal(), but unfortunately we
        // have a few weird runtime calls that return the hole or even FixedArrays;
        // change this once those weird runtime calls have been removed.
        Type::any()
    }

    #[inline]
    pub unsafe fn type_js_detach_context_cell(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_for_in_enumerate(this: *mut Self, node: *mut Node) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_js_for_in_next(this: *mut Self, node: *mut Node) -> Type {
        Type::union_(Type::string(), Type::undefined(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_js_for_in_prepare(this: *mut Self, node: *mut Node) -> Type {
        const { assert!(BitFieldI32_0_10::MAX <= FixedArray::MAX_LENGTH) };
        let cache_type = Type::union_(Type::signed_small(), Type::other_internal(), Self::zone(this));
        let cache_array = Type::other_internal();
        let cache_length = (*(*(*this).typer).cache).fixed_array_length_type;
        Type::tuple_type(cache_type, cache_array, cache_length, Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_js_for_of_next(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_load_message(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_store_message(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_load_module(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_store_module(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_get_import_meta(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_generator_store(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_generator_restore_continuation(this: *mut Self, node: *mut Node) -> Type {
        Type::signed_small()
    }

    #[inline]
    pub unsafe fn type_js_generator_restore_context_no_cell(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_generator_restore_register(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_generator_restore_input_or_debug_pos(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_stack_check(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_debugger(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_async_function_await(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_async_function_enter(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_async_function_reject(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_async_function_resolve(this: *mut Self, node: *mut Node) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_fulfill_promise(this: *mut Self, node: *mut Node) -> Type { Type::undefined() }

    #[inline]
    pub unsafe fn type_js_perform_promise_then(this: *mut Self, node: *mut Node) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_promise_resolve(this: *mut Self, node: *mut Node) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_reject_promise(this: *mut Self, node: *mut Node) -> Type { Type::undefined() }

    #[inline]
    pub unsafe fn type_js_resolve_promise(this: *mut Self, node: *mut Node) -> Type { Type::undefined() }

    // Simplified operators.

    #[inline]
    pub unsafe fn type_boolean_not(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    pub unsafe fn number_equal_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::js_equal_typer(Self::to_number(lhs, t), Self::to_number(rhs, t), t)
    }

    pub unsafe fn number_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn number_less_than_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::falsify_undefined(Self::number_compare_typer(Self::to_number(lhs, t), Self::to_number(rhs, t), t), t)
    }

    pub unsafe fn number_less_than_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_less_than_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn number_less_than_or_equal_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        Self::falsify_undefined(
            Self::invert(Self::js_compare_typer(Self::to_number(rhs, t), Self::to_number(lhs, t), t), t),
            t,
        )
    }

    pub unsafe fn number_less_than_or_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_less_than_or_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn bigint_compare_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::boolean()
    }

    pub unsafe fn bigint_compare_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_compare_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn type_number_equal(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::number_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_number_less_than(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::number_less_than_typer_plain))
    }

    #[inline]
    pub unsafe fn type_number_less_than_or_equal(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::number_less_than_or_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_equal(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::number_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_less_than(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::number_less_than_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_less_than_or_equal(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::number_less_than_or_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_equal(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_less_than(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_less_than_or_equal(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_equal(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_less_than(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_less_than_or_equal(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_string_concat(this: *mut Self, node: *mut Node) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_string_to_number(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::to_number_plain))
    }

    #[inline]
    pub unsafe fn type_plain_primitive_to_number(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::to_number_plain))
    }

    #[inline]
    pub unsafe fn type_plain_primitive_to_word32(this: *mut Self, node: *mut Node) -> Type { Type::integral32() }

    #[inline]
    pub unsafe fn type_plain_primitive_to_float64(this: *mut Self, node: *mut Node) -> Type { Type::number() }

    pub unsafe fn reference_equal_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        if lhs.is_heap_constant() && Type::is(&raw const rhs, lhs) {
            return (*t).singleton_true;
        }
        Type::boolean()
    }

    pub unsafe fn reference_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::reference_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn type_reference_equal(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::reference_equal_typer_plain))
    }

    pub unsafe fn same_value_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::same_value(Typer::operation_typer(t), lhs, rhs)
    }

    pub unsafe fn same_value_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::same_value_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn same_value_numbers_only_typer(lhs: Type, rhs: Type, t: *mut Typer) -> Type {
        OperationTyper::same_value_numbers_only(Typer::operation_typer(t), lhs, rhs)
    }

    pub unsafe fn same_value_numbers_only_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::same_value_numbers_only_typer(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn type_same_value(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::same_value_typer_plain))
    }

    #[inline]
    pub unsafe fn type_same_value_numbers_only(this: *mut Self, node: *mut Node) -> Type {
        Self::type_binary_op(this, node, Some(Self::same_value_numbers_only_typer_plain))
    }

    #[inline]
    pub unsafe fn type_number_same_value(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_string_equal(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_string_less_than(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_string_less_than_or_equal(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_string_or_oddball_strict_equal(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    pub unsafe fn string_from_single_char_code_typer_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::string_from_single_char_code_typer(rt::same_bytes(p0), p1)
    }

    pub unsafe fn string_from_single_char_code_typer(type_: Type, t: *mut Typer) -> Type { Type::string() }

    pub unsafe fn string_from_single_code_point_typer_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::string_from_single_code_point_typer(rt::same_bytes(p0), p1)
    }

    pub unsafe fn string_from_single_code_point_typer(type_: Type, t: *mut Typer) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_string_to_lower_case_intl(this: *mut Self, node: *mut Node) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_string_to_upper_case_intl(this: *mut Self, node: *mut Node) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_string_locale_compare_intl(this: *mut Self, node: *mut Node) -> Type {
        // ECMA-402 only requires negative/zero/positive; the tighter type
        // relies on V8's implementation always returning ICU's UCollationResult
        // enum {-1, 0, 1}. See DCHECKs in builtins-intl.cc.
        (*(*(*this).typer).cache).minus_one_or_zero_or_one
    }

    #[inline]
    pub unsafe fn type_string_char_code_at(this: *mut Self, node: *mut Node) -> Type {
        (*(*(*this).typer).cache).uint16
    }

    #[inline]
    pub unsafe fn type_string_code_point_at(this: *mut Self, node: *mut Node) -> Type {
        Type::range_f64(0.0, String::MAX_CODE_POINT as f64, Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_string_from_single_char_code(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::string_from_single_char_code_typer_plain))
    }

    #[inline]
    pub unsafe fn type_string_from_single_code_point(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::string_from_single_code_point_typer_plain))
    }

    #[inline]
    pub unsafe fn type_string_from_code_point_at(this: *mut Self, node: *mut Node) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_string_index_of(this: *mut Self, node: *mut Node) -> Type {
        Type::range_f64(-1.0, String::MAX_LENGTH as f64, Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_string_length(this: *mut Self, node: *mut Node) -> Type {
        (*(*(*this).typer).cache).string_length_type
    }

    #[inline]
    pub unsafe fn type_string_wrapper_length(this: *mut Self, node: *mut Node) -> Type {
        (*(*(*this).typer).cache).string_length_type
    }

    #[inline]
    pub unsafe fn type_string_substring(this: *mut Self, node: *mut Node) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_check_bounds(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::check_bounds(
            &raw mut (*(*this).typer).operation_typer,
            Self::operand(this, node, 0),
            Self::operand(this, node, 1),
        )
    }

    #[inline]
    pub unsafe fn type_check_heap_object(this: *mut Self, node: *mut Node) -> Type {
        let type_ = Self::operand(this, node, 0);
        type_
    }

    #[inline]
    pub unsafe fn type_check_if(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_check_internalized_string(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::operand(this, node, 0);
        Type::intersect(arg, Type::internalized_string(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_check_maps(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_check_homomorphic(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_compare_maps(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_check_number(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::check_number(&raw mut (*(*this).typer).operation_typer, Self::operand(this, node, 0))
    }

    #[inline]
    pub unsafe fn type_check_number_or_undefined(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::check_number_or_undefined(
            &raw mut (*(*this).typer).operation_typer,
            Self::operand(this, node, 0),
        )
    }

    #[inline]
    pub unsafe fn type_check_number_fits_int32(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::check_number_fits_int32(&raw mut (*(*this).typer).operation_typer, Self::operand(this, node, 0))
    }

    #[inline]
    pub unsafe fn type_check_receiver(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::operand(this, node, 0);
        Type::intersect(arg, Type::receiver(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_check_receiver_or_null_or_undefined(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::operand(this, node, 0);
        Type::intersect(arg, Type::receiver_or_null_or_undefined(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_check_smi(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::operand(this, node, 0);
        Type::intersect(arg, Type::signed_small(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_check_string(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::operand(this, node, 0);
        Type::intersect(arg, Type::string(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_check_string_or_string_wrapper(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::operand(this, node, 0);
        Type::intersect(arg, Type::string_or_string_wrapper(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_check_string_or_oddball(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::operand(this, node, 0);
        Type::intersect(arg, Type::string_or_oddball(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_check_symbol(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::operand(this, node, 0);
        Type::intersect(arg, Type::symbol(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_check_float64_hole(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::check_float64_hole(&raw mut (*(*this).typer).operation_typer, Self::operand(this, node, 0))
    }

    #[inline]
    pub unsafe fn type_change_float64_hole_to_tagged(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::check_float64_hole(&raw mut (*(*this).typer).operation_typer, Self::operand(this, node, 0))
    }

    #[inline]
    pub unsafe fn type_change_float64_or_undefined_or_hole_to_tagged(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::operand(this, node, 0);
        Type::intersect(arg, Type::number_or_undefined_or_hole(), Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_check_not_tagged_hole(this: *mut Self, node: *mut Node) -> Type {
        let mut type_ = Self::operand(this, node, 0);
        type_ = Type::intersect(type_, Type::non_internal(), Self::zone(this));
        type_
    }

    #[inline]
    pub unsafe fn type_check_closure(this: *mut Self, node: *mut Node) -> Type {
        let cell = make_ref_handle::<FeedbackCell, FeedbackCellRef>(
            Typer::broker((*this).typer),
            feedback_cell_of(Node::op(node)),
        );
        let shared = FeedbackCellRef::shared_function_info(&raw const cell, Self::broker(this));
        if !shared.has_value() {
            return Type::function();
        }
        if is_class_constructor(SharedFunctionInfoRef::kind(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
            &mut shared.arrow(),
        ))) {
            Type::class_constructor()
        } else {
            Type::callable_function()
        }
    }

    #[inline]
    pub unsafe fn type_convert_receiver(this: *mut Self, node: *mut Node) -> Type {
        let arg = Self::operand(this, node, 0);
        OperationTyper::convert_receiver(&raw mut (*(*this).typer).operation_typer, arg)
    }

    #[inline]
    pub unsafe fn type_convert_tagged_hole_to_undefined(this: *mut Self, node: *mut Node) -> Type {
        let type_ = Self::operand(this, node, 0);
        OperationTyper::convert_tagged_hole_to_undefined(Typer::operation_typer((*this).typer), type_)
    }

    #[inline]
    pub unsafe fn type_check_equals_internalized_string(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_check_equals_symbol(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_allocate(this: *mut Self, node: *mut Node) -> Type { allocate_type_of(Node::op(node)) }

    #[inline]
    pub unsafe fn type_allocate_raw(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_load_field_by_index(this: *mut Self, node: *mut Node) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_load_dictionary_field(this: *mut Self, node: *mut Node) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_load_field(this: *mut Self, node: *mut Node) -> Type { (*field_access_of(Node::op(node))).type_ }

    #[inline]
    pub unsafe fn type_load_message(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_load_element(this: *mut Self, node: *mut Node) -> Type {
        (*element_access_of(Node::op(node))).type_
    }

    #[inline]
    pub unsafe fn type_load_stack_argument(this: *mut Self, node: *mut Node) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_load_from_object(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_load_immutable_from_object(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_load_typed_element(this: *mut Self, node: *mut Node) -> Type {
        match external_array_type_of(Node::op(node)) {
            EXTERNAL_UINT8_ARRAY => return (*(*(*this).typer).cache).uint8,
            EXTERNAL_INT8_ARRAY => return (*(*(*this).typer).cache).int8,
            EXTERNAL_UINT16_ARRAY => return (*(*(*this).typer).cache).uint16,
            EXTERNAL_INT16_ARRAY => return (*(*(*this).typer).cache).int16,
            EXTERNAL_UINT32_ARRAY => return (*(*(*this).typer).cache).uint32,
            EXTERNAL_INT32_ARRAY => return (*(*(*this).typer).cache).int32,
            EXTERNAL_BIG_UINT64_ARRAY => return (*(*(*this).typer).cache).big_uint64,
            EXTERNAL_BIGINT64_ARRAY => return (*(*(*this).typer).cache).bigint64,
            EXTERNAL_UINT8_CLAMPED_ARRAY => return (*(*(*this).typer).cache).uint8_clamped,
            EXTERNAL_FLOAT32_ARRAY => return (*(*(*this).typer).cache).float32,
            EXTERNAL_FLOAT64_ARRAY => return (*(*(*this).typer).cache).float64,
            EXTERNAL_FLOAT16_ARRAY => return (*(*(*this).typer).cache).float16,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn type_load_data_view_element(this: *mut Self, node: *mut Node) -> Type {
        match external_array_type_of(Node::op(node)) {
            EXTERNAL_UINT8_ARRAY => return (*(*(*this).typer).cache).uint8,
            EXTERNAL_INT8_ARRAY => return (*(*(*this).typer).cache).int8,
            EXTERNAL_UINT16_ARRAY => return (*(*(*this).typer).cache).uint16,
            EXTERNAL_INT16_ARRAY => return (*(*(*this).typer).cache).int16,
            EXTERNAL_UINT32_ARRAY => return (*(*(*this).typer).cache).uint32,
            EXTERNAL_INT32_ARRAY => return (*(*(*this).typer).cache).int32,
            EXTERNAL_BIG_UINT64_ARRAY => return (*(*(*this).typer).cache).big_uint64,
            EXTERNAL_BIGINT64_ARRAY => return (*(*(*this).typer).cache).bigint64,
            EXTERNAL_UINT8_CLAMPED_ARRAY => return (*(*(*this).typer).cache).uint8_clamped,
            EXTERNAL_FLOAT32_ARRAY => return (*(*(*this).typer).cache).float32,
            EXTERNAL_FLOAT64_ARRAY => return (*(*(*this).typer).cache).float64,
            EXTERNAL_FLOAT16_ARRAY => return (*(*(*this).typer).cache).float16,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn type_store_field(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_store_message(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_store_element(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_store_to_object(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_initialize_immutable_in_object(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_transition_and_store_element(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_transition_and_store_number_element(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_transition_and_store_non_number_element(this: *mut Self, node: *mut Node) -> Type {
        unreachable!()
    }

    #[inline]
    pub unsafe fn type_store_signed_small_element(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_store_typed_element(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_store_data_view_element(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_object_is_array_buffer_view(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_array_buffer_view_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_bigint(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_callable(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_callable_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_constructor(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_constructor_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_detectable_callable(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_detectable_callable_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_minus_zero(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_minus_zero_plain))
    }

    #[inline]
    pub unsafe fn type_number_is_minus_zero(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::number_is_minus_zero_plain))
    }

    #[inline]
    pub unsafe fn type_number_is_float64_hole(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_number_is_finite(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_object_is_finite_number(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_number_is_integer(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_object_is_safe_integer(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_number_is_safe_integer(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_object_is_integer(this: *mut Self, node: *mut Node) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_object_is_nan(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_nan_plain))
    }

    #[inline]
    pub unsafe fn type_number_is_nan(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::number_is_nan_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_non_callable(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_non_callable_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_number(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_number_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_receiver(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_receiver_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_smi(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_smi_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_string(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_string_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_symbol(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_symbol_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_undetectable(this: *mut Self, node: *mut Node) -> Type {
        Self::type_unary_op(this, node, Some(Self::object_is_undetectable_plain))
    }

    #[inline]
    pub unsafe fn type_arguments_length(this: *mut Self, node: *mut Node) -> Type {
        (*TypeCache::get()).arguments_length_type
    }

    #[inline]
    pub unsafe fn type_rest_length(this: *mut Self, node: *mut Node) -> Type {
        (*TypeCache::get()).arguments_length_type
    }

    #[inline]
    pub unsafe fn type_typed_array_length(this: *mut Self, node: *mut Node) -> Type {
        (*(*(*this).typer).cache).js_typed_array_length_type
    }

    #[inline]
    pub unsafe fn type_new_double_elements(this: *mut Self, node: *mut Node) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_new_smi_or_object_elements(this: *mut Self, node: *mut Node) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_new_arguments_elements(this: *mut Self, node: *mut Node) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_new_cons_string(this: *mut Self, node: *mut Node) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_find_ordered_hash_map_entry(this: *mut Self, node: *mut Node) -> Type {
        Type::range_f64(-1.0, FixedArray::MAX_LENGTH as f64, Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_find_ordered_hash_map_entry_for_int32_key(this: *mut Self, node: *mut Node) -> Type {
        Type::range_f64(-1.0, FixedArray::MAX_LENGTH as f64, Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_find_ordered_hash_set_entry(this: *mut Self, node: *mut Node) -> Type {
        Type::range_f64(-1.0, FixedArray::MAX_LENGTH as f64, Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_weak_collection_get(this: *mut Self, node: *mut Node) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_runtime_abort(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_assert_type(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_verify_type(this: *mut Self, node: *mut Node) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_check_turboshaft_type_of(this: *mut Self, node: *mut Node) -> Type {
        Self::type_or_none(this, Node::input_at(node, 0))
    }

    // Heap constants.

    pub unsafe fn type_constant(this: *mut Self, value: Handle<Object>) -> Type {
        Type::constant_js_heap_broker(Typer::broker((*this).typer), value, Self::zone(this))
    }

    #[inline]
    pub unsafe fn type_js_get_iterator(this: *mut Self, node: *mut Node) -> Type { Type::any() }
}
