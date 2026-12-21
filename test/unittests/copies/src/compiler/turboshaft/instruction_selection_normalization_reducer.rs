// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-normalization-reducer.h

use crate::lib::tuple::tuple_2;
use crate::lib::utility::swap_mut;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, Simd128, Untagged, V, Word, Word32};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOp, ComparisonOpKind, OPERATION_T_OPCODE, Opcode, Simd128BinopOpKind, TaggedBitcastOp,
    TryChangeOp, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{any_of, eq, should_skip_optimization_step};
use crate::src::copies::base::bits::which_power_of_two_isize;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
};
use rt::{Place as _, Ptr, Text as _};

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::is_commutative_with_kind(kind) {
            if !self.is_simple_constant(V::from_v(right)) && self.is_simple_constant(V::from_v(left)) {
                swap_mut(left.p(), right.p());
            } else if !self.is_complex_constant(V::from_v(right)) && self.is_complex_constant(V::from_v(left)) {
                swap_mut(left.p(), right.p());
            }
        }
        if eq(
            kind,
            any_of::<tuple_2<Ptr<WordBinopOpKind>, Ptr<WordBinopOpKind>>>::new(
                Ptr::to(&mut WordBinopOpKind::Add),
                Ptr::to(&mut WordBinopOpKind::Sub),
            ),
        ) && rt::base_after!(
            self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(),
            AssemblerData,
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor
        )
        .matcher()
        .match_integral_zero(V::from_v(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if matches!(kind, WordBinopOpKind::Mul) {
            let mut cst: isize = 0;
            if rt::base_after!(
                self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(),
                AssemblerData,
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor
            )
            .matcher()
            .match_power_of_two_word_constant(V::from_v(right), cst.p(), rep)
                && cst < rep.bit_width() as isize
            {
                return rt::base_after!(
                    self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(),
                    AssemblerData,
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor
                )
                .shift_left(
                    left,
                    <ConstOrV<Word32, u32>>::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        >::reduce_word_binop_4::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        &self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if ComparisonOp::is_commutative(kind) {
            if !self.is_simple_constant(right) && self.is_simple_constant(left) {
                swap_mut(left.p(), right.p());
            } else if !self.is_complex_constant(right) && self.is_complex_constant(left) {
                swap_mut(left.p(), right.p());
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
        >::reduce_comparison_4::<V<Any>, RegisterRepresentation>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop(
        &self,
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
        >::reduce_simd128_binop_2::<V<Simd128>>(self, left, right, kind))
    }

    /// Return true if {index} is a literal ConsantOp.
    #[inline]
    pub unsafe fn is_simple_constant(&self, index: V<Any>) -> bool {
        self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>()
            .get(index.base)
            .is::<{ OPERATION_T_OPCODE as u8 }>()
    }

    /// Return true if {index} is a ConstantOp or a (chain of) Change/Cast/Bitcast
    /// of a ConstantOp. Such an operation is succeptible to be recognized as a
    /// constant by the instruction selector, and as such should rather be on the
    /// right-hande side of commutative binops.
    #[inline]
    pub unsafe fn is_complex_constant(&self, index: V<Any>) -> bool {
        let op = self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>().get(index.base);
        match op.opcode {
            Opcode::Constant => true,
            Opcode::Change => {
                self.is_complex_constant(V::from_v_untagged((*op).cast::<ChangeOp>().input::<Untagged>()))
            }
            Opcode::TaggedBitcast => {
                self.is_complex_constant(V::from_op_index((*op).cast::<TaggedBitcastOp>().input()))
            }
            Opcode::TryChange => self.is_complex_constant(V::from_v_float((*op).cast::<TryChangeOp>().input())),
            _ => false,
        }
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
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::is_commutative_with_kind(kind) {
            if !self.is_simple_constant(V::from_v(right)) && self.is_simple_constant(V::from_v(left)) {
                swap_mut(left.p(), right.p());
            } else if !self.is_complex_constant(V::from_v(right)) && self.is_complex_constant(V::from_v(left)) {
                swap_mut(left.p(), right.p());
            }
        }
        if eq(
            kind,
            any_of::<tuple_2<Ptr<WordBinopOpKind>, Ptr<WordBinopOpKind>>>::new(
                Ptr::to(&mut WordBinopOpKind::Add),
                Ptr::to(&mut WordBinopOpKind::Sub),
            ),
        ) && rt::base_after!(
            self.asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer
        )
        .matcher()
        .match_integral_zero(V::from_v(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if matches!(kind, WordBinopOpKind::Mul) {
            let mut cst: isize = 0;
            if rt::base_after!(
                self.asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer
            )
            .matcher()
            .match_power_of_two_word_constant(V::from_v(right), cst.p(), rep)
                && cst < rep.bit_width() as isize
            {
                return rt::base_after!(
                    self.asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer
                )
                .shift_left(
                    left,
                    <ConstOrV<Word32, u32>>::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::reduce_word_binop_4::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        &self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if ComparisonOp::is_commutative(kind) {
            if !self.is_simple_constant(right) && self.is_simple_constant(left) {
                swap_mut(left.p(), right.p());
            } else if !self.is_complex_constant(right) && self.is_complex_constant(left) {
                swap_mut(left.p(), right.p());
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::reduce_comparison_4::<V<Any>, RegisterRepresentation>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop(
        &self,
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
        >::reduce_simd128_binop_2::<V<Simd128>>(self, left, right, kind))
    }

    #[inline]
    pub unsafe fn is_simple_constant(&self, index: V<Any>) -> bool {
        self.asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>()
            .get(index.base)
            .is::<{ OPERATION_T_OPCODE as u8 }>()
    }

    #[inline]
    pub unsafe fn is_complex_constant(&self, index: V<Any>) -> bool {
        let op = self
            .asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>()
            .get(index.base);
        match op.opcode {
            Opcode::Constant => true,
            Opcode::Change => {
                self.is_complex_constant(V::from_v_untagged((*op).cast::<ChangeOp>().input::<Untagged>()))
            }
            Opcode::TaggedBitcast => {
                self.is_complex_constant(V::from_op_index((*op).cast::<TaggedBitcastOp>().input()))
            }
            Opcode::TryChange => self.is_complex_constant(V::from_v_float((*op).cast::<TryChangeOp>().input())),
            _ => false,
        }
    }
}
