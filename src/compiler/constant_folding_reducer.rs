// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/constant-folding-reducer.cc, src/compiler/constant-folding-reducer.h

use std::ptr;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducer {
    pub base: AdvancedReducer,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
}

impl ConstantFoldingReducer {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"ConstantFoldingReducer".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerVtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducer),
    pub delete: unsafe fn(*mut ConstantFoldingReducer),
    pub reducer_name: unsafe fn(*const ConstantFoldingReducer) -> *const i8,
    pub finalize: unsafe fn(*mut ConstantFoldingReducer),
    pub reduce: unsafe fn(*mut ConstantFoldingReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for ConstantFoldingReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstantFoldingReducer) { ConstantFoldingReducer::destroy(this) }
}

pub static CONSTANT_FOLDING_REDUCER_VTABLE: rt::Const<(rt::VTable<ConstantFoldingReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConstantFoldingReducerVtable {
            destroy: ConstantFoldingReducer::destroy,
            delete: |p0| unsafe {
                ConstantFoldingReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: ConstantFoldingReducer::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: ConstantFoldingReducer::reduce,
        },
    },));

pub unsafe fn try_get_constant(jsgraph: *mut JSGraph, node: *mut Node, broker: *mut JSHeapBroker) -> *mut Node {
    let type_ = NodeProperties::get_type(node);
    let result: *mut Node = if type_.is_none() {
        ptr::null_mut()
    } else if Type::is(&raw const type_, Type::null()) {
        JSGraph::null_constant(jsgraph).to_node_ptr()
    } else if Type::is(&raw const type_, Type::undefined()) {
        JSGraph::undefined_constant(jsgraph).to_node_ptr()
    } else if Type::is(&raw const type_, Type::minus_zero()) {
        JSGraph::minus_zero_constant(jsgraph).to_node_ptr()
    } else if Type::is(&raw const type_, Type::nan()) {
        JSGraph::nan_constant(jsgraph).to_node_ptr()
    } else if type_.is_heap_constant() {
        JSGraph::constant_no_hole_object_ref(
            jsgraph,
            HeapConstantType::ref_(Type::as_heap_constant(&raw const type_)).base,
            broker,
        )
    } else if Type::is(&raw const type_, Type::plain_number())
        && Type::min(&raw const type_) == Type::max(&raw const type_)
    {
        JSGraph::constant_no_hole(jsgraph, Type::min(&raw const type_))
    } else {
        ptr::null_mut()
    };
    rt::dcheck!(!result.is_null() == Type::is_singleton(&raw const type_));
    rt::dcheck!(!!result.is_null() || Type::equals(&raw const type_, NodeProperties::get_type(result)));
    result
}

impl ConstantFoldingReducer {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = rt::table!(CONSTANT_FOLDING_REDUCER_VTABLE);
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
    }

    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if !NodeProperties::is_constant(node)
            && NodeProperties::is_typed(node)
            && Operator::has_property(Node::op(node), OperatorProperty::Eliminatable)
            && !matches!(Node::opcode(node), IrOpcodeValue::FinishRegion)
            && !matches!(Node::opcode(node), IrOpcodeValue::TypeGuard)
        {
            let constant = try_get_constant(Self::jsgraph(this), node, Self::broker(this));
            if !constant.is_null() {
                rt::dcheck!(NodeProperties::is_typed(constant));
                rt::dcheck!(Operator::control_output_count(Node::op(node)) == 0);
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    constant,
                    ptr::null_mut(),
                    ptr::null_mut(),
                );
                return AdvancedReducer::replace(constant);
            }
        }
        Reducer::no_change()
    }
}
