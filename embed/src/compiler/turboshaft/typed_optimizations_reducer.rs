// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typed-optimizations-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/typed_optimizations_reducer.rs, or alone.

use super::*;

impl TypedOptimizationsReducer {
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: OpIndex, operation: *const BranchOp) -> OpIndex {
        if !should_skip_optimization_step() {
            let mut condition_type = Self::get_type(this, BranchOp::condition(operation).base);
            if !Type::is_invalid(&raw const condition_type) {
                if Type::is_none(&raw const condition_type) {
                    AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    );
                    return OpIndex::invalid();
                }
                condition_type = Typer::truncate_word32_input(
                    &raw const condition_type,
                    true,
                    AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
                )
                .base;
                let mut c = Word32Type::try_get_constant(Type::as_word32(&raw const condition_type));
                if c.to_bool() {
                    let goto_target: *mut Block = if *optional::<u32>::deref_mut(&raw mut c) == 0 {
                        (*operation).if_false
                    } else {
                        (*operation).if_true
                    };
                    AssemblerOpInterfaceTypedOptimizationsReducer::goto::<
                        Self,
                        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        GraphVisitor::<Self>::map_to_new_graph(
                            (Self::asm(this) as *const u8).add(size_of::<AssemblerData>()) as *const GraphVisitor<Self>,
                            goto_target,
                        ),
                    );
                    return OpIndex::invalid();
                }
            }
        }
        UniformReducerAdapter::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_branch_typed_optimizations_reducer(
            this as *mut UniformReducerAdapter<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >,
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterfaceTypedOptimizationsReducer::unreachable_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                return OpIndex::invalid();
            } else if !Type::is_invalid(&raw const type_) {
                // See if we can replace the operation by a constant.
                let constant = Self::try_assemble_constant_for_type(this, &raw const type_);
                if constant.valid() {
                    return constant;
                }
            }
        }
        // Otherwise just continue with reduction.
        ReduceGotoContinuation::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_input_graph_typed_optimizations_reducer::<
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            (),
            (),
            (),
        >(
            &mut ReduceGotoContinuation::<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            >::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            ),
            ig_index,
            operation,
        )
    }
}

impl<Op: Copy, Continuation: Copy>
    ReduceInputGraphOperation<
        Op,
        Continuation,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for TypedOptimizationsReducer
where
    Continuation: ReduceInputGraph<
            Op,
            UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        > + New<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const Op) -> OpIndex {
        TypedOptimizationsReducer::reduce_input_graph_operation::<Op, Continuation>(this, ig_index, operation)
    }
}
