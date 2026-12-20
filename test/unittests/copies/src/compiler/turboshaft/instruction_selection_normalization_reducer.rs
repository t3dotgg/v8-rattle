// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-normalization-reducer.h

use crate::lib::tuple::tuple_2_2;
use crate::lib::utility::swap_mut;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, Simd128, V, Word, Word32};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ComparisonOp, ComparisonOpKind, Simd128BinopOpKind, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{any_of, eq, should_skip_optimization_step};
use crate::src::copies::base::bits::which_power_of_two_isize;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
};

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::is_commutative_with_kind(kind) {
            if !Self::is_simple_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this,
                V::from_v(right),
            ) && Self::is_simple_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this,
                V::from_v(left),
            ) {
                swap_mut(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this,
                V::from_v(right),
            ) && Self::is_complex_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this,
                V::from_v(left),
            ) {
                swap_mut(&raw mut left, &raw mut right);
            }
        }
        if eq(
            kind,
            any_of::<tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>>::new(
                &WordBinopOpKind::Add,
                &WordBinopOpKind::Sub,
            ),
        ) && (*AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor::matcher(
            (Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        ))
        .match_integral_zero(V::from_v(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if matches!(kind, WordBinopOpKind::Mul) {
            let mut cst: isize = 0;
            if (*AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor::matcher(
                (Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
            ))
            .match_power_of_two_word_constant(V::from_v(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor::shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
                    >(this)),
                    left,
                    ConstOrV::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        >::reduce_word_binop_3::<V<Word>, AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
            >,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if ComparisonOp::is_commutative(kind) {
            if !Self::is_simple_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this, right)
                && Self::is_simple_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this, left)
            {
                swap_mut(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this, right,
            ) && Self::is_complex_constant::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
                this, left,
            ) {
                swap_mut(&raw mut left, &raw mut right);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        >::reduce_comparison_3::<
            V<Any>,
            RegisterRepresentation,
            AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
        >(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
            >,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop(
        this: *mut Self,
        left: V<Simd128>,
        right: V<Simd128>,
        kind: Simd128BinopOpKind,
    ) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        >::reduce_simd128_binop_2::<
            V<Simd128>,
            AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
        >(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
            >,
            left,
            right,
            kind,
        ))
    }
}

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::is_commutative_with_kind(kind) {
            if !Self::is_simple_constant::<
                AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >(this, V::from_v(right))
                && Self::is_simple_constant::<
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                >(this, V::from_v(left))
            {
                swap_mut(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<
                AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >(this, V::from_v(right))
                && Self::is_complex_constant::<
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                >(this, V::from_v(left))
            {
                swap_mut(&raw mut left, &raw mut right);
            }
        }
        if eq(
            kind,
            any_of::<tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>>::new(
                &WordBinopOpKind::Add,
                &WordBinopOpKind::Sub,
            ),
        ) && (*AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::matcher(
            (Self::asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(this)
                as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        ))
        .match_integral_zero(V::from_v(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if matches!(kind, WordBinopOpKind::Mul) {
            let mut cst: isize = 0;
            if (*AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::matcher((Self::asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(this) as *const u8).add(size_of::<AssemblerData>()) as *const AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer)).match_power_of_two_word_constant(V::from_v(right), &raw mut cst, rep) && cst < rep.base.base.bit_width() as isize {
                return AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::shift_left(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(this)), left, ConstOrV::new(which_power_of_two_isize(cst) as u32), rep);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::reduce_word_binop_3::<
            V<Word>,
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if ComparisonOp::is_commutative(kind) {
            if !Self::is_simple_constant::<
                AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >(this, right)
                && Self::is_simple_constant::<
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                >(this, left)
            {
                swap_mut(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<
                AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >(this, right)
                && Self::is_complex_constant::<
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                >(this, left)
            {
                swap_mut(&raw mut left, &raw mut right);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::reduce_comparison_3::<
            V<Any>,
            RegisterRepresentation,
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop(
        this: *mut Self,
        left: V<Simd128>,
        right: V<Simd128>,
        kind: Simd128BinopOpKind,
    ) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::reduce_simd128_binop_2::<
            V<Simd128>,
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >,
            left,
            right,
            kind,
        ))
    }
}
