// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-normalization-reducer.h

use crate::lib::utility::swap_ref;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterface, Construct, Destroy, EmitProjectionReducer,
    EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, Get,
    GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
    GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    GraphEmitterMaglevAssertTypesReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVWord32, UntaggedUnion, UntaggedUnionFloat32, UntaggedUnionWord32, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOp, ComparisonOpKind, OPERATION_T_OPCODE, Opcode, Operation, Simd128BinopOpKind,
    TaggedBitcastOp, TryChangeOp, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
};
use crate::src::compiler::turboshaft::utils::{any_of, eq, should_skip_optimization_step};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducerDeadCodeEliminationReducer, ValueNumberingReducerMaglevAssertTypesReducer,
};
use crate::src::copies::base::bits::which_power_of_two_isize;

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

impl<T: Copy> InstructionSelectionNormalizationReducer<EmitProjectionReducer<T>> {
    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self)
    where
        T: Construct<U, (), (), (), (), ()>,
    {
        EmitProjectionReducer::<T>::construct::<U, ()>(this as *mut EmitProjectionReducer<T>);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        EmitProjectionReducer::<T>::destroy(this as *mut EmitProjectionReducer<T>);
    }

    #[inline]
    pub unsafe fn asm<U: Copy>(this: *mut Self) -> *mut U {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut U
    }

    /// Return true if {index} is a literal ConsantOp.
    #[inline]
    pub unsafe fn is_simple_constant<U: Copy>(this: *mut Self, index: V<Any>) -> bool
    where
        U: Get,
    {
        Operation::is::<{ OPERATION_T_OPCODE as u8 }>(<U as Get>::get(Self::asm::<U>(this), index.base))
    }

    /// Return true if {index} is a ConstantOp or a (chain of) Change/Cast/Bitcast
    /// of a ConstantOp. Such an operation is succeptible to be recognized as a
    /// constant by the instruction selector, and as such should rather be on the
    /// right-hande side of commutative binops.
    #[inline]
    pub unsafe fn is_complex_constant<U: Copy>(this: *mut Self, index: V<Any>) -> bool
    where
        U: Get,
    {
        let op = <U as Get>::get(Self::asm::<U>(this), index.base);
        match (*op).opcode {
            Opcode::Constant => true,
            Opcode::Change => Self::is_complex_constant::<U>(
                this,
                V::<Any>::from_v_untagged(ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(
                    Operation::cast_const::<ChangeOp>(op),
                )),
            ),
            Opcode::TaggedBitcast => Self::is_complex_constant::<U>(
                this,
                V::<Any>::from_op_index(TaggedBitcastOp::input(Operation::cast_const::<TaggedBitcastOp>(op))),
            ),
            Opcode::TryChange => Self::is_complex_constant::<U>(
                this,
                V::<Any>::from_v_float(TryChangeOp::input(Operation::cast_const::<TryChangeOp>(op))),
            ),
            _ => false,
        }
    }
}

impl<T: Copy, U: Copy> Construct<U, (), (), (), (), ()>
    for InstructionSelectionNormalizationReducer<EmitProjectionReducer<T>>
where
    T: Construct<U, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<T>>::construct::<U>(this)
    }
}

impl<T: Copy> Destroy for InstructionSelectionNormalizationReducer<EmitProjectionReducer<T>>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<T>>::destroy(this)
    }
}

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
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
                AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >(this, V::<Any>::from_v(right))
                && Self::is_simple_constant::<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >(this, V::<Any>::from_v(left))
            {
                swap_ref::<V<UntaggedUnionWord32>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<
                AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >(this, V::<Any>::from_v(right))
                && Self::is_complex_constant::<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >(this, V::<Any>::from_v(left))
            {
                swap_ref::<V<UntaggedUnionWord32>>(&raw mut left, &raw mut right);
            }
        }
        if eq::<WordBinopOpKind>(kind, any_of::<WordBinopOpKind>::new(&WordBinopOpKind::Add, &WordBinopOpKind::Sub))
            && (*AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
            >::matcher(
                &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(
                    this,
                ))
                .base_reducer_stack
                    as *const AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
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
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
            >::matcher(
                &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(
                    this,
                ))
                .base_reducer_stack
                    as *const AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
                    >,
            ))
            .match_power_of_two_word_constant(V::<Any>::from_v(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
                >::shift_left(
                    &raw mut (*Self::asm::<
                        AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                            >,
                        >,
                    left,
                    ConstOrVWord32::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::reduce_word_binop::<V<UntaggedUnionWord32>, EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, ()>(this as *mut UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, left, right, kind, rep))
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
                AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >(this, right)
                && Self::is_simple_constant::<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >(this, left)
            {
                swap_ref::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<
                AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >(this, right)
                && Self::is_complex_constant::<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >(this, left)
            {
                swap_ref::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::from_op_index(UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::reduce_comparison::<V<Any>, RegisterRepresentation, EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, ()>(this as *mut UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, left, right, kind, rep))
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
        V::from_op_index(UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::reduce_simd128_binop::<V<WordWithBits<128>>, EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, (), (), (), (), (), ()>(this as *mut UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, left, right, kind))
    }
}

impl InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>> {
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
            if !Self::is_simple_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this,
                V::<Any>::from_v(right),
            ) && Self::is_simple_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this,
                V::<Any>::from_v(left),
            ) {
                swap_ref::<V<UntaggedUnionWord32>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this,
                V::<Any>::from_v(right),
            ) && Self::is_complex_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this,
                V::<Any>::from_v(left),
            ) {
                swap_ref::<V<UntaggedUnionWord32>>(&raw mut left, &raw mut right);
            }
        }
        if eq::<WordBinopOpKind>(kind, any_of::<WordBinopOpKind>::new(&WordBinopOpKind::Add, &WordBinopOpKind::Sub)) && (*AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::matcher(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *const AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>)).match_integral_zero(V::<Any>::from_v(right)) {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if matches!(kind, WordBinopOpKind::Mul) {
            let mut cst: isize = 0;
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::matcher(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *const AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>)).match_power_of_two_word_constant(V::<Any>::from_v(right), &raw mut cst, rep) && cst < rep.base.base.bit_width() as isize {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::shift_left_dead_code_elimination_reducer(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, left, ConstOrVWord32::new(which_power_of_two_isize(cst) as u32), rep);
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerDeadCodeEliminationReducer>::reduce_word_binop::<
            V<UntaggedUnionWord32>,
            EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerDeadCodeEliminationReducer>,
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
    ) -> V<WordWithBits<32>> {
        if ComparisonOp::is_commutative(kind) {
            if !Self::is_simple_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this, right)
                && Self::is_simple_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this, left)
            {
                swap_ref::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this, right,
            ) && Self::is_complex_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this, left,
            ) {
                swap_ref::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerDeadCodeEliminationReducer>::reduce_comparison::<
            V<Any>,
            RegisterRepresentation,
            EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerDeadCodeEliminationReducer>,
            left,
            right,
            kind,
            rep,
        ))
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
            UniformReducerAdapter::<ValueNumberingReducerDeadCodeEliminationReducer>::reduce_simd128_binop::<
                V<WordWithBits<128>>,
                EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>,
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
                (),
                (),
                (),
                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >(
                this as *mut UniformReducerAdapter<ValueNumberingReducerDeadCodeEliminationReducer>, left, right, kind
            ),
        )
    }
}

impl InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>> {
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
            if !Self::is_simple_constant::<AssemblerMaglevAssertTypesReducer>(this, V::<Any>::from_v(right))
                && Self::is_simple_constant::<AssemblerMaglevAssertTypesReducer>(this, V::<Any>::from_v(left))
            {
                swap_ref::<V<UntaggedUnionWord32>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerMaglevAssertTypesReducer>(this, V::<Any>::from_v(right))
                && Self::is_complex_constant::<AssemblerMaglevAssertTypesReducer>(this, V::<Any>::from_v(left))
            {
                swap_ref::<V<UntaggedUnionWord32>>(&raw mut left, &raw mut right);
            }
        }
        if eq::<WordBinopOpKind>(kind, any_of::<WordBinopOpKind>::new(&WordBinopOpKind::Add, &WordBinopOpKind::Sub))
            && (*AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::matcher(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                    as *const AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
            ))
            .match_integral_zero(V::<Any>::from_v(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if matches!(kind, WordBinopOpKind::Mul) {
            let mut cst: isize = 0;
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::matcher(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                    as *const AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
            ))
            .match_power_of_two_word_constant(V::<Any>::from_v(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::shift_left(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                    left,
                    ConstOrVWord32::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerMaglevAssertTypesReducer>::reduce_word_binop::<
            V<UntaggedUnionWord32>,
            EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>,
            AssemblerMaglevAssertTypesReducer,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerMaglevAssertTypesReducer>,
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
    ) -> V<WordWithBits<32>> {
        if ComparisonOp::is_commutative(kind) {
            if !Self::is_simple_constant::<AssemblerMaglevAssertTypesReducer>(this, right)
                && Self::is_simple_constant::<AssemblerMaglevAssertTypesReducer>(this, left)
            {
                swap_ref::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerMaglevAssertTypesReducer>(this, right)
                && Self::is_complex_constant::<AssemblerMaglevAssertTypesReducer>(this, left)
            {
                swap_ref::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerMaglevAssertTypesReducer>::reduce_comparison::<
            V<Any>,
            RegisterRepresentation,
            EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>,
            AssemblerMaglevAssertTypesReducer,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerMaglevAssertTypesReducer>,
            left,
            right,
            kind,
            rep,
        ))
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
            UniformReducerAdapter::<ValueNumberingReducerMaglevAssertTypesReducer>::reduce_simd128_binop::<
                V<WordWithBits<128>>,
                EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>,
                AssemblerMaglevAssertTypesReducer,
                GraphEmitterMaglevAssertTypesReducer,
                (),
                (),
                (),
                ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
            >(
                this as *mut UniformReducerAdapter<ValueNumberingReducerMaglevAssertTypesReducer>, left, right, kind
            ),
        )
    }
}

pub trait ReduceWordBinop: Sized {
    unsafe fn reduce_word_binop(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32>;
}

impl ReduceWordBinop
    for InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>>
{
    #[inline(always)]
    unsafe fn reduce_word_binop(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>>::reduce_word_binop(this, left, right, kind, rep)
    }
}

impl ReduceWordBinop
    for InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>>
{
    #[inline(always)]
    unsafe fn reduce_word_binop(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>>::reduce_word_binop(this, left, right, kind, rep)
    }
}

pub trait ReduceComparison: Sized {
    unsafe fn reduce_comparison(
        this: *mut Self,
        left: V<Any>,
        right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>>;
}

impl ReduceComparison
    for InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>>
{
    #[inline(always)]
    unsafe fn reduce_comparison(
        this: *mut Self,
        left: V<Any>,
        right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>>::reduce_comparison(this, left, right, kind, rep)
    }
}

impl ReduceComparison
    for InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>>
{
    #[inline(always)]
    unsafe fn reduce_comparison(
        this: *mut Self,
        left: V<Any>,
        right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>>::reduce_comparison(this, left, right, kind, rep)
    }
}

pub trait ReduceSimd128Binop: Sized {
    unsafe fn reduce_simd128_binop(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
        kind: Simd128BinopOpKind,
    ) -> V<WordWithBits<128>>;
}

impl ReduceSimd128Binop
    for InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>>
{
    #[inline(always)]
    unsafe fn reduce_simd128_binop(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
        kind: Simd128BinopOpKind,
    ) -> V<WordWithBits<128>> {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>>::reduce_simd128_binop(this, left, right, kind)
    }
}

impl ReduceSimd128Binop
    for InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>>
{
    #[inline(always)]
    unsafe fn reduce_simd128_binop(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
        kind: Simd128BinopOpKind,
    ) -> V<WordWithBits<128>> {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>>::reduce_simd128_binop(this, left, right, kind)
    }
}
