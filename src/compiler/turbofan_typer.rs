// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-typer.cc, src/compiler/turbofan-typer.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::{Int64Representation, c_type_info_type};
use crate::lib::map;
use crate::lib::iomanip::setprecision_2;
use crate::lib::ostream::{shl, shl_2, shl_4, shl_stdout_stream};
use crate::lib::set::SetU32ZoneAllocator;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::tree::ne_tree_const_iterator;
use crate::src::base::bit_field::BitField;
use crate::src::base::flags::{Flags, bitand_4, bitor_2};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{
    CreateArgumentsType, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY,
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY, MAX_SAFE_INTEGER,
    MAX_UINT16,
};
use crate::src::compiler::common_operator::{
    StartNode, exit_machine_graph_parameters_of, heap_constant_of, osr_value_index_of, parameter_index_of,
    projection_index_of,
};
use crate::src::compiler::graph_reducer::{GraphReducer, Reducer, Reduction};
use crate::src::compiler::heap_refs::FeedbackCellRef;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_operator::{
    JSCreateClosureNode, JSWasmCallNode, call_runtime_parameters_of, context_access_of, create_arguments_type_of,
    js_wasm_call_parameters_of,
};
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::loop_variable_optimizer::{
    ArithmeticType, ConstraintKind, InductionVariable, LoopVariableOptimizer,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::{OpEqualToF64, OpHashF64, op_parameter};
use crate::src::compiler::simplified_operator::{
    allocate_type_of, element_access_of, external_array_type_of, fast_api_call_parameters_of, feedback_cell_of,
    field_access_of,
};
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::is_class_constructor;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{NodeVector, ZoneSetU32};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::wasm::value_type::generic_kind};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Typer {
    pub flags: Flags<TyperFlag, u8>,
    pub graph: Ptr<TFGraph>,
    pub decorator: Ptr<TyperDecorator>,
    pub cache: Ptr<TypeCache>,
    pub broker: Ptr<JSHeapBroker>,
    pub operation_typer: OperationTyper,
    pub tick_counter: Ptr<TickCounter>,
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
    pub unsafe fn flags(&self) -> Flags<TyperFlag, u8> { self.flags }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph().zone() }

    #[inline]
    pub unsafe fn operation_typer(&self) -> Ptr<OperationTyper> { self.operation_typer.p() }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }
}

impl rt::Destroy for Typer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Typer) { Typer::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperDecorator {
    pub base: GraphDecorator,
    pub typer: Ptr<Typer>,
}

rt::derives!(TyperDecorator, base: GraphDecorator);

impl TyperDecorator {
    #[inline]
    pub unsafe fn destroy(&self) { GraphDecorator::destroy(self); }

    #[inline]
    pub unsafe fn new(typer: Ptr<Typer>) -> Self {
        let mut this = Self { base: GraphDecorator::new(), typer };
        this.vptr = Ptr::new(rt::table!(TYPER_DECORATOR_VTABLE));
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
    type_info: ptr::null(),
    slots: TyperDecoratorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<TyperDecorator>());
        },
        decorate: |p0, p1| unsafe { (*p0).decorate(Ptr::new(p1)) },
    },
},));

impl Typer {
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        flags: Flags<TyperFlag, u8>,
        graph: Ptr<TFGraph>,
        tick_counter: Ptr<TickCounter>,
    ) {
        self.m().flags = flags;
        self.m().graph = graph;
        self.m().decorator = Ptr::null();
        self.m().cache = TypeCache::get();
        self.m().broker = broker;
        self.operation_typer.construct(broker, self.zone());
        self.m().tick_counter = tick_counter;
        self.m().singleton_false = Type::new();
        self.m().singleton_true = Type::new();
        self.m().singleton_false = self.operation_typer.singleton_false();
        self.m().singleton_true = self.operation_typer.singleton_true();
        self.m().decorator = self.zone().make(TyperDecorator::new(self.p()));
        self.graph.add_decorator(self.decorator.cast());
    }

    pub unsafe fn destroy(&self) { self.graph.remove_decorator(self.decorator.cast()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperVisitor {
    pub base: Reducer,
    pub typer: Ptr<Typer>,
    pub induction_vars: Ptr<LoopVariableOptimizer>,
    pub weakened_nodes: ZoneSetU32,
}

rt::derives!(TyperVisitor, base: Reducer);

impl TyperVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPER_VISITOR_VTABLE));
        self.weakened_nodes.destroy();
        Reducer::destroy(self);
    }
}

pub type VisitorComparisonOutcomeFlags = u32;
impl TyperVisitor {
    pub const COMPARISON_TRUE: VisitorComparisonOutcomeFlags = 1;
    pub const COMPARISON_FALSE: VisitorComparisonOutcomeFlags = 2;
    pub const COMPARISON_UNDEFINED: VisitorComparisonOutcomeFlags = 4;

    #[inline]
    pub unsafe fn construct(&self, typer: Ptr<Typer>, induction_vars: Ptr<LoopVariableOptimizer>) {
        *self.p().cast::<Reducer>().m() = Reducer::new();
        self.m().vptr = Ptr::new(rt::table!(TYPER_VISITOR_VTABLE));
        self.m().typer = typer;
        self.m().induction_vars = induction_vars;
        self.weakened_nodes.construct(typer.zone());
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"Typer".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        if node.op().value_output_count() == 0 {
            return Reducer::no_change();
        }
        self.update_type(node, self.type_node(node))
    }

    #[inline]
    pub unsafe fn type_node(&self, node: Ptr<Node>) -> Type {
        match node.opcode() {
            IrOpcodeValue::JSDecrement => self.type_js_decrement(self.operand(node, 0)),
            IrOpcodeValue::JSIncrement => self.type_js_increment(self.operand(node, 0)),
            IrOpcodeValue::JSBitwiseNot => self.type_js_bitwise_not(self.operand(node, 0)),
            IrOpcodeValue::JSNegate => self.type_js_negate(self.operand(node, 0)),
            IrOpcodeValue::JSToLength => self.type_js_to_length(self.operand(node, 0)),
            IrOpcodeValue::JSToName => self.type_js_to_name(self.operand(node, 0)),
            IrOpcodeValue::JSToNumber => self.type_js_to_number(self.operand(node, 0)),
            IrOpcodeValue::JSToNumberConvertBigInt => self.type_js_to_number_convert_bigint(self.operand(node, 0)),
            IrOpcodeValue::JSToBigInt => self.type_js_to_bigint(self.operand(node, 0)),
            IrOpcodeValue::JSToBigIntConvertNumber => self.type_js_to_bigint_convert_number(self.operand(node, 0)),
            IrOpcodeValue::JSToNumeric => self.type_js_to_numeric(self.operand(node, 0)),
            IrOpcodeValue::JSToObject => self.type_js_to_object(self.operand(node, 0)),
            IrOpcodeValue::JSToString => self.type_js_to_string(self.operand(node, 0)),
            IrOpcodeValue::JSParseInt => self.type_js_parse_int(self.operand(node, 0)),
            IrOpcodeValue::NumberAbs => self.type_number_abs(self.operand(node, 0)),
            IrOpcodeValue::NumberAcos => self.type_number_acos(self.operand(node, 0)),
            IrOpcodeValue::NumberAcosh => self.type_number_acosh(self.operand(node, 0)),
            IrOpcodeValue::NumberAsin => self.type_number_asin(self.operand(node, 0)),
            IrOpcodeValue::NumberAsinh => self.type_number_asinh(self.operand(node, 0)),
            IrOpcodeValue::NumberAtan => self.type_number_atan(self.operand(node, 0)),
            IrOpcodeValue::NumberAtanh => self.type_number_atanh(self.operand(node, 0)),
            IrOpcodeValue::NumberCbrt => self.type_number_cbrt(self.operand(node, 0)),
            IrOpcodeValue::NumberCeil => self.type_number_ceil(self.operand(node, 0)),
            IrOpcodeValue::NumberClz32 => self.type_number_clz32(self.operand(node, 0)),
            IrOpcodeValue::NumberCos => self.type_number_cos(self.operand(node, 0)),
            IrOpcodeValue::NumberCosh => self.type_number_cosh(self.operand(node, 0)),
            IrOpcodeValue::NumberExp => self.type_number_exp(self.operand(node, 0)),
            IrOpcodeValue::NumberExpm1 => self.type_number_expm1(self.operand(node, 0)),
            IrOpcodeValue::NumberFloor => self.type_number_floor(self.operand(node, 0)),
            IrOpcodeValue::NumberFround => self.type_number_fround(self.operand(node, 0)),
            IrOpcodeValue::NumberLog => self.type_number_log(self.operand(node, 0)),
            IrOpcodeValue::NumberLog1p => self.type_number_log1p(self.operand(node, 0)),
            IrOpcodeValue::NumberLog2 => self.type_number_log2(self.operand(node, 0)),
            IrOpcodeValue::NumberLog10 => self.type_number_log10(self.operand(node, 0)),
            IrOpcodeValue::NumberRound => self.type_number_round(self.operand(node, 0)),
            IrOpcodeValue::NumberSign => self.type_number_sign(self.operand(node, 0)),
            IrOpcodeValue::NumberSin => self.type_number_sin(self.operand(node, 0)),
            IrOpcodeValue::NumberSinh => self.type_number_sinh(self.operand(node, 0)),
            IrOpcodeValue::NumberSqrt => self.type_number_sqrt(self.operand(node, 0)),
            IrOpcodeValue::NumberTan => self.type_number_tan(self.operand(node, 0)),
            IrOpcodeValue::NumberTanh => self.type_number_tanh(self.operand(node, 0)),
            IrOpcodeValue::NumberTrunc => self.type_number_trunc(self.operand(node, 0)),
            IrOpcodeValue::NumberToBoolean => self.type_number_to_boolean(self.operand(node, 0)),
            IrOpcodeValue::NumberToInt32 => self.type_number_to_int32(self.operand(node, 0)),
            IrOpcodeValue::NumberToString => self.type_number_to_string(self.operand(node, 0)),
            IrOpcodeValue::NumberToUint32 => self.type_number_to_uint32(self.operand(node, 0)),
            IrOpcodeValue::NumberToUint8Clamped => self.type_number_to_uint8_clamped(self.operand(node, 0)),
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                self.type_integral32_or_minus_zero_to_bigint(self.operand(node, 0))
            }
            IrOpcodeValue::NumberSilenceNaN => self.type_number_silence_nan(self.operand(node, 0)),
            IrOpcodeValue::BigIntNegate => self.type_bigint_negate(self.operand(node, 0)),
            IrOpcodeValue::CheckBigInt => self.type_check_bigint(self.operand(node, 0)),
            IrOpcodeValue::CheckedBigIntToBigInt64 => self.type_checked_bigint_to_bigint64(self.operand(node, 0)),
            IrOpcodeValue::SpeculativeToNumber => self.type_speculative_to_number(self.operand(node, 0)),
            IrOpcodeValue::SpeculativeBigIntAsIntN => self.type_speculative_bigint_as_int_n(self.operand(node, 0)),
            IrOpcodeValue::SpeculativeBigIntAsUintN => self.type_speculative_bigint_as_uint_n(self.operand(node, 0)),
            IrOpcodeValue::SpeculativeBigIntNegate => self.type_speculative_bigint_negate(self.operand(node, 0)),
            IrOpcodeValue::SpeculativeToBigInt => self.type_speculative_to_bigint(self.operand(node, 0)),
            IrOpcodeValue::ChangeUint32ToUint64 => self.type_change_uint32_to_uint64(self.operand(node, 0)),
            IrOpcodeValue::JSEqual => self.type_js_equal(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSStrictEqual => self.type_js_strict_equal(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSLessThan => self.type_js_less_than(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSGreaterThan => self.type_js_greater_than(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSLessThanOrEqual => {
                self.type_js_less_than_or_equal(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::JSGreaterThanOrEqual => {
                self.type_js_greater_than_or_equal(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::JSBitwiseOr => self.type_js_bitwise_or(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSBitwiseXor => self.type_js_bitwise_xor(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSBitwiseAnd => self.type_js_bitwise_and(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSShiftLeft => self.type_js_shift_left(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSShiftRight => self.type_js_shift_right(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSShiftRightLogical => {
                self.type_js_shift_right_logical(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::JSAdd => self.type_js_add(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSSubtract => self.type_js_subtract(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSMultiply => self.type_js_multiply(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSDivide => self.type_js_divide(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSModulus => self.type_js_modulus(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSExponentiate => self.type_js_exponentiate(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSHasInPrototypeChain => {
                self.type_js_has_in_prototype_chain(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::JSInstanceOf => self.type_js_instance_of(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::JSOrdinaryHasInstance => {
                self.type_js_ordinary_has_instance(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::NumberAdd => self.type_number_add(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::NumberSubtract => self.type_number_subtract(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::NumberMultiply => self.type_number_multiply(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::NumberDivide => self.type_number_divide(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::NumberModulus => self.type_number_modulus(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::NumberBitwiseOr => self.type_number_bitwise_or(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::NumberBitwiseXor => {
                self.type_number_bitwise_xor(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::NumberBitwiseAnd => {
                self.type_number_bitwise_and(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::NumberShiftLeft => self.type_number_shift_left(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::NumberShiftRight => {
                self.type_number_shift_right(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                self.type_number_shift_right_logical(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::NumberAtan2 => self.type_number_atan2(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::NumberImul => self.type_number_imul(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::NumberMax => self.type_number_max(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::NumberMin => self.type_number_min(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::NumberPow => self.type_number_pow(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::BigIntAdd => self.type_bigint_add(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::BigIntSubtract => self.type_bigint_subtract(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::BigIntMultiply => self.type_bigint_multiply(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::BigIntDivide => self.type_bigint_divide(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::BigIntModulus => self.type_bigint_modulus(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::BigIntBitwiseAnd => {
                self.type_bigint_bitwise_and(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::BigIntBitwiseOr => self.type_bigint_bitwise_or(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::BigIntBitwiseXor => {
                self.type_bigint_bitwise_xor(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::BigIntShiftLeft => self.type_bigint_shift_left(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::BigIntShiftRight => {
                self.type_bigint_shift_right(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberAdd => {
                self.type_speculative_number_add(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberSubtract => {
                self.type_speculative_number_subtract(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberMultiply => {
                self.type_speculative_number_multiply(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberPow => {
                self.type_speculative_number_pow(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberDivide => {
                self.type_speculative_number_divide(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                self.type_speculative_number_modulus(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberBitwiseAnd => {
                self.type_speculative_number_bitwise_and(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberBitwiseOr => {
                self.type_speculative_number_bitwise_or(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberBitwiseXor => {
                self.type_speculative_number_bitwise_xor(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberShiftLeft => {
                self.type_speculative_number_shift_left(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberShiftRight => {
                self.type_speculative_number_shift_right(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => {
                self.type_speculative_number_shift_right_logical(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd => {
                self.type_speculative_additive_safe_integer_add(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract => {
                self.type_speculative_additive_safe_integer_subtract(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeSmallIntegerAdd => {
                self.type_speculative_small_integer_add(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                self.type_speculative_small_integer_subtract(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntAdd => {
                self.type_speculative_bigint_add(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntSubtract => {
                self.type_speculative_bigint_subtract(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntMultiply => {
                self.type_speculative_bigint_multiply(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntDivide => {
                self.type_speculative_bigint_divide(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntModulus => {
                self.type_speculative_bigint_modulus(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd => {
                self.type_speculative_bigint_bitwise_and(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseOr => {
                self.type_speculative_bigint_bitwise_or(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseXor => {
                self.type_speculative_bigint_bitwise_xor(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntShiftLeft => {
                self.type_speculative_bigint_shift_left(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::SpeculativeBigIntShiftRight => {
                self.type_speculative_bigint_shift_right(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::Int32Add => self.type_int32_add(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Int32LessThanOrEqual => {
                self.type_int32_less_than_or_equal(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::Int64Add => self.type_int64_add(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Int32Sub => self.type_int32_sub(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Int64Sub => self.type_int64_sub(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Load => self.type_load(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Uint32Div => self.type_uint32_div(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Uint64Div => self.type_uint64_div(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Uint32LessThan => self.type_uint32_less_than(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Uint32LessThanOrEqual => {
                self.type_uint32_less_than_or_equal(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::Uint64LessThan => self.type_uint64_less_than(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Uint64LessThanOrEqual => {
                self.type_uint64_less_than_or_equal(self.operand(node, 0), self.operand(node, 1))
            }
            IrOpcodeValue::Word32And => self.type_word32_and(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Word32Equal => self.type_word32_equal(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Word32Or => self.type_word32_or(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Word32Shl => self.type_word32_shl(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Word32Shr => self.type_word32_shr(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Word64And => self.type_word64_and(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Word64Shl => self.type_word64_shl(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Word64Shr => self.type_word64_shr(self.operand(node, 0), self.operand(node, 1)),
            IrOpcodeValue::Start => self.type_start(node),
            IrOpcodeValue::IfException => self.type_if_exception(node),
            IrOpcodeValue::ExternalConstant => self.type_external_constant(node),
            IrOpcodeValue::NumberConstant => self.type_number_constant(node),
            IrOpcodeValue::PointerConstant => self.type_pointer_constant(node),
            IrOpcodeValue::HeapConstant => self.type_heap_constant(node),
            IrOpcodeValue::TrustedHeapConstant => self.type_trusted_heap_constant(node),
            IrOpcodeValue::Int32Constant => self.type_int32_constant(node),
            IrOpcodeValue::Int64Constant => self.type_int64_constant(node),
            IrOpcodeValue::TaggedIndexConstant => self.type_tagged_index_constant(node),
            IrOpcodeValue::Float32Constant => self.type_float32_constant(node),
            IrOpcodeValue::Float64Constant => self.type_float64_constant(node),
            IrOpcodeValue::CompressedHeapConstant => self.type_compressed_heap_constant(node),
            IrOpcodeValue::RelocatableInt32Constant => self.type_relocatable_int32_constant(node),
            IrOpcodeValue::RelocatableInt64Constant => self.type_relocatable_int64_constant(node),
            IrOpcodeValue::Select => self.type_select(node),
            IrOpcodeValue::Phi => self.type_phi(node),
            IrOpcodeValue::EffectPhi => self.type_effect_phi(node),
            IrOpcodeValue::InductionVariablePhi => self.type_induction_variable_phi(node),
            IrOpcodeValue::Checkpoint => self.type_checkpoint(node),
            IrOpcodeValue::BeginRegion => self.type_begin_region(node),
            IrOpcodeValue::FinishRegion => self.type_finish_region(node),
            IrOpcodeValue::FrameState => self.type_frame_state(node),
            IrOpcodeValue::StateValues => self.type_state_values(node),
            IrOpcodeValue::TypedStateValues => self.type_typed_state_values(node),
            IrOpcodeValue::ArgumentsElementsState => self.type_arguments_elements_state(node),
            IrOpcodeValue::ArgumentsLengthState => self.type_arguments_length_state(node),
            IrOpcodeValue::ObjectState => self.type_object_state(node),
            IrOpcodeValue::ObjectId => self.type_object_id(node),
            IrOpcodeValue::TypedObjectState => self.type_typed_object_state(node),
            IrOpcodeValue::Call => self.type_call(node),
            IrOpcodeValue::Parameter => self.type_parameter(node),
            IrOpcodeValue::OsrValue => self.type_osr_value(node),
            IrOpcodeValue::LoopExit => self.type_loop_exit(node),
            IrOpcodeValue::LoopExitValue => self.type_loop_exit_value(node),
            IrOpcodeValue::LoopExitEffect => self.type_loop_exit_effect(node),
            IrOpcodeValue::Projection => self.type_projection(node),
            IrOpcodeValue::Retain => self.type_retain(node),
            IrOpcodeValue::MapGuard => self.type_map_guard(node),
            IrOpcodeValue::TypeGuard => self.type_type_guard(node),
            IrOpcodeValue::EnterMachineGraph => self.type_enter_machine_graph(node),
            IrOpcodeValue::ExitMachineGraph => self.type_exit_machine_graph(node),
            IrOpcodeValue::Unreachable => self.type_unreachable(node),
            IrOpcodeValue::DeadValue => self.type_dead_value(node),
            IrOpcodeValue::Dead => self.type_dead(node),
            IrOpcodeValue::Plug => self.type_plug(node),
            IrOpcodeValue::SLVerifierHint => self.type_sl_verifier_hint(node),
            IrOpcodeValue::MajorGCForCompilerTesting => self.type_major_gc_for_compiler_testing(node),
            IrOpcodeValue::LoadTrustedPointer => self.type_load_trusted_pointer(node),
            IrOpcodeValue::StaticAssert => self.type_static_assert(node),
            IrOpcodeValue::NumberEqual => self.type_number_equal(node),
            IrOpcodeValue::NumberLessThan => self.type_number_less_than(node),
            IrOpcodeValue::NumberLessThanOrEqual => self.type_number_less_than_or_equal(node),
            IrOpcodeValue::SpeculativeNumberEqual => self.type_speculative_number_equal(node),
            IrOpcodeValue::SpeculativeNumberLessThan => self.type_speculative_number_less_than(node),
            IrOpcodeValue::SpeculativeNumberLessThanOrEqual => self.type_speculative_number_less_than_or_equal(node),
            IrOpcodeValue::ReferenceEqual => self.type_reference_equal(node),
            IrOpcodeValue::SameValue => self.type_same_value(node),
            IrOpcodeValue::SameValueNumbersOnly => self.type_same_value_numbers_only(node),
            IrOpcodeValue::NumberSameValue => self.type_number_same_value(node),
            IrOpcodeValue::StringEqual => self.type_string_equal(node),
            IrOpcodeValue::StringLessThan => self.type_string_less_than(node),
            IrOpcodeValue::StringLessThanOrEqual => self.type_string_less_than_or_equal(node),
            IrOpcodeValue::StringOrOddballStrictEqual => self.type_string_or_oddball_strict_equal(node),
            IrOpcodeValue::BigIntEqual => self.type_bigint_equal(node),
            IrOpcodeValue::BigIntLessThan => self.type_bigint_less_than(node),
            IrOpcodeValue::BigIntLessThanOrEqual => self.type_bigint_less_than_or_equal(node),
            IrOpcodeValue::SpeculativeBigIntEqual => self.type_speculative_bigint_equal(node),
            IrOpcodeValue::SpeculativeBigIntLessThan => self.type_speculative_bigint_less_than(node),
            IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => self.type_speculative_bigint_less_than_or_equal(node),
            IrOpcodeValue::Allocate => self.type_allocate(node),
            IrOpcodeValue::AllocateRaw => self.type_allocate_raw(node),
            IrOpcodeValue::ArgumentsLength => self.type_arguments_length(node),
            IrOpcodeValue::AssertType => self.type_assert_type(node),
            IrOpcodeValue::BooleanNot => self.type_boolean_not(node),
            IrOpcodeValue::ChangeFloat64HoleToTagged => self.type_change_float64_hole_to_tagged(node),
            IrOpcodeValue::ChangeFloat64OrUndefinedOrHoleToTagged => {
                self.type_change_float64_or_undefined_or_hole_to_tagged(node)
            }
            IrOpcodeValue::CheckBounds => self.type_check_bounds(node),
            IrOpcodeValue::CheckClosure => self.type_check_closure(node),
            IrOpcodeValue::CheckEqualsInternalizedString => self.type_check_equals_internalized_string(node),
            IrOpcodeValue::CheckEqualsSymbol => self.type_check_equals_symbol(node),
            IrOpcodeValue::CheckFloat64Hole => self.type_check_float64_hole(node),
            IrOpcodeValue::CheckHeapObject => self.type_check_heap_object(node),
            IrOpcodeValue::CheckIf => self.type_check_if(node),
            IrOpcodeValue::CheckInternalizedString => self.type_check_internalized_string(node),
            IrOpcodeValue::CheckMaps => self.type_check_maps(node),
            IrOpcodeValue::CheckHomomorphic => self.type_check_homomorphic(node),
            IrOpcodeValue::CheckNotTaggedHole => self.type_check_not_tagged_hole(node),
            IrOpcodeValue::CheckNumber => self.type_check_number(node),
            IrOpcodeValue::CheckNumberOrUndefined => self.type_check_number_or_undefined(node),
            IrOpcodeValue::CheckNumberFitsInt32 => self.type_check_number_fits_int32(node),
            IrOpcodeValue::CheckReceiver => self.type_check_receiver(node),
            IrOpcodeValue::CheckReceiverOrNullOrUndefined => self.type_check_receiver_or_null_or_undefined(node),
            IrOpcodeValue::CheckSmi => self.type_check_smi(node),
            IrOpcodeValue::CheckString => self.type_check_string(node),
            IrOpcodeValue::CheckStringOrStringWrapper => self.type_check_string_or_string_wrapper(node),
            IrOpcodeValue::CheckStringOrOddball => self.type_check_string_or_oddball(node),
            IrOpcodeValue::CheckSymbol => self.type_check_symbol(node),
            IrOpcodeValue::CheckTurboshaftTypeOf => self.type_check_turboshaft_type_of(node),
            IrOpcodeValue::CompareMaps => self.type_compare_maps(node),
            IrOpcodeValue::ConvertReceiver => self.type_convert_receiver(node),
            IrOpcodeValue::ConvertTaggedHoleToUndefined => self.type_convert_tagged_hole_to_undefined(node),
            IrOpcodeValue::DateNow => self.type_date_now(node),
            IrOpcodeValue::DoubleArrayMax => self.type_double_array_max(node),
            IrOpcodeValue::DoubleArrayMin => self.type_double_array_min(node),
            IrOpcodeValue::EnsureWritableFastElements => self.type_ensure_writable_fast_elements(node),
            IrOpcodeValue::FastApiCall => self.type_fast_api_call(node),
            IrOpcodeValue::FindOrderedHashMapEntry => self.type_find_ordered_hash_map_entry(node),
            IrOpcodeValue::FindOrderedHashMapEntryForInt32Key => {
                self.type_find_ordered_hash_map_entry_for_int32_key(node)
            }
            IrOpcodeValue::FindOrderedHashSetEntry => self.type_find_ordered_hash_set_entry(node),
            IrOpcodeValue::WeakCollectionGet => self.type_weak_collection_get(node),
            IrOpcodeValue::InitializeImmutableInObject => self.type_initialize_immutable_in_object(node),
            IrOpcodeValue::LoadDataViewElement => self.type_load_data_view_element(node),
            IrOpcodeValue::LoadDictionaryField => self.type_load_dictionary_field(node),
            IrOpcodeValue::LoadElement => self.type_load_element(node),
            IrOpcodeValue::LoadField => self.type_load_field(node),
            IrOpcodeValue::LoadFieldByIndex => self.type_load_field_by_index(node),
            IrOpcodeValue::LoadFromObject => self.type_load_from_object(node),
            IrOpcodeValue::LoadImmutableFromObject => self.type_load_immutable_from_object(node),
            IrOpcodeValue::LoadMessage => self.type_load_message(node),
            IrOpcodeValue::LoadStackArgument => self.type_load_stack_argument(node),
            IrOpcodeValue::LoadTypedElement => self.type_load_typed_element(node),
            IrOpcodeValue::MaybeGrowFastElements => self.type_maybe_grow_fast_elements(node),
            IrOpcodeValue::NewArgumentsElements => self.type_new_arguments_elements(node),
            IrOpcodeValue::NewConsString => self.type_new_cons_string(node),
            IrOpcodeValue::NewDoubleElements => self.type_new_double_elements(node),
            IrOpcodeValue::NewSmiOrObjectElements => self.type_new_smi_or_object_elements(node),
            IrOpcodeValue::NumberIsFinite => self.type_number_is_finite(node),
            IrOpcodeValue::NumberIsFloat64Hole => self.type_number_is_float64_hole(node),
            IrOpcodeValue::NumberIsInteger => self.type_number_is_integer(node),
            IrOpcodeValue::NumberIsMinusZero => self.type_number_is_minus_zero(node),
            IrOpcodeValue::NumberIsNaN => self.type_number_is_nan(node),
            IrOpcodeValue::NumberIsSafeInteger => self.type_number_is_safe_integer(node),
            IrOpcodeValue::ObjectIsArrayBufferView => self.type_object_is_array_buffer_view(node),
            IrOpcodeValue::ObjectIsBigInt => self.type_object_is_bigint(node),
            IrOpcodeValue::ObjectIsCallable => self.type_object_is_callable(node),
            IrOpcodeValue::ObjectIsConstructor => self.type_object_is_constructor(node),
            IrOpcodeValue::ObjectIsDetectableCallable => self.type_object_is_detectable_callable(node),
            IrOpcodeValue::ObjectIsFiniteNumber => self.type_object_is_finite_number(node),
            IrOpcodeValue::ObjectIsInteger => self.type_object_is_integer(node),
            IrOpcodeValue::ObjectIsMinusZero => self.type_object_is_minus_zero(node),
            IrOpcodeValue::ObjectIsNaN => self.type_object_is_nan(node),
            IrOpcodeValue::ObjectIsNonCallable => self.type_object_is_non_callable(node),
            IrOpcodeValue::ObjectIsNumber => self.type_object_is_number(node),
            IrOpcodeValue::ObjectIsReceiver => self.type_object_is_receiver(node),
            IrOpcodeValue::ObjectIsSafeInteger => self.type_object_is_safe_integer(node),
            IrOpcodeValue::ObjectIsSmi => self.type_object_is_smi(node),
            IrOpcodeValue::ObjectIsString => self.type_object_is_string(node),
            IrOpcodeValue::ObjectIsSymbol => self.type_object_is_symbol(node),
            IrOpcodeValue::ObjectIsUndetectable => self.type_object_is_undetectable(node),
            IrOpcodeValue::PlainPrimitiveToFloat64 => self.type_plain_primitive_to_float64(node),
            IrOpcodeValue::PlainPrimitiveToNumber => self.type_plain_primitive_to_number(node),
            IrOpcodeValue::PlainPrimitiveToWord32 => self.type_plain_primitive_to_word32(node),
            IrOpcodeValue::RestLength => self.type_rest_length(node),
            IrOpcodeValue::RuntimeAbort => self.type_runtime_abort(node),
            IrOpcodeValue::StoreDataViewElement => self.type_store_data_view_element(node),
            IrOpcodeValue::StoreElement => self.type_store_element(node),
            IrOpcodeValue::StoreField => self.type_store_field(node),
            IrOpcodeValue::StoreMessage => self.type_store_message(node),
            IrOpcodeValue::StoreSignedSmallElement => self.type_store_signed_small_element(node),
            IrOpcodeValue::StoreToObject => self.type_store_to_object(node),
            IrOpcodeValue::StoreTypedElement => self.type_store_typed_element(node),
            IrOpcodeValue::StringCharCodeAt => self.type_string_char_code_at(node),
            IrOpcodeValue::StringCodePointAt => self.type_string_code_point_at(node),
            IrOpcodeValue::StringConcat => self.type_string_concat(node),
            IrOpcodeValue::StringFromCodePointAt => self.type_string_from_code_point_at(node),
            IrOpcodeValue::StringFromSingleCharCode => self.type_string_from_single_char_code(node),
            IrOpcodeValue::StringFromSingleCodePoint => self.type_string_from_single_code_point(node),
            IrOpcodeValue::StringIndexOf => self.type_string_index_of(node),
            IrOpcodeValue::StringLength => self.type_string_length(node),
            IrOpcodeValue::StringWrapperLength => self.type_string_wrapper_length(node),
            IrOpcodeValue::StringSubstring => self.type_string_substring(node),
            IrOpcodeValue::StringLocaleCompareIntl => self.type_string_locale_compare_intl(node),
            IrOpcodeValue::StringToLowerCaseIntl => self.type_string_to_lower_case_intl(node),
            IrOpcodeValue::StringToNumber => self.type_string_to_number(node),
            IrOpcodeValue::StringToUpperCaseIntl => self.type_string_to_upper_case_intl(node),
            IrOpcodeValue::ToBoolean => self.type_to_boolean(node),
            IrOpcodeValue::TransitionAndStoreElement => self.type_transition_and_store_element(node),
            IrOpcodeValue::TransitionAndStoreNonNumberElement => {
                self.type_transition_and_store_non_number_element(node)
            }
            IrOpcodeValue::TransitionAndStoreNumberElement => self.type_transition_and_store_number_element(node),
            IrOpcodeValue::TransitionElementsKind => self.type_transition_elements_kind(node),
            IrOpcodeValue::TransitionElementsKindOrCheckMap => self.type_transition_elements_kind_or_check_map(node),
            IrOpcodeValue::TypedArrayLength => self.type_typed_array_length(node),
            IrOpcodeValue::TypeOf => self.type_type_of(node),
            IrOpcodeValue::Unsigned32Divide => self.type_unsigned32_divide(node),
            IrOpcodeValue::VerifyType => self.type_verify_type(node),
            IrOpcodeValue::GetContinuationPreservedEmbedderData => {
                self.type_get_continuation_preserved_embedder_data(node)
            }
            IrOpcodeValue::SetContinuationPreservedEmbedderData => {
                self.type_set_continuation_preserved_embedder_data(node)
            }
            IrOpcodeValue::JSCloneObject => self.type_js_clone_object(node),
            IrOpcodeValue::JSCreate => self.type_js_create(node),
            IrOpcodeValue::JSCreateArguments => self.type_js_create_arguments(node),
            IrOpcodeValue::JSCreateArray => self.type_js_create_array(node),
            IrOpcodeValue::JSCreateArrayFromIterable => self.type_js_create_array_from_iterable(node),
            IrOpcodeValue::JSCreateArrayIterator => self.type_js_create_array_iterator(node),
            IrOpcodeValue::JSCreateAsyncFunctionObject => self.type_js_create_async_function_object(node),
            IrOpcodeValue::JSCreateBoundFunction => self.type_js_create_bound_function(node),
            IrOpcodeValue::JSCreateClosure => self.type_js_create_closure(node),
            IrOpcodeValue::JSCreateCollectionIterator => self.type_js_create_collection_iterator(node),
            IrOpcodeValue::JSCreateEmptyLiteralArray => self.type_js_create_empty_literal_array(node),
            IrOpcodeValue::JSCreateEmptyLiteralObject => self.type_js_create_empty_literal_object(node),
            IrOpcodeValue::JSCreateGeneratorObject => self.type_js_create_generator_object(node),
            IrOpcodeValue::JSCreateIterResultObject => self.type_js_create_iter_result_object(node),
            IrOpcodeValue::JSCreateKeyValueArray => self.type_js_create_key_value_array(node),
            IrOpcodeValue::JSCreateLiteralArray => self.type_js_create_literal_array(node),
            IrOpcodeValue::JSCreateLiteralObject => self.type_js_create_literal_object(node),
            IrOpcodeValue::JSCreateLiteralRegExp => self.type_js_create_literal_regexp(node),
            IrOpcodeValue::JSCreateObject => self.type_js_create_object(node),
            IrOpcodeValue::JSCreateStringWrapper => self.type_js_create_string_wrapper(node),
            IrOpcodeValue::JSCreatePromise => self.type_js_create_promise(node),
            IrOpcodeValue::JSCreateStringIterator => self.type_js_create_string_iterator(node),
            IrOpcodeValue::JSCreateTypedArray => self.type_js_create_typed_array(node),
            IrOpcodeValue::JSGetTemplateObject => self.type_js_get_template_object(node),
            IrOpcodeValue::JSLoadProperty => self.type_js_load_property(node),
            IrOpcodeValue::JSLoadNamed => self.type_js_load_named(node),
            IrOpcodeValue::JSLoadNamedFromSuper => self.type_js_load_named_from_super(node),
            IrOpcodeValue::JSLoadGlobal => self.type_js_load_global(node),
            IrOpcodeValue::JSSetKeyedProperty => self.type_js_set_keyed_property(node),
            IrOpcodeValue::JSDefineKeyedOwnProperty => self.type_js_define_keyed_own_property(node),
            IrOpcodeValue::JSSetNamedProperty => self.type_js_set_named_property(node),
            IrOpcodeValue::JSSetPrototypeProperties => self.type_js_set_prototype_properties(node),
            IrOpcodeValue::JSDefineNamedOwnProperty => self.type_js_define_named_own_property(node),
            IrOpcodeValue::JSStoreGlobal => self.type_js_store_global(node),
            IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral => self.type_js_define_keyed_own_property_in_literal(node),
            IrOpcodeValue::JSStoreInArrayLiteral => self.type_js_store_in_array_literal(node),
            IrOpcodeValue::JSDeleteProperty => self.type_js_delete_property(node),
            IrOpcodeValue::JSHasProperty => self.type_js_has_property(node),
            IrOpcodeValue::JSGetSuperConstructor => self.type_js_get_super_constructor(node),
            IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct => {
                self.type_js_find_non_default_constructor_or_construct(node)
            }
            IrOpcodeValue::JSHasContextExtension => self.type_js_has_context_extension(node),
            IrOpcodeValue::JSLoadContextNoCell => self.type_js_load_context_no_cell(node),
            IrOpcodeValue::JSLoadContext => self.type_js_load_context(node),
            IrOpcodeValue::JSStoreContextNoCell => self.type_js_store_context_no_cell(node),
            IrOpcodeValue::JSStoreContext => self.type_js_store_context(node),
            IrOpcodeValue::JSCreateFunctionContext => self.type_js_create_function_context(node),
            IrOpcodeValue::JSCreateCatchContext => self.type_js_create_catch_context(node),
            IrOpcodeValue::JSCreateWithContext => self.type_js_create_with_context(node),
            IrOpcodeValue::JSCreateBlockContext => self.type_js_create_block_context(node),
            IrOpcodeValue::JSCall => self.type_js_call(node),
            IrOpcodeValue::JSCallForwardVarargs => self.type_js_call_forward_varargs(node),
            IrOpcodeValue::JSCallWithArrayLike => self.type_js_call_with_array_like(node),
            IrOpcodeValue::JSCallWithSpread => self.type_js_call_with_spread(node),
            IrOpcodeValue::JSWasmCall => self.type_js_wasm_call(node),
            IrOpcodeValue::JSConstructForwardVarargs => self.type_js_construct_forward_varargs(node),
            IrOpcodeValue::JSConstructForwardAllArgs => self.type_js_construct_forward_all_args(node),
            IrOpcodeValue::JSConstruct => self.type_js_construct(node),
            IrOpcodeValue::JSConstructWithArrayLike => self.type_js_construct_with_array_like(node),
            IrOpcodeValue::JSConstructWithSpread => self.type_js_construct_with_spread(node),
            IrOpcodeValue::JSAsyncFunctionAwait => self.type_js_async_function_await(node),
            IrOpcodeValue::JSAsyncFunctionEnter => self.type_js_async_function_enter(node),
            IrOpcodeValue::JSAsyncFunctionReject => self.type_js_async_function_reject(node),
            IrOpcodeValue::JSAsyncFunctionResolve => self.type_js_async_function_resolve(node),
            IrOpcodeValue::JSCallRuntime => self.type_js_call_runtime(node),
            IrOpcodeValue::JSDetachContextCell => self.type_js_detach_context_cell(node),
            IrOpcodeValue::JSForInEnumerate => self.type_js_for_in_enumerate(node),
            IrOpcodeValue::JSForInNext => self.type_js_for_in_next(node),
            IrOpcodeValue::JSForInPrepare => self.type_js_for_in_prepare(node),
            IrOpcodeValue::JSGetIterator => self.type_js_get_iterator(node),
            IrOpcodeValue::JSForOfNext => self.type_js_for_of_next(node),
            IrOpcodeValue::JSLoadMessage => self.type_js_load_message(node),
            IrOpcodeValue::JSStoreMessage => self.type_js_store_message(node),
            IrOpcodeValue::JSLoadModule => self.type_js_load_module(node),
            IrOpcodeValue::JSStoreModule => self.type_js_store_module(node),
            IrOpcodeValue::JSGetImportMeta => self.type_js_get_import_meta(node),
            IrOpcodeValue::JSGeneratorStore => self.type_js_generator_store(node),
            IrOpcodeValue::JSGeneratorRestoreContinuation => self.type_js_generator_restore_continuation(node),
            IrOpcodeValue::JSGeneratorRestoreContextNoCell => self.type_js_generator_restore_context_no_cell(node),
            IrOpcodeValue::JSGeneratorRestoreRegister => self.type_js_generator_restore_register(node),
            IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos => self.type_js_generator_restore_input_or_debug_pos(node),
            IrOpcodeValue::JSFulfillPromise => self.type_js_fulfill_promise(node),
            IrOpcodeValue::JSPerformPromiseThen => self.type_js_perform_promise_then(node),
            IrOpcodeValue::JSPromiseResolve => self.type_js_promise_resolve(node),
            IrOpcodeValue::JSRejectPromise => self.type_js_reject_promise(node),
            IrOpcodeValue::JSResolvePromise => self.type_js_resolve_promise(node),
            IrOpcodeValue::JSStackCheck => self.type_js_stack_check(node),
            IrOpcodeValue::JSObjectIsArray => self.type_js_object_is_array(node),
            IrOpcodeValue::JSRegExpTest => self.type_js_regexp_test(node),
            IrOpcodeValue::JSDebugger => self.type_js_debugger(node),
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
    pub unsafe fn type_or_none(&self, node: Ptr<Node>) -> Type {
        if NodeProperties::is_typed(node) { NodeProperties::get_type(node) } else { Type::none() }
    }

    #[inline]
    pub unsafe fn operand(&self, node: Ptr<Node>, i: i32) -> Type {
        let operand_node = NodeProperties::get_value_input(node, i);
        self.type_or_none(operand_node)
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.typer.zone() }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.typer.broker() }

    #[inline]
    pub unsafe fn set_weakened(&self, node_id: u32) {
        SetU32ZoneAllocator::insert_copy_2(&self.weakened_nodes, node_id.p());
    }

    #[inline]
    pub unsafe fn is_weakened(&self, node_id: u32) -> bool {
        ne_tree_const_iterator(
            SetU32ZoneAllocator::find_mut(&self.weakened_nodes, node_id.p()),
            SetU32ZoneAllocator::end_mut_2(&self.weakened_nodes),
        )
    }

    #[inline]
    pub unsafe fn integral32_or_minus_zero_to_bigint(type_: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.integral32_or_minus_zero_to_bigint(type_)
    }

    pub unsafe fn integral32_or_minus_zero_to_bigint_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::integral32_or_minus_zero_to_bigint(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_abs(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_abs(type_) }

    pub unsafe fn number_abs_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_abs(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_acos(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_acos(type_) }

    pub unsafe fn number_acos_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_acos(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_acosh(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_acosh(type_) }

    pub unsafe fn number_acosh_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_acosh(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_asin(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_asin(type_) }

    pub unsafe fn number_asin_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_asin(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_asinh(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_asinh(type_) }

    pub unsafe fn number_asinh_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_asinh(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_atan(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_atan(type_) }

    pub unsafe fn number_atan_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_atan(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_atanh(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_atanh(type_) }

    pub unsafe fn number_atanh_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_atanh(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_cbrt(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_cbrt(type_) }

    pub unsafe fn number_cbrt_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_cbrt(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_ceil(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_ceil(type_) }

    pub unsafe fn number_ceil_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_ceil(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_clz32(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_clz32(type_) }

    pub unsafe fn number_clz32_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_clz32(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_cos(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_cos(type_) }

    pub unsafe fn number_cos_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_cos(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_cosh(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_cosh(type_) }

    pub unsafe fn number_cosh_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_cosh(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_exp(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_exp(type_) }

    pub unsafe fn number_exp_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_exp(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_expm1(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_expm1(type_) }

    pub unsafe fn number_expm1_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_expm1(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_floor(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_floor(type_) }

    pub unsafe fn number_floor_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_floor(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_fround(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_fround(type_) }

    pub unsafe fn number_fround_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_fround(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_log(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_log(type_) }

    pub unsafe fn number_log_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_log(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_log10(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_log10(type_) }

    pub unsafe fn number_log10_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_log10(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_log1p(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_log1p(type_) }

    pub unsafe fn number_log1p_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_log1p(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_log2(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_log2(type_) }

    pub unsafe fn number_log2_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_log2(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_round(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_round(type_) }

    pub unsafe fn number_round_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_round(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_sign(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_sign(type_) }

    pub unsafe fn number_sign_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_sign(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_silence_nan(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_silence_nan(type_) }

    pub unsafe fn number_silence_nan_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_silence_nan(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_sin(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_sin(type_) }

    pub unsafe fn number_sin_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_sin(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_sinh(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_sinh(type_) }

    pub unsafe fn number_sinh_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_sinh(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_sqrt(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_sqrt(type_) }

    pub unsafe fn number_sqrt_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_sqrt(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_tan(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_tan(type_) }

    pub unsafe fn number_tan_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_tan(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_tanh(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_tanh(type_) }

    pub unsafe fn number_tanh_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_tanh(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_to_boolean(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_to_boolean(type_) }

    pub unsafe fn number_to_boolean_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_to_boolean(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_to_int32(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_to_int32(type_) }

    pub unsafe fn number_to_int32_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_to_int32(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_to_string(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_to_string(type_) }

    pub unsafe fn number_to_string_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_to_string(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_to_uint32(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_to_uint32(type_) }

    pub unsafe fn number_to_uint32_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_to_uint32(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_to_uint8_clamped(type_: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.number_to_uint8_clamped(type_)
    }

    pub unsafe fn number_to_uint8_clamped_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_to_uint8_clamped(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_trunc(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_trunc(type_) }

    pub unsafe fn number_trunc_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_trunc(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn bigint_negate(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.bigint_negate(type_) }

    pub unsafe fn bigint_negate_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::bigint_negate(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn check_bigint(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.check_bigint(type_) }

    pub unsafe fn check_bigint_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::check_bigint(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn checked_bigint_to_bigint64(type_: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.checked_bigint_to_bigint64(type_)
    }

    pub unsafe fn checked_bigint_to_bigint64_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::checked_bigint_to_bigint64(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn speculative_to_number(type_: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_to_number(type_)
    }

    pub unsafe fn speculative_to_number_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::speculative_to_number(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn speculative_bigint_as_int_n(type_: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_as_int_n(type_)
    }

    pub unsafe fn speculative_bigint_as_int_n_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::speculative_bigint_as_int_n(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn speculative_bigint_as_uint_n(type_: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_as_uint_n(type_)
    }

    pub unsafe fn speculative_bigint_as_uint_n_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::speculative_bigint_as_uint_n(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn speculative_bigint_negate(type_: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_negate(type_)
    }

    pub unsafe fn speculative_bigint_negate_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::speculative_bigint_negate(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn speculative_to_bigint(type_: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_to_bigint(type_)
    }

    pub unsafe fn speculative_to_bigint_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::speculative_to_bigint(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn change_uint32_to_uint64(type_: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.change_uint32_to_uint64(type_)
    }

    pub unsafe fn change_uint32_to_uint64_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::change_uint32_to_uint64(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn number_add(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_add(lhs, rhs) }

    pub unsafe fn number_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_add(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_atan2(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_atan2(lhs, rhs) }

    pub unsafe fn number_atan2_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_atan2(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_bitwise_and(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.number_bitwise_and(lhs, rhs)
    }

    pub unsafe fn number_bitwise_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_bitwise_and(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_bitwise_or(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.number_bitwise_or(lhs, rhs)
    }

    pub unsafe fn number_bitwise_or_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_bitwise_or(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_bitwise_xor(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.number_bitwise_xor(lhs, rhs)
    }

    pub unsafe fn number_bitwise_xor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_bitwise_xor(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_divide(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.number_divide(lhs, rhs)
    }

    pub unsafe fn number_divide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_divide(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_imul(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_imul(lhs, rhs) }

    pub unsafe fn number_imul_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_imul(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_max(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_max(lhs, rhs) }

    pub unsafe fn number_max_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_max(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_min(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_min(lhs, rhs) }

    pub unsafe fn number_min_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_min(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_modulus(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.number_modulus(lhs, rhs)
    }

    pub unsafe fn number_modulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_modulus(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_multiply(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.number_multiply(lhs, rhs)
    }

    pub unsafe fn number_multiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_multiply(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_pow(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.number_pow(lhs, rhs) }

    pub unsafe fn number_pow_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_pow(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_shift_left(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.number_shift_left(lhs, rhs)
    }

    pub unsafe fn number_shift_left_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_shift_left(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_shift_right(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.number_shift_right(lhs, rhs)
    }

    pub unsafe fn number_shift_right_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_shift_right(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_shift_right_logical(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.number_shift_right_logical(lhs, rhs)
    }

    pub unsafe fn number_shift_right_logical_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_shift_right_logical(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn number_subtract(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.number_subtract(lhs, rhs)
    }

    pub unsafe fn number_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_subtract(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn bigint_add(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.bigint_add(lhs, rhs) }

    pub unsafe fn bigint_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_add(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn bigint_bitwise_and(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.bigint_bitwise_and(lhs, rhs)
    }

    pub unsafe fn bigint_bitwise_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_bitwise_and(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn bigint_bitwise_or(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.bigint_bitwise_or(lhs, rhs)
    }

    pub unsafe fn bigint_bitwise_or_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_bitwise_or(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn bigint_bitwise_xor(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.bigint_bitwise_xor(lhs, rhs)
    }

    pub unsafe fn bigint_bitwise_xor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_bitwise_xor(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn bigint_divide(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.bigint_divide(lhs, rhs)
    }

    pub unsafe fn bigint_divide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_divide(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn bigint_modulus(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.bigint_modulus(lhs, rhs)
    }

    pub unsafe fn bigint_modulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_modulus(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn bigint_multiply(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.bigint_multiply(lhs, rhs)
    }

    pub unsafe fn bigint_multiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_multiply(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn bigint_shift_left(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.bigint_shift_left(lhs, rhs)
    }

    pub unsafe fn bigint_shift_left_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_shift_left(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn bigint_shift_right(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.bigint_shift_right(lhs, rhs)
    }

    pub unsafe fn bigint_shift_right_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_shift_right(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn bigint_subtract(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.bigint_subtract(lhs, rhs)
    }

    pub unsafe fn bigint_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_subtract(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_additive_safe_integer_add(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_additive_safe_integer_add(lhs, rhs)
    }

    pub unsafe fn speculative_additive_safe_integer_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_additive_safe_integer_add(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_additive_safe_integer_subtract(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_additive_safe_integer_subtract(lhs, rhs)
    }

    pub unsafe fn speculative_additive_safe_integer_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_additive_safe_integer_subtract(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_add(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_add(lhs, rhs)
    }

    pub unsafe fn speculative_number_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_add(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_bitwise_and(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_bitwise_and(lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_bitwise_and(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_bitwise_or(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_bitwise_or(lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_or_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_bitwise_or(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_bitwise_xor(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_bitwise_xor(lhs, rhs)
    }

    pub unsafe fn speculative_number_bitwise_xor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_bitwise_xor(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_divide(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_divide(lhs, rhs)
    }

    pub unsafe fn speculative_number_divide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_divide(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_modulus(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_modulus(lhs, rhs)
    }

    pub unsafe fn speculative_number_modulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_modulus(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_multiply(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_multiply(lhs, rhs)
    }

    pub unsafe fn speculative_number_multiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_multiply(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_pow(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_pow(lhs, rhs)
    }

    pub unsafe fn speculative_number_pow_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_pow(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_shift_left(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_shift_left(lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_left_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_shift_left(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_shift_right(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_shift_right(lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_right_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_shift_right(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_shift_right_logical(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_shift_right_logical(lhs, rhs)
    }

    pub unsafe fn speculative_number_shift_right_logical_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_shift_right_logical(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_number_subtract(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_number_subtract(lhs, rhs)
    }

    pub unsafe fn speculative_number_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_number_subtract(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_small_integer_add(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_small_integer_add(lhs, rhs)
    }

    pub unsafe fn speculative_small_integer_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_small_integer_add(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_small_integer_subtract(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_small_integer_subtract(lhs, rhs)
    }

    pub unsafe fn speculative_small_integer_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_small_integer_subtract(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_bigint_add(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_add(lhs, rhs)
    }

    pub unsafe fn speculative_bigint_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_add(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_bigint_bitwise_and(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_bitwise_and(lhs, rhs)
    }

    pub unsafe fn speculative_bigint_bitwise_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_bitwise_and(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_bigint_bitwise_or(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_bitwise_or(lhs, rhs)
    }

    pub unsafe fn speculative_bigint_bitwise_or_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_bitwise_or(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_bigint_bitwise_xor(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_bitwise_xor(lhs, rhs)
    }

    pub unsafe fn speculative_bigint_bitwise_xor_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_bitwise_xor(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_bigint_divide(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_divide(lhs, rhs)
    }

    pub unsafe fn speculative_bigint_divide_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_divide(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_bigint_modulus(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_modulus(lhs, rhs)
    }

    pub unsafe fn speculative_bigint_modulus_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_modulus(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_bigint_multiply(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_multiply(lhs, rhs)
    }

    pub unsafe fn speculative_bigint_multiply_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_multiply(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_bigint_shift_left(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_shift_left(lhs, rhs)
    }

    pub unsafe fn speculative_bigint_shift_left_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_shift_left(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_bigint_shift_right(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_shift_right(lhs, rhs)
    }

    pub unsafe fn speculative_bigint_shift_right_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_shift_right(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn speculative_bigint_subtract(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.speculative_bigint_subtract(lhs, rhs)
    }

    pub unsafe fn speculative_bigint_subtract_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::speculative_bigint_subtract(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn int32_add(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.int32_add(lhs, rhs) }

    pub unsafe fn int32_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::int32_add(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn int32_less_than_or_equal(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.int32_less_than_or_equal(lhs, rhs)
    }

    pub unsafe fn int32_less_than_or_equal_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::int32_less_than_or_equal(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn int32_sub(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.int32_sub(lhs, rhs) }

    pub unsafe fn int32_sub_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::int32_sub(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn int64_add(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.int64_add(lhs, rhs) }

    pub unsafe fn int64_add_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::int64_add(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn int64_sub(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.int64_sub(lhs, rhs) }

    pub unsafe fn int64_sub_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::int64_sub(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn load(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.load(lhs, rhs) }

    pub unsafe fn load_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::load(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn uint32_div(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.uint32_div(lhs, rhs) }

    pub unsafe fn uint32_div_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint32_div(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn uint32_less_than(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.uint32_less_than(lhs, rhs)
    }

    pub unsafe fn uint32_less_than_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint32_less_than(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn uint32_less_than_or_equal(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.uint32_less_than_or_equal(lhs, rhs)
    }

    pub unsafe fn uint32_less_than_or_equal_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint32_less_than_or_equal(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn uint64_div(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.uint64_div(lhs, rhs) }

    pub unsafe fn uint64_div_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint64_div(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn uint64_less_than(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.uint64_less_than(lhs, rhs)
    }

    pub unsafe fn uint64_less_than_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint64_less_than(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn uint64_less_than_or_equal(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.uint64_less_than_or_equal(lhs, rhs)
    }

    pub unsafe fn uint64_less_than_or_equal_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::uint64_less_than_or_equal(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn word32_and(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.word32_and(lhs, rhs) }

    pub unsafe fn word32_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word32_and(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn word32_equal(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.word32_equal(lhs, rhs) }

    pub unsafe fn word32_equal_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word32_equal(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn word32_or(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.word32_or(lhs, rhs) }

    pub unsafe fn word32_or_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word32_or(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn word32_shl(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.word32_shl(lhs, rhs) }

    pub unsafe fn word32_shl_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word32_shl(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn word32_shr(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.word32_shr(lhs, rhs) }

    pub unsafe fn word32_shr_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word32_shr(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn word64_and(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.word64_and(lhs, rhs) }

    pub unsafe fn word64_and_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word64_and(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn word64_shl(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.word64_shl(lhs, rhs) }

    pub unsafe fn word64_shl_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word64_shl(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn word64_shr(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { t.operation_typer.word64_shr(lhs, rhs) }

    pub unsafe fn word64_shr_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::word64_shr(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn type_js_add(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_add_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_bitwise_and(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_bitwise_and_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_bitwise_or(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_bitwise_or_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_bitwise_xor(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_bitwise_xor_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_divide(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_divide_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_equal(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_exponentiate(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_exponentiate_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_greater_than(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_greater_than_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_greater_than_or_equal(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_greater_than_or_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_has_in_prototype_chain(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_has_in_prototype_chain_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_instance_of(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_instance_of_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_less_than(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_less_than_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_less_than_or_equal(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_less_than_or_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_modulus(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_modulus_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_multiply(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_multiply_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_ordinary_has_instance(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_ordinary_has_instance_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_shift_left(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_shift_left_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_shift_right(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_shift_right_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_shift_right_logical(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_shift_right_logical_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_strict_equal(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_strict_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_subtract(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::js_subtract_typer_plain))
    }

    #[inline]
    pub unsafe fn type_number_add(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_add_plain))
    }

    #[inline]
    pub unsafe fn type_number_atan2(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_atan2_plain))
    }

    #[inline]
    pub unsafe fn type_number_bitwise_and(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_bitwise_and_plain))
    }

    #[inline]
    pub unsafe fn type_number_bitwise_or(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_bitwise_or_plain))
    }

    #[inline]
    pub unsafe fn type_number_bitwise_xor(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_bitwise_xor_plain))
    }

    #[inline]
    pub unsafe fn type_number_divide(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_divide_plain))
    }

    #[inline]
    pub unsafe fn type_number_imul(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_imul_plain))
    }

    #[inline]
    pub unsafe fn type_number_max(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_max_plain))
    }

    #[inline]
    pub unsafe fn type_number_min(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_min_plain))
    }

    #[inline]
    pub unsafe fn type_number_modulus(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_modulus_plain))
    }

    #[inline]
    pub unsafe fn type_number_multiply(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_multiply_plain))
    }

    #[inline]
    pub unsafe fn type_number_pow(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_pow_plain))
    }

    #[inline]
    pub unsafe fn type_number_shift_left(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_shift_left_plain))
    }

    #[inline]
    pub unsafe fn type_number_shift_right(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_shift_right_plain))
    }

    #[inline]
    pub unsafe fn type_number_shift_right_logical(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_shift_right_logical_plain))
    }

    #[inline]
    pub unsafe fn type_number_subtract(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::number_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_add(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::bigint_add_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_bitwise_and(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::bigint_bitwise_and_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_bitwise_or(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::bigint_bitwise_or_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_bitwise_xor(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::bigint_bitwise_xor_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_divide(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::bigint_divide_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_modulus(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::bigint_modulus_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_multiply(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::bigint_multiply_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_shift_left(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::bigint_shift_left_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_shift_right(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::bigint_shift_right_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_subtract(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::bigint_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_additive_safe_integer_add(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_additive_safe_integer_add_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_additive_safe_integer_subtract(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_additive_safe_integer_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_add(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_add_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_bitwise_and(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_bitwise_and_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_bitwise_or(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_bitwise_or_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_bitwise_xor(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_bitwise_xor_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_divide(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_divide_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_modulus(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_modulus_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_multiply(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_multiply_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_pow(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_pow_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_shift_left(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_shift_left_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_shift_right(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_shift_right_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_shift_right_logical(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_shift_right_logical_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_subtract(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_number_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_small_integer_add(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_small_integer_add_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_small_integer_subtract(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_small_integer_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_add(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_bigint_add_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_bitwise_and(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_bigint_bitwise_and_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_bitwise_or(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_bigint_bitwise_or_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_bitwise_xor(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_bigint_bitwise_xor_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_divide(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_bigint_divide_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_modulus(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_bigint_modulus_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_multiply(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_bigint_multiply_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_shift_left(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_bigint_shift_left_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_shift_right(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_bigint_shift_right_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_subtract(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::speculative_bigint_subtract_plain))
    }

    #[inline]
    pub unsafe fn type_int32_add(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::int32_add_plain))
    }

    #[inline]
    pub unsafe fn type_int32_less_than_or_equal(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::int32_less_than_or_equal_plain))
    }

    #[inline]
    pub unsafe fn type_int32_sub(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::int32_sub_plain))
    }

    #[inline]
    pub unsafe fn type_int64_add(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::int64_add_plain))
    }

    #[inline]
    pub unsafe fn type_int64_sub(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::int64_sub_plain))
    }

    #[inline]
    pub unsafe fn type_load(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::load_plain))
    }

    #[inline]
    pub unsafe fn type_uint32_div(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::uint32_div_plain))
    }

    #[inline]
    pub unsafe fn type_uint32_less_than(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::uint32_less_than_plain))
    }

    #[inline]
    pub unsafe fn type_uint32_less_than_or_equal(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::uint32_less_than_or_equal_plain))
    }

    #[inline]
    pub unsafe fn type_uint64_div(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::uint64_div_plain))
    }

    #[inline]
    pub unsafe fn type_uint64_less_than(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::uint64_less_than_plain))
    }

    #[inline]
    pub unsafe fn type_uint64_less_than_or_equal(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::uint64_less_than_or_equal_plain))
    }

    #[inline]
    pub unsafe fn type_word32_and(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::word32_and_plain))
    }

    #[inline]
    pub unsafe fn type_word32_equal(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::word32_equal_plain))
    }

    #[inline]
    pub unsafe fn type_word32_or(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::word32_or_plain))
    }

    #[inline]
    pub unsafe fn type_word32_shl(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::word32_shl_plain))
    }

    #[inline]
    pub unsafe fn type_word32_shr(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::word32_shr_plain))
    }

    #[inline]
    pub unsafe fn type_word64_and(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::word64_and_plain))
    }

    #[inline]
    pub unsafe fn type_word64_shl(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::word64_shl_plain))
    }

    #[inline]
    pub unsafe fn type_word64_shr(&self, left: Type, right: Type) -> Type {
        self.type_binary_op_type(left, right, Some(Self::word64_shr_plain))
    }

    #[inline]
    pub unsafe fn type_integral32_or_minus_zero_to_bigint(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::integral32_or_minus_zero_to_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_number_abs(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_abs_plain))
    }

    #[inline]
    pub unsafe fn type_number_acos(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_acos_plain))
    }

    #[inline]
    pub unsafe fn type_number_acosh(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_acosh_plain))
    }

    #[inline]
    pub unsafe fn type_number_asin(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_asin_plain))
    }

    #[inline]
    pub unsafe fn type_number_asinh(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_asinh_plain))
    }

    #[inline]
    pub unsafe fn type_number_atan(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_atan_plain))
    }

    #[inline]
    pub unsafe fn type_number_atanh(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_atanh_plain))
    }

    #[inline]
    pub unsafe fn type_number_cbrt(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_cbrt_plain))
    }

    #[inline]
    pub unsafe fn type_number_ceil(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_ceil_plain))
    }

    #[inline]
    pub unsafe fn type_number_clz32(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_clz32_plain))
    }

    #[inline]
    pub unsafe fn type_number_cos(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_cos_plain))
    }

    #[inline]
    pub unsafe fn type_number_cosh(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_cosh_plain))
    }

    #[inline]
    pub unsafe fn type_number_exp(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_exp_plain))
    }

    #[inline]
    pub unsafe fn type_number_expm1(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_expm1_plain))
    }

    #[inline]
    pub unsafe fn type_number_floor(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_floor_plain))
    }

    #[inline]
    pub unsafe fn type_number_fround(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_fround_plain))
    }

    #[inline]
    pub unsafe fn type_number_log(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_log_plain))
    }

    #[inline]
    pub unsafe fn type_number_log10(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_log10_plain))
    }

    #[inline]
    pub unsafe fn type_number_log1p(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_log1p_plain))
    }

    #[inline]
    pub unsafe fn type_number_log2(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_log2_plain))
    }

    #[inline]
    pub unsafe fn type_number_round(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_round_plain))
    }

    #[inline]
    pub unsafe fn type_number_sign(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_sign_plain))
    }

    #[inline]
    pub unsafe fn type_number_silence_nan(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_silence_nan_plain))
    }

    #[inline]
    pub unsafe fn type_number_sin(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_sin_plain))
    }

    #[inline]
    pub unsafe fn type_number_sinh(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_sinh_plain))
    }

    #[inline]
    pub unsafe fn type_number_sqrt(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_sqrt_plain))
    }

    #[inline]
    pub unsafe fn type_number_tan(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_tan_plain))
    }

    #[inline]
    pub unsafe fn type_number_tanh(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_tanh_plain))
    }

    #[inline]
    pub unsafe fn type_number_to_boolean(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_to_boolean_plain))
    }

    #[inline]
    pub unsafe fn type_number_to_int32(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_to_int32_plain))
    }

    #[inline]
    pub unsafe fn type_number_to_string(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_to_string_plain))
    }

    #[inline]
    pub unsafe fn type_number_to_uint32(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_to_uint32_plain))
    }

    #[inline]
    pub unsafe fn type_number_to_uint8_clamped(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_to_uint8_clamped_plain))
    }

    #[inline]
    pub unsafe fn type_number_trunc(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::number_trunc_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_negate(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::bigint_negate_plain))
    }

    #[inline]
    pub unsafe fn type_check_bigint(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::check_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_checked_bigint_to_bigint64(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::checked_bigint_to_bigint64_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_to_number(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::speculative_to_number_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_as_int_n(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::speculative_bigint_as_int_n_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_as_uint_n(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::speculative_bigint_as_uint_n_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_negate(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::speculative_bigint_negate_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_to_bigint(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::speculative_to_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_change_uint32_to_uint64(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::change_uint32_to_uint64_plain))
    }

    pub unsafe fn js_add_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_add_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_bitwise_and_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_bitwise_and_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_bitwise_or_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_bitwise_or_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_bitwise_xor_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_bitwise_xor_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_divide_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_divide_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_exponentiate_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_exponentiate_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_greater_than_or_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_greater_than_or_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_greater_than_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_greater_than_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_has_in_prototype_chain_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_has_in_prototype_chain_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_instance_of_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_instance_of_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_less_than_or_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_less_than_or_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_less_than_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_less_than_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_modulus_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_modulus_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_multiply_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_multiply_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_ordinary_has_instance_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_ordinary_has_instance_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_shift_left_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_shift_left_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_shift_right_logical_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_shift_right_logical_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_shift_right_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_shift_right_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_strict_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_strict_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn js_subtract_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::js_subtract_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn update_type(&self, node: Ptr<Node>, mut current: Type) -> Reduction {
        if NodeProperties::is_typed(node) {
            // Widen the type of a previously typed node.
            let previous = NodeProperties::get_type(node);
            if matches!(node.opcode(), IrOpcodeValue::Phi)
                || matches!(node.opcode(), IrOpcodeValue::InductionVariablePhi)
            {
                // Speed up termination in the presence of range types:
                current = self.weaken(node, current, previous);
            }
            if !previous.is(current) {
                rt::object!(ostream = ostringstream::construct());
                node.print_with_os(ostream.cast(), 1);
                {
                    rt::temp!(t, string);
                    ostream.str(t.p());
                    v8_fatal(c"UpdateType error for node %s".p(), rt::va!(t.live().c_str()))
                }
            }
            NodeProperties::set_type(node, current);
            if !current.is(previous) {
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
    unsafe fn destroy(this: *mut TyperVisitor) { TyperVisitor::destroy(&*this) }
}

pub static TYPER_VISITOR_VTABLE: rt::Const<(rt::VTable<TyperVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TyperVisitorVtable {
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

impl Typer {
    pub unsafe fn run(&self) { self.run_with_roots(Ptr::to(&mut NodeVector::new(self.zone())), Ptr::null()); }

    /// TODO(bmeurer,jarin): Remove this once we have a notion of "roots" on
    /// TFGraph.
    pub unsafe fn run_with_roots(&self, roots: Ptr<NodeVector>, induction_vars: Ptr<LoopVariableOptimizer>) {
        if !induction_vars.is_null() {
            induction_vars.change_to_induction_variable_phis();
        }
        rt::object!(visitor = TyperVisitor::construct(self.p(), induction_vars));
        rt::object!(
            graph_reducer = GraphReducer::construct(
                self.zone(),
                self.graph(),
                self.tick_counter,
                self.broker(),
                Ptr::null(),
                Ptr::null()
            )
        );
        graph_reducer.add_reducer(visitor.cast());
        for root in rt::values(roots.begin(), roots.end()) {
            graph_reducer.reduce_node(root);
        }
        graph_reducer.reduce_graph();
        if !induction_vars.is_null() {
            // Validate the types computed by type_induction_variable_phi.
            let range = induction_vars.induction_variables();
            let begin = range.begin();
            let end = range.end();
            while map::ne_tree_const_iterator(begin, end) {
                let entry = *begin.deref();
                let induction_var = entry.second;
                if matches!(induction_var.phi().opcode(), IrOpcodeValue::InductionVariablePhi) {
                    check!(
                        visitor.induction_variable_phi_type_is_prefixed_point(induction_var),
                        c"visitor.InductionVariablePhiTypeIsPrefixedPoint(induction_var)"
                    );
                }
                begin.inc();
            }
            induction_vars.change_to_phis_and_insert_guards();
        }
    }
}

impl TyperDecorator {
    pub unsafe fn decorate(&self, node: Ptr<Node>) {
        if node.op().value_output_count() > 0 {
            // Only eagerly type-decorate nodes with known input types.
            // Other cases will generally require a proper fixpoint iteration with Run.
            let is_typed = NodeProperties::is_typed(node);
            if is_typed || NodeProperties::all_value_inputs_are_typed(node) {
                rt::object!(typing = TyperVisitor::construct(self.typer, Ptr::null()));
                let mut type_ = typing.type_node(node);
                if is_typed {
                    type_ = Type::intersect(type_, NodeProperties::get_type(node), self.typer.zone());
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
    pub unsafe fn type_unary_op(&self, node: Ptr<Node>, f: Option<unsafe fn(usize, *mut Typer) -> Type>) -> Type {
        let input = self.operand(node, 0);
        self.type_unary_op_type(input, f)
    }

    #[inline]
    pub unsafe fn type_unary_op_type(&self, input: Type, f: Option<unsafe fn(usize, *mut Typer) -> Type>) -> Type {
        if input.is_none() { Type::none() } else { rt::known(f)(rt::same_bytes(input), self.typer.raw()) }
    }

    #[inline]
    pub unsafe fn type_binary_op(
        &self,
        node: Ptr<Node>,
        f: Option<unsafe fn(usize, usize, *mut Typer) -> Type>,
    ) -> Type {
        let left = self.operand(node, 0);
        let right = self.operand(node, 1);
        self.type_binary_op_type(left, right, f)
    }

    #[inline]
    pub unsafe fn type_binary_op_type(
        &self,
        left: Type,
        right: Type,
        f: Option<unsafe fn(usize, usize, *mut Typer) -> Type>,
    ) -> Type {
        if left.is_none() || right.is_none() {
            Type::none()
        } else {
            rt::known(f)(rt::same_bytes(left), rt::same_bytes(right), self.typer.raw())
        }
    }

    pub unsafe fn binary_number_op_typer(
        mut lhs: Type,
        mut rhs: Type,
        t: Ptr<Typer>,
        f: Option<unsafe fn(usize, usize, *mut Typer) -> Type>,
    ) -> Type {
        lhs = Self::to_numeric(lhs, t);
        rhs = Self::to_numeric(rhs, t);
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let lhs_is_number = lhs.is(Type::number());
        let rhs_is_number = rhs.is(Type::number());
        if lhs_is_number && rhs_is_number {
            return rt::known(f)(rt::same_bytes(lhs), rt::same_bytes(rhs), t.raw());
        }
        // In order to maintain monotonicity, the following two conditions are
        // intentionally asymmetric.
        if lhs_is_number {
            return Type::number();
        }
        if lhs.is(Type::bigint()) {
            return Type::bigint();
        }
        Type::numeric()
    }

    pub unsafe fn invert(outcome: Flags<u32, u32, u32>, t: Ptr<Typer>) -> Flags<u32, u32, u32> {
        let result = Flags::<u32, u32, u32>::with_mask(0);
        if bitand_4(outcome, Self::COMPARISON_UNDEFINED).to_mask_type() != 0 {
            result.bitor_assign(Self::COMPARISON_UNDEFINED);
        }
        if bitand_4(outcome, Self::COMPARISON_TRUE).to_mask_type() != 0 {
            result.bitor_assign(Self::COMPARISON_FALSE);
        }
        if bitand_4(outcome, Self::COMPARISON_FALSE).to_mask_type() != 0 {
            result.bitor_assign(Self::COMPARISON_TRUE);
        }
        result
    }

    pub unsafe fn falsify_undefined(outcome: Flags<u32, u32, u32>, t: Ptr<Typer>) -> Type {
        if outcome.to_mask_type() == 0 {
            return Type::none();
        }
        if bitand_4(outcome, Self::COMPARISON_FALSE).to_mask_type() != 0
            || bitand_4(outcome, Self::COMPARISON_UNDEFINED).to_mask_type() != 0
        {
            return if bitand_4(outcome, Self::COMPARISON_TRUE).to_mask_type() != 0 {
                Type::boolean()
            } else {
                t.singleton_false
            };
        }
        // DCHECK_NE(0, outcome & COMPARISON_TRUE);
        t.singleton_true
    }

    pub unsafe fn bitwise_not(mut type_: Type, t: Ptr<Typer>) -> Type {
        type_ = Self::to_numeric(type_, t);
        if type_.is(Type::number()) {
            return Self::number_bitwise_xor(type_, t.cache.singleton_minus_one, t);
        }
        if type_.is(Type::bigint()) {
            return Type::bigint();
        }
        Type::numeric()
    }

    pub unsafe fn bitwise_not_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::bitwise_not(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn decrement(mut type_: Type, t: Ptr<Typer>) -> Type {
        type_ = Self::to_numeric(type_, t);
        if type_.is(Type::number()) {
            return Self::number_subtract(type_, t.cache.singleton_one, t);
        }
        if type_.is(Type::bigint()) {
            return Type::bigint();
        }
        Type::numeric()
    }

    pub unsafe fn decrement_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::decrement(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn increment(mut type_: Type, t: Ptr<Typer>) -> Type {
        type_ = Self::to_numeric(type_, t);
        if type_.is(Type::number()) {
            return Self::number_add(type_, t.cache.singleton_one, t);
        }
        if type_.is(Type::bigint()) {
            return Type::bigint();
        }
        Type::numeric()
    }

    pub unsafe fn increment_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::increment(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn negate(mut type_: Type, t: Ptr<Typer>) -> Type {
        type_ = Self::to_numeric(type_, t);
        if type_.is(Type::number()) {
            return Self::number_multiply(type_, t.cache.singleton_minus_one, t);
        }
        if type_.is(Type::bigint()) {
            return Type::bigint();
        }
        Type::numeric()
    }

    pub unsafe fn negate_plain(p0: usize, p1: *mut Typer) -> Type { Self::negate(rt::same_bytes(p0), Ptr::new(p1)) }

    // Type conversion.

    pub unsafe fn to_primitive(type_: Type, t: Ptr<Typer>) -> Type {
        if type_.is(Type::primitive()) && !type_.maybe(Type::receiver()) {
            return type_;
        }
        Type::primitive()
    }

    pub unsafe fn to_boolean_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::to_boolean(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn to_boolean(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer().to_boolean(type_) }

    pub unsafe fn to_integer(mut type_: Type, t: Ptr<Typer>) -> Type {
        // ES6 section 7.1.4 ToInteger ( argument )
        type_ = Self::to_number(type_, t);
        if type_.is(t.cache.integer) {
            return type_;
        }
        if type_.is(t.cache.integer_or_minus_zero_or_nan) {
            return Type::union_(Type::intersect(type_, t.cache.integer, t.zone()), t.cache.singleton_zero, t.zone());
        }
        t.cache.integer
    }

    pub unsafe fn to_length(mut type_: Type, t: Ptr<Typer>) -> Type {
        // ES6 section 7.1.15 ToLength ( argument )
        type_ = Self::to_integer(type_, t);
        if type_.is_none() {
            return type_;
        }
        let mut min = type_.min();
        let mut max = type_.max();
        if max <= 0.0 {
            return Type::constant(0.0, t.zone());
        }
        if min >= MAX_SAFE_INTEGER {
            return Type::constant(MAX_SAFE_INTEGER, t.zone());
        }
        if min <= 0.0 {
            min = 0.0;
        }
        if max >= MAX_SAFE_INTEGER {
            max = MAX_SAFE_INTEGER;
        }
        Type::range_f64(min, max, t.zone())
    }

    pub unsafe fn to_length_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::to_length(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn to_name(mut type_: Type, t: Ptr<Typer>) -> Type {
        // ES6 section 7.1.14 ToPropertyKey ( argument )
        type_ = Self::to_primitive(type_, t);
        if type_.is(Type::name()) {
            return type_;
        }
        if type_.maybe(Type::symbol()) {
            return Type::name();
        }
        Self::to_string(type_, t)
    }

    pub unsafe fn to_name_plain(p0: usize, p1: *mut Typer) -> Type { Self::to_name(rt::same_bytes(p0), Ptr::new(p1)) }

    pub unsafe fn to_number_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::to_number(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn to_number(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.to_number(type_) }

    pub unsafe fn to_number_convert_bigint_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::to_number_convert_bigint(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn to_number_convert_bigint(type_: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.to_number_convert_bigint(type_)
    }

    pub unsafe fn to_bigint_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::to_bigint(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn to_bigint(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.to_bigint(type_) }

    pub unsafe fn to_bigint_convert_number_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::to_bigint_convert_number(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn to_bigint_convert_number(type_: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer.to_bigint_convert_number(type_)
    }

    pub unsafe fn to_numeric_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::to_numeric(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn to_numeric(type_: Type, t: Ptr<Typer>) -> Type { t.operation_typer.to_numeric(type_) }

    pub unsafe fn to_object_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::to_object(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn to_object(type_: Type, t: Ptr<Typer>) -> Type {
        // ES6 section 7.1.13 ToObject ( argument )
        if type_.is(Type::receiver()) {
            return type_;
        }
        if type_.is(Type::primitive()) {
            return Type::string_wrapper_or_other_object();
        }
        if !type_.maybe(Type::other_undetectable()) {
            return Type::detectable_receiver();
        }
        Type::receiver()
    }

    pub unsafe fn to_string(mut type_: Type, t: Ptr<Typer>) -> Type {
        // ES6 section 7.1.12 ToString ( argument )
        type_ = Self::to_primitive(type_, t);
        if type_.is(Type::string()) {
            return type_;
        }
        Type::string()
    }

    pub unsafe fn to_string_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::to_string(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_array_buffer_view_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_array_buffer_view(rt::same_bytes(p0), Ptr::new(p1))
    }

    // Type checks.

    pub unsafe fn object_is_array_buffer_view(type_: Type, t: Ptr<Typer>) -> Type {
        // TODO(turbofan): Introduce a Type::ArrayBufferView?
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::typed_array()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::typed_array()) && !type_.maybe(Type::other_object()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_bigint_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_bigint(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_bigint(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::bigint()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::bigint()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_callable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_callable(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_callable(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::callable()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::callable()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_constructor_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_constructor(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_constructor(type_: Type, t: Ptr<Typer>) -> Type {
        // TODO(turbofan): Introduce a Type::Constructor?
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is_heap_constant() && type_.as_heap_constant().ref_().map(t.broker()).is_constructor() {
            return t.singleton_true;
        }
        if !type_.maybe(Type::callable()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_detectable_callable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_detectable_callable(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_detectable_callable(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::detectable_callable()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::detectable_callable()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_minus_zero_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_minus_zero(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_minus_zero(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::minus_zero()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::minus_zero()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn number_is_minus_zero_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_is_minus_zero(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn number_is_minus_zero(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::minus_zero()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::minus_zero()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_nan_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_nan(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_nan(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::nan()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::nan()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn number_is_nan_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::number_is_nan(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn number_is_nan(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::nan()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::nan()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_non_callable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_non_callable(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_non_callable(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::non_callable()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::non_callable()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_number_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_number(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_number(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::number()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::number()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_receiver_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_receiver(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_receiver(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::receiver()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::receiver()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_smi_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_smi(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_smi(type_: Type, t: Ptr<Typer>) -> Type {
        if !type_.maybe(Type::signed_small()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_string_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_string(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_string(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::string()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::string()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_symbol_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_symbol(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_symbol(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::symbol()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::symbol()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    pub unsafe fn object_is_undetectable_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::object_is_undetectable(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn object_is_undetectable(type_: Type, t: Ptr<Typer>) -> Type {
        check!(!type_.is_none(), c"!type.IsNone()");
        if type_.is(Type::undetectable()) {
            return t.singleton_true;
        }
        if !type_.maybe(Type::undetectable()) {
            return t.singleton_false;
        }
        Type::boolean()
    }

    // -----------------------------------------------------------------------------

    // Control operators.

    #[inline]
    pub unsafe fn type_start(&self, node: Ptr<Node>) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_if_exception(&self, node: Ptr<Node>) -> Type { Type::non_internal() }

    // Common operators.

    #[inline]
    pub unsafe fn type_parameter(&self, node: Ptr<Node>) -> Type {
        let start = StartNode::new(node.input_at(0));
        let index = parameter_index_of(node.op());
        if index == Linkage::JS_CALL_CLOSURE_PARAM_INDEX {
            return Type::function();
        } else if index == 0 {
            if bitand_4(self.typer.flags(), TyperFlag::ThisIsReceiver).to_mask_type() != 0 {
                return Type::receiver();
            } else {
                // Parameter[this] can be a hole type for derived class constructors.
                return Type::union_(Type::hole(), Type::non_internal(), self.typer.zone());
            }
        } else if index == start.new_target_parameter_index() {
            if bitand_4(self.typer.flags(), TyperFlag::NewTargetIsReceiver).to_mask_type() != 0 {
                return Type::receiver();
            } else {
                return Type::union_(Type::receiver(), Type::undefined(), self.typer.zone());
            }
        } else if index == start.arg_count_parameter_index() {
            return Type::range_f64(0.0, FixedArray::MAX_LENGTH as f64, self.typer.zone());
        } else if index == start.context_parameter_index() {
            return Type::other_internal();
        }
        // Maglev parameter elision can insert OptimizedOut holes.
        Type::union_(Type::non_internal(), Type::hole(), self.typer.zone())
    }

    #[inline]
    pub unsafe fn type_osr_value(&self, node: Ptr<Node>) -> Type {
        if osr_value_index_of(node.op()) == Linkage::OSR_CONTEXT_SPILL_SLOT_INDEX {
            Type::other_internal()
        } else {
            Type::any()
        }
    }

    #[inline]
    pub unsafe fn type_retain(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_int32_constant(&self, node: Ptr<Node>) -> Type { Type::machine() }

    #[inline]
    pub unsafe fn type_int64_constant(&self, node: Ptr<Node>) -> Type { Type::machine() }

    #[inline]
    pub unsafe fn type_tagged_index_constant(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_relocatable_int32_constant(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_relocatable_int64_constant(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_float32_constant(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_float64_constant(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_number_constant(&self, node: Ptr<Node>) -> Type {
        let number = *op_parameter::<f64, OpEqualToF64, OpHashF64>(node.op());
        Type::constant(number, self.zone())
    }

    #[inline]
    pub unsafe fn type_heap_constant(&self, node: Ptr<Node>) -> Type {
        self.type_constant(Handle::from_handle(heap_constant_of(node.op())))
    }

    #[inline]
    pub unsafe fn type_compressed_heap_constant(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_trusted_heap_constant(&self, node: Ptr<Node>) -> Type {
        self.type_constant(Handle::from_handle(heap_constant_of(node.op())))
    }

    #[inline]
    pub unsafe fn type_external_constant(&self, node: Ptr<Node>) -> Type { Type::external_pointer() }

    #[inline]
    pub unsafe fn type_pointer_constant(&self, node: Ptr<Node>) -> Type { Type::external_pointer() }

    #[inline]
    pub unsafe fn type_select(&self, node: Ptr<Node>) -> Type {
        Type::union_(self.operand(node, 1), self.operand(node, 2), self.zone())
    }

    #[inline]
    pub unsafe fn type_phi(&self, node: Ptr<Node>) -> Type {
        let arity = node.op().value_input_count();
        let mut type_ = self.operand(node, 0);
        for i in 1..arity {
            type_ = Type::union_(type_, self.operand(node, i), self.zone());
        }
        type_
    }

    #[inline]
    pub unsafe fn type_enter_machine_graph(&self, node: Ptr<Node>) -> Type { Type::machine() }

    #[inline]
    pub unsafe fn type_exit_machine_graph(&self, node: Ptr<Node>) -> Type {
        *exit_machine_graph_parameters_of(node.op()).output_type()
    }

    #[inline]
    pub unsafe fn type_induction_variable_phi(&self, node: Ptr<Node>) -> Type {
        let arity = NodeProperties::get_control_input(node, 0).op().control_input_count();
        rt::dcheck!(matches!(NodeProperties::get_control_input(node, 0).opcode(), IrOpcodeValue::Loop));
        rt::dcheck!(2 == NodeProperties::get_control_input(node, 0).input_count());
        let initial_type = self.operand(node, 0);
        let increment_type = self.operand(node, 2);
        // Fallback to normal phi typing in a variety of cases:
        // - when the induction variable is not initially of type Integer, because we
        //   want to work with ranges in the algorithm below.
        // - when the increment is zero, because in that case normal phi typing will
        //   generally yield a more precise type.
        // - when the induction variable can become NaN (through addition/subtraction
        //   of opposing infinities), because the code below can't handle that case.
        if initial_type.is_none()
            || increment_type.is(self.typer.cache.singleton_zero)
            || !initial_type.is(self.typer.cache.integer)
            || !increment_type.is(self.typer.cache.integer)
            || increment_type.min() == -f64::INFINITY
            || increment_type.max() == f64::INFINITY
        {
            // Unfortunately, without baking in the previous type, monotonicity might be
            // violated because we might not yet have retyped the incrementing operation
            // even though the increment's type might been already reflected in the
            // induction variable phi.
            let mut type_: Type =
                if NodeProperties::is_typed(node) { NodeProperties::get_type(node) } else { Type::none() };
            for i in 0..arity {
                type_ = Type::union_(type_, self.operand(node, i), self.zone());
            }
            return type_;
        }
        let res = self.induction_vars.induction_variables().find(Ptr::to(&mut (node.id() as i32)));
        // DCHECK_NE(res, induction_vars->induction_variables().end());
        let induction_var = res.arrow().second;
        let arithmetic_type = induction_var.type_();
        let mut min: f64 = -f64::INFINITY;
        let mut max: f64 = f64::INFINITY;
        let increment_min: f64;
        let increment_max: f64;
        if matches!(arithmetic_type, ArithmeticType::Addition) {
            increment_min = increment_type.min();
            increment_max = increment_type.max();
        } else {
            rt::dcheck!(matches!(arithmetic_type, ArithmeticType::Subtraction));
            increment_min = -increment_type.max();
            increment_max = -increment_type.min();
        }
        if increment_min >= 0.0 {
            // Increasing sequence.
            min = initial_type.min();
            let range = induction_var.upper_bounds();
            for bound in rt::values(range.begin(), range.end()) {
                let bound_type = self.type_or_none(bound.bound);
                // If the type is not an integer, just skip the bound.
                if !bound_type.is(self.typer.cache.integer) {
                    continue;
                }
                // If the type is not inhabited, then we can take the initial value.
                if bound_type.is_none() {
                    max = initial_type.max();
                    break;
                }
                let mut bound_max = bound_type.max();
                if matches!(bound.kind, ConstraintKind::Strict) {
                    bound_max -= 1.0;
                }
                max = rt::min(max, bound_max + increment_max);
            }
            // The upper bound must be at least the initial value's upper bound.
            max = rt::max(max, initial_type.max());
        } else if increment_max <= 0.0 {
            // Decreasing sequence.
            max = initial_type.max();
            let range = induction_var.lower_bounds();
            for bound in rt::values(range.begin(), range.end()) {
                let bound_type = self.type_or_none(bound.bound);
                // If the type is not an integer, just skip the bound.
                if !bound_type.is(self.typer.cache.integer) {
                    continue;
                }
                // If the type is not inhabited, then we can take the initial value.
                if bound_type.is_none() {
                    min = initial_type.min();
                    break;
                }
                let mut bound_min = bound_type.min();
                if matches!(bound.kind, ConstraintKind::Strict) {
                    bound_min += 1.0;
                }
                min = rt::max(min, bound_min + increment_min);
            }
            // The lower bound must be at most the initial value's lower bound.
            min = rt::min(min, initial_type.min());
        } else {
            // If the increment can be both positive and negative, the variable can go
            // arbitrarily far. Use the maximal range in that case. Note that this may
            // be less precise than what ordinary typing would produce.
            min = -f64::INFINITY;
            max = f64::INFINITY;
        }
        if FlagValues::TRACE_TURBO_LOOP.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 3>(
                shl_2(
                    shl::<_, 3>(
                        shl_2(
                            shl::<_, 4>(
                                shl_2(
                                    shl::<_, 10>(
                                        shl_4::<_, Ptr<i8>, _>(
                                            shl::<_, 22>(
                                                shl_2(
                                                    shl::<_, 7>(
                                                        shl_stdout_stream(t, setprecision_2(10)),
                                                        Ptr::new(rt::literal(b"Loop (\0")),
                                                    ),
                                                    NodeProperties::get_control_input(node, 0).id(),
                                                ),
                                                Ptr::new(rt::literal(b") variable bounds in \0")),
                                            ),
                                            if matches!(arithmetic_type, ArithmeticType::Addition) {
                                                c"addition".p()
                                            } else {
                                                c"subtraction".p()
                                            },
                                        ),
                                        Ptr::new(rt::literal(b" for phi \0")),
                                    ),
                                    node.id(),
                                ),
                                Ptr::new(rt::literal(b": (\0")),
                            ),
                            min,
                        ),
                        Ptr::new(rt::literal(b", \0")),
                    ),
                    max,
                ),
                Ptr::new(rt::literal(b")\n\0")),
            );
        }
        Type::range_f64(min, max, self.typer.zone())
    }

    pub unsafe fn induction_variable_phi_type_is_prefixed_point(&self, induction_var: Ptr<InductionVariable>) -> bool {
        let node = induction_var.phi();
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::InductionVariablePhi));
        let arith = node.input_at(1);
        let mut type_ = NodeProperties::get_type(node);
        let initial_type = self.operand(node, 0);
        let arith_type = self.operand(node, 1);
        let increment_type = self.operand(node, 2);
        // Intersect {type} with useful bounds.
        let range = induction_var.upper_bounds();
        for bound in rt::values(range.begin(), range.end()) {
            let mut bound_type = self.type_or_none(bound.bound);
            if !bound_type.is(self.typer.cache.integer) {
                continue;
            }
            if !bound_type.is_none() {
                bound_type = Type::range_f64(
                    -f64::INFINITY,
                    bound_type.max() - matches!(bound.kind, ConstraintKind::Strict) as i32 as f64,
                    self.zone(),
                );
            }
            type_ = Type::intersect(type_, bound_type, self.typer.zone());
        }
        let range_2 = induction_var.lower_bounds();
        for bound in rt::values(range_2.begin(), range_2.end()) {
            let mut bound_type = self.type_or_none(bound.bound);
            if !bound_type.is(self.typer.cache.integer) {
                continue;
            }
            if !bound_type.is_none() {
                bound_type = Type::range_f64(
                    bound_type.min() + matches!(bound.kind, ConstraintKind::Strict) as i32 as f64,
                    f64::INFINITY,
                    self.typer.zone(),
                );
            }
            type_ = Type::intersect(type_, bound_type, self.typer.zone());
        }
        if arith_type.is_none() {
            type_ = Type::none();
        } else {
            // We support a few additional type conversions on the lhs of the arithmetic
            // operation. This needs to be kept in sync with the corresponding code in
            // {LoopVariableOptimizer::try_get_induction_variable}.
            let arith_input = arith.input_at(0);
            match arith_input.opcode() {
                IrOpcodeValue::SpeculativeToNumber => {
                    type_ = self.typer.operation_typer.speculative_to_number(type_);
                }
                IrOpcodeValue::JSToNumber => {
                    type_ = self.typer.operation_typer.to_number(type_);
                }
                IrOpcodeValue::JSToNumberConvertBigInt => {
                    type_ = self.typer.operation_typer.to_number_convert_bigint(type_);
                }
                _ => {}
            }
            // Apply ordinary typing to the "increment" operation.
            // clang-format off
            match arith.opcode() {
                IrOpcodeValue::JSAdd => {
                    type_ = self.type_js_add(type_, increment_type);
                }
                IrOpcodeValue::JSSubtract => {
                    type_ = self.type_js_subtract(type_, increment_type);
                }
                IrOpcodeValue::NumberAdd => {
                    type_ = self.type_number_add(type_, increment_type);
                }
                IrOpcodeValue::NumberSubtract => {
                    type_ = self.type_number_subtract(type_, increment_type);
                }
                IrOpcodeValue::SpeculativeNumberAdd => {
                    type_ = self.type_speculative_number_add(type_, increment_type);
                }
                IrOpcodeValue::SpeculativeNumberSubtract => {
                    type_ = self.type_speculative_number_subtract(type_, increment_type);
                }
                IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd => {
                    type_ = self.type_speculative_additive_safe_integer_add(type_, increment_type);
                }
                IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract => {
                    type_ = self.type_speculative_additive_safe_integer_subtract(type_, increment_type);
                }
                IrOpcodeValue::SpeculativeSmallIntegerAdd => {
                    type_ = self.type_speculative_small_integer_add(type_, increment_type);
                }
                IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                    type_ = self.type_speculative_small_integer_subtract(type_, increment_type);
                }
                _ => {
                    unreachable!();
                }
            }
            // clang-format on
        }
        type_ = Type::union_(initial_type, type_, self.typer.zone());
        type_.is(NodeProperties::get_type(node))
    }

    #[inline]
    pub unsafe fn type_effect_phi(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_loop_exit(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_loop_exit_value(&self, node: Ptr<Node>) -> Type { self.operand(node, 0) }

    #[inline]
    pub unsafe fn type_loop_exit_effect(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_ensure_writable_fast_elements(&self, node: Ptr<Node>) -> Type { self.operand(node, 1) }

    #[inline]
    pub unsafe fn type_maybe_grow_fast_elements(&self, node: Ptr<Node>) -> Type { self.operand(node, 1) }

    #[inline]
    pub unsafe fn type_transition_elements_kind(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_transition_elements_kind_or_check_map(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_checkpoint(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_begin_region(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_finish_region(&self, node: Ptr<Node>) -> Type { self.operand(node, 0) }

    #[inline]
    pub unsafe fn type_frame_state(&self, node: Ptr<Node>) -> Type {
        // TODO(rossberg): Ideally FrameState wouldn't have a value output.
        Type::internal()
    }

    #[inline]
    pub unsafe fn type_state_values(&self, node: Ptr<Node>) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_typed_state_values(&self, node: Ptr<Node>) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_object_id(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_arguments_elements_state(&self, node: Ptr<Node>) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_arguments_length_state(&self, node: Ptr<Node>) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_object_state(&self, node: Ptr<Node>) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_typed_object_state(&self, node: Ptr<Node>) -> Type { Type::internal() }

    #[inline]
    pub unsafe fn type_call(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_fast_api_call(&self, node: Ptr<Node>) -> Type {
        let op_params = fast_api_call_parameters_of(node.op());
        let c_signature = op_params.c_function().signature;
        let return_type = *c_signature.return_info();
        match return_type.get_type() {
            c_type_info_type::BOOL => return Type::boolean(),
            c_type_info_type::FLOAT32 | c_type_info_type::FLOAT64 => return Type::number(),
            c_type_info_type::INT32 => return Type::signed32(),
            c_type_info_type::INT64 => {
                if matches!(c_signature.get_int64_representation(), Int64Representation::BigInt) {
                    return Type::signed_bigint64();
                }
                rt::dcheck!(matches!(c_signature.get_int64_representation(), Int64Representation::Number));
                return Type::number();
            }
            c_type_info_type::SEQ_ONE_BYTE_STRING => return Type::string(),
            c_type_info_type::UINT32 => return Type::unsigned32(),
            c_type_info_type::UINT64 => {
                if matches!(c_signature.get_int64_representation(), Int64Representation::BigInt) {
                    return Type::unsigned_bigint64();
                }
                rt::dcheck!(matches!(c_signature.get_int64_representation(), Int64Representation::Number));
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
    pub unsafe fn type_get_continuation_preserved_embedder_data(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_set_continuation_preserved_embedder_data(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_wasm_call(&self, node: Ptr<Node>) -> Type {
        let op_params = js_wasm_call_parameters_of(node.op());
        let module = op_params.native_module().module();
        let func = module.functions.index(op_params.function_index() as usize);
        if func.sig.return_count() == 0 {
            return Type::any();
        }
        // DCHECK_EQ(1, func->sig->return_count());
        let return_type = func.sig.get_return(0);
        rt::dcheck!(!return_type.base.is_ref() || return_type.base.is_reference_to(generic_kind::EXTERN));
        JSWasmCallNode::type_for_wasm_return_kind(return_type.kind())
    }

    #[inline]
    pub unsafe fn type_projection(&self, node: Ptr<Node>) -> Type {
        let type_ = self.operand(node, 0);
        if type_.is(Type::none()) {
            return Type::none();
        }
        let index = projection_index_of(node.op()) as i32;
        if type_.is_tuple() && index < type_.as_tuple().arity() {
            return type_.as_tuple().element(index);
        }
        Type::any()
    }

    #[inline]
    pub unsafe fn type_map_guard(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_type_guard(&self, node: Ptr<Node>) -> Type {
        let type_ = self.operand(node, 0);
        self.typer.operation_typer().type_type_guard(node.op(), type_)
    }

    #[inline]
    pub unsafe fn type_dead(&self, node: Ptr<Node>) -> Type { Type::none() }

    #[inline]
    pub unsafe fn type_dead_value(&self, node: Ptr<Node>) -> Type { Type::none() }

    #[inline]
    pub unsafe fn type_unreachable(&self, node: Ptr<Node>) -> Type { Type::none() }

    #[inline]
    pub unsafe fn type_plug(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_major_gc_for_compiler_testing(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_static_assert(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_load_trusted_pointer(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_sl_verifier_hint(&self, node: Ptr<Node>) -> Type { unreachable!() }

    // JS comparison operators.

    pub unsafe fn js_equal_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if lhs.is(Type::nan()) || rhs.is(Type::nan()) {
            return t.singleton_false;
        }
        if lhs.is(Type::null_or_undefined()) && rhs.is(Type::null_or_undefined()) {
            return t.singleton_true;
        }
        if lhs.is(Type::number()) && rhs.is(Type::number()) && (lhs.max() < rhs.min() || lhs.min() > rhs.max()) {
            return t.singleton_false;
        }
        if lhs.is_singleton() && rhs.is(lhs) {
            // Types are equal and are inhabited only by a single semantic value,
            // which is not nan due to the earlier check.
            rt::dcheck!(lhs.is(rhs));
            return t.singleton_true;
        }
        Type::boolean()
    }

    pub unsafe fn js_strict_equal_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer().strict_equal(lhs, rhs)
    }

    /// The ECMAScript specification defines the four relational comparison operators
    /// (<, <=, >=, >) with the help of a single abstract one.  It behaves like <
    /// but returns undefined when the inputs cannot be compared.
    /// We implement the typing analogously.
    pub unsafe fn js_compare_typer(mut lhs: Type, mut rhs: Type, t: Ptr<Typer>) -> Flags<u32, u32, u32> {
        lhs = Self::to_primitive(lhs, t);
        rhs = Self::to_primitive(rhs, t);
        if lhs.maybe(Type::string()) && rhs.maybe(Type::string()) {
            return bitor_2(Flags::from_flag(Self::COMPARISON_TRUE), Flags::from_flag(Self::COMPARISON_FALSE));
        }
        lhs = Self::to_numeric(lhs, t);
        rhs = Self::to_numeric(rhs, t);
        if lhs.is(Type::number()) && rhs.is(Type::number()) {
            return Self::number_compare_typer(lhs, rhs, t);
        }
        bitor_2(
            bitor_2(Flags::from_flag(Self::COMPARISON_TRUE), Flags::from_flag(Self::COMPARISON_FALSE)),
            Flags::from_flag(Self::COMPARISON_UNDEFINED),
        )
    }

    pub unsafe fn number_compare_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Flags<u32, u32, u32> {
        rt::dcheck!(lhs.is(Type::number()));
        rt::dcheck!(rhs.is(Type::number()));
        if lhs.is_none() || rhs.is_none() {
            return Flags::<u32, u32, u32>::new();
        }
        // Shortcut for NaNs.
        if lhs.is(Type::nan()) || rhs.is(Type::nan()) {
            return Flags::from_flag(Self::COMPARISON_UNDEFINED);
        }
        let result: Flags<u32, u32, u32> = if lhs.is_heap_constant() && rhs.is(lhs) {
            // Types are equal and are inhabited only by a single semantic value.
            Flags::from_flag(Self::COMPARISON_FALSE)
        } else if lhs.min() >= rhs.max() {
            Flags::from_flag(Self::COMPARISON_FALSE)
        } else if lhs.max() < rhs.min() {
            Flags::from_flag(Self::COMPARISON_TRUE)
        } else {
            return bitor_2(
                bitor_2(Flags::from_flag(Self::COMPARISON_TRUE), Flags::from_flag(Self::COMPARISON_FALSE)),
                Flags::from_flag(Self::COMPARISON_UNDEFINED),
            );
        };
        // Add the undefined if we could see NaN.
        if lhs.maybe(Type::nan()) || rhs.maybe(Type::nan()) {
            result.bitor_assign(Self::COMPARISON_UNDEFINED);
        }
        result
    }

    pub unsafe fn js_less_than_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::falsify_undefined(Self::js_compare_typer(lhs, rhs, t), t)
    }

    pub unsafe fn js_greater_than_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::falsify_undefined(Self::js_compare_typer(rhs, lhs, t), t)
    }

    pub unsafe fn js_less_than_or_equal_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::falsify_undefined(Self::invert(Self::js_compare_typer(rhs, lhs, t), t), t)
    }

    pub unsafe fn js_greater_than_or_equal_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::falsify_undefined(Self::invert(Self::js_compare_typer(lhs, rhs, t), t), t)
    }

    // JS bitwise operators.

    pub unsafe fn js_bitwise_or_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_bitwise_or_plain))
    }

    pub unsafe fn js_bitwise_and_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_bitwise_and_plain))
    }

    pub unsafe fn js_bitwise_xor_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_bitwise_xor_plain))
    }

    pub unsafe fn js_shift_left_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_shift_left_plain))
    }

    pub unsafe fn js_shift_right_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_shift_right_plain))
    }

    pub unsafe fn js_shift_right_logical_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::number_shift_right_logical(Self::to_number(lhs, t), Self::to_number(rhs, t), t)
    }

    // JS arithmetic operators.

    pub unsafe fn js_add_typer(mut lhs: Type, mut rhs: Type, t: Ptr<Typer>) -> Type {
        lhs = Self::to_primitive(lhs, t);
        rhs = Self::to_primitive(rhs, t);
        if lhs.maybe(Type::string()) || rhs.maybe(Type::string()) {
            if lhs.is(Type::string()) || rhs.is(Type::string()) {
                return Type::string();
            } else {
                return Type::numeric_or_string();
            }
        }
        // The addition must be numeric.
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_add_plain))
    }

    pub unsafe fn js_subtract_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_subtract_plain))
    }

    pub unsafe fn js_multiply_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_multiply_plain))
    }

    pub unsafe fn js_divide_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_divide_plain))
    }

    pub unsafe fn js_modulus_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::binary_number_op_typer(lhs, rhs, t, Some(Self::number_modulus_plain))
    }

    pub unsafe fn js_exponentiate_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        // TODO(neis): Refine using binary_number_op_typer?
        Type::numeric()
    }

    #[inline]
    pub unsafe fn type_js_bitwise_not(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::bitwise_not_plain))
    }

    #[inline]
    pub unsafe fn type_js_decrement(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::decrement_plain))
    }

    #[inline]
    pub unsafe fn type_js_increment(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::increment_plain))
    }

    #[inline]
    pub unsafe fn type_js_negate(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::negate_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_length(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::to_length_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_name(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::to_name_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_number(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::to_number_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_number_convert_bigint(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::to_number_convert_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_bigint(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::to_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_bigint_convert_number(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::to_bigint_convert_number_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_numeric(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::to_numeric_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_object(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::to_object_plain))
    }

    #[inline]
    pub unsafe fn type_js_to_string(&self, input: Type) -> Type {
        self.type_unary_op_type(input, Some(Self::to_string_plain))
    }

    #[inline]
    pub unsafe fn type_type_of(&self, node: Ptr<Node>) -> Type { Type::internalized_string() }

    // JS conversion operators.

    #[inline]
    pub unsafe fn type_to_boolean(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::to_boolean_plain))
    }

    // JS object operators.

    #[inline]
    pub unsafe fn type_js_create(&self, node: Ptr<Node>) -> Type { Type::object() }

    #[inline]
    pub unsafe fn type_js_create_arguments(&self, node: Ptr<Node>) -> Type {
        match *create_arguments_type_of(node.op()) {
            CreateArgumentsType::RestParameter => Type::array(),
            CreateArgumentsType::MappedArguments | CreateArgumentsType::UnmappedArguments => Type::other_object(),
        }
    }

    #[inline]
    pub unsafe fn type_js_create_array(&self, node: Ptr<Node>) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_create_array_iterator(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_async_function_object(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_collection_iterator(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_bound_function(&self, node: Ptr<Node>) -> Type { Type::bound_function() }

    #[inline]
    pub unsafe fn type_js_create_generator_object(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_closure(&self, node: Ptr<Node>) -> Type {
        let shared = JSCreateClosureNode::new(node).shared_info();
        if is_class_constructor(shared.kind()) { Type::class_constructor() } else { Type::callable_function() }
    }

    #[inline]
    pub unsafe fn type_js_create_iter_result_object(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_string_iterator(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_key_value_array(&self, node: Ptr<Node>) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_create_object(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_string_wrapper(&self, node: Ptr<Node>) -> Type { Type::string_wrapper() }

    #[inline]
    pub unsafe fn type_js_create_promise(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_typed_array(&self, node: Ptr<Node>) -> Type { Type::typed_array() }

    #[inline]
    pub unsafe fn type_js_create_literal_array(&self, node: Ptr<Node>) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_create_empty_literal_array(&self, node: Ptr<Node>) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_create_array_from_iterable(&self, node: Ptr<Node>) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_create_literal_object(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_empty_literal_object(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_clone_object(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_create_literal_regexp(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_get_template_object(&self, node: Ptr<Node>) -> Type { Type::array() }

    #[inline]
    pub unsafe fn type_js_load_property(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_load_named(&self, node: Ptr<Node>) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_js_load_named_from_super(&self, node: Ptr<Node>) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_js_load_global(&self, node: Ptr<Node>) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_js_parse_int(&self, input: Type) -> Type { Type::number() }

    #[inline]
    pub unsafe fn type_js_regexp_test(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    /// Returns a somewhat larger range if we previously assigned
    /// a (smaller) range to this node. This is used  to speed up
    /// the fixpoint calculation in case there appears to be a loop
    /// in the graph. In the current implementation, we are
    /// increasing the limits to the closest power of two.
    pub unsafe fn weaken(&self, node: Ptr<Node>, current_type: Type, previous_type: Type) -> Type {
        const { assert!(rt::len(WEAKEN_MIN_LIMITS.p()) == rt::len(WEAKEN_MAX_LIMITS.p())) };
        // If the types have nothing to do with integers, return the types.
        let integer = self.typer.cache.integer;
        if !previous_type.maybe(integer) {
            return current_type;
        }
        rt::dcheck!(current_type.maybe(integer));
        let current_integer = Type::intersect(current_type, integer, self.zone());
        let previous_integer = Type::intersect(previous_type, integer, self.zone());
        // Once we start weakening a node, we should always weaken.
        if !self.is_weakened(node.id()) {
            // Only weaken if there is range involved; we should converge quickly
            // for all other types (the exception is a union of many constants,
            // but we currently do not increase the number of constants in unions).
            let previous = previous_integer.get_range();
            let current = current_integer.get_range();
            if current.is_invalid() || previous.is_invalid() {
                return current_type;
            }
            // Range is involved => we are weakening.
            self.set_weakened(node.id());
        }
        let current_min = current_integer.min();
        let mut new_min = current_min;
        // Find the closest lower entry in the list of allowed
        // minima (or negative infinity if there is no such entry).
        if current_min != previous_integer.min() {
            new_min = -f64::INFINITY;
            for min in rt::values_in(WEAKEN_MIN_LIMITS.p()) {
                if min <= current_min {
                    new_min = min;
                    break;
                }
            }
        }
        let current_max = current_integer.max();
        let mut new_max = current_max;
        // Find the closest greater entry in the list of allowed
        // maxima (or infinity if there is no such entry).
        if current_max != previous_integer.max() {
            new_max = f64::INFINITY;
            for max in rt::values_in(WEAKEN_MAX_LIMITS.p()) {
                if max >= current_max {
                    new_max = max;
                    break;
                }
            }
        }
        Type::union_(current_type, Type::range_f64(new_min, new_max, self.typer.zone()), self.typer.zone())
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
    pub unsafe fn type_js_set_prototype_properties(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_set_keyed_property(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_define_keyed_own_property(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_set_named_property(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_store_global(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_define_named_own_property(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_define_keyed_own_property_in_literal(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_store_in_array_literal(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_delete_property(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_js_has_property(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    // JS instanceof operator.

    pub unsafe fn js_has_in_prototype_chain_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { Type::boolean() }

    pub unsafe fn js_instance_of_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { Type::boolean() }

    pub unsafe fn js_ordinary_has_instance_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_js_get_super_constructor(&self, node: Ptr<Node>) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_js_find_non_default_constructor_or_construct(&self, node: Ptr<Node>) -> Type {
        Type::tuple(Type::boolean(), Type::receiver_or_null(), self.zone())
    }

    /// JS context operators.
    #[inline]
    pub unsafe fn type_js_has_context_extension(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_js_load_context_no_cell(&self, node: Ptr<Node>) -> Type {
        let access = context_access_of(node.op());
        match access.index() {
            1 /* PREVIOUS_INDEX */ | 0 /* SCOPE_INFO_INDEX */ => Type::other_internal(),
            _ => Type::any(),
        }
    }

    #[inline]
    pub unsafe fn type_js_load_context(&self, node: Ptr<Node>) -> Type {
        let access = context_access_of(node.op());
        match access.index() {
            1 /* PREVIOUS_INDEX */ | 0 /* SCOPE_INFO_INDEX */ => Type::other_internal(),
            _ => Type::any(),
        }
    }

    #[inline]
    pub unsafe fn type_js_store_context_no_cell(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_store_context(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_create_function_context(&self, node: Ptr<Node>) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_js_create_catch_context(&self, node: Ptr<Node>) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_js_create_with_context(&self, node: Ptr<Node>) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_js_create_block_context(&self, node: Ptr<Node>) -> Type { Type::other_internal() }

    // JS other operators.

    #[inline]
    pub unsafe fn type_js_construct_forward_varargs(&self, node: Ptr<Node>) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_construct_forward_all_args(&self, node: Ptr<Node>) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_construct(&self, node: Ptr<Node>) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_construct_with_array_like(&self, node: Ptr<Node>) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_construct_with_spread(&self, node: Ptr<Node>) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_object_is_array(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_date_now(&self, node: Ptr<Node>) -> Type { Type::number() }

    #[inline]
    pub unsafe fn type_double_array_min(&self, node: Ptr<Node>) -> Type { Type::number() }

    #[inline]
    pub unsafe fn type_double_array_max(&self, node: Ptr<Node>) -> Type { Type::number() }

    #[inline]
    pub unsafe fn type_unsigned32_divide(&self, node: Ptr<Node>) -> Type {
        let lhs = self.operand(node, 0);
        Type::range_f64(0.0, lhs.max(), self.zone())
    }

    pub unsafe fn js_call_typer(fun: Type, t: Ptr<Typer>) -> Type {
        if !fun.is_heap_constant() || !fun.as_heap_constant().ref_().is_js_function() {
            return Type::non_internal();
        }
        let function = fun.as_heap_constant().ref_().as_js_function();
        if !function.shared(t.broker()).has_builtin_id() {
            return Type::non_internal();
        }
        match function.shared(t.broker()).builtin_id() {
            builtin::MathRandom => Type::plain_number(),
            builtin::MathFloor | builtin::MathCeil | builtin::MathRound | builtin::MathTrunc => {
                t.cache.integer_or_minus_zero_or_nan
            }
            // Unary math functions.
            builtin::MathAbs | builtin::MathExp => Type::union_(Type::plain_number(), Type::nan(), t.zone()),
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
            builtin::MathSign => t.cache.minus_one_to_one_or_minus_zero_or_nan,
            // Binary math functions.
            builtin::MathAtan2 | builtin::MathPow | builtin::MathMax | builtin::MathMin | builtin::MathHypot => {
                Type::number()
            }
            builtin::MathImul => Type::signed32(),
            builtin::MathClz32 => t.cache.zero_to_thirty_two,
            // Date functions.
            builtin::DateNow => t.cache.time_value_type,
            builtin::DatePrototypeGetDate => t.cache.js_date_day_type,
            builtin::DatePrototypeGetDay => t.cache.js_date_weekday_type,
            builtin::DatePrototypeGetFullYear => t.cache.js_date_year_type,
            builtin::DatePrototypeGetHours => t.cache.js_date_hour_type,
            builtin::DatePrototypeGetMilliseconds => {
                Type::union_(Type::range_f64(0.0, 999.0, t.zone()), Type::nan(), t.zone())
            }
            builtin::DatePrototypeGetMinutes => t.cache.js_date_minute_type,
            builtin::DatePrototypeGetMonth => t.cache.js_date_month_type,
            builtin::DatePrototypeGetSeconds => t.cache.js_date_second_type,
            builtin::DatePrototypeGetTime => t.cache.js_date_value_type,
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
            builtin::NumberParseInt => t.cache.integer_or_minus_zero_or_nan,
            builtin::NumberToString => Type::string(),
            // String functions.
            builtin::StringConstructor => Type::string(),
            builtin::StringPrototypeCharCodeAt => {
                Type::union_(Type::range_f64(0.0, MAX_UINT16 as f64, t.zone()), Type::nan(), t.zone())
            }
            builtin::StringCharAt => Type::string(),
            builtin::StringPrototypeCodePointAt => {
                Type::union_(Type::range_f64(0.0, String::MAX_CODE_POINT as f64, t.zone()), Type::undefined(), t.zone())
            }
            builtin::StringPrototypeConcat | builtin::StringFromCharCode | builtin::StringFromCodePoint => {
                Type::string()
            }
            builtin::StringPrototypeIndexOf | builtin::StringPrototypeLastIndexOf => {
                Type::range_f64(-1.0, String::MAX_LENGTH as f64, t.zone())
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
                Type::union_(Type::internalized_string(), Type::undefined(), t.zone())
            }
            // Array functions.
            builtin::ArrayIsArray => Type::boolean(),
            builtin::ArrayConcat => Type::receiver(),
            builtin::ArrayEvery => Type::boolean(),
            builtin::ArrayPrototypeFill | builtin::ArrayFilter => Type::receiver(),
            builtin::ArrayPrototypeFindIndex => Type::range_f64(-1.0, MAX_SAFE_INTEGER, t.zone()),
            builtin::ArrayForEach => Type::undefined(),
            builtin::ArrayIncludes => Type::boolean(),
            builtin::ArrayIndexOf => Type::range_f64(-1.0, MAX_SAFE_INTEGER, t.zone()),
            builtin::ArrayPrototypeJoin => Type::string(),
            builtin::ArrayPrototypeLastIndexOf => Type::range_f64(-1.0, MAX_SAFE_INTEGER, t.zone()),
            builtin::ArrayMap => Type::receiver(),
            builtin::ArrayPush => t.cache.positive_safe_integer,
            builtin::ArrayPrototypeReverse | builtin::ArrayPrototypeSlice => Type::receiver(),
            builtin::ArraySome => Type::boolean(),
            builtin::ArrayPrototypeSplice => Type::receiver(),
            builtin::ArrayUnshift => t.cache.positive_safe_integer,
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
            builtin::RegExpPrototypeExec => Type::union_(Type::array(), Type::null(), t.zone()),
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

    pub unsafe fn js_call_typer_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::js_call_typer(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn type_js_call_forward_varargs(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::js_call_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_call(&self, node: Ptr<Node>) -> Type {
        // TODO(bmeurer): We could infer better types if we wouldn't ignore the
        // argument types for the js_call_typer above.
        self.type_unary_op(node, Some(Self::js_call_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_call_with_array_like(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::js_call_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_call_with_spread(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::js_call_typer_plain))
    }

    #[inline]
    pub unsafe fn type_js_call_runtime(&self, node: Ptr<Node>) -> Type {
        match call_runtime_parameters_of(node.op()).id() {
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
    pub unsafe fn type_js_detach_context_cell(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_for_in_enumerate(&self, node: Ptr<Node>) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_js_for_in_next(&self, node: Ptr<Node>) -> Type {
        Type::union_(Type::string(), Type::undefined(), self.zone())
    }

    #[inline]
    pub unsafe fn type_js_for_in_prepare(&self, node: Ptr<Node>) -> Type {
        const { assert!(<BitField<i32, 0, 10>>::MAX <= FixedArray::MAX_LENGTH) };
        let cache_type = Type::union_(Type::signed_small(), Type::other_internal(), self.zone());
        let cache_array = Type::other_internal();
        let cache_length = self.typer.cache.fixed_array_length_type;
        Type::tuple_type(cache_type, cache_array, cache_length, self.zone())
    }

    #[inline]
    pub unsafe fn type_js_for_of_next(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_load_message(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_store_message(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_load_module(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_store_module(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_get_import_meta(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_generator_store(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_js_generator_restore_continuation(&self, node: Ptr<Node>) -> Type { Type::signed_small() }

    #[inline]
    pub unsafe fn type_js_generator_restore_context_no_cell(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_generator_restore_register(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_generator_restore_input_or_debug_pos(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_stack_check(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_debugger(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_js_async_function_await(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_async_function_enter(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_async_function_reject(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_async_function_resolve(&self, node: Ptr<Node>) -> Type { Type::other_object() }

    #[inline]
    pub unsafe fn type_js_fulfill_promise(&self, node: Ptr<Node>) -> Type { Type::undefined() }

    #[inline]
    pub unsafe fn type_js_perform_promise_then(&self, node: Ptr<Node>) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_promise_resolve(&self, node: Ptr<Node>) -> Type { Type::receiver() }

    #[inline]
    pub unsafe fn type_js_reject_promise(&self, node: Ptr<Node>) -> Type { Type::undefined() }

    #[inline]
    pub unsafe fn type_js_resolve_promise(&self, node: Ptr<Node>) -> Type { Type::undefined() }

    // Simplified operators.

    #[inline]
    pub unsafe fn type_boolean_not(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    pub unsafe fn number_equal_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::js_equal_typer(Self::to_number(lhs, t), Self::to_number(rhs, t), t)
    }

    pub unsafe fn number_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn number_less_than_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::falsify_undefined(Self::number_compare_typer(Self::to_number(lhs, t), Self::to_number(rhs, t), t), t)
    }

    pub unsafe fn number_less_than_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_less_than_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn number_less_than_or_equal_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        Self::falsify_undefined(
            Self::invert(Self::js_compare_typer(Self::to_number(rhs, t), Self::to_number(lhs, t), t), t),
            t,
        )
    }

    pub unsafe fn number_less_than_or_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::number_less_than_or_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn bigint_compare_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        Type::boolean()
    }

    pub unsafe fn bigint_compare_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::bigint_compare_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn type_number_equal(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::number_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_number_less_than(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::number_less_than_typer_plain))
    }

    #[inline]
    pub unsafe fn type_number_less_than_or_equal(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::number_less_than_or_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_equal(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::number_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_less_than(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::number_less_than_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_number_less_than_or_equal(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::number_less_than_or_equal_typer_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_equal(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_less_than(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_bigint_less_than_or_equal(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_equal(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_less_than(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_speculative_bigint_less_than_or_equal(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::bigint_compare_typer_plain))
    }

    #[inline]
    pub unsafe fn type_string_concat(&self, node: Ptr<Node>) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_string_to_number(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::to_number_plain))
    }

    #[inline]
    pub unsafe fn type_plain_primitive_to_number(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::to_number_plain))
    }

    #[inline]
    pub unsafe fn type_plain_primitive_to_word32(&self, node: Ptr<Node>) -> Type { Type::integral32() }

    #[inline]
    pub unsafe fn type_plain_primitive_to_float64(&self, node: Ptr<Node>) -> Type { Type::number() }

    pub unsafe fn reference_equal_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        if lhs.is_heap_constant() && rhs.is(lhs) {
            return t.singleton_true;
        }
        Type::boolean()
    }

    pub unsafe fn reference_equal_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::reference_equal_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn type_reference_equal(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::reference_equal_typer_plain))
    }

    pub unsafe fn same_value_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer().same_value(lhs, rhs)
    }

    pub unsafe fn same_value_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::same_value_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn same_value_numbers_only_typer(lhs: Type, rhs: Type, t: Ptr<Typer>) -> Type {
        t.operation_typer().same_value_numbers_only(lhs, rhs)
    }

    pub unsafe fn same_value_numbers_only_typer_plain(p0: usize, p1: usize, p2: *mut Typer) -> Type {
        Self::same_value_numbers_only_typer(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn type_same_value(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::same_value_typer_plain))
    }

    #[inline]
    pub unsafe fn type_same_value_numbers_only(&self, node: Ptr<Node>) -> Type {
        self.type_binary_op(node, Some(Self::same_value_numbers_only_typer_plain))
    }

    #[inline]
    pub unsafe fn type_number_same_value(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_string_equal(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_string_less_than(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_string_less_than_or_equal(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_string_or_oddball_strict_equal(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    pub unsafe fn string_from_single_char_code_typer_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::string_from_single_char_code_typer(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn string_from_single_char_code_typer(type_: Type, t: Ptr<Typer>) -> Type { Type::string() }

    pub unsafe fn string_from_single_code_point_typer_plain(p0: usize, p1: *mut Typer) -> Type {
        Self::string_from_single_code_point_typer(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn string_from_single_code_point_typer(type_: Type, t: Ptr<Typer>) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_string_to_lower_case_intl(&self, node: Ptr<Node>) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_string_to_upper_case_intl(&self, node: Ptr<Node>) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_string_locale_compare_intl(&self, node: Ptr<Node>) -> Type {
        // ECMA-402 only requires negative/zero/positive; the tighter type
        // relies on V8's implementation always returning ICU's UCollationResult
        // enum {-1, 0, 1}. See DCHECKs in builtins-intl.cc.
        self.typer.cache.minus_one_or_zero_or_one
    }

    #[inline]
    pub unsafe fn type_string_char_code_at(&self, node: Ptr<Node>) -> Type { self.typer.cache.uint16 }

    #[inline]
    pub unsafe fn type_string_code_point_at(&self, node: Ptr<Node>) -> Type {
        Type::range_f64(0.0, String::MAX_CODE_POINT as f64, self.zone())
    }

    #[inline]
    pub unsafe fn type_string_from_single_char_code(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::string_from_single_char_code_typer_plain))
    }

    #[inline]
    pub unsafe fn type_string_from_single_code_point(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::string_from_single_code_point_typer_plain))
    }

    #[inline]
    pub unsafe fn type_string_from_code_point_at(&self, node: Ptr<Node>) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_string_index_of(&self, node: Ptr<Node>) -> Type {
        Type::range_f64(-1.0, String::MAX_LENGTH as f64, self.zone())
    }

    #[inline]
    pub unsafe fn type_string_length(&self, node: Ptr<Node>) -> Type { self.typer.cache.string_length_type }

    #[inline]
    pub unsafe fn type_string_wrapper_length(&self, node: Ptr<Node>) -> Type { self.typer.cache.string_length_type }

    #[inline]
    pub unsafe fn type_string_substring(&self, node: Ptr<Node>) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_check_bounds(&self, node: Ptr<Node>) -> Type {
        self.typer.operation_typer.check_bounds(self.operand(node, 0), self.operand(node, 1))
    }

    #[inline]
    pub unsafe fn type_check_heap_object(&self, node: Ptr<Node>) -> Type {
        let type_ = self.operand(node, 0);
        type_
    }

    #[inline]
    pub unsafe fn type_check_if(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_check_internalized_string(&self, node: Ptr<Node>) -> Type {
        let arg = self.operand(node, 0);
        Type::intersect(arg, Type::internalized_string(), self.zone())
    }

    #[inline]
    pub unsafe fn type_check_maps(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_check_homomorphic(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_compare_maps(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_check_number(&self, node: Ptr<Node>) -> Type {
        self.typer.operation_typer.check_number(self.operand(node, 0))
    }

    #[inline]
    pub unsafe fn type_check_number_or_undefined(&self, node: Ptr<Node>) -> Type {
        self.typer.operation_typer.check_number_or_undefined(self.operand(node, 0))
    }

    #[inline]
    pub unsafe fn type_check_number_fits_int32(&self, node: Ptr<Node>) -> Type {
        self.typer.operation_typer.check_number_fits_int32(self.operand(node, 0))
    }

    #[inline]
    pub unsafe fn type_check_receiver(&self, node: Ptr<Node>) -> Type {
        let arg = self.operand(node, 0);
        Type::intersect(arg, Type::receiver(), self.zone())
    }

    #[inline]
    pub unsafe fn type_check_receiver_or_null_or_undefined(&self, node: Ptr<Node>) -> Type {
        let arg = self.operand(node, 0);
        Type::intersect(arg, Type::receiver_or_null_or_undefined(), self.zone())
    }

    #[inline]
    pub unsafe fn type_check_smi(&self, node: Ptr<Node>) -> Type {
        let arg = self.operand(node, 0);
        Type::intersect(arg, Type::signed_small(), self.zone())
    }

    #[inline]
    pub unsafe fn type_check_string(&self, node: Ptr<Node>) -> Type {
        let arg = self.operand(node, 0);
        Type::intersect(arg, Type::string(), self.zone())
    }

    #[inline]
    pub unsafe fn type_check_string_or_string_wrapper(&self, node: Ptr<Node>) -> Type {
        let arg = self.operand(node, 0);
        Type::intersect(arg, Type::string_or_string_wrapper(), self.zone())
    }

    #[inline]
    pub unsafe fn type_check_string_or_oddball(&self, node: Ptr<Node>) -> Type {
        let arg = self.operand(node, 0);
        Type::intersect(arg, Type::string_or_oddball(), self.zone())
    }

    #[inline]
    pub unsafe fn type_check_symbol(&self, node: Ptr<Node>) -> Type {
        let arg = self.operand(node, 0);
        Type::intersect(arg, Type::symbol(), self.zone())
    }

    #[inline]
    pub unsafe fn type_check_float64_hole(&self, node: Ptr<Node>) -> Type {
        self.typer.operation_typer.check_float64_hole(self.operand(node, 0))
    }

    #[inline]
    pub unsafe fn type_change_float64_hole_to_tagged(&self, node: Ptr<Node>) -> Type {
        self.typer.operation_typer.check_float64_hole(self.operand(node, 0))
    }

    #[inline]
    pub unsafe fn type_change_float64_or_undefined_or_hole_to_tagged(&self, node: Ptr<Node>) -> Type {
        let arg = self.operand(node, 0);
        Type::intersect(arg, Type::number_or_undefined_or_hole(), self.zone())
    }

    #[inline]
    pub unsafe fn type_check_not_tagged_hole(&self, node: Ptr<Node>) -> Type {
        let mut type_ = self.operand(node, 0);
        type_ = Type::intersect(type_, Type::non_internal(), self.zone());
        type_
    }

    #[inline]
    pub unsafe fn type_check_closure(&self, node: Ptr<Node>) -> Type {
        let cell = make_ref_handle::<_, FeedbackCellRef>(self.typer.broker(), feedback_cell_of(node.op()));
        let shared = cell.shared_function_info(self.broker());
        if !shared.has_value() {
            return Type::function();
        }
        if is_class_constructor(Ptr::to(&mut shared.arrow()).arrow().kind()) {
            Type::class_constructor()
        } else {
            Type::callable_function()
        }
    }

    #[inline]
    pub unsafe fn type_convert_receiver(&self, node: Ptr<Node>) -> Type {
        let arg = self.operand(node, 0);
        self.typer.operation_typer.convert_receiver(arg)
    }

    #[inline]
    pub unsafe fn type_convert_tagged_hole_to_undefined(&self, node: Ptr<Node>) -> Type {
        let type_ = self.operand(node, 0);
        self.typer.operation_typer().convert_tagged_hole_to_undefined(type_)
    }

    #[inline]
    pub unsafe fn type_check_equals_internalized_string(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_check_equals_symbol(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_allocate(&self, node: Ptr<Node>) -> Type { allocate_type_of(node.op()) }

    #[inline]
    pub unsafe fn type_allocate_raw(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_load_field_by_index(&self, node: Ptr<Node>) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_load_dictionary_field(&self, node: Ptr<Node>) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_load_field(&self, node: Ptr<Node>) -> Type { field_access_of(node.op()).type_ }

    #[inline]
    pub unsafe fn type_load_message(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_load_element(&self, node: Ptr<Node>) -> Type { element_access_of(node.op()).type_ }

    #[inline]
    pub unsafe fn type_load_stack_argument(&self, node: Ptr<Node>) -> Type { Type::non_internal() }

    #[inline]
    pub unsafe fn type_load_from_object(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_load_immutable_from_object(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_load_typed_element(&self, node: Ptr<Node>) -> Type {
        match external_array_type_of(node.op()) {
            EXTERNAL_UINT8_ARRAY => return self.typer.cache.uint8,
            EXTERNAL_INT8_ARRAY => return self.typer.cache.int8,
            EXTERNAL_UINT16_ARRAY => return self.typer.cache.uint16,
            EXTERNAL_INT16_ARRAY => return self.typer.cache.int16,
            EXTERNAL_UINT32_ARRAY => return self.typer.cache.uint32,
            EXTERNAL_INT32_ARRAY => return self.typer.cache.int32,
            EXTERNAL_BIG_UINT64_ARRAY => return self.typer.cache.big_uint64,
            EXTERNAL_BIGINT64_ARRAY => return self.typer.cache.bigint64,
            EXTERNAL_UINT8_CLAMPED_ARRAY => return self.typer.cache.uint8_clamped,
            EXTERNAL_FLOAT32_ARRAY => return self.typer.cache.float32,
            EXTERNAL_FLOAT64_ARRAY => return self.typer.cache.float64,
            EXTERNAL_FLOAT16_ARRAY => return self.typer.cache.float16,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn type_load_data_view_element(&self, node: Ptr<Node>) -> Type {
        match external_array_type_of(node.op()) {
            EXTERNAL_UINT8_ARRAY => return self.typer.cache.uint8,
            EXTERNAL_INT8_ARRAY => return self.typer.cache.int8,
            EXTERNAL_UINT16_ARRAY => return self.typer.cache.uint16,
            EXTERNAL_INT16_ARRAY => return self.typer.cache.int16,
            EXTERNAL_UINT32_ARRAY => return self.typer.cache.uint32,
            EXTERNAL_INT32_ARRAY => return self.typer.cache.int32,
            EXTERNAL_BIG_UINT64_ARRAY => return self.typer.cache.big_uint64,
            EXTERNAL_BIGINT64_ARRAY => return self.typer.cache.bigint64,
            EXTERNAL_UINT8_CLAMPED_ARRAY => return self.typer.cache.uint8_clamped,
            EXTERNAL_FLOAT32_ARRAY => return self.typer.cache.float32,
            EXTERNAL_FLOAT64_ARRAY => return self.typer.cache.float64,
            EXTERNAL_FLOAT16_ARRAY => return self.typer.cache.float16,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn type_store_field(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_store_message(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_store_element(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_store_to_object(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_initialize_immutable_in_object(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_transition_and_store_element(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_transition_and_store_number_element(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_transition_and_store_non_number_element(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_store_signed_small_element(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_store_typed_element(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_store_data_view_element(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_object_is_array_buffer_view(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_array_buffer_view_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_bigint(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_bigint_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_callable(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_callable_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_constructor(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_constructor_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_detectable_callable(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_detectable_callable_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_minus_zero(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_minus_zero_plain))
    }

    #[inline]
    pub unsafe fn type_number_is_minus_zero(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::number_is_minus_zero_plain))
    }

    #[inline]
    pub unsafe fn type_number_is_float64_hole(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_number_is_finite(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_object_is_finite_number(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_number_is_integer(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_object_is_safe_integer(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_number_is_safe_integer(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_object_is_integer(&self, node: Ptr<Node>) -> Type { Type::boolean() }

    #[inline]
    pub unsafe fn type_object_is_nan(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_nan_plain))
    }

    #[inline]
    pub unsafe fn type_number_is_nan(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::number_is_nan_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_non_callable(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_non_callable_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_number(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_number_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_receiver(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_receiver_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_smi(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_smi_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_string(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_string_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_symbol(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_symbol_plain))
    }

    #[inline]
    pub unsafe fn type_object_is_undetectable(&self, node: Ptr<Node>) -> Type {
        self.type_unary_op(node, Some(Self::object_is_undetectable_plain))
    }

    #[inline]
    pub unsafe fn type_arguments_length(&self, node: Ptr<Node>) -> Type { TypeCache::get().arguments_length_type }

    #[inline]
    pub unsafe fn type_rest_length(&self, node: Ptr<Node>) -> Type { TypeCache::get().arguments_length_type }

    #[inline]
    pub unsafe fn type_typed_array_length(&self, node: Ptr<Node>) -> Type {
        self.typer.cache.js_typed_array_length_type
    }

    #[inline]
    pub unsafe fn type_new_double_elements(&self, node: Ptr<Node>) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_new_smi_or_object_elements(&self, node: Ptr<Node>) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_new_arguments_elements(&self, node: Ptr<Node>) -> Type { Type::other_internal() }

    #[inline]
    pub unsafe fn type_new_cons_string(&self, node: Ptr<Node>) -> Type { Type::string() }

    #[inline]
    pub unsafe fn type_find_ordered_hash_map_entry(&self, node: Ptr<Node>) -> Type {
        Type::range_f64(-1.0, FixedArray::MAX_LENGTH as f64, self.zone())
    }

    #[inline]
    pub unsafe fn type_find_ordered_hash_map_entry_for_int32_key(&self, node: Ptr<Node>) -> Type {
        Type::range_f64(-1.0, FixedArray::MAX_LENGTH as f64, self.zone())
    }

    #[inline]
    pub unsafe fn type_find_ordered_hash_set_entry(&self, node: Ptr<Node>) -> Type {
        Type::range_f64(-1.0, FixedArray::MAX_LENGTH as f64, self.zone())
    }

    #[inline]
    pub unsafe fn type_weak_collection_get(&self, node: Ptr<Node>) -> Type { Type::any() }

    #[inline]
    pub unsafe fn type_runtime_abort(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_assert_type(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_verify_type(&self, node: Ptr<Node>) -> Type { unreachable!() }

    #[inline]
    pub unsafe fn type_check_turboshaft_type_of(&self, node: Ptr<Node>) -> Type { self.type_or_none(node.input_at(0)) }

    // Heap constants.

    pub unsafe fn type_constant(&self, value: Handle<Object>) -> Type {
        Type::constant_js_heap_broker(self.typer.broker(), value, self.zone())
    }

    #[inline]
    pub unsafe fn type_js_get_iterator(&self, node: Ptr<Node>) -> Type { Type::any() }
}
