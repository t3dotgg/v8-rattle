// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/type-narrowing-reducer.cc, src/compiler/type-narrowing-reducer.h

use std::ptr;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeNarrowingReducer {
    pub base: AdvancedReducer,
    pub jsgraph: Ptr<JSGraph>,
    pub op_typer: OperationTyper,
}

rt::derives!(TypeNarrowingReducer, base: AdvancedReducer);

impl TypeNarrowingReducer {
    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"TypeNarrowingReducer".p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }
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
    unsafe fn destroy(this: *mut TypeNarrowingReducer) { TypeNarrowingReducer::destroy(&*this) }
}

pub static TYPE_NARROWING_REDUCER_VTABLE: rt::Const<(rt::VTable<TypeNarrowingReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypeNarrowingReducerVtable {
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

impl TypeNarrowingReducer {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(TYPE_NARROWING_REDUCER_VTABLE));
        self.m().jsgraph = jsgraph;
        self.op_typer.construct(broker, self.zone());
    }

    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        let mut new_type = Type::any();
        match node.opcode() {
            IrOpcodeValue::NumberLessThan => {
                // TODO(turbofan) Reuse the logic from typer.cc (by integrating relational
                // comparisons with the operation typer).
                let left_type = NodeProperties::get_type(node.input_at(0));
                let right_type = NodeProperties::get_type(node.input_at(1));
                if left_type.is(Type::plain_number()) && right_type.is(Type::plain_number()) {
                    if left_type.max() < right_type.min() {
                        new_type = self.op_typer.singleton_true();
                    } else if left_type.min() >= right_type.max() {
                        new_type = self.op_typer.singleton_false();
                    }
                }
            }
            IrOpcodeValue::TypeGuard => {
                new_type = self.op_typer.type_type_guard(node.op(), NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberAdd => {
                new_type = self
                    .op_typer
                    .number_add(NodeProperties::get_type(node.input_at(0)), NodeProperties::get_type(node.input_at(1)));
            }
            IrOpcodeValue::NumberSubtract => {
                new_type = self.op_typer.number_subtract(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberMultiply => {
                new_type = self.op_typer.number_multiply(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberDivide => {
                new_type = self.op_typer.number_divide(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberModulus => {
                new_type = self.op_typer.number_modulus(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberBitwiseOr => {
                new_type = self.op_typer.number_bitwise_or(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberBitwiseXor => {
                new_type = self.op_typer.number_bitwise_xor(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberBitwiseAnd => {
                new_type = self.op_typer.number_bitwise_and(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberShiftLeft => {
                new_type = self.op_typer.number_shift_left(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberShiftRight => {
                new_type = self.op_typer.number_shift_right(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                new_type = self.op_typer.number_shift_right_logical(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberAtan2 => {
                new_type = self.op_typer.number_atan2(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberImul => {
                new_type = self.op_typer.number_imul(
                    NodeProperties::get_type(node.input_at(0)),
                    NodeProperties::get_type(node.input_at(1)),
                );
            }
            IrOpcodeValue::NumberMax => {
                new_type = self
                    .op_typer
                    .number_max(NodeProperties::get_type(node.input_at(0)), NodeProperties::get_type(node.input_at(1)));
            }
            IrOpcodeValue::NumberMin => {
                new_type = self
                    .op_typer
                    .number_min(NodeProperties::get_type(node.input_at(0)), NodeProperties::get_type(node.input_at(1)));
            }
            IrOpcodeValue::NumberPow => {
                new_type = self
                    .op_typer
                    .number_pow(NodeProperties::get_type(node.input_at(0)), NodeProperties::get_type(node.input_at(1)));
            }
            IrOpcodeValue::SameValue => {
                new_type = self
                    .op_typer
                    .same_value(NodeProperties::get_type(node.input_at(0)), NodeProperties::get_type(node.input_at(1)));
            }
            IrOpcodeValue::NumberAbs => {
                new_type = self.op_typer.number_abs(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberAcos => {
                new_type = self.op_typer.number_acos(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberAcosh => {
                new_type = self.op_typer.number_acosh(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberAsin => {
                new_type = self.op_typer.number_asin(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberAsinh => {
                new_type = self.op_typer.number_asinh(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberAtan => {
                new_type = self.op_typer.number_atan(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberAtanh => {
                new_type = self.op_typer.number_atanh(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberCbrt => {
                new_type = self.op_typer.number_cbrt(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberCeil => {
                new_type = self.op_typer.number_ceil(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberClz32 => {
                new_type = self.op_typer.number_clz32(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberCos => {
                new_type = self.op_typer.number_cos(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberCosh => {
                new_type = self.op_typer.number_cosh(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberExp => {
                new_type = self.op_typer.number_exp(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberExpm1 => {
                new_type = self.op_typer.number_expm1(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberFloor => {
                new_type = self.op_typer.number_floor(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberFround => {
                new_type = self.op_typer.number_fround(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberLog => {
                new_type = self.op_typer.number_log(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberLog1p => {
                new_type = self.op_typer.number_log1p(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberLog2 => {
                new_type = self.op_typer.number_log2(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberLog10 => {
                new_type = self.op_typer.number_log10(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberRound => {
                new_type = self.op_typer.number_round(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberSign => {
                new_type = self.op_typer.number_sign(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberSin => {
                new_type = self.op_typer.number_sin(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberSinh => {
                new_type = self.op_typer.number_sinh(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberSqrt => {
                new_type = self.op_typer.number_sqrt(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberTan => {
                new_type = self.op_typer.number_tan(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberTanh => {
                new_type = self.op_typer.number_tanh(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberTrunc => {
                new_type = self.op_typer.number_trunc(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberToBoolean => {
                new_type = self.op_typer.number_to_boolean(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberToInt32 => {
                new_type = self.op_typer.number_to_int32(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberToString => {
                new_type = self.op_typer.number_to_string(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberToUint32 => {
                new_type = self.op_typer.number_to_uint32(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberToUint8Clamped => {
                new_type = self.op_typer.number_to_uint8_clamped(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                new_type = self.op_typer.integral32_or_minus_zero_to_bigint(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::NumberSilenceNaN => {
                new_type = self.op_typer.number_silence_nan(NodeProperties::get_type(node.input_at(0)));
            }
            IrOpcodeValue::ToBoolean => {
                new_type = self.op_typer.to_boolean(NodeProperties::get_type(node.input_at(0)));
            }
            _ => return Reducer::no_change(),
        }
        let original_type = NodeProperties::get_type(node);
        let restricted = Type::intersect(new_type, original_type, self.zone());
        if !original_type.is(restricted) {
            NodeProperties::set_type(node, restricted);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph().zone() }
}
