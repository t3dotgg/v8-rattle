// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/duplication-optimization-reducer.h

use crate::src::base::template_meta_programming::list::List1GraphEmitter;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceDuplicationOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, None_, V, Word32};
use crate::src::compiler::turboshaft::operations::{BranchOp, SelectOp};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerDuplicationOptimizationReducer;

impl DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerDuplicationOptimizationReducer::input_graph(Self::asm::<
                    AssemblerDuplicationOptimizationReducer,
                >(this)),
                BranchOp::condition(branch).base,
            );
            let mut new_cond = V::<Word32>::new();
            if !Self::maybe_duplicate_cond::<
                DuplicationOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                >,
                AssemblerDuplicationOptimizationReducer,
                List1GraphEmitter,
            >(this, cond, BranchOp::condition(branch).base, &raw mut new_cond)
            {
                break 'no_change;
            }
            AssemblerOpInterfaceDuplicationOptimizationReducer::branch_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDuplicationOptimizationReducer>(this)),
                new_cond,
                GraphVisitor::<
                    DuplicationOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                    >,
                >::map_to_new_graph(
                    (Self::asm::<AssemblerDuplicationOptimizationReducer>(this) as *const u8)
                        .add(size_of::<AssemblerData>())
                        as *const GraphVisitor<
                            DuplicationOptimizationReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                            >,
                        >,
                    (*branch).if_true,
                ),
                GraphVisitor::<
                    DuplicationOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                    >,
                >::map_to_new_graph(
                    (Self::asm::<AssemblerDuplicationOptimizationReducer>(this) as *const u8)
                        .add(size_of::<AssemblerData>())
                        as *const GraphVisitor<
                            DuplicationOptimizationReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                            >,
                        >,
                    (*branch).if_false,
                ),
                (*branch).hint,
            );
            return V::invalid();
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceDuplicationOptimizationReducer>::reduce_input_graph_branch_2(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                ig_index.base,
                branch,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select(this: *mut Self, ig_index: V<Any>, select: *const SelectOp) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerDuplicationOptimizationReducer::input_graph(Self::asm::<
                    AssemblerDuplicationOptimizationReducer,
                >(this)),
                SelectOp::cond(select).base,
            );
            let mut new_cond = V::<Word32>::new();
            if !Self::maybe_duplicate_cond::<
                DuplicationOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                >,
                AssemblerDuplicationOptimizationReducer,
                List1GraphEmitter,
            >(this, cond, SelectOp::cond(select).base, &raw mut new_cond)
            {
                break 'no_change;
            }
            return AssemblerOpInterfaceDuplicationOptimizationReducer::select_2::<Any>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDuplicationOptimizationReducer>(this)),
                ConstOrV::<Word32, u32>::from_v(new_cond),
                GraphVisitor::<
                    DuplicationOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                    >,
                >::map_to_new_graph_v::<Any, false, AssemblerDuplicationOptimizationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDuplicationOptimizationReducer>(this)),
                    SelectOp::vtrue(select),
                    -1,
                ),
                GraphVisitor::<
                    DuplicationOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                    >,
                >::map_to_new_graph_v::<Any, false, AssemblerDuplicationOptimizationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDuplicationOptimizationReducer>(this)),
                    SelectOp::vfalse(select),
                    -1,
                ),
                (*select).rep,
                (*select).hint,
                (*select).implem,
            );
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceDuplicationOptimizationReducer>::reduce_input_graph_select_2(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceDuplicationOptimizationReducer>,
                ig_index.base,
                select,
            ),
        )
    }
}
