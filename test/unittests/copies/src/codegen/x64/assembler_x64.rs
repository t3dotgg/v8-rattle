// Copyright (c) 1994-2006 Sun Microsystems Inc.
// All Rights Reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
// - Redistributions of source code must retain the above copyright notice,
// this list of conditions and the following disclaimer.
//
// - Redistribution in binary form must reproduce the above copyright
// notice, this list of conditions and the following disclaimer in the
// documentation and/or other materials provided with the distribution.
//
// - Neither the name of Sun Microsystems or the names of contributors may
// be used to endorse or promote products derived from this software without
// specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS
// IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO,
// THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
// PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR
// CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
// EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
// PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
// PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
// LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
// NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
// SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// The original source code covered by the above license above has been
// modified significantly by Google Inc.
// Copyright 2012 the V8 project authors. All rights reserved.
//
// From src/codegen/x64/assembler-x64.h

use crate::src::codegen::cpu_features::{AVX, AVX2};
use crate::src::codegen::x64::assembler_x64::{Assembler, Operand};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, YMMRegister, xmm0};
use crate::src::common::globals::kInt32Size;

impl Assembler {
    #[inline]
    pub unsafe fn orl_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_or(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn xchgl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_xchg_Register(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn xorl_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_xor(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn vsd_YMMRegister_Operand(this: *mut Self, op: u8, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(this, op, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vsd_YMMRegister_YMMRegister(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vinstr_YMMRegister_6be9(this, op, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vpbroadcastb_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_YMMRegister_2829(this, 0x78, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x58, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastq_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x59, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastq_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x59, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }
}
