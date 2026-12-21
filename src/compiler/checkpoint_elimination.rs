// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/checkpoint-elimination.cc, src/compiler/checkpoint-elimination.h

use std::ptr;
use crate::src::compiler::common_operator::frame_state_info_of;
use crate::src::compiler::frame_states::FrameStateFunctionInfo;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use rt::{Place as _, Ptr, Text as _};

/// Performs elimination of redundant checkpoints within the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointElimination {
    pub base: AdvancedReducer,
}

rt::derives!(CheckpointElimination, base: AdvancedReducer);

impl CheckpointElimination {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"CheckpointElimination".p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationVtable {
    pub destroy: unsafe fn(*mut CheckpointElimination),
    pub delete: unsafe fn(*mut CheckpointElimination),
    pub reducer_name: unsafe fn(*const CheckpointElimination) -> *const i8,
    pub finalize: unsafe fn(*mut CheckpointElimination),
    pub reduce: unsafe fn(*mut CheckpointElimination, *mut Node) -> Reduction,
}

pub static CHECKPOINT_ELIMINATION_VTABLE: rt::Const<(rt::VTable<CheckpointEliminationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CheckpointEliminationVtable {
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

impl CheckpointElimination {
    pub unsafe fn construct(&self, editor: Ptr<AdvancedReducerEditor>) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(CHECKPOINT_ELIMINATION_VTABLE));
    }
}

pub unsafe fn get_function_info(checkpoint: Ptr<Node>) -> Ptr<FrameStateFunctionInfo> {
    rt::dcheck!(matches!(checkpoint.opcode(), IrOpcodeValue::Checkpoint));
    let frame_state = NodeProperties::get_frame_state_input(checkpoint);
    if matches!(frame_state.opcode(), IrOpcodeValue::FrameState) {
        frame_state_info_of(frame_state.op()).function_info()
    } else {
        Ptr::null()
    }
}

/// The given checkpoint is redundant if it is effect-wise dominated by another
/// checkpoint of the same origin (*) and there is no observable write in
/// between. For now we consider a linear effect chain only instead of true
/// effect-wise dominance.
/// "Same origin" here refers to the same graph building pass and is expressed as
/// the identity of the checkpoint's FrameStateFunctionInfo pointer. This
/// restriction ensures that an eager deopt from an inlined function will resume
/// the inlined function's bytecode (rather than, say, the call in the caller's
/// bytecode), which in turn is necessary to ensure that we learn something from
/// the deopt in the case where an optimized code object for the inlined function
/// exists. See regress-9945-*.js and v8:9945.
pub unsafe fn is_redundant_checkpoint(node: Ptr<Node>) -> bool {
    let function_info = get_function_info(node);
    if function_info.is_null() {
        return false;
    }
    let mut effect = NodeProperties::get_effect_input(node, 0);
    while effect.op().has_property(OperatorProperty::NoWrite) && effect.op().effect_input_count() == 1 {
        if matches!(effect.opcode(), IrOpcodeValue::Checkpoint) {
            return get_function_info(effect) == function_info;
        }
        effect = NodeProperties::get_effect_input(effect, 0);
    }
    false
}

impl CheckpointElimination {
    pub unsafe fn reduce_checkpoint(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Checkpoint));
        if is_redundant_checkpoint(node) {
            return AdvancedReducer::replace(NodeProperties::get_effect_input(node, 0));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::Checkpoint => return self.reduce_checkpoint(node),
            _ => {}
        }
        Reducer::no_change()
    }
}
