// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-normalization-reducer.h

use crate::lib::utility::swap_ref;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
    EmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor,
    GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{Any, ConstOrVWord32, UntaggedUnionWord32, V, WordWithBits};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ComparisonOp, ComparisonOpKind, Simd128BinopOpKind, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor,
    UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
};
use crate::src::compiler::turboshaft::utils::{any_of, eq, should_skip_optimization_step};
use crate::src::copies::base::bits::which_power_of_two_isize;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
};

impl
    InstructionSelectionNormalizationReducer<EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor>
{
    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        mut left: V<UntaggedUnionWord32>,
        mut right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        // Putting constant on the right side.
        if WordBinopOp::is_commutative_with_kind(kind) {
            if !Self::is_simple_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this,
                V::<Any>::from_v(right),
            ) && Self::is_simple_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this,
                V::<Any>::from_v(left),
            ) {
                swap_ref::<V<UntaggedUnionWord32>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this,
                V::<Any>::from_v(right),
            ) && Self::is_complex_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this,
                V::<Any>::from_v(left),
            ) {
                swap_ref::<V<UntaggedUnionWord32>>(&raw mut left, &raw mut right);
            }
        }
        if eq::<WordBinopOpKind>(kind, any_of::<WordBinopOpKind>::new(&WordBinopOpKind::Add, &WordBinopOpKind::Sub)) && (*AssemblerOpInterface::<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>>::matcher(&raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this)).base_reducer_stack as *const AssemblerOpInterface<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>>)).match_integral_zero(V::<Any>::from_v(right)) {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if matches!(kind, WordBinopOpKind::Mul) {
            let mut cst: isize = 0;
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>>::matcher(&raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this)).base_reducer_stack as *const AssemblerOpInterface<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>>)).match_power_of_two_word_constant(V::<Any>::from_v(right), &raw mut cst, rep) && cst < rep.base.base.bit_width() as isize {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>>::shift_left(&raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerGraphVisitor>>, left, ConstOrVWord32::new(which_power_of_two_isize(cst) as u32), rep);
            }
        }
        V::from_op_index(
            UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor::reduce_word_binop_3::<
                V<UntaggedUnionWord32>,
            >(
                this as *mut UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor,
                left,
                right,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if ComparisonOp::is_commutative(kind) {
            if !Self::is_simple_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this, right)
                && Self::is_simple_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this, left)
            {
                swap_ref::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this, right,
            ) && Self::is_complex_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this, left,
            ) {
                swap_ref::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::from_op_index(
            UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor::reduce_comparison_3::<
                V<Any>,
                RegisterRepresentation,
            >(
                this as *mut UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor,
                left,
                right,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
        kind: Simd128BinopOpKind,
    ) -> V<WordWithBits<128>> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
        }
        V::from_op_index(
            UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor::reduce_simd128_binop_simd128(
                this as *mut UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor,
                left,
                right,
                kind,
            ),
        )
    }
}

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    >
{
    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        mut left: V<UntaggedUnionWord32>,
        mut right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        // Putting constant on the right side.
        if WordBinopOp::is_commutative_with_kind(kind) {
            if !Self::is_simple_constant::<
                AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >(this, V::<Any>::from_v(right))
                && Self::is_simple_constant::<
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                >(this, V::<Any>::from_v(left))
            {
                swap_ref::<V<UntaggedUnionWord32>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<
                AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >(this, V::<Any>::from_v(right))
                && Self::is_complex_constant::<
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                >(this, V::<Any>::from_v(left))
            {
                swap_ref::<V<UntaggedUnionWord32>>(&raw mut left, &raw mut right);
            }
        }
        if eq::<WordBinopOpKind>(kind, any_of::<WordBinopOpKind>::new(&WordBinopOpKind::Add, &WordBinopOpKind::Sub))
            && (*AssemblerOpInterface::<
                ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
            >::matcher(
                &raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(
                    this,
                ))
                .base_reducer_stack
                    as *const AssemblerOpInterface<
                        ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                    >,
            ))
            .match_integral_zero(V::<Any>::from_v(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if matches!(kind, WordBinopOpKind::Mul) {
            let mut cst: isize = 0;
            if (*AssemblerOpInterface::<
                ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
            >::matcher(
                &raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(
                    this,
                ))
                .base_reducer_stack
                    as *const AssemblerOpInterface<
                        ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                    >,
            ))
            .match_power_of_two_word_constant(V::<Any>::from_v(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::shift_left(
                    &raw mut (*Self::asm::<
                        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                    >(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    left,
                    ConstOrVWord32::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::reduce_word_binop_3::<V<UntaggedUnionWord32>>(this as *mut UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if ComparisonOp::is_commutative(kind) {
            if !Self::is_simple_constant::<
                AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >(this, right)
                && Self::is_simple_constant::<
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                >(this, left)
            {
                swap_ref::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<
                AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >(this, right)
                && Self::is_complex_constant::<
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                >(this, left)
            {
                swap_ref::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::from_op_index(UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::reduce_comparison_3::<V<Any>, RegisterRepresentation>(this as *mut UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
        kind: Simd128BinopOpKind,
    ) -> V<WordWithBits<128>> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
        }
        V::from_op_index(UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::reduce_simd128_binop_simd128(this as *mut UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, left, right, kind))
    }
}
