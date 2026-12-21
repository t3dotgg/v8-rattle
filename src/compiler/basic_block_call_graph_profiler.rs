// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/basic-block-call-graph-profiler.cc, src/compiler/basic-block-call-graph-profiler.h

use crate::src::base::logging::check;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::linkage::CallDescriptorKind;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{Any, CallTarget, V};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{CallOp, Operation, OperationT, TSCallDescriptor, TailCallOp};
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;
use crate::src::handles::handles::{Handle_2, is_heap_object};
use crate::src::objects::casting::trusted_cast;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::CastTraitsCode;
use rt::{Place as _, Ptr, Text as _};

/// A profiler which works when reorder_builtins flag was set as true, it will
/// store the call graph between builtins, the call graph will be used to reorder
/// builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockCallGraphProfiler {
    pub _empty: u8,
}

pub unsafe fn is_builtin_call(op: Ptr<Operation>, graph: Ptr<Graph>, called_builtin: Ptr<Builtin>) -> bool {
    rt::dcheck!(!called_builtin.is_null());
    let call_op = op.try_cast::<CallOp, { OperationT::<CallOp>::OPCODE as u8 }>();
    let ts_descriptor: Ptr<TSCallDescriptor>;
    let callee_index: V<CallTarget>;
    if !call_op.is_null() {
        ts_descriptor = call_op.descriptor;
        callee_index = call_op.callee();
    } else {
        let tail_call_op = op.try_cast::<TailCallOp, { OperationT::<TailCallOp>::OPCODE as u8 }>();
        if !tail_call_op.is_null() {
            ts_descriptor = tail_call_op.descriptor;
            callee_index = V::<CallTarget>::from_op_index(tail_call_op.callee());
        } else {
            return false;
        }
    }
    rt::dcheck!(!ts_descriptor.is_null());
    if !matches!(ts_descriptor.descriptor.kind(), CallDescriptorKind::CallCodeObject) {
        return false;
    }
    let matcher = OperationMatcher::new(graph);
    let mut heap_constant = Handle_2::<HeapObject>::new();
    if !matcher.match_heap_constant(V::<Any>::from_v_call_target(callee_index), heap_constant.p()) {
        return false;
    }
    if !is_heap_object::<Code, CastTraitsCode>(heap_constant) {
        return false;
    }
    let code = trusted_cast::<Code, HeapObject, _, Handle_2<Code>>(heap_constant);
    if !code.is_builtin() {
        return false;
    }
    *called_builtin.m() = code.builtin_id();
    true
}

impl BasicBlockCallGraphProfiler {
    pub unsafe fn store_call_graph(info: Ptr<OptimizedCompilationInfo>, graph: Ptr<Graph>) {
        check!(Builtins::IsBuiltinId(info.builtin()), c"Builtins::IsBuiltinId(info->builtin())");
        let profiler = BuiltinsCallGraph::get();
        let range = graph.blocks_vector();
        for at_1 in rt::each(range.begin(), range.end()) {
            let block = *at_1;
            let block_id = block.index().id() as i32;
            let range_2 = graph.operations(block);
            let begin = range_2.begin();
            let end = range_2.end();
            while begin.ne(end) {
                let op = begin.deref_const();
                let mut called_builtin: Builtin = 0;
                if is_builtin_call(op, graph, called_builtin.p()) {
                    profiler.add_builtin_call(info.builtin(), called_builtin, block_id);
                }
                begin.inc();
            }
        }
    }
}
