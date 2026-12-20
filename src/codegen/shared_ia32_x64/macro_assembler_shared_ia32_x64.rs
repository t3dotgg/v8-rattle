// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/shared-ia32-x64/macro-assembler-shared-ia32-x64.cc, src/codegen/shared-ia32-x64/macro-assembler-shared-ia32-x64.h

use crate::lib::__memory::unique_ptr::unique_ptr_AssemblerBuffer;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, CpuFeatureScope};
use crate::src::codegen::cpu_features::{
    AVX, AVX2, AVX_VNNI, AVX_VNNI_INT8, CpuFeatures, FMA3, INTEL_ATOM, SSE3, SSE4_1, SSE4_2, SSSE3,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate, Operand, RoundingMode, kRoundToZero};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::kDoubleSize;
use crate::src::execution::isolate::Isolate;
use crate::src::roots::roots::RootIndex;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::utils::{is_uint32_i32, truncate_to_int3_u8};

impl SharedMacroAssemblerBase {
    // Operand on IA32 can be a wrapper for a single register, in which case they
    // should call I8x16Splat |src| being Register.

    pub unsafe fn Move(this: *mut Self, dst: Register, src: u32) {
        Assembler::movl_Register_Immediate(this as *mut Assembler, dst, Immediate::new(src as i32));
    }

    /// Move if registers are not identical.
    pub unsafe fn Move_Register(this: *mut Self, dst: Register, src: Register) {
        // Helper to paper over the different assembler function names.
        if dst.base.op_ne(src.base) {
            Assembler::movq_Register_Register(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn Add(this: *mut Self, dst: Register, src: Immediate) {
        Assembler::addq_Register_Immediate(this as *mut Assembler, dst, src);
    }

    pub unsafe fn And(this: *mut Self, dst: Register, src: Immediate) {
        if is_uint32_i32(src.value()) {
            Assembler::andl_Register_Immediate(this as *mut Assembler, dst, src);
        } else {
            Assembler::andq_Register_Immediate(this as *mut Assembler, dst, src);
        }
    }

    /// Will move src1 to dst if AVX is not supported.
    pub unsafe fn Movhps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovhps_XMMRegister(this as *mut Assembler, dst, src1, src2);
        } else {
            if dst.base.op_ne(src1.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            }
            Assembler::movhps_XMMRegister(this as *mut Assembler, dst, src2);
        }
    }

    pub unsafe fn Movlps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovlps_XMMRegister(this as *mut Assembler, dst, src1, src2);
        } else {
            if dst.base.op_ne(src1.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            }
            Assembler::movlps_XMMRegister(this as *mut Assembler, dst, src2);
        }
    }

    pub unsafe fn Blendvpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vblendvpd(this as *mut Assembler, dst, src1, src2, mask);
        } else {
            Assembler::blendvpd_XMMRegister(this as *mut Assembler, dst, src2);
        }
    }

    pub unsafe fn Blendvps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vblendvps(this as *mut Assembler, dst, src1, src2, mask);
        } else {
            Assembler::blendvps_XMMRegister(this as *mut Assembler, dst, src2);
        }
    }

    pub unsafe fn Pblendvb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpblendvb(this as *mut Assembler, dst, src1, src2, mask);
        } else {
            Assembler::pblendvb(this as *mut Assembler, dst, src2);
        }
    }

    /// Shufps that will mov src1 into dst if AVX is not supported.
    pub unsafe fn Shufps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vshufps(this as *mut Assembler, dst, src1, src2, imm8);
        } else {
            if dst.base.op_ne(src1.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            }
            Assembler::shufps(this as *mut Assembler, dst, src2, imm8);
        }
    }

    pub unsafe fn Pshufd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        if shuffle == 0 && CpuFeatures::IsSupported(AVX2) && src.base.code() > 7 {
            Assembler::vpbroadcastd_XMMRegister_XMMRegister(this as *mut Assembler, dst, src);
            return;
        }
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpshufd_XMMRegister(this as *mut Assembler, dst, src, shuffle);
        } else {
            Assembler::pshufd_XMMRegister(this as *mut Assembler, dst, src, shuffle);
        }
    }

    pub unsafe fn Pshufd(this: *mut Self, dst: XMMRegister, src: Operand, shuffle: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpshufd(this as *mut Assembler, dst, src, shuffle);
        } else {
            Assembler::pshufd(this as *mut Assembler, dst, src, shuffle);
        }
    }

    pub unsafe fn F64x2ExtractLane(this: *mut Self, dst: XMMRegister, src: XMMRegister, lane: u8) {
        if lane == 0 {
            if dst.base.op_ne(src.base) {
                Self::Movaps_XMMRegister_XMMRegister(this, dst, src);
            }
        } else if CpuFeatures::IsSupported(AVX) {
            // Pass src as operand to avoid false-dependency on dst.
            Assembler::vmovhlps(this as *mut Assembler, dst, src, src);
        } else {
            Assembler::movhlps(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn F64x2ReplaceLane(this: *mut Self, dst: XMMRegister, src: XMMRegister, rep: XMMRegister, lane: u8) {
        if CpuFeatures::IsSupported(AVX) {
            if lane == 0 {
                Assembler::vmovsd_XMMRegister_XMMRegister_XMMRegister(this as *mut Assembler, dst, src, rep);
            } else {
                Assembler::vmovlhps(this as *mut Assembler, dst, src, rep);
            }
        } else {
            if dst.base.op_ne(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            }
            if lane == 0 {
                Assembler::movsd_XMMRegister_XMMRegister(this as *mut Assembler, dst, rep);
            } else {
                Assembler::movlhps(this as *mut Assembler, dst, rep);
            }
        }
    }

    pub unsafe fn F32x4Min(
        this: *mut Self,
        dst: XMMRegister,
        mut lhs: XMMRegister,
        mut rhs: XMMRegister,
        scratch: XMMRegister,
    ) {
        // The minps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform minps in both orders, merge the results, and adjust.
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vminps_XMMRegister(this as *mut Assembler, scratch, lhs, rhs);
            Assembler::vminps_XMMRegister(this as *mut Assembler, dst, rhs, lhs);
        } else if dst.base.op_eq(lhs.base) || dst.base.op_eq(rhs.base) {
            let src = *if dst.base.op_eq(lhs.base) { &raw mut rhs } else { &raw mut lhs };
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src);
            Assembler::minps_XMMRegister(this as *mut Assembler, scratch, dst);
            Assembler::minps_XMMRegister(this as *mut Assembler, dst, src);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, lhs);
            Assembler::minps_XMMRegister(this as *mut Assembler, scratch, rhs);
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, rhs);
            Assembler::minps_XMMRegister(this as *mut Assembler, dst, lhs);
        }
        // Propagate -0's and NaNs, which may be non-canonical.
        Self::Orps_XMMRegister_XMMRegister(this, scratch, dst);
        // Canonicalize NaNs by quieting and clearing the payload.
        Self::Cmpunordps_XMMRegister_999a(this, dst, dst, scratch);
        Self::Orps_XMMRegister_XMMRegister(this, scratch, dst);
        Self::Psrld_XMMRegister_XMMRegister_u8(this, dst, dst, 10);
        Self::Andnps_XMMRegister_3a47(this, dst, dst, scratch);
    }

    pub unsafe fn F32x4Max(
        this: *mut Self,
        dst: XMMRegister,
        mut lhs: XMMRegister,
        mut rhs: XMMRegister,
        scratch: XMMRegister,
    ) {
        // The maxps instruction doesn't propagate NaNs and +0's in its first
        // operand. Perform maxps in both orders, merge the results, and adjust.
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmaxps_XMMRegister(this as *mut Assembler, scratch, lhs, rhs);
            Assembler::vmaxps_XMMRegister(this as *mut Assembler, dst, rhs, lhs);
        } else if dst.base.op_eq(lhs.base) || dst.base.op_eq(rhs.base) {
            let src = *if dst.base.op_eq(lhs.base) { &raw mut rhs } else { &raw mut lhs };
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src);
            Assembler::maxps_XMMRegister(this as *mut Assembler, scratch, dst);
            Assembler::maxps_XMMRegister(this as *mut Assembler, dst, src);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, lhs);
            Assembler::maxps_XMMRegister(this as *mut Assembler, scratch, rhs);
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, rhs);
            Assembler::maxps_XMMRegister(this as *mut Assembler, dst, lhs);
        }
        // Find discrepancies.
        Self::Xorps_XMMRegister_XMMRegister(this, dst, scratch);
        // Propagate NaNs, which may be non-canonical.
        Self::Orps_XMMRegister_XMMRegister(this, scratch, dst);
        // Propagate sign discrepancy and (subtle) quiet NaNs.
        Self::Subps_XMMRegister_7398(this, scratch, scratch, dst);
        // Canonicalize NaNs by clearing the payload. Sign is non-deterministic.
        Self::Cmpunordps_XMMRegister_999a(this, dst, dst, scratch);
        Self::Psrld_XMMRegister_XMMRegister_u8(this, dst, dst, 10);
        Self::Andnps_XMMRegister_3a47(this, dst, dst, scratch);
    }

    pub unsafe fn F64x2Min(
        this: *mut Self,
        dst: XMMRegister,
        mut lhs: XMMRegister,
        mut rhs: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            // The minpd instruction doesn't propagate NaNs and +0's in its first
            // operand. Perform minpd in both orders, merge the resuls, and adjust.
            Assembler::vminpd_XMMRegister(this as *mut Assembler, scratch, lhs, rhs);
            Assembler::vminpd_XMMRegister(this as *mut Assembler, dst, rhs, lhs);
            // propagate -0's and NaNs, which may be non-canonical.
            Assembler::vorpd_XMMRegister(this as *mut Assembler, scratch, scratch, dst);
            // Canonicalize NaNs by quieting and clearing the payload.
            Assembler::vcmpunordpd_XMMRegister(this as *mut Assembler, dst, dst, scratch);
            Assembler::vorpd_XMMRegister(this as *mut Assembler, scratch, scratch, dst);
            Assembler::vpsrlq(this as *mut Assembler, dst, dst, 13);
            Assembler::vandnpd_XMMRegister(this as *mut Assembler, dst, dst, scratch);
        } else {
            // Compare lhs with rhs, and rhs with lhs, and have the results in scratch
            // and dst. If dst overlaps with lhs or rhs, we can save a move.
            if dst.base.op_eq(lhs.base) || dst.base.op_eq(rhs.base) {
                let src = *if dst.base.op_eq(lhs.base) { &raw mut rhs } else { &raw mut lhs };
                Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src);
                Assembler::minpd_XMMRegister(this as *mut Assembler, scratch, dst);
                Assembler::minpd_XMMRegister(this as *mut Assembler, dst, src);
            } else {
                Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, lhs);
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, rhs);
                Assembler::minpd_XMMRegister(this as *mut Assembler, scratch, rhs);
                Assembler::minpd_XMMRegister(this as *mut Assembler, dst, lhs);
            }
            Assembler::orpd_XMMRegister(this as *mut Assembler, scratch, dst);
            Assembler::cmpunordpd_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::orpd_XMMRegister(this as *mut Assembler, scratch, dst);
            Assembler::psrlq(this as *mut Assembler, dst, 13);
            Assembler::andnpd_XMMRegister(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn F64x2Max(
        this: *mut Self,
        dst: XMMRegister,
        mut lhs: XMMRegister,
        mut rhs: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            // The maxpd instruction doesn't propagate NaNs and +0's in its first
            // operand. Perform maxpd in both orders, merge the resuls, and adjust.
            Assembler::vmaxpd_XMMRegister(this as *mut Assembler, scratch, lhs, rhs);
            Assembler::vmaxpd_XMMRegister(this as *mut Assembler, dst, rhs, lhs);
            // Find discrepancies.
            Assembler::vxorpd_XMMRegister(this as *mut Assembler, dst, dst, scratch);
            // Propagate NaNs, which may be non-canonical.
            Assembler::vorpd_XMMRegister(this as *mut Assembler, scratch, scratch, dst);
            // Propagate sign discrepancy and (subtle) quiet NaNs.
            Assembler::vsubpd_XMMRegister(this as *mut Assembler, scratch, scratch, dst);
            // Canonicalize NaNs by clearing the payload. Sign is non-deterministic.
            Assembler::vcmpunordpd_XMMRegister(this as *mut Assembler, dst, dst, scratch);
            Assembler::vpsrlq(this as *mut Assembler, dst, dst, 13);
            Assembler::vandnpd_XMMRegister(this as *mut Assembler, dst, dst, scratch);
        } else {
            if dst.base.op_eq(lhs.base) || dst.base.op_eq(rhs.base) {
                let src = *if dst.base.op_eq(lhs.base) { &raw mut rhs } else { &raw mut lhs };
                Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src);
                Assembler::maxpd_XMMRegister(this as *mut Assembler, scratch, dst);
                Assembler::maxpd_XMMRegister(this as *mut Assembler, dst, src);
            } else {
                Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, lhs);
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, rhs);
                Assembler::maxpd_XMMRegister(this as *mut Assembler, scratch, rhs);
                Assembler::maxpd_XMMRegister(this as *mut Assembler, dst, lhs);
            }
            Assembler::xorpd_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::orpd_XMMRegister(this as *mut Assembler, scratch, dst);
            Assembler::subpd_XMMRegister(this as *mut Assembler, scratch, dst);
            Assembler::cmpunordpd_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::psrlq(this as *mut Assembler, dst, 13);
            Assembler::andnpd_XMMRegister(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn F32x4Splat(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX2) {
            Assembler::vbroadcastss_XMMRegister(this as *mut Assembler, dst, src);
        } else if CpuFeatures::IsSupported(AVX) {
            Assembler::vshufps(this as *mut Assembler, dst, src, src, 0);
        } else if dst.base.op_eq(src.base) {
            // 1 byte shorter than pshufd.
            Assembler::shufps(this as *mut Assembler, dst, src, 0);
        } else {
            Assembler::pshufd_XMMRegister(this as *mut Assembler, dst, src, 0);
        }
    }

    pub unsafe fn F32x4ExtractLane(this: *mut Self, dst: XMMRegister, src: XMMRegister, lane: u8) {
        // These instructions are shorter than insertps, but will leave junk in
        // the top lanes of dst.
        if lane == 0 {
            if dst.base.op_ne(src.base) {
                Self::Movaps_XMMRegister_XMMRegister(this, dst, src);
            }
        } else if lane == 1 {
            Self::Movshdup_XMMRegister_XMMRegister(this, dst, src);
        } else if lane == 2 && dst.base.op_eq(src.base) {
            // Check dst == src to avoid false dependency on dst.
            Self::Movhlps_XMMRegister_XMMRegister(this, dst, src);
        } else if dst.base.op_eq(src.base) {
            Self::Shufps(this, dst, src, src, lane);
        } else {
            Self::Pshufd_XMMRegister(this, dst, src, lane);
        }
    }

    pub unsafe fn S128Store32Lane(this: *mut Self, dst: Operand, src: XMMRegister, laneidx: u8) {
        if laneidx == 0 {
            Self::Movss_Operand_XMMRegister(this, dst, src);
        } else {
            Self::Extractps_Operand_XMMRegister_u8(this, dst, src, laneidx);
        }
    }

    pub unsafe fn I8x16SplatPreAvx2_Operand(this: *mut Self, dst: XMMRegister, src: Operand, scratch: XMMRegister) {
        Self::Movd_XMMRegister_Operand(this, dst, src);
        Self::Xorps_XMMRegister_XMMRegister(this, scratch, scratch);
        Self::Pshufb_XMMRegister(this, dst, scratch);
    }

    pub unsafe fn I8x16SplatPreAvx2_Register(this: *mut Self, dst: XMMRegister, src: Register, scratch: XMMRegister) {
        Self::Movd_XMMRegister_Register(this, dst, src);
        Self::Xorps_XMMRegister_XMMRegister(this, scratch, scratch);
        Self::Pshufb_XMMRegister(this, dst, scratch);
    }

    pub unsafe fn I8x16Splat_Register(this: *mut Self, dst: XMMRegister, src: Register, scratch: XMMRegister) {
        if CpuFeatures::IsSupported(AVX2) {
            Self::Movd_XMMRegister_Register(this, scratch, src);
            Assembler::vpbroadcastb_XMMRegister_XMMRegister(this as *mut Assembler, dst, scratch);
        } else {
            Self::I8x16SplatPreAvx2_Register(this, dst, src, scratch);
        }
    }

    pub unsafe fn I8x16Splat(this: *mut Self, dst: XMMRegister, src: Operand, scratch: XMMRegister) {
        if CpuFeatures::IsSupported(AVX2) {
            Assembler::vpbroadcastb_XMMRegister_Operand(this as *mut Assembler, dst, src);
        } else {
            Self::I8x16SplatPreAvx2_Operand(this, dst, src, scratch);
        }
    }

    pub unsafe fn I8x16Shl(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        src2: u8,
        tmp1: Register,
        tmp2: XMMRegister,
    ) {
        // Perform 16-bit shift, then mask away low bits.
        if !CpuFeatures::IsSupported(AVX) && dst.base.op_ne(src1.base) {
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            src1 = dst;
        }
        let shift = truncate_to_int3_u8(src2);
        Self::Psllw_XMMRegister_XMMRegister_u8(this, dst, src1, shift);
        let bmask = 0xffi32.wrapping_shl(shift as u32) as u8;
        let mask = ((bmask as u32) << 24) | ((bmask as u32) << 16) | ((bmask as u32) << 8) | bmask as u32;
        Self::Move(this, tmp1, mask);
        Self::Movd_XMMRegister_Register(this, tmp2, tmp1);
        Self::Pshufd_XMMRegister(this, tmp2, tmp2, 0);
        Self::Pand_XMMRegister_XMMRegister(this, dst, tmp2);
    }

    pub unsafe fn I8x16Shl_Register(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        src2: Register,
        tmp1: Register,
        tmp2: XMMRegister,
        tmp3: XMMRegister,
    ) {
        // Take shift value modulo 8.
        Self::Move_Register(this, tmp1, src2);
        Self::And(this, tmp1, Immediate::new(7));
        Self::Add(this, tmp1, Immediate::new(8));
        // Create a mask to unset high bits.
        Self::Movd_XMMRegister_Register(this, tmp3, tmp1);
        Self::Pcmpeqd_XMMRegister_XMMRegister(this, tmp2, tmp2);
        Self::Psrlw_XMMRegister_d274(this, tmp2, tmp2, tmp3);
        Self::Packuswb_XMMRegister_XMMRegister(this, tmp2, tmp2);
        if !CpuFeatures::IsSupported(AVX) && dst.base.op_ne(src1.base) {
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            src1 = dst;
        }
        // Mask off the unwanted bits before word-shifting.
        Self::Pand_XMMRegister_b904(this, dst, src1, tmp2);
        Self::Add(this, tmp1, Immediate::new(-8));
        Self::Movd_XMMRegister_Register(this, tmp3, tmp1);
        Self::Psllw_XMMRegister_e8f7(this, dst, dst, tmp3);
    }

    pub unsafe fn I8x16ShrS(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: u8, tmp: XMMRegister) {
        let mut shift = truncate_to_int3_u8(src2);
        // Optimization for shift == 7, replicating the sign bit across the vector.
        // This is a common pattern for sign extension.
        if shift == 7 {
            if dst.base.op_eq(src1.base) {
                Self::Pxor_XMMRegister_XMMRegister(this, tmp, tmp);
                Self::Pcmpgtb_XMMRegister_XMMRegister(this, tmp, src1);
                Self::Movaps_XMMRegister_XMMRegister(this, dst, tmp);
            } else {
                Self::Pxor_XMMRegister_XMMRegister(this, dst, dst);
                Self::Pcmpgtb_XMMRegister_XMMRegister(this, dst, src1);
            }
            return;
        }
        // Unpack bytes into words, do word (16-bit) shifts, and repack.
        shift = shift.wrapping_add(8);
        Self::Punpckhbw_XMMRegister_XMMRegister(this, tmp, src1);
        Self::Punpcklbw_XMMRegister_XMMRegister(this, dst, src1);
        Self::Psraw_XMMRegister_u8(this, tmp, shift);
        Self::Psraw_XMMRegister_u8(this, dst, shift);
        Self::Packsswb_XMMRegister_XMMRegister(this, dst, tmp);
    }

    pub unsafe fn I8x16ShrS_Register(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        tmp1: Register,
        tmp2: XMMRegister,
        tmp3: XMMRegister,
    ) {
        // Unpack the bytes into words, do arithmetic shifts, and repack.
        Self::Punpckhbw_XMMRegister_XMMRegister(this, tmp2, src1);
        Self::Punpcklbw_XMMRegister_XMMRegister(this, dst, src1);
        // Prepare shift value
        Self::Move_Register(this, tmp1, src2);
        // Take shift value modulo 8.
        Self::And(this, tmp1, Immediate::new(7));
        Self::Add(this, tmp1, Immediate::new(8));
        Self::Movd_XMMRegister_Register(this, tmp3, tmp1);
        Self::Psraw_XMMRegister_XMMRegister(this, tmp2, tmp3);
        Self::Psraw_XMMRegister_XMMRegister(this, dst, tmp3);
        Self::Packsswb_XMMRegister_XMMRegister(this, dst, tmp2);
    }

    pub unsafe fn I8x16ShrU(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        src2: u8,
        tmp1: Register,
        tmp2: XMMRegister,
    ) {
        if !CpuFeatures::IsSupported(AVX) && dst.base.op_ne(src1.base) {
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            src1 = dst;
        }
        // Perform 16-bit shift, then mask away high bits.
        let shift = truncate_to_int3_u8(src2);
        Self::Psrlw_XMMRegister_XMMRegister_u8(this, dst, src1, shift);
        let bmask = 0xffi32.wrapping_shr(shift as u32) as u8;
        let mask = ((bmask as u32) << 24) | ((bmask as u32) << 16) | ((bmask as u32) << 8) | bmask as u32;
        Self::Move(this, tmp1, mask);
        Self::Movd_XMMRegister_Register(this, tmp2, tmp1);
        Self::Pshufd_XMMRegister(this, tmp2, tmp2, 0);
        Self::Pand_XMMRegister_XMMRegister(this, dst, tmp2);
    }

    pub unsafe fn I8x16ShrU_Register(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        tmp1: Register,
        tmp2: XMMRegister,
        tmp3: XMMRegister,
    ) {
        // Unpack the bytes into words, do logical shifts, and repack.
        Self::Punpckhbw_XMMRegister_XMMRegister(this, tmp2, src1);
        Self::Punpcklbw_XMMRegister_XMMRegister(this, dst, src1);
        // Prepare shift value.
        Self::Move_Register(this, tmp1, src2);
        // Take shift value modulo 8.
        Self::And(this, tmp1, Immediate::new(7));
        Self::Add(this, tmp1, Immediate::new(8));
        Self::Movd_XMMRegister_Register(this, tmp3, tmp1);
        Self::Psrlw_XMMRegister_XMMRegister(this, tmp2, tmp3);
        Self::Psrlw_XMMRegister_XMMRegister(this, dst, tmp3);
        Self::Packuswb_XMMRegister_XMMRegister(this, dst, tmp2);
    }

    pub unsafe fn I16x8SplatPreAvx2_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::Movd_XMMRegister_Operand(this, dst, src);
        Self::Pshuflw_XMMRegister_XMMRegister_u8(this, dst, dst, 0);
        Self::Punpcklqdq_XMMRegister_XMMRegister(this, dst, dst);
    }

    pub unsafe fn I16x8SplatPreAvx2_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        Self::Movd_XMMRegister_Register(this, dst, src);
        Self::Pshuflw_XMMRegister_XMMRegister_u8(this, dst, dst, 0);
        Self::Punpcklqdq_XMMRegister_XMMRegister(this, dst, dst);
    }

    pub unsafe fn I16x8Splat_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        if CpuFeatures::IsSupported(AVX2) {
            Self::Movd_XMMRegister_Register(this, dst, src);
            Assembler::vpbroadcastw_XMMRegister_XMMRegister(this as *mut Assembler, dst, dst);
        } else {
            Self::I16x8SplatPreAvx2_Register(this, dst, src);
        }
    }

    pub unsafe fn I16x8Splat(this: *mut Self, dst: XMMRegister, src: Operand) {
        if CpuFeatures::IsSupported(AVX2) {
            Assembler::vpbroadcastw_XMMRegister_Operand(this as *mut Assembler, dst, src);
        } else {
            Self::I16x8SplatPreAvx2_Operand(this, dst, src);
        }
    }

    pub unsafe fn I16x8ExtMulLow(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
        is_signed: bool,
    ) {
        if is_signed {
            Self::Pmovsxbw_XMMRegister_XMMRegister(this, scratch, src1);
        } else {
            Self::Pmovzxbw_XMMRegister_XMMRegister(this, scratch, src1);
        }
        if is_signed {
            Self::Pmovsxbw_XMMRegister_XMMRegister(this, dst, src2);
        } else {
            Self::Pmovzxbw_XMMRegister_XMMRegister(this, dst, src2);
        }
        Self::Pmullw_XMMRegister_XMMRegister(this, dst, scratch);
    }

    pub unsafe fn I16x8ExtMulHighS(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        mut src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpunpckhbw_XMMRegister(this as *mut Assembler, scratch, src1, src1);
            Assembler::vpsraw(this as *mut Assembler, scratch, scratch, 8);
            Assembler::vpunpckhbw_XMMRegister(this as *mut Assembler, dst, src2, src2);
            Assembler::vpsraw(this as *mut Assembler, dst, dst, 8);
            Assembler::vpmullw_XMMRegister(this as *mut Assembler, dst, dst, scratch);
        } else {
            if dst.base.op_eq(src2.base) && src1.base.op_ne(src2.base) {
                __Cr_swap_T_T_41_4e003::<XMMRegister>(&raw mut src1, &raw mut src2);
            } else if dst.base.op_ne(src1.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            }
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src2);
            Assembler::punpckhbw_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::psraw(this as *mut Assembler, dst, 8);
            Assembler::punpckhbw_XMMRegister(this as *mut Assembler, scratch, scratch);
            Assembler::psraw(this as *mut Assembler, scratch, 8);
            Assembler::pmullw_XMMRegister(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn I16x8ExtMulHighU(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        mut src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        // The logic here is slightly complicated to handle all the cases of register
        // aliasing. This allows flexibility for callers in TurboFan and Liftoff.
        if CpuFeatures::IsSupported(AVX) {
            if src1.base.op_eq(src2.base) {
                Assembler::vpxor_XMMRegister(this as *mut Assembler, scratch, scratch, scratch);
                Assembler::vpunpckhbw_XMMRegister(this as *mut Assembler, dst, src1, scratch);
                Assembler::vpmullw_XMMRegister(this as *mut Assembler, dst, dst, dst);
            } else {
                if dst.base.op_eq(src2.base) {
                    // We overwrite dst, then use src2, so swap src1 and src2.
                    __Cr_swap_T_T_41_4e003::<XMMRegister>(&raw mut src1, &raw mut src2);
                }
                Assembler::vpxor_XMMRegister(this as *mut Assembler, scratch, scratch, scratch);
                Assembler::vpunpckhbw_XMMRegister(this as *mut Assembler, dst, src1, scratch);
                Assembler::vpunpckhbw_XMMRegister(this as *mut Assembler, scratch, src2, scratch);
                Assembler::vpmullw_XMMRegister(this as *mut Assembler, dst, dst, scratch);
            }
        } else if src1.base.op_eq(src2.base) {
            Assembler::xorps_XMMRegister(this as *mut Assembler, scratch, scratch);
            if dst.base.op_ne(src1.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            }
            Assembler::punpckhbw_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::pmullw_XMMRegister(this as *mut Assembler, dst, dst);
        } else {
            // When dst == src1, nothing special needs to be done.
            // When dst == src2, swap src1 and src2, since we overwrite dst.
            // When dst is unique, copy src1 to dst first.
            if dst.base.op_eq(src2.base) {
                __Cr_swap_T_T_41_4e003::<XMMRegister>(&raw mut src1, &raw mut src2);
                // Now, dst == src1.
            } else if dst.base.op_ne(src1.base) {
                // dst != src1 && dst != src2.
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            }
            Assembler::xorps_XMMRegister(this as *mut Assembler, scratch, scratch);
            Assembler::punpckhbw_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::punpckhbw_XMMRegister(this as *mut Assembler, scratch, src2);
            Assembler::psrlw(this as *mut Assembler, scratch, 8);
            Assembler::pmullw_XMMRegister(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn I16x8SConvertI8x16High(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            // src = |a|b|c|d|e|f|g|h|i|j|k|l|m|n|o|p| (high)
            // dst = |i|i|j|j|k|k|l|l|m|m|n|n|o|o|p|p|
            Assembler::vpunpckhbw_XMMRegister(this as *mut Assembler, dst, src, src);
            Assembler::vpsraw(this as *mut Assembler, dst, dst, 8);
        } else if dst.base.op_eq(src.base) {
            // 2 bytes shorter than pshufd, but has depdency on dst.
            Assembler::movhlps(this as *mut Assembler, dst, src);
            Assembler::pmovsxbw_XMMRegister(this as *mut Assembler, dst, dst);
        } else {
            // No dependency on dst.
            Assembler::pshufd_XMMRegister(this as *mut Assembler, dst, src, 0xEE);
            Assembler::pmovsxbw_XMMRegister(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn I16x8UConvertI8x16High(
        this: *mut Self,
        mut dst: XMMRegister,
        src: XMMRegister,
        mut scratch: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            // tmp = |0|0|0|0|0|0|0|0 | 0|0|0|0|0|0|0|0|
            // src = |a|b|c|d|e|f|g|h | i|j|k|l|m|n|o|p|
            // dst = |0|a|0|b|0|c|0|d | 0|e|0|f|0|g|0|h|
            let tmp = *if dst.base.op_eq(src.base) { &raw mut scratch } else { &raw mut dst };
            Assembler::vpxor_XMMRegister(this as *mut Assembler, tmp, tmp, tmp);
            Assembler::vpunpckhbw_XMMRegister(this as *mut Assembler, dst, src, tmp);
        } else if dst.base.op_eq(src.base) {
            // xorps can be executed on more ports than pshufd.
            Assembler::xorps_XMMRegister(this as *mut Assembler, scratch, scratch);
            Assembler::punpckhbw_XMMRegister(this as *mut Assembler, dst, scratch);
        } else {
            // No dependency on dst.
            Assembler::pshufd_XMMRegister(this as *mut Assembler, dst, src, 0xEE);
            Assembler::pmovzxbw_XMMRegister(this as *mut Assembler, dst, dst);
        }
    }

    /// Will move src1 to dst if AVX is not supported.
    pub unsafe fn I16x8Q15MulRSatS(
        this: *mut Self,
        dst: XMMRegister,
        mut src1: XMMRegister,
        mut src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        // k = i16x8.splat(0x8000)
        Self::Pcmpeqd_XMMRegister_XMMRegister(this, scratch, scratch);
        Self::Psllw_XMMRegister_XMMRegister_u8(this, scratch, scratch, 15);
        if !CpuFeatures::IsSupported(AVX) && dst.base.op_ne(src1.base) {
            if dst.base.op_eq(src2.base) {
                __Cr_swap_T_T_41_4e003::<XMMRegister>(&raw mut src1, &raw mut src2);
            } else {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
                src1 = dst;
            }
        }
        Self::Pmulhrsw_XMMRegister_b4d0(this, dst, src1, src2);
        Self::Pcmpeqw_XMMRegister_XMMRegister(this, scratch, dst);
        Self::Pxor_XMMRegister_XMMRegister(this, dst, scratch);
    }

    pub unsafe fn I16x8DotI8x16I7x16S(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmaddubsw_XMMRegister(this as *mut Assembler, dst, src2, src1);
        } else {
            if dst.base.op_ne(src2.base) {
                Assembler::movdqa_XMMRegister_XMMRegister(this as *mut Assembler, dst, src2);
            }
            Assembler::pmaddubsw_XMMRegister(this as *mut Assembler, dst, src1);
        }
    }

    pub unsafe fn I32x4DotI8x16I7x16AddS(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        scratch: XMMRegister,
        splat_reg: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX_VNNI_INT8) {
            if dst.base.op_eq(src3.base) {
                Assembler::vpdpbssd(this as *mut Assembler, dst, src2, src1);
            } else {
                Self::Movdqa_XMMRegister_XMMRegister(this, dst, src3);
                Assembler::vpdpbssd(this as *mut Assembler, dst, src2, src1);
            }
            return;
        } else if CpuFeatures::IsSupported(AVX_VNNI) {
            if dst.base.op_eq(src3.base) {
                Assembler::vpdpbusd(this as *mut Assembler, dst, src2, src1);
            } else {
                Self::Movdqa_XMMRegister_XMMRegister(this, dst, src3);
                Assembler::vpdpbusd(this as *mut Assembler, dst, src2, src1);
            }
            return;
        }
        // k = i16x8.splat(1)
        Self::Pcmpeqd_XMMRegister_XMMRegister(this, splat_reg, splat_reg);
        Self::Psrlw_XMMRegister_XMMRegister_u8(this, splat_reg, splat_reg, 15);
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmaddubsw_XMMRegister(this as *mut Assembler, scratch, src2, src1);
        } else {
            Assembler::movdqa_XMMRegister_XMMRegister(this as *mut Assembler, scratch, src2);
            Assembler::pmaddubsw_XMMRegister(this as *mut Assembler, scratch, src1);
        }
        Self::Pmaddwd_XMMRegister_XMMRegister(this, scratch, splat_reg);
        if dst.base.op_eq(src3.base) {
            Self::Paddd_XMMRegister_XMMRegister(this, dst, scratch);
        } else {
            Self::Movdqa_XMMRegister_XMMRegister(this, dst, src3);
            Self::Paddd_XMMRegister_XMMRegister(this, dst, scratch);
        }
    }

    pub unsafe fn I32x4ExtAddPairwiseI16x8U(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            // src = |a|b|c|d|e|f|g|h| (low)
            // scratch = |0|a|0|c|0|e|0|g|
            Assembler::vpsrld(this as *mut Assembler, tmp, src, 16);
            // dst = |0|b|0|d|0|f|0|h|
            Assembler::vpblendw_XMMRegister(this as *mut Assembler, dst, src, tmp, 0xAA);
            // dst = |a+b|c+d|e+f|g+h|
            Assembler::vpaddd_XMMRegister(this as *mut Assembler, dst, tmp, dst);
        } else if CpuFeatures::IsSupported(SSE4_1) {
            // There is a potentially better lowering if we get rip-relative
            // constants, see https://github.com/WebAssembly/simd/pull/380.
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp, src);
            Assembler::psrld(this as *mut Assembler, tmp, 16);
            if dst.base.op_ne(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            }
            Assembler::pblendw_XMMRegister(this as *mut Assembler, dst, tmp, 0xAA);
            Assembler::paddd_XMMRegister(this as *mut Assembler, dst, tmp);
        } else {
            // src = |a|b|c|d|e|f|g|h|
            // tmp = i32x4.splat(0x0000FFFF)
            Assembler::pcmpeqd_XMMRegister(this as *mut Assembler, tmp, tmp);
            Assembler::psrld(this as *mut Assembler, tmp, 16);
            // tmp =|0|b|0|d|0|f|0|h|
            Assembler::andps_XMMRegister(this as *mut Assembler, tmp, src);
            // dst = |0|a|0|c|0|e|0|g|
            if dst.base.op_ne(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            }
            Assembler::psrld(this as *mut Assembler, dst, 16);
            // dst = |a+b|c+d|e+f|g+h|
            Assembler::paddd_XMMRegister(this as *mut Assembler, dst, tmp);
        }
    }

    /// Requires that dst == src1 if AVX is not supported.
    /// 1. Multiply low word into scratch.
    /// 2. Multiply high word (can be signed or unsigned) into dst.
    /// 3. Unpack and interleave scratch and dst into dst.
    pub unsafe fn I32x4ExtMul(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
        low: bool,
        is_signed: bool,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmullw_XMMRegister(this as *mut Assembler, scratch, src1, src2);
            if is_signed {
                Assembler::vpmulhw_XMMRegister(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vpmulhuw_XMMRegister(this as *mut Assembler, dst, src1, src2);
            }
            if low {
                Assembler::vpunpcklwd_XMMRegister(this as *mut Assembler, dst, scratch, dst);
            } else {
                Assembler::vpunpckhwd_XMMRegister(this as *mut Assembler, dst, scratch, dst);
            }
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src1);
            Assembler::pmullw_XMMRegister(this as *mut Assembler, dst, src2);
            if is_signed {
                Assembler::pmulhw_XMMRegister(this as *mut Assembler, scratch, src2);
            } else {
                Assembler::pmulhuw_XMMRegister(this as *mut Assembler, scratch, src2);
            }
            if low {
                Assembler::punpcklwd_XMMRegister(this as *mut Assembler, dst, scratch);
            } else {
                Assembler::punpckhwd_XMMRegister(this as *mut Assembler, dst, scratch);
            }
        }
    }

    pub unsafe fn I32x4SConvertI16x8High(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            // src = |a|b|c|d|e|f|g|h| (high)
            // dst = |e|e|f|f|g|g|h|h|
            Assembler::vpunpckhwd_XMMRegister(this as *mut Assembler, dst, src, src);
            Assembler::vpsrad(this as *mut Assembler, dst, dst, 16);
        } else if dst.base.op_eq(src.base) {
            // 2 bytes shorter than pshufd, but has depdency on dst.
            Assembler::movhlps(this as *mut Assembler, dst, src);
            Assembler::pmovsxwd_XMMRegister(this as *mut Assembler, dst, dst);
        } else {
            // No dependency on dst.
            Assembler::pshufd_XMMRegister(this as *mut Assembler, dst, src, 0xEE);
            Assembler::pmovsxwd_XMMRegister(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn I32x4UConvertI16x8High(
        this: *mut Self,
        mut dst: XMMRegister,
        src: XMMRegister,
        mut scratch: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            // scratch = |0|0|0|0|0|0|0|0|
            // src     = |a|b|c|d|e|f|g|h|
            // dst     = |0|a|0|b|0|c|0|d|
            let tmp = *if dst.base.op_eq(src.base) { &raw mut scratch } else { &raw mut dst };
            Assembler::vpxor_XMMRegister(this as *mut Assembler, tmp, tmp, tmp);
            Assembler::vpunpckhwd_XMMRegister(this as *mut Assembler, dst, src, tmp);
        } else if dst.base.op_eq(src.base) {
            // xorps can be executed on more ports than pshufd.
            Assembler::xorps_XMMRegister(this as *mut Assembler, scratch, scratch);
            Assembler::punpckhwd_XMMRegister(this as *mut Assembler, dst, scratch);
        } else {
            // No dependency on dst.
            Assembler::pshufd_XMMRegister(this as *mut Assembler, dst, src, 0xEE);
            Assembler::pmovzxwd_XMMRegister(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn I64x2Neg(this: *mut Self, dst: XMMRegister, mut src: XMMRegister, mut scratch: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpxor_XMMRegister(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpsubq_XMMRegister(this as *mut Assembler, dst, scratch, src);
        } else {
            if dst.base.op_eq(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src);
                __Cr_swap_T_T_41_4e003::<XMMRegister>(&raw mut src, &raw mut scratch);
            }
            Assembler::pxor_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::psubq_XMMRegister(this as *mut Assembler, dst, src);
        }
    }

    pub unsafe fn I64x2AbsPreAvx10(this: *mut Self, mut dst: XMMRegister, src: XMMRegister, mut scratch: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            let tmp = *if dst.base.op_eq(src.base) { &raw mut scratch } else { &raw mut dst };
            Assembler::vpxor_XMMRegister(this as *mut Assembler, tmp, tmp, tmp);
            Assembler::vpsubq_XMMRegister(this as *mut Assembler, tmp, tmp, src);
            Assembler::vblendvpd(this as *mut Assembler, dst, src, tmp, src);
        } else {
            Assembler::movshdup(this as *mut Assembler, scratch, src);
            if dst.base.op_ne(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            }
            Assembler::psrad(this as *mut Assembler, scratch, 31);
            Assembler::xorps_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::psubq_XMMRegister(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn I64x2GtS(
        this: *mut Self,
        dst: XMMRegister,
        src0: XMMRegister,
        src1: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpcmpgtq_XMMRegister(this as *mut Assembler, dst, src0, src1);
        } else if CpuFeatures::IsSupported(SSE4_2) {
            if dst.base.op_eq(src0.base) {
                Assembler::pcmpgtq_XMMRegister(this as *mut Assembler, dst, src1);
            } else if dst.base.op_eq(src1.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src0);
                Assembler::pcmpgtq_XMMRegister(this as *mut Assembler, scratch, src1);
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, scratch);
            } else {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src0);
                Assembler::pcmpgtq_XMMRegister(this as *mut Assembler, dst, src1);
            }
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src0);
            Assembler::psubq_XMMRegister(this as *mut Assembler, dst, src0);
            Assembler::pcmpeqd_XMMRegister(this as *mut Assembler, scratch, src1);
            Assembler::andps_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src0);
            Assembler::pcmpgtd_XMMRegister(this as *mut Assembler, scratch, src1);
            Assembler::orps_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::movshdup(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn I64x2GeS(
        this: *mut Self,
        dst: XMMRegister,
        src0: XMMRegister,
        src1: XMMRegister,
        scratch: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpcmpgtq_XMMRegister(this as *mut Assembler, dst, src1, src0);
            Assembler::vpcmpeqd_XMMRegister(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpxor_XMMRegister(this as *mut Assembler, dst, dst, scratch);
        } else if CpuFeatures::IsSupported(SSE4_2) {
            if dst.base.op_ne(src1.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            }
            Assembler::pcmpgtq_XMMRegister(this as *mut Assembler, dst, src0);
            Assembler::pcmpeqd_XMMRegister(this as *mut Assembler, scratch, scratch);
            Assembler::xorps_XMMRegister(this as *mut Assembler, dst, scratch);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src0);
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src1);
            Assembler::psubq_XMMRegister(this as *mut Assembler, dst, src1);
            Assembler::pcmpeqd_XMMRegister(this as *mut Assembler, scratch, src0);
            Assembler::andps_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, src1);
            Assembler::pcmpgtd_XMMRegister(this as *mut Assembler, scratch, src0);
            Assembler::orps_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::movshdup(this as *mut Assembler, dst, dst);
            Assembler::pcmpeqd_XMMRegister(this as *mut Assembler, scratch, scratch);
            Assembler::xorps_XMMRegister(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn I64x2ShrSPreAvx10(
        this: *mut Self,
        dst: XMMRegister,
        mut src: XMMRegister,
        shift: u8,
        xmm_tmp: XMMRegister,
    ) {
        // Optimization for shift == 63, replicating the sign bit across the vector.
        // This is a common pattern for sign extension.
        if shift == 63 {
            // Broadcast the sign bit (high dword) of each qword to both dwords.
            Self::Pshufd_XMMRegister(this, dst, src, 0xf5);
            // Arithmetic shift to fill the entire lane with the sign bit.
            Self::Psrad_XMMRegister_u8(this, dst, 31);
            return;
        }
        // Use logical right shift to emulate arithmetic right shifts:
        // Given:
        // signed >> c
        //   == (signed + 2^63 - 2^63) >> c
        //   == ((signed + 2^63) >> c) - (2^63 >> c)
        //                                ^^^^^^^^^
        //                                 xmm_tmp
        // signed + 2^63 is an unsigned number, so we can use logical right shifts.

        // xmm_tmp = wasm_i64x2_const(0x80000000'00000000).
        Self::Pcmpeqd_XMMRegister_XMMRegister(this, xmm_tmp, xmm_tmp);
        Self::Psllq_XMMRegister_u8(this, xmm_tmp, 63);
        if !CpuFeatures::IsSupported(AVX) && dst.base.op_ne(src.base) {
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            src = dst;
        }
        // Add a bias of 2^63 to convert signed to unsigned.
        // Since only highest bit changes, use pxor instead of paddq.
        Self::Pxor_XMMRegister_5d86(this, dst, src, xmm_tmp);
        // Logically shift both value and bias.
        Self::Psrlq_XMMRegister_u8(this, dst, shift);
        Self::Psrlq_XMMRegister_u8(this, xmm_tmp, shift);
        // Subtract shifted bias to convert back to signed value.
        Self::Psubq_XMMRegister_XMMRegister(this, dst, xmm_tmp);
    }

    pub unsafe fn I64x2ShrSPreAvx10_Register(
        this: *mut Self,
        dst: XMMRegister,
        mut src: XMMRegister,
        shift: Register,
        xmm_tmp: XMMRegister,
        xmm_shift: XMMRegister,
        tmp_shift: Register,
    ) {
        // tmp_shift can alias shift since we don't use shift after masking it.

        // See I64x2ShrS with constant shift for explanation of this algorithm.
        Self::Pcmpeqd_XMMRegister_XMMRegister(this, xmm_tmp, xmm_tmp);
        Self::Psllq_XMMRegister_u8(this, xmm_tmp, 63);
        // Shift modulo 64.
        Self::Move_Register(this, tmp_shift, shift);
        Self::And(this, tmp_shift, Immediate::new(0x3F));
        Self::Movd_XMMRegister_Register(this, xmm_shift, tmp_shift);
        if !CpuFeatures::IsSupported(AVX) && dst.base.op_ne(src.base) {
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            src = dst;
        }
        Self::Pxor_XMMRegister_5d86(this, dst, src, xmm_tmp);
        Self::Psrlq_XMMRegister_XMMRegister(this, dst, xmm_shift);
        Self::Psrlq_XMMRegister_XMMRegister(this, xmm_tmp, xmm_shift);
        Self::Psubq_XMMRegister_XMMRegister(this, dst, xmm_tmp);
    }

    pub unsafe fn I64x2MulPreAvx10(
        this: *mut Self,
        dst: XMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            // 1. Multiply high dword of each qword of left with right.
            Assembler::vpsrlq(this as *mut Assembler, tmp1, lhs, 32);
            Assembler::vpmuludq_XMMRegister(this as *mut Assembler, tmp1, tmp1, rhs);
            // 2. Multiply high dword of each qword of right with left.
            Assembler::vpsrlq(this as *mut Assembler, tmp2, rhs, 32);
            Assembler::vpmuludq_XMMRegister(this as *mut Assembler, tmp2, tmp2, lhs);
            // 3. Add 1 and 2, then shift left by 32 (this is the high dword of result).
            Assembler::vpaddq_XMMRegister(this as *mut Assembler, tmp2, tmp2, tmp1);
            Assembler::vpsllq(this as *mut Assembler, tmp2, tmp2, 32);
            // 4. Multiply low dwords (this is the low dword of result).
            Assembler::vpmuludq_XMMRegister(this as *mut Assembler, dst, lhs, rhs);
            // 5. Add 3 and 4.
            Assembler::vpaddq_XMMRegister(this as *mut Assembler, dst, dst, tmp2);
        } else {
            // Same algorithm as AVX version, but with moves to not overwrite inputs.
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp1, lhs);
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp2, rhs);
            Assembler::psrlq(this as *mut Assembler, tmp1, 32);
            Assembler::pmuludq_XMMRegister(this as *mut Assembler, tmp1, rhs);
            Assembler::psrlq(this as *mut Assembler, tmp2, 32);
            Assembler::pmuludq_XMMRegister(this as *mut Assembler, tmp2, lhs);
            Assembler::paddq_XMMRegister(this as *mut Assembler, tmp2, tmp1);
            Assembler::psllq(this as *mut Assembler, tmp2, 32);
            if dst.base.op_eq(rhs.base) {
                // pmuludq is commutative
                Assembler::pmuludq_XMMRegister(this as *mut Assembler, dst, lhs);
            } else {
                if dst.base.op_ne(lhs.base) {
                    Assembler::movaps_XMMRegister(this as *mut Assembler, dst, lhs);
                }
                Assembler::pmuludq_XMMRegister(this as *mut Assembler, dst, rhs);
            }
            Assembler::paddq_XMMRegister(this as *mut Assembler, dst, tmp2);
        }
    }

    /// 1. Unpack src0, src1 into even-number elements of scratch.
    /// 2. Unpack src1, src0 into even-number elements of dst.
    /// 3. Multiply 1. with 2.
    /// For non-AVX, use non-destructive pshufd instead of punpckldq/punpckhdq.
    pub unsafe fn I64x2ExtMul(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
        low: bool,
        is_signed: bool,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            if low {
                Assembler::vpunpckldq_XMMRegister(this as *mut Assembler, scratch, src1, src1);
                Assembler::vpunpckldq_XMMRegister(this as *mut Assembler, dst, src2, src2);
            } else {
                Assembler::vpunpckhdq_XMMRegister(this as *mut Assembler, scratch, src1, src1);
                Assembler::vpunpckhdq_XMMRegister(this as *mut Assembler, dst, src2, src2);
            }
            if is_signed {
                Assembler::vpmuldq_XMMRegister(this as *mut Assembler, dst, scratch, dst);
            } else {
                Assembler::vpmuludq_XMMRegister(this as *mut Assembler, dst, scratch, dst);
            }
        } else {
            let mask = if low { 0x50i32 } else { 0xFAi32 } as u8;
            Assembler::pshufd_XMMRegister(this as *mut Assembler, scratch, src1, mask);
            Assembler::pshufd_XMMRegister(this as *mut Assembler, dst, src2, mask);
            if is_signed {
                Assembler::pmuldq_XMMRegister(this as *mut Assembler, dst, scratch);
            } else {
                Assembler::pmuludq_XMMRegister(this as *mut Assembler, dst, scratch);
            }
        }
    }

    pub unsafe fn I64x2SConvertI32x4High(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpunpckhqdq_XMMRegister(this as *mut Assembler, dst, src, src);
            Assembler::vpmovsxdq_XMMRegister(this as *mut Assembler, dst, dst);
        } else {
            if dst.base.op_eq(src.base) {
                Assembler::movhlps(this as *mut Assembler, dst, src);
            } else {
                Assembler::pshufd_XMMRegister(this as *mut Assembler, dst, src, 0xEE);
            }
            Assembler::pmovsxdq_XMMRegister(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn I64x2UConvertI32x4High(this: *mut Self, dst: XMMRegister, src: XMMRegister, scratch: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpxor_XMMRegister(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpunpckhdq_XMMRegister(this as *mut Assembler, dst, src, scratch);
        } else if dst.base.op_eq(src.base) {
            // xorps can be executed on more ports than pshufd.
            Assembler::xorps_XMMRegister(this as *mut Assembler, scratch, scratch);
            Assembler::punpckhdq_XMMRegister(this as *mut Assembler, dst, scratch);
        } else {
            // No dependency on dst.
            Assembler::pshufd_XMMRegister(this as *mut Assembler, dst, src, 0xEE);
            Assembler::pmovzxdq_XMMRegister(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn S128NotPreAvx10(this: *mut Self, dst: XMMRegister, src: XMMRegister, scratch: XMMRegister) {
        if dst.base.op_eq(src.base) {
            Self::Pcmpeqd_XMMRegister_XMMRegister(this, scratch, scratch);
            Self::Pxor_XMMRegister_XMMRegister(this, dst, scratch);
        } else {
            Self::Pcmpeqd_XMMRegister_XMMRegister(this, dst, dst);
            Self::Pxor_XMMRegister_XMMRegister(this, dst, src);
        }
    }

    /// Requires dst == mask when AVX is not supported.
    pub unsafe fn S128SelectPreAvx10(
        this: *mut Self,
        dst: XMMRegister,
        mask: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        scratch: XMMRegister,
    ) {
        // v128.select = v128.or(v128.and(v1, c), v128.andnot(v2, c)).
        // pandn(x, y) = !x & y, so we have to flip the mask and input.
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpandn_XMMRegister(this as *mut Assembler, scratch, mask, src2);
            Assembler::vpand_XMMRegister(this as *mut Assembler, dst, src1, mask);
            Assembler::vpor_XMMRegister(this as *mut Assembler, dst, dst, scratch);
        } else {
            // Use float ops as they are 1 byte shorter than int ops.
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, mask);
            Assembler::andnps_XMMRegister(this as *mut Assembler, scratch, src2);
            Assembler::andps_XMMRegister(this as *mut Assembler, dst, src1);
            Assembler::orps_XMMRegister(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn S128Load8Splat(this: *mut Self, dst: XMMRegister, src: Operand, scratch: XMMRegister) {
        // The trap handler uses the current pc to creating a landing, so that it can
        // determine if a trap occurred in Wasm code due to a OOB load. Make sure the
        // first instruction in each case below is the one that loads.
        if CpuFeatures::IsSupported(AVX2) {
            Assembler::vpbroadcastb_XMMRegister_Operand(this as *mut Assembler, dst, src);
        } else if CpuFeatures::IsSupported(AVX) {
            // Avoid dependency on previous value of dst.
            Assembler::vpinsrb(this as *mut Assembler, dst, scratch, src, 0);
            Assembler::vpxor_XMMRegister(this as *mut Assembler, scratch, scratch, scratch);
            Assembler::vpshufb_XMMRegister(this as *mut Assembler, dst, dst, scratch);
        } else {
            Assembler::pinsrb(this as *mut Assembler, dst, src, 0);
            Assembler::xorps_XMMRegister(this as *mut Assembler, scratch, scratch);
            Assembler::pshufb_XMMRegister(this as *mut Assembler, dst, scratch);
        }
    }

    pub unsafe fn S128Load16Splat(this: *mut Self, dst: XMMRegister, src: Operand, scratch: XMMRegister) {
        // The trap handler uses the current pc to creating a landing, so that it can
        // determine if a trap occurred in Wasm code due to a OOB load. Make sure the
        // first instruction in each case below is the one that loads.
        if CpuFeatures::IsSupported(AVX2) {
            Assembler::vpbroadcastw_XMMRegister_Operand(this as *mut Assembler, dst, src);
        } else if CpuFeatures::IsSupported(AVX) {
            // Avoid dependency on previous value of dst.
            Assembler::vpinsrw(this as *mut Assembler, dst, scratch, src, 0);
            Assembler::vpshuflw_XMMRegister(this as *mut Assembler, dst, dst, 0);
            Assembler::vpunpcklqdq_XMMRegister(this as *mut Assembler, dst, dst, dst);
        } else {
            Assembler::pinsrw(this as *mut Assembler, dst, src, 0);
            Assembler::pshuflw_XMMRegister(this as *mut Assembler, dst, dst, 0);
            Assembler::movlhps(this as *mut Assembler, dst, dst);
        }
    }

    pub unsafe fn S128Load32Splat(this: *mut Self, dst: XMMRegister, src: Operand) {
        // The trap handler uses the current pc to creating a landing, so that it can
        // determine if a trap occurred in Wasm code due to a OOB load. Make sure the
        // first instruction in each case below is the one that loads.
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vbroadcastss(this as *mut Assembler, dst, src);
        } else {
            Assembler::movss_XMMRegister_Operand(this as *mut Assembler, dst, src);
            Assembler::shufps(this as *mut Assembler, dst, dst, 0);
        }
    }

    pub unsafe fn S128Store64Lane(this: *mut Self, dst: Operand, src: XMMRegister, laneidx: u8) {
        if laneidx == 0 {
            Self::Movlps_Operand_XMMRegister(this, dst, src);
        } else {
            Self::Movhps_Operand_XMMRegister(this, dst, src);
        }
    }

    pub unsafe fn F32x4Qfma(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(FMA3) {
            if dst.base.op_eq(src1.base) {
                Assembler::vfmadd132ps_XMMRegister(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.op_eq(src2.base) {
                Assembler::vfmadd213ps_XMMRegister(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.op_eq(src3.base) {
                Assembler::vfmadd231ps_XMMRegister(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_XMMRegister_XMMRegister(this as *mut Assembler, dst, src2);
                Assembler::vfmadd213ps_XMMRegister(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::IsSupported(AVX) {
            Assembler::vmulps_XMMRegister(this as *mut Assembler, tmp, src1, src2);
            Assembler::vaddps_XMMRegister(this as *mut Assembler, dst, tmp, src3);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp, src1);
            Assembler::mulps_XMMRegister(this as *mut Assembler, tmp, src2);
            if dst.base.op_ne(src3.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src3);
            }
            Assembler::addps_XMMRegister(this as *mut Assembler, dst, tmp);
        }
    }

    pub unsafe fn F32x4Qfms(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(FMA3) {
            if dst.base.op_eq(src1.base) {
                Assembler::vfnmadd132ps_XMMRegister(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.op_eq(src2.base) {
                Assembler::vfnmadd213ps_XMMRegister(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.op_eq(src3.base) {
                Assembler::vfnmadd231ps_XMMRegister(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_XMMRegister_XMMRegister(this as *mut Assembler, dst, src2);
                Assembler::vfnmadd213ps_XMMRegister(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::IsSupported(AVX) {
            Assembler::vmulps_XMMRegister(this as *mut Assembler, tmp, src1, src2);
            Assembler::vsubps_XMMRegister(this as *mut Assembler, dst, src3, tmp);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp, src1);
            Assembler::mulps_XMMRegister(this as *mut Assembler, tmp, src2);
            if dst.base.op_ne(src3.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src3);
            }
            Assembler::subps_XMMRegister(this as *mut Assembler, dst, tmp);
        }
    }

    pub unsafe fn F64x2Qfma(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(FMA3) {
            if dst.base.op_eq(src1.base) {
                Assembler::vfmadd132pd_XMMRegister(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.op_eq(src2.base) {
                Assembler::vfmadd213pd_XMMRegister(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.op_eq(src3.base) {
                Assembler::vfmadd231pd_XMMRegister(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_XMMRegister_XMMRegister(this as *mut Assembler, dst, src2);
                Assembler::vfmadd213pd_XMMRegister(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::IsSupported(AVX) {
            Assembler::vmulpd_XMMRegister(this as *mut Assembler, tmp, src1, src2);
            Assembler::vaddpd_XMMRegister(this as *mut Assembler, dst, tmp, src3);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp, src1);
            Assembler::mulpd_XMMRegister(this as *mut Assembler, tmp, src2);
            if dst.base.op_ne(src3.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src3);
            }
            Assembler::addpd_XMMRegister(this as *mut Assembler, dst, tmp);
        }
    }

    pub unsafe fn F64x2Qfms(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        src3: XMMRegister,
        tmp: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(FMA3) {
            if dst.base.op_eq(src1.base) {
                Assembler::vfnmadd132pd_XMMRegister(this as *mut Assembler, dst, src3, src2);
            } else if dst.base.op_eq(src2.base) {
                Assembler::vfnmadd213pd_XMMRegister(this as *mut Assembler, dst, src1, src3);
            } else if dst.base.op_eq(src3.base) {
                Assembler::vfnmadd231pd_XMMRegister(this as *mut Assembler, dst, src1, src2);
            } else {
                Assembler::vmovups_XMMRegister_XMMRegister(this as *mut Assembler, dst, src2);
                Assembler::vfnmadd213pd_XMMRegister(this as *mut Assembler, dst, src1, src3);
            }
        } else if CpuFeatures::IsSupported(AVX) {
            Assembler::vmulpd_XMMRegister(this as *mut Assembler, tmp, src1, src2);
            Assembler::vsubpd_XMMRegister(this as *mut Assembler, dst, src3, tmp);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp, src1);
            Assembler::mulpd_XMMRegister(this as *mut Assembler, tmp, src2);
            if dst.base.op_ne(src3.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src3);
            }
            Assembler::subpd_XMMRegister(this as *mut Assembler, dst, tmp);
        }
    }
}

// For WebAssembly we care about the full floating point register. If we are not
// running Wasm, we can get away with saving half of those registers.

pub const kStackSavedSavedFPSize: i32 = 2 * kDoubleSize;

/// Base class for SharedMacroAssembler. This class contains macro-assembler
/// functions that can be shared across ia32 and x64 without any template
/// machinery, i.e. does not require the CRTP pattern that
/// SharedMacroAssembler exposes. This allows us to keep the bulk of
/// definition inside a separate source file, rather than putting everything
/// inside this header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMacroAssemblerBase {
    pub base: MacroAssemblerBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMacroAssemblerBase_vtable {
    pub destroy: unsafe fn(*mut SharedMacroAssemblerBase),
    pub delete: unsafe fn(*mut SharedMacroAssemblerBase),
    pub AbortedCodeGeneration: unsafe fn(*mut SharedMacroAssemblerBase),
    pub PatchInHeapNumberRequest: unsafe fn(*mut SharedMacroAssemblerBase, usize, usize),
    pub LoadFromConstantsTable: unsafe fn(*mut SharedMacroAssemblerBase, u8, i32),
    pub LoadRootRegisterOffset: unsafe fn(*mut SharedMacroAssemblerBase, u8, isize),
    pub LoadRootRelative: unsafe fn(*mut SharedMacroAssemblerBase, u8, i32),
    pub StoreRootRelative: unsafe fn(*mut SharedMacroAssemblerBase, i32, u8),
    pub LoadRoot: unsafe fn(*mut SharedMacroAssemblerBase, u8, RootIndex),
}

pub static SharedMacroAssemblerBase_VTABLE: rt::Const<(rt::VTable<SharedMacroAssemblerBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedMacroAssemblerBase_vtable {
            destroy: SharedMacroAssemblerBase::dtor,
            delete: |p0| unsafe {
                SharedMacroAssemblerBase::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            AbortedCodeGeneration: |p0| unsafe { AssemblerBase::AbortedCodeGeneration(p0 as *mut AssemblerBase) },
            PatchInHeapNumberRequest: |p0, p1, p2| unsafe {
                Assembler::PatchInHeapNumberRequest(p0 as *mut Assembler, p1, rt::same_bytes(p2))
            },
            LoadFromConstantsTable: |p0, p1, p2| rt::pure_virtual(),
            LoadRootRegisterOffset: |p0, p1, p2| rt::pure_virtual(),
            LoadRootRelative: |p0, p1, p2| rt::pure_virtual(),
            StoreRootRelative: |p0, p1, p2| rt::pure_virtual(),
            LoadRoot: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl SharedMacroAssemblerBase {
    #[inline]
    pub unsafe fn ctor_variant_Zone_ptr_AccountingAllocator_ptr_Assemb(
        this: *mut Self,
        p1: variant_Zone_ptr_AccountingAllocator_ptr,
        p2: AssemblerOptions,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: unique_ptr_AssemblerBuffer,
    ) {
        MacroAssemblerBase::ctor_variant_Zone_ptr_AccountingAllocator_ptr_Assemb(
            this as *mut MacroAssemblerBase,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const SharedMacroAssemblerBase_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: *mut Isolate,
        p2: StrongAlias<CodeObjectRequiredTag, bool>,
        p3: unique_ptr_AssemblerBuffer,
    ) {
        MacroAssemblerBase::ctor(this as *mut MacroAssemblerBase, p1, p2, p3);
        *(this as *mut *const rt::Table) = &raw const SharedMacroAssemblerBase_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_20f3a(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_Zone_ptr_AccountingAllocator_ptr,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: unique_ptr_AssemblerBuffer,
    ) {
        MacroAssemblerBase::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_a9a45(
            this as *mut MacroAssemblerBase,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const SharedMacroAssemblerBase_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_cc7a2(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_Zone_ptr_AccountingAllocator_ptr,
        p3: AssemblerOptions,
        p4: StrongAlias<CodeObjectRequiredTag, bool>,
        p5: unique_ptr_AssemblerBuffer,
    ) {
        MacroAssemblerBase::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_4597b(
            this as *mut MacroAssemblerBase,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
        *(this as *mut *const rt::Table) = &raw const SharedMacroAssemblerBase_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_AssemblerOptions_ref(
        this: *mut Self,
        p1: *mut Isolate,
        p2: *const AssemblerOptions,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: unique_ptr_AssemblerBuffer,
    ) {
        MacroAssemblerBase::ctor_AssemblerOptions_ref(this as *mut MacroAssemblerBase, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const SharedMacroAssemblerBase_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MacroAssemblerBase::dtor(this as *mut MacroAssemblerBase); }

    #[inline]
    pub unsafe fn Pinsrb_Operand(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        Self::PinsrHelper_Operand(
            this,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrb_plain as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
            rt::MemberFn::new(Assembler::pinsrb_plain as unsafe fn(*mut Assembler, u8, Operand, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn Pinsrb_Register(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        Self::PinsrHelper_Register(
            this,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrb_plain_Register as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
            rt::MemberFn::new(Assembler::pinsrb_plain_Register as unsafe fn(*mut Assembler, u8, u8, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn Pinsrw_Operand(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        Self::PinsrHelper_Operand(
            this,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrw_plain as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
            rt::MemberFn::new(Assembler::pinsrw_plain as unsafe fn(*mut Assembler, u8, Operand, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn Pinsrw_Register(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        Self::PinsrHelper_Register(
            this,
            this as *mut Assembler,
            rt::MemberFn::new(Assembler::vpinsrw_plain_Register as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
            rt::MemberFn::new(Assembler::pinsrw_plain_Register as unsafe fn(*mut Assembler, u8, u8, u8)),
            dst,
            src1,
            src2,
            imm8,
            load_pc_offset,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    /// Supports both SSE and AVX. Move src1 to dst if they are not equal on SSE.
    #[inline]
    pub unsafe fn Pshufb_XMMRegister_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        mask: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpshufb_XMMRegister(this as *mut Assembler, dst, src, mask);
        } else {
            // Make sure these are different so that we won't overwrite mask.
            if dst.base.op_ne(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            }
            Assembler::pshufb_XMMRegister(this as *mut Assembler, dst, mask);
        }
    }

    #[inline]
    pub unsafe fn Pshufb_XMMRegister(this: *mut Self, dst: XMMRegister, mask: XMMRegister) {
        Self::Pshufb_XMMRegister_XMMRegister(this, dst, dst, mask);
    }
}

/// Helper struct to implement functions that check for AVX support and
/// dispatch to the appropriate AVX/SSE instruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SharedMacroAssemblerBase_AvxHelper_aba07<Dst, Arg, Args0> {
    pub assm: *mut Assembler,
    pub feature: __Cr_optional_15d95<u32>,
    pub _of: std::marker::PhantomData<(Dst, Arg, Args0)>,
}

pub type SharedMacroAssemblerBase_AvxHelper_Operand_XMMRegister_u8 =
    internal_SharedMacroAssemblerBase_AvxHelper_aba07<Operand, XMMRegister, u8>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SharedMacroAssemblerBase_AvxHelper_9562b<Dst, Arg> {
    pub assm: *mut Assembler,
    pub feature: __Cr_optional_15d95<u32>,
    pub _of: std::marker::PhantomData<(Dst, Arg)>,
}

pub type SharedMacroAssemblerBase_AvxHelper_Register_XMMRegister_u8 =
    internal_SharedMacroAssemblerBase_AvxHelper_aba07<Register, XMMRegister, u8>;

pub type SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_u8 =
    internal_SharedMacroAssemblerBase_AvxHelper_aba07<XMMRegister, Operand, u8>;

pub type SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_RoundingMode =
    internal_SharedMacroAssemblerBase_AvxHelper_aba07<XMMRegister, Operand, RoundingMode>;

pub type SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8 =
    internal_SharedMacroAssemblerBase_AvxHelper_aba07<XMMRegister, XMMRegister, u8>;

pub type SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_Operand =
    internal_SharedMacroAssemblerBase_AvxHelper_aba07<XMMRegister, XMMRegister, Operand>;

pub type SharedMacroAssemblerBase_AvxHelper_XMMRegister_d8bc =
    internal_SharedMacroAssemblerBase_AvxHelper_aba07<XMMRegister, XMMRegister, RoundingMode>;

pub type SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec =
    internal_SharedMacroAssemblerBase_AvxHelper_aba07<XMMRegister, XMMRegister, XMMRegister>;

impl internal_SharedMacroAssemblerBase_AvxHelper_9562b<XMMRegister, u8> {
    /// Call a method where the AVX version expects the dst argument to be
    /// duplicated.
    /// E.g. Andps(x, y) -> vandps(x, x, y)
    ///                  -> andps(x, y)
    #[inline]
    pub unsafe fn emit_vpslld_pslld(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpslld((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pslld((*this).assm, dst, arg);
        } else {
            Assembler::pslld((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsllq_psllq(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsllq((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psllq((*this).assm, dst, arg);
        } else {
            Assembler::psllq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsllw_psllw(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsllw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psllw((*this).assm, dst, arg);
        } else {
            Assembler::psllw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrad_psrad(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsrad((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psrad((*this).assm, dst, arg);
        } else {
            Assembler::psrad((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsraw_psraw(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsraw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psraw((*this).assm, dst, arg);
        } else {
            Assembler::psraw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrld_psrld(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsrld((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psrld((*this).assm, dst, arg);
        } else {
            Assembler::psrld((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrlq_psrlq(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsrlq((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psrlq((*this).assm, dst, arg);
        } else {
            Assembler::psrlq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrlw_psrlw(this: *mut Self, dst: XMMRegister, arg: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsrlw((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psrlw((*this).assm, dst, arg);
        } else {
            Assembler::psrlw((*this).assm, dst, arg);
        }
    }
}

impl SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_u8 {
    #[inline]
    pub unsafe fn emit_vinsertps_insertps(this: *mut Self, dst: XMMRegister, arg: Operand, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vinsertps((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::insertps((*this).assm, dst, arg, args);
        } else {
            Assembler::insertps((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpblendw_pblendw(this: *mut Self, dst: XMMRegister, arg: Operand, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpblendw((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pblendw((*this).assm, dst, arg, args);
        } else {
            Assembler::pblendw((*this).assm, dst, arg, args);
        }
    }

    /// Call a method where the AVX version expects no duplicated dst argument.
    /// E.g. Movddup(x, y) -> vmovddup(x, y)
    ///                    -> movddup(x, y)
    #[inline]
    pub unsafe fn emit_vpshufhw_pshufhw(this: *mut Self, dst: XMMRegister, arg: Operand, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpshufhw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pshufhw((*this).assm, dst, arg, args);
        } else {
            Assembler::pshufhw((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpshuflw_pshuflw(this: *mut Self, dst: XMMRegister, arg: Operand, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpshuflw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pshuflw((*this).assm, dst, arg, args);
        } else {
            Assembler::pshuflw((*this).assm, dst, arg, args);
        }
    }
}

impl SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_RoundingMode {
    #[inline]
    pub unsafe fn emit_vroundsd_roundsd(this: *mut Self, dst: XMMRegister, arg: Operand, args: RoundingMode) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vroundsd((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::roundsd((*this).assm, dst, arg, args);
        } else {
            Assembler::roundsd((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vroundss_roundss(this: *mut Self, dst: XMMRegister, arg: Operand, args: RoundingMode) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vroundss((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::roundss((*this).assm, dst, arg, args);
        } else {
            Assembler::roundss((*this).assm, dst, arg, args);
        }
    }
}

impl internal_SharedMacroAssemblerBase_AvxHelper_9562b<XMMRegister, Operand> {
    #[inline]
    pub unsafe fn emit_vaddsd_addsd(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vaddsd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::addsd((*this).assm, dst, arg);
        } else {
            Assembler::addsd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vaddss_addss(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vaddss((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::addss((*this).assm, dst, arg);
        } else {
            Assembler::addss((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsqrtsd_sqrtsd(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsqrtsd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::sqrtsd((*this).assm, dst, arg);
        } else {
            Assembler::sqrtsd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsubpd_subpd(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsubpd((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::subpd((*this).assm, dst, arg);
        } else {
            Assembler::subpd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vcvtps2pd_cvtps2pd(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtps2pd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::cvtps2pd((*this).assm, dst, arg);
        } else {
            Assembler::cvtps2pd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovd_movd(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movd((*this).assm, dst, arg);
        } else {
            Assembler::movd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovddup_movddup(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovddup((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movddup((*this).assm, dst, arg);
        } else {
            Assembler::movddup((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovdqu_movups_XMMRegister_Operand_220(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovdqu_XMMRegister_Operand((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movups_XMMRegister_Operand((*this).assm, dst, arg);
        } else {
            Assembler::movups_XMMRegister_Operand((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovsd_movsd_XMMRegister_Operand_220(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovsd_XMMRegister_Operand((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movsd_XMMRegister_Operand((*this).assm, dst, arg);
        } else {
            Assembler::movsd_XMMRegister_Operand((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovss_movss_XMMRegister_Operand_220(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovss_XMMRegister_Operand((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movss_XMMRegister_Operand((*this).assm, dst, arg);
        } else {
            Assembler::movss_XMMRegister_Operand((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovups_movups_XMMRegister_Operand_220(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovups_XMMRegister_Operand((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movups_XMMRegister_Operand((*this).assm, dst, arg);
        } else {
            Assembler::movups_XMMRegister_Operand((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovsxbw_pmovsxbw(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovsxbw((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovsxbw((*this).assm, dst, arg);
        } else {
            Assembler::pmovsxbw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovsxdq_pmovsxdq(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovsxdq((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovsxdq((*this).assm, dst, arg);
        } else {
            Assembler::pmovsxdq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovsxwd_pmovsxwd(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovsxwd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovsxwd((*this).assm, dst, arg);
        } else {
            Assembler::pmovsxwd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovzxbw_pmovzxbw(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovzxbw((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovzxbw((*this).assm, dst, arg);
        } else {
            Assembler::pmovzxbw((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovzxdq_pmovzxdq(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovzxdq((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovzxdq((*this).assm, dst, arg);
        } else {
            Assembler::pmovzxdq((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovzxwd_pmovzxwd(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovzxwd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovzxwd((*this).assm, dst, arg);
        } else {
            Assembler::pmovzxwd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vucomisd_ucomisd(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vucomisd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::ucomisd((*this).assm, dst, arg);
        } else {
            Assembler::ucomisd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vucomiss_ucomiss(this: *mut Self, dst: XMMRegister, arg: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vucomiss((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::ucomiss((*this).assm, dst, arg);
        } else {
            Assembler::ucomiss((*this).assm, dst, arg);
        }
    }
}

impl SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8 {
    #[inline]
    pub unsafe fn emit_vinsertps_insertps_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vinsertps_XMMRegister((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::insertps_XMMRegister((*this).assm, dst, arg, args);
        } else {
            Assembler::insertps_XMMRegister((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpalignr_palignr(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpalignr_XMMRegister((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::palignr_XMMRegister((*this).assm, dst, arg, args);
        } else {
            Assembler::palignr_XMMRegister((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpblendw_pblendw_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpblendw_XMMRegister((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pblendw_XMMRegister((*this).assm, dst, arg, args);
        } else {
            Assembler::pblendw_XMMRegister((*this).assm, dst, arg, args);
        }
    }

    /// Call a method in the AVX form (one more operand), but if unsupported will
    /// check that dst == first src.
    /// E.g. Andps(x, y, z) -> vandps(x, y, z)
    ///                     -> andps(x, z) and check that x == y
    #[inline]
    pub unsafe fn emit_vpsllw_psllw(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsllw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psllw((*this).assm, dst, args);
        } else {
            Assembler::psllw((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrld_psrld(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsrld((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psrld((*this).assm, dst, args);
        } else {
            Assembler::psrld((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrlw_psrlw(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsrlw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psrlw((*this).assm, dst, args);
        } else {
            Assembler::psrlw((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpshufhw_pshufhw_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpshufhw_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pshufhw_XMMRegister((*this).assm, dst, arg, args);
        } else {
            Assembler::pshufhw_XMMRegister((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpshuflw_pshuflw_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpshuflw_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pshuflw_XMMRegister((*this).assm, dst, arg, args);
        } else {
            Assembler::pshuflw_XMMRegister((*this).assm, dst, arg, args);
        }
    }
}

impl SharedMacroAssemblerBase_AvxHelper_XMMRegister_d8bc {
    #[inline]
    pub unsafe fn emit_vroundsd_roundsd_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        arg: XMMRegister,
        args: RoundingMode,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vroundsd_XMMRegister((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::roundsd_XMMRegister((*this).assm, dst, arg, args);
        } else {
            Assembler::roundsd_XMMRegister((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vroundss_roundss_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        arg: XMMRegister,
        args: RoundingMode,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vroundss_XMMRegister((*this).assm, dst, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::roundss_XMMRegister((*this).assm, dst, arg, args);
        } else {
            Assembler::roundss_XMMRegister((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vroundpd_roundpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vroundpd((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::roundpd((*this).assm, dst, arg, args);
        } else {
            Assembler::roundpd((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vroundps_roundps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vroundps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::roundps((*this).assm, dst, arg, args);
        } else {
            Assembler::roundps((*this).assm, dst, arg, args);
        }
    }
}

impl internal_SharedMacroAssemblerBase_AvxHelper_9562b<XMMRegister, XMMRegister> {
    #[inline]
    pub unsafe fn emit_vaddps_addps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vaddps_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::addps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::addps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vaddsd_addsd_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vaddsd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::addsd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::addsd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vaddss_addss_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vaddss_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::addss_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::addss_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vandpd_andpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vandpd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::andpd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::andpd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vandps_andps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vandps_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::andps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::andps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vcmpleps_cmpleps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcmpleps_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::cmpleps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::cmpleps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vdivsd_divsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vdivsd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::divsd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::divsd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vdivss_divss(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vdivss_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::divss_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::divss_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovhlps_movhlps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovhlps((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movhlps((*this).assm, dst, arg);
        } else {
            Assembler::movhlps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovsd_movsd_XMMRegister_XMMRegister_181(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovsd_XMMRegister_XMMRegister_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movsd_XMMRegister_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::movsd_XMMRegister_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovss_movss_XMMRegister_XMMRegister_181(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovss_XMMRegister_XMMRegister_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movss_XMMRegister_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::movss_XMMRegister_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmulsd_mulsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmulsd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::mulsd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::mulsd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vorps_orps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vorps_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::orps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::orps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpacksswb_packsswb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpacksswb_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::packsswb_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::packsswb_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpackusdw_packusdw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpackusdw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::packusdw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::packusdw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpackuswb_packuswb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpackuswb_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::packuswb_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::packuswb_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpaddd_paddd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpaddd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::paddd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::paddd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpand_andps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpand_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::andps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::andps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqb_pcmpeqb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpcmpeqb_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pcmpeqb_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pcmpeqb_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqd_pcmpeqd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpcmpeqd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pcmpeqd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pcmpeqd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqq_pcmpeqq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpcmpeqq_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pcmpeqq_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pcmpeqq_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqw_pcmpeqw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpcmpeqw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pcmpeqw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pcmpeqw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpgtb_pcmpgtb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpcmpgtb_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pcmpgtb_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pcmpgtb_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaddwd_pmaddwd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmaddwd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmaddwd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmaddwd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxsd_pmaxsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmaxsd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmaxsd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmaxsd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxub_pmaxub(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmaxub_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmaxub_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmaxub_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxud_pmaxud(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmaxud_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmaxud_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmaxud_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaxuw_pmaxuw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmaxuw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmaxuw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmaxuw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminsb_pminsb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpminsb_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pminsb_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pminsb_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminsd_pminsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpminsd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pminsd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pminsd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminsw_pminsw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpminsw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pminsw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pminsw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminub_pminub(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpminub_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pminub_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pminub_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminud_pminud(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpminud_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pminud_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pminud_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpminuw_pminuw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpminuw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pminuw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pminuw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmullw_pmullw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmullw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmullw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmullw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpor_orps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpor_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::orps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::orps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsignb_psignb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsignb_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psignb_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::psignb_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsignd_psignd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsignd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psignd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::psignd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsignw_psignw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsignw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psignw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::psignw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsraw_psraw_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsraw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psraw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::psraw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrlq_psrlq_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsrlq_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psrlq_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::psrlq_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrlw_psrlw_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsrlw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psrlw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::psrlw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubb_psubb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsubb_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psubb_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::psubb_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubd_psubd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsubd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psubd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::psubd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubq_psubq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsubq_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psubq_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::psubq_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsubw_psubw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsubw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psubw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::psubw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpunpckhbw_punpckhbw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpunpckhbw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::punpckhbw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::punpckhbw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpunpckhqdq_punpckhqdq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpunpckhqdq_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::punpckhqdq_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::punpckhqdq_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpunpcklbw_punpcklbw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpunpcklbw_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::punpcklbw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::punpcklbw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpunpcklqdq_punpcklqdq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpunpcklqdq_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::punpcklqdq_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::punpcklqdq_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpxor_xorps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpxor_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::xorps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::xorps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsqrtsd_sqrtsd_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsqrtsd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::sqrtsd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::sqrtsd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsqrtss_sqrtss(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsqrtss_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::sqrtss_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::sqrtss_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsubsd_subsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsubsd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::subsd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::subsd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vxorpd_xorpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vxorpd_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::xorpd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::xorpd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vxorps_xorps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vxorps_XMMRegister((*this).assm, dst, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::xorps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::xorps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vcvtdq2pd_cvtdq2pd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtdq2pd_XMMRegister_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::cvtdq2pd((*this).assm, dst, arg);
        } else {
            Assembler::cvtdq2pd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vcvtdq2ps_cvtdq2ps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtdq2ps_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::cvtdq2ps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::cvtdq2ps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vcvtpd2ps_cvtpd2ps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtpd2ps_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::cvtpd2ps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::cvtpd2ps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vcvtps2pd_cvtps2pd_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvtps2pd_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::cvtps2pd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::cvtps2pd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vcvttpd2dq_cvttpd2dq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvttpd2dq_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::cvttpd2dq_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::cvttpd2dq_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vcvttps2dq_cvttps2dq(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcvttps2dq_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::cvttps2dq_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::cvttps2dq_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovapd_movaps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovapd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movaps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::movaps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovaps_movaps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovaps_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movaps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::movaps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovddup_movddup_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovddup_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movddup_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::movddup_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovdqa_movaps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovdqa_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movaps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::movaps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovdqu_movups_XMMRegister_XMMRegister_220(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovdqu_XMMRegister_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movups_XMMRegister_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::movups_XMMRegister_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovshdup_movshdup(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovshdup((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movshdup((*this).assm, dst, arg);
        } else {
            Assembler::movshdup((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovups_movups_XMMRegister_XMMRegister_220(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovups_XMMRegister_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movups_XMMRegister_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::movups_XMMRegister_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpabsb_pabsb(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpabsb_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pabsb_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pabsb_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpabsd_pabsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpabsd_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pabsd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pabsd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpabsw_pabsw(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpabsw_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pabsw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pabsw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovsxbw_pmovsxbw_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovsxbw_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovsxbw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmovsxbw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovsxdq_pmovsxdq_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovsxdq_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovsxdq_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmovsxdq_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovsxwd_pmovsxwd_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovsxwd_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovsxwd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmovsxwd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovzxbd_pmovzxbd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovzxbd_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovzxbd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmovzxbd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovzxbw_pmovzxbw_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovzxbw_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovzxbw_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmovzxbw_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovzxdq_pmovzxdq_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovzxdq_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovzxdq_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmovzxdq_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovzxwd_pmovzxwd_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovzxwd_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovzxwd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::pmovzxwd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vptest_ptest(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vptest_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::ptest_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::ptest_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsqrtpd_sqrtpd(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsqrtpd_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::sqrtpd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::sqrtpd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vsqrtps_sqrtps(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsqrtps_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::sqrtps_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::sqrtps_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vucomisd_ucomisd_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vucomisd_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::ucomisd_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::ucomisd_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vucomiss_ucomiss_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vucomiss_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::ucomiss_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::ucomiss_XMMRegister((*this).assm, dst, arg);
        }
    }
}

impl SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_Operand {
    #[inline]
    pub unsafe fn emit_vandps_andps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vandps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::andps((*this).assm, dst, args);
        } else {
            Assembler::andps((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmaddwd_pmaddwd(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmaddwd((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmaddwd((*this).assm, dst, args);
        } else {
            Assembler::pmaddwd((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vunpcklps_unpcklps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vunpcklps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::unpcklps((*this).assm, dst, args);
        } else {
            Assembler::unpcklps((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vxorps_xorps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: Operand) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vxorps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::xorps((*this).assm, dst, args);
        } else {
            Assembler::xorps((*this).assm, dst, args);
        }
    }
}

impl SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
    #[inline]
    pub unsafe fn emit_vandnps_andnps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vandnps_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::andnps_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::andnps_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vandps_andps_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        arg: XMMRegister,
        args: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vandps_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::andps_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::andps_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vcmpunordps_cmpunordps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcmpunordps_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::cmpunordps_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::cmpunordps_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vorps_orps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vorps_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::orps_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::orps_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpand_andps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpand_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::andps_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::andps_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqb_pcmpeqb(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpcmpeqb_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pcmpeqb_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::pcmpeqb_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqd_pcmpeqd(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpcmpeqd_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pcmpeqd_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::pcmpeqd_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpcmpeqw_pcmpeqw(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpcmpeqw_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pcmpeqw_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::pcmpeqw_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmulhrsw_pmulhrsw(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmulhrsw_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmulhrsw_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::pmulhrsw_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsllw_psllw_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        arg: XMMRegister,
        args: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsllw_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psllw_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::psllw_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpsrlw_psrlw_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        arg: XMMRegister,
        args: XMMRegister,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsrlw_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::psrlw_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::psrlw_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpxor_xorps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpxor_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::xorps_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::xorps_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vsubps_subps(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsubps_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::subps_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::subps_XMMRegister((*this).assm, dst, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vsubsd_subsd(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsubsd_XMMRegister((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::subsd_XMMRegister((*this).assm, dst, args);
        } else {
            Assembler::subsd_XMMRegister((*this).assm, dst, args);
        }
    }
}

impl SharedMacroAssemblerBase_AvxHelper_Operand_XMMRegister_u8 {
    #[inline]
    pub unsafe fn emit_vextractps_extractps(this: *mut Self, dst: Operand, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vextractps((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::extractps((*this).assm, dst, arg, args);
        } else {
            Assembler::extractps((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpextrb_pextrb(this: *mut Self, dst: Operand, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpextrb((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pextrb((*this).assm, dst, arg, args);
        } else {
            Assembler::pextrb((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpextrw_pextrw(this: *mut Self, dst: Operand, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpextrw((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pextrw((*this).assm, dst, arg, args);
        } else {
            Assembler::pextrw((*this).assm, dst, arg, args);
        }
    }
}

impl internal_SharedMacroAssemblerBase_AvxHelper_9562b<Operand, XMMRegister> {
    #[inline]
    pub unsafe fn emit_vmovdqu_movups(this: *mut Self, dst: Operand, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovdqu((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movups((*this).assm, dst, arg);
        } else {
            Assembler::movups((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovhps_movhps(this: *mut Self, dst: Operand, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovhps((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movhps((*this).assm, dst, arg);
        } else {
            Assembler::movhps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovlps_movlps(this: *mut Self, dst: Operand, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovlps((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movlps((*this).assm, dst, arg);
        } else {
            Assembler::movlps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovsd_movsd(this: *mut Self, dst: Operand, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovsd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movsd((*this).assm, dst, arg);
        } else {
            Assembler::movsd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovss_movss(this: *mut Self, dst: Operand, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovss((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movss((*this).assm, dst, arg);
        } else {
            Assembler::movss((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovups_movups(this: *mut Self, dst: Operand, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovups((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movups((*this).assm, dst, arg);
        } else {
            Assembler::movups((*this).assm, dst, arg);
        }
    }
}

impl SharedMacroAssemblerBase_AvxHelper_Register_XMMRegister_u8 {
    #[inline]
    pub unsafe fn emit_vpextrb_pextrb_Register(this: *mut Self, dst: Register, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpextrb_Register((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pextrb_Register((*this).assm, dst, arg, args);
        } else {
            Assembler::pextrb_Register((*this).assm, dst, arg, args);
        }
    }

    #[inline]
    pub unsafe fn emit_vpextrw_pextrw_Register(this: *mut Self, dst: Register, arg: XMMRegister, args: u8) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpextrw_Register((*this).assm, dst, arg, args);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pextrw_Register((*this).assm, dst, arg, args);
        } else {
            Assembler::pextrw_Register((*this).assm, dst, arg, args);
        }
    }
}

impl internal_SharedMacroAssemblerBase_AvxHelper_9562b<Register, XMMRegister> {
    #[inline]
    pub unsafe fn emit_vmovd_movd_Register_XMMRegister_220(this: *mut Self, dst: Register, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovd_Register_XMMRegister((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movd_Register_XMMRegister((*this).assm, dst, arg);
        } else {
            Assembler::movd_Register_XMMRegister((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovmskpd_movmskpd(this: *mut Self, dst: Register, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovmskpd((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movmskpd((*this).assm, dst, arg);
        } else {
            Assembler::movmskpd((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vmovmskps_movmskps(this: *mut Self, dst: Register, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovmskps((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movmskps((*this).assm, dst, arg);
        } else {
            Assembler::movmskps((*this).assm, dst, arg);
        }
    }

    #[inline]
    pub unsafe fn emit_vpmovmskb_pmovmskb(this: *mut Self, dst: Register, arg: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmovmskb((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::pmovmskb((*this).assm, dst, arg);
        } else {
            Assembler::pmovmskb((*this).assm, dst, arg);
        }
    }
}

impl internal_SharedMacroAssemblerBase_AvxHelper_9562b<XMMRegister, Register> {
    #[inline]
    pub unsafe fn emit_vmovd_movd_XMMRegister_Register_220(this: *mut Self, dst: XMMRegister, arg: Register) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovd_XMMRegister_Register((*this).assm, dst, arg);
        } else if (*this).feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                (*this).assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).feature),
                CpuFeatureScope::kCheckSupported,
            );
            Assembler::movd_XMMRegister_Register((*this).assm, dst, arg);
        } else {
            Assembler::movd_XMMRegister_Register((*this).assm, dst, arg);
        }
    }
}

impl SharedMacroAssemblerBase {
    #[inline]
    pub unsafe fn Addps_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vaddps_addps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Addsd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vaddsd_addsd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Addsd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vaddsd_addsd_XMMRegister(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Addss_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vaddss_addss(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Addss_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vaddss_addss_XMMRegister(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Andnps_XMMRegister_3a47(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vandnps_andnps(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Andpd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vandpd_andpd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Andps_XMMRegister_XMMRegister_Operand(
        this: *mut Self,
        dst: XMMRegister,
        arg: XMMRegister,
        args: Operand,
    ) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_Operand::emit_vandps_andps(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_Operand {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    pub unsafe fn Andps_XMMRegister_XMMRegister_Operand_plain(p0: *mut Self, p1: u8, p2: u8, p3: Operand) {
        Self::Andps_XMMRegister_XMMRegister_Operand(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn Andps_XMMRegister_0264(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vandps_andps_XMMRegister(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Andps_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vandps_andps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Cmpleps_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vcmpleps_cmpleps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Cmpunordps_XMMRegister_999a(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vcmpunordps_cmpunordps(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Cvtdq2pd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vcvtdq2pd_cvtdq2pd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Cvtdq2ps_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vcvtdq2ps_cvtdq2ps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Cvtpd2ps_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vcvtpd2ps_cvtpd2ps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Cvtps2pd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vcvtps2pd_cvtps2pd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Cvtps2pd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vcvtps2pd_cvtps2pd_XMMRegister(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Cvttpd2dq_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vcvttpd2dq_cvttpd2dq(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Cvttps2dq_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vcvttps2dq_cvttps2dq(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Divsd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vdivsd_divsd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Divss_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vdivss_divss(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movaps_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vmovaps_movaps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movd_Register_XMMRegister(this: *mut Self, dst: Register, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Register, XMMRegister>::emit_vmovd_movd_Register_XMMRegister_220(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Register, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Movd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vmovd_movd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movd_XMMRegister_Register(this: *mut Self, dst: XMMRegister, arg: Register) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Register>::emit_vmovd_movd_XMMRegister_Register_220(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Register> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Movhlps_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vmovhlps_movhlps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movhps_Operand_XMMRegister(this: *mut Self, dst: Operand, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister>::emit_vmovhps_movhps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movlps_Operand_XMMRegister(this: *mut Self, dst: Operand, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister>::emit_vmovlps_movlps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movmskpd_Register_XMMRegister(this: *mut Self, dst: Register, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Register, XMMRegister>::emit_vmovmskpd_movmskpd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Register, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movmskps_Register_XMMRegister(this: *mut Self, dst: Register, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Register, XMMRegister>::emit_vmovmskps_movmskps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Register, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movsd_Operand_XMMRegister(this: *mut Self, dst: Operand, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister>::emit_vmovsd_movsd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movsd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vmovsd_movsd_XMMRegister_Operand_220(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Movsd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vmovsd_movsd_XMMRegister_XMMRegister_181(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Movss_Operand_XMMRegister(this: *mut Self, dst: Operand, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister>::emit_vmovss_movss(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movss_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vmovss_movss_XMMRegister_Operand_220(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Movss_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vmovss_movss_XMMRegister_XMMRegister_181(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Movups_Operand_XMMRegister(this: *mut Self, dst: Operand, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister>::emit_vmovups_movups(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movups_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vmovups_movups_XMMRegister_Operand_220(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Movups_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vmovups_movups_XMMRegister_XMMRegister_220(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Mulsd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vmulsd_mulsd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Orps_XMMRegister_13ff(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vorps_orps(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Orps_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vorps_orps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Packsswb_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpacksswb_packsswb(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Packuswb_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpackuswb_packuswb(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Paddd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpaddd_paddd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pcmpgtb_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpcmpgtb_pcmpgtb(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pcmpeqb_XMMRegister_50c6(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vpcmpeqb_pcmpeqb(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pcmpeqb_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpcmpeqb_pcmpeqb(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pcmpeqd_XMMRegister_701a(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vpcmpeqd_pcmpeqd(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pcmpeqd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpcmpeqd_pcmpeqd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pcmpeqw_XMMRegister_efed(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vpcmpeqw_pcmpeqw(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pcmpeqw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpcmpeqw_pcmpeqw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmaddwd_XMMRegister_XMMRegister_Operand(
        this: *mut Self,
        dst: XMMRegister,
        arg: XMMRegister,
        args: Operand,
    ) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_Operand::emit_vpmaddwd_pmaddwd(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_Operand {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pmaddwd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmaddwd_pmaddwd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmaxub_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmaxub_pmaxub(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pminsw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpminsw_pminsw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pminub_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpminub_pminub(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmovmskb_Register_XMMRegister(this: *mut Self, dst: Register, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Register, XMMRegister>::emit_vpmovmskb_pmovmskb(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Register, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmullw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmullw_pmullw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pshufhw_XMMRegister_Operand_u8(this: *mut Self, dst: XMMRegister, arg: Operand, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_u8::emit_vpshufhw_pshufhw(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pshufhw_XMMRegister_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8::emit_vpshufhw_pshufhw_XMMRegister(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pshuflw_XMMRegister_Operand_u8(this: *mut Self, dst: XMMRegister, arg: Operand, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_u8::emit_vpshuflw_pshuflw(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pshuflw_XMMRegister_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8::emit_vpshuflw_pshuflw_XMMRegister(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pslld_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: u8) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8>::emit_vpslld_pslld(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psllq_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: u8) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8>::emit_vpsllq_psllq(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psllw_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: u8) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8>::emit_vpsllw_psllw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psllw_XMMRegister_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8::emit_vpsllw_psllw(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Psllw_XMMRegister_e8f7(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vpsllw_psllw_XMMRegister(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Psrad_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: u8) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8>::emit_vpsrad_psrad(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psraw_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: u8) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8>::emit_vpsraw_psraw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psraw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpsraw_psraw_XMMRegister(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psrld_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: u8) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8>::emit_vpsrld_psrld(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psrld_XMMRegister_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8::emit_vpsrld_psrld(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Psrlq_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: u8) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8>::emit_vpsrlq_psrlq(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psrlq_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpsrlq_psrlq_XMMRegister(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psrlw_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: u8) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8>::emit_vpsrlw_psrlw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, u8> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psrlw_XMMRegister_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8::emit_vpsrlw_psrlw(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Psrlw_XMMRegister_d274(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vpsrlw_psrlw_XMMRegister(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Psrlw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpsrlw_psrlw_XMMRegister(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psubb_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpsubb_psubb(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psubd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpsubd_psubd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psubq_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpsubq_psubq(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psubw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpsubw_psubw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Punpckhbw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpunpckhbw_punpckhbw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Punpckhqdq_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpunpckhqdq_punpckhqdq(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Punpcklbw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpunpcklbw_punpcklbw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Punpcklqdq_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpunpcklqdq_punpcklqdq(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Sqrtpd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vsqrtpd_sqrtpd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Sqrtps_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vsqrtps_sqrtps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Sqrtsd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vsqrtsd_sqrtsd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Sqrtsd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vsqrtsd_sqrtsd_XMMRegister(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Sqrtss_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vsqrtss_sqrtss(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Subpd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vsubpd_subpd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Subps_XMMRegister_7398(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vsubps_subps(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Subsd_XMMRegister_bff8(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vsubsd_subsd(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Subsd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vsubsd_subsd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Ucomisd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vucomisd_ucomisd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Ucomisd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vucomisd_ucomisd_XMMRegister(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Ucomiss_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vucomiss_ucomiss(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Ucomiss_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vucomiss_ucomiss_XMMRegister(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Unpcklps_XMMRegister_XMMRegister_Operand(
        this: *mut Self,
        dst: XMMRegister,
        arg: XMMRegister,
        args: Operand,
    ) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_Operand::emit_vunpcklps_unpcklps(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_Operand {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Xorpd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vxorpd_xorpd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Xorps_XMMRegister_XMMRegister_Operand(
        this: *mut Self,
        dst: XMMRegister,
        arg: XMMRegister,
        args: Operand,
    ) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_Operand::emit_vxorps_xorps(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_Operand {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    pub unsafe fn Xorps_XMMRegister_XMMRegister_Operand_plain(p0: *mut Self, p1: u8, p2: u8, p3: Operand) {
        Self::Xorps_XMMRegister_XMMRegister_Operand(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn Xorps_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vxorps_xorps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    /// Many AVX processors have separate integer/floating-point domains, so use
    /// vmovaps if AVX is supported. On SSE, movaps is 1 byte shorter than movdqa,
    /// and has the same behavior. Most SSE processors also don't have the same
    /// delay moving between integer and floating-point domains.
    #[inline]
    pub unsafe fn Movapd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        // Many AVX processors have separate integer/floating-point domains, so use
        // vmovaps if AVX is supported. On SSE, movaps is 1 byte shorter than movdqa,
        // and has the same behavior. Most SSE processors also don't have the same
        // delay moving between integer and floating-point domains.
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vmovapd_movaps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movdqa_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vmovdqa_movaps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movdqu_Operand_XMMRegister(this: *mut Self, dst: Operand, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister>::emit_vmovdqu_movups(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<Operand, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movdqu_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vmovdqu_movups_XMMRegister_Operand_220(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Movdqu_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vmovdqu_movups_XMMRegister_XMMRegister_220(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Pand_XMMRegister_b904(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vpand_andps(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pand_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpand_andps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Por_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpor_orps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pxor_XMMRegister_5d86(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vpxor_xorps(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pxor_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpxor_xorps(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movddup_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vmovddup_movddup(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Movddup_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vmovddup_movddup_XMMRegister(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE3), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Movshdup_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vmovshdup_movshdup(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pabsb_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpabsb_pabsb(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pabsd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpabsd_pabsd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pabsw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpabsw_pabsw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Palignr_XMMRegister_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8::emit_vpalignr_palignr(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pmulhrsw_XMMRegister_b4d0(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: XMMRegister) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec::emit_vpmulhrsw_pmulhrsw(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_aaec {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Psignb_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpsignb_psignb(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psignd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpsignd_psignd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Psignw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpsignw_psignw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSSE3),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Extractps_Operand_XMMRegister_u8(this: *mut Self, dst: Operand, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_Operand_XMMRegister_u8::emit_vextractps_extractps(
            &mut SharedMacroAssemblerBase_AvxHelper_Operand_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Insertps_XMMRegister_Operand_u8(this: *mut Self, dst: XMMRegister, arg: Operand, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_u8::emit_vinsertps_insertps(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Insertps_XMMRegister_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8::emit_vinsertps_insertps_XMMRegister(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Packusdw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpackusdw_packusdw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pblendw_XMMRegister_Operand_u8(this: *mut Self, dst: XMMRegister, arg: Operand, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_u8::emit_vpblendw_pblendw(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pblendw_XMMRegister_XMMRegister_u8(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8::emit_vpblendw_pblendw_XMMRegister(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pcmpeqq_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpcmpeqq_pcmpeqq(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pextrb_Operand_XMMRegister_u8(this: *mut Self, dst: Operand, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_Operand_XMMRegister_u8::emit_vpextrb_pextrb(
            &mut SharedMacroAssemblerBase_AvxHelper_Operand_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pextrb_Register_XMMRegister_u8(this: *mut Self, dst: Register, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_Register_XMMRegister_u8::emit_vpextrb_pextrb_Register(
            &mut SharedMacroAssemblerBase_AvxHelper_Register_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pextrw_Operand_XMMRegister_u8(this: *mut Self, dst: Operand, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_Operand_XMMRegister_u8::emit_vpextrw_pextrw(
            &mut SharedMacroAssemblerBase_AvxHelper_Operand_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pextrw_Register_XMMRegister_u8(this: *mut Self, dst: Register, arg: XMMRegister, args: u8) {
        SharedMacroAssemblerBase_AvxHelper_Register_XMMRegister_u8::emit_vpextrw_pextrw_Register(
            &mut SharedMacroAssemblerBase_AvxHelper_Register_XMMRegister_u8 {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Pmaxsd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmaxsd_pmaxsd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmaxud_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmaxud_pmaxud(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmaxuw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmaxuw_pmaxuw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pminsb_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpminsb_pminsb(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pminsd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpminsd_pminsd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pminud_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpminud_pminud(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pminuw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpminuw_pminuw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmovsxbw_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vpmovsxbw_pmovsxbw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmovsxbw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmovsxbw_pmovsxbw_XMMRegister(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Pmovsxdq_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vpmovsxdq_pmovsxdq(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmovsxdq_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmovsxdq_pmovsxdq_XMMRegister(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Pmovsxwd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vpmovsxwd_pmovsxwd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmovsxwd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmovsxwd_pmovsxwd_XMMRegister(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Pmovzxbw_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vpmovzxbw_pmovzxbw(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmovzxbw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmovzxbw_pmovzxbw_XMMRegister(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Pmovzxbd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmovzxbd_pmovzxbd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmovzxdq_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vpmovzxdq_pmovzxdq(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmovzxdq_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmovzxdq_pmovzxdq_XMMRegister(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Pmovzxwd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, arg: Operand) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand>::emit_vpmovzxwd_pmovzxwd(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, Operand> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Pmovzxwd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vpmovzxwd_pmovzxwd_XMMRegister(&mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> { assm: this as *mut Assembler, feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1), _of: std::marker::PhantomData }, dst, arg);
    }

    #[inline]
    pub unsafe fn Ptest_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, arg: XMMRegister) {
        internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister>::emit_vptest_ptest(
            &mut internal_SharedMacroAssemblerBase_AvxHelper_9562b::<XMMRegister, XMMRegister> {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
        );
    }

    #[inline]
    pub unsafe fn Roundpd_XMMRegister_2a1b(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_d8bc::emit_vroundpd_roundpd(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_d8bc {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Roundps_XMMRegister_fbec(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_d8bc::emit_vroundps_roundps(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_d8bc {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Roundsd_XMMRegister_Operand_RoundingMode(
        this: *mut Self,
        dst: XMMRegister,
        arg: Operand,
        args: RoundingMode,
    ) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_RoundingMode::emit_vroundsd_roundsd(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_RoundingMode {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Roundsd_XMMRegister_038b(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_d8bc::emit_vroundsd_roundsd_XMMRegister(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_d8bc {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Roundss_XMMRegister_Operand_RoundingMode(
        this: *mut Self,
        dst: XMMRegister,
        arg: Operand,
        args: RoundingMode,
    ) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_RoundingMode::emit_vroundss_roundss(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_Operand_RoundingMode {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn Roundss_XMMRegister_24df(this: *mut Self, dst: XMMRegister, arg: XMMRegister, args: RoundingMode) {
        SharedMacroAssemblerBase_AvxHelper_XMMRegister_d8bc::emit_vroundss_roundss_XMMRegister(
            &mut SharedMacroAssemblerBase_AvxHelper_XMMRegister_d8bc {
                assm: this as *mut Assembler,
                feature: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
                _of: std::marker::PhantomData,
            },
            dst,
            arg,
            args,
        );
    }

    #[inline]
    pub unsafe fn PinsrHelper_Operand(
        this: *mut Self,
        assm: *mut Assembler,
        avx: rt::MemberFn,
        noavx: rt::MemberFn,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
        mut feature: __Cr_optional_15d95<u32>,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            if !load_pc_offset.is_null() {
                *load_pc_offset = AssemblerBase::pc_offset(assm as *const AssemblerBase) as u32;
            }
            avx.get::<unsafe fn(*mut Assembler, u8, u8, Operand, u8), _>(assm)(
                avx.adjust(assm),
                rt::same_bytes(dst),
                rt::same_bytes(src1),
                src2,
                imm8,
            );
            return;
        }
        if dst.base.op_ne(src1.base) {
            Assembler::movaps_XMMRegister(assm, dst, src1);
        }
        if !load_pc_offset.is_null() {
            *load_pc_offset = AssemblerBase::pc_offset(assm as *const AssemblerBase) as u32;
        }
        if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
                CpuFeatureScope::kCheckSupported,
            );
            noavx.get::<unsafe fn(*mut Assembler, u8, Operand, u8), _>(assm)(
                noavx.adjust(assm),
                rt::same_bytes(dst),
                src2,
                imm8,
            );
        } else {
            noavx.get::<unsafe fn(*mut Assembler, u8, Operand, u8), _>(assm)(
                noavx.adjust(assm),
                rt::same_bytes(dst),
                src2,
                imm8,
            );
        }
    }

    #[inline]
    pub unsafe fn PinsrHelper_Register(
        this: *mut Self,
        assm: *mut Assembler,
        avx: rt::MemberFn,
        noavx: rt::MemberFn,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
        mut feature: __Cr_optional_15d95<u32>,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            if !load_pc_offset.is_null() {
                *load_pc_offset = AssemblerBase::pc_offset(assm as *const AssemblerBase) as u32;
            }
            avx.get::<unsafe fn(*mut Assembler, u8, u8, u8, u8), _>(assm)(
                avx.adjust(assm),
                rt::same_bytes(dst),
                rt::same_bytes(src1),
                rt::same_bytes(src2),
                imm8,
            );
            return;
        }
        if dst.base.op_ne(src1.base) {
            Assembler::movaps_XMMRegister(assm, dst, src1);
        }
        if !load_pc_offset.is_null() {
            *load_pc_offset = AssemblerBase::pc_offset(assm as *const AssemblerBase) as u32;
        }
        if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
            CpuFeatureScope::new(
                assm as *mut AssemblerBase,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
                CpuFeatureScope::kCheckSupported,
            );
            noavx.get::<unsafe fn(*mut Assembler, u8, u8, u8), _>(assm)(
                noavx.adjust(assm),
                rt::same_bytes(dst),
                rt::same_bytes(src2),
                imm8,
            );
        } else {
            noavx.get::<unsafe fn(*mut Assembler, u8, u8, u8), _>(assm)(
                noavx.adjust(assm),
                rt::same_bytes(dst),
                rt::same_bytes(src2),
                imm8,
            );
        }
    }
}

/// Common base class template shared by ia32 and x64 MacroAssembler. This uses
/// the Curiously Recurring Template Pattern (CRTP), where Impl is the actual
/// class (subclass of SharedMacroAssembler instantiated with the actual
/// class). This allows static polymorphism, where member functions can be move
/// into SharedMacroAssemblerBase, and we can also call into member functions
/// defined in ia32 or x64 specific MacroAssembler from within this template
/// class, via Impl.
///
/// Note: all member functions must be defined in this header file so that the
/// compiler can generate code for the function definitions. See
/// https://isocpp.org/wiki/faq/templates#templates-defn-vs-decl for rationale.
/// If a function does not need polymorphism, move it into
/// SharedMacroAssemblerBase, and define it outside of this header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMacroAssembler_MacroAssembler {
    pub base: SharedMacroAssemblerBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMacroAssembler_MacroAssembler_vtable {
    pub destroy: unsafe fn(*mut SharedMacroAssembler_MacroAssembler),
    pub delete: unsafe fn(*mut SharedMacroAssembler_MacroAssembler),
    pub AbortedCodeGeneration: unsafe fn(*mut SharedMacroAssembler_MacroAssembler),
    pub PatchInHeapNumberRequest: unsafe fn(*mut SharedMacroAssembler_MacroAssembler, usize, usize),
    pub LoadFromConstantsTable: unsafe fn(*mut SharedMacroAssembler_MacroAssembler, u8, i32),
    pub LoadRootRegisterOffset: unsafe fn(*mut SharedMacroAssembler_MacroAssembler, u8, isize),
    pub LoadRootRelative: unsafe fn(*mut SharedMacroAssembler_MacroAssembler, u8, i32),
    pub StoreRootRelative: unsafe fn(*mut SharedMacroAssembler_MacroAssembler, i32, u8),
    pub LoadRoot: unsafe fn(*mut SharedMacroAssembler_MacroAssembler, u8, RootIndex),
}

pub static SharedMacroAssembler_MacroAssembler_VTABLE: rt::Const<(
    rt::VTable<SharedMacroAssembler_MacroAssembler_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedMacroAssembler_MacroAssembler_vtable {
        destroy: SharedMacroAssembler_MacroAssembler::dtor,
        delete: |p0| unsafe {
            SharedMacroAssembler_MacroAssembler::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        AbortedCodeGeneration: |p0| unsafe { AssemblerBase::AbortedCodeGeneration(p0 as *mut AssemblerBase) },
        PatchInHeapNumberRequest: |p0, p1, p2| unsafe {
            Assembler::PatchInHeapNumberRequest(p0 as *mut Assembler, p1, rt::same_bytes(p2))
        },
        LoadFromConstantsTable: |p0, p1, p2| rt::pure_virtual(),
        LoadRootRegisterOffset: |p0, p1, p2| rt::pure_virtual(),
        LoadRootRelative: |p0, p1, p2| rt::pure_virtual(),
        StoreRootRelative: |p0, p1, p2| rt::pure_virtual(),
        LoadRoot: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl SharedMacroAssembler_MacroAssembler {
    #[inline]
    pub unsafe fn ctor_variant_Zone_ptr_AccountingAllocator_ptr_Assemb(
        this: *mut Self,
        p1: variant_Zone_ptr_AccountingAllocator_ptr,
        p2: AssemblerOptions,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: unique_ptr_AssemblerBuffer,
    ) {
        SharedMacroAssemblerBase::ctor_variant_Zone_ptr_AccountingAllocator_ptr_Assemb(
            this as *mut SharedMacroAssemblerBase,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedMacroAssembler_MacroAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: *mut Isolate,
        p2: StrongAlias<CodeObjectRequiredTag, bool>,
        p3: unique_ptr_AssemblerBuffer,
    ) {
        SharedMacroAssemblerBase::ctor(this as *mut SharedMacroAssemblerBase, p1, p2, p3);
        *(this as *mut *const rt::Table) =
            &raw const SharedMacroAssembler_MacroAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_cdd7d(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_Zone_ptr_AccountingAllocator_ptr,
        p3: StrongAlias<CodeObjectRequiredTag, bool>,
        p4: unique_ptr_AssemblerBuffer,
    ) {
        SharedMacroAssemblerBase::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_20f3a(
            this as *mut SharedMacroAssemblerBase,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedMacroAssembler_MacroAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_ecf01(
        this: *mut Self,
        p1: *mut Isolate,
        p2: variant_Zone_ptr_AccountingAllocator_ptr,
        p3: AssemblerOptions,
        p4: StrongAlias<CodeObjectRequiredTag, bool>,
        p5: unique_ptr_AssemblerBuffer,
    ) {
        SharedMacroAssemblerBase::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_cc7a2(
            this as *mut SharedMacroAssemblerBase,
            p1,
            p2,
            p3,
            p4,
            p5,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedMacroAssembler_MacroAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedMacroAssemblerBase::dtor(this as *mut SharedMacroAssemblerBase); }

    #[inline]
    pub unsafe fn Abspd(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::FloatUnop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::Andps_XMMRegister_XMMRegister_Operand_plain
                    as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_double_abs_constant(),
        );
    }

    #[inline]
    pub unsafe fn Absps(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::FloatUnop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::Andps_XMMRegister_XMMRegister_Operand_plain
                    as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_float_abs_constant(),
        );
    }

    #[inline]
    pub unsafe fn Absph(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::FloatUnop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::Andps_XMMRegister_XMMRegister_Operand_plain
                    as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_fp16_abs_constant(),
        );
    }

    #[inline]
    pub unsafe fn Negpd(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::FloatUnop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::Xorps_XMMRegister_XMMRegister_Operand_plain
                    as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_double_neg_constant(),
        );
    }

    #[inline]
    pub unsafe fn Negps(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::FloatUnop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::Xorps_XMMRegister_XMMRegister_Operand_plain
                    as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_float_neg_constant(),
        );
    }

    #[inline]
    pub unsafe fn Negph(this: *mut Self, dst: XMMRegister, src: XMMRegister, tmp: Register) {
        Self::FloatUnop(
            this,
            dst,
            src,
            tmp,
            rt::MemberFn::new(
                SharedMacroAssemblerBase::Xorps_XMMRegister_XMMRegister_Operand_plain
                    as unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand),
            ),
            ExternalReference::address_of_fp16_neg_constant(),
        );
    }

    #[inline]
    pub unsafe fn Pextrd(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        if imm8 == 0 {
            SharedMacroAssemblerBase::Movd_Register_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
            return;
        }
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpextrd(this as *mut Assembler, dst, src, imm8);
        } else if CpuFeatures::IsSupported(SSE4_1) {
            Assembler::pextrd_Register(this as *mut Assembler, dst, src, imm8);
        } else {
            MacroAssembler::PextrdPreSse41(Self::impl_(this), dst, src, imm8);
        }
    }

    #[inline]
    pub unsafe fn Pinsrd_Operand_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        if CpuFeatures::IsSupported(SSE4_1) {
            SharedMacroAssemblerBase::PinsrHelper_Operand(
                this as *mut SharedMacroAssemblerBase,
                this as *mut Assembler,
                rt::MemberFn::new(Assembler::vpinsrd_plain as unsafe fn(*mut Assembler, u8, u8, Operand, u8)),
                rt::MemberFn::new(Assembler::pinsrd_plain as unsafe fn(*mut Assembler, u8, Operand, u8)),
                dst,
                src1,
                src2,
                imm8,
                load_pc_offset,
                __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
            );
        } else {
            if dst.base.op_ne(src1.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            }
            MacroAssembler::PinsrdPreSse41(Self::impl_(this), dst, src2, imm8, load_pc_offset);
        }
    }

    #[inline]
    pub unsafe fn Pinsrd_Register_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        if CpuFeatures::IsSupported(SSE4_1) {
            SharedMacroAssemblerBase::PinsrHelper_Register(
                this as *mut SharedMacroAssemblerBase,
                this as *mut Assembler,
                rt::MemberFn::new(Assembler::vpinsrd_plain_Register as unsafe fn(*mut Assembler, u8, u8, u8, u8)),
                rt::MemberFn::new(Assembler::pinsrd_plain_Register as unsafe fn(*mut Assembler, u8, u8, u8)),
                dst,
                src1,
                src2,
                imm8,
                load_pc_offset,
                __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
            );
        } else {
            if dst.base.op_ne(src1.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src1);
            }
            MacroAssembler::PinsrdPreSse41_Register(Self::impl_(this), dst, src2, imm8, load_pc_offset);
        }
    }

    #[inline]
    pub unsafe fn Pinsrd_Operand(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8, load_pc_offset: *mut u32) {
        Self::Pinsrd_Operand_XMMRegister(this, dst, dst, src, imm8, load_pc_offset);
    }

    #[inline]
    pub unsafe fn Pinsrd_Register(
        this: *mut Self,
        dst: XMMRegister,
        src: Register,
        imm8: u8,
        load_pc_offset: *mut u32,
    ) {
        Self::Pinsrd_Register_XMMRegister(this, dst, dst, src, imm8, load_pc_offset);
    }

    #[inline]
    pub unsafe fn F64x2ConvertLowI32x4U(this: *mut Self, dst: XMMRegister, mut src: XMMRegister, scratch: Register) {
        // dst = [ src_low, 0x43300000, src_high, 0x4330000 ];
        // 0x43300000'00000000 is a special double where the significand bits
        // precisely represents all uint32 numbers.
        if !CpuFeatures::IsSupported(AVX) && dst.base.op_ne(src.base) {
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            src = dst;
        }
        SharedMacroAssemblerBase::Unpcklps_XMMRegister_XMMRegister_Operand(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            Self::ExternalReferenceAsOperand(
                this,
                ExternalReference::address_of_wasm_f64x2_convert_low_i32x4_u_int_mask(),
                scratch,
            ),
        );
        SharedMacroAssemblerBase::Subpd_XMMRegister_Operand(
            this as *mut SharedMacroAssemblerBase,
            dst,
            Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_double_2_power_52(), scratch),
        );
    }

    #[inline]
    pub unsafe fn I32x4SConvertF32x4(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        tmp: XMMRegister,
        scratch: Register,
    ) {
        let op = Self::ExternalReferenceAsOperand(
            this,
            ExternalReference::address_of_wasm_int32_overflow_as_float(),
            scratch,
        );
        // This algorithm works by:
        // 1. lanes with NaNs are zero-ed
        // 2. lanes ge than 2147483648.0f (MAX_INT32+1) set to 0xffff'ffff
        // 3. cvttps2dq sets all out of range lanes to 0x8000'0000
        //   a. correct for underflows (< MIN_INT32)
        //   b. wrong for overflow, and we know which lanes overflow from 2.
        // 4. adjust for 3b by xor-ing 2 and 3
        //   a. 0x8000'0000 xor 0xffff'ffff = 0x7fff'ffff (MAX_INT32)
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vcmpeqps_XMMRegister(this as *mut Assembler, tmp, src, src);
            Assembler::vandps_XMMRegister(this as *mut Assembler, dst, src, tmp);
            Assembler::vcmpgeps(this as *mut Assembler, tmp, src, op);
            Assembler::vcvttps2dq_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::vpxor_XMMRegister(this as *mut Assembler, dst, dst, tmp);
        } else if src.base.op_eq(dst.base) {
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp, src);
            Assembler::cmpeqps_XMMRegister(this as *mut Assembler, tmp, tmp);
            Assembler::andps_XMMRegister(this as *mut Assembler, dst, tmp);
            Assembler::movaps(this as *mut Assembler, tmp, op);
            Assembler::cmpleps_XMMRegister(this as *mut Assembler, tmp, dst);
            Assembler::cvttps2dq_XMMRegister(this as *mut Assembler, dst, dst);
            Assembler::xorps_XMMRegister(this as *mut Assembler, dst, tmp);
        } else {
            Assembler::movaps(this as *mut Assembler, tmp, op);
            Assembler::cmpleps_XMMRegister(this as *mut Assembler, tmp, src);
            Assembler::cvttps2dq_XMMRegister(this as *mut Assembler, dst, src);
            Assembler::xorps_XMMRegister(this as *mut Assembler, dst, tmp);
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp, src);
            Assembler::cmpeqps_XMMRegister(this as *mut Assembler, tmp, tmp);
            Assembler::andps_XMMRegister(this as *mut Assembler, dst, tmp);
        }
    }

    #[inline]
    pub unsafe fn I32x4TruncSatF64x2SZero(
        this: *mut Self,
        mut dst: XMMRegister,
        src: XMMRegister,
        scratch: XMMRegister,
        tmp: Register,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            let original_dst = dst;
            // Make sure we don't overwrite src.
            if dst.base.op_eq(src.base) {
                dst = scratch;
            }
            // dst = 0 if src == NaN, else all ones.
            Assembler::vcmpeqpd_XMMRegister(this as *mut Assembler, dst, src, src);
            // dst = 0 if src == NaN, else INT32_MAX as double.
            Assembler::vandpd(
                this as *mut Assembler,
                dst,
                dst,
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_int32_max_as_double(), tmp),
            );
            // dst = 0 if src == NaN, src is saturated to INT32_MAX as double.
            Assembler::vminpd_XMMRegister(this as *mut Assembler, dst, src, dst);
            // Values > INT32_MAX already saturated, values < INT32_MIN raises an
            // exception, which is masked and returns 0x80000000.
            Assembler::vcvttpd2dq_XMMRegister(this as *mut Assembler, original_dst, dst);
        } else {
            if dst.base.op_ne(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            }
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch, dst);
            Assembler::cmpeqpd_XMMRegister(this as *mut Assembler, scratch, dst);
            Assembler::andps(
                this as *mut Assembler,
                scratch,
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_int32_max_as_double(), tmp),
            );
            Assembler::minpd_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::cvttpd2dq_XMMRegister(this as *mut Assembler, dst, dst);
        }
    }

    #[inline]
    pub unsafe fn I32x4TruncSatF64x2UZero(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch: XMMRegister,
        tmp: Register,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vxorpd_XMMRegister(this as *mut Assembler, scratch, scratch, scratch);
            // Saturate to 0.
            Assembler::vmaxpd_XMMRegister(this as *mut Assembler, dst, src, scratch);
            // Saturate to UINT32_MAX.
            Assembler::vminpd(
                this as *mut Assembler,
                dst,
                dst,
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_uint32_max_as_double(), tmp),
            );
            // Truncate.
            Assembler::vroundpd(this as *mut Assembler, dst, dst, kRoundToZero);
            // Add to special double where significant bits == uint32.
            Assembler::vaddpd(
                this as *mut Assembler,
                dst,
                dst,
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_double_2_power_52(), tmp),
            );
            // Extract low 32 bits of each double's significand, zero top lanes.
            // dst = [dst[0], dst[2], 0, 0]
            Assembler::vshufps(this as *mut Assembler, dst, dst, scratch, 0x88);
        } else {
            if dst.base.op_ne(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            }
            Assembler::xorps_XMMRegister(this as *mut Assembler, scratch, scratch);
            Assembler::maxpd_XMMRegister(this as *mut Assembler, dst, scratch);
            Assembler::minpd(
                this as *mut Assembler,
                dst,
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_uint32_max_as_double(), tmp),
            );
            Assembler::roundpd(this as *mut Assembler, dst, dst, kRoundToZero);
            Assembler::addpd(
                this as *mut Assembler,
                dst,
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_double_2_power_52(), tmp),
            );
            Assembler::shufps(this as *mut Assembler, dst, scratch, 0x88);
        }
    }

    #[inline]
    pub unsafe fn I32x4TruncF32x4U(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch1: XMMRegister,
        scratch2: XMMRegister,
    ) {
        // NAN->0, negative->0.
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            scratch1,
            scratch1,
        );
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmaxps_XMMRegister(this as *mut Assembler, dst, src, scratch1);
        } else {
            if dst.base.op_ne(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            }
            Assembler::maxps_XMMRegister(this as *mut Assembler, dst, scratch1);
        }
        // scratch: float representation of max_signed.
        SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            scratch1,
            scratch1,
        );
        SharedMacroAssemblerBase::Psrld_XMMRegister_u8(this as *mut SharedMacroAssemblerBase, scratch1, 1); // 0x7fffffff
        SharedMacroAssemblerBase::Cvtdq2ps_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            scratch1,
            scratch1,
        ); // 0x4f000000
        // scratch2: convert (src-max_signed).
        // Set positive overflow lanes to 0x7FFFFFFF.
        // Set negative lanes to 0.
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsubps_XMMRegister(this as *mut Assembler, scratch2, dst, scratch1);
        } else {
            Assembler::movaps_XMMRegister(this as *mut Assembler, scratch2, dst);
            Assembler::subps_XMMRegister(this as *mut Assembler, scratch2, scratch1);
        }
        SharedMacroAssemblerBase::Cmpleps_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            scratch1,
            scratch2,
        );
        SharedMacroAssemblerBase::Cvttps2dq_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            scratch2,
            scratch2,
        );
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            scratch2,
            scratch1,
        );
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            scratch1,
            scratch1,
        );
        SharedMacroAssemblerBase::Pmaxsd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            scratch2,
            scratch1,
        );
        // Convert to int. Overflow lanes above max_signed will be 0x80000000.
        SharedMacroAssemblerBase::Cvttps2dq_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, dst);
        // Add (src-max_signed) for overflow lanes.
        SharedMacroAssemblerBase::Paddd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, scratch2);
    }

    #[inline]
    pub unsafe fn I32x4ExtAddPairwiseI16x8S(
        this: *mut Self,
        dst: XMMRegister,
        mut src: XMMRegister,
        scratch: Register,
    ) {
        let op =
            Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_i16x8_splat_0x0001(), scratch);
        // pmaddwd multiplies signed words in src and op, producing
        // signed doublewords, then adds pairwise.
        // src = |a|b|c|d|e|f|g|h|
        // dst = | a*1 + b*1 | c*1 + d*1 | e*1 + f*1 | g*1 + h*1 |
        if !CpuFeatures::IsSupported(AVX) && dst.base.op_ne(src.base) {
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            src = dst;
        }
        SharedMacroAssemblerBase::Pmaddwd_XMMRegister_XMMRegister_Operand(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            op,
        );
    }

    #[inline]
    pub unsafe fn I16x8ExtAddPairwiseI8x16S(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        scratch: XMMRegister,
        tmp: Register,
    ) {
        // pmaddubsw treats the first operand as unsigned, so pass the external
        // reference to it as the first operand.
        let op = Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_i8x16_splat_0x01(), tmp);
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovdqa(this as *mut Assembler, scratch, op);
            Assembler::vpmaddubsw_XMMRegister(this as *mut Assembler, dst, scratch, src);
        } else if dst.base.op_eq(src.base) {
            Assembler::movaps(this as *mut Assembler, scratch, op);
            Assembler::pmaddubsw_XMMRegister(this as *mut Assembler, scratch, src);
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, scratch);
        } else {
            Assembler::movaps(this as *mut Assembler, dst, op);
            Assembler::pmaddubsw_XMMRegister(this as *mut Assembler, dst, src);
        }
    }

    #[inline]
    pub unsafe fn I16x8ExtAddPairwiseI8x16U(this: *mut Self, dst: XMMRegister, src: XMMRegister, scratch: Register) {
        let op = Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_i8x16_splat_0x01(), scratch);
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpmaddubsw(this as *mut Assembler, dst, src, op);
        } else {
            if dst.base.op_ne(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            }
            Assembler::pmaddubsw(this as *mut Assembler, dst, op);
        }
    }

    #[inline]
    pub unsafe fn I8x16Swizzle(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        mask: XMMRegister,
        scratch: XMMRegister,
        tmp: Register,
        omit_add: bool,
    ) {
        if omit_add {
            // We have determined that the indices are immediates, and they are either
            // within bounds, or the top bit is set, so we can omit the add.
            SharedMacroAssemblerBase::Pshufb_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst,
                src,
                mask,
            );
            return;
        }
        // Out-of-range indices should return 0, add 112 so that any value > 15
        // saturates to 128 (top bit set), so pshufb will zero that lane.
        let op = Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_i8x16_swizzle_mask(), tmp);
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpaddusb(this as *mut Assembler, scratch, mask, op);
            Assembler::vpshufb_XMMRegister(this as *mut Assembler, dst, src, scratch);
        } else {
            Assembler::movaps(this as *mut Assembler, scratch, op);
            if dst.base.op_ne(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            }
            Assembler::paddusb_XMMRegister(this as *mut Assembler, scratch, mask);
            Assembler::pshufb_XMMRegister(this as *mut Assembler, dst, scratch);
        }
    }

    #[inline]
    pub unsafe fn I8x16PopcntPreAvx10(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        tmp1: XMMRegister,
        tmp2: XMMRegister,
        scratch: Register,
    ) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmovdqa(
                this as *mut Assembler,
                tmp1,
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_i8x16_splat_0x0f(), scratch),
            );
            Assembler::vpandn_XMMRegister(this as *mut Assembler, tmp2, tmp1, src);
            Assembler::vpand_XMMRegister(this as *mut Assembler, dst, tmp1, src);
            Assembler::vmovdqa(
                this as *mut Assembler,
                tmp1,
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_i8x16_popcnt_mask(), scratch),
            );
            Assembler::vpsrlw(this as *mut Assembler, tmp2, tmp2, 4);
            Assembler::vpshufb_XMMRegister(this as *mut Assembler, dst, tmp1, dst);
            Assembler::vpshufb_XMMRegister(this as *mut Assembler, tmp2, tmp1, tmp2);
            Assembler::vpaddb_XMMRegister(this as *mut Assembler, dst, dst, tmp2);
        } else if CpuFeatures::IsSupported(INTEL_ATOM) {
            // Pre-Goldmont low-power Intel microarchitectures have very slow
            // PSHUFB instruction, thus use PSHUFB-free divide-and-conquer
            // algorithm on these processors. ATOM CPU feature captures exactly
            // the right set of processors.
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp1, src);
            Assembler::psrlw(this as *mut Assembler, tmp1, 1);
            if dst.base.op_ne(src.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            }
            Assembler::andps(
                this as *mut Assembler,
                tmp1,
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_i8x16_splat_0x55(), scratch),
            );
            Assembler::psubb_XMMRegister(this as *mut Assembler, dst, tmp1);
            let splat_0x33 =
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_i8x16_splat_0x33(), scratch);
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp1, dst);
            Assembler::andps(this as *mut Assembler, dst, splat_0x33);
            Assembler::psrlw(this as *mut Assembler, tmp1, 2);
            Assembler::andps(this as *mut Assembler, tmp1, splat_0x33);
            Assembler::paddb_XMMRegister(this as *mut Assembler, dst, tmp1);
            Assembler::movaps_XMMRegister(this as *mut Assembler, tmp1, dst);
            Assembler::psrlw(this as *mut Assembler, dst, 4);
            Assembler::paddb_XMMRegister(this as *mut Assembler, dst, tmp1);
            Assembler::andps(
                this as *mut Assembler,
                dst,
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_i8x16_splat_0x0f(), scratch),
            );
        } else {
            Assembler::movaps(
                this as *mut Assembler,
                tmp1,
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_i8x16_splat_0x0f(), scratch),
            );
            let mask =
                Self::ExternalReferenceAsOperand(this, ExternalReference::address_of_wasm_i8x16_popcnt_mask(), scratch);
            if tmp2.base.op_ne(tmp1.base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, tmp2, tmp1);
            }
            Assembler::andps_XMMRegister(this as *mut Assembler, tmp1, src);
            Assembler::andnps_XMMRegister(this as *mut Assembler, tmp2, src);
            Assembler::psrlw(this as *mut Assembler, tmp2, 4);
            Assembler::movaps(this as *mut Assembler, dst, mask);
            Assembler::pshufb_XMMRegister(this as *mut Assembler, dst, tmp1);
            Assembler::movaps(this as *mut Assembler, tmp1, mask);
            Assembler::pshufb_XMMRegister(this as *mut Assembler, tmp1, tmp2);
            Assembler::paddb_XMMRegister(this as *mut Assembler, dst, tmp1);
        }
    }

    /// All implementation-specific methods must be called through this.
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut MacroAssembler { this as *mut MacroAssembler }

    #[inline]
    pub unsafe fn ExternalReferenceAsOperand(
        this: *mut Self,
        reference: ExternalReference,
        scratch: Register,
    ) -> Operand {
        MacroAssembler::ExternalReferenceAsOperand_ExternalReference(Self::impl_(this), reference, scratch)
    }

    #[inline]
    pub unsafe fn FloatUnop(
        this: *mut Self,
        dst: XMMRegister,
        mut src: XMMRegister,
        tmp: Register,
        op: rt::MemberFn,
        ext: ExternalReference,
    ) {
        if !CpuFeatures::IsSupported(AVX) && dst.base.op_ne(src.base) {
            Assembler::movaps_XMMRegister(this as *mut Assembler, dst, src);
            src = dst;
        }
        let assm = this as *mut SharedMacroAssemblerBase;
        op.get::<unsafe fn(*mut SharedMacroAssemblerBase, u8, u8, Operand), _>(assm)(
            op.adjust(assm),
            rt::same_bytes(dst),
            rt::same_bytes(src),
            Self::ExternalReferenceAsOperand(this, ext, tmp),
        );
    }
}
