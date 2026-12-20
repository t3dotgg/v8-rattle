// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/basic-block-call-graph-profiler.cc, src/compiler/basic-block-call-graph-profiler.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OperationIterator_const_Operation_const_Graph};
use crate::src::compiler::turboshaft::index::{V_Any, V_CallTarget};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{CallOp, Operation, TSCallDescriptor, TailCallOp};
use crate::src::copies::base::iterator::iterator_range_b68d;
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;
use crate::src::handles::handles::{Handle_HeapObject, Is_Code_HeapObject};
use crate::src::objects::casting::TrustedCast_Code_HeapObject_Handle;
use crate::src::objects::code::Code;
use crate::src::zone::zone_containers::ZoneVector_Block_ptr;

pub unsafe fn IsBuiltinCall(op: *const Operation, graph: *const Graph, called_builtin: *mut Builtin) -> bool {
    let mut ts_descriptor = std::ptr::null::<TSCallDescriptor>();
    let mut callee_index = V_CallTarget::new();
    let call_op = Operation::TryCast_CallOp_const(op);
    if !call_op.is_null() {
        ts_descriptor = (*call_op).descriptor;
        callee_index = CallOp::callee(call_op);
    } else {
        let tail_call_op = Operation::TryCast_TailCallOp(op);
        if !tail_call_op.is_null() {
            ts_descriptor = (*tail_call_op).descriptor;
            callee_index = V_CallTarget::new_OpIndex(TailCallOp::callee(tail_call_op));
        } else {
            return false;
        }
    }
    if CallDescriptor::kind((*ts_descriptor).descriptor) as i32 != CallDescriptor::kCallCodeObject as i32 {
        return false;
    }
    let matcher = OperationMatcher::new(graph);
    let mut heap_constant = Handle_HeapObject::new();
    if !matcher.MatchHeapConstant(V_Any::new_CallTarget(callee_index), &raw mut heap_constant) {
        return false;
    }
    if !Is_Code_HeapObject(heap_constant) {
        return false;
    }
    let code = TrustedCast_Code_HeapObject_Handle(heap_constant, SourceLocation::CurrentIfDebug());
    if !Code::is_builtin(code.op_arrow().op_arrow()) {
        return false;
    }
    *called_builtin = Code::builtin_id(code.op_arrow().op_arrow());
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
        let range_1: *const ZoneVector_Block_ptr = Graph::blocks_vector(graph);
        for at_1 in rt::each(ZoneVector_Block_ptr::begin_const(range_1), ZoneVector_Block_ptr::end_const(range_1)) {
            let block = *at_1 as *const Block;
            let block_id = Block::index(block).id() as i32;
            let range_2 = Graph::operations_const(graph, block);
            let mut begin_2 = iterator_range_b68d::begin(&raw const range_2);
            let end_2 = iterator_range_b68d::end(&raw const range_2);
            while begin_2.op_ne(end_2) {
                let op: *const Operation =
                    Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_2);
                let mut called_builtin: Builtin = 0;
                if IsBuiltinCall(op, graph, &raw mut called_builtin) {
                    BuiltinsCallGraph::AddBuiltinCall(
                        profiler,
                        OptimizedCompilationInfo::builtin(info),
                        called_builtin,
                        block_id,
                    );
                }
                Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_2);
            }
        }
    }
}

// A profiler which works when reorder_builtins flag was set as true, it will
// store the call graph between builtins, the call graph will be used to reorder
// builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockCallGraphProfiler {
    pub _empty: u8,
}
