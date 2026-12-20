// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/type-narrowing-reducer.cc, src/compiler/type-narrowing-reducer.h

use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::Zone;

impl TypeNarrowingReducer {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const TypeNarrowingReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph_ = jsgraph;
        OperationTyper::ctor(&raw mut (*this).op_typer_, broker, Self::zone(this));
    }

    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        let mut new_type = Type::Any();
        match Node::opcode(node) {
            IrOpcode::kNumberLessThan => {
                // TODO(turbofan) Reuse the logic from typer.cc (by integrating relational
                // comparisons with the operation typer).
                let left_type = NodeProperties::GetType(Node::InputAt(node, 0));
                let right_type = NodeProperties::GetType(Node::InputAt(node, 1));
                if Type::Is(&raw const left_type, Type::PlainNumber())
                    && Type::Is(&raw const right_type, Type::PlainNumber())
                {
                    if Type::Max(&raw const left_type) < Type::Min(&raw const right_type) {
                        new_type = OperationTyper::singleton_true(&raw const (*this).op_typer_);
                    } else if Type::Min(&raw const left_type) >= Type::Max(&raw const right_type) {
                        new_type = OperationTyper::singleton_false(&raw const (*this).op_typer_);
                    }
                }
            }
            IrOpcode::kTypeGuard => {
                new_type = OperationTyper::TypeTypeGuard(
                    &raw mut (*this).op_typer_,
                    Node::op(node),
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberAdd => {
                new_type = OperationTyper::NumberAdd(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberSubtract => {
                new_type = OperationTyper::NumberSubtract(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberMultiply => {
                new_type = OperationTyper::NumberMultiply(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberDivide => {
                new_type = OperationTyper::NumberDivide(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberModulus => {
                new_type = OperationTyper::NumberModulus(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberBitwiseOr => {
                new_type = OperationTyper::NumberBitwiseOr(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberBitwiseXor => {
                new_type = OperationTyper::NumberBitwiseXor(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberBitwiseAnd => {
                new_type = OperationTyper::NumberBitwiseAnd(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberShiftLeft => {
                new_type = OperationTyper::NumberShiftLeft(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberShiftRight => {
                new_type = OperationTyper::NumberShiftRight(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberShiftRightLogical => {
                new_type = OperationTyper::NumberShiftRightLogical(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberAtan2 => {
                new_type = OperationTyper::NumberAtan2(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberImul => {
                new_type = OperationTyper::NumberImul(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberMax => {
                new_type = OperationTyper::NumberMax(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberMin => {
                new_type = OperationTyper::NumberMin(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberPow => {
                new_type = OperationTyper::NumberPow(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kSameValue => {
                new_type = OperationTyper::SameValue(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                    NodeProperties::GetType(Node::InputAt(node, 1)),
                );
            }
            IrOpcode::kNumberAbs => {
                new_type = OperationTyper::NumberAbs(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberAcos => {
                new_type = OperationTyper::NumberAcos(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberAcosh => {
                new_type = OperationTyper::NumberAcosh(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberAsin => {
                new_type = OperationTyper::NumberAsin(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberAsinh => {
                new_type = OperationTyper::NumberAsinh(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberAtan => {
                new_type = OperationTyper::NumberAtan(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberAtanh => {
                new_type = OperationTyper::NumberAtanh(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberCbrt => {
                new_type = OperationTyper::NumberCbrt(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberCeil => {
                new_type = OperationTyper::NumberCeil(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberClz32 => {
                new_type = OperationTyper::NumberClz32(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberCos => {
                new_type = OperationTyper::NumberCos(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberCosh => {
                new_type = OperationTyper::NumberCosh(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberExp => {
                new_type = OperationTyper::NumberExp(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberExpm1 => {
                new_type = OperationTyper::NumberExpm1(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberFloor => {
                new_type = OperationTyper::NumberFloor(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberFround => {
                new_type = OperationTyper::NumberFround(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberLog => {
                new_type = OperationTyper::NumberLog(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberLog1p => {
                new_type = OperationTyper::NumberLog1p(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberLog2 => {
                new_type = OperationTyper::NumberLog2(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberLog10 => {
                new_type = OperationTyper::NumberLog10(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberRound => {
                new_type = OperationTyper::NumberRound(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberSign => {
                new_type = OperationTyper::NumberSign(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberSin => {
                new_type = OperationTyper::NumberSin(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberSinh => {
                new_type = OperationTyper::NumberSinh(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberSqrt => {
                new_type = OperationTyper::NumberSqrt(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberTan => {
                new_type = OperationTyper::NumberTan(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberTanh => {
                new_type = OperationTyper::NumberTanh(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberTrunc => {
                new_type = OperationTyper::NumberTrunc(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberToBoolean => {
                new_type = OperationTyper::NumberToBoolean(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberToInt32 => {
                new_type = OperationTyper::NumberToInt32(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberToString => {
                new_type = OperationTyper::NumberToString(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberToUint32 => {
                new_type = OperationTyper::NumberToUint32(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberToUint8Clamped => {
                new_type = OperationTyper::NumberToUint8Clamped(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kIntegral32OrMinusZeroToBigInt => {
                new_type = OperationTyper::Integral32OrMinusZeroToBigInt(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kNumberSilenceNaN => {
                new_type = OperationTyper::NumberSilenceNaN(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kToBoolean => {
                new_type = OperationTyper::ToBoolean(
                    &raw mut (*this).op_typer_,
                    NodeProperties::GetType(Node::InputAt(node, 0)),
                );
            }
            _ => return Reducer::NoChange(),
        }
        let original_type = NodeProperties::GetType(node);
        let restricted = Type::Intersect(new_type, original_type, Self::zone(this));
        if !Type::Is(&raw const original_type, restricted) {
            NodeProperties::SetType(node, restricted);
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeNarrowingReducer {
    pub base: AdvancedReducer,
    pub jsgraph_: *mut JSGraph,
    pub op_typer_: OperationTyper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeNarrowingReducer_vtable {
    pub destroy: unsafe fn(*mut TypeNarrowingReducer),
    pub delete: unsafe fn(*mut TypeNarrowingReducer),
    pub reducer_name: unsafe fn(*const TypeNarrowingReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut TypeNarrowingReducer),
    pub Reduce: unsafe fn(*mut TypeNarrowingReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for TypeNarrowingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeNarrowingReducer) { TypeNarrowingReducer::dtor(this) }
}

pub static TypeNarrowingReducer_VTABLE: rt::Const<(rt::VTable<TypeNarrowingReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypeNarrowingReducer_vtable {
            destroy: TypeNarrowingReducer::dtor,
            delete: |p0| unsafe {
                TypeNarrowingReducer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: TypeNarrowingReducer::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: TypeNarrowingReducer::Reduce,
        },
    },));

impl TypeNarrowingReducer {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"TypeNarrowingReducer".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }
}
