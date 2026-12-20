// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-inference-analysis.h
// What libv8.so has in another form than src/compiler/turboshaft/type_inference_analysis.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

/// This analysis infers types for all operations. It does so by running a
/// fixpoint analysis on the input graph in order to properly type PhiOps. The
/// analysis visits blocks in order and computes operation types using
/// Turboshaft's Typer. For Goto operations, the analysis checks if this is a
/// back edge (the Goto's target is a loop block with an index less than the
/// index of the current block). If this is the case, the analysis revisits the
/// loop block (this is when process_block<true> is called). During this revisit,
/// two things are different to the normal processing of a block:
///
/// 1.) PhiOps are handled specially, which means applying proper
/// widening/narrowing mechanics to accelerate termination while still computing
/// somewhat precise types for Phis. 2.) If the type of any of the loop's Phis
/// grows, we reset the index of unprocessed blocks to the block after the loop
/// header, such that the entire loop body is revisited with the new type
/// information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceAnalysis {
    pub graph: *const Graph,
    pub types: GrowingOpIndexSidetable<Type>,
    pub table: SnapshotTable<Type>,
    pub current_block: *const Block,
    pub op_to_key_mapping: GrowingOpIndexSidetable<optional<SnapshotTableKey<Type, NoKeyData>>>,
    pub block_to_snapshot_mapping: GrowingBlockSidetable<optional<SnapshotTableSnapshot<Type>>>,
    /// {predecessors} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors: ZoneVector<SnapshotTableSnapshot<Type>>,
    pub graph_zone: *mut Zone,
}

impl TypeInferenceAnalysis {
    #[inline]
    pub unsafe fn refine_types_after_branch(
        this: *mut Self,
        branch: *const BranchOp,
        mut new_block: *const Block,
        mut then_branch: bool,
    ) {
        rt::local!(refinements, BranchRefinements);
        {
            rt::temp!(t, function_3<*mut OpIndex, Type>);
            rt::temp!(t_2, function_5<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>>);
            function_3::<*mut OpIndex, Type>::construct_2(
                t.p(),
                TypeInferenceAnalysisRefineTypesAfterBranchClosure_2 { this_: this },
            );
            BranchRefinements::construct(refinements, t.live(), {
                function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>>::construct(
                    t_2.p(),
                    TypeInferenceAnalysisRefineTypesAfterBranchClosure {
                        this_: this,
                        new_block: &raw mut new_block,
                        then_branch: &raw mut then_branch,
                    },
                );
                t_2.live()
            });
        }
        let _refinements = rt::guard(refinements);
        // Inspect branch condition.
        let condition = Graph::get((*this).graph, BranchOp::condition(branch).base);
        BranchRefinements::refine_types(refinements, condition, then_branch, (*this).graph_zone);
    }
}
