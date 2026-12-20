// Copyright (c) 2017 Facebook Inc.
// Copyright (c) 2017 Georgia Institute of Technology
// Copyright 2019 Google LLC
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/v8/codegen/fp16-inl.h

use crate::src::builtins::copies::src::compiler::code_assembler::{
    TypedCodeAssemblerVariable_Float32T, TypedCodeAssemblerVariable_Uint16T, TypedCodeAssemblerVariable_Uint32T,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{TNode_Float16RawBitsT, TNode_Float32T, TNode_IntegralT, TNode_Word32T};
use crate::src::common::globals::{branch_hint, goto_hint};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel};

impl CodeStubAssembler {
    // fp16_ieee_to_fp32_value()
    pub unsafe fn ChangeFloat16ToFloat32(this: *mut Self, value: TNode_Float16RawBitsT) -> TNode_Float32T {
        // Extend the half-precision floating-point number to 32 bits and shift to the
        // upper part of the 32-bit word:
        //     +---+-----+------------+-------------------+
        //     | S |EEEEE|MM MMMM MMMM|0000 0000 0000 0000|
        //     +---+-----+------------+-------------------+
        // Bits  31  26-30    16-25            0-15
        //
        // S - sign bit, E - bits of the biased exponent, M - bits of the mantissa, 0
        // - zero bits.
        let w = CodeAssembler::ReinterpretCast_Uint32T(
            this as *mut CodeAssembler,
            CodeAssembler::Word32Shl_TNode_Uint32T(
                this as *mut CodeAssembler,
                CodeAssembler::ReinterpretCast_Uint32T(this as *mut CodeAssembler, value.to_Node_ptr()),
                CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 16),
            )
            .to_Node_ptr(),
        );
        // Extract the sign of the input number into the high bit of the 32-bit word:
        //
        //     +---+----------------------------------+
        //     | S |0000000 00000000 00000000 00000000|
        //     +---+----------------------------------+
        // Bits  31                 0-31
        let sign = TNode_Word32T::new_Uint32T(CodeAssembler::Word32And_TNode_Uint32T(
            this as *mut CodeAssembler,
            w,
            CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x80000000),
        ));
        // Extract mantissa and biased exponent of the input number into the high bits
        // of the 32-bit word:
        //
        //     +-----+------------+---------------------+
        //     |EEEEE|MM MMMM MMMM|0 0000 0000 0000 0000|
        //     +-----+------------+---------------------+
        // Bits  27-31    17-26            0-16
        let two_w = CodeAssembler::Uint32Add(this as *mut CodeAssembler, w, w);
        // Shift mantissa and exponent into bits 23-28 and bits 13-22 so they become
        // mantissa and exponent of a single-precision floating-point number:
        //
        //      S|Exponent |          Mantissa
        //     +-+---+-----+------------+----------------+
        //     |0|000|EEEEE|MM MMMM MMMM|0 0000 0000 0000|
        //     +-+---+-----+------------+----------------+
        // Bits   | 23-31   |           0-22
        //
        // Next, there are some adjustments to the exponent:
        // - The exponent needs to be corrected by the difference in exponent bias
        // between single-precision and half-precision formats (0x7F - 0xF = 0x70)
        // - Inf and NaN values in the inputs should become Inf and NaN values after
        // conversion to the single-precision number. Therefore, if the biased
        // exponent of the half-precision input was 0x1F (max possible value), the
        // biased exponent of the single-precision output must be 0xFF (max possible
        // value). We do this correction in two steps:
        //  - First, we adjust the exponent by (0xFF - 0x1F) = 0xE0 (see exp_offset
        // below) rather than by 0x70 suggested by the difference in the exponent bias
        // (see above).
        //  - Then we multiply the single-precision result of exponent adjustment by
        // 2**(-112) to reverse the effect of exponent adjustment by 0xE0 less the
        // necessary exponent adjustment by 0x70 due to difference in exponent bias.
        //    The floating-point multiplication hardware would ensure than Inf and
        // NaN would retain their value on at least partially IEEE754-compliant
        // implementations.
        //
        // Note that the above operations do not handle denormal inputs (where biased
        // exponent == 0). However, they also do not operate on denormal inputs, and
        // do not produce denormal results.
        let exp_offset = CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x70000000);
        let exp_scale = CodeAssembler::Float32Constant(this as *mut CodeAssembler, 1.92593e-34f32 as f64);
        let normalized_value = CodeAssembler::Float32Mul(
            this as *mut CodeAssembler,
            CodeAssembler::BitcastInt32ToFloat32(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Add(
                    this as *mut CodeAssembler,
                    CodeAssembler::Word32Shr_TNode_Uint32T(
                        this as *mut CodeAssembler,
                        two_w,
                        CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 4),
                    ),
                    exp_offset,
                )),
            ),
            exp_scale,
        );
        let magic_mask = CodeAssembler::ReinterpretCast_Uint32T(
            this as *mut CodeAssembler,
            CodeAssembler::Word32Shl_TNode_Uint32T(
                this as *mut CodeAssembler,
                CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 126),
                CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 23),
            )
            .to_Node_ptr(),
        );
        let magic_bias = CodeAssembler::Float32Constant(this as *mut CodeAssembler, 0.5);
        let denormalized_value = CodeAssembler::Float32Sub(
            this as *mut CodeAssembler,
            CodeAssembler::BitcastInt32ToFloat32(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Uint32T(CodeAssembler::ReinterpretCast_Uint32T(
                    this as *mut CodeAssembler,
                    CodeAssembler::Word32Or_TNode_Word32T(
                        this as *mut CodeAssembler,
                        CodeAssembler::Word32Shr(this as *mut CodeAssembler, TNode_Word32T::new_Uint32T(two_w), 17),
                        TNode_Word32T::new_Uint32T(magic_mask),
                    )
                    .to_Node_ptr(),
                )),
            ),
            magic_bias,
        );
        let denormalized_cutoff = CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x8000000);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Uint32T);
        TypedCodeAssemblerVariable_Uint32T::ctor(&raw mut var_result, this as *mut CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        let mut is_normalized = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut is_normalized, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _is_normalized = rt::guard(&raw mut is_normalized);
        let mut is_denormalized = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_denormalized,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_denormalized = rt::guard(&raw mut is_denormalized);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(&raw mut done);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Uint32LessThan(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Uint32T(two_w),
                TNode_Word32T::new_Uint32T(denormalized_cutoff),
            )),
            &raw mut is_denormalized,
            &raw mut is_normalized,
            branch_hint::kNone,
        );
        Self::Bind(this, &raw mut is_denormalized);
        TypedCodeAssemblerVariable_Uint32T::op_assign(
            &raw mut var_result,
            CodeAssembler::BitcastFloat32ToInt32(this as *mut CodeAssembler, denormalized_value),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut done);
        Self::Bind(this, &raw mut is_normalized);
        TypedCodeAssemblerVariable_Uint32T::op_assign(
            &raw mut var_result,
            CodeAssembler::BitcastFloat32ToInt32(this as *mut CodeAssembler, normalized_value),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut done);
        Self::Bind(this, &raw mut done);
        CodeAssembler::BitcastInt32ToFloat32(
            this as *mut CodeAssembler,
            CodeAssembler::Word32Or_TNode_Word32T(
                this as *mut CodeAssembler,
                sign,
                TNode_Word32T::new_Uint32T(TypedCodeAssemblerVariable_Uint32T::value(&raw const var_result)),
            ),
        )
    }

    // fp16_ieee_from_fp32_value()
    pub unsafe fn TruncateFloat32ToFloat16(this: *mut Self, value: TNode_Float32T) -> TNode_Float16RawBitsT {
        let mut base = rt::room!(TypedCodeAssemblerVariable_Float32T);
        TypedCodeAssemblerVariable_Float32T::ctor(&raw mut base, this as *mut CodeAssembler);
        let _base = rt::guard(&raw mut base);
        let mut bias = rt::room!(TypedCodeAssemblerVariable_Uint32T);
        TypedCodeAssemblerVariable_Uint32T::ctor(&raw mut bias, this as *mut CodeAssembler);
        let _bias = rt::guard(&raw mut bias);
        let mut result = rt::room!(TypedCodeAssemblerVariable_Uint16T);
        TypedCodeAssemblerVariable_Uint16T::ctor(&raw mut result, this as *mut CodeAssembler);
        let _result = rt::guard(&raw mut result);
        let mut if_bias = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_bias, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_bias = rt::guard(&raw mut if_bias);
        let mut is_nan = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut is_nan, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _is_nan = rt::guard(&raw mut is_nan);
        let mut is_not_nan = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut is_not_nan, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _is_not_nan = rt::guard(&raw mut is_not_nan);
        let mut bias_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut bias_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _bias_done = rt::guard(&raw mut bias_done);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(&raw mut done);
        let scale_to_inf = CodeAssembler::Float32Constant(this as *mut CodeAssembler, 5.192297e33f32 as f64);
        let scale_to_zero = CodeAssembler::Float32Constant(this as *mut CodeAssembler, 7.70372e-34f32 as f64);
        TypedCodeAssemblerVariable_Float32T::op_assign(
            &raw mut base,
            CodeAssembler::Float32Abs(
                this as *mut CodeAssembler,
                CodeAssembler::Float32Mul(
                    this as *mut CodeAssembler,
                    CodeAssembler::Float32Mul(this as *mut CodeAssembler, value, scale_to_inf),
                    scale_to_zero,
                ),
            ),
        );
        let w = CodeAssembler::BitcastFloat32ToInt32(this as *mut CodeAssembler, value);
        let shl1_w = CodeAssembler::Uint32Add(this as *mut CodeAssembler, w, w);
        let sign = CodeAssembler::Word32And_TNode_Uint32T(
            this as *mut CodeAssembler,
            w,
            CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x80000000),
        );
        TypedCodeAssemblerVariable_Uint32T::op_assign(
            &raw mut bias,
            CodeAssembler::Word32And_TNode_Uint32T(
                this as *mut CodeAssembler,
                shl1_w,
                CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0xFF000000),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Uint32LessThan(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Uint32T(TypedCodeAssemblerVariable_Uint32T::value(&raw const bias)),
                TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x71000000)),
            )),
            &raw mut if_bias,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut bias_done);
        Self::Bind(this, &raw mut if_bias);
        TypedCodeAssemblerVariable_Uint32T::op_assign(
            &raw mut bias,
            CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x71000000),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut bias_done);
        Self::Bind(this, &raw mut bias_done);
        TypedCodeAssemblerVariable_Float32T::op_assign(
            &raw mut base,
            CodeAssembler::Float32Add(
                this as *mut CodeAssembler,
                CodeAssembler::BitcastInt32ToFloat32(
                    this as *mut CodeAssembler,
                    TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Add(
                        this as *mut CodeAssembler,
                        CodeAssembler::ReinterpretCast_Uint32T(
                            this as *mut CodeAssembler,
                            CodeAssembler::Word32Shr(
                                this as *mut CodeAssembler,
                                TNode_Word32T::new_Uint32T(TypedCodeAssemblerVariable_Uint32T::value(&raw const bias)),
                                1,
                            )
                            .to_Node_ptr(),
                        ),
                        CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x07800000),
                    )),
                ),
                TypedCodeAssemblerVariable_Float32T::value(&raw const base),
            ),
        );
        let bits = CodeAssembler::BitcastFloat32ToInt32(
            this as *mut CodeAssembler,
            TypedCodeAssemblerVariable_Float32T::value(&raw const base),
        );
        let exp_bits = CodeAssembler::ReinterpretCast_Uint32T(
            this as *mut CodeAssembler,
            CodeAssembler::Word32And_TNode_Word32T(
                this as *mut CodeAssembler,
                CodeAssembler::Word32Shr(this as *mut CodeAssembler, TNode_Word32T::new_Uint32T(bits), 13),
                TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x00007C00)),
            )
            .to_Node_ptr(),
        );
        let mantissa_bits = CodeAssembler::ReinterpretCast_Uint32T(
            this as *mut CodeAssembler,
            CodeAssembler::Word32And_TNode_Uint32T(
                this as *mut CodeAssembler,
                bits,
                CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x00000FFF),
            )
            .to_Node_ptr(),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Uint32GreaterThan(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Uint32T(shl1_w),
                TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0xFF000000)),
            )),
            &raw mut is_nan,
            &raw mut is_not_nan,
            branch_hint::kNone,
        );
        Self::Bind(this, &raw mut is_nan);
        TypedCodeAssemblerVariable_Uint16T::op_assign(&raw mut result, Self::Uint16Constant(this, 0x7E00));
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut done);
        Self::Bind(this, &raw mut is_not_nan);
        TypedCodeAssemblerVariable_Uint16T::op_assign(
            &raw mut result,
            CodeAssembler::ReinterpretCast_Uint16T(
                this as *mut CodeAssembler,
                CodeAssembler::Uint32Add(this as *mut CodeAssembler, exp_bits, mantissa_bits).to_Node_ptr(),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut done);
        Self::Bind(this, &raw mut done);
        CodeAssembler::ReinterpretCast_Float16RawBitsT(
            this as *mut CodeAssembler,
            CodeAssembler::Word32Or_TNode_Word32T(
                this as *mut CodeAssembler,
                CodeAssembler::Word32Shr(this as *mut CodeAssembler, TNode_Word32T::new_Uint32T(sign), 16),
                TNode_Word32T::new_Uint16T(TypedCodeAssemblerVariable_Uint16T::value(&raw const result)),
            )
            .to_Node_ptr(),
        )
    }
}
