// Copyright (c) 2017 Facebook Inc.
// Copyright (c) 2017 Georgia Institute of Technology
// Copyright 2019 Google LLC
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/v8/codegen/fp16-inl.h

use crate::src::builtins::copies::src::codegen::tnode::PhiMachineRepresentationOf_Float32T;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{
    BoolT, Float16RawBitsT, Float32T, IntegralT, PhiMachineRepresentationOf, TNode, Uint16T, Uint32T, Word32T,
};
use crate::src::common::globals::{branch_hint, goto_hint};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, TypedCodeAssemblerVariable};

impl CodeStubAssembler {
    // The following code-stub-assembler implementation corresponds with
    // third_party/fp16/includes/fp16.h to use software-implemented
    // floating point conversion between float16 and float32.

    /// fp16_ieee_to_fp32_value()
    pub unsafe fn ChangeFloat16ToFloat32(this: *mut Self, value: TNode<Float16RawBitsT>) -> TNode<Float32T> {
        // Extend the half-precision floating-point number to 32 bits and shift to the
        // upper part of the 32-bit word:
        //     +---+-----+------------+-------------------+
        //     | S |EEEEE|MM MMMM MMMM|0000 0000 0000 0000|
        //     +---+-----+------------+-------------------+
        // Bits  31  26-30    16-25            0-15
        //
        // S - sign bit, E - bits of the biased exponent, M - bits of the mantissa, 0
        // - zero bits.
        let w = CodeAssembler::ReinterpretCast::<Uint32T>(
            this as *mut CodeAssembler,
            CodeAssembler::Word32Shl_TNode_Uint32T(
                this as *mut CodeAssembler,
                CodeAssembler::ReinterpretCast::<Uint32T>(this as *mut CodeAssembler, value.to_Node_ptr()),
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
        let sign = TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Word32And_TNode_Uint32T(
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
        // 0xE0U << 23
        let exp_offset = CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x70000000);
        let exp_scale = CodeAssembler::Float32Constant(this as *mut CodeAssembler, 1.92593e-34f32 as f64);
        let normalized_value = CodeAssembler::Float32Mul(
            this as *mut CodeAssembler,
            CodeAssembler::BitcastInt32ToFloat32(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Add(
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
        // Convert denormalized half-precision inputs into single-precision results
        // (always normalized). Zero inputs are also handled here.
        //
        // In a denormalized number the biased exponent is zero, and mantissa has
        // on-zero bits. First, we shift mantissa into bits 0-9 of the 32-bit word.
        //
        //                 zeros           |  mantissa
        //     +---------------------------+------------+
        //     |0000 0000 0000 0000 0000 00|MM MMMM MMMM|
        //     +---------------------------+------------+
        // Bits             10-31                0-9
        //
        // Now, remember that denormalized half-precision numbers are represented as:
        //   FP16 = mantissa * 2**(-24).
        // The trick is to construct a normalized single-precision number with the
        // same mantissa and thehalf-precision input and with an exponent which would
        // scale the corresponding mantissa bits to 2**(-24). A normalized
        // single-precision floating-point number is represented as: FP32 = (1 +
        // mantissa * 2**(-23)) * 2**(exponent - 127) Therefore, when the biased
        // exponent is 126, a unit change in the mantissa of the input denormalized
        // half-precision number causes a change of the constructud single-precision
        // number by 2**(-24), i.e. the same ammount.
        //
        // The last step is to adjust the bias of the constructed single-precision
        // number. When the input half-precision number is zero, the constructed
        // single-precision number has the value of FP32 = 1 * 2**(126 - 127) =
        // 2**(-1) = 0.5 Therefore, we need to subtract 0.5 from the constructed
        // single-precision number to get the numerical equivalent of the input
        // half-precision number.

        let magic_mask = CodeAssembler::ReinterpretCast::<Uint32T>(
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
                TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::ReinterpretCast::<Uint32T>(
                    this as *mut CodeAssembler,
                    CodeAssembler::Word32Or_TNode_Word32T(
                        this as *mut CodeAssembler,
                        CodeAssembler::Word32Shr(
                            this as *mut CodeAssembler,
                            TNode::<Word32T>::new_T::<Uint32T>(two_w),
                            17,
                        ),
                        TNode::<Word32T>::new_T::<Uint32T>(magic_mask),
                    )
                    .to_Node_ptr(),
                )),
            ),
            magic_bias,
        );
        // - Choose either results of conversion of input as a normalized number, or
        // as a denormalized number, depending on the input exponent. The variable
        // two_w contains input exponent in bits 27-31, therefore if its smaller than
        // 2**27, the input is either a denormal number, or zero.
        // - Combine the result of conversion of exponent and mantissa with the sign
        // of the input number.

        let denormalized_cutoff = CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x8000000);
        rt::local!(var_result, TypedCodeAssemblerVariable<Uint32T>);
        TypedCodeAssemblerVariable::<Uint32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_result,
            this as *mut CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(is_normalized, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(is_normalized, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _is_normalized = rt::guard(is_normalized);
        rt::local!(is_denormalized, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(is_denormalized, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _is_denormalized = rt::guard(is_denormalized);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32LessThan(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(two_w),
                TNode::<Word32T>::new_T::<Uint32T>(denormalized_cutoff),
            )),
            is_denormalized,
            is_normalized,
            branch_hint::kNone,
        );
        Self::Bind(this, is_denormalized);
        TypedCodeAssemblerVariable::<Uint32T>::op_assign(
            var_result,
            CodeAssembler::BitcastFloat32ToInt32(this as *mut CodeAssembler, denormalized_value),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, done);
        Self::Bind(this, is_normalized);
        TypedCodeAssemblerVariable::<Uint32T>::op_assign(
            var_result,
            CodeAssembler::BitcastFloat32ToInt32(this as *mut CodeAssembler, normalized_value),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, done);
        Self::Bind(this, done);
        CodeAssembler::BitcastInt32ToFloat32(
            this as *mut CodeAssembler,
            CodeAssembler::Word32Or_TNode_Word32T(
                this as *mut CodeAssembler,
                sign,
                TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(var_result)),
            ),
        )
    }

    /// fp16_ieee_from_fp32_value()
    pub unsafe fn TruncateFloat32ToFloat16(this: *mut Self, value: TNode<Float32T>) -> TNode<Float16RawBitsT> {
        rt::local!(base, TypedCodeAssemblerVariable<Float32T>);
        TypedCodeAssemblerVariable::<Float32T>::ctor::<{ PhiMachineRepresentationOf_Float32T }>(
            base,
            this as *mut CodeAssembler,
        );
        let _base = rt::guard(base);
        rt::local!(bias, TypedCodeAssemblerVariable<Uint32T>);
        TypedCodeAssemblerVariable::<Uint32T>::ctor::<{ PhiMachineRepresentationOf }>(bias, this as *mut CodeAssembler);
        let _bias = rt::guard(bias);
        rt::local!(result, TypedCodeAssemblerVariable<Uint16T>);
        TypedCodeAssemblerVariable::<Uint16T>::ctor::<{ PhiMachineRepresentationOf }>(
            result,
            this as *mut CodeAssembler,
        );
        let _result = rt::guard(result);
        rt::local!(if_bias, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_bias, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_bias = rt::guard(if_bias);
        rt::local!(is_nan, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(is_nan, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _is_nan = rt::guard(is_nan);
        rt::local!(is_not_nan, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(is_not_nan, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _is_not_nan = rt::guard(is_not_nan);
        rt::local!(bias_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(bias_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _bias_done = rt::guard(bias_done);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        let scale_to_inf = CodeAssembler::Float32Constant(this as *mut CodeAssembler, 5.192297e33f32 as f64);
        let scale_to_zero = CodeAssembler::Float32Constant(this as *mut CodeAssembler, 7.70372e-34f32 as f64);
        TypedCodeAssemblerVariable::<Float32T>::op_assign(
            base,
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
        TypedCodeAssemblerVariable::<Uint32T>::op_assign(
            bias,
            CodeAssembler::Word32And_TNode_Uint32T(
                this as *mut CodeAssembler,
                shl1_w,
                CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0xFF000000),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32LessThan(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(bias)),
                TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                    this as *mut CodeAssembler,
                    0x71000000,
                )),
            )),
            if_bias,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, bias_done);
        Self::Bind(this, if_bias);
        TypedCodeAssemblerVariable::<Uint32T>::op_assign(
            bias,
            CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x71000000),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, bias_done);
        Self::Bind(this, bias_done);
        TypedCodeAssemblerVariable::<Float32T>::op_assign(
            base,
            CodeAssembler::Float32Add(
                this as *mut CodeAssembler,
                CodeAssembler::BitcastInt32ToFloat32(
                    this as *mut CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Add(
                        this as *mut CodeAssembler,
                        CodeAssembler::ReinterpretCast::<Uint32T>(
                            this as *mut CodeAssembler,
                            CodeAssembler::Word32Shr(
                                this as *mut CodeAssembler,
                                TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(bias)),
                                1,
                            )
                            .to_Node_ptr(),
                        ),
                        CodeAssembler::Uint32Constant(this as *mut CodeAssembler, 0x07800000),
                    )),
                ),
                TypedCodeAssemblerVariable::<Float32T>::value(base),
            ),
        );
        let bits = CodeAssembler::BitcastFloat32ToInt32(
            this as *mut CodeAssembler,
            TypedCodeAssemblerVariable::<Float32T>::value(base),
        );
        let exp_bits = CodeAssembler::ReinterpretCast::<Uint32T>(
            this as *mut CodeAssembler,
            CodeAssembler::Word32And_TNode_Word32T(
                this as *mut CodeAssembler,
                CodeAssembler::Word32Shr(this as *mut CodeAssembler, TNode::<Word32T>::new_T::<Uint32T>(bits), 13),
                TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                    this as *mut CodeAssembler,
                    0x00007C00,
                )),
            )
            .to_Node_ptr(),
        );
        let mantissa_bits = CodeAssembler::ReinterpretCast::<Uint32T>(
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32GreaterThan(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(shl1_w),
                TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                    this as *mut CodeAssembler,
                    0xFF000000,
                )),
            )),
            is_nan,
            is_not_nan,
            branch_hint::kNone,
        );
        Self::Bind(this, is_nan);
        TypedCodeAssemblerVariable::<Uint16T>::op_assign(result, Self::Uint16Constant(this, 0x7E00));
        CodeAssembler::Goto(this as *mut CodeAssembler, done);
        Self::Bind(this, is_not_nan);
        TypedCodeAssemblerVariable::<Uint16T>::op_assign(
            result,
            CodeAssembler::ReinterpretCast::<Uint16T>(
                this as *mut CodeAssembler,
                CodeAssembler::Uint32Add(this as *mut CodeAssembler, exp_bits, mantissa_bits).to_Node_ptr(),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, done);
        Self::Bind(this, done);
        CodeAssembler::ReinterpretCast::<Float16RawBitsT>(
            this as *mut CodeAssembler,
            CodeAssembler::Word32Or_TNode_Word32T(
                this as *mut CodeAssembler,
                CodeAssembler::Word32Shr(this as *mut CodeAssembler, TNode::<Word32T>::new_T::<Uint32T>(sign), 16),
                TNode::<Word32T>::new_T::<Uint16T>(TypedCodeAssemblerVariable::<Uint16T>::value(result)),
            )
            .to_Node_ptr(),
        )
    }
}
