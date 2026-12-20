// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/checkpoint-elimination.cc, src/compiler/checkpoint-elimination.h

use crate::src::compiler::common_operator::FrameStateInfoOf;
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateInfo};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;

impl CheckpointElimination {
    pub unsafe fn ctor(this: *mut Self, editor: *mut AdvancedReducer_Editor) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const CheckpointElimination_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub unsafe fn GetFunctionInfo(checkpoint: *mut Node) -> *const FrameStateFunctionInfo {
    let frame_state = NodeProperties::GetFrameStateInput(checkpoint);
    if Node::opcode(frame_state) as i32 == IrOpcode::kFrameState as i32 {
        FrameStateInfo::function_info(FrameStateInfoOf(Node::op(frame_state)))
    } else {
        std::ptr::null::<FrameStateFunctionInfo>()
    }
}

// The given checkpoint is redundant if it is effect-wise dominated by another
// checkpoint of the same origin (*) and there is no observable write in
// between. For now we consider a linear effect chain only instead of true
// effect-wise dominance.
// "Same origin" here refers to the same graph building pass and is expressed as
// the identity of the checkpoint's FrameStateFunctionInfo pointer. This
// restriction ensures that an eager deopt from an inlined function will resume
// the inlined function's bytecode (rather than, say, the call in the caller's
// bytecode), which in turn is necessary to ensure that we learn something from
// the deopt in the case where an optimized code object for the inlined function
// exists. See regress-9945-*.js and v8:9945.
pub unsafe fn IsRedundantCheckpoint(node: *mut Node) -> bool {
    let function_info = GetFunctionInfo(node);
    if function_info.is_null() {
        return false;
    }
    let mut effect = NodeProperties::GetEffectInput(node, 0);
    while Operator::HasProperty(Node::op(effect), Operator::kNoWrite)
        && Operator::EffectInputCount(Node::op(effect)) == 1
    {
        if Node::opcode(effect) as i32 == IrOpcode::kCheckpoint as i32 {
            return GetFunctionInfo(effect) == function_info;
        }
        effect = NodeProperties::GetEffectInput(effect, 0);
    }
    false
}

impl CheckpointElimination {
    pub unsafe fn ReduceCheckpoint(this: *mut Self, node: *mut Node) -> Reduction {
        if IsRedundantCheckpoint(node) {
            return AdvancedReducer::Replace(NodeProperties::GetEffectInput(node, 0));
        }
        Reducer::NoChange()
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kCheckpoint => return Self::ReduceCheckpoint(this, node),
            _ => {}
        }
        Reducer::NoChange()
    }
}

// Performs elimination of redundant checkpoints within the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointElimination {
    pub base: AdvancedReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointElimination_vtable {
    pub destroy: unsafe fn(*mut CheckpointElimination),
    pub delete: unsafe fn(*mut CheckpointElimination),
    pub reducer_name: unsafe fn(*const CheckpointElimination) -> *const i8,
    pub Finalize: unsafe fn(*mut CheckpointElimination),
    pub Reduce: unsafe fn(*mut CheckpointElimination, *mut Node) -> Reduction,
}

pub static CheckpointElimination_VTABLE: rt::Const<(rt::VTable<CheckpointElimination_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckpointElimination_vtable {
            destroy: CheckpointElimination::dtor,
            delete: |p0| unsafe {
                CheckpointElimination::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: CheckpointElimination::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: CheckpointElimination::Reduce,
        },
    },));

impl CheckpointElimination {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"CheckpointElimination".as_ptr() }
}
