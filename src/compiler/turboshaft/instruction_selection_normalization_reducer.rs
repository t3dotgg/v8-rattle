// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-normalization-reducer.h

use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::tuple::__Cr___tuple_impl_babb9;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_81c9, Assembler_GraphVisitor_e513,
    EmitProjectionReducer, EmitProjectionReducer_1d91, GraphEmitter, GraphEmitter_002e, GraphEmitter_2ebf,
    GraphEmitter_e6c1, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::index::{Any, ConstOrV_Word32_u32, Float, UntaggedUnion, V, Word, WordWithBits};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOp, ComparisonOp_Kind, Operation, Simd128BinopOp_Kind, TaggedBitcastOp, TryChangeOp,
    WordBinopOp, WordBinopOp_Kind, opcode, opcode_, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{UniformReducerAdapter, UniformReducerAdapter_3421};
use crate::src::compiler::turboshaft::utils::{ShouldSkipOptimizationStep, op_eq, turboshaft_any_of_2aecf};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer, ValueNumberingReducer_584f, ValueNumberingReducer_5f26,
};
use crate::src::copies::base::bits::WhichPowerOfTwo_isize;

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

impl<T: Copy, U: Copy>
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
{
    #[inline]
    pub unsafe fn turboshaft_dtor_bc2c9(this: *mut Self) {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>);
    }
}

impl InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91> {
    #[inline]
    pub unsafe fn turboshaft_ctor_5a995(this: *mut Self) {
        EmitProjectionReducer_1d91::turboshaft_ctor_9f9fe(this as *mut EmitProjectionReducer_1d91);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_6d9e5(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::IsCommutative(kind) {
            if !Self::turboshaft_IsSimpleConstant_V_Any_e2e53(this, V::<Any>::new_T::<Word>(right))
                && Self::turboshaft_IsSimpleConstant_V_Any_e2e53(this, V::<Any>::new_T::<Word>(left))
            {
                __Cr_swap_T_T_41_4e003::<V<Word>>(&raw mut left, &raw mut right);
            } else if !Self::turboshaft_IsComplexConstant_V_Any_84ac4(this, V::<Any>::new_T::<Word>(right))
                && Self::turboshaft_IsComplexConstant_V_Any_84ac4(this, V::<Any>::new_T::<Word>(left))
            {
                __Cr_swap_T_T_41_4e003::<V<Word>>(&raw mut left, &raw mut right);
            }
        }
        if op_eq(
            kind,
            turboshaft_any_of_2aecf::<u8, __Cr___tuple_impl_babb9>::new_Kind_ref(
                &word_binop_op_kind::kAdd,
                &word_binop_op_kind::kSub,
            ),
        ) && (*AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::matcher(
            &raw const (*Self::Asm::<Assembler_GraphVisitor_e513>(this))
                .base_GraphVisitor_0378
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        ))
        .MatchIntegralZero(V::<Any>::new_T::<Word>(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if kind == word_binop_op_kind::kMul {
            let mut cst: isize = 0;
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::matcher(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_e513>(this))
                    .base_GraphVisitor_0378
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ))
            .MatchPowerOfTwoWordConstant(V::<Any>::new_T::<Word>(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_ShiftLeft_V_Word_ConstOrV_Word32_u32_WordRepresentation_5e51a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(WhichPowerOfTwo_isize(cst) as u32), rep);
            }
        }
        V::<Word>::new_OpIndex(UniformReducerAdapter_3421::ReduceWordBinop_V_Word_V_Word_4ebd(
            this as *mut UniformReducerAdapter_3421,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceComparison_V_Any_V_Any_Kind_RegisterRepresentation_1180e(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if ComparisonOp::IsCommutative(kind) {
            if !Self::turboshaft_IsSimpleConstant_V_Any_e2e53(this, right)
                && Self::turboshaft_IsSimpleConstant_V_Any_e2e53(this, left)
            {
                __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::turboshaft_IsComplexConstant_V_Any_84ac4(this, right)
                && Self::turboshaft_IsComplexConstant_V_Any_84ac4(this, left)
            {
                __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(UniformReducerAdapter_3421::ReduceComparison_V_Any_V_Any_Kind_bce5(
            this as *mut UniformReducerAdapter_3421,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Binop_V_Simd128_V_Simd128_Kind_59143(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
        kind: Simd128BinopOp_Kind,
    ) -> V<WordWithBits<128>> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
        }
        V::<WordWithBits<128>>::new_OpIndex(UniformReducerAdapter_3421::turboshaft_ReduceSimd128Binop_V_Simd128_V_Simd128_Kind_V_Simd128_V_Simd128_Kind_147_2ea9f(this as *mut UniformReducerAdapter_3421, left, right, kind))
    }

    /// Return true if {index} is a literal ConsantOp.
    #[inline]
    pub unsafe fn turboshaft_IsSimpleConstant_V_Any_e2e53(this: *mut Self, index: V<Any>) -> bool {
        Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_GraphVisitor_e513::Get(
            Self::Asm::<Assembler_GraphVisitor_e513>(this),
            index.base,
        ))
    }

    /// Return true if {index} is a ConstantOp or a (chain of) Change/Cast/Bitcast
    /// of a ConstantOp. Such an operation is succeptible to be recognized as a
    /// constant by the instruction selector, and as such should rather be on the
    /// right-hande side of commutative binops.
    #[inline]
    pub unsafe fn turboshaft_IsComplexConstant_V_Any_84ac4(this: *mut Self, index: V<Any>) -> bool {
        let op = Assembler_GraphVisitor_e513::Get(Self::Asm::<Assembler_GraphVisitor_e513>(this), index.base);
        match (*op).opcode {
            opcode::kConstant => true,
            opcode::kChange => Self::turboshaft_IsComplexConstant_V_Any_84ac4(
                this,
                V::<Any>::new_T::<UntaggedUnion<Word, Float>>(ChangeOp::input::<UntaggedUnion<Word, Float>>(
                    Operation::Cast_const::<ChangeOp>(op),
                )),
            ),
            opcode::kTaggedBitcast => Self::turboshaft_IsComplexConstant_V_Any_84ac4(
                this,
                V::<Any>::new_OpIndex(TaggedBitcastOp::input(Operation::Cast_const::<TaggedBitcastOp>(op))),
            ),
            opcode::kTryChange => Self::turboshaft_IsComplexConstant_V_Any_84ac4(
                this,
                V::<Any>::new_T::<Float>(TryChangeOp::input(Operation::Cast_const::<TryChangeOp>(op))),
            ),
            _ => false,
        }
    }
}

impl InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer_584f>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_0d76e(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_584f>::turboshaft_ctor_a7a30(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_584f>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_44212(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::IsCommutative(kind) {
            if !Self::turboshaft_IsSimpleConstant_V_Any_838e4(this, V::<Any>::new_T::<Word>(right))
                && Self::turboshaft_IsSimpleConstant_V_Any_838e4(this, V::<Any>::new_T::<Word>(left))
            {
                __Cr_swap_T_T_41_4e003::<V<Word>>(&raw mut left, &raw mut right);
            } else if !Self::turboshaft_IsComplexConstant_V_Any_d9cba(this, V::<Any>::new_T::<Word>(right))
                && Self::turboshaft_IsComplexConstant_V_Any_d9cba(this, V::<Any>::new_T::<Word>(left))
            {
                __Cr_swap_T_T_41_4e003::<V<Word>>(&raw mut left, &raw mut right);
            }
        }
        if op_eq(
            kind,
            turboshaft_any_of_2aecf::<u8, __Cr___tuple_impl_babb9>::new_Kind_ref(
                &word_binop_op_kind::kAdd,
                &word_binop_op_kind::kSub,
            ),
        ) && (*AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::matcher(
            &raw const (*Self::Asm::<Assembler_GraphVisitor_81c9>(this))
                .base_GraphVisitor_0735
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        ))
        .MatchIntegralZero(V::<Any>::new_T::<Word>(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if kind == word_binop_op_kind::kMul {
            let mut cst: isize = 0;
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::matcher(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_81c9>(this))
                    .base_GraphVisitor_0735
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ))
            .MatchPowerOfTwoWordConstant(V::<Any>::new_T::<Word>(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ShiftLeft_V_Word_ConstOrV_Word32_u32_WordRepresentation_76639(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(WhichPowerOfTwo_isize(cst) as u32), rep);
            }
        }
        V::<Word>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_584f>::ReduceWordBinop_V_Word_V_Word_b513(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_584f>,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceComparison_V_Any_V_Any_Kind_RegisterRepresentation_dbb8e(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if ComparisonOp::IsCommutative(kind) {
            if !Self::turboshaft_IsSimpleConstant_V_Any_838e4(this, right)
                && Self::turboshaft_IsSimpleConstant_V_Any_838e4(this, left)
            {
                __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::turboshaft_IsComplexConstant_V_Any_d9cba(this, right)
                && Self::turboshaft_IsComplexConstant_V_Any_d9cba(this, left)
            {
                __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(
            UniformReducerAdapter::<ValueNumberingReducer_584f>::ReduceComparison_V_Any_V_Any_Kind_4fa8(
                this as *mut UniformReducerAdapter<ValueNumberingReducer_584f>,
                left,
                right,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Binop_V_Simd128_V_Simd128_Kind_fba03(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
        kind: Simd128BinopOp_Kind,
    ) -> V<WordWithBits<128>> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
        }
        V::<WordWithBits<128>>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_584f>::turboshaft_ReduceSimd128Binop_V_Simd128_V_Simd128_Kind_V_Simd128_V_Simd128_Kind_147_95d4e(this as *mut UniformReducerAdapter<ValueNumberingReducer_584f>, left, right, kind))
    }

    #[inline]
    pub unsafe fn turboshaft_IsSimpleConstant_V_Any_838e4(this: *mut Self, index: V<Any>) -> bool {
        Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_GraphVisitor_81c9::Get(
            Self::Asm::<Assembler_GraphVisitor_81c9>(this),
            index.base,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_IsComplexConstant_V_Any_d9cba(this: *mut Self, index: V<Any>) -> bool {
        let op = Assembler_GraphVisitor_81c9::Get(Self::Asm::<Assembler_GraphVisitor_81c9>(this), index.base);
        match (*op).opcode {
            opcode::kConstant => true,
            opcode::kChange => Self::turboshaft_IsComplexConstant_V_Any_d9cba(
                this,
                V::<Any>::new_T::<UntaggedUnion<Word, Float>>(ChangeOp::input::<UntaggedUnion<Word, Float>>(
                    Operation::Cast_const::<ChangeOp>(op),
                )),
            ),
            opcode::kTaggedBitcast => Self::turboshaft_IsComplexConstant_V_Any_d9cba(
                this,
                V::<Any>::new_OpIndex(TaggedBitcastOp::input(Operation::Cast_const::<TaggedBitcastOp>(op))),
            ),
            opcode::kTryChange => Self::turboshaft_IsComplexConstant_V_Any_d9cba(
                this,
                V::<Any>::new_T::<Float>(TryChangeOp::input(Operation::Cast_const::<TryChangeOp>(op))),
            ),
            _ => false,
        }
    }
}

impl<T: Copy, U: Copy>
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn turboshaft_dtor_506fb(this: *mut Self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::turboshaft_dtor_73c71(
            this as *mut EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        );
    }
}

impl InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer_5f26>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_043b0(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_5f26>::turboshaft_ctor_234cb(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_5f26>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_5d2d3(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::IsCommutative(kind) {
            if !Self::turboshaft_IsSimpleConstant_V_Any_879d3(this, V::<Any>::new_T::<Word>(right))
                && Self::turboshaft_IsSimpleConstant_V_Any_879d3(this, V::<Any>::new_T::<Word>(left))
            {
                __Cr_swap_T_T_41_4e003::<V<Word>>(&raw mut left, &raw mut right);
            } else if !Self::turboshaft_IsComplexConstant_V_Any_9a65a(this, V::<Any>::new_T::<Word>(right))
                && Self::turboshaft_IsComplexConstant_V_Any_9a65a(this, V::<Any>::new_T::<Word>(left))
            {
                __Cr_swap_T_T_41_4e003::<V<Word>>(&raw mut left, &raw mut right);
            }
        }
        if op_eq(
            kind,
            turboshaft_any_of_2aecf::<u8, __Cr___tuple_impl_babb9>::new_Kind_ref(
                &word_binop_op_kind::kAdd,
                &word_binop_op_kind::kSub,
            ),
        ) && (*AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::matcher(
            &raw const (*Self::Asm::<Assembler_GraphVisitor_46d9>(this))
                .base_GraphVisitor_d752
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        ))
        .MatchIntegralZero(V::<Any>::new_T::<Word>(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if kind == word_binop_op_kind::kMul {
            let mut cst: isize = 0;
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::matcher(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_46d9>(this))
                    .base_GraphVisitor_d752
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ))
            .MatchPowerOfTwoWordConstant(V::<Any>::new_T::<Word>(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ShiftLeft_V_Word_ConstOrV_Word32_u32_WordRepresentation_0a0b2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(WhichPowerOfTwo_isize(cst) as u32), rep);
            }
        }
        V::<Word>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_5f26>::ReduceWordBinop_V_Word_V_Word_a997(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceComparison_V_Any_V_Any_Kind_RegisterRepresentation_d94f9(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if ComparisonOp::IsCommutative(kind) {
            if !Self::turboshaft_IsSimpleConstant_V_Any_879d3(this, right)
                && Self::turboshaft_IsSimpleConstant_V_Any_879d3(this, left)
            {
                __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::turboshaft_IsComplexConstant_V_Any_9a65a(this, right)
                && Self::turboshaft_IsComplexConstant_V_Any_9a65a(this, left)
            {
                __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(
            UniformReducerAdapter::<ValueNumberingReducer_5f26>::ReduceComparison_V_Any_V_Any_Kind_9d29(
                this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>,
                left,
                right,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Binop_V_Simd128_V_Simd128_Kind_d0e6c(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
        kind: Simd128BinopOp_Kind,
    ) -> V<WordWithBits<128>> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
        }
        V::<WordWithBits<128>>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_5f26>::turboshaft_ReduceSimd128Binop_V_Simd128_V_Simd128_Kind_V_Simd128_V_Simd128_Kind_147_b0931(this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>, left, right, kind))
    }

    #[inline]
    pub unsafe fn turboshaft_IsSimpleConstant_V_Any_879d3(this: *mut Self, index: V<Any>) -> bool {
        Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_GraphVisitor_46d9::Get(
            Self::Asm::<Assembler_GraphVisitor_46d9>(this),
            index.base,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_IsComplexConstant_V_Any_9a65a(this: *mut Self, index: V<Any>) -> bool {
        let op = Assembler_GraphVisitor_46d9::Get(Self::Asm::<Assembler_GraphVisitor_46d9>(this), index.base);
        match (*op).opcode {
            opcode::kConstant => true,
            opcode::kChange => Self::turboshaft_IsComplexConstant_V_Any_9a65a(
                this,
                V::<Any>::new_T::<UntaggedUnion<Word, Float>>(ChangeOp::input::<UntaggedUnion<Word, Float>>(
                    Operation::Cast_const::<ChangeOp>(op),
                )),
            ),
            opcode::kTaggedBitcast => Self::turboshaft_IsComplexConstant_V_Any_9a65a(
                this,
                V::<Any>::new_OpIndex(TaggedBitcastOp::input(Operation::Cast_const::<TaggedBitcastOp>(op))),
            ),
            opcode::kTryChange => Self::turboshaft_IsComplexConstant_V_Any_9a65a(
                this,
                V::<Any>::new_T::<Float>(TryChangeOp::input(Operation::Cast_const::<TryChangeOp>(op))),
            ),
            _ => false,
        }
    }
}

impl<T: Copy> InstructionSelectionNormalizationReducer<EmitProjectionReducer<T>> {
    #[inline]
    pub unsafe fn Asm<U: Copy>(this: *mut Self) -> *mut U { (this as *mut u8).sub(32) as *mut U }
}
