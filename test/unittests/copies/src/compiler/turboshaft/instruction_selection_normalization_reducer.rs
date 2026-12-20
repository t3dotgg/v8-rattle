// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-normalization-reducer.h

use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::tuple::__Cr___tuple_impl_babb9;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer_3397, EmitProjectionReducer_ca48, GraphEmitter_aafa, GraphEmitter_d273,
    ReducerBase,
};
use crate::src::compiler::turboshaft::index::{Any, ConstOrV_Word32_u32, Float, UntaggedUnion, V, Word, WordWithBits};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOp, ComparisonOp_Kind, Operation, Simd128BinopOp_Kind, TaggedBitcastOp, TryChangeOp,
    WordBinopOp, WordBinopOp_Kind, opcode, opcode_, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{UniformReducerAdapter_47de, UniformReducerAdapter_898c};
use crate::src::compiler::turboshaft::utils::{ShouldSkipOptimizationStep, op_eq, turboshaft_any_of_2aecf};
use crate::src::copies::base::bits::WhichPowerOfTwo_isize;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{Assembler_GraphVisitor_f472, Assembler_bf97};

impl InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397> {
    #[inline]
    pub unsafe fn turboshaft_ctor_ae270(this: *mut Self) {
        EmitProjectionReducer_3397::turboshaft_ctor_84da8(this as *mut EmitProjectionReducer_3397);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_69347(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::IsCommutative(kind) {
            if !Self::turboshaft_IsSimpleConstant_V_Any_ca8fb(this, V::<Any>::new_T::<Word>(right))
                && Self::turboshaft_IsSimpleConstant_V_Any_ca8fb(this, V::<Any>::new_T::<Word>(left))
            {
                __Cr_swap_T_T_41_4e003::<V<Word>>(&raw mut left, &raw mut right);
            } else if !Self::turboshaft_IsComplexConstant_V_Any_b9e6d(this, V::<Any>::new_T::<Word>(right))
                && Self::turboshaft_IsComplexConstant_V_Any_b9e6d(this, V::<Any>::new_T::<Word>(left))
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
        ) && (*AssemblerOpInterface::<ReducerBase<GraphEmitter_d273>>::matcher(
            &raw const (*Self::Asm::<Assembler_GraphVisitor_f472>(this))
                .base_GraphVisitor_2a23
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
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_d273>>::matcher(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_f472>(this))
                    .base_GraphVisitor_2a23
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
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_d273>>::turboshaft_ShiftLeft_V_Word_ConstOrV_Word32_u32_WordRepresentation_9ba64(&raw mut (*Self::Asm::<Assembler_GraphVisitor_f472>(this)).base_GraphVisitor_2a23.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(WhichPowerOfTwo_isize(cst) as u32), rep);
            }
        }
        V::<Word>::new_OpIndex(UniformReducerAdapter_898c::ReduceWordBinop_V_Word_V_Word_b735(
            this as *mut UniformReducerAdapter_898c,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceComparison_V_Any_V_Any_Kind_RegisterRepresentation_f915f(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if ComparisonOp::IsCommutative(kind) {
            if !Self::turboshaft_IsSimpleConstant_V_Any_ca8fb(this, right)
                && Self::turboshaft_IsSimpleConstant_V_Any_ca8fb(this, left)
            {
                __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::turboshaft_IsComplexConstant_V_Any_b9e6d(this, right)
                && Self::turboshaft_IsComplexConstant_V_Any_b9e6d(this, left)
            {
                __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(UniformReducerAdapter_898c::ReduceComparison_V_Any_V_Any_Kind_9f2d(
            this as *mut UniformReducerAdapter_898c,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Binop_V_Simd128_V_Simd128_Kind_14050(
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
        V::<WordWithBits<128>>::new_OpIndex(UniformReducerAdapter_898c::turboshaft_ReduceSimd128Binop_V_Simd128_V_Simd128_Kind_V_Simd128_V_Simd128_Kind_147_1ddcf(this as *mut UniformReducerAdapter_898c, left, right, kind))
    }

    /// Return true if {index} is a literal ConsantOp.
    #[inline]
    pub unsafe fn turboshaft_IsSimpleConstant_V_Any_ca8fb(this: *mut Self, index: V<Any>) -> bool {
        Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_GraphVisitor_f472::Get(
            Self::Asm::<Assembler_GraphVisitor_f472>(this),
            index.base,
        ))
    }

    /// Return true if {index} is a ConstantOp or a (chain of) Change/Cast/Bitcast
    /// of a ConstantOp. Such an operation is succeptible to be recognized as a
    /// constant by the instruction selector, and as such should rather be on the
    /// right-hande side of commutative binops.
    #[inline]
    pub unsafe fn turboshaft_IsComplexConstant_V_Any_b9e6d(this: *mut Self, index: V<Any>) -> bool {
        let op = Assembler_GraphVisitor_f472::Get(Self::Asm::<Assembler_GraphVisitor_f472>(this), index.base);
        match (*op).opcode {
            opcode::kConstant => true,
            opcode::kChange => Self::turboshaft_IsComplexConstant_V_Any_b9e6d(
                this,
                V::<Any>::new_T::<UntaggedUnion<Word, Float>>(ChangeOp::input::<UntaggedUnion<Word, Float>>(
                    Operation::Cast_const::<ChangeOp>(op),
                )),
            ),
            opcode::kTaggedBitcast => Self::turboshaft_IsComplexConstant_V_Any_b9e6d(
                this,
                V::<Any>::new_OpIndex(TaggedBitcastOp::input(Operation::Cast_const::<TaggedBitcastOp>(op))),
            ),
            opcode::kTryChange => Self::turboshaft_IsComplexConstant_V_Any_b9e6d(
                this,
                V::<Any>::new_T::<Float>(TryChangeOp::input(Operation::Cast_const::<TryChangeOp>(op))),
            ),
            _ => false,
        }
    }
}

impl InstructionSelectionNormalizationReducer<EmitProjectionReducer_ca48> {
    #[inline]
    pub unsafe fn turboshaft_ctor_51b6d(this: *mut Self) {
        EmitProjectionReducer_ca48::turboshaft_ctor_af20e(this as *mut EmitProjectionReducer_ca48);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_ec3c3(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::IsCommutative(kind) {
            if !Self::turboshaft_IsSimpleConstant_V_Any_fb43f(this, V::<Any>::new_T::<Word>(right))
                && Self::turboshaft_IsSimpleConstant_V_Any_fb43f(this, V::<Any>::new_T::<Word>(left))
            {
                __Cr_swap_T_T_41_4e003::<V<Word>>(&raw mut left, &raw mut right);
            } else if !Self::turboshaft_IsComplexConstant_V_Any_a71a7(this, V::<Any>::new_T::<Word>(right))
                && Self::turboshaft_IsComplexConstant_V_Any_a71a7(this, V::<Any>::new_T::<Word>(left))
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
        ) && (*AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::matcher(
            &raw const (*Self::Asm::<Assembler_bf97>(this))
                .base_LoadStoreSimplificationReducer_e645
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
            if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::matcher(
                &raw const (*Self::Asm::<Assembler_bf97>(this))
                    .base_LoadStoreSimplificationReducer_e645
                    .base
                    .base
                    .base
                    .base,
            ))
            .MatchPowerOfTwoWordConstant(V::<Any>::new_T::<Word>(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_ShiftLeft_V_Word_ConstOrV_Word32_u32_WordRepresentation_685ac(&raw mut (*Self::Asm::<Assembler_bf97>(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base, left, ConstOrV_Word32_u32::new(WhichPowerOfTwo_isize(cst) as u32), rep);
            }
        }
        V::<Word>::new_OpIndex(UniformReducerAdapter_47de::ReduceWordBinop_V_Word_V_Word_bade(
            this as *mut UniformReducerAdapter_47de,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceComparison_V_Any_V_Any_Kind_RegisterRepresentation_f8824(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if ComparisonOp::IsCommutative(kind) {
            if !Self::turboshaft_IsSimpleConstant_V_Any_fb43f(this, right)
                && Self::turboshaft_IsSimpleConstant_V_Any_fb43f(this, left)
            {
                __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::turboshaft_IsComplexConstant_V_Any_a71a7(this, right)
                && Self::turboshaft_IsComplexConstant_V_Any_a71a7(this, left)
            {
                __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(UniformReducerAdapter_47de::ReduceComparison_V_Any_V_Any_Kind_2df8(
            this as *mut UniformReducerAdapter_47de,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSimd128Binop_V_Simd128_V_Simd128_Kind_d701c(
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
        V::<WordWithBits<128>>::new_OpIndex(UniformReducerAdapter_47de::turboshaft_ReduceSimd128Binop_V_Simd128_V_Simd128_Kind_V_Simd128_V_Simd128_Kind_147_3c16d(this as *mut UniformReducerAdapter_47de, left, right, kind))
    }

    #[inline]
    pub unsafe fn turboshaft_IsSimpleConstant_V_Any_fb43f(this: *mut Self, index: V<Any>) -> bool {
        Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_bf97::Get(
            Self::Asm::<Assembler_bf97>(this),
            index.base,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_IsComplexConstant_V_Any_a71a7(this: *mut Self, index: V<Any>) -> bool {
        let op = Assembler_bf97::Get(Self::Asm::<Assembler_bf97>(this), index.base);
        match (*op).opcode {
            opcode::kConstant => true,
            opcode::kChange => Self::turboshaft_IsComplexConstant_V_Any_a71a7(
                this,
                V::<Any>::new_T::<UntaggedUnion<Word, Float>>(ChangeOp::input::<UntaggedUnion<Word, Float>>(
                    Operation::Cast_const::<ChangeOp>(op),
                )),
            ),
            opcode::kTaggedBitcast => Self::turboshaft_IsComplexConstant_V_Any_a71a7(
                this,
                V::<Any>::new_OpIndex(TaggedBitcastOp::input(Operation::Cast_const::<TaggedBitcastOp>(op))),
            ),
            opcode::kTryChange => Self::turboshaft_IsComplexConstant_V_Any_a71a7(
                this,
                V::<Any>::new_T::<Float>(TryChangeOp::input(Operation::Cast_const::<TryChangeOp>(op))),
            ),
            _ => false,
        }
    }
}
