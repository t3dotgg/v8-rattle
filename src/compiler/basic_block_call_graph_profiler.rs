// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/basic-block-call-graph-profiler.cc, src/compiler/basic-block-call-graph-profiler.h

use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::check;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorKind};
use crate::src::compiler::turboshaft::graph::{Block, Graph, OperationIterator};
use crate::src::compiler::turboshaft::index::{Any, UntaggedUnionWord64, V};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{CallOp, Operation, OperationT, TSCallDescriptor, TailCallOp};
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;
use crate::src::handles::handles::{Handle, is_heap_object};
use crate::src::objects::casting::trusted_cast;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::CastTraitsCode;
use crate::src::zone::zone_containers::ZoneVector;

/// A profiler which works when reorder_builtins flag was set as true, it will
/// store the call graph between builtins, the call graph will be used to reorder
/// builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockCallGraphProfiler {
    pub _empty: u8,
}

pub unsafe fn is_builtin_call(op: *const Operation, graph: *const Graph, called_builtin: *mut Builtin) -> bool {
    let call_op = Operation::try_cast::<CallOp, { OperationT::<CallOp>::OPCODE as u8 }>(op);
    let ts_descriptor: *const TSCallDescriptor;
    let callee_index: V<UntaggedUnionWord64>;
    if !call_op.is_null() {
        ts_descriptor = (*call_op).descriptor;
        callee_index = CallOp::callee(call_op);
    } else {
        let tail_call_op = Operation::try_cast::<TailCallOp, { OperationT::<TailCallOp>::OPCODE as u8 }>(op);
        if !tail_call_op.is_null() {
            ts_descriptor = (*tail_call_op).descriptor;
            callee_index = V::<UntaggedUnionWord64>::from_op_index(TailCallOp::callee(tail_call_op));
        } else {
            return false;
        }
    }
    if !matches!(CallDescriptor::kind((*ts_descriptor).descriptor), CallDescriptorKind::CallCodeObject) {
        return false;
    }
    let matcher = OperationMatcher::new(graph);
    let mut heap_constant = Handle::<HeapObject>::new();
    if !matcher.match_heap_constant(V::<Any>::from_v_call_target(callee_index), &raw mut heap_constant) {
        return false;
    }
    if !is_heap_object::<Code, CastTraitsCode>(heap_constant) {
        return false;
    }
    let code = trusted_cast::<Handle<HeapObject>, Handle<Code>, Code, HeapObject>(heap_constant);
    if !Code::is_builtin(code.arrow().arrow()) {
        return false;
    }
    *called_builtin = Code::builtin_id(code.arrow().arrow());
    true
}

impl BasicBlockCallGraphProfiler {
    pub unsafe fn store_call_graph(info: *mut OptimizedCompilationInfo, graph: *const Graph) {
        check!(
            Builtins::IsBuiltinId(OptimizedCompilationInfo::builtin(info)),
            c"Builtins::IsBuiltinId(info->builtin())"
        );
        let profiler = BuiltinsCallGraph::get();
        let range = Graph::blocks_vector(graph);
        for at_1 in rt::each(ZoneVector::<*mut Block>::begin_const(range), ZoneVector::<*mut Block>::end_const(range)) {
            let block = *at_1 as *const Block;
            let block_id = Block::index(block).id() as i32;
            let range_2 = Graph::operations_const(graph, block);
            let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range_2);
            let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range_2);
            while begin.ne(end) {
                let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
                let mut called_builtin: Builtin = 0;
                if is_builtin_call(op, graph, &raw mut called_builtin) {
                    BuiltinsCallGraph::add_builtin_call(
                        profiler,
                        OptimizedCompilationInfo::builtin(info),
                        called_builtin,
                        block_id,
                    );
                }
                OperationIterator::<*const Graph>::inc(&raw mut begin);
            }
        }
    }
}
