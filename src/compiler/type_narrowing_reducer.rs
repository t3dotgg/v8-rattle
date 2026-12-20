// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/type-narrowing-reducer.cc, src/compiler/type-narrowing-reducer.h

use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeNarrowingReducer {
    pub base: AdvancedReducer,
    pub jsgraph: *mut JSGraph,
    pub op_typer: OperationTyper,
}

impl TypeNarrowingReducer {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"TypeNarrowingReducer".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeNarrowingReducerVtable {
    pub destroy: unsafe fn(*mut TypeNarrowingReducer),
    pub delete: unsafe fn(*mut TypeNarrowingReducer),
    pub reducer_name: unsafe fn(*const TypeNarrowingReducer) -> *const i8,
    pub finalize: unsafe fn(*mut TypeNarrowingReducer),
    pub reduce: unsafe fn(*mut TypeNarrowingReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for TypeNarrowingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeNarrowingReducer) { TypeNarrowingReducer::destroy(this) }
}

pub static TYPE_NARROWING_REDUCER_VTABLE: rt::Const<(rt::VTable<TypeNarrowingReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypeNarrowingReducerVtable {
            destroy: TypeNarrowingReducer::destroy,
            delete: |p0| unsafe {
                TypeNarrowingReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: TypeNarrowingReducer::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: TypeNarrowingReducer::reduce,
        },
    },));

impl TypeNarrowingReducer {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const TYPE_NARROWING_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph = jsgraph;
        OperationTyper::construct(&raw mut (*this).op_typer, broker, Self::zone(this));
    }

    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        let mut new_type = Type::any();
        match Node::opcode(node) {
            IrOpcodeValue::NumberLessThan => {
                // TODO(turbofan) Reuse the logic from typer.cc (by integrating relational
                // comparisons with the operation typer).
                let left_type = NodeProperties::get_type(Node::input_at(node, 0));
                let right_type = NodeProperties::get_type(Node::input_at(node, 1));
                if Type::is(&raw const left_type, Type::plain_number())
                    && Type::is(&raw const right_type, Type::plain_number())
                {
                    if Type::max(&raw const left_type) < Type::min(&raw const right_type) {
                        new_type = OperationTyper::singleton_true(&raw const (*this).op_typer);
                    } else if Type::min(&raw const left_type) >= Type::max(&raw const right_type) {
                        new_type = OperationTyper::singleton_false(&raw const (*this).op_typer);
                    }
                }
            }
            IrOpcodeValue::TypeGuard => {
                new_type = OperationTyper::type_type_guard(
                    &raw mut (*this).op_typer,
                    Node::op(node),
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberAdd => {
                new_type = OperationTyper::number_add(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberSubtract => {
                new_type = OperationTyper::number_subtract(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberMultiply => {
                new_type = OperationTyper::number_multiply(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberDivide => {
                new_type = OperationTyper::number_divide(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberModulus => {
                new_type = OperationTyper::number_modulus(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberBitwiseOr => {
                new_type = OperationTyper::number_bitwise_or(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberBitwiseXor => {
                new_type = OperationTyper::number_bitwise_xor(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberBitwiseAnd => {
                new_type = OperationTyper::number_bitwise_and(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberShiftLeft => {
                new_type = OperationTyper::number_shift_left(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberShiftRight => {
                new_type = OperationTyper::number_shift_right(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                new_type = OperationTyper::number_shift_right_logical(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberAtan2 => {
                new_type = OperationTyper::number_atan2(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberImul => {
                new_type = OperationTyper::number_imul(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberMax => {
                new_type = OperationTyper::number_max(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberMin => {
                new_type = OperationTyper::number_min(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberPow => {
                new_type = OperationTyper::number_pow(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::SameValue => {
                new_type = OperationTyper::same_value(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                    NodeProperties::get_type(Node::input_at(node, 1)),
                );
            }
            IrOpcodeValue::NumberAbs => {
                new_type = OperationTyper::number_abs(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberAcos => {
                new_type = OperationTyper::number_acos(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberAcosh => {
                new_type = OperationTyper::number_acosh(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberAsin => {
                new_type = OperationTyper::number_asin(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberAsinh => {
                new_type = OperationTyper::number_asinh(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberAtan => {
                new_type = OperationTyper::number_atan(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberAtanh => {
                new_type = OperationTyper::number_atanh(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberCbrt => {
                new_type = OperationTyper::number_cbrt(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberCeil => {
                new_type = OperationTyper::number_ceil(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberClz32 => {
                new_type = OperationTyper::number_clz32(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberCos => {
                new_type = OperationTyper::number_cos(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberCosh => {
                new_type = OperationTyper::number_cosh(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberExp => {
                new_type = OperationTyper::number_exp(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberExpm1 => {
                new_type = OperationTyper::number_expm1(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberFloor => {
                new_type = OperationTyper::number_floor(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberFround => {
                new_type = OperationTyper::number_fround(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberLog => {
                new_type = OperationTyper::number_log(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberLog1p => {
                new_type = OperationTyper::number_log1p(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberLog2 => {
                new_type = OperationTyper::number_log2(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberLog10 => {
                new_type = OperationTyper::number_log10(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberRound => {
                new_type = OperationTyper::number_round(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberSign => {
                new_type = OperationTyper::number_sign(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberSin => {
                new_type = OperationTyper::number_sin(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberSinh => {
                new_type = OperationTyper::number_sinh(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberSqrt => {
                new_type = OperationTyper::number_sqrt(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberTan => {
                new_type = OperationTyper::number_tan(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberTanh => {
                new_type = OperationTyper::number_tanh(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberTrunc => {
                new_type = OperationTyper::number_trunc(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberToBoolean => {
                new_type = OperationTyper::number_to_boolean(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberToInt32 => {
                new_type = OperationTyper::number_to_int32(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberToString => {
                new_type = OperationTyper::number_to_string(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberToUint32 => {
                new_type = OperationTyper::number_to_uint32(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberToUint8Clamped => {
                new_type = OperationTyper::number_to_uint8_clamped(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                new_type = OperationTyper::integral32_or_minus_zero_to_bigint(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::NumberSilenceNaN => {
                new_type = OperationTyper::number_silence_nan(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::ToBoolean => {
                new_type = OperationTyper::to_boolean(
                    &raw mut (*this).op_typer,
                    NodeProperties::get_type(Node::input_at(node, 0)),
                );
            }
            _ => return Reducer::no_change(),
        }
        let original_type = NodeProperties::get_type(node);
        let restricted = Type::intersect(new_type, original_type, Self::zone(this));
        if !Type::is(&raw const original_type, restricted) {
            NodeProperties::set_type(node, restricted);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }
}
