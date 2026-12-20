// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dead-code-elimination-reducer.h

use crate::src::base::template_meta_programming::list::List1GraphEmitter;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::index::{None_, V};
use crate::src::compiler::turboshaft::operations::{BranchOp, GotoOp};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerDeadCodeEliminationReducer;

impl DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        if Self::try_rewrite_branch::<
            AssemblerDeadCodeEliminationReducer,
            List1GraphEmitter,
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
        >(this, ig_index.base)
        {
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::reduce_input_graph_branch_dead_code_elimination_reducer(this as *mut UniformReducerAdapter<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>, ig_index.base, branch))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_goto(this: *mut Self, ig_index: V<None_>, gto: *const GotoOp) -> V<None_> {
        if Self::try_rewrite_branch::<
            AssemblerDeadCodeEliminationReducer,
            List1GraphEmitter,
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
        >(this, ig_index.base)
        {
            return V::new();
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>::reduce_input_graph_goto_2(this as *mut UniformReducerAdapter<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>, ig_index.base, gto))
    }
}
