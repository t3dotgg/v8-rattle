// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-normalization-reducer.h

use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, V_Any, V_Simd128, V_Word, V_Word32};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOp, ComparisonOp_Kind, Operation, Simd128BinopOp_Kind, TaggedBitcastOp, TryChangeOp,
    WordBinopOp, WordBinopOp_Kind, opcode, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::utils::{
    ShouldSkipOptimizationStep, turboshaft_any_of_Kind_Kind_bdbcf,
    turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_91814,
};
use crate::src::copies::base::bits::WhichPowerOfTwo_isize;
use crate::src::copies::lib::__utility::swap::{swap_V_Any, swap_V_Word};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_b274, AssemblerOpInterface_c5ae, Assembler_GraphVisitor_f472, Assembler_bf97,
    EmitProjectionReducer_3397, EmitProjectionReducer_ca48,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_47de, UniformReducerAdapter_898c,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelectionNormalizationReducer_6180 {
    pub base: EmitProjectionReducer_3397,
}

impl InstructionSelectionNormalizationReducer_6180 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_3397::ctor(this as *mut EmitProjectionReducer_3397); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_3397::dtor(this as *mut EmitProjectionReducer_3397); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelectionNormalizationReducer_ae4a {
    pub base: EmitProjectionReducer_ca48,
}

impl InstructionSelectionNormalizationReducer_ae4a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_ca48::ctor(this as *mut EmitProjectionReducer_ca48); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_ca48::dtor(this as *mut EmitProjectionReducer_ca48); }
}

impl InstructionSelectionNormalizationReducer_6180 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_f472 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_f472
    }
}

impl InstructionSelectionNormalizationReducer_ae4a {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_bf97 { (this as *mut u8).sub(32) as *mut Assembler_bf97 }
}

impl InstructionSelectionNormalizationReducer_6180 {
    #[inline]
    pub unsafe fn ReduceWordBinop(
        this: *mut Self,
        mut left: V_Word,
        mut right: V_Word,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V_Word {
        // Putting constant on the right side.
        if WordBinopOp::IsCommutative(kind) {
            if !Self::IsSimpleConstant(this, V_Any::new_Word(right))
                && Self::IsSimpleConstant(this, V_Any::new_Word(left))
            {
                swap_V_Word(&raw mut left, &raw mut right);
            } else if !Self::IsComplexConstant(this, V_Any::new_Word(right))
                && Self::IsComplexConstant(this, V_Any::new_Word(left))
            {
                swap_V_Word(&raw mut left, &raw mut right);
            }
        }
        if turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_91814(
            kind,
            turboshaft_any_of_Kind_Kind_bdbcf::new(&word_binop_op_kind::kAdd, &word_binop_op_kind::kSub),
        ) && (*AssemblerOpInterface_b274::matcher(
            &raw const (*Self::Asm(this)).base_GraphVisitor_2a23.base.base.base.base.base.base.base,
        ))
        .MatchIntegralZero(V_Any::new_Word(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if kind == word_binop_op_kind::kMul {
            let mut cst: isize = 0;
            if (*AssemblerOpInterface_b274::matcher(
                &raw const (*Self::Asm(this)).base_GraphVisitor_2a23.base.base.base.base.base.base.base,
            ))
            .MatchPowerOfTwoWordConstant(V_Any::new_Word(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterface_b274::ShiftLeft(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2a23.base.base.base.base.base.base.base,
                    left,
                    ConstOrV_Word32_u32::new(WhichPowerOfTwo_isize(cst) as u32),
                    rep,
                );
            }
        }
        V_Word::new_OpIndex(UniformReducerAdapter_898c::ReduceWordBinop_V_Word_V_Word_b735(
            this as *mut UniformReducerAdapter_898c,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl InstructionSelectionNormalizationReducer_ae4a {
    #[inline]
    pub unsafe fn ReduceWordBinop(
        this: *mut Self,
        mut left: V_Word,
        mut right: V_Word,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V_Word {
        // Putting constant on the right side.
        if WordBinopOp::IsCommutative(kind) {
            if !Self::IsSimpleConstant(this, V_Any::new_Word(right))
                && Self::IsSimpleConstant(this, V_Any::new_Word(left))
            {
                swap_V_Word(&raw mut left, &raw mut right);
            } else if !Self::IsComplexConstant(this, V_Any::new_Word(right))
                && Self::IsComplexConstant(this, V_Any::new_Word(left))
            {
                swap_V_Word(&raw mut left, &raw mut right);
            }
        }
        if turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_91814(
            kind,
            turboshaft_any_of_Kind_Kind_bdbcf::new(&word_binop_op_kind::kAdd, &word_binop_op_kind::kSub),
        ) && (*AssemblerOpInterface_c5ae::matcher(
            &raw const (*Self::Asm(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base,
        ))
        .MatchIntegralZero(V_Any::new_Word(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if kind == word_binop_op_kind::kMul {
            let mut cst: isize = 0;
            if (*AssemblerOpInterface_c5ae::matcher(
                &raw const (*Self::Asm(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            ))
            .MatchPowerOfTwoWordConstant(V_Any::new_Word(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterface_c5ae::ShiftLeft(
                    &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base,
                    left,
                    ConstOrV_Word32_u32::new(WhichPowerOfTwo_isize(cst) as u32),
                    rep,
                );
            }
        }
        V_Word::new_OpIndex(UniformReducerAdapter_47de::ReduceWordBinop_V_Word_V_Word_bade(
            this as *mut UniformReducerAdapter_47de,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl InstructionSelectionNormalizationReducer_6180 {
    #[inline]
    pub unsafe fn ReduceComparison(
        this: *mut Self,
        mut left: V_Any,
        mut right: V_Any,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V_Word32 {
        if ComparisonOp::IsCommutative(kind) {
            if !Self::IsSimpleConstant(this, right) && Self::IsSimpleConstant(this, left) {
                swap_V_Any(&raw mut left, &raw mut right);
            } else if !Self::IsComplexConstant(this, right) && Self::IsComplexConstant(this, left) {
                swap_V_Any(&raw mut left, &raw mut right);
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_898c::ReduceComparison_V_Any_V_Any_Kind_9f2d(
            this as *mut UniformReducerAdapter_898c,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl InstructionSelectionNormalizationReducer_ae4a {
    #[inline]
    pub unsafe fn ReduceComparison(
        this: *mut Self,
        mut left: V_Any,
        mut right: V_Any,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V_Word32 {
        if ComparisonOp::IsCommutative(kind) {
            if !Self::IsSimpleConstant(this, right) && Self::IsSimpleConstant(this, left) {
                swap_V_Any(&raw mut left, &raw mut right);
            } else if !Self::IsComplexConstant(this, right) && Self::IsComplexConstant(this, left) {
                swap_V_Any(&raw mut left, &raw mut right);
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_47de::ReduceComparison_V_Any_V_Any_Kind_2df8(
            this as *mut UniformReducerAdapter_47de,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl InstructionSelectionNormalizationReducer_6180 {
    #[inline]
    pub unsafe fn ReduceSimd128Binop(
        this: *mut Self,
        left: V_Simd128,
        right: V_Simd128,
        kind: Simd128BinopOp_Kind,
    ) -> V_Simd128 {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
        }
        V_Simd128::new_OpIndex(UniformReducerAdapter_898c::ReduceSimd128Binop_V_Simd128_V_Simd128_Kind(
            this as *mut UniformReducerAdapter_898c,
            left,
            right,
            kind,
        ))
    }
}

impl InstructionSelectionNormalizationReducer_ae4a {
    #[inline]
    pub unsafe fn ReduceSimd128Binop(
        this: *mut Self,
        left: V_Simd128,
        right: V_Simd128,
        kind: Simd128BinopOp_Kind,
    ) -> V_Simd128 {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
        }
        V_Simd128::new_OpIndex(UniformReducerAdapter_47de::ReduceSimd128Binop_V_Simd128_V_Simd128_Kind(
            this as *mut UniformReducerAdapter_47de,
            left,
            right,
            kind,
        ))
    }
}

impl InstructionSelectionNormalizationReducer_6180 {
    // Return true if {index} is a literal ConsantOp.
    #[inline]
    pub unsafe fn IsSimpleConstant(this: *mut Self, index: V_Any) -> bool {
        Operation::Is_ConstantOp(Assembler_GraphVisitor_f472::Get(Self::Asm(this), index.base))
    }
}

impl InstructionSelectionNormalizationReducer_ae4a {
    #[inline]
    pub unsafe fn IsSimpleConstant(this: *mut Self, index: V_Any) -> bool {
        Operation::Is_ConstantOp(Assembler_bf97::Get(Self::Asm(this), index.base))
    }
}

impl InstructionSelectionNormalizationReducer_6180 {
    // Return true if {index} is a ConstantOp or a (chain of) Change/Cast/Bitcast
    // of a ConstantOp. Such an operation is succeptible to be recognized as a
    // constant by the instruction selector, and as such should rather be on the
    // right-hande side of commutative binops.
    #[inline]
    pub unsafe fn IsComplexConstant(this: *mut Self, index: V_Any) -> bool {
        let op: *const Operation = Assembler_GraphVisitor_f472::Get(Self::Asm(this), index.base);
        match (*op).opcode {
            opcode::kConstant => true,
            opcode::kChange => Self::IsComplexConstant(
                this,
                V_Any::new_Untagged(ChangeOp::input_Untagged(Operation::Cast_ChangeOp_const(op))),
            ),
            opcode::kTaggedBitcast => Self::IsComplexConstant(
                this,
                V_Any::new_OpIndex(TaggedBitcastOp::input(Operation::Cast_TaggedBitcastOp_const(op))),
            ),
            opcode::kTryChange => Self::IsComplexConstant(
                this,
                V_Any::new_Float(TryChangeOp::input(Operation::Cast_TryChangeOp_const(op))),
            ),
            _ => false,
        }
    }
}

impl InstructionSelectionNormalizationReducer_ae4a {
    #[inline]
    pub unsafe fn IsComplexConstant(this: *mut Self, index: V_Any) -> bool {
        let op: *const Operation = Assembler_bf97::Get(Self::Asm(this), index.base);
        match (*op).opcode {
            opcode::kConstant => true,
            opcode::kChange => Self::IsComplexConstant(
                this,
                V_Any::new_Untagged(ChangeOp::input_Untagged(Operation::Cast_ChangeOp_const(op))),
            ),
            opcode::kTaggedBitcast => Self::IsComplexConstant(
                this,
                V_Any::new_OpIndex(TaggedBitcastOp::input(Operation::Cast_TaggedBitcastOp_const(op))),
            ),
            opcode::kTryChange => Self::IsComplexConstant(
                this,
                V_Any::new_Float(TryChangeOp::input(Operation::Cast_TryChangeOp_const(op))),
            ),
            _ => false,
        }
    }
}
