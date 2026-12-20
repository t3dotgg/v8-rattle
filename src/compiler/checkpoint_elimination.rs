// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/checkpoint-elimination.cc, src/compiler/checkpoint-elimination.h

use std::ptr;
use crate::src::compiler::common_operator::frame_state_info_of;
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateInfo};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};

/// Performs elimination of redundant checkpoints within the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointElimination {
    pub base: AdvancedReducer,
}

impl CheckpointElimination {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"CheckpointElimination".as_ptr() }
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
            destroy: CheckpointElimination::destroy,
            delete: |p0| unsafe {
                CheckpointElimination::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: CheckpointElimination::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: CheckpointElimination::reduce,
        },
    },));

impl CheckpointElimination {
    pub unsafe fn construct(this: *mut Self, editor: *mut AdvancedReducerEditor) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = rt::table!(CHECKPOINT_ELIMINATION_VTABLE);
    }
}

pub unsafe fn get_function_info(checkpoint: *mut Node) -> *const FrameStateFunctionInfo {
    rt::dcheck!(matches!(Node::opcode(checkpoint), IrOpcodeValue::Checkpoint));
    let frame_state = NodeProperties::get_frame_state_input(checkpoint);
    if matches!(Node::opcode(frame_state), IrOpcodeValue::FrameState) {
        FrameStateInfo::function_info(frame_state_info_of(Node::op(frame_state)))
    } else {
        ptr::null()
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
pub unsafe fn is_redundant_checkpoint(node: *mut Node) -> bool {
    let function_info = get_function_info(node);
    if function_info.is_null() {
        return false;
    }
    let mut effect = NodeProperties::get_effect_input(node, 0);
    while Operator::has_property(Node::op(effect), OperatorProperty::NoWrite)
        && Operator::effect_input_count(Node::op(effect)) == 1
    {
        if matches!(Node::opcode(effect), IrOpcodeValue::Checkpoint) {
            return get_function_info(effect) == function_info;
        }
        effect = NodeProperties::get_effect_input(effect, 0);
    }
    false
}

impl CheckpointElimination {
    pub unsafe fn reduce_checkpoint(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::Checkpoint));
        if is_redundant_checkpoint(node) {
            return AdvancedReducer::replace(NodeProperties::get_effect_input(node, 0));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::Checkpoint => return Self::reduce_checkpoint(this, node),
            _ => {}
        }
        Reducer::no_change()
    }
}
