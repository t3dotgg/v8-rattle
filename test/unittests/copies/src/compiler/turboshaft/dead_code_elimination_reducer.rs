// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dead-code-elimination-reducer.h

use crate::src::base::template_meta_programming::list::list1;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducerDeadCodeEliminationReducer,
    GraphEmitterDeadCodeEliminationReducerGraphVisitor, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{BranchOp, GotoOp};
use crate::src::compiler::turboshaft::sidetable::SparseOpIndexSideTable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterDeadCodeEliminationReducer;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerDeadCodeEliminationReducer;

impl DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        if Self::try_rewrite_branch(this, ig_index.base) {
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapterDeadCodeEliminationReducer::reduce_input_graph_branch_3::<
            AssemblerDeadCodeEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterDeadCodeEliminationReducer, ig_index.base, branch))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_goto(this: *mut Self, ig_index: V<None_>, gto: *const GotoOp) -> V<None_> {
        if Self::try_rewrite_branch(this, ig_index.base) {
            return V::new();
        }
        V::from_op_index(UniformReducerAdapterDeadCodeEliminationReducer::reduce_input_graph_goto_3::<
            AssemblerDeadCodeEliminationReducer,
            list1,
        >(this as *mut UniformReducerAdapterDeadCodeEliminationReducer, ig_index.base, gto))
    }

    #[inline]
    pub unsafe fn try_rewrite_branch(this: *mut Self, index: OpIndex) -> bool {
        let mut goto_target = std::ptr::null::<BlockIndex>();
        if SparseOpIndexSideTable::<BlockIndex>::contains(
            &raw const (*this).branch_rewrite_targets,
            index,
            &raw mut goto_target,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerGraphVisitor>>::goto(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerGraphVisitor>>, GraphVisitor::<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>::map_to_new_graph(&raw const (*Self::asm::<AssemblerDeadCodeEliminationReducer>(this)).base_reducer_stack, Graph::get_block_index_const(AssemblerDeadCodeEliminationReducer::input_graph(Self::asm::<AssemblerDeadCodeEliminationReducer>(this)), *goto_target)));
            return true;
        }
        false
    }
}
