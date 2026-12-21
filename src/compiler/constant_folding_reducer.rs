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
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turbofan_types::Type;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducer {
    pub base: AdvancedReducer,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
}

rt::derives!(ConstantFoldingReducer, base: AdvancedReducer);

impl ConstantFoldingReducer {
    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"ConstantFoldingReducer".p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }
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
    unsafe fn destroy(this: *mut ConstantFoldingReducer) { ConstantFoldingReducer::destroy(&*this) }
}

pub static CONSTANT_FOLDING_REDUCER_VTABLE: rt::Const<(rt::VTable<ConstantFoldingReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConstantFoldingReducerVtable {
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

pub unsafe fn try_get_constant(jsgraph: Ptr<JSGraph>, node: Ptr<Node>, broker: Ptr<JSHeapBroker>) -> Ptr<Node> {
    let type_ = NodeProperties::get_type(node);
    let result: Ptr<Node> = if type_.is_none() {
        Ptr::null()
    } else if type_.is(Type::null()) {
        jsgraph.null_constant().to_node_ptr()
    } else if type_.is(Type::undefined()) {
        jsgraph.undefined_constant().to_node_ptr()
    } else if type_.is(Type::minus_zero()) {
        jsgraph.minus_zero_constant().to_node_ptr()
    } else if type_.is(Type::nan()) {
        jsgraph.nan_constant().to_node_ptr()
    } else if type_.is_heap_constant() {
        jsgraph.constant_no_hole_object_ref(type_.as_heap_constant().ref_().base, broker)
    } else if type_.is(Type::plain_number()) && type_.min() == type_.max() {
        jsgraph.constant_no_hole(type_.min())
    } else {
        Ptr::null()
    };
    rt::dcheck!(!result.is_null() == type_.is_singleton());
    rt::dcheck!(!!result.is_null() || type_.equals(NodeProperties::get_type(result)));
    result
}

impl ConstantFoldingReducer {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(CONSTANT_FOLDING_REDUCER_VTABLE));
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
    }

    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        if !NodeProperties::is_constant(node)
            && NodeProperties::is_typed(node)
            && node.op().has_property(OperatorProperty::Eliminatable)
            && !matches!(node.opcode(), IrOpcodeValue::FinishRegion)
            && !matches!(node.opcode(), IrOpcodeValue::TypeGuard)
        {
            let constant = try_get_constant(self.jsgraph(), node, self.broker());
            if !constant.is_null() {
                rt::dcheck!(NodeProperties::is_typed(constant));
                rt::dcheck!(node.op().control_output_count() == 0);
                self.replace_with_value(node, constant, Ptr::null(), Ptr::null());
                return AdvancedReducer::replace(constant);
            }
        }
        Reducer::no_change()
    }
}
