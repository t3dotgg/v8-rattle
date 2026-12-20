// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typed-optimizations-reducer.h

use crate::lib::optional::optional;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerTypedOptimizationsReducer, Construct, Destroy,
    EmitProjectionReducerTypedOptimizationsReducer, GraphEmitterTypedOptimizationsReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::assert_types_reducer::ReduceInputGraphOperation;
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::BranchOp;
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer;
use crate::src::compiler::turboshaft::typer::Typer;
use crate::src::compiler::turboshaft::types::{FloatType, Type, TypeKind, WordType};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{New, ReduceInputGraph, UniformReducerAdapter};
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationsReducer {
    pub base: UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>,
}

impl TypedOptimizationsReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>::construct::<
            AssemblerTypedOptimizationsReducer,
            AssemblerTypedOptimizationsReducer,
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>::destroy(
            this as *mut UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerTypedOptimizationsReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerTypedOptimizationsReducer
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: OpIndex, operation: *const BranchOp) -> OpIndex {
        if !should_skip_optimization_step() {
            let mut condition_type = Self::get_type(this, BranchOp::condition(operation).base);
            if !Type::is_invalid(&raw const condition_type) {
                if Type::is_none(&raw const condition_type) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::unreachable(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>,
                    );
                    return OpIndex::invalid();
                }
                condition_type = Typer::truncate_word32_input(
                    &raw const condition_type,
                    true,
                    AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
                )
                .base;
                let mut c = WordType::<32>::try_get_constant::<u32>(Type::as_word32(&raw const condition_type));
                if c.to_bool() {
                    let goto_target: *mut Block = if *optional::<u32>::deref_mut(&raw mut c) == 0 {
                        (*operation).if_false
                    } else {
                        (*operation).if_true
                    };
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::goto(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>,
                        GraphVisitor::<Self>::map_to_new_graph(
                            &raw const (*Self::asm(this)).base_reducer_stack,
                            goto_target,
                        ),
                    );
                    return OpIndex::invalid();
                }
            }
        }
        UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>::reduce_input_graph_branch_2::<Self, (), 0>(this as *mut UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation<Op: Copy, Continuation: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Op,
    ) -> OpIndex
    where
        Continuation: ReduceInputGraph<Op, (), (), (), (), (), ()>
            + New<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>,
    {
        if !should_skip_optimization_step() {
            let type_ = Self::get_type(this, ig_index);
            if Type::is_none(&raw const type_) {
                // This operation is dead. Remove it.
                AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::unreachable(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>,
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
        <Continuation as ReduceInputGraph<Op, (), (), (), (), (), ()>>::reduce_input_graph(
            &mut <Continuation as New<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>>::new(
                this as *mut TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>,
            ),
            ig_index,
            operation,
        )
    }

    /// If {type} is a single value that can be respresented by a constant, this
    /// function returns the index for a corresponding ConstantOp. It returns
    /// OpIndex::invalid otherwise.
    #[inline]
    pub unsafe fn try_assemble_constant_for_type(this: *mut Self, type_: *const Type) -> OpIndex {
        match Type::kind(type_) {
            TypeKind::Word32 => {
                let w32 = *Type::as_word32(type_);
                let mut c = WordType::<32>::try_get_constant::<u32>(&raw const w32);
                if c.to_bool() {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::word32_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>, *optional::<u32>::deref_mut(&raw mut c)).base;
                }
            }
            TypeKind::Word64 => {
                let w64 = *Type::as_word64(type_);
                let mut c = WordType::<64>::try_get_constant::<usize>(&raw const w64);
                if c.to_bool() {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::word64_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>, *optional::<usize>::deref_mut(&raw mut c)).base;
                }
            }
            TypeKind::Float32 => 'switch: {
                let f32_ = *Type::as_float32(type_);
                if FloatType::<32>::has_nan(&raw const f32_) {
                    // In the presence of hole and undefined nans, we cannot replace this
                    // without knowing the bit pattern.
                    break 'switch;
                } else if FloatType::<32>::is_only_minus_zero(&raw const f32_) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::float32_constant_f32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>, -0.0).base;
                } else {
                    let mut c = FloatType::<32>::try_get_constant::<f32>(&raw const f32_);
                    if c.to_bool() {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::float32_constant_f32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>, *optional::<f32>::deref_mut(&raw mut c)).base;
                    }
                }
            }
            TypeKind::Float64 => 'switch: {
                let f64_ = *Type::as_float64(type_);
                if FloatType::<64>::has_nan(&raw const f64_) {
                    // In the presence of hole and undefined nans, we cannot replace this
                    // without knowing the bit pattern.
                    break 'switch;
                } else if FloatType::<64>::is_only_minus_zero(&raw const f64_) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>, -0.0).base;
                } else {
                    let mut c = FloatType::<64>::try_get_constant::<f64>(&raw const f64_);
                    if c.to_bool() {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterTypedOptimizationsReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>, *optional::<f64>::deref_mut(&raw mut c)).base;
                    }
                }
            }
            _ => {}
        }
        OpIndex::invalid()
    }

    #[inline]
    pub unsafe fn get_type(this: *mut Self, index: OpIndex) -> Type {
        // Typed optimizations use the types of the input graph.
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::get_input_graph_type(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>,
            index,
        )
    }
}

impl Construct<(), (), (), (), (), ()> for TypedOptimizationsReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { TypedOptimizationsReducer::construct(this) }
}

impl Destroy for TypedOptimizationsReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TypedOptimizationsReducer::destroy(this) }
}

impl<Op: Copy, Continuation: Copy>
    ReduceInputGraphOperation<Op, Continuation, (), 0, (), (), (), (), (), (), (), (), ()> for TypedOptimizationsReducer
where
    Continuation: ReduceInputGraph<Op, (), (), (), (), (), ()>
        + New<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const Op) -> OpIndex {
        TypedOptimizationsReducer::reduce_input_graph_operation::<Op, Continuation>(this, ig_index, operation)
    }
}
