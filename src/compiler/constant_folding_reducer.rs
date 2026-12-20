// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/constant-folding-reducer.cc, src/compiler/constant-folding-reducer.h

use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};

pub unsafe fn TryGetConstant(jsgraph: *mut JSGraph, node: *mut Node, broker: *mut JSHeapBroker) -> *mut Node {
    let type_ = NodeProperties::GetType(node);
    let mut result = std::ptr::null_mut::<Node>();
    if type_.IsNone() {
        result = std::ptr::null_mut::<Node>();
    } else if Type::Is(&raw const type_, Type::Null()) {
        result = JSGraph::NullConstant(jsgraph).to_Node_ptr();
    } else if Type::Is(&raw const type_, Type::Undefined()) {
        result = JSGraph::UndefinedConstant(jsgraph).to_Node_ptr();
    } else if Type::Is(&raw const type_, Type::MinusZero()) {
        result = JSGraph::MinusZeroConstant(jsgraph).to_Node_ptr();
    } else if Type::Is(&raw const type_, Type::NaN()) {
        result = JSGraph::NaNConstant(jsgraph).to_Node_ptr();
    } else if type_.IsHeapConstant() {
        result = JSGraph::ConstantNoHole_ObjectRef(
            jsgraph,
            HeapConstantType::Ref(Type::AsHeapConstant(&raw const type_)).base,
            broker,
        );
    } else if Type::Is(&raw const type_, Type::PlainNumber())
        && Type::Min(&raw const type_) == Type::Max(&raw const type_)
    {
        result = JSGraph::ConstantNoHole(jsgraph, Type::Min(&raw const type_));
    } else {
        result = std::ptr::null_mut::<Node>();
    }
    result
}

impl ConstantFoldingReducer {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const ConstantFoldingReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
    }

    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if !NodeProperties::IsConstant(node)
            && NodeProperties::IsTyped(node)
            && Operator::HasProperty(Node::op(node), Operator::kEliminatable)
            && Node::opcode(node) as i32 != IrOpcode::kFinishRegion as i32
            && Node::opcode(node) as i32 != IrOpcode::kTypeGuard as i32
        {
            let constant = TryGetConstant(Self::jsgraph(this), node, Self::broker(this));
            if !constant.is_null() {
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    constant,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::Replace(constant);
            }
        }
        Reducer::NoChange()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducer {
    pub base: AdvancedReducer,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducer_vtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducer),
    pub delete: unsafe fn(*mut ConstantFoldingReducer),
    pub reducer_name: unsafe fn(*const ConstantFoldingReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut ConstantFoldingReducer),
    pub Reduce: unsafe fn(*mut ConstantFoldingReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for ConstantFoldingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstantFoldingReducer) { ConstantFoldingReducer::dtor(this) }
}

pub static ConstantFoldingReducer_VTABLE: rt::Const<(rt::VTable<ConstantFoldingReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConstantFoldingReducer_vtable {
            destroy: ConstantFoldingReducer::dtor,
            delete: |p0| unsafe {
                ConstantFoldingReducer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: ConstantFoldingReducer::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: ConstantFoldingReducer::Reduce,
        },
    },));

impl ConstantFoldingReducer {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"ConstantFoldingReducer".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }
}
