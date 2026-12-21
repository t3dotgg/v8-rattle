// Copyright (c) 2017 Facebook Inc.
// Copyright (c) 2017 Georgia Institute of Technology
// Copyright 2019 Google LLC
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/v8/codegen/fp16-inl.h

use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_FLOAT32_T;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{
    Float16RawBitsT, Float32T, PHI_MACHINE_REPRESENTATION_OF, TNode, Uint16T, Uint32T, Word32T,
};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::compiler::code_assembler::{CodeAssemblerLabel, CodeAssemblerLabelType, TypedCodeAssemblerVariable};
use rt::{Place as _, Ptr, Text as _};

impl CodeStubAssembler {
    // The following code-stub-assembler implementation corresponds with
    // third_party/fp16/includes/fp16.h to use software-implemented
    // floating point conversion between float16 and float32.

    /// fp16_ieee_to_fp32_value()
    pub unsafe fn change_float16_to_float32(&self, value: TNode<Float16RawBitsT>) -> TNode<Float32T> {
        // Extend the half-precision floating-point number to 32 bits and shift to the
        // upper part of the 32-bit word:
        //     +---+-----+------------+-------------------+
        //     | S |EEEEE|MM MMMM MMMM|0000 0000 0000 0000|
        //     +---+-----+------------+-------------------+
        // Bits  31  26-30    16-25            0-15
        //
        // S - sign bit, E - bits of the biased exponent, M - bits of the mantissa, 0
        // - zero bits.
        let w = self.reinterpret_cast::<Uint32T>(
            self.word32_shl_uint32_t(self.reinterpret_cast::<Uint32T>(value.to_node_ptr()), self.uint32_constant(16))
                .to_node_ptr(),
        );
        // Extract the sign of the input number into the high bit of the 32-bit word:
        //
        //     +---+----------------------------------+
        //     | S |0000000 00000000 00000000 00000000|
        //     +---+----------------------------------+
        // Bits  31                 0-31
        let sign =
            TNode::<Word32T>::from_t_node_uint32_t(self.word32_and_uint32_t(w, self.uint32_constant(0x80000000)));
        // Extract mantissa and biased exponent of the input number into the high bits
        // of the 32-bit word:
        //
        //     +-----+------------+---------------------+
        //     |EEEEE|MM MMMM MMMM|0 0000 0000 0000 0000|
        //     +-----+------------+---------------------+
        // Bits  27-31    17-26            0-16
        let two_w = self.uint32_add(w, w);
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
        let exp_offset = self.uint32_constant(0x70000000);
        let exp_scale = self.float32_constant(1.92593e-34f32 as f64);
        let normalized_value = self.float32_mul(
            self.bitcast_int32_to_float32(TNode::from_t_node_uint32_t(
                self.uint32_add(self.word32_shr(two_w, self.uint32_constant(4)), exp_offset),
            )),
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

        let magic_mask = self.reinterpret_cast::<Uint32T>(
            self.word32_shl_uint32_t(self.uint32_constant(126), self.uint32_constant(23)).to_node_ptr(),
        );
        let magic_bias = self.float32_constant(0.5);
        let denormalized_value = self.float32_sub(
            self.bitcast_int32_to_float32(TNode::from_t_node_uint32_t(
                self.reinterpret_cast::<Uint32T>(
                    self.word32_or_word32_t(
                        self.word32_shr_word32_t_i32(TNode::from_t_node_uint32_t(two_w), 17),
                        TNode::from_t_node_uint32_t(magic_mask),
                    )
                    .to_node_ptr(),
                ),
            )),
            magic_bias,
        );
        // - Choose either results of conversion of input as a normalized number, or
        // as a denormalized number, depending on the input exponent. The variable
        // two_w contains input exponent in bits 27-31, therefore if its smaller than
        // 2**27, the input is either a denormal number, or zero.
        // - Combine the result of conversion of exponent and mantissa with the sign
        // of the input number.

        let denormalized_cutoff = self.uint32_constant(0x8000000);
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_result = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.p().cast()
            )
        );
        rt::object!(
            is_normalized = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_denormalized = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(
            TNode::from_t_node(self.uint32_less_than(
                TNode::from_t_node_uint32_t(two_w),
                TNode::from_t_node_uint32_t(denormalized_cutoff),
            )),
            is_denormalized,
            is_normalized,
            BranchHint::None,
        );
        self.bind(is_denormalized);
        var_result.assign(self.bitcast_float32_to_int32(denormalized_value));
        self.goto(done);
        self.bind(is_normalized);
        var_result.assign(self.bitcast_float32_to_int32(normalized_value));
        self.goto(done);
        self.bind(done);
        self.bitcast_int32_to_float32(self.word32_or_word32_t(sign, TNode::from_t_node_uint32_t(var_result.value())))
    }

    /// fp16_ieee_from_fp32_value()
    pub unsafe fn truncate_float32_to_float16(&self, value: TNode<Float32T>) -> TNode<Float16RawBitsT> {
        rt::object!(
            TypedCodeAssemblerVariable<Float32T>,
            base = TypedCodeAssemblerVariable::<Float32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_FLOAT32_T as u8 }>(
                self.p().cast()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            bias = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.p().cast()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint16T>,
            result = TypedCodeAssemblerVariable::<Uint16T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.p().cast()
            )
        );
        rt::object!(if_bias = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(is_nan = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(is_not_nan = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(bias_done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        let scale_to_inf = self.float32_constant(5.192297e33f32 as f64);
        let scale_to_zero = self.float32_constant(7.70372e-34f32 as f64);
        base.assign(self.float32_abs(self.float32_mul(self.float32_mul(value, scale_to_inf), scale_to_zero)));
        let w = self.bitcast_float32_to_int32(value);
        let shl1_w = self.uint32_add(w, w);
        let sign = self.word32_and_uint32_t(w, self.uint32_constant(0x80000000));
        bias.assign(self.word32_and_uint32_t(shl1_w, self.uint32_constant(0xFF000000)));
        self.goto_if(
            TNode::from_t_node(self.uint32_less_than(
                TNode::from_t_node_uint32_t(bias.value()),
                TNode::from_t_node_uint32_t(self.uint32_constant(0x71000000)),
            )),
            if_bias,
            GotoHint::None,
        );
        self.goto(bias_done);
        self.bind(if_bias);
        bias.assign(self.uint32_constant(0x71000000));
        self.goto(bias_done);
        self.bind(bias_done);
        base.assign(self.float32_add(
            self.bitcast_int32_to_float32(TNode::from_t_node_uint32_t(self.uint32_add(
                self.reinterpret_cast::<Uint32T>(
                    self.word32_shr_word32_t_i32(TNode::from_t_node_uint32_t(bias.value()), 1).to_node_ptr(),
                ),
                self.uint32_constant(0x07800000),
            ))),
            base.value(),
        ));
        let bits = self.bitcast_float32_to_int32(base.value());
        let exp_bits = self.reinterpret_cast::<Uint32T>(
            self.word32_and_2_word32_ts(
                self.word32_shr_word32_t_i32(TNode::from_t_node_uint32_t(bits), 13),
                TNode::from_t_node_uint32_t(self.uint32_constant(0x00007C00)),
            )
            .to_node_ptr(),
        );
        let mantissa_bits = self.reinterpret_cast::<Uint32T>(
            self.word32_and_uint32_t(bits, self.uint32_constant(0x00000FFF)).to_node_ptr(),
        );
        self.branch_integral_t(
            TNode::from_t_node(self.uint32_greater_than(
                TNode::from_t_node_uint32_t(shl1_w),
                TNode::from_t_node_uint32_t(self.uint32_constant(0xFF000000)),
            )),
            is_nan,
            is_not_nan,
            BranchHint::None,
        );
        self.bind(is_nan);
        result.assign(self.uint16_constant(0x7E00));
        self.goto(done);
        self.bind(is_not_nan);
        result.assign(self.reinterpret_cast::<Uint16T>(self.uint32_add(exp_bits, mantissa_bits).to_node_ptr()));
        self.goto(done);
        self.bind(done);
        self.reinterpret_cast::<Float16RawBitsT>(
            self.word32_or_word32_t(
                self.word32_shr_word32_t_i32(TNode::from_t_node_uint32_t(sign), 16),
                TNode::from_t_node_uint16_t(result.value()),
            )
            .to_node_ptr(),
        )
    }
}
