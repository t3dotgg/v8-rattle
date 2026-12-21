// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-normalization-reducer.h

use crate::lib::tuple::tuple_2;
use crate::lib::utility::swap_mut;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceMaglevAssertTypesReducer, Construct, Destroy, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::{ReduceComparisonWithLeft_2, ReduceSimd128Binop, ReduceWordBinop_2};
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, Simd128, Untagged, V, Word, Word32};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOp, ComparisonOpKind, OPERATION_T_OPCODE, Opcode, Simd128BinopOpKind, TaggedBitcastOp,
    TryChangeOp, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceComparisonWithLeft, ReduceSimd128BinopWithLeft, ReduceWordBinopWithLeft, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::utils::{any_of, eq, should_skip_optimization_step};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::copies::base::bits::which_power_of_two_isize;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor;
use rt::{Place as _, Ptr, Text as _};

// InstructionSelectionNormalizationReducer performs some normalization of the
// graph in order to simplify Instruction Selection. It should run only once,
// right before Instruction Selection. The normalizations currently performed
// are:
//
//  * Making sure that Constants are on the right-hand side of commutative
//    binary operations.
//
//  * Replacing multiplications by small powers of 2 with shifts.
//
//  * Folding additions and subtractions of 0.
//
//  * Splitting widening SIMD loads into 64-bit zero-extending loads and
//    low-half extensions on ARM64.
//
//  * Decomposing SIMD dot products of widening extensions into ExtMul
//    operations and pairwise adds.
//
//  * Combining SIMD multiply + pairwise add patterns into ARM64 dot products.
//
//  * Canonicalizing SIMD multiplications of matching widening extensions into
//    ExtMul operations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelectionNormalizationReducer<Next> {
    pub base: Next,
}

rt::derives!([Next: Copy] InstructionSelectionNormalizationReducer<Next>, base: Next);

impl<T: Copy> InstructionSelectionNormalizationReducer<EmitProjectionReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        UniformReducerAdapter<T>: Construct,
    {
        EmitProjectionReducer::<T>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        UniformReducerAdapter<T>: Destroy,
    {
        EmitProjectionReducer::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn asm<U: Copy>(&self) -> Ptr<U> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }
}

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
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
            self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer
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
                self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer
            )
            .matcher()
            .match_power_of_two_word_constant(V::from_v(right), cst.p(), rep)
                && cst < rep.bit_width() as isize
            {
                return rt::base_after!(
                    self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer
                )
                .shift_left(
                    left,
                    <ConstOrV<Word32, u32>>::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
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
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_comparison::<V<Any>, RegisterRepresentation>(self, left, right, kind, rep))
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
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_simd128_binop::<V<Simd128>>(self, left, right, kind))
    }

    /// Return true if {index} is a literal ConsantOp.
    #[inline]
    pub unsafe fn is_simple_constant(&self, index: V<Any>) -> bool {
        self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
            .get(index.base)
            .is::<{ OPERATION_T_OPCODE as u8 }>()
    }

    /// Return true if {index} is a ConstantOp or a (chain of) Change/Cast/Bitcast
    /// of a ConstantOp. Such an operation is succeptible to be recognized as a
    /// constant by the instruction selector, and as such should rather be on the
    /// right-hande side of commutative binops.
    #[inline]
    pub unsafe fn is_complex_constant(&self, index: V<Any>) -> bool {
        let op = self
            .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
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

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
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
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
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
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .matcher()
            .match_power_of_two_word_constant(V::from_v(right), cst.p(), rep)
                && cst < rep.bit_width() as isize
            {
                return rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .shift_left(
                    left,
                    <ConstOrV<Word32, u32>>::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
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
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_comparison::<V<Any>, RegisterRepresentation>(self, left, right, kind, rep))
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
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_simd128_binop::<V<Simd128>>(self, left, right, kind))
    }

    #[inline]
    pub unsafe fn is_simple_constant(&self, index: V<Any>) -> bool {
        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
            .get(index.base)
            .is::<{ OPERATION_T_OPCODE as u8 }>()
    }

    #[inline]
    pub unsafe fn is_complex_constant(&self, index: V<Any>) -> bool {
        let op = self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().get(index.base);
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
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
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
            self.asm::<AssemblerMaglevAssertTypesReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMaglevAssertTypesReducer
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
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMaglevAssertTypesReducer
            )
            .matcher()
            .match_power_of_two_word_constant(V::from_v(right), cst.p(), rep)
                && cst < rep.bit_width() as isize
            {
                return rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .shift_left(
                    left,
                    <ConstOrV<Word32, u32>>::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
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
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_comparison::<V<Any>, RegisterRepresentation>(self, left, right, kind, rep))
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
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_simd128_binop::<V<Simd128>>(self, left, right, kind))
    }

    #[inline]
    pub unsafe fn is_simple_constant(&self, index: V<Any>) -> bool {
        self.asm::<AssemblerMaglevAssertTypesReducer>().get(index.base).is::<{ OPERATION_T_OPCODE as u8 }>()
    }

    #[inline]
    pub unsafe fn is_complex_constant(&self, index: V<Any>) -> bool {
        let op = self.asm::<AssemblerMaglevAssertTypesReducer>().get(index.base);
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

#[cfg(feature = "unittests")]
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>> as ReduceWordBinop_2: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>> as ReduceWordBinop_2: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>> as ReduceWordBinopWithLeft: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>> as ReduceWordBinopWithLeft: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
#[cfg(feature = "unittests")]
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>> as ReduceComparisonWithLeft_2: reduce_comparison(&self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>> as ReduceComparisonWithLeft_2: reduce_comparison(&self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>> as ReduceComparisonWithLeft: reduce_comparison(&self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>> as ReduceComparisonWithLeft: reduce_comparison(&self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison);
#[cfg(feature = "unittests")]
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>> as ReduceSimd128Binop: reduce_simd128_binop(&self, left: V<Simd128>, right: V<Simd128>, kind: Simd128BinopOpKind) -> V<Simd128> = Self::reduce_simd128_binop);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>> as ReduceSimd128Binop: reduce_simd128_binop(&self, left: V<Simd128>, right: V<Simd128>, kind: Simd128BinopOpKind) -> V<Simd128> = Self::reduce_simd128_binop);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>> as ReduceSimd128BinopWithLeft: reduce_simd128_binop(&self, left: V<Simd128>, right: V<Simd128>, kind: Simd128BinopOpKind) -> V<Simd128> = Self::reduce_simd128_binop);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>> as ReduceSimd128BinopWithLeft: reduce_simd128_binop(&self, left: V<Simd128>, right: V<Simd128>, kind: Simd128BinopOpKind) -> V<Simd128> = Self::reduce_simd128_binop);
