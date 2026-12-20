// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/basic-block-call-graph-profiler.cc, src/compiler/basic-block-call-graph-profiler.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OperationIterator};
use crate::src::compiler::turboshaft::index::{Any, CallTarget, V};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{CallOp, Operation, OperationT, TSCallDescriptor, TailCallOp};
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;
use crate::src::handles::handles::{Handle, Is_Code_HeapObject};
use crate::src::objects::casting::internal_TrustedCast_T_SourceLocation_390_77a4d;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::zone::zone_containers::ZoneVector;

pub unsafe fn IsBuiltinCall(op: *const Operation, graph: *const Graph, called_builtin: *mut Builtin) -> bool {
    let call_op =
        Operation::turboshaft_TryCast_const_1024_c504d::<CallOp, { OperationT::<CallOp>::turboshaft_opcode_d52f4 }>(op);
    let ts_descriptor: *const TSCallDescriptor;
    let callee_index: V<CallTarget>;
    if !call_op.is_null() {
        ts_descriptor = (*call_op).descriptor;
        callee_index = CallOp::callee(call_op);
    } else {
        let tail_call_op = Operation::turboshaft_TryCast_const_1024_c504d::<
            TailCallOp,
            { OperationT::<TailCallOp>::turboshaft_opcode_1407a },
        >(op);
        if !tail_call_op.is_null() {
            ts_descriptor = (*tail_call_op).descriptor;
            callee_index = V::<CallTarget>::new_OpIndex(TailCallOp::callee(tail_call_op));
        } else {
            return false;
        }
    }
    if CallDescriptor::kind((*ts_descriptor).descriptor) != CallDescriptor::kCallCodeObject {
        return false;
    }
    let matcher = OperationMatcher::new(graph);
    let mut heap_constant = Handle::<HeapObject>::new();
    if !matcher.MatchHeapConstant(V::<Any>::new_T::<CallTarget>(callee_index), &raw mut heap_constant) {
        return false;
    }
    if !Is_Code_HeapObject(heap_constant) {
        return false;
    }
    let code = internal_TrustedCast_T_SourceLocation_390_77a4d::<HeapObject, Code>(
        heap_constant,
        SourceLocation::CurrentIfDebug(),
    );
    if !Code::is_builtin(code.internal_op_arrow_const_e867b().op_arrow()) {
        return false;
    }
    *called_builtin = Code::builtin_id(code.internal_op_arrow_const_e867b().op_arrow());
    true
}

impl BasicBlockCallGraphProfiler {
    pub unsafe fn StoreCallGraph(info: *mut OptimizedCompilationInfo, graph: *const Graph) {
        rt::check!(
            Builtins::IsBuiltinId_Builtin(OptimizedCompilationInfo::builtin(info)),
            V8_Fatal,
            c"Builtins::IsBuiltinId(info->builtin())"
        );
        let profiler = BuiltinsCallGraph::Get();
        let range_1 = Graph::blocks_vector(graph);
        for at_1 in
            rt::each(ZoneVector::<*mut Block>::begin_const(range_1), ZoneVector::<*mut Block>::end_const(range_1))
        {
            let block = *at_1 as *const Block;
            let block_id = Block::index(block).id() as i32;
            let range_2 = Graph::operations_const(graph, block);
            let mut begin_2 =
                iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_2);
            let end_2 =
                iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_2);
            while begin_2.op_ne(end_2) {
                let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_2);
                let mut called_builtin: Builtin = 0;
                if IsBuiltinCall(op, graph, &raw mut called_builtin) {
                    BuiltinsCallGraph::AddBuiltinCall(
                        profiler,
                        OptimizedCompilationInfo::builtin(info),
                        called_builtin,
                        block_id,
                    );
                }
                Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_2);
            }
        }
    }
}

/// A profiler which works when reorder_builtins flag was set as true, it will
/// store the call graph between builtins, the call graph will be used to reorder
/// builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockCallGraphProfiler {
    pub _empty: u8,
}
