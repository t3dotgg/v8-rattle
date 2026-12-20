// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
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
// From src/codegen/x64/assembler-x64-inl.h, src/codegen/x64/assembler-x64.cc, src/codegen/x64/assembler-x64.h

use crate::imports::strcmp;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_AssemblerBuffer;
use crate::lib::__tree::{
    __tree_iterator_db61, __tree_iterator_e025, __tree_iterator_f3ff, __tree_node_651f,
    __tree_node___value_type_usize_i32_void_ptr, __tree_node_f713,
};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__vector::vector::{vector_JumpInfo, vector_i32};
use crate::lib::deque::{__Cr_deque_04573, __Cr_op_eq_T_T_4611b, __deque_iterator_i32_i32_ptr_4e4a};
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_Label_ptr_vector_i32, map_i32_JumpInfo,
    map_i32_i32, multimap_usize_i32,
};
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::cpu::cpu::CPU;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::{
    ReadUnalignedValue_Handle_Object, base_ReadUnalignedValue_usize_28_77a81, base_ReadUnalignedValue_usize_28_b9eef,
    base_WriteUnalignedValue_usize_T_53_78337, base_WriteUnalignedValue_usize_T_53_e5471,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::{
    AssemblerBase, AssemblerBuffer, AssemblerBuffer_vtable, AssemblerOptions, CpuFeatures_supported_,
    CpuFeatures_supports_cetss_, CpuFeatures_supports_simd_128_, HeapNumberRequest, JumpOptimizationInfo,
    JumpOptimizationInfo_JumpInfo, assembler_base_buffer_growth_strategy,
};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{
    APX_F, AVX, AVX10_1, AVX2, AVX_VNNI, AVX_VNNI_INT8, BMI1, BMI2, CETSS, CpuFeature, CpuFeatures, F16C, FMA3,
    INTEL_ATOM, INTEL_JCC_ERRATUM_MITIGATION, LZCNT, POPCNT, SAHF, SSE3, SSE4_1, SSE4_2, SSSE3,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache;
use crate::src::codegen::jump_table_info::JumpTableInfoWriter;
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::reloc_info::{
    ICacheFlushMode, RelocInfo, RelocInfoWriter, RelocInfo_Mode, SKIP_ICACHE_FLUSH, WritableRelocInfo,
};
use crate::src::codegen::safepoint_table_base::SafepointTableBuilderBase;
use crate::src::codegen::x64::register_x64::{
    Register, XMMRegister, YMMRegister, rax, rbp, rbx, rcx, rdx, rsp, xmm0, xmm4, ymm0, ymm4,
};
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{WasmCodePointer, kInt32Size, kInt64Size, kSystemPointerSize, kTaggedSize};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::code::Code;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::memcopy::MemMove;
use crate::src::utils::utils::{is_int8, is_uint16_i32, is_uint8_i32};
use rt::offset_of;

impl CpuFeatures {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn SupportsOptimizer() -> bool { true }
}

impl Assembler {
    // -----------------------------------------------------------------------------
    // Implementation of Assembler

    #[inline]
    pub unsafe fn emit_rex_64_Register_Register(this: *mut Self, reg: Register, rm_reg: Register) {
        Self::emit(this, (0x48 | (reg.high_bit() << 2) | rm_reg.high_bit()) as u8);
    }

    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of both register codes.
    /// High bit of reg goes to REX.R, high bit of rm_reg goes to REX.B.
    /// REX.W is set.
    #[inline]
    pub unsafe fn emit_rex_64_XMMRegister_Register(this: *mut Self, reg: XMMRegister, rm_reg: Register) {
        Self::emit(this, (0x48 | ((reg.base.code() & 8) as i32 >> 1) | (rm_reg.base.code() as i32 >> 3)) as u8);
    }

    #[inline]
    pub unsafe fn emit_rex_64_Register_XMMRegister(this: *mut Self, reg: Register, rm_reg: XMMRegister) {
        Self::emit(this, (0x48 | ((reg.base.code() & 8) as i32 >> 1) | (rm_reg.base.code() as i32 >> 3)) as u8);
    }

    #[inline]
    pub unsafe fn emit_rex_64_XMMRegister_XMMRegister(this: *mut Self, reg: XMMRegister, rm_reg: XMMRegister) {
        Self::emit(this, (0x48 | ((reg.base.code() & 8) as i32 >> 1) | (rm_reg.base.code() as i32 >> 3)) as u8);
    }

    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of the destination, index, and base register codes.
    /// The high bit of reg is used for REX.R, the high bit of op's base
    /// register is used for REX.B, and the high bit of op's index register
    /// is used for REX.X.  REX.W is set.
    #[inline]
    pub unsafe fn emit_rex_64_Register_Operand(this: *mut Self, reg: Register, op: Operand) {
        Self::emit(this, 0x48 | ((reg.high_bit() as u8) << 2) | op.rex());
    }

    #[inline]
    pub unsafe fn emit_rex_64_XMMRegister_Operand(this: *mut Self, reg: XMMRegister, op: Operand) {
        Self::emit(this, 0x48 | ((reg.base.code() & 8) as i32 >> 1) as u8 | op.rex());
    }

    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of the register code.
    /// The high bit of register is used for REX.B.
    /// REX.W is set and REX.R and REX.X are clear.
    #[inline]
    pub unsafe fn emit_rex_64_Register(this: *mut Self, rm_reg: Register) {
        Self::emit(this, (0x48 | rm_reg.high_bit()) as u8);
    }

    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of the index and base register codes.
    /// The high bit of op's base register is used for REX.B, and the high
    /// bit of op's index register is used for REX.X.
    /// REX.W is set and REX.R clear.
    #[inline]
    pub unsafe fn emit_rex_64_Operand(this: *mut Self, op: Operand) { Self::emit(this, 0x48 | op.rex()); }

    /// High bit of reg goes to REX.R, high bit of rm_reg goes to REX.B.
    /// REX.W is clear.
    #[inline]
    pub unsafe fn emit_rex_32_Register(this: *mut Self, reg: Register, rm_reg: Register) {
        Self::emit(this, (0x40 | (reg.high_bit() << 2) | rm_reg.high_bit()) as u8);
    }

    /// The high bit of reg is used for REX.R, the high bit of op's base
    /// register is used for REX.B, and the high bit of op's index register
    /// is used for REX.X.  REX.W is cleared.
    #[inline]
    pub unsafe fn emit_rex_32_Operand(this: *mut Self, reg: Register, op: Operand) {
        Self::emit(this, 0x40 | ((reg.high_bit() as u8) << 2) | op.rex());
    }

    /// High bit of rm_reg goes to REX.B.
    /// REX.W, REX.R and REX.X are clear.
    #[inline]
    pub unsafe fn emit_rex_32(this: *mut Self, rm_reg: Register) { Self::emit(this, (0x40 | rm_reg.high_bit()) as u8); }

    /// High bit of reg goes to REX.R, high bit of rm_reg goes to REX.B.
    /// REX.W is cleared.  If no REX bits are set, no byte is emitted.
    #[inline]
    pub unsafe fn emit_optional_rex_32_Register_Register(this: *mut Self, reg: Register, rm_reg: Register) {
        let rex_bits = ((reg.high_bit() << 2) | rm_reg.high_bit()) as u8;
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }

    /// The high bit of reg is used for REX.R, the high bit of op's base
    /// register is used for REX.B, and the high bit of op's index register
    /// is used for REX.X.  REX.W is cleared.  If no REX bits are set, nothing
    /// is emitted.
    #[inline]
    pub unsafe fn emit_optional_rex_32_Register_Operand(this: *mut Self, reg: Register, op: Operand) {
        let rex_bits = ((reg.high_bit() as u8) << 2) | op.rex();
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }

    /// As for emit_optional_rex_32(Register, Operand), except that
    /// the register is an XMM register.
    #[inline]
    pub unsafe fn emit_optional_rex_32_XMMRegister_Operand(this: *mut Self, reg: XMMRegister, op: Operand) {
        let rex_bits = ((reg.base.code() & 8) as i32 >> 1) as u8 | op.rex();
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }

    /// As for emit_optional_rex_32(Register, Register), except that
    /// the registers are XMM registers.
    #[inline]
    pub unsafe fn emit_optional_rex_32_XMMRegister_XMMRegister(this: *mut Self, reg: XMMRegister, base: XMMRegister) {
        let rex_bits = (((reg.base.code() & 8) as i32 >> 1) | ((base.base.code() & 8) as i32 >> 3)) as u8;
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }

    /// As for emit_optional_rex_32(Register, Register), except that
    /// one of the registers is an XMM registers.
    #[inline]
    pub unsafe fn emit_optional_rex_32_XMMRegister_Register(this: *mut Self, reg: XMMRegister, base: Register) {
        let rex_bits = (((reg.base.code() & 8) as i32 >> 1) | ((base.base.code() & 8) as i32 >> 3)) as u8;
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }

    /// As for emit_optional_rex_32(Register, Register), except that
    /// one of the registers is an XMM registers.
    #[inline]
    pub unsafe fn emit_optional_rex_32_Register_XMMRegister(this: *mut Self, reg: Register, base: XMMRegister) {
        let rex_bits = (((reg.base.code() & 8) as i32 >> 1) | ((base.base.code() & 8) as i32 >> 3)) as u8;
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }

    /// Optionally do as emit_rex_32(Register) if the register number has
    /// the high bit set.
    #[inline]
    pub unsafe fn emit_optional_rex_32_Register(this: *mut Self, rm_reg: Register) {
        if rm_reg.high_bit() != 0 {
            Self::emit(this, 0x41);
        }
    }

    #[inline]
    pub unsafe fn emit_optional_rex_32_XMMRegister(this: *mut Self, rm_reg: XMMRegister) {
        if rm_reg.high_bit() != 0 {
            Self::emit(this, 0x41);
        }
    }

    /// Optionally do as emit_rex_32(Operand) if the operand register
    /// numbers have a high bit set.
    #[inline]
    pub unsafe fn emit_optional_rex_32(this: *mut Self, op: Operand) {
        if op.rex() != 0 {
            Self::emit(this, 0x40 | op.rex());
        }
    }

    /// Prefix helpers for instructions with a byte-register operand. A REX (or
    /// REX2) prefix is required to address sil/dil/bpl/spl and r8b-r15b instead
    /// of ah/ch/dh/bh, so it is always emitted unless every byte operand is one of
    /// al, cl, dl and bl, in which case it is only emitted if the other operands
    /// need it. Extended registers are never byte registers, so they always get
    /// REX2.
    /// {byte_reg} is the only operand: no REX/REX2 prefix is emitted for al, bl,
    /// cl, dl (the 0F escape still is, for map 1).
    #[inline]
    pub unsafe fn emit_rex2_or_optional_rex_8(this: *mut Self, byte_reg: Register, m: Assembler_Rex2MapID) {
        if !byte_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            Self::emit_rex2_or_rex_32_Register(this, byte_reg, m);
        } else {
            // The only operand is one of al, bl, cl, dl: no REX/REX2 prefix is needed.
            Self::emit_legacy_map_escape(this, m);
        }
    }

    #[inline]
    pub unsafe fn emit_rex2_or_optional_rex_8_Operand(
        this: *mut Self,
        byte_reg: Register,
        op: Operand,
        m: Assembler_Rex2MapID,
    ) {
        if !byte_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            Self::emit_rex2_or_rex_32_Register_Operand(this, byte_reg, op, m);
        } else {
            Self::emit_optional_rex2_or_rex_32_Register_Operand(this, byte_reg, op, m);
        }
    }

    /// Both registers are byte operands and the only operands: no REX/REX2 prefix
    /// is emitted if both are one of al, bl, cl, dl (the 0F escape still is, for
    /// map 1).
    #[inline]
    pub unsafe fn emit_rex2_or_optional_rex_8_Register(
        this: *mut Self,
        byte_reg: Register,
        byte_rm_reg: Register,
        m: Assembler_Rex2MapID,
    ) {
        if !byte_reg.is_byte_register() || !byte_rm_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            Self::emit_rex2_or_rex_32_Register_Register(this, byte_reg, byte_rm_reg, m);
        } else {
            // Both operands are one of al, bl, cl, dl: no REX/REX2 prefix is needed.
            Self::emit_legacy_map_escape(this, m);
        }
    }

    /// Only {byte_rm_reg} is a byte operand ({reg} is a full-width register), as
    /// in movzx/movsx from a byte register.
    #[inline]
    pub unsafe fn emit_rex2_or_optional_rex_8_rm(
        this: *mut Self,
        reg: Register,
        byte_rm_reg: Register,
        m: Assembler_Rex2MapID,
    ) {
        if !byte_rm_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            Self::emit_rex2_or_rex_32_Register_Register(this, reg, byte_rm_reg, m);
        } else {
            Self::emit_optional_rex2_or_rex_32_Register_Register(this, reg, byte_rm_reg, m);
        }
    }

    /// byte 1 of 3-byte VEX
    #[inline]
    pub unsafe fn emit_vex3_byte1_XMMRegister(
        this: *mut Self,
        reg: XMMRegister,
        rm: XMMRegister,
        m: Assembler_LeadingOpcode,
    ) {
        let rxb = (!((reg.high_bit() << 2) | rm.high_bit()) as u8) << 5;
        Self::emit(this, rxb | m as u8);
    }

    /// byte 1 of 3-byte VEX
    #[inline]
    pub unsafe fn emit_vex3_byte1(this: *mut Self, reg: XMMRegister, rm: Operand, m: Assembler_LeadingOpcode) {
        let rxb = !(((reg.high_bit() as u8) << 2) | rm.rex()) << 5;
        Self::emit(this, rxb | m as u8);
    }

    /// byte 1 of 2-byte VEX
    #[inline]
    pub unsafe fn emit_vex2_byte1(
        this: *mut Self,
        reg: XMMRegister,
        v: XMMRegister,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
    ) {
        // The 2-byte VEX prefix encodes can only address xmm0-15.
        let rv = (!((reg.high_bit() << 4) | v.base.code() as i32) as u8) << 3;
        Self::emit(this, (rv as Assembler_SIMDPrefix | l | pp) as u8);
    }

    /// byte 2 of 3-byte VEX
    #[inline]
    pub unsafe fn emit_vex3_byte2(
        this: *mut Self,
        w: Assembler_VexW,
        v: XMMRegister,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
    ) {
        Self::emit(this, (w | ((!(v.base.code() as Assembler_VexW) & 0xf) << 3) | l | pp) as u8);
    }

    #[inline]
    pub unsafe fn emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
        this: *mut Self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: XMMRegister,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
        mm: Assembler_LeadingOpcode,
        w: Assembler_VexW,
    ) {
        if rm.high_bit() != 0 || mm != Self::k0F || w != Self::kW0 {
            Self::emit_vex3_byte0(this);
            Self::emit_vex3_byte1_XMMRegister(this, reg, rm, mm);
            Self::emit_vex3_byte2(this, w, vreg, l, pp);
        } else {
            Self::emit_vex2_byte0(this);
            Self::emit_vex2_byte1(this, reg, vreg, l, pp);
        }
    }

    #[inline]
    pub unsafe fn emit_vex_prefix_Register(
        this: *mut Self,
        reg: Register,
        vreg: Register,
        rm: Register,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
        mm: Assembler_LeadingOpcode,
        w: Assembler_VexW,
    ) {
        let ireg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(reg.base.code());
        let ivreg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(vreg.base.code());
        let irm = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(rm.base.code());
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(this, ireg, ivreg, irm, l, pp, mm, w);
    }

    #[inline]
    pub unsafe fn emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
        this: *mut Self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: Operand,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
        mm: Assembler_LeadingOpcode,
        w: Assembler_VexW,
    ) {
        if rm.rex() != 0 || mm != Self::k0F || w != Self::kW0 {
            Self::emit_vex3_byte0(this);
            Self::emit_vex3_byte1(this, reg, rm, mm);
            Self::emit_vex3_byte2(this, w, vreg, l, pp);
        } else {
            Self::emit_vex2_byte0(this);
            Self::emit_vex2_byte1(this, reg, vreg, l, pp);
        }
    }

    #[inline]
    pub unsafe fn emit_vex_prefix(
        this: *mut Self,
        reg: Register,
        vreg: Register,
        rm: Operand,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
        mm: Assembler_LeadingOpcode,
        w: Assembler_VexW,
    ) {
        let ireg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(reg.base.code());
        let ivreg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(vreg.base.code());
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(this, ireg, ivreg, rm, l, pp, mm, w);
    }

    /// Emit the vector-form EVEX prefix (reuses emit_evex_byte0() above). Shared
    /// by any EVEX-encoded feature (AVX10, APX).
    /// Vector-form EVEX prefix, shared by AVX10.1 and APX.
    #[inline]
    pub unsafe fn emit_evex_byte1_XMMRegister(
        this: *mut Self,
        reg: XMMRegister,
        rm: XMMRegister,
        m: Assembler_LeadingOpcode,
    ) {
        let rxb = (!((reg.high_bit() << 2) | (rm.bit4() << 1) | rm.high_bit()) as u8) << 5;
        let r1 = if reg.bit4() != 0 { 0i32 } else { 0x10i32 } as u8;
        Self::emit(this, rxb | r1 | m as u8);
    }

    #[inline]
    pub unsafe fn emit_evex_byte1(this: *mut Self, reg: XMMRegister, rm: Operand, m: Assembler_LeadingOpcode) {
        // Same base/index EGPR routing as the APX legacy-extended EVEX prefix; the
        // only vector-specific field here is the 3-bit map id (m).
        let r3 = (!reg.high_bit() & 1) as u8;
        let x3b3 = !rm.rex() & 3;
        let r4 = (!reg.bit4() & 1) as u8;
        let b4: u8 = 0;
        Self::emit(
            this,
            (((r3 as Assembler_LeadingOpcode) << 7)
                | ((x3b3 as Assembler_LeadingOpcode) << 5)
                | ((r4 as Assembler_LeadingOpcode) << 4)
                | ((b4 as Assembler_LeadingOpcode) << 3)
                | m) as u8,
        );
    }

    #[inline]
    pub unsafe fn emit_evex_byte2(this: *mut Self, w: Assembler_VexW, v: XMMRegister, pp: Assembler_SIMDPrefix) {
        // Register-direct r/m (ModRM.Mod == 3): EVEX.U must be 1.
        Self::emit(this, (w | ((!(v.base.code() as Assembler_VexW) & 0xf) << 3) | 4 | pp) as u8);
    }

    #[inline]
    pub unsafe fn emit_evex_byte2_Operand(
        this: *mut Self,
        w: Assembler_VexW,
        v: XMMRegister,
        rm: Operand,
        pp: Assembler_SIMDPrefix,
    ) {
        let u: u8 = 1;
        Self::emit(
            this,
            (w | ((!(v.base.code() as Assembler_VexW) & 0xf) << 3) | ((u as Assembler_VexW) << 2) | pp) as u8,
        );
    }

    /// TODO(fanchen): support b(broadcast).
    #[inline]
    pub unsafe fn emit_evex_byte3(
        this: *mut Self,
        l: Assembler_VectorLength,
        v: XMMRegister,
        aaa: Assembler_OpMask,
        z: Assembler_MaskingType,
    ) {
        let v1 = if v.bit4() != 0 { 0i32 } else { 8i32 } as u8;
        Self::emit(this, (z | (l << 3) | v1 as Assembler_MaskingType | aaa) as u8);
    }

    #[inline]
    pub unsafe fn emit_evex_prefix_XMMRegister(
        this: *mut Self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: XMMRegister,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
        mm: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        aaa: Assembler_OpMask,
        z: Assembler_MaskingType,
    ) {
        Self::emit_evex_byte0(this);
        Self::emit_evex_byte1_XMMRegister(this, reg, rm, mm);
        Self::emit_evex_byte2(this, w, vreg, pp);
        Self::emit_evex_byte3(this, l, vreg, aaa, z);
    }

    #[inline]
    pub unsafe fn emit_evex_prefix(
        this: *mut Self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: Operand,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
        mm: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        aaa: Assembler_OpMask,
        z: Assembler_MaskingType,
    ) {
        Self::emit_evex_byte0(this);
        Self::emit_evex_byte1(this, reg, rm, mm);
        Self::emit_evex_byte2_Operand(this, w, vreg, rm, pp);
        Self::emit_evex_byte3(this, l, vreg, aaa, z);
    }

    /// Read/Modify the code target in the relative branch/call instruction at pc.
    /// On the x64 architecture, we use relative jumps with a 32-bit displacement
    /// to jump to other InstructionStream objects in the InstructionStream space
    /// in the heap. Jumps to C functions are done indirectly through a 64-bit
    /// register holding the absolute address of the target. These functions
    /// convert between absolute Addresses of InstructionStream objects and the
    /// relative displacements stored in the code. The isolate argument is unused
    /// (and may be nullptr) when skipping flushing.
    #[inline]
    pub unsafe fn target_address_at(pc: usize, constant_pool: usize) -> usize {
        (base_ReadUnalignedValue_usize_28_77a81::<i32>(pc) as usize).wrapping_add(pc).wrapping_add(4)
    }

    #[inline]
    pub unsafe fn set_target_address_at(
        pc: usize,
        constant_pool: usize,
        target: usize,
        jit_allocation: *mut WritableJitAllocation,
        icache_flush_mode: ICacheFlushMode,
    ) {
        if !jit_allocation.is_null() {
            WritableJitAllocation::WriteUnalignedValue::<i32>(
                jit_allocation,
                pc,
                Self::relative_target_offset(target, pc),
            );
        } else {
            base_WriteUnalignedValue_usize_T_53_e5471::<i32>(pc, Self::relative_target_offset(target, pc));
        }
        if icache_flush_mode != SKIP_ICACHE_FLUSH {
            FlushInstructionCache(pc, size_of::<i32>());
        }
    }

    #[inline]
    pub unsafe fn relative_target_offset(target: usize, pc: usize) -> i32 {
        let offset = target.wrapping_sub(pc).wrapping_sub(4);
        offset as i32
    }

    /// This sets the internal reference at the pc.
    #[inline]
    pub unsafe fn deserialization_set_target_internal_reference_at(
        pc: usize,
        target: usize,
        jit_allocation: *mut WritableJitAllocation,
        mode: RelocInfo_Mode,
    ) {
        WritableJitAllocation::WriteUnalignedValue::<usize>(jit_allocation, pc, target);
    }

    #[inline]
    pub unsafe fn code_target_object_handle_at(this: *mut Self, pc: usize) -> DirectHandle<Code> {
        DirectHandle::<Code>::internal_new_T_674_f08ef(AssemblerBase::GetCodeTarget(
            this as *const AssemblerBase,
            base_ReadUnalignedValue_usize_28_77a81::<i32>(pc) as isize,
        ))
    }

    #[inline]
    pub unsafe fn compressed_embedded_object_handle_at(this: *mut Self, pc: usize) -> DirectHandle<HeapObject> {
        DirectHandle::<HeapObject>::internal_new_T_674_f08ef(AssemblerBase::GetEmbeddedObject(
            this as *const AssemblerBase,
            base_ReadUnalignedValue_usize_28_77a81::<u32>(pc) as usize,
        ))
    }

    /// During code generation builtin targets in PC-relative call/jump
    /// instructions are temporarily encoded as builtin ID until the generated
    /// code is moved into the code space.
    #[inline]
    pub unsafe fn target_builtin_at(pc: usize) -> Builtin {
        let builtin_id = base_ReadUnalignedValue_usize_28_77a81::<i32>(pc);
        builtin_id
    }

    /// Read/modify the uint32 constant used at pc.
    #[inline]
    pub unsafe fn uint32_constant_at(pc: usize, constant_pool: usize) -> u32 {
        base_ReadUnalignedValue_usize_28_77a81::<u32>(pc)
    }

    #[inline]
    pub unsafe fn set_uint32_constant_at(
        pc: usize,
        constant_pool: usize,
        new_constant: u32,
        jit_allocation: *mut WritableJitAllocation,
        icache_flush_mode: ICacheFlushMode,
    ) {
        if !jit_allocation.is_null() {
            WritableJitAllocation::WriteUnalignedValue::<u32>(jit_allocation, pc, new_constant);
        } else {
            base_WriteUnalignedValue_usize_T_53_e5471::<u32>(pc, new_constant);
        }
        if icache_flush_mode != SKIP_ICACHE_FLUSH {
            FlushInstructionCache(pc, size_of::<u32>());
        }
    }
}

impl WritableRelocInfo {
    // -----------------------------------------------------------------------------
    // Implementation of RelocInfo

    /// Apply a relocation by delta bytes. When the code object is moved, PC
    /// relative addresses have to be updated as well as absolute addresses
    /// inside the code (internal references).
    /// Do not forget to flush the icache afterwards!
    /// The modes possibly affected by apply must be in kApplyMask.
    #[inline(always)]
    pub unsafe fn apply(this: *mut Self, delta: isize) {
        if RelocInfo::IsCodeTarget((*this).base.rmode_)
            || RelocInfo::IsNearBuiltinEntry((*this).base.rmode_)
            || RelocInfo::IsWasmStubCall((*this).base.rmode_)
        {
            WritableJitAllocation::WriteUnalignedValue::<i32>(
                (*this).jit_allocation_,
                (*this).base.pc_,
                base_ReadUnalignedValue_usize_28_77a81::<i32>((*this).base.pc_).wrapping_sub(delta as i32),
            );
        } else if RelocInfo::IsInternalReference((*this).base.rmode_) {
            // Absolute code pointer inside code object moves with the code object.
            WritableJitAllocation::WriteUnalignedValue::<usize>(
                (*this).jit_allocation_,
                (*this).base.pc_,
                base_ReadUnalignedValue_usize_28_77a81::<usize>((*this).base.pc_).wrapping_add(delta as usize),
            );
        }
    }
}

impl RelocInfo {
    /// this relocation applies to;
    /// can only be called if IsCodeTarget(rmode_)
    #[inline(always)]
    pub unsafe fn target_address(this: *mut Self) -> usize {
        Assembler::target_address_at((*this).pc_, (*this).constant_pool_)
    }

    /// Read the address of the word containing the target_address in an
    /// instruction stream.  What this means exactly is architecture-independent.
    /// The only architecture-independent user of this function is the serializer.
    /// The serializer uses it to find out how many raw bytes of instruction to
    /// output before the next target.  Architecture-independent code shouldn't
    /// dereference the pointer it gets back from this.
    #[inline(always)]
    pub unsafe fn target_address_address(this: *mut Self) -> usize { (*this).pc_ }

    /// Returns the address of the constant pool entry where the target address
    /// is held.  This should only be called if IsInConstantPool returns true.
    #[inline(always)]
    pub unsafe fn constant_pool_entry_address(this: *mut Self) -> usize { rt::fatal!(V8_Fatal, c"unreachable code") }

    /// This indicates how much space a target takes up when deserializing a code
    /// stream.  For most architectures this is just the size of a pointer.  For
    /// an instruction like movw/movt where the target bits are mixed into the
    /// instruction bits the size of the target will be zero, indicating that the
    /// serializer should not step forwards in memory after a target is resolved
    /// and written.  In this case the target_address_address function above
    /// should return the end of the instructions to be patched, allowing the
    /// deserializer to deserialize the instructions as raw bytes and put them in
    /// place, ready to be patched with the target.
    #[inline(always)]
    pub unsafe fn target_address_size(this: *mut Self) -> i32 {
        if Self::IsCodedSpecially(this) {
            Assembler::kSpecialTargetSize
        } else if Self::IsCompressedEmbeddedObject((*this).rmode_) {
            kTaggedSize
        } else {
            kSystemPointerSize
        }
    }

    /// Cage base value is used for decompressing compressed embedded references.
    #[inline(always)]
    pub unsafe fn target_object(this: *mut Self) -> Tagged_HeapObject {
        if Self::IsCompressedEmbeddedObject((*this).rmode_) {
            let compressed = base_ReadUnalignedValue_usize_28_77a81::<u32>((*this).pc_);
            let obj = Tagged_Object::new_usize(
                V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(compressed),
            );
            return Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
        }
        Cast_HeapObject_Object_Tagged(
            Tagged_Object::new_usize(base_ReadUnalignedValue_usize_28_77a81::<usize>((*this).pc_)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline(always)]
    pub unsafe fn target_object_handle(this: *mut Self, origin: *mut Assembler) -> DirectHandle<HeapObject> {
        if Self::IsCodeTarget((*this).rmode_) {
            DirectHandle::<HeapObject>::new_T_669::<Code>(Assembler::code_target_object_handle_at(origin, (*this).pc_))
        } else {
            if Self::IsCompressedEmbeddedObject((*this).rmode_) {
                return Assembler::compressed_embedded_object_handle_at(origin, (*this).pc_);
            }
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                HeapObject,
            >(
                ReadUnalignedValue_Handle_Object((*this).pc_),
                SourceLocation::CurrentIfDebug(),
            ))
        }
    }

    /// Read the reference in the instruction this relocation
    /// applies to; can only be called if rmode_ is EXTERNAL_REFERENCE.
    #[inline(always)]
    pub unsafe fn target_external_reference(this: *mut Self) -> usize {
        base_ReadUnalignedValue_usize_28_77a81::<usize>((*this).pc_)
    }
}

impl WritableRelocInfo {
    #[inline(always)]
    pub unsafe fn set_target_external_reference(this: *mut Self, target: usize, icache_flush_mode: ICacheFlushMode) {
        WritableJitAllocation::WriteUnalignedValue::<usize>((*this).jit_allocation_, (*this).base.pc_, target);
        if icache_flush_mode != SKIP_ICACHE_FLUSH {
            FlushInstructionCache((*this).base.pc_, size_of::<usize>());
        }
    }

    #[inline(always)]
    pub unsafe fn set_wasm_code_pointer(this: *mut Self, target: usize) {
        WritableJitAllocation::WriteUnalignedValue::<usize>((*this).jit_allocation_, (*this).base.pc_, target);
    }
}

impl RelocInfo {
    #[inline(always)]
    pub unsafe fn wasm_code_pointer_table_entry(this: *const Self) -> WasmCodePointer {
        WasmCodePointer::new_u32(base_ReadUnalignedValue_usize_28_77a81::<u32>((*this).pc_))
    }
}

impl WritableRelocInfo {
    #[inline(always)]
    pub unsafe fn set_wasm_code_pointer_table_entry(
        this: *mut Self,
        target: WasmCodePointer,
        icache_flush_mode: ICacheFlushMode,
    ) {
        WritableJitAllocation::WriteUnalignedValue::<u32>((*this).jit_allocation_, (*this).base.pc_, target.value());
        if icache_flush_mode != SKIP_ICACHE_FLUSH {
            FlushInstructionCache((*this).base.pc_, size_of::<usize>());
        }
    }
}

impl RelocInfo {
    /// Read the reference in the instruction this relocation
    /// applies to; can only be called if rmode_ is INTERNAL_REFERENCE.
    #[inline(always)]
    pub unsafe fn target_internal_reference(this: *mut Self) -> usize {
        base_ReadUnalignedValue_usize_28_77a81::<usize>((*this).pc_)
    }

    /// Return the JSDispatchHandle this relocation applies to;
    /// can only be called if rmode_ is JS_DISPATCH_HANDLE.
    #[inline(always)]
    pub unsafe fn js_dispatch_handle(this: *mut Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        base_ReadUnalignedValue_usize_28_b9eef::<StrongAlias<JSDispatchHandleAliasTag, u32>>((*this).pc_)
    }
}

impl WritableRelocInfo {
    /// Use this overload only when an InstructionStream host is not available.
    #[inline(always)]
    pub unsafe fn set_target_object(this: *mut Self, target: Tagged_HeapObject, icache_flush_mode: ICacheFlushMode) {
        if RelocInfo::IsCompressedEmbeddedObject((*this).base.rmode_) {
            // We must not compress pointers to objects outside of the main pointer
            // compression cage as we wouldn't be able to decompress them with the
            // correct cage base.
            let tagged = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(target.base.ptr());
            WritableJitAllocation::WriteUnalignedValue::<u32>((*this).jit_allocation_, (*this).base.pc_, tagged);
        } else {
            WritableJitAllocation::WriteUnalignedValue::<usize>(
                (*this).jit_allocation_,
                (*this).base.pc_,
                target.base.ptr(),
            );
        }
        if icache_flush_mode != SKIP_ICACHE_FLUSH {
            FlushInstructionCache((*this).base.pc_, size_of::<usize>());
        }
    }
}

impl RelocInfo {
    /// Decodes builtin ID encoded as a PC-relative offset. This encoding is used
    /// during code generation of call/jump with NEAR_BUILTIN_ENTRY.
    #[inline(always)]
    pub unsafe fn target_builtin_at(this: *mut Self, origin: *mut Assembler) -> Builtin {
        Assembler::target_builtin_at((*this).pc_)
    }
}

// -----------------------------------------------------------------------------
// Implementation of CpuFeatures

#[inline]
pub unsafe fn xgetbv(xcr: u32) -> usize { rt::xgetbv(xcr) as usize }

pub unsafe fn OSHasAVXSupport() -> bool {
    // Check whether OS claims to support AVX.
    let feature_mask = xgetbv(0); // XCR_XFEATURE_ENABLED_MASK
    (feature_mask & 6) == 6
}

impl CpuFeatures {
    pub unsafe fn SupportsSimd128() -> bool {
        if Self::IsSupported(SSE4_1) {
            return true;
        }
        false
    }
}

#[inline]
pub unsafe fn CpuFeaturesFromCompiler() -> EnumSet<u32> {
    // Use compiler-defined macros to detect CPU features enabled by -march flags.
    // These macros are set by Clang/GCC based on the target architecture.
    // Note: SSE2 and CMOV are baseline x64 requirements and not in the enum.
    let mut features = <EnumSet<u32>>::base_new_8ecf6();
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, SAHF);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, SSE3);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, SSSE3);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, SSE4_1);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, SSE4_2);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, AVX);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, AVX2);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, FMA3);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, F16C);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, BMI1);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, BMI2);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, LZCNT);
    <EnumSet<u32>>::Add_CpuFeature(&raw mut features, POPCNT);
    features
}

impl CpuFeatures {
    /// Platform-dependent implementation.
    pub unsafe fn ProbeImpl(cross_compile: bool) {
        // Only use statically determined features for cross compile (snapshot).
        if cross_compile {
            <EnumSet<u32>>::op_or_assign_CpuFeatureSet(CpuFeatures_supported_.p(), CpuFeaturesFromCompiler());
            return;
        }
        rt::local!(cpu, CPU);
        CPU::ctor(cpu);
        // SSE2 support is mandatory.
        rt::check!(CPU::has_sse2(cpu), V8_Fatal, c"cpu.has_sse2()");
        // CMOV support is mandatory.
        rt::check!(CPU::has_cmov(cpu), V8_Fatal, c"cpu.has_cmov()");
        if CPU::has_sse42(cpu) {
            Self::SetSupported(SSE4_2);
        }
        if CPU::has_sse41(cpu) {
            Self::SetSupported(SSE4_1);
        }
        if CPU::has_ssse3(cpu) {
            Self::SetSupported(SSSE3);
        }
        if CPU::has_sse3(cpu) {
            Self::SetSupported(SSE3);
        }
        if CPU::has_f16c(cpu) {
            Self::SetSupported(F16C);
        }
        if CPU::has_avx(cpu) && CPU::has_osxsave(cpu) && OSHasAVXSupport() {
            Self::SetSupported(AVX);
            if CPU::has_avx2(cpu) {
                Self::SetSupported(AVX2);
            }
            if CPU::has_avx_vnni(cpu) {
                Self::SetSupported(AVX_VNNI);
            }
            if CPU::has_avx_vnni_int8(cpu) {
                Self::SetSupported(AVX_VNNI_INT8);
            }
            if CPU::has_fma3(cpu) {
                Self::SetSupported(FMA3);
            }
        }
        // SAHF is not generally available in long mode.
        if CPU::has_sahf(cpu) && (*v8_flags.p()).enable_sahf.to_bool() {
            Self::SetSupported(SAHF);
        }
        if CPU::has_bmi1(cpu) && (*v8_flags.p()).enable_bmi1.to_bool() {
            Self::SetSupported(BMI1);
        }
        if CPU::has_bmi2(cpu) && (*v8_flags.p()).enable_bmi2.to_bool() {
            Self::SetSupported(BMI2);
        }
        if CPU::has_lzcnt(cpu) && (*v8_flags.p()).enable_lzcnt.to_bool() {
            Self::SetSupported(LZCNT);
        }
        if CPU::has_popcnt(cpu) && (*v8_flags.p()).enable_popcnt.to_bool() {
            Self::SetSupported(POPCNT);
        }
        if strcmp((*v8_flags.p()).mcpu.to_i8_ptr(), c"auto".as_ptr()) == 0 {
            if CPU::is_atom(cpu) {
                Self::SetSupported(INTEL_ATOM);
            }
        } else if strcmp((*v8_flags.p()).mcpu.to_i8_ptr(), c"atom".as_ptr()) == 0 {
            Self::SetSupported(INTEL_ATOM);
        }
        if CPU::has_intel_jcc_erratum(cpu) && (*v8_flags.p()).intel_jcc_erratum_mitigation.to_bool() {
            Self::SetSupported(INTEL_JCC_ERRATUM_MITIGATION);
        }
        // Ensure that supported cpu features make sense. E.g. it is wrong to support
        // AVX but not SSE4_2, if we have --enable-avx and --no-enable-sse4-2, the
        // code above would set AVX to supported, and SSE4_2 to unsupported, then the
        // checks below will set AVX to unsupported.
        if !(*v8_flags.p()).enable_sse3.to_bool() {
            Self::SetUnsupported(SSE3);
        }
        if !(*v8_flags.p()).enable_ssse3.to_bool() || !Self::IsSupported(SSE3) {
            Self::SetUnsupported(SSSE3);
        }
        if !(*v8_flags.p()).enable_sse4_1.to_bool() || !Self::IsSupported(SSSE3) {
            Self::SetUnsupported(SSE4_1);
        }
        if !(*v8_flags.p()).enable_sse4_2.to_bool() || !Self::IsSupported(SSE4_1) {
            Self::SetUnsupported(SSE4_2);
        }
        if !(*v8_flags.p()).enable_avx.to_bool() || !Self::IsSupported(SSE4_2) {
            Self::SetUnsupported(AVX);
        }
        if !(*v8_flags.p()).enable_avx2.to_bool() || !Self::IsSupported(AVX) {
            Self::SetUnsupported(AVX2);
        }
        if !(*v8_flags.p()).enable_avx_vnni.to_bool() || !Self::IsSupported(AVX) {
            Self::SetUnsupported(AVX_VNNI);
        }
        if !(*v8_flags.p()).enable_avx_vnni_int8.to_bool() || !Self::IsSupported(AVX) {
            Self::SetUnsupported(AVX_VNNI_INT8);
        }
        if !(*v8_flags.p()).enable_fma3.to_bool() || !Self::IsSupported(AVX) {
            Self::SetUnsupported(FMA3);
        }
        if !(*v8_flags.p()).enable_f16c.to_bool() || !Self::IsSupported(AVX) {
            Self::SetUnsupported(F16C);
        }
        // Set a static value on whether Simd is supported.
        // This variable is only used for certain archs to query SupportWasmSimd128()
        // at runtime in builtins using an extern ref. Other callers should use
        // CpuFeatures::SupportWasmSimd128().
        *CpuFeatures_supports_simd_128_.p() = Self::SupportsSimd128();
        if CPU::has_cetss(cpu) {
            Self::SetSupported(CETSS);
        }
        // The static variable is used for codegen of certain CETSS instructions.
        *CpuFeatures_supports_cetss_.p() = Self::IsSupported(CETSS) && OS::IsHardwareEnforcedShadowStacksEnabled();
    }

    pub unsafe fn PrintInformation() {
        Self::Probe(false);
        rt::printf(c"CPU features: SSE3=%d SSSE3=%d SSE4_1=%d SSE4_2=%d SAHF=%d AVX=%d AVX2=%d AVX_VNNI=%d AVX_VNNI_INT8=%d FMA3=%d F16C=%d BMI1=%d BMI2=%d LZCNT=%d POPCNT=%d APX_F=%d AVX10_1=%d ATOM=%d\n".as_ptr(), rt::va!(Self::IsSupported(SSE3) as i32, Self::IsSupported(SSSE3) as i32, Self::IsSupported(SSE4_1) as i32, Self::IsSupported(SSE4_2) as i32, Self::IsSupported(SAHF) as i32, Self::IsSupported(AVX) as i32, Self::IsSupported(AVX2) as i32, Self::IsSupported(AVX_VNNI) as i32, Self::IsSupported(AVX_VNNI_INT8) as i32, Self::IsSupported(FMA3) as i32, Self::IsSupported(F16C) as i32, Self::IsSupported(BMI1) as i32, Self::IsSupported(BMI2) as i32, Self::IsSupported(LZCNT) as i32, Self::IsSupported(POPCNT) as i32, Self::IsSupported(APX_F) as i32, Self::IsSupported(AVX10_1) as i32, Self::IsSupported(INTEL_ATOM) as i32));
    }
}

impl RelocInfo {
    // -----------------------------------------------------------------------------
    // Implementation of RelocInfo

    pub unsafe fn wasm_call_tag(this: *const Self) -> u32 { base_ReadUnalignedValue_usize_28_77a81::<u32>((*this).pc_) }
}

impl Operand {
    // -----------------------------------------------------------------------------
    // Implementation of Operand

    /// Offset from existing memory operand.
    /// Offset is added to existing displacement as 32-bit signed values and
    /// this must not overflow.
    pub unsafe fn ctor(this: *mut Self, operand: Self, offset: i32) {
        (*this).memory_ = Operand_MemoryOperand { is_label_operand: false, rex: 0, buf: [0, 0, 0, 0, 0, 0], len: 1 };
        // Operand encodes REX ModR/M [SIB] [Disp].
        let modrm = (*Self::memory(&raw const operand)).buf[0];
        let has_sib = (modrm & 7) == 4;
        let mode = modrm & 0xC0;
        let disp_offset: i32 = if has_sib { 2 } else { 1 };
        let base_reg = (if has_sib { (*Self::memory(&raw const operand)).buf[1] } else { modrm } & 7) as i32;
        // Mode 0 with rbp/r13 as ModR/M or SIB base register always has a 32-bit
        // displacement.
        let is_baseless = mode == 0 && base_reg == 5; // No base or RIP base.
        let mut disp_value: i32 = 0;
        if mode == 0x80 || is_baseless {
            // Mode 2 or mode 0 with rbp/r13 as base: Word displacement.
            disp_value = base_ReadUnalignedValue_usize_28_77a81::<i32>(
                (&raw const (*Self::memory(&raw const operand)).buf as *const u8).offset(disp_offset as isize) as usize,
            );
        } else if mode == 0x40 {
            // Mode 1: Byte displacement.
            disp_value = *(&raw const (*Self::memory(&raw const operand)).buf as *const u8).offset(disp_offset as isize)
                as i8 as i32;
        }
        // Write new operand with same registers, but with modified displacement.
        disp_value = disp_value.wrapping_add(offset);
        (*this).memory_.rex = (*Self::memory(&raw const operand)).rex;
        if !is_int8(disp_value as isize) || is_baseless {
            // Need 32 bits of displacement, mode 2 or mode 1 with register rbp/r13.
            (*this).memory_.buf[0] = (modrm & 0x3F) | if is_baseless { 0i32 } else { 0x80i32 } as u8;
            (*this).memory_.len = disp_offset.wrapping_add(4) as usize;
            base_WriteUnalignedValue_usize_T_53_e5471::<i32>(
                (&raw mut (*this).memory_.buf as *mut u8).offset(disp_offset as isize) as usize,
                disp_value,
            );
        } else if disp_value != 0 || base_reg == 5 {
            // Need 8 bits of displacement.
            (*this).memory_.buf[0] = (modrm & 0x3F) | 0x40; // Mode 1.
            (*this).memory_.len = disp_offset.wrapping_add(1) as usize;
            *(&raw mut (*this).memory_.buf as *mut u8).offset(disp_offset as isize) = disp_value as u8;
        } else {
            // Need no displacement.
            (*this).memory_.buf[0] = modrm & 0x3F; // Mode 0.
            (*this).memory_.len = disp_offset as usize;
        }
        if has_sib {
            (*this).memory_.buf[1] = (*Self::memory(&raw const operand)).buf[1];
        }
    }

    /// Checks whether either base or index register is the given register.
    /// Does not check the "reg" part of the Operand.
    pub unsafe fn AddressUsesRegister(this: *const Self, reg: Register) -> bool {
        let code = reg.base.code() as i32;
        // Start with only low three bits of base register. Initial decoding
        // doesn't distinguish on the REX.B bit.
        let mut base_code = ((*this).memory_.buf[0] & 7) as i32;
        if base_code == rsp.base.code() as i32 {
            // SIB byte present in buf_[1].
            // Check the index register from the SIB byte + REX.X prefix.
            let index_code = (((*this).memory_.buf[1] as i32 >> 3) & 7) | ((((*this).memory_.rex & 2) as i32) << 2);
            // Index code (including REX.X) of 0x04 (rsp) means no index register.
            if index_code != rsp.base.code() as i32 && index_code == code {
                return true;
            }
            // Add REX.B to get the full base register code.
            base_code = ((*this).memory_.buf[1] & 7) as i32 | ((((*this).memory_.rex & 1) as i32) << 3);
            // A base register of 0x05 (rbp) with mod = 0 means no base register.
            if base_code == rbp.base.code() as i32 && ((*this).memory_.buf[0] & 0xC0) == 0 {
                return false;
            }
            code == base_code
        } else {
            // A base register with low bits of 0x05 (rbp or r13) and mod = 0 means
            // no base register.
            if base_code == rbp.base.code() as i32 && ((*this).memory_.buf[0] & 0xC0) == 0 {
                return false;
            }
            base_code |= (((*this).memory_.rex & 1) as i32) << 3;
            code == base_code
        }
    }
}

impl Assembler {
    pub unsafe fn PatchInHeapNumberRequest(this: *mut Self, pc: usize, heap_number: Handle<HeapNumber>) {
        base_WriteUnalignedValue_usize_T_53_78337::<Handle<HeapNumber>>(pc, heap_number);
    }
}

impl ConstPool {
    /// Adds a shared entry to entries_. Returns true if this is not the first time
    /// we add this entry, false otherwise.
    /// Partial Constant Pool.
    pub unsafe fn AddSharedEntry(this: *mut Self, data: usize, offset: i32) -> bool {
        let existing = multimap_usize_i32::find(&raw mut (*this).entries_, &raw const data);
        if __Cr_op_eq_T_T_414b9::<usize, i32, __tree_node___value_type_usize_i32_void_ptr>(
            existing,
            multimap_usize_i32::__Cr_end_bfaf7(&raw mut (*this).entries_),
        ) {
            multimap_usize_i32::insert_pair_usize_i32_0(
                &raw mut (*this).entries_,
                __Cr_make_pair_T_T_525_9be21::<usize, i32>(data, offset.wrapping_add(Self::kMoveImm64Offset)),
            );
            return false;
        }
        // Make sure this is called with strictly ascending offsets.
        multimap_usize_i32::insert_pair_usize_i32_0(
            &raw mut (*this).entries_,
            __Cr_make_pair_T_T_525_9be21::<usize, i32>(data, offset.wrapping_add(Self::kMoveRipRelativeDispOffset)),
        );
        true
    }

    /// Returns true when partial constant pool is valid for this entry.
    pub unsafe fn TryRecordEntry(this: *mut Self, data: isize, mode: RelocInfo_Mode) -> bool {
        if !(*v8_flags.p()).partial_constant_pool.to_bool() {
            return false;
        }
        if !RelocInfo::IsShareableRelocMode(mode) {
            return false;
        }
        // Currently, partial constant pool only handles the following kinds of
        // RelocInfo.
        if mode != RelocInfo::NO_INFO && mode != RelocInfo::EXTERNAL_REFERENCE && mode != RelocInfo::OFF_HEAP_TARGET {
            return false;
        }
        let raw_data = data as usize;
        let offset = AssemblerBase::pc_offset((*this).assm_ as *const AssemblerBase);
        Self::AddSharedEntry(this, raw_data, offset)
    }

    /// Check if the instruction is a rip-relative move.
    pub unsafe fn IsMoveRipRelative(this: *mut Self, instr: usize) -> bool {
        (base_ReadUnalignedValue_usize_28_77a81::<u32>(instr) & Self::kMoveRipRelativeMask)
            == Self::kMoveRipRelativeInstr
    }

    /// Discard any pending pool entries.
    pub unsafe fn Clear(this: *mut Self) { multimap_usize_i32::__Cr_clear_ae8ed(&raw mut (*this).entries_); }

    pub unsafe fn PatchEntries(this: *mut Self) {
        let mut iter = multimap_usize_i32::__Cr_begin_3da83(&raw mut (*this).entries_);
        if __Cr_op_eq_T_T_414b9::<usize, i32, __tree_node___value_type_usize_i32_void_ptr>(
            iter,
            multimap_usize_i32::__Cr_end_bfaf7(&raw mut (*this).entries_),
        ) {
            return;
        }
        // Read off the first value/offset pair before starting the loop proper.
        let mut first_entry_of_range = pair::<usize, i32>::__Cr_new_T_177_7c4c9(
            *__map_iterator::<__tree_iterator_e025>::__Cr_op_deref_const_c8ca7(&raw const iter),
        );
        while {
            let p_1 = __map_iterator::<__tree_iterator_e025>::op_inc(&raw mut iter)
                as *const __map_iterator<__tree_iterator_e025>;
            let a_2 = multimap_usize_i32::__Cr_end_bfaf7(&raw mut (*this).entries_);
            __Cr_op_ne_T_T_c0603::<usize, i32, __tree_node___value_type_usize_i32_void_ptr>(*p_1, a_2)
        } {
            // Check if we've entered a new set of values.
            if first_entry_of_range.first
                != (*__map_iterator::<__tree_iterator_e025>::__Cr_op_arrow_const_f7497(&raw const iter)).first
            {
                // Make sure that this iterator is both the (exclusive) end of the
                // previous value's equal range, and the start of this value's equal
                // range.
                pair::<usize, i32>::op_assign_const_usize_i32_0(
                    &raw mut first_entry_of_range,
                    __map_iterator::<__tree_iterator_e025>::__Cr_op_deref_const_c8ca7(&raw const iter),
                );
                continue;
            }
            let constant_entry_offset = first_entry_of_range.second;
            let disp32 = constant_entry_offset.wrapping_sub(
                (*__map_iterator::<__tree_iterator_e025>::__Cr_op_arrow_const_f7497(&raw const iter))
                    .second
                    .wrapping_add(Self::kRipRelativeDispSize),
            );
            let disp_addr = Assembler::addr_at(
                (*this).assm_,
                (*__map_iterator::<__tree_iterator_e025>::__Cr_op_arrow_const_f7497(&raw const iter)).second,
            );
            // Check if the instruction is actually a rip-relative move.
            // The displacement of the rip-relative move should be 0 before patching.
            base_WriteUnalignedValue_usize_T_53_e5471::<i32>(disp_addr, disp32);
        }
        Self::Clear(this);
    }
}

impl Assembler {
    /// Patch entries for partial constant pool.
    pub unsafe fn PatchConstPool(this: *mut Self) {
        // There is nothing to do if there are no pending entries.
        if ConstPool::IsEmpty(&raw const (*this).constpool_) {
            return;
        }
        ConstPool::PatchEntries(&raw mut (*this).constpool_);
    }

    /// Check if use partial constant pool for this rmode.
    pub unsafe fn UseConstPoolFor(rmode: RelocInfo_Mode) -> bool {
        if !(*v8_flags.p()).partial_constant_pool.to_bool() {
            return false;
        }
        rmode == RelocInfo::NO_INFO || rmode == RelocInfo::EXTERNAL_REFERENCE || rmode == RelocInfo::OFF_HEAP_TARGET
    }

    // -----------------------------------------------------------------------------
    // Implementation of Assembler.

    /// Create an assembler. Instructions and relocation information are emitted
    /// into a buffer, with the instructions starting from the beginning and the
    /// relocation information starting from the end of the buffer. See CodeDesc
    /// for a detailed comment on the layout (globals.h).
    ///
    /// If the provided buffer is nullptr, the assembler allocates and grows its
    /// own buffer. Otherwise it takes ownership of the provided buffer.
    pub unsafe fn ctor(this: *mut Self, options: *const AssemblerOptions, mut buffer: unique_ptr_AssemblerBuffer) {
        let _buffer = rt::guard(&raw mut buffer);
        AssemblerBase::ctor(this as *mut AssemblerBase, options, unique_ptr_AssemblerBuffer::new(&raw mut buffer));
        (*this).base.vptr = &raw const Assembler_VTABLE.0.0.slots as *const rt::Table;
        (*this).reloc_info_writer = RelocInfoWriter::new();
        (*this).internal_reference_positions_ = __Cr_deque_04573::<i32>::new();
        ConstPool::ctor(&raw mut (*this).constpool_, this);
        (*this).builtin_jump_table_info_writer_ = JumpTableInfoWriter::new();
        RelocInfoWriter::Reposition(
            &raw mut (*this).reloc_info_writer,
            (*this).base.buffer_start_.offset({
                let this_1 = (*this).base.buffer_.op_arrow() as *const AssemblerBuffer;
                ((**(this_1 as *const *const AssemblerBuffer_vtable)).size)(this_1)
            } as isize),
            (*this).base.pc_,
        );
        if CpuFeatures::IsSupported(SSE4_2) {
            AssemblerBase::EnableCpuFeature(this as *mut AssemblerBase, SSE4_1);
        }
        if CpuFeatures::IsSupported(SSE4_1) {
            AssemblerBase::EnableCpuFeature(this as *mut AssemblerBase, SSSE3);
        }
        if CpuFeatures::IsSupported(SSSE3) {
            AssemblerBase::EnableCpuFeature(this as *mut AssemblerBase, SSE3);
        }
    }

    /// Convenience wrapper for allocating with an Isolate.
    pub unsafe fn GetCode(this: *mut Self, isolate: *mut Isolate, desc: *mut CodeDesc) {
        Self::GetCode_LocalIsolate_ptr_CodeDesc_ptr(this, Isolate::main_thread_local_isolate(isolate), desc);
    }

    pub unsafe fn GetCode_LocalIsolate_ptr_CodeDesc_ptr_SafepointTableBui(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        desc: *mut CodeDesc,
        safepoint_table_builder: *mut SafepointTableBuilderBase,
        handler_table_offset: i32,
    ) {
        // As a crutch to avoid having to add manual Align calls wherever we use a
        // raw workflow to create InstructionStream objects (mostly in tests), add
        // another Align call here. It does no harm - the end of the InstructionStream
        // object is aligned to the (larger) kCodeAlignment anyways.
        // TODO(jgruber): Consider moving responsibility for proper alignment to
        // metadata table builders (safepoint, handler, constant pool, code
        // comments).
        Self::DataAlign(this, InstructionStream::kMetadataAlignment);
        Self::PatchConstPool(this);
        let code_comments_size = Self::WriteCodeComments(this);
        let builtin_jump_table_info_size = Self::WriteBuiltinJumpTableInfos(this);
        // At this point overflow() may be true, but the gap ensures
        // that we are still not overlapping instructions and relocation info.
        AssemblerBase::AllocateAndInstallRequestedHeapNumbers(this as *mut AssemblerBase, isolate);
        // Set up code descriptor.
        // TODO(jgruber): Reconsider how these offsets and sizes are maintained up to
        // this point to make CodeDesc initialization less fiddly.

        let instruction_size = AssemblerBase::pc_offset(this as *const AssemblerBase);
        let builtin_jump_table_info_offset = instruction_size.wrapping_sub(builtin_jump_table_info_size);
        let code_comments_offset = builtin_jump_table_info_offset.wrapping_sub(code_comments_size);
        let constant_pool_offset = code_comments_offset.wrapping_sub(Assembler_GetCode_kConstantPoolSize);
        let handler_table_offset2: i32 =
            if handler_table_offset == Self::kNoHandlerTable { constant_pool_offset } else { handler_table_offset };
        let safepoint_table_offset: i32 = if safepoint_table_builder == *Assembler_kNoSafepointTable.p() {
            handler_table_offset2
        } else {
            (*safepoint_table_builder).safepoint_table_offset()
        };
        let reloc_info_offset = rt::ptr_diff(RelocInfoWriter::pos(&raw const (*this).reloc_info_writer), {
            let this_1 = (*this).base.buffer_.op_arrow() as *const AssemblerBuffer;
            ((**(this_1 as *const *const AssemblerBuffer_vtable)).start)(this_1)
        }) as i32;
        CodeDesc::Initialize(
            desc,
            this,
            safepoint_table_offset,
            handler_table_offset2,
            constant_pool_offset,
            code_comments_offset,
            builtin_jump_table_info_offset,
            reloc_info_offset,
        );
    }
}

// Set up code descriptor.
// TODO(jgruber): Reconsider how these offsets and sizes are maintained up to
// this point to make CodeDesc initialization less fiddly.

pub const Assembler_GetCode_kConstantPoolSize: i32 = 0;

impl Assembler {
    pub unsafe fn FinalizeJumpOptimizationInfo(this: *mut Self) {
        // Collection stage
        let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
        if !jump_opt.is_null() && JumpOptimizationInfo::is_collecting(jump_opt) {
            let dict = &raw mut (*jump_opt).may_optimizable_farjmp;
            let num = vector_JumpInfo::size(&raw const (*jump_opt).farjmps) as i32;
            if num != 0 && map_i32_JumpInfo::empty(dict) {
                let mut can_opt = false;
                let mut i: i32 = 0;
                while i < num {
                    let mut jmp_info = *vector_JumpInfo::op_index(&raw mut (*jump_opt).farjmps, i as usize);
                    let disp = Self::long_at(this, jmp_info.pos.wrapping_add(jmp_info.opcode_size)) as i32;
                    if is_int8(disp as isize) {
                        jmp_info.distance = disp;
                        *map_i32_JumpInfo::__Cr_op_index_i32_ref_6eb12(dict, &raw const i) = jmp_info;
                        can_opt = true;
                    }
                    i = i.wrapping_add(1);
                }
                if can_opt {
                    JumpOptimizationInfo::set_optimizable(jump_opt);
                }
            }
        }
    }

    /// Insert the smallest number of nop instructions
    /// possible to align the pc offset to a multiple
    /// of m, where m must be a power of 2.
    pub unsafe fn Align(this: *mut Self, m: i32) {
        let delta = m.wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase) & m.wrapping_sub(1))
            & m.wrapping_sub(1);
        Self::Nop(this, delta);
    }

    /// Intel CPUs with the Skylake microarchitecture suffer from a performance
    /// regression by the JCC erratum. To mitigate the performance impact, we align
    /// jcc instructions so that they will not cross or end at 32-byte boundaries.
    /// {inst_size} is the total size of the instructions which we will avoid to
    /// cross or end at the boundaries. For example, aaaabbbb is a fused jcc
    /// instructions, e.g., cmpq+jmp. In the fused case we have:
    /// ...aaaabbbbbb
    ///    ^         ^
    ///    |         pc_offset + inst_size
    ///    pc_offset
    /// And in the non-fused case:
    /// ...bbbb
    ///    ^   ^
    ///    |   pc_offset + inst_size
    ///    pc_offset
    pub unsafe fn AlignForJCCErratum(this: *mut Self, inst_size: i32) {
        // Code alignment can break jump optimization info, so we early return in this
        // case. This is because jump optimization will do the code generation twice:
        // the first run collects the optimizable far jumps and the second run
        // replaces them by near jumps. For example, if aaa is a far jump and bbb is
        // another instruction at the jump target, aaa will be recorded in
        // |jump_optimization_info|:
        //
        // ...aaa...bbb
        //       ^  ^
        //       |  jump target (start of a 32-byte boundary)
        //       |  pc_offset + 127
        //       pc_offset
        //
        // However, if bbb need to be aligned at the start of a 32-byte boundary,
        // the second run might crash because the distance is no longer an int8:
        //
        //   aaa......bbb
        //      ^     ^
        //      |     jump target (start of a 32-byte boundary)
        //      |     pc_offset + 127
        //      pc_offset - delta
        if !AssemblerBase::jump_optimization_info(this as *mut AssemblerBase).is_null() {
            return;
        }
        let kJCCErratumAlignment: i32 = 32;
        let delta =
            kJCCErratumAlignment.wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase) & (32 - 1));
        if delta <= inst_size {
            Self::Nop(this, delta);
        }
    }

    /// Aligns code to something that's optimal for a jump target for the platform.
    pub unsafe fn CodeTargetAlign(this: *mut Self) {
        Self::Align(this, 16); // Preferred alignment of jump targets on x64.
        let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
        if !jump_opt.is_null() && JumpOptimizationInfo::is_collecting(jump_opt) {
            *map_i32_i32::__Cr_op_index_i32_ref_9c362(
                &raw mut (*jump_opt).align_pos_size,
                &mut AssemblerBase::pc_offset(this as *const AssemblerBase),
            ) = 16;
        }
    }

    pub unsafe fn LoopHeaderAlign(this: *mut Self) {
        Self::Align(this, 64); // Preferred alignment of loop header on x64.
        let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
        if !jump_opt.is_null() && JumpOptimizationInfo::is_collecting(jump_opt) {
            *map_i32_i32::__Cr_op_index_i32_ref_9c362(
                &raw mut (*jump_opt).align_pos_size,
                &mut AssemblerBase::pc_offset(this as *const AssemblerBase),
            ) = 64;
        }
    }

    pub unsafe fn IsNop(addr: usize) -> bool {
        let mut a = addr as *mut u8;
        while *a == 0x66 {
            a = a.add(1);
        }
        if *a == 0x90 {
            return true;
        }
        if *a.add(0) == 0xF && *a.add(1) == 0x1F {
            return true;
        }
        false
    }

    pub unsafe fn IsJmpRel(addr: usize) -> bool {
        let a = addr as *mut u8;
        *a == 0xEB || *a == 0xE9
    }

    /// labels
    /// void print(Label* L);
    pub unsafe fn bind_to(this: *mut Self, L: *mut Label, pos: i32) {
        if (*L).is_linked() {
            let mut current = (*L).pos();
            let mut next = Self::long_at(this, current) as i32;
            while next != current {
                if current >= 4 && Self::long_at(this, current.wrapping_sub(4)) == 0 {
                    // Absolute address.
                    let imm64 = (*this).base.buffer_start_.offset(pos as isize) as usize as isize;
                    base_WriteUnalignedValue_usize_T_53_e5471::<isize>(
                        Self::addr_at(this, current.wrapping_sub(4)),
                        imm64,
                    );
                    __Cr_deque_04573::<i32>::__Cr_push_back_T_c3cdb::<128>(
                        &raw mut (*this).internal_reference_positions_,
                        &mut current.wrapping_sub(4),
                    );
                } else {
                    // Relative address, relative to point after address.
                    let imm32 = pos.wrapping_sub(current.wrapping_add(size_of::<i32>() as i32));
                    Self::long_at_put(this, current, imm32 as u32);
                }
                current = next;
                next = Self::long_at(this, next) as i32;
            }
            // Fix up last fixup on linked list.
            if current >= 4 && Self::long_at(this, current.wrapping_sub(4)) == 0 {
                // Absolute address.
                let imm64 = (*this).base.buffer_start_.offset(pos as isize) as usize as isize;
                base_WriteUnalignedValue_usize_T_53_e5471::<isize>(Self::addr_at(this, current.wrapping_sub(4)), imm64);
                __Cr_deque_04573::<i32>::__Cr_push_back_T_c3cdb::<128>(
                    &raw mut (*this).internal_reference_positions_,
                    &mut current.wrapping_sub(4),
                );
            } else {
                // Relative address, relative to point after address.
                let imm32 = pos.wrapping_sub(current.wrapping_add(size_of::<i32>() as i32));
                Self::long_at_put(this, current, imm32 as u32);
            }
        }
        while (*L).is_near_linked() {
            let fixup_pos = (*L).near_link_pos();
            let offset_to_next = *(Self::addr_at(this, fixup_pos) as *mut i8) as i32;
            let disp = pos.wrapping_sub(fixup_pos.wrapping_add(size_of::<i8>() as i32));
            rt::check!(is_int8(disp as isize), V8_Fatal, c"is_int8(disp)");
            Self::set_byte_at(this, fixup_pos, disp as u8);
            if offset_to_next < 0 {
                Label::link_to(L, fixup_pos.wrapping_add(offset_to_next), Label::kNear);
            } else {
                Label::UnuseNear(L);
            }
        }
        // Optimization stage
        let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
        if !jump_opt.is_null() && JumpOptimizationInfo::is_optimizing(jump_opt) {
            let it = map_Label_ptr_vector_i32::__Cr_find_T_395df(&raw mut (*jump_opt).label_farjmp_maps, &raw const L);
            if __Cr_op_ne_T_T_c0603::<*mut Label, vector_i32, __tree_node_651f>(
                it,
                map_Label_ptr_vector_i32::end::<__tree_node_651f>(&raw mut (*jump_opt).label_farjmp_maps),
            ) {
                let pos_vector =
                    &raw mut (*__map_iterator::<__tree_iterator_db61>::__Cr_op_arrow_const_f7497(&raw const it)).second;
                for fixup_pos in rt::values(vector_i32::begin(pos_vector).__i_, vector_i32::end(pos_vector).__i_) {
                    let disp = pos.wrapping_sub(fixup_pos.wrapping_add(size_of::<i8>() as i32));
                    rt::check!(is_int8(disp as isize), V8_Fatal, c"is_int8(disp)");
                    Self::set_byte_at(this, fixup_pos, disp as u8);
                }
                map_Label_ptr_vector_i32::erase___map_iterator_9930(&raw mut (*jump_opt).label_farjmp_maps, it);
            }
        }
        Label::bind_to(L, pos);
    }

    // Label operations & relative jumps (PPUM Appendix D)
    //
    // Takes a branch opcode (cc) and a label (L) and generates
    // either a backward branch or a forward branch and links it
    // to the label fixup chain. Usage:
    //
    // Label L;    // unbound label
    // j(cc, &L);  // forward branch to unbound label
    // bind(&L);   // bind label to the current pc
    // j(cc, &L);  // backward branch to bound label
    // bind(&L);   // illegal: a label may be bound only once
    //
    // Note: The same Label can be used for forward and backward branches
    // but it may be bound only once.

    /// binds an unbound label L to the current code position
    pub unsafe fn bind(this: *mut Self, L: *mut Label) {
        Self::bind_to(this, L, AssemblerBase::pc_offset(this as *const AssemblerBase));
    }

    /// record the position of jmp/jcc instruction
    pub unsafe fn record_farjmp_position(this: *mut Self, L: *mut Label, pos: i32) {
        let pos_vector = map_Label_ptr_vector_i32::op_index_Label_ptr_ref(
            &raw mut (*AssemblerBase::jump_optimization_info(this as *mut AssemblerBase)).label_farjmp_maps,
            &raw const L,
        );
        vector_i32::__Cr_push_back_T_7444b(pos_vector, pos);
    }

    pub unsafe fn is_optimizable_farjmp(this: *mut Self, idx: i32) -> bool {
        if AssemblerBase::predictable_code_size(this as *const AssemblerBase) {
            return false;
        }
        let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
        rt::check!(JumpOptimizationInfo::is_optimizing(jump_opt), V8_Fatal, c"jump_opt->is_optimizing()");
        let dict = &raw mut (*jump_opt).may_optimizable_farjmp;
        let it = map_i32_JumpInfo::__Cr_find_i32_ref_a7113(dict, &raw const idx);
        if __Cr_op_ne_T_T_c0603::<i32, JumpOptimizationInfo_JumpInfo, __tree_node_f713>(
            it,
            map_i32_JumpInfo::end::<__tree_node_f713>(dict),
        ) {
            let record_jmp_info =
                (*__map_iterator::<__tree_iterator_f3ff>::__Cr_op_arrow_const_d543d(&raw const it)).second;
            let record_pos = record_jmp_info.pos;
            // 4 bytes for jmp rel32 operand.
            let operand_size: i32 = 4;
            let record_dest = record_jmp_info
                .pos
                .wrapping_add(record_jmp_info.opcode_size)
                .wrapping_add(operand_size)
                .wrapping_add(record_jmp_info.distance);
            let max_align_in_jmp_range = JumpOptimizationInfo::MaxAlignInRange(jump_opt, record_pos, record_dest);
            if max_align_in_jmp_range == 0 {
                return true;
            }
            // ja rel32 -> ja rel8, the opcode size 2bytes -> 1byte
            // 0F 87 -> 77
            let saved_opcode_size = record_jmp_info.opcode_size.wrapping_sub(1);
            // jmp rel32 -> rel8, the operand size 4bytes -> 1byte
            let saved_operand_size: i32 = 4 - 1;
            // The shorter encoding may further decrease the base address of the
            // relative jump, while the jump target could stay in place because of
            // alignment.
            let cur_jmp_length_max_increase: i32 = rt::rem(
                record_pos
                    .wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase))
                    .wrapping_add(saved_opcode_size)
                    .wrapping_add(saved_operand_size),
                max_align_in_jmp_range,
            );
            if is_int8(record_jmp_info.distance.wrapping_add(cur_jmp_length_max_increase) as isize) {
                return true;
            }
        }
        false
    }

    /// InstructionStream emission.
    #[inline(never)]
    pub unsafe fn GrowBuffer(this: *mut Self) {
        // Compute new buffer size.
        let this_1 = (*this).base.buffer_.op_arrow() as *const AssemblerBuffer;
        let old_size: i32 = ((**(this_1 as *const *const AssemblerBuffer_vtable)).size)(this_1);
        let new_size = AssemblerBase::ComputeNewBufferSize(
            this as *mut AssemblerBase,
            assembler_base_buffer_growth_strategy::kDouble,
        );
        // Set up new buffer.
        let this_2 = (*this).base.buffer_.op_arrow();
        let mut new_buffer: unique_ptr_AssemblerBuffer =
            ((**(this_2 as *const *const AssemblerBuffer_vtable)).Grow)(this_2, new_size);
        let _new_buffer = rt::guard(&raw mut new_buffer);
        let this_3 = new_buffer.op_arrow() as *const AssemblerBuffer;
        let new_start: *mut u8 = ((**(this_3 as *const *const AssemblerBuffer_vtable)).start)(this_3);
        // Copy the data.
        let pc_delta: isize = rt::ptr_diff(new_start, (*this).base.buffer_start_);
        let rc_delta: isize =
            rt::ptr_diff(new_start.offset(new_size as isize), (*this).base.buffer_start_.offset(old_size as isize));
        let reloc_size = rt::ptr_diff(
            (*this).base.buffer_start_.offset(old_size as isize),
            RelocInfoWriter::pos(&raw const (*this).reloc_info_writer),
        ) as usize;
        MemMove(
            new_start as *mut rt::c_void,
            (*this).base.buffer_start_ as *const rt::c_void,
            AssemblerBase::pc_offset(this as *const AssemblerBase) as usize,
        );
        MemMove(
            RelocInfoWriter::pos(&raw const (*this).reloc_info_writer).offset(rc_delta) as *mut rt::c_void,
            RelocInfoWriter::pos(&raw const (*this).reloc_info_writer) as *const rt::c_void,
            reloc_size,
        );
        // Switch buffers.
        unique_ptr_AssemblerBuffer::op_assign_unique_ptr_AssemblerBuffer_ref(
            &raw mut (*this).base.buffer_,
            &raw mut new_buffer,
        );
        (*this).base.buffer_start_ = new_start;
        (*this).base.pc_ = (*this).base.pc_.offset(pc_delta);
        RelocInfoWriter::Reposition(
            &raw mut (*this).reloc_info_writer,
            RelocInfoWriter::pos(&raw const (*this).reloc_info_writer).offset(rc_delta),
            RelocInfoWriter::last_pc(&raw const (*this).reloc_info_writer).offset(pc_delta),
        );
        // Relocate internal references.
        let mut begin_1 =
            __Cr_deque_04573::<i32>::__Cr_begin_a401d::<128>(&raw mut (*this).internal_reference_positions_);
        let end_1 = __Cr_deque_04573::<i32>::__Cr_end_062c3::<128>(&raw mut (*this).internal_reference_positions_);
        while !__Cr_op_eq_T_T_4611b::<i32>(begin_1, end_1) {
            let pos = *begin_1.op_deref();
            let p = (*this).base.buffer_start_.offset(pos as isize) as usize;
            base_WriteUnalignedValue_usize_T_53_e5471::<isize>(
                p,
                base_ReadUnalignedValue_usize_28_77a81::<isize>(p).wrapping_add(pc_delta),
            );
            __deque_iterator_i32_i32_ptr_4e4a::__Cr_op_inc_f0405::<128>(&raw mut begin_1);
        }
    }

    /// Emit the ModR/M byte, and optionally the SIB byte and
    /// 1- or 4-byte offset for a memory operand.
    /// Also used to encode a three-bit opcode extension into the ModR/M byte.
    pub unsafe fn emit_operand(this: *mut Self, code: i32, adr: Operand) {
        // Redirect to {emit_label_operand} if {adr} contains a label.
        if adr.is_label_operand() {
            Self::emit_label_operand(
                this,
                code,
                (*Operand::label(&raw const adr)).label,
                (*Operand::label(&raw const adr)).addend as i32,
            );
            return;
        }
        let length = (*Operand::memory(&raw const adr)).len;
        // Compute the opcode extension to be encoded in the ModR/M byte.
        let opcode_extension = (code << 3) as u8;
        // Use an optimized routine for copying the 1-6 bytes into the assembler
        // buffer. We execute up to two read and write instructions, while also
        // minimizing the number of branches.
        let src = &raw const (*Operand::memory(&raw const adr)).buf as *const u8 as usize;
        let dst = (*this).base.pc_ as usize;
        if length > 4 {
            // Length is 5 or 6.
            // Copy range [0, 3] and [len-2, len-1] (might overlap).
            let mut lower_four_bytes = base_ReadUnalignedValue_usize_28_77a81::<u32>(src);
            lower_four_bytes |= opcode_extension as u32;
            let upper_two_bytes =
                base_ReadUnalignedValue_usize_28_77a81::<u16>(src.wrapping_add(length).wrapping_sub(2));
            base_WriteUnalignedValue_usize_T_53_e5471::<u16>(dst.wrapping_add(length).wrapping_sub(2), upper_two_bytes);
            base_WriteUnalignedValue_usize_T_53_e5471::<u32>(dst, lower_four_bytes);
        } else {
            // Length is in [1, 3].
            let mut first_byte = base_ReadUnalignedValue_usize_28_77a81::<u8>(src);
            first_byte |= opcode_extension;
            if length != 1 {
                // Copy bytes [len-2, len-1].
                let upper_two_bytes =
                    base_ReadUnalignedValue_usize_28_77a81::<u16>(src.wrapping_add(length).wrapping_sub(2));
                base_WriteUnalignedValue_usize_T_53_e5471::<u16>(
                    dst.wrapping_add(length).wrapping_sub(2),
                    upper_two_bytes,
                );
            }
            base_WriteUnalignedValue_usize_T_53_e5471::<u8>(dst, first_byte);
        }
        (*this).base.pc_ = (*this).base.pc_.add(length);
    }

    /// Emit a RIP-relative operand.
    /// Also used to encode a three-bit opcode extension into the ModR/M byte.
    #[inline(never)]
    pub unsafe fn emit_label_operand(this: *mut Self, code: i32, label: *mut Label, addend: i32) {
        let v_1 = (*this).base.pc_;
        (*this).base.pc_ = v_1.add(1);
        *v_1 = (5 | (code << 3)) as u8;
        if (*label).is_bound() {
            let offset = (*label)
                .pos()
                .wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase))
                .wrapping_sub(size_of::<i32>() as i32)
                .wrapping_add(addend);
            Self::emitl(this, offset as u32);
        } else if (*label).is_linked() {
            Self::emitl(this, (*label).pos() as u32);
            Label::link_to(
                label,
                AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(size_of::<i32>() as i32),
                Label::kFar,
            );
        } else {
            let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
            Self::emitl(this, current as u32);
            Label::link_to(label, current, Label::kFar);
        }
    }

    // Assembler Instruction implementations.

    pub unsafe fn arithmetic_op(this: *mut Self, opcode: u8, reg: Register, op: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Operand(this, reg, op, size, Self::kRex2Map0);
        Self::emit(this, opcode);
        Self::emit_operand_Register(this, reg, op);
    }

    /// Operate on operands/registers with pointer size, 32-bit or 64-bit size.
    pub unsafe fn arithmetic_op_Register(this: *mut Self, opcode: u8, reg: Register, rm_reg: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Register(this, reg, rm_reg, size, Self::kRex2Map0);
        Self::emit(this, opcode);
        Self::emit_modrm_Register(this, reg, rm_reg);
    }

    pub unsafe fn arithmetic_op_16_Register(this: *mut Self, opcode: u8, reg: Register, rm_reg: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_Register_Register(this, reg, rm_reg, Self::kRex2Map0);
        Self::emit(this, opcode);
        Self::emit_modrm_Register(this, reg, rm_reg);
    }

    pub unsafe fn arithmetic_op_16(this: *mut Self, opcode: u8, reg: Register, rm_reg: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, reg, rm_reg, Self::kRex2Map0);
        Self::emit(this, opcode);
        Self::emit_operand_Register(this, reg, rm_reg);
    }

    pub unsafe fn arithmetic_op_8(this: *mut Self, opcode: u8, reg: Register, op: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_Operand(this, reg, op, Self::kRex2Map0);
        Self::emit(this, opcode);
        Self::emit_operand_Register(this, reg, op);
    }

    /// Emit machine code for one of the operations ADD, ADC, SUB, SBC,
    /// AND, OR, XOR, or CMP.  The encodings of these operations are all
    /// similar, differing just in the opcode or in the reg field of the
    /// ModR/M byte.
    pub unsafe fn arithmetic_op_8_Register(this: *mut Self, opcode: u8, reg: Register, rm_reg: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_Register(this, reg, rm_reg, Self::kRex2Map0);
        Self::emit(this, opcode);
        Self::emit_modrm_Register(this, reg, rm_reg);
    }

    /// Operate on operands/registers with pointer size, 32-bit or 64-bit size.
    pub unsafe fn immediate_arithmetic_op_Register(
        this: *mut Self,
        subcode: u8,
        dst: Register,
        src: Immediate,
        size: i32,
    ) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register(this, dst, size, Self::kRex2Map0);
        if is_int8(src.value_ as isize) && RelocInfo::IsNoInfo(src.rmode_) {
            Self::emit(this, 0x83);
            Self::emit_modrm(this, subcode as i32, dst);
            Self::emit(this, src.value_ as u8);
        } else if dst.base.op_eq(rax.base) {
            Self::emit(this, 5 | (subcode << 3));
            Self::emit_Immediate(this, src);
        } else {
            Self::emit(this, 0x81);
            Self::emit_modrm(this, subcode as i32, dst);
            Self::emit_Immediate(this, src);
        }
    }

    pub unsafe fn immediate_arithmetic_op(this: *mut Self, subcode: u8, dst: Operand, src: Immediate, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Operand(this, dst, size, Self::kRex2Map0);
        if is_int8(src.value_ as isize) && RelocInfo::IsNoInfo(src.rmode_) {
            Self::emit(this, 0x83);
            Self::emit_operand(this, subcode as i32, dst);
            Self::emit(this, src.value_ as u8);
        } else {
            Self::emit(this, 0x81);
            Self::emit_operand(this, subcode as i32, dst);
            Self::emit_Immediate(this, src);
        }
    }

    /// Operate on a word in memory or register.
    pub unsafe fn immediate_arithmetic_op_16_Register(this: *mut Self, subcode: u8, dst: Register, src: Immediate) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66); // Operand size override prefix.
        Self::emit_optional_rex2_or_rex_32_Register(this, dst, Self::kRex2Map0);
        if is_int8(src.value_ as isize) {
            Self::emit(this, 0x83);
            Self::emit_modrm(this, subcode as i32, dst);
            Self::emit(this, src.value_ as u8);
        } else if dst.base.op_eq(rax.base) {
            Self::emit(this, 5 | (subcode << 3));
            Self::emitw(this, src.value_ as u16);
        } else {
            Self::emit(this, 0x81);
            Self::emit_modrm(this, subcode as i32, dst);
            Self::emitw(this, src.value_ as u16);
        }
    }

    pub unsafe fn immediate_arithmetic_op_16(this: *mut Self, subcode: u8, dst: Operand, src: Immediate) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66); // Operand size override prefix.
        Self::emit_optional_rex2_or_rex_32_Operand(this, dst, Self::kRex2Map0);
        if is_int8(src.value_ as isize) {
            Self::emit(this, 0x83);
            Self::emit_operand(this, subcode as i32, dst);
            Self::emit(this, src.value_ as u8);
        } else {
            Self::emit(this, 0x81);
            Self::emit_operand(this, subcode as i32, dst);
            Self::emitw(this, src.value_ as u16);
        }
    }

    pub unsafe fn immediate_arithmetic_op_8(this: *mut Self, subcode: u8, dst: Operand, src: Immediate) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, dst, Self::kRex2Map0);
        Self::emit(this, 0x80);
        Self::emit_operand(this, subcode as i32, dst);
        Self::emit(this, src.value_ as u8);
    }

    /// Operate on a byte in memory or register.
    pub unsafe fn immediate_arithmetic_op_8_Register(this: *mut Self, subcode: u8, dst: Register, src: Immediate) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8(this, dst, Self::kRex2Map0);
        if dst.base.op_eq(rax.base) {
            Self::emit(this, 4 | (subcode << 3));
            Self::emit(this, src.value_ as u8);
        } else {
            Self::emit(this, 0x80);
            Self::emit_modrm(this, subcode as i32, dst);
            Self::emit(this, src.value_ as u8);
        }
    }

    pub unsafe fn shift_Register_Immediate_i32_i32(
        this: *mut Self,
        dst: Register,
        shift_amount: Immediate,
        subcode: i32,
        size: i32,
    ) {
        EnsureSpace::new(this);
        if shift_amount.value_ == 1 {
            Self::emit_rex2_or_rex_Register(this, dst, size, Self::kRex2Map0);
            Self::emit(this, 0xD1);
            Self::emit_modrm(this, subcode, dst);
        } else {
            Self::emit_rex2_or_rex_Register(this, dst, size, Self::kRex2Map0);
            Self::emit(this, 0xC1);
            Self::emit_modrm(this, subcode, dst);
            Self::emit(this, shift_amount.value_ as u8);
        }
    }

    /// Emit machine code for a shift operation.
    pub unsafe fn shift_Immediate(this: *mut Self, dst: Operand, shift_amount: Immediate, subcode: i32, size: i32) {
        EnsureSpace::new(this);
        if shift_amount.value_ == 1 {
            Self::emit_rex2_or_rex_Operand(this, dst, size, Self::kRex2Map0);
            Self::emit(this, 0xD1);
            Self::emit_operand(this, subcode, dst);
        } else {
            Self::emit_rex2_or_rex_Operand(this, dst, size, Self::kRex2Map0);
            Self::emit(this, 0xC1);
            Self::emit_operand(this, subcode, dst);
            Self::emit(this, shift_amount.value_ as u8);
        }
    }

    /// Shift dst by cl % 64 bits.
    pub unsafe fn shift_Register_i32_i32(this: *mut Self, dst: Register, subcode: i32, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register(this, dst, size, Self::kRex2Map0);
        Self::emit(this, 0xD3);
        Self::emit_modrm(this, subcode, dst);
    }

    pub unsafe fn shift(this: *mut Self, dst: Operand, subcode: i32, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Operand(this, dst, size, Self::kRex2Map0);
        Self::emit(this, 0xD3);
        Self::emit_operand(this, subcode, dst);
    }

    /// Bit operations.
    pub unsafe fn bswapl(this: *mut Self, dst: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register(this, dst, Self::kRex2Map1);
        Self::emit(this, 0xC8i32.wrapping_add(dst.low_bits()) as u8);
    }

    pub unsafe fn bswapq(this: *mut Self, dst: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register(this, dst, Self::kRex2Map1);
        Self::emit(this, 0xC8i32.wrapping_add(dst.low_bits()) as u8);
    }

    /// Uses the low 6 bits in src to select a bit in dst, setting the carry flag
    /// according to its value.  Does not write to dst.
    pub unsafe fn btq(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Operand(this, src, dst, Self::kRex2Map1);
        Self::emit(this, 0xA3);
        Self::emit_operand_Register(this, src, dst);
    }

    /// Uses the low 6 bits in src to select a bit in dst, setting the carry flag
    /// according to its value.  Does not write to dst.
    pub unsafe fn btq_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Register(this, src, dst, Self::kRex2Map1);
        Self::emit(this, 0xA3);
        Self::emit_modrm_Register(this, src, dst);
    }

    /// Uses the low 5 bits in src to select a bit in dst, setting the carry flag
    /// according to its value.  Does not write to dst.
    pub unsafe fn btl(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register_Register(this, src, dst, Self::kRex2Map1);
        Self::emit(this, 0xA3);
        Self::emit_modrm_Register(this, src, dst);
    }

    pub unsafe fn btsq(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Operand(this, src, dst, Self::kRex2Map1);
        Self::emit(this, 0xAB);
        Self::emit_operand_Register(this, src, dst);
    }

    pub unsafe fn btsq_Register(this: *mut Self, dst: Register, imm8: Immediate) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register(this, dst, Self::kRex2Map1);
        Self::emit(this, 0xBA);
        Self::emit_modrm(this, 5, dst);
        Self::emit(this, imm8.value_ as u8);
    }

    pub unsafe fn btrq(this: *mut Self, dst: Register, imm8: Immediate) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register(this, dst, Self::kRex2Map1);
        Self::emit(this, 0xBA);
        Self::emit_modrm(this, 6, dst);
        Self::emit(this, imm8.value_ as u8);
    }

    pub unsafe fn bsrl_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn bsrl(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn bsrq_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn bsrq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn bsfl_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn bsfl(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn bsfq_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn bsfq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn pblendw(this: *mut Self, dst: XMMRegister, src: Operand, mask: u8) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x0E);
        Self::emit(this, mask);
    }

    pub unsafe fn pblendw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, mask: u8) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x3A, 0x0E);
        Self::emit(this, mask);
    }

    pub unsafe fn palignr(this: *mut Self, dst: XMMRegister, src: Operand, mask: u8) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x0F);
        Self::emit(this, mask);
    }

    pub unsafe fn palignr_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, mask: u8) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x3A, 0x0F);
        Self::emit(this, mask);
    }

    /// Calls
    /// Call near relative 32-bit displacement, relative to next instruction.
    pub unsafe fn call_Label_ptr(this: *mut Self, L: *mut Label) {
        EnsureSpace::new(this);
        // 1110 1000 #32-bit disp.
        Self::emit(this, 0xE8);
        if (*L).is_bound() {
            let offset = (*L)
                .pos()
                .wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase))
                .wrapping_sub(size_of::<i32>() as i32);
            Self::emitl(this, offset as u32);
        } else if (*L).is_linked() {
            Self::emitl(this, (*L).pos() as u32);
            Label::link_to(
                L,
                AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(size_of::<i32>() as i32),
                Label::kFar,
            );
        } else {
            let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
            Self::emitl(this, current as u32);
            Label::link_to(L, current, Label::kFar);
        }
    }

    pub unsafe fn call_Handle_Code(this: *mut Self, target: Handle<Code>, rmode: RelocInfo_Mode) {
        EnsureSpace::new(this);
        // 1110 1000 #32-bit disp.
        Self::emit(this, 0xE8);
        Self::RecordRelocInfo(this, rmode, 0);
        let code_target_index = AssemblerBase::AddCodeTarget(this as *mut AssemblerBase, target);
        Self::emitl(this, code_target_index as u32);
    }

    pub unsafe fn near_call(this: *mut Self, disp: isize, rmode: RelocInfo_Mode) {
        EnsureSpace::new(this);
        // 1110 1000 #32-bit disp.
        Self::emit(this, 0xE8);
        Self::RecordRelocInfo(this, rmode, 0);
        Self::emitl(this, disp as u32);
    }

    pub unsafe fn near_jmp(this: *mut Self, disp: isize, rmode: RelocInfo_Mode) {
        EnsureSpace::new(this);
        // 1110 1001 #32-bit disp.
        Self::emit(this, 0xE9);
        if !RelocInfo::IsNoInfo(rmode) {
            Self::RecordRelocInfo(this, rmode, 0);
        }
        Self::emitl(this, disp as u32);
    }

    pub unsafe fn near_j(this: *mut Self, cc: Condition, disp: isize, rmode: RelocInfo_Mode) {
        EnsureSpace::new(this);
        // 0000 1111 1000 tttn #32-bit disp.
        Self::emit(this, 0x0F);
        Self::emit(this, (0x80 | cc) as u8);
        if !RelocInfo::IsNoInfo(rmode) {
            Self::RecordRelocInfo(this, rmode, 0);
        }
        Self::emitl(this, disp as u32);
    }

    /// Call near absolute indirect, address in register
    pub unsafe fn call_Register(this: *mut Self, adr: Register) {
        EnsureSpace::new(this);
        // Opcode: FF /2 r64.
        Self::emit_optional_rex2_or_rex_32_Register(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_modrm(this, 2, adr);
    }

    /// Call near indirect
    pub unsafe fn call(this: *mut Self, op: Operand) {
        EnsureSpace::new(this);
        // Opcode: FF /2 m64.
        Self::emit_optional_rex2_or_rex_32_Operand(this, op, Self::kRex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_operand(this, 2, op);
    }

    /// Miscellaneous
    pub unsafe fn clc(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF8);
    }

    pub unsafe fn cld(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xFC);
    }

    /// Sign-extends eax into edx:eax.
    pub unsafe fn cdq(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x99);
    }

    /// Conditional moves.
    pub unsafe fn cmovq_Register(this: *mut Self, cc: Condition, dst: Register, src: Register) {
        EnsureSpace::new(this);
        // Opcode: REX.W 0f 40 + cc /r.
        Self::emit_rex2_or_rex_64_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0x40i32.wrapping_add(cc) as u8);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn cmovq(this: *mut Self, cc: Condition, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        // Opcode: REX.W 0f 40 + cc /r.
        Self::emit_rex2_or_rex_64_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0x40i32.wrapping_add(cc) as u8);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn cmovl_Register(this: *mut Self, cc: Condition, dst: Register, src: Register) {
        EnsureSpace::new(this);
        // Opcode: 0f 40 + cc /r.
        Self::emit_optional_rex2_or_rex_32_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0x40i32.wrapping_add(cc) as u8);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn cmovl(this: *mut Self, cc: Condition, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        // Opcode: 0f 40 + cc /r.
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0x40i32.wrapping_add(cc) as u8);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn cmpb_al(this: *mut Self, imm8: Immediate) {
        EnsureSpace::new(this);
        Self::emit(this, 0x3C);
        Self::emit(this, imm8.value_ as u8);
    }

    /// Lock prefix.
    pub unsafe fn lock(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF0);
    }

    pub unsafe fn xaddb(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_Operand(this, src, dst, Self::kRex2Map1);
        Self::emit(this, 0xC0);
        Self::emit_operand_Register(this, src, dst);
    }

    pub unsafe fn xaddw(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, src, dst, Self::kRex2Map1);
        Self::emit(this, 0xC1);
        Self::emit_operand_Register(this, src, dst);
    }

    pub unsafe fn xaddl(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, src, dst, Self::kRex2Map1);
        Self::emit(this, 0xC1);
        Self::emit_operand_Register(this, src, dst);
    }

    pub unsafe fn xaddq(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Operand(this, src, dst, kInt64Size, Self::kRex2Map1);
        Self::emit(this, 0xC1);
        Self::emit_operand_Register(this, src, dst);
    }

    pub unsafe fn cmpxchgb(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_Operand(this, src, dst, Self::kRex2Map1);
        Self::emit(this, 0xB0);
        Self::emit_operand_Register(this, src, dst);
    }

    pub unsafe fn cmpxchgw(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, src, dst, Self::kRex2Map1);
        Self::emit(this, 0xB1);
        Self::emit_operand_Register(this, src, dst);
    }

    /// Compare {al,ax,eax,rax} with src.  If equal, set ZF and write dst into
    /// src. Otherwise clear ZF and write src into {al,ax,eax,rax}.  This
    /// operation is only atomic if prefixed by the lock instruction.
    pub unsafe fn emit_cmpxchg(this: *mut Self, dst: Operand, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Operand(this, src, dst, size, Self::kRex2Map1);
        Self::emit(this, 0xB1);
        Self::emit_operand_Register(this, src, dst);
    }

    pub unsafe fn mfence(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xAE);
        Self::emit(this, 0xF0);
    }

    pub unsafe fn lfence(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xAE);
        Self::emit(this, 0xE8);
    }

    pub unsafe fn stmxcsr(this: *mut Self, dst: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32(this, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xAE);
        Self::emit_operand(this, 3, dst);
    }

    /// Pkey support.
    /// Registers rcx and rdx must be zero, rax is the input/output value.
    pub unsafe fn rdpkru(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x0F);
        Self::emit(this, 1);
        Self::emit(this, 0xEE);
    }

    pub unsafe fn wrpkru(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x0F);
        Self::emit(this, 1);
        Self::emit(this, 0xEF);
    }

    pub unsafe fn cpuid(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xA2);
    }

    /// Sign-extends rax into rdx:rax.
    pub unsafe fn cqo(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64(this, Self::kRex2Map0);
        Self::emit(this, 0x99);
    }

    pub unsafe fn emit_dec_Register(this: *mut Self, dst: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register(this, dst, size, Self::kRex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_modrm(this, 1, dst);
    }

    pub unsafe fn emit_dec(this: *mut Self, dst: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Operand(this, dst, size, Self::kRex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_operand(this, 1, dst);
    }

    pub unsafe fn decb_Register(this: *mut Self, dst: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8(this, dst, Self::kRex2Map0);
        Self::emit(this, 0xFE);
        Self::emit_modrm(this, 1, dst);
    }

    pub unsafe fn decb(this: *mut Self, dst: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, dst, Self::kRex2Map0);
        Self::emit(this, 0xFE);
        Self::emit_operand(this, 1, dst);
    }

    pub unsafe fn hlt(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF4);
    }

    pub unsafe fn endbr64(this: *mut Self) {}

    /// Divide rdx:rax by src.  Quotient in rax, remainder in rdx when size is 64.
    /// Divide edx:eax by lower 32 bits of src.  Quotient in eax, remainder in edx
    /// when size is 32.
    pub unsafe fn emit_idiv(this: *mut Self, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register(this, src, size, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm(this, 7, src);
    }

    pub unsafe fn emit_div(this: *mut Self, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register(this, src, size, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm(this, 6, src);
    }

    /// Signed multiply instructions.
    /// rdx:rax = rax * src when size is 64 or edx:eax = eax * src when size is 32.
    pub unsafe fn emit_imul_Register_i32(this: *mut Self, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register(this, src, size, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm(this, 5, src);
    }

    pub unsafe fn emit_imul(this: *mut Self, src: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Operand(this, src, size, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand(this, 5, src);
    }

    pub unsafe fn emit_imul_Register_Register_i32(this: *mut Self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Register(this, dst, src, size, Self::kRex2Map1);
        Self::emit(this, 0xAF);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn emit_imul_Register_Operand_i32(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Operand(this, dst, src, size, Self::kRex2Map1);
        Self::emit(this, 0xAF);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn emit_imul_Register_Register_Immediate_i32(
        this: *mut Self,
        dst: Register,
        src: Register,
        imm: Immediate,
        size: i32,
    ) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Register(this, dst, src, size, Self::kRex2Map0);
        if is_int8(imm.value_ as isize) {
            Self::emit(this, 0x6B);
            Self::emit_modrm_Register(this, dst, src);
            Self::emit(this, imm.value_ as u8);
        } else {
            Self::emit(this, 0x69);
            Self::emit_modrm_Register(this, dst, src);
            Self::emitl(this, imm.value_ as u32);
        }
    }

    pub unsafe fn emit_imul_Register_Operand_Immediate_i32(
        this: *mut Self,
        dst: Register,
        src: Operand,
        imm: Immediate,
        size: i32,
    ) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Operand(this, dst, src, size, Self::kRex2Map0);
        if is_int8(imm.value_ as isize) {
            Self::emit(this, 0x6B);
            Self::emit_operand_Register(this, dst, src);
            Self::emit(this, imm.value_ as u8);
        } else {
            Self::emit(this, 0x69);
            Self::emit_operand_Register(this, dst, src);
            Self::emitl(this, imm.value_ as u32);
        }
    }

    pub unsafe fn emit_inc_Register(this: *mut Self, dst: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register(this, dst, size, Self::kRex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_modrm(this, 0, dst);
    }

    pub unsafe fn emit_inc(this: *mut Self, dst: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Operand(this, dst, size, Self::kRex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_operand(this, 0, dst);
    }

    pub unsafe fn int3(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xCC);
    }

    /// Conditional jumps
    pub unsafe fn j_Label_ptr(this: *mut Self, cc: Condition, L: *mut Label, distance: Label_Distance) {
        EnsureSpace::new(this);
        if (*L).is_bound() {
            let short_size: i32 = 2;
            let long_size: i32 = 6;
            let offs = (*L).pos().wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase));
            // Determine whether we can use 1-byte offsets for backwards branches,
            // which have a max range of 128 bytes.

            // We also need to check predictable_code_size() flag here, because on x64,
            // when the full code generator recompiles code for debugging, some places
            // need to be padded out to a certain size. The debugger is keeping track of
            // how often it did this so that it can adjust return addresses on the
            // stack, but if the size of jump instructions can also change, that's not
            // enough and the calculated offsets would be incorrect.
            if is_int8(offs.wrapping_sub(short_size) as isize)
                && !AssemblerBase::predictable_code_size(this as *const AssemblerBase)
            {
                // 0111 tttn #8-bit disp.
                Self::emit(this, (0x70 | cc) as u8);
                Self::emit(this, (offs.wrapping_sub(short_size) & 0xFF) as u8);
            } else {
                // 0000 1111 1000 tttn #32-bit disp.
                Self::emit(this, 0x0F);
                Self::emit(this, (0x80 | cc) as u8);
                Self::emitl(this, offs.wrapping_sub(long_size) as u32);
            }
        } else if distance == Label::kNear {
            // 0111 tttn #8-bit disp
            Self::emit(this, (0x70 | cc) as u8);
            let mut disp: u8 = 0;
            if (*L).is_near_linked() {
                let offset = (*L).near_link_pos().wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase));
                disp = (offset & 0xFF) as u8;
            }
            Label::link_to(L, AssemblerBase::pc_offset(this as *const AssemblerBase), Label::kNear);
            Self::emit(this, disp);
        } else {
            let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
            if !jump_opt.is_null() {
                if JumpOptimizationInfo::is_optimizing(jump_opt)
                    && Self::is_optimizable_farjmp(this, {
                        let v_1 = (*jump_opt).farjmp_num;
                        (*jump_opt).farjmp_num = v_1.wrapping_add(1);
                        v_1
                    })
                {
                    // 0111 tttn #8-bit disp
                    Self::emit(this, (0x70 | cc) as u8);
                    Self::record_farjmp_position(this, L, AssemblerBase::pc_offset(this as *const AssemblerBase));
                    Self::emit(this, 0);
                    return;
                }
                if JumpOptimizationInfo::is_collecting(jump_opt) {
                    vector_JumpInfo::__Cr_push_back_T_780bf(
                        &raw mut (*jump_opt).farjmps,
                        JumpOptimizationInfo_JumpInfo {
                            pos: AssemblerBase::pc_offset(this as *const AssemblerBase),
                            opcode_size: 2,
                            distance: 0,
                        },
                    );
                }
            }
            if (*L).is_linked() {
                // 0000 1111 1000 tttn #32-bit disp.
                Self::emit(this, 0x0F);
                Self::emit(this, (0x80 | cc) as u8);
                Self::emitl(this, (*L).pos() as u32);
                Label::link_to(
                    L,
                    AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(size_of::<i32>() as i32),
                    Label::kFar,
                );
            } else {
                // If this fires a near label is reused for a far jump, missing an
                // optimization opportunity.
                Self::emit(this, 0x0F);
                Self::emit(this, (0x80 | cc) as u8);
                let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
                Self::emitl(this, current as u32);
                Label::link_to(L, current, Label::kFar);
            }
        }
    }

    pub unsafe fn j(this: *mut Self, cc: Condition, entry: usize, rmode: RelocInfo_Mode) {
        EnsureSpace::new(this);
        Self::emit(this, 0x0F);
        Self::emit(this, (0x80 | cc) as u8);
        Self::RecordRelocInfo(this, rmode, 0);
        Self::emitl(this, entry as u32);
    }

    pub unsafe fn j_Handle_Code(this: *mut Self, cc: Condition, target: Handle<Code>, rmode: RelocInfo_Mode) {
        EnsureSpace::new(this);
        // 0000 1111 1000 tttn #32-bit disp.
        Self::emit(this, 0x0F);
        Self::emit(this, (0x80 | cc) as u8);
        Self::RecordRelocInfo(this, rmode, 0);
        let code_target_index = AssemblerBase::AddCodeTarget(this as *mut AssemblerBase, target);
        Self::emitl(this, code_target_index as u32);
    }

    /// Unconditional jump relative to the current address. Low-level routine,
    /// use with caution!
    pub unsafe fn jmp_rel(this: *mut Self, offset: i32) {
        EnsureSpace::new(this);
        // The offset is encoded relative to the next instruction.
        let kShortJmpDisplacement = (1 + size_of::<i8>()) as i32;
        let kNearJmpDisplacement = (1 + size_of::<i32>()) as i32;
        if is_int8(offset.wrapping_sub(kShortJmpDisplacement) as isize)
            && !AssemblerBase::predictable_code_size(this as *const AssemblerBase)
        {
            // 0xEB #8-bit disp.
            Self::emit(this, 0xEB);
            Self::emit(this, offset.wrapping_sub(kShortJmpDisplacement) as u8);
        } else {
            // 0xE9 #32-bit disp.
            Self::emit(this, 0xE9);
            Self::emitl(this, offset.wrapping_sub(kNearJmpDisplacement) as u32);
        }
    }

    /// Jumps
    /// Jump short or near relative.
    /// Use a 32-bit signed displacement.
    /// Unconditional jump to L
    pub unsafe fn jmp_Label_ptr(this: *mut Self, L: *mut Label, distance: Label_Distance) {
        let long_size = size_of::<i32>() as i32;
        if (*L).is_bound() {
            let offset = (*L).pos().wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase));
            Self::jmp_rel(this, offset);
            return;
        }
        EnsureSpace::new(this);
        if distance == Label::kNear {
            Self::emit(this, 0xEB);
            let mut disp: u8 = 0;
            if (*L).is_near_linked() {
                let offset = (*L).near_link_pos().wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase));
                disp = (offset & 0xFF) as u8;
            }
            Label::link_to(L, AssemblerBase::pc_offset(this as *const AssemblerBase), Label::kNear);
            Self::emit(this, disp);
        } else {
            let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
            if !jump_opt.is_null() {
                if JumpOptimizationInfo::is_optimizing(jump_opt)
                    && Self::is_optimizable_farjmp(this, {
                        let v_1 = (*jump_opt).farjmp_num;
                        (*jump_opt).farjmp_num = v_1.wrapping_add(1);
                        v_1
                    })
                {
                    Self::emit(this, 0xEB);
                    Self::record_farjmp_position(this, L, AssemblerBase::pc_offset(this as *const AssemblerBase));
                    Self::emit(this, 0);
                    return;
                }
                if JumpOptimizationInfo::is_collecting(jump_opt) {
                    vector_JumpInfo::__Cr_push_back_T_780bf(
                        &raw mut (*jump_opt).farjmps,
                        JumpOptimizationInfo_JumpInfo {
                            pos: AssemblerBase::pc_offset(this as *const AssemblerBase),
                            opcode_size: 1,
                            distance: 0,
                        },
                    );
                }
            }
            if (*L).is_linked() {
                // 1110 1001 #32-bit disp.
                Self::emit(this, 0xE9);
                Self::emitl(this, (*L).pos() as u32);
                Label::link_to(
                    L,
                    AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(long_size),
                    Label::kFar,
                );
            } else {
                // 1110 1001 #32-bit disp.
                // If this fires a near label is reused for a far jump, missing an
                // optimization opportunity.
                Self::emit(this, 0xE9);
                let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
                Self::emitl(this, current as u32);
                Label::link_to(L, current, Label::kFar);
            }
        }
    }

    pub unsafe fn jmp_Handle_Code(this: *mut Self, target: Handle<Code>, rmode: RelocInfo_Mode) {
        EnsureSpace::new(this);
        // 1110 1001 #32-bit disp.
        Self::emit(this, 0xE9);
        Self::RecordRelocInfo(this, rmode, 0);
        let code_target_index = AssemblerBase::AddCodeTarget(this as *mut AssemblerBase, target);
        Self::emitl(this, code_target_index as u32);
    }

    /// Jump near absolute indirect (r64)
    /// With notrack, add an optional prefix to disable CET IBT enforcement for
    /// this jump.
    pub unsafe fn jmp_Register(this: *mut Self, target: Register, notrack: bool) {
        EnsureSpace::new(this);
        // Opcode FF/4 r64.
        Self::emit_optional_rex2_or_rex_32_Register(this, target, Self::kRex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_modrm(this, 4, target);
    }

    pub unsafe fn jmp(this: *mut Self, src: Operand, notrack: bool) {
        EnsureSpace::new(this);
        // Opcode FF/4 m64.
        Self::emit_optional_rex2_or_rex_32_Operand(this, src, Self::kRex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_operand(this, 4, src);
    }

    pub unsafe fn emit_lea(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Operand(this, dst, src, size, Self::kRex2Map0);
        Self::emit(this, 0x8D);
        Self::emit_operand_Register(this, dst, src);
    }

    /// Instruction to load from an immediate 64-bit pointer into RAX.
    pub unsafe fn load_rax_usize(this: *mut Self, value: usize, mode: RelocInfo_Mode) {
        EnsureSpace::new(this);
        Self::emit(this, 0x48); // REX.W
        Self::emit(this, 0xA1);
        Self::emit_Immediate64(this, Immediate64::new_usize(value, mode));
    }

    pub unsafe fn load_rax(this: *mut Self, ref_: ExternalReference) {
        Self::load_rax_usize(this, ExternalReference::address(&raw const ref_), RelocInfo::EXTERNAL_REFERENCE);
    }

    pub unsafe fn leave(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xC9);
    }

    /// Moves
    pub unsafe fn movb_Register_Operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_Operand(this, dst, src, Self::kRex2Map0);
        Self::emit(this, 0x8A);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn movb_Register_Immediate(this: *mut Self, dst: Register, imm: Immediate) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8(this, dst, Self::kRex2Map0);
        Self::emit(this, 0xB0i32.wrapping_add(dst.low_bits()) as u8);
        Self::emit(this, imm.value_ as u8);
    }

    pub unsafe fn movb(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_Operand(this, src, dst, Self::kRex2Map0);
        Self::emit(this, 0x88);
        Self::emit_operand_Register(this, src, dst);
    }

    pub unsafe fn movb_Immediate(this: *mut Self, dst: Operand, imm: Immediate) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, dst, Self::kRex2Map0);
        Self::emit(this, 0xC6);
        Self::emit_operand(this, 0, dst);
        Self::emit(this, imm.value_ as u8);
    }

    /// Move the low 16 bits of a 64-bit register value to a 16-bit
    /// memory location.
    pub unsafe fn movw_Register(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, dst, src, Self::kRex2Map0);
        Self::emit(this, 0x8B);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn movw(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, src, dst, Self::kRex2Map0);
        Self::emit(this, 0x89);
        Self::emit_operand_Register(this, src, dst);
    }

    pub unsafe fn movw_Immediate(this: *mut Self, dst: Operand, imm: Immediate) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_Operand(this, dst, Self::kRex2Map0);
        Self::emit(this, 0xC7);
        Self::emit_operand(this, 0, dst);
        Self::emit(this, (imm.value_ & 0xFF) as u8);
        Self::emit(this, (imm.value_ >> 8) as u8);
    }

    pub unsafe fn emit_mov_Register_Operand_i32(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Operand(this, dst, src, size, Self::kRex2Map0);
        Self::emit(this, 0x8B);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn emit_mov_Register_Register_i32(this: *mut Self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Register(this, dst, src, size, Self::kRex2Map0);
        Self::emit(this, 0x8B);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn emit_mov(this: *mut Self, dst: Operand, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Operand(this, src, dst, size, Self::kRex2Map0);
        Self::emit(this, 0x89);
        Self::emit_operand_Register(this, src, dst);
    }

    pub unsafe fn emit_mov_Register_Immediate_i32(this: *mut Self, dst: Register, value: Immediate, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register(this, dst, size, Self::kRex2Map0);
        if size == kInt64Size {
            Self::emit(this, 0xC7);
            Self::emit_modrm(this, 0, dst);
        } else {
            Self::emit(this, 0xB8i32.wrapping_add(dst.low_bits()) as u8);
        }
        Self::emit_Immediate(this, value);
    }

    pub unsafe fn emit_mov_Immediate(this: *mut Self, dst: Operand, value: Immediate, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Operand(this, dst, size, Self::kRex2Map0);
        Self::emit(this, 0xC7);
        Self::emit_operand(this, 0, dst);
        Self::emit_Immediate(this, value);
    }

    pub unsafe fn emit_mov_Register_Immediate64_i32(this: *mut Self, dst: Register, value: Immediate64, size: i32) {
        if ConstPool::TryRecordEntry(&raw mut (*this).constpool_, value.value_, value.rmode_) {
            // Emit rip-relative move with offset = 0
            let mut label = Label::new();
            Self::emit_mov_Register_Operand_i32(this, dst, Operand::new(&raw mut label, 0), size);
            Self::bind(this, &raw mut label);
        } else {
            EnsureSpace::new(this);
            Self::emit_rex2_or_rex_Register(this, dst, size, Self::kRex2Map0);
            Self::emit(this, (0xB8 | dst.low_bits()) as u8);
            Self::emit_Immediate64(this, value);
        }
    }

    /// Loads a 64-bit immediate into a register without using the constant pool.
    pub unsafe fn movq_imm64(this: *mut Self, dst: Register, value: isize) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register(this, dst, kInt64Size, Self::kRex2Map0);
        Self::emit(this, (0xB8 | dst.low_bits()) as u8);
        Self::emitq(this, value as usize);
    }

    /// Load a heap number into a register.
    /// The heap number will not be allocated and embedded into the code right
    /// away. Instead, we emit the load of a dummy object. Later, when calling
    /// Assembler::GetCode, the heap number will be allocated and the code will be
    /// patched by replacing the dummy with the actual object. The RelocInfo for
    /// the embedded object gets already recorded correctly when emitting the dummy
    /// move.
    pub unsafe fn movq_heap_number(this: *mut Self, dst: Register, value: f64) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register(this, dst, kInt64Size, Self::kRex2Map0);
        Self::emit(this, (0xB8 | dst.low_bits()) as u8);
        AssemblerBase::RequestHeapNumber(this as *mut AssemblerBase, {
            rt::local!(v_1, HeapNumberRequest);
            HeapNumberRequest::ctor(v_1, value, -1);
            *v_1
        });
        Self::emit_Immediate64(this, Immediate64::new_usize(kNullAddress, RelocInfo::FULL_EMBEDDED_OBJECT));
    }

    /// Move the offset of the label location relative to the current
    /// position (after the move) to the destination.
    /// Loads the ip-relative location of the src label into the target location
    /// (as a 32-bit offset sign extended to 64-bit).
    pub unsafe fn movl(this: *mut Self, dst: Operand, src: *mut Label) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, dst, Self::kRex2Map0);
        Self::emit(this, 0xC7);
        Self::emit_operand(this, 0, dst);
        if (*src).is_bound() {
            let offset = (*src)
                .pos()
                .wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase))
                .wrapping_sub(size_of::<i32>() as i32);
            Self::emitl(this, offset as u32);
        } else if (*src).is_linked() {
            Self::emitl(this, (*src).pos() as u32);
            Label::link_to(
                src,
                AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(size_of::<i32>() as i32),
                Label::kFar,
            );
        } else {
            let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
            Self::emitl(this, current as u32);
            Label::link_to(src, current, Label::kFar);
        }
    }

    pub unsafe fn movsxbl_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_rm(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBE);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn movsxbl(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBE);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn movsxbq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBE);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn movsxbq_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBE);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn movsxwl_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBF);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn movsxwl(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBF);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn movsxwq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBF);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn movsxwq_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBF);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn movsxlq_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Register(this, dst, src, Self::kRex2Map0);
        Self::emit(this, 0x63);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn movsxlq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Operand(this, dst, src, Self::kRex2Map0);
        Self::emit(this, 0x63);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn emit_movzxb(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xB6);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn emit_movzxb_Register(this: *mut Self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(this);
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        Self::emit_rex2_or_optional_rex_8_rm(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xB6);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn emit_movzxw(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xB7);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn emit_movzxw_Register(this: *mut Self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(this);
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        Self::emit_optional_rex2_or_rex_32_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xB7);
        Self::emit_modrm_Register(this, dst, src);
    }

    /// Repeated moves.
    pub unsafe fn repmovsb(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit(this, 0xA4);
    }

    pub unsafe fn repmovsw(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66); // Operand size override.
        Self::emit(this, 0xF3);
        Self::emit(this, 0xA4);
    }

    pub unsafe fn emit_repmovs(this: *mut Self, size: i32) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex(this, size, Self::kRex2Map0);
        Self::emit(this, 0xA5);
    }

    /// Repeated store of doublewords (fill (E)CX bytes at ES:[(E)DI] with EAX).
    pub unsafe fn repstosl(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit(this, 0xAB);
    }

    /// Repeated store of quadwords (fill RCX quadwords at [RDI] with RAX).
    pub unsafe fn repstosq(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64(this, Self::kRex2Map0);
        Self::emit(this, 0xAB);
    }

    /// Multiply eax by src, put the result in edx:eax.
    pub unsafe fn mull_Register(this: *mut Self, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register(this, src, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm(this, 4, src);
    }

    pub unsafe fn mull(this: *mut Self, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, src, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand(this, 4, src);
    }

    /// Multiply rax by src, put the result in rdx:rax.
    pub unsafe fn mulq_Register(this: *mut Self, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register(this, src, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm(this, 4, src);
    }

    pub unsafe fn mulq(this: *mut Self, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Operand(this, src, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand(this, 4, src);
    }

    pub unsafe fn negb_Register(this: *mut Self, reg: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8(this, reg, Self::kRex2Map0);
        Self::emit(this, 0xF6);
        Self::emit_modrm(this, 3, reg);
    }

    pub unsafe fn negw_Register(this: *mut Self, reg: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_Register(this, reg, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm(this, 3, reg);
    }

    pub unsafe fn negl_Register(this: *mut Self, reg: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register(this, reg, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm(this, 3, reg);
    }

    pub unsafe fn negq_Register(this: *mut Self, reg: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register(this, reg, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm(this, 3, reg);
    }

    pub unsafe fn negb(this: *mut Self, op: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, op, Self::kRex2Map0);
        Self::emit(this, 0xF6);
        Self::emit_operand(this, 3, op);
    }

    pub unsafe fn negw(this: *mut Self, op: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_Operand(this, op, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand(this, 3, op);
    }

    pub unsafe fn negl(this: *mut Self, op: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, op, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand(this, 3, op);
    }

    pub unsafe fn negq(this: *mut Self, op: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Operand(this, op, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand(this, 3, op);
    }

    pub unsafe fn nop(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x90);
    }

    pub unsafe fn emit_not_Register_i32(this: *mut Self, dst: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register(this, dst, size, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm(this, 2, dst);
    }

    pub unsafe fn emit_not(this: *mut Self, dst: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Operand(this, dst, size, Self::kRex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand(this, 2, dst);
    }

    pub unsafe fn Nop(this: *mut Self, mut n: i32) {
        // The recommended muti-byte sequences of NOP instructions from the Intel 64
        // and IA-32 Architectures Software Developer's Manual.
        //
        // Len Assembly                                    Byte Sequence
        // 2   66 NOP                                      66 90H
        // 3   NOP DWORD ptr [EAX]                         0F 1F 00H
        // 4   NOP DWORD ptr [EAX + 00H]                   0F 1F 40 00H
        // 5   NOP DWORD ptr [EAX + EAX*1 + 00H]           0F 1F 44 00 00H
        // 6   66 NOP DWORD ptr [EAX + EAX*1 + 00H]        66 0F 1F 44 00 00H
        // 7   NOP DWORD ptr [EAX + 00000000H]             0F 1F 80 00 00 00 00H
        // 8   NOP DWORD ptr [EAX + EAX*1 + 00000000H]     0F 1F 84 00 00 00 00 00H
        // 9   66 NOP DWORD ptr [EAX + EAX*1 + 00000000H]  66 0F 1F 84 00 00 00 00 00H

        // length 1 (@1) / 2 (@0)
        // length 3 (@2)
        // length 4 (@5)
        // length 5 (@10) / 6 (@9)
        // length 7 (@15)
        let kNopSequences = b"f\x90\x0f\x1f\0\x0f\x1f@\0f\x0f\x1fD\0\0\x0f\x1f\x80\0\0\0\0f\x0f\x1f\x84\0\0\0\0\0\0"
            .as_ptr() as *const i8; // length 8 (@23) / 9 (@22)
        loop {
            EnsureSpace::new(this);
            let nop_bytes = n.min(9);
            let sequence =
                kNopSequences.offset(*(Assembler_Nop_kNopOffsets.p() as *const i8).offset(nop_bytes as isize) as isize);
            rt::memcpy((*this).base.pc_ as *mut rt::c_void, sequence as *const rt::c_void, nop_bytes as usize);
            (*this).base.pc_ = (*this).base.pc_.offset(nop_bytes as isize);
            n = n.wrapping_sub(nop_bytes);
            if n == 0 {
                break;
            }
        }
    }
}

pub static Assembler_Nop_kNopOffsets: rt::Const<[i8; 10]> = rt::Const::new([0, 1, 0, 2, 5, 10, 9, 15, 23, 22]);

impl Assembler {
    pub unsafe fn emit_trace_instruction(this: *mut Self, markid: Immediate) {
        EnsureSpace::new(this);
        if !(*v8_flags.p()).wasm_trace_native.to_i8_ptr().is_null()
            && strcmp((*v8_flags.p()).wasm_trace_native.to_i8_ptr(), c"cpuid".as_ptr()) == 0
        {
            // This is the optionally selected cpuid sequence which computes a magic
            // number based upon the markid. The low 16 bits of the magic number are
            // 0x4711 and the high 16 bits are the low 16 bits of the markid. This
            // magic number gets moved into the eax register.
            let magic_num: u32 = 0x4711 | ((markid.value_ as u32) << 16);
            Self::pushq_Register(this, rax);
            Self::pushq_Register(this, rbx);
            Self::pushq_Register(this, rcx);
            Self::pushq_Register(this, rdx);
            Self::movl_Register_Immediate(this, rax, Immediate::new(magic_num as i32));
            Self::cpuid(this);
            Self::popq_Register(this, rdx);
            Self::popq_Register(this, rcx);
            Self::popq_Register(this, rbx);
            Self::popq_Register(this, rax);
        } else {
            // This is the default triple-nop sequence, an sscmark. The markid is moved
            // into the ebx register and then the triple-nop sequence is executed. The
            // three nops are prefixed by prefix.64 and prefix.67. The entire sequence
            // becomes "prefix.64 prefix.67 nop nop nop".
            Self::pushq_Register(this, rbx);
            Self::movl_Register_Immediate(this, rbx, markid);
            Self::emit(this, 0x64);
            Self::emit(this, 0x67);
            Self::nop(this);
            Self::nop(this);
            Self::nop(this);
            Self::popq_Register(this, rbx);
        }
    }

    pub unsafe fn popq_Register(this: *mut Self, dst: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register(this, dst, Self::kRex2Map0);
        Self::emit(this, (0x58 | dst.low_bits()) as u8);
    }

    pub unsafe fn popq(this: *mut Self, dst: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, dst, Self::kRex2Map0);
        Self::emit(this, 0x8F);
        Self::emit_operand(this, 0, dst);
    }

    pub unsafe fn popfq(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x9D);
    }

    pub unsafe fn pushq_Register(this: *mut Self, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Register(this, src, Self::kRex2Map0);
        Self::emit(this, (0x50 | src.low_bits()) as u8);
    }

    pub unsafe fn pushq(this: *mut Self, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, src, Self::kRex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_operand(this, 6, src);
    }

    pub unsafe fn pushq_Immediate(this: *mut Self, value: Immediate) {
        EnsureSpace::new(this);
        if is_int8(value.value_ as isize) {
            Self::emit(this, 0x6A);
            Self::emit(this, value.value_ as u8); // Emit low byte of value.
        } else {
            Self::emit(this, 0x68);
            Self::emitl(this, value.value_ as u32);
        }
    }

    pub unsafe fn pushq_imm32(this: *mut Self, imm32: i32) {
        EnsureSpace::new(this);
        Self::emit(this, 0x68);
        Self::emitl(this, imm32 as u32);
    }

    /// Stack
    pub unsafe fn pushfq(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x9C);
    }

    pub unsafe fn incsspq(this: *mut Self, number_of_words: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_Register(this, number_of_words, Self::kRex2Map1);
        Self::emit(this, 0xAE);
        Self::emit(this, (0xE8 | number_of_words.low_bits()) as u8);
    }

    pub unsafe fn ret_(this: *mut Self, imm16: i32) {
        EnsureSpace::new(this);
        if imm16 == 0 {
            Self::emit(this, 0xC3);
        } else {
            Self::emit(this, 0xC2);
            Self::emit(this, (imm16 & 0xFF) as u8);
            Self::emit(this, ((imm16 >> 8) & 0xFF) as u8);
        }
    }

    pub unsafe fn ud2(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x0B);
    }

    pub unsafe fn setcc(this: *mut Self, cc: Condition, reg: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8(this, reg, Self::kRex2Map1);
        Self::emit(this, (0x90 | cc) as u8);
        Self::emit_modrm(this, 0, reg);
    }

    /// Shifts dst:src left by cl bits, affecting only dst.
    pub unsafe fn shld(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Register(this, src, dst, Self::kRex2Map1);
        Self::emit(this, 0xA5);
        Self::emit_modrm_Register(this, src, dst);
    }

    /// Shifts src:dst right by cl bits, affecting only dst.
    pub unsafe fn shrd(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_Register_Register(this, src, dst, Self::kRex2Map1);
        Self::emit(this, 0xAD);
        Self::emit_modrm_Register(this, src, dst);
    }

    pub unsafe fn xchgb(this: *mut Self, reg: Register, op: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_Operand(this, reg, op, Self::kRex2Map0);
        Self::emit(this, 0x86);
        Self::emit_operand_Register(this, reg, op);
    }

    pub unsafe fn xchgw(this: *mut Self, reg: Register, op: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, reg, op, Self::kRex2Map0);
        Self::emit(this, 0x87);
        Self::emit_operand_Register(this, reg, op);
    }

    pub unsafe fn emit_xchg_Register(this: *mut Self, mut dst: Register, mut src: Register, size: i32) {
        EnsureSpace::new(this);
        if src.base.op_eq(rax.base) || dst.base.op_eq(rax.base) {
            // Single-byte encoding
            let other = *if src.base.op_eq(rax.base) { &raw mut dst } else { &raw mut src };
            Self::emit_rex2_or_rex_Register(this, other, size, Self::kRex2Map0);
            Self::emit(this, (0x90 | other.low_bits()) as u8);
        } else {
            Self::emit_rex2_or_rex_Register_Register(this, dst, src, size, Self::kRex2Map0);
            Self::emit(this, 0x87);
            Self::emit_modrm_Register(this, dst, src);
        }
    }

    pub unsafe fn emit_xchg(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_Register_Operand(this, dst, src, size, Self::kRex2Map0);
        Self::emit(this, 0x87);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn store_rax_usize(this: *mut Self, dst: usize, mode: RelocInfo_Mode) {
        EnsureSpace::new(this);
        Self::emit(this, 0x48); // REX.W
        Self::emit(this, 0xA3);
        Self::emit_Immediate64(this, Immediate64::new_usize(dst, mode));
    }

    pub unsafe fn store_rax(this: *mut Self, ref_: ExternalReference) {
        Self::store_rax_usize(this, ExternalReference::address(&raw const ref_), RelocInfo::EXTERNAL_REFERENCE);
    }

    pub unsafe fn sub_sp_32(this: *mut Self, imm: u32) {
        Self::emit_rex2_or_rex_64(this, Self::kRex2Map0);
        Self::emit(this, 0x81); // using a literal 32-bit immediate.
        Self::emit_modrm(this, 5, rsp);
        Self::emitl(this, imm);
    }

    pub unsafe fn testb_Register_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_test_Register_Register_i32(this, dst, src, size_of::<i8>() as i32);
    }

    pub unsafe fn testb_Register_Immediate(this: *mut Self, reg: Register, mask: Immediate) {
        Self::emit_test_Register_Immediate_i32(this, reg, mask, size_of::<i8>() as i32);
    }

    pub unsafe fn testb_Immediate(this: *mut Self, op: Operand, mask: Immediate) {
        Self::emit_test_Immediate(this, op, mask, size_of::<i8>() as i32);
    }

    pub unsafe fn testb(this: *mut Self, op: Operand, reg: Register) {
        Self::emit_test(this, op, reg, size_of::<i8>() as i32);
    }

    pub unsafe fn testw_Register_Register(this: *mut Self, dst: Register, src: Register) {
        Self::emit_test_Register_Register_i32(this, dst, src, size_of::<u16>() as i32);
    }

    pub unsafe fn testw_Register_Immediate(this: *mut Self, reg: Register, mask: Immediate) {
        Self::emit_test_Register_Immediate_i32(this, reg, mask, size_of::<i16>() as i32);
    }

    pub unsafe fn testw_Immediate(this: *mut Self, op: Operand, mask: Immediate) {
        Self::emit_test_Immediate(this, op, mask, size_of::<i16>() as i32);
    }

    pub unsafe fn testw(this: *mut Self, op: Operand, reg: Register) {
        Self::emit_test(this, op, reg, size_of::<i16>() as i32);
    }

    pub unsafe fn emit_test_Register_Register_i32(this: *mut Self, dst: Register, src: Register, mut size: i32) {
        EnsureSpace::new(this);
        if size as usize == size_of::<i16>() {
            Self::emit(this, 0x66);
            size = size_of::<i32>() as i32;
        }
        let byte_operand = size as usize == size_of::<i8>();
        if byte_operand {
            size = size_of::<i32>() as i32;
            Self::emit_rex2_or_optional_rex_8_Register(this, dst, src, Self::kRex2Map0);
        } else {
            Self::emit_rex2_or_rex_Register_Register(this, dst, src, size, Self::kRex2Map0);
        }
        Self::emit(this, if byte_operand { 0x84i32 } else { 0x85i32 } as u8);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn emit_test_Register_Immediate_i32(this: *mut Self, reg: Register, mask: Immediate, mut size: i32) {
        if is_uint8_i32(mask.value_) {
            size = size_of::<i8>() as i32;
        } else if is_uint16_i32(mask.value_) {
            size = size_of::<i16>() as i32;
        }
        EnsureSpace::new(this);
        let half_word = size as usize == size_of::<i16>();
        if half_word {
            Self::emit(this, 0x66);
            size = size_of::<i32>() as i32;
        }
        let byte_operand = size as usize == size_of::<i8>();
        if byte_operand {
            size = size_of::<i32>() as i32;
            Self::emit_rex2_or_optional_rex_8(this, reg, Self::kRex2Map0);
        } else {
            Self::emit_rex2_or_rex_Register(this, reg, size, Self::kRex2Map0);
        }
        if reg.base.op_eq(rax.base) {
            Self::emit(this, if byte_operand { 0xA8i32 } else { 0xA9i32 } as u8);
        } else {
            Self::emit(this, if byte_operand { 0xF6i32 } else { 0xF7i32 } as u8);
            Self::emit_modrm(this, 0, reg);
        }
        if byte_operand {
            Self::emit(this, mask.value_ as u8);
        } else if half_word {
            Self::emitw(this, mask.value_ as u16);
        } else {
            Self::emit_Immediate(this, mask);
        }
    }

    pub unsafe fn emit_test_Immediate(this: *mut Self, op: Operand, mask: Immediate, mut size: i32) {
        if is_uint8_i32(mask.value_) {
            size = size_of::<i8>() as i32;
        } else if is_uint16_i32(mask.value_) {
            size = size_of::<i16>() as i32;
        }
        EnsureSpace::new(this);
        let half_word = size as usize == size_of::<i16>();
        if half_word {
            Self::emit(this, 0x66);
            size = size_of::<i32>() as i32;
        }
        let byte_operand = size as usize == size_of::<i8>();
        if byte_operand {
            size = size_of::<i32>() as i32;
        }
        Self::emit_rex2_or_rex_Register_Operand(this, rax, op, size, Self::kRex2Map0);
        Self::emit(this, if byte_operand { 0xF6i32 } else { 0xF7i32 } as u8);
        Self::emit_operand_Register(this, rax, op); // Operation code 0
        if byte_operand {
            Self::emit(this, mask.value_ as u8);
        } else if half_word {
            Self::emitw(this, mask.value_ as u16);
        } else {
            Self::emit_Immediate(this, mask);
        }
    }

    pub unsafe fn emit_test(this: *mut Self, op: Operand, reg: Register, mut size: i32) {
        EnsureSpace::new(this);
        if size as usize == size_of::<i16>() {
            Self::emit(this, 0x66);
            size = size_of::<i32>() as i32;
        }
        let byte_operand = size as usize == size_of::<i8>();
        if byte_operand {
            size = size_of::<i32>() as i32;
            Self::emit_rex2_or_optional_rex_8_Operand(this, reg, op, Self::kRex2Map0);
        } else {
            Self::emit_rex2_or_rex_Register_Operand(this, reg, op, size, Self::kRex2Map0);
        }
        Self::emit(this, if byte_operand { 0x84i32 } else { 0x85i32 } as u8);
        Self::emit_operand_Register(this, reg, op);
    }

    // FPU instructions.

    /// Floating-point operations
    pub unsafe fn fld(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xD9, 0xC0, i);
    }

    pub unsafe fn fld1(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xE8);
    }

    pub unsafe fn fldz(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xEE);
    }

    pub unsafe fn fldpi(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xEB);
    }

    pub unsafe fn fldln2(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xED);
    }

    pub unsafe fn fld_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xD9);
        Self::emit_operand(this, 0, adr);
    }

    pub unsafe fn fld_d(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xDD);
        Self::emit_operand(this, 0, adr);
    }

    pub unsafe fn fstp_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xD9);
        Self::emit_operand(this, 3, adr);
    }

    pub unsafe fn fstp_d(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xDD);
        Self::emit_operand(this, 3, adr);
    }

    pub unsafe fn fstp(this: *mut Self, index: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDD, 0xD8, index);
    }

    pub unsafe fn fild_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xDB);
        Self::emit_operand(this, 0, adr);
    }

    pub unsafe fn fild_d(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xDF);
        Self::emit_operand(this, 5, adr);
    }

    pub unsafe fn fistp_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xDB);
        Self::emit_operand(this, 3, adr);
    }

    pub unsafe fn fisttp_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xDB);
        Self::emit_operand(this, 1, adr);
    }

    pub unsafe fn fisttp_d(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xDD);
        Self::emit_operand(this, 1, adr);
    }

    pub unsafe fn fist_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xDB);
        Self::emit_operand(this, 2, adr);
    }

    pub unsafe fn fistp_d(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xDF);
        Self::emit_operand(this, 7, adr);
    }

    pub unsafe fn fabs(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xE1);
    }

    pub unsafe fn fchs(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xE0);
    }

    pub unsafe fn fcos(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xFF);
    }

    pub unsafe fn fsin(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xFE);
    }

    pub unsafe fn fptan(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xF2);
    }

    pub unsafe fn fyl2x(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xF1);
    }

    pub unsafe fn f2xm1(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xF0);
    }

    pub unsafe fn fscale(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xFD);
    }

    pub unsafe fn fninit(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xDB);
        Self::emit(this, 0xE3);
    }

    pub unsafe fn fadd(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDC, 0xC0, i);
    }

    pub unsafe fn fsub(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDC, 0xE8, i);
    }

    pub unsafe fn fisub_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_Operand(this, adr, Self::kRex2Map0);
        Self::emit(this, 0xDA);
        Self::emit_operand(this, 4, adr);
    }

    pub unsafe fn fmul(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDC, 0xC8, i);
    }

    pub unsafe fn fdiv(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDC, 0xF8, i);
    }

    pub unsafe fn faddp(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDE, 0xC0, i);
    }

    pub unsafe fn fsubp(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDE, 0xE8, i);
    }

    pub unsafe fn fsubrp(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDE, 0xE0, i);
    }

    pub unsafe fn fmulp(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDE, 0xC8, i);
    }

    pub unsafe fn fdivp(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDE, 0xF8, i);
    }

    pub unsafe fn fprem(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xF8);
    }

    pub unsafe fn fprem1(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xF5);
    }

    pub unsafe fn fxch(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xD9, 0xC8, i);
    }

    pub unsafe fn fincstp(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xF7);
    }

    pub unsafe fn ffree(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDD, 0xC0, i);
    }

    pub unsafe fn ftst(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xE4);
    }

    pub unsafe fn fucomp(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDD, 0xE8, i);
    }

    pub unsafe fn fucompp(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xDA);
        Self::emit(this, 0xE9);
    }

    pub unsafe fn fucomi(this: *mut Self, i: i32) {
        EnsureSpace::new(this);
        Self::emit(this, 0xDB);
        Self::emit(this, 0xE8i32.wrapping_add(i) as u8);
    }

    pub unsafe fn fucomip(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xDF);
        Self::emit(this, 0xE9);
    }

    pub unsafe fn fcompp(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xDE);
        Self::emit(this, 0xD9);
    }

    pub unsafe fn fnstsw_ax(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xDF);
        Self::emit(this, 0xE0);
    }

    pub unsafe fn fwait(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x9B);
    }

    pub unsafe fn frndint(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xD9);
        Self::emit(this, 0xFC);
    }

    pub unsafe fn fnclex(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xDB);
        Self::emit(this, 0xE2);
    }

    pub unsafe fn sahf(this: *mut Self) {
        // TODO(X64): Test for presence. Not all 64-bit intel CPU's have sahf
        // in 64-bit mode. Test CpuID.
        EnsureSpace::new(this);
        Self::emit(this, 0x9E);
    }

    pub unsafe fn emit_farith(this: *mut Self, b1: i32, b2: i32, i: i32) {
        Self::emit(this, b1 as u8);
        Self::emit(this, b2.wrapping_add(i) as u8);
    }

    // SSE 2 operations.

    pub unsafe fn movd_XMMRegister_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_Register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_XMMRegister_Register(this, dst, src);
    }

    pub unsafe fn movd(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movd_Register_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_Register(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7E);
        Self::emit_sse_operand_XMMRegister_Register(this, src, dst);
    }

    pub unsafe fn movq_XMMRegister_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_XMMRegister_Register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_XMMRegister_Register(this, dst, src);
    }

    pub unsafe fn movq_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movq_Register_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_XMMRegister_Register(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7E);
        Self::emit_sse_operand_XMMRegister_Register(this, src, dst);
    }

    pub unsafe fn movq_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7E);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn movdqa(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_XMMRegister_Operand(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_XMMRegister_Operand(this, src, dst);
    }

    pub unsafe fn movdqa_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movdqa_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_XMMRegister_XMMRegister(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_XMMRegister(this, src, dst);
    }

    pub unsafe fn movdqu(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_XMMRegister_Operand(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_XMMRegister_Operand(this, src, dst);
    }

    pub unsafe fn movdqu_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movdqu_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn pinsrw_Register(this: *mut Self, dst: XMMRegister, src: Register, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_Register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC4);
        Self::emit_sse_operand_XMMRegister_Register(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn pinsrw(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC4);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn pextrq(this: *mut Self, dst: Register, src: XMMRegister, imm8: i8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_XMMRegister_Register(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x3A);
        Self::emit(this, 0x16);
        Self::emit_sse_operand_XMMRegister_Register(this, src, dst);
        Self::emit(this, imm8 as u8);
    }

    pub unsafe fn pinsrq_Register(this: *mut Self, dst: XMMRegister, src: Register, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_XMMRegister_Register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x3A);
        Self::emit(this, 0x22);
        Self::emit_sse_operand_XMMRegister_Register(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn pinsrq(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x3A);
        Self::emit(this, 0x22);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn pinsrd_Register(this: *mut Self, dst: XMMRegister, src: Register, imm8: u8) {
        Self::sse4_instr_XMMRegister_Register_u8_u8_u8_u8_i8(this, dst, src, 0x66, 0x0F, 0x3A, 0x22, imm8 as i8);
    }

    pub unsafe fn pinsrd(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x22);
        Self::emit(this, imm8);
    }

    pub unsafe fn pinsrb_Register(this: *mut Self, dst: XMMRegister, src: Register, imm8: u8) {
        Self::sse4_instr_XMMRegister_Register_u8_u8_u8_u8_i8(this, dst, src, 0x66, 0x0F, 0x3A, 0x20, imm8 as i8);
    }

    pub unsafe fn pinsrb(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x20);
        Self::emit(this, imm8);
    }

    /// SSE 4.1 instruction
    pub unsafe fn insertps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x3A, 0x21);
        Self::emit(this, imm8);
    }

    pub unsafe fn insertps(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x21);
        Self::emit(this, imm8);
    }

    pub unsafe fn movsd(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2); // double
        Self::emit_optional_rex_32_XMMRegister_Operand(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x11); // store
        Self::emit_sse_operand_XMMRegister_Operand(this, src, dst);
    }

    /// Don't use this unless it's important to keep the
    /// top half of the destination register unchanged.
    /// Use movapd when moving double values and movq for integer
    /// values in xmm registers.
    pub unsafe fn movsd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2); // double
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10); // load
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn movsd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2); // double
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10); // load
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movaps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x28);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn movaps(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x28);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn shufps(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC6);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn shufpd(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC6);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn movapd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x28);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn movupd_XMMRegister(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movupd(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x11);
        Self::emit_sse_operand_XMMRegister_Operand(this, src, dst);
    }

    pub unsafe fn ucomiss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2E);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn ucomiss(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2E);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    /// Don't use this unless it's important to keep the
    /// top half of the destination register unchanged.
    /// Use movaps when moving float values and movd for integer
    /// values in xmm registers.
    pub unsafe fn movss_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3); // single
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10); // load
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn movss_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3); // single
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10); // load
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movss(this: *mut Self, src: Operand, dst: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3); // single
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x11); // store
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movlps_XMMRegister(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x12);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movlps(this: *mut Self, src: Operand, dst: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x13);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movhps_XMMRegister(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x16);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movhps(this: *mut Self, src: Operand, dst: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x17);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn cmpps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, cmp: i8) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
        Self::emit(this, cmp as u8);
    }

    pub unsafe fn cmpps(this: *mut Self, dst: XMMRegister, src: Operand, cmp: i8) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
        Self::emit(this, cmp as u8);
    }

    pub unsafe fn cmppd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, cmp: i8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
        Self::emit(this, cmp as u8);
    }

    pub unsafe fn cmppd(this: *mut Self, dst: XMMRegister, src: Operand, cmp: i8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
        Self::emit(this, cmp as u8);
    }

    pub unsafe fn cvtdq2pd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF3, 0x0F, 0xE6);
    }

    pub unsafe fn cvttss2si(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_Register_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn cvttss2si_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_Register_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_Register_XMMRegister(this, dst, src);
    }

    pub unsafe fn cvttsd2si(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_Register_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn cvttsd2si_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_Register_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_Register_XMMRegister(this, dst, src);
    }

    pub unsafe fn cvttss2siq_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_Register_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_Register_XMMRegister(this, dst, src);
    }

    pub unsafe fn cvttss2siq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_Register_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_Register_Operand(this, dst, src);
    }

    pub unsafe fn cvttsd2siq_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_rex_64_Register_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_Register_XMMRegister(this, dst, src);
    }

    pub unsafe fn cvttsd2siq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_rex_64_Register_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_Register_Operand(this, dst, src);
    }

    pub unsafe fn cvttps2dq(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x5B);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn cvttps2dq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x5B);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn cvtlsi2sd(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn cvtlsi2sd_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_XMMRegister_Register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_XMMRegister_Register(this, dst, src);
    }

    pub unsafe fn cvtlsi2ss(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn cvtlsi2ss_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_XMMRegister_Register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_XMMRegister_Register(this, dst, src);
    }

    pub unsafe fn cvtqsi2ss(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn cvtqsi2ss_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_XMMRegister_Register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_XMMRegister_Register(this, dst, src);
    }

    pub unsafe fn cvtqsi2sd(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_rex_64_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn cvtqsi2sd_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_rex_64_XMMRegister_Register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_XMMRegister_Register(this, dst, src);
    }

    pub unsafe fn cvtsd2si(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_Register_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2D);
        Self::emit_sse_operand_Register_XMMRegister(this, dst, src);
    }

    pub unsafe fn cvtsd2siq(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_rex_64_Register_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2D);
        Self::emit_sse_operand_Register_XMMRegister(this, dst, src);
    }

    pub unsafe fn haddps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7C);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn haddps(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7C);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn cmpeqss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
        Self::emit(this, 0); // EQ == 0
    }

    pub unsafe fn cmpeqsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
        Self::emit(this, 0); // EQ == 0
    }

    pub unsafe fn cmpltsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
        Self::emit(this, 1); // LT == 1
    }

    pub unsafe fn roundss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x3A, 0x0A);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }

    pub unsafe fn roundss(this: *mut Self, dst: XMMRegister, src: Operand, mode: RoundingMode) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x0A);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }

    pub unsafe fn roundsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x3A, 0x0B);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }

    pub unsafe fn roundsd(this: *mut Self, dst: XMMRegister, src: Operand, mode: RoundingMode) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x0B);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }

    pub unsafe fn roundps(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x3A, 8);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }

    pub unsafe fn roundpd(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x3A, 9);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }

    pub unsafe fn movmskpd(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_Register_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x50);
        Self::emit_sse_operand_Register_XMMRegister(this, dst, src);
    }

    pub unsafe fn movmskps(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_Register_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x50);
        Self::emit_sse_operand_Register_XMMRegister(this, dst, src);
    }

    pub unsafe fn pmovmskb(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_Register_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xD7);
        Self::emit_sse_operand_Register_XMMRegister(this, dst, src);
    }

    pub unsafe fn vmovddup(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            xmm0,
            src,
            Self::kL128,
            Self::kF2,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x12);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    /// AVX instruction
    pub unsafe fn vmovddup_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            xmm0,
            src,
            Self::kL128,
            Self::kF2,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x12);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn vmovshdup(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            xmm0,
            src,
            Self::kL128,
            Self::kF3,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x16);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn vmovddup_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst.base,
            xmm0,
            src,
            Self::kL256,
            Self::kF2,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x12);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst.base, src);
    }

    pub unsafe fn vmovddup_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            xmm0,
            src.base,
            Self::kL256,
            Self::kF2,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x12);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src.base);
    }

    pub unsafe fn vmovshdup_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            xmm0,
            src.base,
            Self::kL256,
            Self::kF3,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x16);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src.base);
    }

    pub unsafe fn vbroadcastss(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            xmm0,
            src,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
        Self::emit(this, 0x18);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn vbroadcastss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            xmm0,
            src,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
        Self::emit(this, 0x18);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn vbroadcastss_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst.base,
            xmm0,
            src,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
        Self::emit(this, 0x18);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst.base, src);
    }

    pub unsafe fn vbroadcastss_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            xmm0,
            src,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
        Self::emit(this, 0x18);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src);
    }

    pub unsafe fn vbroadcastsd(this: *mut Self, dst: YMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst.base,
            xmm0,
            src,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
        Self::emit(this, 0x19);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst.base, src);
    }

    pub unsafe fn vbroadcastsd_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            xmm0,
            src,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
        Self::emit(this, 0x19);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src);
    }

    pub unsafe fn vinserti128(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            src1.base,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F3A,
            Self::kW0,
        );
        Self::emit(this, 0x38);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src2);
        Self::emit(this, imm8);
    }

    pub unsafe fn vperm2f128(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            src1.base,
            src2.base,
            Self::kL256,
            Self::k66,
            Self::k0F3A,
            Self::kW0,
        );
        Self::emit(this, 6);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src2.base);
        Self::emit(this, imm8);
    }

    pub unsafe fn vextractf128(this: *mut Self, dst: XMMRegister, src: YMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            src.base,
            xmm0,
            dst,
            Self::kL256,
            Self::k66,
            Self::k0F3A,
            Self::kW0,
        );
        Self::emit(this, 0x19);
        Self::emit_sse_operand_XMMRegister(this, src.base, dst);
        Self::emit(this, imm8);
    }

    pub unsafe fn fma_instr_XMMRegister_XMMRegister_Operand(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(this, dst, src1, src2, l, pp, m, w);
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src2);
    }

    pub unsafe fn fma_instr_XMMRegister_3562(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(this, dst, src1, src2, l, pp, m, w);
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst, src2);
    }

    pub unsafe fn fma_instr_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this, dst.base, src1.base, src2, l, pp, m, w,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst.base, src2);
    }

    pub unsafe fn fma_instr_YMMRegister_35f8(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        l: Assembler_VectorLength,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this, dst.base, src1.base, src2.base, l, pp, m, w,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src2.base);
    }

    pub unsafe fn vmovd_XMMRegister_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        let isrc = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(src.base.code());
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            xmm0,
            isrc,
            Self::kL128,
            Self::k66,
            Self::k0F,
            Self::kW0,
        );
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_XMMRegister_Register(this, dst, src);
    }

    pub unsafe fn vmovd(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            xmm0,
            src,
            Self::kL128,
            Self::k66,
            Self::k0F,
            Self::kW0,
        );
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn vmovd_Register_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            src,
            xmm0,
            idst,
            Self::kL128,
            Self::k66,
            Self::k0F,
            Self::kW0,
        );
        Self::emit(this, 0x7E);
        Self::emit_sse_operand_XMMRegister_Register(this, src, dst);
    }

    pub unsafe fn vmovq_XMMRegister_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        let isrc = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(src.base.code());
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            xmm0,
            isrc,
            Self::kL128,
            Self::k66,
            Self::k0F,
            Self::kW1,
        );
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_XMMRegister_Register(this, dst, src);
    }

    pub unsafe fn vmovq(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            xmm0,
            src,
            Self::kL128,
            Self::k66,
            Self::k0F,
            Self::kW1,
        );
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn vmovq_Register_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            src,
            xmm0,
            idst,
            Self::kL128,
            Self::k66,
            Self::k0F,
            Self::kW1,
        );
        Self::emit(this, 0x7E);
        Self::emit_sse_operand_XMMRegister_Register(this, src, dst);
    }

    pub unsafe fn vmovdqa(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            xmm0,
            src,
            Self::kL128,
            Self::k66,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn vmovdqa_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            xmm0,
            src,
            Self::kL128,
            Self::k66,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn vmovdqa_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst.base,
            ymm0.base,
            src,
            Self::kL256,
            Self::k66,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst.base, src);
    }

    pub unsafe fn vmovdqa_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            ymm0.base,
            src.base,
            Self::kL256,
            Self::k66,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src.base);
    }

    pub unsafe fn vmovdqu_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            xmm0,
            src,
            Self::kL128,
            Self::kF3,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn vmovdqu(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            src,
            xmm0,
            dst,
            Self::kL128,
            Self::kF3,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_XMMRegister_Operand(this, src, dst);
    }

    pub unsafe fn vmovdqu_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            src,
            xmm0,
            dst,
            Self::kL128,
            Self::kF3,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_XMMRegister(this, src, dst);
    }

    pub unsafe fn vmovdqu_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst.base,
            ymm0.base,
            src,
            Self::kL256,
            Self::kF3,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst.base, src);
    }

    pub unsafe fn vmovdqu_Operand_YMMRegister(this: *mut Self, dst: Operand, src: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            src.base,
            ymm0.base,
            dst,
            Self::kL256,
            Self::kF3,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_XMMRegister_Operand(this, src.base, dst);
    }

    pub unsafe fn vmovdqu_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            src.base,
            ymm0.base,
            dst.base,
            Self::kL256,
            Self::kF3,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_XMMRegister(this, src.base, dst.base);
    }

    pub unsafe fn vmovlps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x12);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src2);
    }

    pub unsafe fn vmovlps(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            src,
            xmm0,
            dst,
            Self::kL128,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x13);
        Self::emit_sse_operand_XMMRegister_Operand(this, src, dst);
    }

    pub unsafe fn vmovhps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x16);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src2);
    }

    pub unsafe fn vmovhps(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            src,
            xmm0,
            dst,
            Self::kL128,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x17);
        Self::emit_sse_operand_XMMRegister_Operand(this, src, dst);
    }

    pub unsafe fn vinstr_XMMRegister(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            src1,
            src2,
            Self::kLIG,
            pp,
            m,
            w,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst, src2);
    }

    pub unsafe fn vinstr(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            src1,
            src2,
            Self::kLIG,
            pp,
            m,
            w,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src2);
    }

    pub unsafe fn vinstr_YMMRegister_XMMRegister_Operand(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: Operand,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst.base,
            src1,
            src2,
            Self::kL256,
            pp,
            m,
            w,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst.base, src2);
    }

    pub unsafe fn vinstr_YMMRegister_2829(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            src1,
            src2,
            Self::kL256,
            pp,
            m,
            w,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src2);
    }

    pub unsafe fn vinstr_YMMRegister_07b2(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: YMMRegister,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            src1,
            src2.base,
            Self::kL256,
            pp,
            m,
            w,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src2.base);
    }

    pub unsafe fn vinstr_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst.base,
            src1.base,
            src2,
            Self::kL256,
            pp,
            m,
            w,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst.base, src2);
    }

    pub unsafe fn vinstr_YMMRegister_dc23(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: XMMRegister,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            src1.base,
            src2,
            Self::kL256,
            pp,
            m,
            w,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src2);
    }

    pub unsafe fn vinstr_YMMRegister_6be9(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            src1.base,
            src2.base,
            Self::kL256,
            pp,
            m,
            w,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src2.base);
    }

    pub unsafe fn vps_u8_XMMRegister_XMMRegister_XMMRegister(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst, src2);
    }

    pub unsafe fn vps_u8_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            src1.base,
            src2.base,
            Self::kL256,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src2.base);
    }

    pub unsafe fn vps(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src2);
    }

    pub unsafe fn vps_u8_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst.base,
            src1.base,
            src2,
            Self::kL256,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst.base, src2);
    }

    pub unsafe fn vps_u8_XMMRegister_XMMRegister_XMMRegister_u8(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        imm8: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst, src2);
        Self::emit(this, imm8);
    }

    pub unsafe fn vps_u8_YMMRegister_YMMRegister_YMMRegister_u8(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        imm8: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            src1.base,
            src2.base,
            Self::kL256,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src2.base);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpd(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src2);
    }

    pub unsafe fn vpd_XMMRegister(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst, src2);
    }

    pub unsafe fn vpd_u8_XMMRegister_YMMRegister_Operand(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            src1.base,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src2);
    }

    pub unsafe fn vpd_u8_XMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            src1.base,
            src2.base,
            Self::kL256,
            Self::k66,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst, src2.base);
    }

    pub unsafe fn vpd_u8_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst.base,
            src1.base,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst.base, src2);
    }

    pub unsafe fn vpd_u8_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            src1.base,
            src2.base,
            Self::kL256,
            Self::k66,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src2.base);
    }

    /// F16C Instructions.
    pub unsafe fn vcvtph2ps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            xmm0,
            src,
            Self::kLIG,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
        Self::emit(this, 0x13);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn vcvtph2ps_YMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst.base,
            ymm0.base,
            src,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
        Self::emit(this, 0x13);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src);
    }

    pub unsafe fn vcvtps2ph_YMMRegister(this: *mut Self, dst: XMMRegister, src: YMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            src.base,
            xmm0,
            dst,
            Self::kL256,
            Self::k66,
            Self::k0F3A,
            Self::kW0,
        );
        Self::emit(this, 0x1D);
        Self::emit_sse_operand_XMMRegister(this, src.base, dst);
        Self::emit(this, imm8);
    }

    pub unsafe fn vcvtps2ph(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            src,
            ymm0.base,
            dst,
            Self::kLIG,
            Self::k66,
            Self::k0F3A,
            Self::kW0,
        );
        Self::emit(this, 0x1D);
        Self::emit_sse_operand_XMMRegister(this, src, dst);
        Self::emit(this, imm8);
    }

    pub unsafe fn vucomiss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            xmm0,
            src,
            Self::kLIG,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x2E);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn vucomiss(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            xmm0,
            src,
            Self::kLIG,
            Self::kNoPrefix,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0x2E);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn vpmovmskb(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            idst,
            xmm0,
            src,
            Self::kL128,
            Self::k66,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, 0xD7);
        Self::emit_sse_operand_XMMRegister(this, idst, src);
    }

    pub unsafe fn vss_XMMRegister(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_XMMRegister_VectorLengt(
            this,
            dst,
            src1,
            src2,
            Self::kLIG,
            Self::kF3,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst, src2);
    }

    pub unsafe fn vss(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_XMMRegister_XMMRegister_Operand_VectorLength_SI(
            this,
            dst,
            src1,
            src2,
            Self::kLIG,
            Self::kF3,
            Self::k0F,
            Self::kWIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src2);
    }

    /// Most BMI instructions are similar.
    pub unsafe fn bmi1q_Register(this: *mut Self, op: u8, reg: Register, vreg: Register, rm: Register) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_Register(this, reg, vreg, rm, Self::kLZ, Self::kNoPrefix, Self::k0F38, Self::kW1);
        Self::emit(this, op);
        Self::emit_modrm_Register(this, reg, rm);
    }

    pub unsafe fn bmi1q(this: *mut Self, op: u8, reg: Register, vreg: Register, rm: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, reg, vreg, rm, Self::kLZ, Self::kNoPrefix, Self::k0F38, Self::kW1);
        Self::emit(this, op);
        Self::emit_operand_Register(this, reg, rm);
    }

    pub unsafe fn bmi1l_Register(this: *mut Self, op: u8, reg: Register, vreg: Register, rm: Register) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_Register(this, reg, vreg, rm, Self::kLZ, Self::kNoPrefix, Self::k0F38, Self::kW0);
        Self::emit(this, op);
        Self::emit_modrm_Register(this, reg, rm);
    }

    pub unsafe fn bmi1l(this: *mut Self, op: u8, reg: Register, vreg: Register, rm: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, reg, vreg, rm, Self::kLZ, Self::kNoPrefix, Self::k0F38, Self::kW0);
        Self::emit(this, op);
        Self::emit_operand_Register(this, reg, rm);
    }

    pub unsafe fn tzcntq_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn tzcntq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn tzcntl_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn tzcntl(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn lzcntq_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn lzcntq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn lzcntl_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn lzcntl(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn popcntq_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xB8);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn popcntq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xB8);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn popcntl_Register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_Register_Register(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xB8);
        Self::emit_modrm_Register(this, dst, src);
    }

    pub unsafe fn popcntl(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_Register_Operand(this, dst, src, Self::kRex2Map1);
        Self::emit(this, 0xB8);
        Self::emit_operand_Register(this, dst, src);
    }

    pub unsafe fn bmi2q_Register(
        this: *mut Self,
        pp: Assembler_SIMDPrefix,
        op: u8,
        reg: Register,
        vreg: Register,
        rm: Register,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_Register(this, reg, vreg, rm, Self::kLZ, pp, Self::k0F38, Self::kW1);
        Self::emit(this, op);
        Self::emit_modrm_Register(this, reg, rm);
    }

    pub unsafe fn bmi2q(this: *mut Self, pp: Assembler_SIMDPrefix, op: u8, reg: Register, vreg: Register, rm: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, reg, vreg, rm, Self::kLZ, pp, Self::k0F38, Self::kW1);
        Self::emit(this, op);
        Self::emit_operand_Register(this, reg, rm);
    }

    pub unsafe fn bmi2l_Register(
        this: *mut Self,
        pp: Assembler_SIMDPrefix,
        op: u8,
        reg: Register,
        vreg: Register,
        rm: Register,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_Register(this, reg, vreg, rm, Self::kLZ, pp, Self::k0F38, Self::kW0);
        Self::emit(this, op);
        Self::emit_modrm_Register(this, reg, rm);
    }

    pub unsafe fn bmi2l(this: *mut Self, pp: Assembler_SIMDPrefix, op: u8, reg: Register, vreg: Register, rm: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, reg, vreg, rm, Self::kLZ, pp, Self::k0F38, Self::kW0);
        Self::emit(this, op);
        Self::emit_operand_Register(this, reg, rm);
    }

    pub unsafe fn rorxq_Register(this: *mut Self, dst: Register, src: Register, imm8: u8) {
        let vreg = RegisterBase::<Register>::internal_from_code_i8_468cf(0); // VEX.vvvv unused
        EnsureSpace::new(this);
        Self::emit_vex_prefix_Register(this, dst, vreg, src, Self::kLZ, Self::kF2, Self::k0F3A, Self::kW1);
        Self::emit(this, 0xF0);
        Self::emit_modrm_Register(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn rorxq(this: *mut Self, dst: Register, src: Operand, imm8: u8) {
        let vreg = RegisterBase::<Register>::internal_from_code_i8_468cf(0); // VEX.vvvv unused
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, dst, vreg, src, Self::kLZ, Self::kF2, Self::k0F3A, Self::kW1);
        Self::emit(this, 0xF0);
        Self::emit_operand_Register(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn rorxl_Register(this: *mut Self, dst: Register, src: Register, imm8: u8) {
        let vreg = RegisterBase::<Register>::internal_from_code_i8_468cf(0); // VEX.vvvv unused
        EnsureSpace::new(this);
        Self::emit_vex_prefix_Register(this, dst, vreg, src, Self::kLZ, Self::kF2, Self::k0F3A, Self::kW0);
        Self::emit(this, 0xF0);
        Self::emit_modrm_Register(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn rorxl(this: *mut Self, dst: Register, src: Operand, imm8: u8) {
        let vreg = RegisterBase::<Register>::internal_from_code_i8_468cf(0); // VEX.vvvv unused
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, dst, vreg, src, Self::kLZ, Self::kF2, Self::k0F3A, Self::kW0);
        Self::emit(this, 0xF0);
        Self::emit_operand_Register(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn pause(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit(this, 0x90);
    }

    pub unsafe fn movups_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn movups_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movups(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x11);
        Self::emit_sse_operand_XMMRegister_Operand(this, src, dst);
    }

    /// SSE instructions
    pub unsafe fn sse_instr_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, escape: u8, opcode: u8) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, escape);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn sse_instr(this: *mut Self, dst: XMMRegister, src: Operand, escape: u8, opcode: u8) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, escape);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    /// SSE instructions with prefix and SSE2 instructions
    pub unsafe fn sse2_instr_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        prefix: u8,
        escape: u8,
        opcode: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, escape);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn sse2_instr(this: *mut Self, dst: XMMRegister, src: Operand, prefix: u8, escape: u8, opcode: u8) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, escape);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    /// SSSE3
    pub unsafe fn ssse3_instr_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn ssse3_instr(
        this: *mut Self,
        dst: XMMRegister,
        src: Operand,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn sse4_instr_XMMRegister_Register_u8_u8_u8_u8_i8(
        this: *mut Self,
        dst: XMMRegister,
        src: Register,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
        imm8: i8,
    ) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_XMMRegister_Register(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister_Register(this, dst, src);
        Self::emit(this, imm8 as u8);
    }

    pub unsafe fn sse4_instr_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn sse4_instr(
        this: *mut Self,
        dst: XMMRegister,
        src: Operand,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    /// SSE4
    pub unsafe fn sse4_instr_Register_XMMRegister_u8_u8_u8_u8_i8(
        this: *mut Self,
        dst: Register,
        src: XMMRegister,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
        imm8: i8,
    ) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_XMMRegister_Register(this, src, dst);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister_Register(this, src, dst);
        Self::emit(this, imm8 as u8);
    }

    pub unsafe fn sse4_instr_Operand(
        this: *mut Self,
        dst: Operand,
        src: XMMRegister,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
        imm8: i8,
    ) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, src, dst);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister_Operand(this, src, dst);
        Self::emit(this, imm8 as u8);
    }

    /// SSE4.2
    pub unsafe fn sse4_2_instr_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src: XMMRegister,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn sse4_2_instr(
        this: *mut Self,
        dst: XMMRegister,
        src: Operand,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    /// SSE3
    pub unsafe fn lddqu(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xF0);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movddup_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x12);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn movddup(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x12);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
    }

    pub unsafe fn movshdup(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x16);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
    }

    pub unsafe fn psrldq(this: *mut Self, dst: XMMRegister, shift: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister(this, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x73);
        Self::emit_sse_operand(this, dst);
        Self::emit(this, shift);
    }

    pub unsafe fn pshufhw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
        Self::emit(this, shuffle);
    }

    pub unsafe fn pshufhw(this: *mut Self, dst: XMMRegister, src: Operand, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
        Self::emit(this, shuffle);
    }

    pub unsafe fn pshuflw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
        Self::emit(this, shuffle);
    }

    pub unsafe fn pshuflw(this: *mut Self, dst: XMMRegister, src: Operand, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
        Self::emit(this, shuffle);
    }

    pub unsafe fn pshufd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_XMMRegister(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_XMMRegister(this, dst, src);
        Self::emit(this, shuffle);
    }

    pub unsafe fn pshufd(this: *mut Self, dst: XMMRegister, src: Operand, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_XMMRegister_Operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_XMMRegister_Operand(this, dst, src);
        Self::emit(this, shuffle);
    }

    pub unsafe fn emit_sse_operand_XMMRegister_Operand(this: *mut Self, reg: XMMRegister, adr: Operand) {
        let ireg = RegisterBase::<Register>::internal_from_code_i8_468cf(reg.base.code());
        Self::emit_operand_Register(this, ireg, adr);
    }

    pub unsafe fn emit_sse_operand_Register_Operand(this: *mut Self, reg: Register, adr: Operand) {
        Self::emit_operand_Register(this, reg, adr);
    }

    /// The first argument is the reg field, the second argument is the r/m field.
    pub unsafe fn emit_sse_operand_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::emit(this, (0xC0 | (dst.low_bits() << 3) | src.low_bits()) as u8);
    }

    pub unsafe fn emit_sse_operand_XMMRegister_Register(this: *mut Self, dst: XMMRegister, src: Register) {
        Self::emit(this, (0xC0 | (dst.low_bits() << 3) | src.low_bits()) as u8);
    }

    pub unsafe fn emit_sse_operand_Register_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        Self::emit(this, (0xC0 | (dst.low_bits() << 3) | src.low_bits()) as u8);
    }

    pub unsafe fn emit_sse_operand(this: *mut Self, dst: XMMRegister) {
        Self::emit(this, (0xD8 | dst.low_bits()) as u8);
    }

    pub unsafe fn emit_sse_operand_XMMRegister_Operand_u8(
        this: *mut Self,
        reg: XMMRegister,
        mut adr: Operand,
        cd8_scale: u8,
    ) {
        if cd8_scale > 0 {
            adr = Operand::to_evex_cd8(&raw const adr, cd8_scale);
        }
        // The high register bits (for xmm8-31) are carried by the EVEX prefix; the
        // ModR/M reg field only encodes the low 3 bits.
        Self::emit_operand(this, reg.low_bits(), adr);
    }

    pub unsafe fn vinstr_evex(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        mask: Assembler_OpMask,
        z: Assembler_MaskingType,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_evex_prefix_XMMRegister(this, dst, src1, src2, Self::kL128, pp, m, w, mask, z);
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst, src2);
    }

    pub unsafe fn vinstr_evex_Operand(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        tuple_type: Assembler_TupleType,
        mask: Assembler_OpMask,
        z: Assembler_MaskingType,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_evex_prefix(this, dst, src1, src2, Self::kL128, pp, m, w, mask, z);
        Self::emit(this, op);
        let cd8_scale = Self::TupleTypeToN(tuple_type, w, /* vlen= */ 16);
        Self::emit_sse_operand_XMMRegister_Operand_u8(this, dst, src2, cd8_scale);
    }

    pub unsafe fn vinstr_evex_u8_YMMRegister_YMMRegister_YMMRegister_SIMDPref(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        mask: Assembler_OpMask,
        z: Assembler_MaskingType,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_evex_prefix_XMMRegister(this, dst.base, src1.base, src2.base, Self::kL256, pp, m, w, mask, z);
        Self::emit(this, op);
        Self::emit_sse_operand_XMMRegister(this, dst.base, src2.base);
    }

    pub unsafe fn vinstr_evex_u8_YMMRegister_YMMRegister_Operand_SIMDPrefix_L(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        pp: Assembler_SIMDPrefix,
        m: Assembler_LeadingOpcode,
        w: Assembler_VexW,
        tuple_type: Assembler_TupleType,
        mask: Assembler_OpMask,
        z: Assembler_MaskingType,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_evex_prefix(this, dst.base, src1.base, src2, Self::kL256, pp, m, w, mask, z);
        Self::emit(this, op);
        let cd8_scale = Self::TupleTypeToN(tuple_type, w, /* vlen= */ 32);
        Self::emit_sse_operand_XMMRegister_Operand_u8(this, dst.base, src2, cd8_scale);
    }

    /// vpsraq — imm8 (opcode 0x72 /4; dst goes in EVEX.vvvv)
    pub unsafe fn vpsraq_XMMRegister_XMMRegister_u8(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        // Opcode 0x72 /4: reg field carries the /4 extension (xmm4); the shift dst is
        // encoded in EVEX.vvvv, the source in ModR/M.rm.
        Self::vinstr_evex(
            this,
            0x72,
            xmm4,
            dst,
            src,
            Self::k66,
            Self::k0F,
            Self::kW1,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
        Self::emit(this, imm8);
    }

    pub unsafe fn vpsraq_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        Self::vinstr_evex_u8_YMMRegister_YMMRegister_YMMRegister_SIMDPref(
            this,
            0x72,
            ymm4,
            dst,
            src,
            Self::k66,
            Self::k0F,
            Self::kW1,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
        Self::emit(this, imm8);
    }

    pub unsafe fn vpsraq(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_evex_Operand(
            this,
            0x72,
            xmm4,
            dst,
            src,
            Self::k66,
            Self::k0F,
            Self::kW1,
            Self::kFull,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
        Self::emit(this, imm8);
    }

    /// Writes a single word of data in the code stream.
    /// Used for inline tables, e.g., jump-tables.
    pub unsafe fn db(this: *mut Self, data: u8) {
        EnsureSpace::new(this);
        Self::emit(this, data);
    }

    pub unsafe fn dd(this: *mut Self, data: u32) {
        EnsureSpace::new(this);
        Self::emitl(this, data);
    }

    pub unsafe fn dq(this: *mut Self, data: usize) {
        EnsureSpace::new(this);
        Self::emitq(this, data);
    }

    pub unsafe fn dq_Label_ptr(this: *mut Self, label: *mut Label) {
        EnsureSpace::new(this);
        if (*label).is_bound() {
            __Cr_deque_04573::<i32>::__Cr_push_back_T_c3cdb::<128>(
                &raw mut (*this).internal_reference_positions_,
                &mut AssemblerBase::pc_offset(this as *const AssemblerBase),
            );
            Self::emit_Immediate64(
                this,
                Immediate64::new_usize(
                    ((*this).base.buffer_start_ as usize).wrapping_add((*label).pos() as usize),
                    RelocInfo::INTERNAL_REFERENCE,
                ),
            );
        } else {
            Self::RecordRelocInfo(this, RelocInfo::INTERNAL_REFERENCE, 0);
            Self::emitl(this, 0); // Zero for the first 32bit marks it as 64bit absolute address.
            if (*label).is_linked() {
                Self::emitl(this, (*label).pos() as u32);
                Label::link_to(
                    label,
                    AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(size_of::<i32>() as i32),
                    Label::kFar,
                );
            } else {
                let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
                Self::emitl(this, current as u32);
                Label::link_to(label, current, Label::kFar);
            }
        }
    }

    pub unsafe fn WriteBuiltinJumpTableEntry(this: *mut Self, label: *mut Label, table_pos: i32) {
        EnsureSpace::new(this);
        rt::check!((*label).is_bound(), V8_Fatal, c"label->is_bound()");
        let value = (*label).pos().wrapping_sub(table_pos);
        Self::emitl(this, value as u32);
    }

    pub unsafe fn WriteBuiltinJumpTableInfos(this: *mut Self) -> i32 {
        if JumpTableInfoWriter::entry_count(&raw const (*this).builtin_jump_table_info_writer_) == 0 {
            return 0;
        }
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"V8_JUMP_TABLE_INFO_BOOL".as_ptr()))
    }

    // Relocation information implementations.

    /// record reloc info for current pc_
    pub unsafe fn RecordRelocInfo(this: *mut Self, rmode: RelocInfo_Mode, data: isize) {
        if !AssemblerBase::ShouldRecordRelocInfo(this as *const AssemblerBase, rmode) {
            return;
        }
        let rinfo = RelocInfo::new_isize((*this).base.pc_ as usize, rmode, data, kNullAddress);
        RelocInfoWriter::Write(&raw mut (*this).reloc_info_writer, &raw const rinfo);
    }
}

pub static RelocInfo_kApplyMask: rt::Const<i32> = rt::Const::new(37058);

impl RelocInfo {
    /// Is the pointer this relocation info refers to coded like a plain pointer
    /// or is it strange in some way (e.g. relative or patched into a series of
    /// instructions).
    pub unsafe fn IsCodedSpecially(this: *mut Self) -> bool {
        // The deserializer needs to know whether a pointer is specially coded.  Being
        // specially coded on x64 means that it is a relative 32 bit address, as used
        // by branch instructions.
        (1i32.wrapping_shl((*this).rmode_ as u32) & *RelocInfo_kApplyMask.p()) != 0
    }

    /// If true, the pointer this relocation info refers to is an entry in the
    /// constant pool, otherwise the pointer is embedded in the instruction stream.
    pub unsafe fn IsInConstantPool(this: *mut Self) -> bool { false }
}

impl Assembler {
    pub unsafe fn poppq(this: *mut Self, dst: Register) { rt::fatal!(V8_Fatal, c"unreachable code") }

    /// APX instructions
    pub unsafe fn pushpq(this: *mut Self, src: Register) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn push2q(this: *mut Self, src1: Register, src2: Register) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn push2pq(this: *mut Self, src1: Register, src2: Register) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn pop2q(this: *mut Self, dst1: Register, dst2: Register) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn pop2pq(this: *mut Self, dst1: Register, dst2: Register) { rt::fatal!(V8_Fatal, c"unreachable code") }

    /// Emit machine code for conditional instructions in APX
    pub unsafe fn ccmp_ctest_op_Register(
        this: *mut Self,
        op: u8,
        dst: Register,
        rm: Register,
        dcc: EnumSet<u8>,
        scc: Condition,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ccmp_ctest_op(
        this: *mut Self,
        op: u8,
        dst: Register,
        rm: Operand,
        dcc: EnumSet<u8>,
        scc: Condition,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn immediate_ccmp_op(
        this: *mut Self,
        subcode: u8,
        dst: Operand,
        src: Immediate,
        dcc: EnumSet<u8>,
        scc: Condition,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn immediate_ccmp_op_Register(
        this: *mut Self,
        subcode: u8,
        dst: Register,
        src: Immediate,
        dcc: EnumSet<u8>,
        scc: Condition,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn immediate_ctest_op(
        this: *mut Self,
        subcode: u8,
        dst: Operand,
        src: Immediate,
        dcc: EnumSet<u8>,
        scc: Condition,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn immediate_ctest_op_Register(
        this: *mut Self,
        subcode: u8,
        dst: Register,
        src: Immediate,
        dcc: EnumSet<u8>,
        scc: Condition,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn setzucc(this: *mut Self, cc: Condition, reg: Register) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn jmpabs(this: *mut Self, target: Immediate64) { rt::fatal!(V8_Fatal, c"unreachable code") }

    /// CMOVcc
    pub unsafe fn emit_cmov_Register(
        this: *mut Self,
        cc: Condition,
        ndd: Register,
        reg: Register,
        rm: Register,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn emit_cmov(this: *mut Self, cc: Condition, ndd: Register, reg: Register, rm: Operand, size: i32) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// CFCMOVcc
    pub unsafe fn emit_cfcmov_Condition_Register_Register_i32(
        this: *mut Self,
        cc: Condition,
        reg: Register,
        rm: Register,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn emit_cfcmov_Condition_Register_Operand_i32(
        this: *mut Self,
        cc: Condition,
        reg: Register,
        rm: Operand,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn emit_cfcmov(this: *mut Self, cc: Condition, rm: Operand, reg: Register, size: i32) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn emit_cfcmov_Condition_Register_Register_Register_i32(
        this: *mut Self,
        cc: Condition,
        ndd: Register,
        reg: Register,
        rm: Register,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn emit_cfcmov_Condition_Register_Register_Operand_i32(
        this: *mut Self,
        cc: Condition,
        ndd: Register,
        reg: Register,
        rm: Operand,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Emit NDD version machine code for one of the operations ADD, SUB, AND, OR
    /// XOR and IMUL. The encodings of these operations are all similar, differing
    /// just in the opcode or in the reg field of the ModR/M byte.
    /// Operate on operands/registers with pointer size, 32-bit or 64-bit size.
    pub unsafe fn ndd_arithmetic_op_Register(
        this: *mut Self,
        opcode: u8,
        dst: Register,
        reg: Register,
        rm_reg: Register,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ndd_arithmetic_op(this: *mut Self, opcode: u8, dst: Register, reg: Register, op: Operand, size: i32) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Operate on operands/registers with pointer size, 32-bit or 64-bit size.
    pub unsafe fn ndd_immediate_arithmetic_op_Register(
        this: *mut Self,
        subcode: u8,
        dst: Register,
        src1: Register,
        src2: Immediate,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ndd_immediate_arithmetic_op(
        this: *mut Self,
        subcode: u8,
        dst: Register,
        src1: Operand,
        src2: Immediate,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn emit_not_Register_Register_i32(this: *mut Self, dst: Register, src: Register, size: i32) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn emit_not_Register_Operand_i32(this: *mut Self, dst: Register, src: Operand, size: i32) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// APX NDD neg
    pub unsafe fn negl_Register_Register(this: *mut Self, dst: Register, src: Register) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn negl_Register_Operand(this: *mut Self, dst: Register, src: Operand) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn negq_Register_Register(this: *mut Self, dst: Register, src: Register) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn negq_Register_Operand(this: *mut Self, dst: Register, src: Operand) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Emit NDD version machine code for a shift operation.
    pub unsafe fn shift_Register_Register_Immediate_i32_i32(
        this: *mut Self,
        dst: Register,
        src: Register,
        shift_amount: Immediate,
        subcode: i32,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn shift_Register_Operand_Immediate_i32_i32(
        this: *mut Self,
        dst: Register,
        src: Operand,
        shift_amount: Immediate,
        subcode: i32,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn shift_Register_Register_i32_i32(
        this: *mut Self,
        dst: Register,
        src: Register,
        subcode: i32,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn shift_Register_Operand_i32_i32(
        this: *mut Self,
        dst: Register,
        src: Operand,
        subcode: i32,
        size: i32,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[inline]
pub unsafe fn UseApxSetzucc() -> bool { false }

#[inline]
pub unsafe fn UseApxCmovcc() -> bool { false }

#[inline]
pub unsafe fn UseApxCcmp() -> bool { false }

#[inline]
pub unsafe fn UseAvx10_1() -> bool { false }

pub type Condition = i32;
pub const overflow: Condition = 0;
pub const no_overflow: Condition = 1;
pub const below: Condition = 2;
pub const above_equal: Condition = 3;
pub const equal: Condition = 4;
pub const not_equal: Condition = 5;
pub const below_equal: Condition = 6;
pub const above: Condition = 7;
pub const negative: Condition = 8;
pub const positive: Condition = 9;
pub const parity_even: Condition = 10;
pub const parity_odd: Condition = 11;
pub const less: Condition = 12;
pub const greater_equal: Condition = 13;
pub const less_equal: Condition = 14;
pub const greater: Condition = 15;
/// aliases
pub const carry: Condition = below;
pub const not_carry: Condition = above_equal;
pub const zero: Condition = equal;
pub const not_zero: Condition = not_equal;
pub const sign: Condition = negative;
pub const not_sign: Condition = positive;
/// Unified cross-platform condition names/aliases.
pub const kEqual: Condition = equal;
pub const kNotEqual: Condition = not_equal;
pub const kLessThan: Condition = less;
pub const kGreaterThan: Condition = greater;
pub const kLessThanEqual: Condition = less_equal;
pub const kGreaterThanEqual: Condition = greater_equal;
pub const kUnsignedLessThan: Condition = below;
pub const kUnsignedGreaterThan: Condition = above;
pub const kUnsignedLessThanEqual: Condition = below_equal;
pub const kUnsignedGreaterThanEqual: Condition = above_equal;
pub const kOverflow: Condition = overflow;
pub const kNoOverflow: Condition = no_overflow;
pub const kZero: Condition = equal;
pub const kNotZero: Condition = not_equal;

/// Returns the equivalent of !cc.
#[inline]
pub unsafe fn NegateCondition(cc: Condition) -> Condition { cc ^ 1 }

pub type RoundingMode = u32;
pub const kRoundToNearest: RoundingMode = 0;
pub const kRoundDown: RoundingMode = 1;
pub const kRoundUp: RoundingMode = 2;
pub const kRoundToZero: RoundingMode = 3;

pub type OszcBit = u8;
pub mod oszc_bit {
    pub const kCF: u8 = 0;
    pub const kZF: u8 = 1;
    pub const kSF: u8 = 2;
    pub const kOF: u8 = 3;
}

// -----------------------------------------------------------------------------
// Machine instruction Immediates

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Immediate {
    pub value_: i32,
    pub rmode_: RelocInfo_Mode,
}

impl Immediate {
    #[inline]
    pub unsafe fn new(value: i32) -> Self { Self { value_: value, rmode_: RelocInfo::NO_INFO } }

    #[inline]
    pub unsafe fn new_Mode(value: i32, rmode: RelocInfo_Mode) -> Self { Self { value_: value, rmode_: rmode } }

    #[inline]
    pub unsafe fn new_Tagged_Smi(value: Tagged_Smi) -> Self {
        Self { value_: value.base.ptr() as i32, rmode_: RelocInfo::NO_INFO }
    }

    #[inline]
    pub unsafe fn value(self) -> i32 { self.value_ }

    #[inline]
    pub unsafe fn rmode(self) -> RelocInfo_Mode { self.rmode_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Immediate64 {
    pub value_: isize,
    pub rmode_: RelocInfo_Mode,
}

impl Immediate64 {
    #[inline]
    pub unsafe fn new(value: isize) -> Self { Self { value_: value, rmode_: RelocInfo::NO_INFO } }

    #[inline]
    pub unsafe fn new_Mode(value: isize, rmode: RelocInfo_Mode) -> Self { Self { value_: value, rmode_: rmode } }

    #[inline]
    pub unsafe fn new_usize(value: usize, rmode: RelocInfo_Mode) -> Self {
        Self { value_: value as isize, rmode_: rmode }
    }
}

// -----------------------------------------------------------------------------
// Machine instruction Operands

pub type ScaleFactor = i8;
pub const times_1: ScaleFactor = 0;
pub const times_2: ScaleFactor = 1;
pub const times_4: ScaleFactor = 2;
pub const times_8: ScaleFactor = 3;
pub const times_int_size: ScaleFactor = times_4;
pub const times_half_system_pointer_size: ScaleFactor = times_4;
pub const times_system_pointer_size: ScaleFactor = times_8;
pub const times_tagged_size: ScaleFactor = if kTaggedSize == 8 { times_8 } else { times_4 };
pub const times_external_pointer_size: ScaleFactor = times_4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operand {
    pub memory_: Operand_MemoryOperand,
}

impl Operand {
    #[inline(always)]
    pub unsafe fn label_(&self) -> *mut Operand_LabelOperand { &raw const *self as *mut Operand_LabelOperand }
}
const _: () =
    assert!(offset_of!(Operand_LabelOperand, is_label_operand) == offset_of!(Operand_MemoryOperand, is_label_operand));
const _: () = assert!(offset_of!(Operand_LabelOperand, rex) == offset_of!(Operand_MemoryOperand, rex));
const _: () = assert!(
    size_of::<usize>() == kSystemPointerSize as usize,
    "Length must have native word size to avoid spurious reloads after writing it."
);
const _: () = assert!(
    offset_of!(Operand_MemoryOperand, len) % kSystemPointerSize as usize == 0,
    "Length must be aligned for fast access."
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operand_LabelOperand {
    /// The first two fields are shared in {LabelOperand} and {MemoryOperand},
    /// but cannot be pulled out of the union, because otherwise the compiler
    /// introduces additional padding between them and the union, increasing the
    /// size unnecessarily.
    pub is_label_operand: bool,
    /// REX prefix, always zero for label operands.
    pub rex: u8,
    /// Used for rip + offset + addend operands.
    pub addend: i8,
    pub label: *mut Label,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operand_MemoryOperand {
    pub is_label_operand: bool,
    /// REX prefix.
    /// |0|0|0|0|0|0|X3|B3| without APX_F;
    /// |0|0|X4|B4|0|0|X3|B3| if APX_F is enabled.
    pub rex: u8,
    /// Register (1 byte) + SIB (0 or 1 byte) + displacement (0, 1, or 4 byte).
    pub buf: [u8; 6],
    /// Number of bytes of buf in use.
    /// We must keep {len} and {buf} together for the compiler to elide the
    /// stack canary protection code.
    pub len: usize,
}

impl Operand {
    /// [base + disp/r]
    #[inline(always)]
    pub unsafe fn ctor_Register_i32(this: *mut Self, base: Register, disp: i32) {
        (*this).memory_ = Operand_MemoryOperand { is_label_operand: false, rex: 0, buf: [0, 0, 0, 0, 0, 0], len: 1 };
        // rsp/r12(/r20/r28 in APX_F) as base register always requires a SIB byte.
        if base.low_bits() == 4 {
            Self::set_sib(this, times_1, rsp, base);
        }
        // rbp/r13(/r21/r29 in APX_F) as base register without a displacement must
        // be done using mod = 01 with a displacement of 0.
        if disp == 0 && base.low_bits() != 5 {
            Self::set_modrm(this, 0, base);
        } else if is_int8(disp as isize) {
            Self::set_modrm(this, 1, base);
            Self::set_disp8(this, disp);
        } else {
            Self::set_modrm(this, 2, base);
            Self::set_disp32(this, disp);
        }
    }

    /// [base + index*scale + disp/r]
    #[inline(always)]
    pub unsafe fn ctor_Register_Register_ScaleFactor_i32(
        this: *mut Self,
        base: Register,
        index: Register,
        scale: ScaleFactor,
        disp: i32,
    ) {
        (*this).memory_ = Operand_MemoryOperand { is_label_operand: false, rex: 0, buf: [0, 0, 0, 0, 0, 0], len: 1 };
        Self::set_sib(this, scale, index, base);
        if disp == 0 && base.low_bits() != 5 {
            // This call to set_modrm doesn't overwrite the REX.B (or REX.X) bits
            // possibly set by set_sib.
            Self::set_modrm(this, 0, rsp);
        } else if is_int8(disp as isize) {
            Self::set_modrm(this, 1, rsp);
            Self::set_disp8(this, disp);
        } else {
            Self::set_modrm(this, 2, rsp);
            Self::set_disp32(this, disp);
        }
    }

    /// [index*scale + disp/r]
    #[inline(always)]
    pub unsafe fn ctor_Register_ScaleFactor_i32(this: *mut Self, index: Register, scale: ScaleFactor, disp: i32) {
        (*this).memory_ = Operand_MemoryOperand { is_label_operand: false, rex: 0, buf: [0, 0, 0, 0, 0, 0], len: 1 };
        // The encoding generated by this constructor is longer than the
        // {register, displacement} constructor above. Hence only use this if the
        // scale factor is >1.
        // We could dynamically check this and do what the other constructor does,
        // but that adds unnecessary checks to a very commonly used constructor in
        // the Assembler, which should be as fast as possible.
        Self::set_modrm(this, 0, rsp);
        Self::set_sib(this, scale, index, rbp);
        Self::set_disp32(this, disp);
    }

    /// [rip + disp/r]
    #[inline(always)]
    pub unsafe fn new(label: *mut Label, addend: i32) -> Self {
        let mut this = Self {
            memory_: Operand_MemoryOperand { is_label_operand: false, rex: 0, buf: [0, 0, 0, 0, 0, 0], len: 1 },
        };
        *this.label_() =
            Operand_LabelOperand { is_label_operand: true, rex: 0, addend: 0, label: std::ptr::null_mut::<Label>() };
        (*this.label_()).label = label;
        (*this.label_()).addend = addend as i8;
        this
    }

    #[inline(always)]
    pub unsafe fn is_label_operand(self) -> bool {
        // Since this field is in the common initial sequence of {label_} and
        // {memory_}, the access is valid regardless of the active union member.
        self.memory_.is_label_operand
    }

    #[inline(always)]
    pub unsafe fn rex(self) -> u8 {
        // Since both fields are in the common initial sequence of {label_} and
        // {memory_}, the access is valid regardless of the active union member.
        // Label operands always have a REX prefix of zero.
        self.memory_.rex
    }

    #[inline(always)]
    pub unsafe fn memory(this: *const Self) -> *const Operand_MemoryOperand { &raw const (*this).memory_ }

    #[inline(always)]
    pub unsafe fn label(this: *const Self) -> *const Operand_LabelOperand { (*this).label_() }

    /// Rewrite this memory operand's displacement into the EVEX compressed
    /// displacement form (disp8*N) when possible. {*this} should carry a raw
    /// (unscaled) displacement.
    ///
    /// In an EVEX-encoded instruction the 8-bit displacement is always multiplied
    /// by a scale factor N that is determined based on the vector length, the
    /// value of EVEX.b bit and the input element size of the instruction. Here N
    /// is passed in as {cd8_scale} (a power of two, in bytes).
    ///
    /// The compressed displacement (disp8*N) encoding can only represent a
    /// displacement that is a multiple of N and whose quotient disp/N fits in an
    /// int8. Displacements that don't qualify must use the 4-byte disp32 form,
    /// which EVEX does not scale.
    ///
    /// This returns an equivalent operand with either:
    ///   - mod=01 and the disp8 byte set to disp/N (compressing a disp32, or
    ///     re-scaling an already-present raw disp8), or
    ///   - mod=10 with an unscaled disp32 (when the value is too large or not a
    ///     multiple of N).
    /// Operands with no scalable displacement (no-displacement, register-direct,
    /// or RIP-relative) are returned unchanged.
    #[inline]
    pub unsafe fn to_evex_cd8(this: *const Self, cd8_scale: u8) -> Self {
        // N is 0 ("no scaling") or a power of two.
        // N == 0: no compressed-displacement scaling requested.
        if cd8_scale == 0 {
            return *this;
        }
        // RIP-relative (label) operands are mod==00/rm==101 disp32 — no disp8 form
        // exists, so CD8 scaling never applies. Leave unchanged and let
        // emit_operand emit the RIP-relative disp32.
        if (*this).is_label_operand() {
            return *this;
        }
        // mod==00: no displacement (or a no-base disp32 that cannot shrink without
        // changing meaning); mod==11: register-direct r/m.
        let mod_ = (((*this).memory_.buf[0] & 0xc0) as i32 >> 6) as u8;
        if mod_ == 0 || mod_ == 3 {
            return *this;
        }
        // Read the current (unscaled) displacement. mod==01 stores a raw disp8 in
        // the last byte; mod==10 stores a disp32 in the last four bytes.
        let is_disp8 = mod_ == 1;
        let disp: i32 = if is_disp8 {
            let disp8: i8 = ((&raw const (*this).memory_.buf as *const u8).add((*this).memory_.len).sub(1)
                as *const i8)
                .read_unaligned();
            disp8 as i32
        } else {
            ((&raw const (*this).memory_.buf as *const u8).add((*this).memory_.len).sub(4) as *const i32)
                .read_unaligned()
        };
        // disp is not a multiple of N, so it cannot be represented as disp8*N.
        if (disp & (cd8_scale as i32).wrapping_sub(1)) != 0 {
            if is_disp8 {
                // EVEX has no un-scaled 8-bit displacement: any mod==01 disp8 is
                // decoded as disp8*N. An operand built with a raw disp8 (the generic
                // Operand ctors are EVEX-unaware) would therefore be misinterpreted
                // here, so promote it to a disp32, which EVEX does not scale: switch
                // mod=01 -> mod=10, drop the disp8 byte and append the full 32-bit
                // value.
                let mut new_operand = *this;
                new_operand.memory_.buf[0] = (new_operand.memory_.buf[0] & 0x3f) | (2 << 6);
                new_operand.memory_.len = new_operand.memory_.len.wrapping_sub(1);
                Self::set_disp32(&raw mut new_operand, disp);
                return new_operand;
            }
            // Already an (unscaled) disp32 — nothing to do.
            return *this;
        }
        // disp is a multiple of N; the compressed byte is disp/N. If it doesn't fit
        // in an int8, keep the (unscaled) disp32 form.
        let cdisp8: i32 = rt::div(disp, cd8_scale as i32);
        if !is_int8(cdisp8 as isize) {
            return *this;
        }
        // Emit disp8*N: set mod=10 -> mod=01 and store disp/N in a single byte,
        // shrinking a disp32 by dropping its trailing 3 bytes.
        let mut new_operand = *this;
        new_operand.memory_.buf[0] = (new_operand.memory_.buf[0] & 0x3f) | (1 << 6);
        if !is_disp8 {
            new_operand.memory_.len = new_operand.memory_.len.wrapping_sub(3);
        }
        *(&raw mut new_operand.memory_.buf as *mut u8).add(new_operand.memory_.len.wrapping_sub(1)) = cdisp8 as u8;
        new_operand
    }

    #[inline(always)]
    pub unsafe fn set_modrm(this: *mut Self, mod_: i32, rm_reg: Register) {
        (*this).memory_.buf[0] = ((mod_ << 6) | rm_reg.low_bits()) as u8;
        // Set REX.B to the high bit of rm.code().
        (*this).memory_.rex |= rm_reg.high_bit() as u8;
    }

    #[inline(always)]
    pub unsafe fn set_sib(this: *mut Self, scale: ScaleFactor, index: Register, base: Register) {
        // Use SIB with no index register only for base rsp or r12(plus r20 or r28
        // if APX_F is enabled). Otherwise we would skip the SIB byte entirely.
        (*this).memory_.buf[1] = (((scale as i32) << 6) | (index.low_bits() << 3) | base.low_bits()) as u8;
        (*this).memory_.rex |= ((index.high_bit() << 1) | base.high_bit()) as u8;
        (*this).memory_.len = 2;
    }

    #[inline(always)]
    pub unsafe fn set_disp8(this: *mut Self, disp: i32) {
        *(&raw mut (*this).memory_.buf as *mut u8).add((*this).memory_.len) = disp as u8;
        (*this).memory_.len = (*this).memory_.len.wrapping_add(size_of::<i8>());
    }

    #[inline(always)]
    pub unsafe fn set_disp32(this: *mut Self, disp: i32) {
        let p = (&raw mut (*this).memory_.buf as *mut u8).add((*this).memory_.len) as usize;
        base_WriteUnalignedValue_usize_T_53_e5471::<i32>(p, disp);
        (*this).memory_.len = (*this).memory_.len.wrapping_add(size_of::<i32>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operand256 {
    pub base: Operand,
}

impl Operand256 {
    /// [base + index*scale + disp/r]
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, base: Register, index: Register, scale: ScaleFactor, disp: i32) {
        Operand::ctor_Register_Register_ScaleFactor_i32(this as *mut Operand, base, index, scale, disp);
    }
}

// Partial Constant Pool
// Different from complete constant pool (like arm does), partial constant pool
// only takes effects for shareable constants in order to reduce code size.
// Partial constant pool does not emit constant pool entries at the end of each
// code object. Instead, it keeps the first shareable constant inlined in the
// instructions and uses rip-relative memory loadings for the same constants in
// subsequent instructions. These rip-relative memory loadings will target at
// the position of the first inlined constant. For example:
//
//  REX.W movq r10,0x7f9f75a32c20   ; 10 bytes
//  …
//  REX.W movq r10,0x7f9f75a32c20   ; 10 bytes
//  …
//
// turns into
//
//  REX.W movq r10,0x7f9f75a32c20   ; 10 bytes
//  …
//  REX.W movq r10,[rip+0xffffff96] ; 7 bytes
//  …

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstPool {
    pub assm_: *mut Assembler,
    /// Values, pc offsets of entries.
    pub entries_: multimap_usize_i32,
}

impl ConstPool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { multimap_usize_i32::__Cr_dtor_3e8bb(&raw mut (*this).entries_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, assm: *mut Assembler) {
        (*this).assm_ = assm;
        multimap_usize_i32::ctor(&raw mut (*this).entries_);
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { multimap_usize_i32::empty(&raw const (*this).entries_) }

    /// Number of bytes taken up by the displacement of rip-relative addressing.
    /// 32-bit displacement.
    pub const kRipRelativeDispSize: i32 = 4;

    /// Distance between the address of the displacement in the rip-relative move
    /// instruction and the head address of the instruction.
    /// REX Opcode ModRM Displacement
    pub const kMoveRipRelativeDispOffset: i32 = 3;

    /// Distance between the address of the imm64 in the 'movq reg, imm64'
    /// instruction and the head address of the instruction.
    /// REX Opcode imm64
    pub const kMoveImm64Offset: i32 = 2;

    /// A mask for rip-relative move instruction.
    pub const kMoveRipRelativeMask: u32 = 0x00C7FFFB;

    /// The bits for a rip-relative move instruction after mask.
    pub const kMoveRipRelativeInstr: u32 = 0x00058B48;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assembler {
    pub base: AssemblerBase,
    /// code generation
    pub reloc_info_writer: RelocInfoWriter,
    /// Internal reference positions, required for (potential) patching in
    /// GrowBuffer(); contains only those internal references whose labels
    /// are already bound.
    pub internal_reference_positions_: __Cr_deque_04573<i32>,
    pub constpool_: ConstPool,
    pub builtin_jump_table_info_writer_: JumpTableInfoWriter,
}
const _: () = assert!(AssemblerBase::kMinimalBufferSize >= 2 * Assembler::kGap);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assembler_vtable {
    pub destroy: unsafe fn(*mut Assembler),
    pub delete: unsafe fn(*mut Assembler),
    pub AbortedCodeGeneration: unsafe fn(*mut Assembler),
    pub PatchInHeapNumberRequest: unsafe fn(*mut Assembler, usize, usize),
}

impl rt::Destroy for Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Assembler) { Assembler::dtor(this) }
}

pub static Assembler_VTABLE: rt::Const<(rt::VTable<Assembler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Assembler_vtable {
        destroy: Assembler::dtor,
        delete: |p0| unsafe {
            Assembler::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        AbortedCodeGeneration: |p0| unsafe { AssemblerBase::AbortedCodeGeneration(p0 as *mut AssemblerBase) },
        PatchInHeapNumberRequest: |p0, p1, p2| unsafe {
            Assembler::PatchInHeapNumberRequest(p0, p1, rt::same_bytes(p2))
        },
    },
},));

impl Assembler {
    /// We check before assembling an instruction that there is sufficient
    /// space to write an instruction and its relocation information.
    /// The relocation writer's position must be kGap bytes above the end of
    /// the generated instructions. This leaves enough space for the
    /// longest possible x64 instruction, 15 bytes, and the longest possible
    /// relocation information encoding, RelocInfoWriter::kMaxLength == 16.
    /// (There is a 15 byte limit on x64 instruction length that rules out some
    /// otherwise valid instructions.)
    /// This allows for a single, fast space check per instruction.
    pub const kGap: i32 = 32;

    /// For compatibility with assemblers that require a zone.
    #[inline]
    pub unsafe fn ctor_variant_Zone_ptr_AccountingAllocator_ptr_ref(
        this: *mut Self,
        p1: *const variant_Zone_ptr_AccountingAllocator_ptr,
        options: *const AssemblerOptions,
        mut buffer: unique_ptr_AssemblerBuffer,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Self::ctor(this, options, unique_ptr_AssemblerBuffer::new(&raw mut buffer));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Assembler_VTABLE.0.0.slots as *const rt::Table;
        JumpTableInfoWriter::dtor(&raw mut (*this).builtin_jump_table_info_writer_);
        ConstPool::dtor(&raw mut (*this).constpool_);
        __Cr_deque_04573::<i32>::__Cr_dtor_9932f::<128, 128>(&raw mut (*this).internal_reference_positions_);
        AssemblerBase::dtor(this as *mut AssemblerBase);
    }

    /// GetCode emits any pending (non-emitted) code and fills the descriptor desc.
    pub const kNoHandlerTable: i32 = 0;
}

pub static Assembler_kNoSafepointTable: rt::Const<*mut SafepointTableBuilderBase> =
    rt::Const::new(std::ptr::null_mut::<SafepointTableBuilderBase>());

impl Assembler {
    /// Distance between the address of the code target in the call instruction
    /// and the return address pushed on the stack.
    pub const kCallTargetAddressOffset: i32 = 4;

    /// Convenience wrapper for code without safepoint or handler tables.
    #[inline]
    pub unsafe fn GetCode_LocalIsolate_ptr_CodeDesc_ptr(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        desc: *mut CodeDesc,
    ) {
        Self::GetCode_LocalIsolate_ptr_CodeDesc_ptr_SafepointTableBui(
            this,
            isolate,
            desc,
            *Assembler_kNoSafepointTable.p(),
            Self::kNoHandlerTable,
        );
    }

    /// Number of bytes taken up by the branch target in the code.
    /// 32-bit displacement.
    pub const kSpecialTargetSize: i32 = 4;
}

/// VEX prefix encodings.
pub type Assembler_SIMDPrefix = u32;
impl Assembler {
    pub const kNoPrefix: Assembler_SIMDPrefix = 0;
    pub const k66: Assembler_SIMDPrefix = 1;
    pub const kF3: Assembler_SIMDPrefix = 2;
    pub const kF2: Assembler_SIMDPrefix = 3;
}

pub type Assembler_VectorLength = u32;
impl Assembler {
    pub const kL128: Assembler_VectorLength = 0;
    pub const kL256: Assembler_VectorLength = 4;
    pub const kLIG: Assembler_VectorLength = Self::kL128;
    pub const kLZ: Assembler_VectorLength = Self::kL128;
}

pub type Assembler_VexW = u32;
impl Assembler {
    pub const kW0: Assembler_VexW = 0;
    pub const kW1: Assembler_VexW = 0x80;
    pub const kWIG: Assembler_VexW = Self::kW0;
}

pub type Assembler_LeadingOpcode = u32;
impl Assembler {
    pub const k0F: Assembler_LeadingOpcode = 1;
    pub const k0F38: Assembler_LeadingOpcode = 2;
    pub const k0F3A: Assembler_LeadingOpcode = 3;
    /// EVEX only (FP16).
    pub const kMap5: Assembler_LeadingOpcode = 5;
    /// EVEX only (FP16).
    pub const kMap6: Assembler_LeadingOpcode = 6;
}

pub type Assembler_OpMask = u32;
impl Assembler {
    pub const k0: Assembler_OpMask = 0;
    pub const k1: Assembler_OpMask = 1;
    pub const k2: Assembler_OpMask = 2;
}

pub type Assembler_MaskingType = u32;
impl Assembler {
    pub const kMerging: Assembler_MaskingType = 0;
    pub const kZeroing: Assembler_MaskingType = 0x80;
}

pub type Assembler_TupleType = u32;
impl Assembler {
    pub const kFull: Assembler_TupleType = 0;
    pub const kFullMem: Assembler_TupleType = 1;
    pub const kMem128: Assembler_TupleType = 2;
    pub const kTuple1_Scalar_b: Assembler_TupleType = 3;
    pub const kTuple1_Scalar_w: Assembler_TupleType = 4;
    pub const kTuple1_Scalar: Assembler_TupleType = 5;
    pub const kTuple1_Fixed_32: Assembler_TupleType = 6;
    pub const kTuple1_Fixed_64: Assembler_TupleType = 7;
    pub const kTuple2: Assembler_TupleType = 8;
    pub const kHalf: Assembler_TupleType = 9;
    pub const kHalfMem: Assembler_TupleType = 10;
    pub const kQuarterMem: Assembler_TupleType = 11;
    pub const kMovddup: Assembler_TupleType = 12;
    pub const kNoValue: Assembler_TupleType = 13;
}

/// REX2 prefix encodings.
pub type Assembler_Rex2MapID = u32;
impl Assembler {
    pub const kRex2Map0: Assembler_Rex2MapID = 0;
    pub const kRex2Map1: Assembler_Rex2MapID = 0x80;

    #[inline]
    pub unsafe fn adcq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_adc_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn adcq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_adc(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn adcq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_adc_Register(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn addl_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_add_Immediate(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn addl_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_add(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn addl_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_add_Register_Immediate_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn addl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_add_Register_Operand_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn addl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_add_Register_Register_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn addq_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_add_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn addq_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_add(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn addq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_add_Register_Immediate_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn addq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_add_Register_Operand_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn addq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_add_Register_Register_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn aligned_cmpl_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_aligned_cmp_Immediate(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn aligned_cmpl_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_aligned_cmp(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn aligned_cmpl_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_aligned_cmp_Register_Immediate_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn aligned_cmpl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_aligned_cmp_Register_Operand_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn aligned_cmpl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_aligned_cmp_Register_Register_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn aligned_cmpq_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_aligned_cmp_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn aligned_cmpq_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_aligned_cmp(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn aligned_cmpq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_aligned_cmp_Register_Immediate_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn aligned_cmpq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_aligned_cmp_Register_Operand_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn aligned_cmpq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_aligned_cmp_Register_Register_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn aligned_testl_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_aligned_test_Immediate(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn aligned_testl_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_aligned_test(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn aligned_testl_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_aligned_test_Register_Immediate_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn aligned_testl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_aligned_test_Register_Operand_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn aligned_testl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_aligned_test_Register_Register_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn aligned_testq_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_aligned_test_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn aligned_testq_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_aligned_test(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn aligned_testq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_aligned_test_Register_Immediate_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn aligned_testq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_aligned_test_Register_Operand_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn aligned_testq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_aligned_test_Register_Register_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn andl_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_and_Operand(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn andl_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_and_Immediate(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn andl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_and(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn andl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_and_Register(this, ps, ps_2, kInt32Size);
    }

    pub unsafe fn andl_Register_Register_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::andl_Register_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn andq_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_and_Operand(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn andq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_and_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn andq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_and(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn andq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_and_Register(this, ps, ps_2, kInt64Size);
    }

    pub unsafe fn andq_Register_Register_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::andq_Register_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn cmp_tagged_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_cmp_Immediate(this, ps, ps_2, kTaggedSize);
    }

    #[inline]
    pub unsafe fn cmp_tagged_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_cmp(this, ps, ps_2, kTaggedSize);
    }

    #[inline]
    pub unsafe fn cmp_tagged_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_cmp_Register_Immediate_i32(this, ps, ps_2, kTaggedSize);
    }

    #[inline]
    pub unsafe fn cmp_tagged_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_cmp_Register_Operand_i32(this, ps, ps_2, kTaggedSize);
    }

    #[inline]
    pub unsafe fn cmp_tagged_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_cmp_Register_Register_i32(this, ps, ps_2, kTaggedSize);
    }

    #[inline]
    pub unsafe fn cmpl_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_cmp_Immediate(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn cmpl_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_cmp(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn cmpl_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_cmp_Register_Immediate_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn cmpl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_cmp_Register_Operand_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn cmpl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_cmp_Register_Register_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn cmpq_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_cmp_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn cmpq_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_cmp(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn cmpq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_cmp_Register_Immediate_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn cmpq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_cmp_Register_Operand_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn cmpq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_cmp_Register_Register_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn cmpxchgl_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_cmpxchg(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn cmpxchgq_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_cmpxchg(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn decl_Operand(this: *mut Self, ps: Operand) { Self::emit_dec(this, ps, kInt32Size); }

    #[inline]
    pub unsafe fn decl_Register(this: *mut Self, ps: Register) { Self::emit_dec_Register(this, ps, kInt32Size); }

    #[inline]
    pub unsafe fn decq_Register(this: *mut Self, ps: Register) { Self::emit_dec_Register(this, ps, kInt64Size); }

    #[inline]
    pub unsafe fn divl_Register(this: *mut Self, ps: Register) { Self::emit_div(this, ps, kInt32Size); }

    #[inline]
    pub unsafe fn divq_Register(this: *mut Self, ps: Register) { Self::emit_div(this, ps, kInt64Size); }

    #[inline]
    pub unsafe fn idivl_Register(this: *mut Self, ps: Register) { Self::emit_idiv(this, ps, kInt32Size); }

    #[inline]
    pub unsafe fn idivq_Register(this: *mut Self, ps: Register) { Self::emit_idiv(this, ps, kInt64Size); }

    #[inline]
    pub unsafe fn imull_Operand(this: *mut Self, ps: Operand) { Self::emit_imul(this, ps, kInt32Size); }

    #[inline]
    pub unsafe fn imull_Register_Operand_Immediate(this: *mut Self, ps: Register, ps_2: Operand, ps_3: Immediate) {
        Self::emit_imul_Register_Operand_Immediate_i32(this, ps, ps_2, ps_3, kInt32Size);
    }

    #[inline]
    pub unsafe fn imull_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_imul_Register_Operand_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn imull_Register_Register_Immediate(this: *mut Self, ps: Register, ps_2: Register, ps_3: Immediate) {
        Self::emit_imul_Register_Register_Immediate_i32(this, ps, ps_2, ps_3, kInt32Size);
    }

    #[inline]
    pub unsafe fn imull_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_imul_Register_Register_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn imull_Register(this: *mut Self, ps: Register) { Self::emit_imul_Register_i32(this, ps, kInt32Size); }

    #[inline]
    pub unsafe fn imulq_Operand(this: *mut Self, ps: Operand) { Self::emit_imul(this, ps, kInt64Size); }

    #[inline]
    pub unsafe fn imulq_Register_Operand_Immediate(this: *mut Self, ps: Register, ps_2: Operand, ps_3: Immediate) {
        Self::emit_imul_Register_Operand_Immediate_i32(this, ps, ps_2, ps_3, kInt64Size);
    }

    #[inline]
    pub unsafe fn imulq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_imul_Register_Operand_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn imulq_Register_Register_Immediate(this: *mut Self, ps: Register, ps_2: Register, ps_3: Immediate) {
        Self::emit_imul_Register_Register_Immediate_i32(this, ps, ps_2, ps_3, kInt64Size);
    }

    #[inline]
    pub unsafe fn imulq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_imul_Register_Register_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn imulq_Register(this: *mut Self, ps: Register) { Self::emit_imul_Register_i32(this, ps, kInt64Size); }

    #[inline]
    pub unsafe fn incl_Operand(this: *mut Self, ps: Operand) { Self::emit_inc(this, ps, kInt32Size); }

    #[inline]
    pub unsafe fn incl_Register(this: *mut Self, ps: Register) { Self::emit_inc_Register(this, ps, kInt32Size); }

    #[inline]
    pub unsafe fn incq_Operand(this: *mut Self, ps: Operand) { Self::emit_inc(this, ps, kInt64Size); }

    #[inline]
    pub unsafe fn incq_Register(this: *mut Self, ps: Register) { Self::emit_inc_Register(this, ps, kInt64Size); }

    #[inline]
    pub unsafe fn leal_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_lea(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn leaq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_lea(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn mov_tagged_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_mov_Register_Immediate_i32(this, ps, ps_2, kTaggedSize);
    }

    #[inline]
    pub unsafe fn mov_tagged_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_mov_Register_Operand_i32(this, ps, ps_2, kTaggedSize);
    }

    #[inline]
    pub unsafe fn mov_tagged_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_mov_Register_Register_i32(this, ps, ps_2, kTaggedSize);
    }

    #[inline]
    pub unsafe fn movl_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_mov_Immediate(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn movl_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_mov(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn movl_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_mov_Register_Immediate_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn movl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_mov_Register_Operand_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn movl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_mov_Register_Register_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn movq_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_mov_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn movq_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_mov(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn movq_Register_Immediate64(this: *mut Self, ps: Register, ps_2: Immediate64) {
        Self::emit_mov_Register_Immediate64_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn movq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_mov_Register_Immediate_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn movq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_mov_Register_Operand_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn movq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_mov_Register_Register_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn movzxbl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_movzxb(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn movzxbl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_movzxb_Register(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn movzxbq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_movzxb(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn movzxbq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_movzxb_Register(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn movzxwl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_movzxw(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn movzxwl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_movzxw_Register(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn movzxwq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_movzxw(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn movzxwq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_movzxw_Register(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn notl_Operand(this: *mut Self, ps: Operand) { Self::emit_not(this, ps, kInt32Size); }

    #[inline]
    pub unsafe fn notl_Register(this: *mut Self, ps: Register) { Self::emit_not_Register_i32(this, ps, kInt32Size); }

    #[inline]
    pub unsafe fn notq_Operand(this: *mut Self, ps: Operand) { Self::emit_not(this, ps, kInt64Size); }

    #[inline]
    pub unsafe fn notq_Register(this: *mut Self, ps: Register) { Self::emit_not_Register_i32(this, ps, kInt64Size); }

    #[inline]
    pub unsafe fn orl_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_or_Immediate(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn orl_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_or_Register_Immediate_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn orl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_or_Register_Operand_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn orl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_or_Register_Register_i32(this, ps, ps_2, kInt32Size);
    }

    pub unsafe fn orl_Register_Register_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::orl_Register_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn orq_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_or_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn orq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_or_Register_Immediate_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn orq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_or_Register_Operand_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn orq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_or_Register_Register_i32(this, ps, ps_2, kInt64Size);
    }

    pub unsafe fn orq_Register_Register_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::orq_Register_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn sbbl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_sbb_Register(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn sbbq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_sbb_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn sbbq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_sbb(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn sbbq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_sbb_Register(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn subl_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_sub_Immediate(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn subl_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_sub_Register_Immediate_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn subl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_sub_Register_Operand_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn subl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_sub_Register_Register_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn subq_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_sub_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn subq_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_sub(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn subq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_sub_Register_Immediate_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn subq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_sub_Register_Operand_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn subq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_sub_Register_Register_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn test_tagged_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_test_Register_Register_i32(this, ps, ps_2, kTaggedSize);
    }

    #[inline]
    pub unsafe fn testl_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_test_Immediate(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn testl_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_test(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn testl_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_test_Register_Immediate_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn testl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_test_Register_Operand_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn testl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_test_Register_Register_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn testq_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_test_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn testq_Operand_Register(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_test(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn testq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_test_Register_Immediate_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn testq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_test_Register_Operand_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn testq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_test_Register_Register_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn xchgl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_xchg(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn xchgq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_xchg(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn xchgq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_xchg_Register(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn xorl_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_xor_Immediate(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn xorl_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_xor_Register_Immediate_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn xorl_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_xor_Register_Operand_i32(this, ps, ps_2, kInt32Size);
    }

    #[inline]
    pub unsafe fn xorl_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_xor_Register_Register_i32(this, ps, ps_2, kInt32Size);
    }

    pub unsafe fn xorl_Register_Register_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::xorl_Register_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn xorq_Operand_Immediate(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_xor_Immediate(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn xorq_Register_Immediate(this: *mut Self, ps: Register, ps_2: Immediate) {
        Self::emit_xor_Register_Immediate_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn xorq_Register_Operand(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_xor_Register_Operand_i32(this, ps, ps_2, kInt64Size);
    }

    #[inline]
    pub unsafe fn xorq_Register_Register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_xor_Register_Register_i32(this, ps, ps_2, kInt64Size);
    }

    pub unsafe fn xorq_Register_Register_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::xorq_Register_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn cfcmovl_Register_Operand(this: *mut Self, cc: Condition, ndd: Register, p1: Register, p2: Operand) {
        Self::emit_cfcmov_Condition_Register_Register_Operand_i32(this, cc, ndd, p1, p2, kInt32Size);
    }

    #[inline]
    pub unsafe fn cfcmovl_Register_Register(this: *mut Self, cc: Condition, ndd: Register, p1: Register, p2: Register) {
        Self::emit_cfcmov_Condition_Register_Register_Register_i32(this, cc, ndd, p1, p2, kInt32Size);
    }

    #[inline]
    pub unsafe fn cfcmovq_Register_Operand(this: *mut Self, cc: Condition, ndd: Register, p1: Register, p2: Operand) {
        Self::emit_cfcmov_Condition_Register_Register_Operand_i32(this, cc, ndd, p1, p2, kInt64Size);
    }

    #[inline]
    pub unsafe fn cfcmovq_Register_Register(this: *mut Self, cc: Condition, ndd: Register, p1: Register, p2: Register) {
        Self::emit_cfcmov_Condition_Register_Register_Register_i32(this, cc, ndd, p1, p2, kInt64Size);
    }

    #[inline]
    pub unsafe fn SwitchTargetAlign(this: *mut Self) { Self::CodeTargetAlign(this); }

    /// Loads a 64-bit immediate into a register, potentially using the constant
    /// pool.
    #[inline]
    pub unsafe fn movq(this: *mut Self, dst: Register, value: isize) {
        Self::movq_Register_Immediate64(this, dst, Immediate64::new(value));
    }

    #[inline]
    pub unsafe fn movq_usize(this: *mut Self, dst: Register, value: usize) {
        Self::movq_Register_Immediate64(this, dst, Immediate64::new(value as isize));
    }

    #[inline]
    pub unsafe fn cmpb_Register_Immediate(this: *mut Self, dst: Register, src: Immediate) {
        Self::immediate_arithmetic_op_8_Register(this, 7, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_Register_Immediate(this: *mut Self, dst: Register, src: Immediate) {
        // /* cmp */ 4 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 10;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::cmpb_Register_Immediate(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpb_Register_Register(this: *mut Self, dst: Register, src: Register) {
        Self::arithmetic_op_8_Register(this, 0x3A, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_Register_Register(this: *mut Self, dst: Register, src: Register) {
        // /* cmp */ 3 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 9;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::cmpb_Register_Register(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpb_Register_Operand(this: *mut Self, dst: Register, src: Operand) {
        Self::arithmetic_op_8(this, 0x3A, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_Register_Operand(this: *mut Self, dst: Register, src: Operand) {
        // /* cmp */ 8 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 14;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::cmpb_Register_Operand(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpb(this: *mut Self, dst: Operand, src: Register) { Self::arithmetic_op_8(this, 0x38, src, dst); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb(this: *mut Self, dst: Operand, src: Register) {
        // /* cmp */ 8 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 14;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::cmpb(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpb_Immediate(this: *mut Self, dst: Operand, src: Immediate) {
        Self::immediate_arithmetic_op_8(this, 7, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_Immediate(this: *mut Self, dst: Operand, src: Immediate) {
        // cmp can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::cmpb_Immediate(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_Immediate(this: *mut Self, dst: Operand, src: Immediate) {
        Self::immediate_arithmetic_op_16(this, 7, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_Immediate(this: *mut Self, dst: Operand, src: Immediate) {
        // cmp can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::cmpw_Immediate(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_Register_Immediate(this: *mut Self, dst: Register, src: Immediate) {
        Self::immediate_arithmetic_op_16_Register(this, 7, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_Register_Immediate(this: *mut Self, dst: Register, src: Immediate) {
        // /* cmp */ 6 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 12;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::cmpw_Register_Immediate(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_Register_Operand(this: *mut Self, dst: Register, src: Operand) {
        Self::arithmetic_op_16(this, 0x3B, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_Register_Operand(this: *mut Self, dst: Register, src: Operand) {
        // /* cmp */ 9 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 15;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::cmpw_Register_Operand(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_Register_Register(this: *mut Self, dst: Register, src: Register) {
        Self::arithmetic_op_16_Register(this, 0x3B, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_Register_Register(this: *mut Self, dst: Register, src: Register) {
        // /* cmp */ 4 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 10;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::cmpw_Register_Register(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpw(this: *mut Self, dst: Operand, src: Register) { Self::arithmetic_op_16(this, 0x39, src, dst); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw(this: *mut Self, dst: Operand, src: Register) {
        // /* cmp */ 9 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 15;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::cmpw(this, dst, src);
    }

    #[inline]
    pub unsafe fn testb_Register_Operand(this: *mut Self, reg: Register, op: Operand) { Self::testb(this, op, reg); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_Register_Operand(this: *mut Self, reg: Register, op: Operand) {
        Self::aligned_testb(this, op, reg);
    }

    #[inline]
    pub unsafe fn testw_Register_Operand(this: *mut Self, reg: Register, op: Operand) { Self::testw(this, op, reg); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_Register_Operand(this: *mut Self, reg: Register, op: Operand) {
        Self::aligned_testw(this, op, reg);
    }

    #[inline]
    pub unsafe fn andb(this: *mut Self, dst: Register, src: Immediate) {
        Self::immediate_arithmetic_op_8_Register(this, 4, dst, src);
    }

    #[inline]
    pub unsafe fn rclq(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 2, kInt64Size);
    }

    #[inline]
    pub unsafe fn rcrq(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 3, kInt64Size);
    }

    #[inline]
    pub unsafe fn roll(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_Immediate(this, dst, imm8, 0, kInt32Size);
    }

    #[inline]
    pub unsafe fn roll_Register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 0, kInt32Size);
    }

    #[inline]
    pub unsafe fn roll_cl(this: *mut Self, dst: Operand) { Self::shift(this, dst, 0, kInt32Size); }

    #[inline]
    pub unsafe fn roll_cl_Register(this: *mut Self, dst: Register) {
        Self::shift_Register_i32_i32(this, dst, 0, kInt32Size);
    }

    #[inline]
    pub unsafe fn rolq(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_Immediate(this, dst, imm8, 0, kInt64Size);
    }

    #[inline]
    pub unsafe fn rolq_Register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 0, kInt64Size);
    }

    #[inline]
    pub unsafe fn rolq_cl(this: *mut Self, dst: Operand) { Self::shift(this, dst, 0, kInt64Size); }

    #[inline]
    pub unsafe fn rolq_cl_Register(this: *mut Self, dst: Register) {
        Self::shift_Register_i32_i32(this, dst, 0, kInt64Size);
    }

    pub unsafe fn rolq_cl_plain(p0: *mut Self, p1: u8) { Self::rolq_cl_Register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn rorl(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_Immediate(this, dst, imm8, 1, kInt32Size);
    }

    #[inline]
    pub unsafe fn rorl_Register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 1, kInt32Size);
    }

    #[inline]
    pub unsafe fn rorl_cl(this: *mut Self, dst: Operand) { Self::shift(this, dst, 1, kInt32Size); }

    #[inline]
    pub unsafe fn rorl_cl_Register(this: *mut Self, dst: Register) {
        Self::shift_Register_i32_i32(this, dst, 1, kInt32Size);
    }

    #[inline]
    pub unsafe fn rorq(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_Immediate(this, dst, imm8, 1, kInt64Size);
    }

    #[inline]
    pub unsafe fn rorq_Register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 1, kInt64Size);
    }

    #[inline]
    pub unsafe fn rorq_cl(this: *mut Self, dst: Operand) { Self::shift(this, dst, 1, kInt64Size); }

    #[inline]
    pub unsafe fn rorq_cl_Register(this: *mut Self, dst: Register) {
        Self::shift_Register_i32_i32(this, dst, 1, kInt64Size);
    }

    pub unsafe fn rorq_cl_plain(p0: *mut Self, p1: u8) { Self::rorq_cl_Register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn sarl(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_Immediate(this, dst, imm8, 7, kInt32Size);
    }

    #[inline]
    pub unsafe fn sarl_Register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 7, kInt32Size);
    }

    #[inline]
    pub unsafe fn sarl_cl(this: *mut Self, dst: Operand) { Self::shift(this, dst, 7, kInt32Size); }

    #[inline]
    pub unsafe fn sarl_cl_Register(this: *mut Self, dst: Register) {
        Self::shift_Register_i32_i32(this, dst, 7, kInt32Size);
    }

    pub unsafe fn sarl_cl_plain(p0: *mut Self, p1: u8) { Self::sarl_cl_Register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn sarq(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_Immediate(this, dst, imm8, 7, kInt64Size);
    }

    #[inline]
    pub unsafe fn sarq_Register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 7, kInt64Size);
    }

    #[inline]
    pub unsafe fn sarq_cl(this: *mut Self, dst: Operand) { Self::shift(this, dst, 7, kInt64Size); }

    #[inline]
    pub unsafe fn sarq_cl_Register(this: *mut Self, dst: Register) {
        Self::shift_Register_i32_i32(this, dst, 7, kInt64Size);
    }

    pub unsafe fn sarq_cl_plain(p0: *mut Self, p1: u8) { Self::sarq_cl_Register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shll(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_Immediate(this, dst, imm8, 4, kInt32Size);
    }

    #[inline]
    pub unsafe fn shll_Register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 4, kInt32Size);
    }

    #[inline]
    pub unsafe fn shll_cl(this: *mut Self, dst: Operand) { Self::shift(this, dst, 4, kInt32Size); }

    #[inline]
    pub unsafe fn shll_cl_Register(this: *mut Self, dst: Register) {
        Self::shift_Register_i32_i32(this, dst, 4, kInt32Size);
    }

    pub unsafe fn shll_cl_plain(p0: *mut Self, p1: u8) { Self::shll_cl_Register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shlq(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_Immediate(this, dst, imm8, 4, kInt64Size);
    }

    #[inline]
    pub unsafe fn shlq_Register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 4, kInt64Size);
    }

    #[inline]
    pub unsafe fn shlq_cl(this: *mut Self, dst: Operand) { Self::shift(this, dst, 4, kInt64Size); }

    #[inline]
    pub unsafe fn shlq_cl_Register(this: *mut Self, dst: Register) {
        Self::shift_Register_i32_i32(this, dst, 4, kInt64Size);
    }

    pub unsafe fn shlq_cl_plain(p0: *mut Self, p1: u8) { Self::shlq_cl_Register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shrl(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_Immediate(this, dst, imm8, 5, kInt32Size);
    }

    #[inline]
    pub unsafe fn shrl_Register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 5, kInt32Size);
    }

    #[inline]
    pub unsafe fn shrl_cl(this: *mut Self, dst: Operand) { Self::shift(this, dst, 5, kInt32Size); }

    #[inline]
    pub unsafe fn shrl_cl_Register(this: *mut Self, dst: Register) {
        Self::shift_Register_i32_i32(this, dst, 5, kInt32Size);
    }

    pub unsafe fn shrl_cl_plain(p0: *mut Self, p1: u8) { Self::shrl_cl_Register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shrq(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_Immediate(this, dst, imm8, 5, kInt64Size);
    }

    #[inline]
    pub unsafe fn shrq_Register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_Register_Immediate_i32_i32(this, dst, imm8, 5, kInt64Size);
    }

    #[inline]
    pub unsafe fn shrq_cl(this: *mut Self, dst: Operand) { Self::shift(this, dst, 5, kInt64Size); }

    #[inline]
    pub unsafe fn shrq_cl_Register(this: *mut Self, dst: Register) {
        Self::shift_Register_i32_i32(this, dst, 5, kInt64Size);
    }

    pub unsafe fn shrq_cl_plain(p0: *mut Self, p1: u8) { Self::shrq_cl_Register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn subb(this: *mut Self, dst: Register, src: Immediate) {
        Self::immediate_arithmetic_op_8_Register(this, 5, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_Register_Register(this: *mut Self, dst: Register, src: Register) {
        // /* test */ 3 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 9;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::testb_Register_Register(this, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_Register_Immediate(this: *mut Self, reg: Register, mask: Immediate) {
        // /* test */ 4 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 10;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::testb_Register_Immediate(this, reg, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_Immediate(this: *mut Self, op: Operand, mask: Immediate) {
        // test can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::testb_Immediate(this, op, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb(this: *mut Self, op: Operand, reg: Register) {
        // /* test */ 8 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 14;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::testb(this, op, reg);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_Register_Register(this: *mut Self, dst: Register, src: Register) {
        // /* test */ 4 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 10;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::testw_Register_Register(this, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_Register_Immediate(this: *mut Self, reg: Register, mask: Immediate) {
        // /* test */ 6 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 12;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::testw_Register_Immediate(this, reg, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_Immediate(this: *mut Self, op: Operand, mask: Immediate) {
        // test can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::testw_Immediate(this, op, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw(this: *mut Self, op: Operand, reg: Register) {
        // /* test */ 9 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 15;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::testw(this, op, reg);
    }

    #[inline]
    pub unsafe fn vpermq(this: *mut Self, dst: YMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(this, 0, dst, ymm0, src, Self::k66, Self::k0F3A, Self::kW1, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpermq_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        Self::vinstr_YMMRegister_6be9(this, 0, dst, ymm0, src, Self::k66, Self::k0F3A, Self::kW1, AVX2);
        Self::emit(this, imm8);
    }

    /// Explicitly emit a near call / near jump. The displacement is relative to
    /// the next instructions (which starts at
    /// {pc_offset() + kIntraSegmentJmpInstrSize}).
    pub const kIntraSegmentJmpInstrSize: i32 = 5;

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_jmp(this: *mut Self, L: *mut Label, distance: Label_Distance) {
        let kInstLength: i32 = if distance == Label::kFar { 6 } else { 2 };
        Self::AlignForJCCErratum(this, kInstLength);
        Self::jmp_Label_ptr(this, L, distance);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_j(this: *mut Self, cc: Condition, L: *mut Label, distance: Label_Distance) {
        let kInstLength: i32 = if distance == Label::kFar { 6 } else { 2 };
        Self::AlignForJCCErratum(this, kInstLength);
        Self::j_Label_ptr(this, cc, L, distance);
    }

    /// Compressed-displacement (disp8*N) scale factor N in bytes, per Intel SDM
    /// Vol.2 §2.6.5, Tables 2-34..2-36. {vlen} is the vector length in bytes
    /// (16 for xmm/128-bit, 32 for ymm/256-bit). Broadcast (EVEX.b) is not yet
    /// supported. Most tuple types scale with the vector length; the rest are
    /// constant or depend on the element size selected by EVEX.W.
    #[inline]
    pub unsafe fn TupleTypeToN(tuple_type: Assembler_TupleType, w: Assembler_VexW, vlen: i32) -> u8 {
        // Element size for W-dependent tuples: 4 bytes (W0) or 8 bytes (W1).
        let elt: i32 = if w == Self::kW0 { 4 } else { 8 };
        match tuple_type {
            Self::kFull | Self::kFullMem => vlen as u8,
            Self::kHalf | Self::kHalfMem => (vlen / 2) as u8,
            Self::kQuarterMem => (vlen / 4) as u8,
            Self::kMem128 => 16,
            Self::kTuple1_Scalar_b => 1,
            Self::kTuple1_Scalar_w => 2,
            Self::kTuple1_Scalar => elt as u8,
            Self::kTuple1_Fixed_32 => 4,
            Self::kTuple1_Fixed_64 => 8,
            Self::kTuple2 => 2i32.wrapping_mul(elt) as u8,
            Self::kMovddup => (if vlen == 16 { 8i32 } else { vlen / 2 }) as u8,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn cvtdq2ps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5B);
    }

    #[inline]
    pub unsafe fn cvtdq2ps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x5B);
    }

    #[inline]
    pub unsafe fn cvtps2pd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtps2pd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn rcpps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x53);
    }

    #[inline]
    pub unsafe fn rcpps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x53);
    }

    #[inline]
    pub unsafe fn rsqrtps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x52);
    }

    #[inline]
    pub unsafe fn rsqrtps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x52);
    }

    #[inline]
    pub unsafe fn sqrtps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn addps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn addps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn andnps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x55);
    }

    #[inline]
    pub unsafe fn andnps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x55);
    }

    #[inline]
    pub unsafe fn andps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x54);
    }

    #[inline]
    pub unsafe fn andps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x54);
    }

    #[inline]
    pub unsafe fn divps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn divps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn maxps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn maxps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn minps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn minps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn mulps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn mulps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn orps(this: *mut Self, dst: XMMRegister, src: Operand) { Self::sse_instr(this, dst, src, 0x0F, 0x56); }

    #[inline]
    pub unsafe fn orps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x56);
    }

    #[inline]
    pub unsafe fn subps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn subps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn unpcklps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x14);
    }

    #[inline]
    pub unsafe fn unpcklps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x14);
    }

    #[inline]
    pub unsafe fn xorps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr(this, dst, src, 0x0F, 0x57);
    }

    #[inline]
    pub unsafe fn xorps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x57);
    }

    #[inline]
    pub unsafe fn addss(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn addss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF3, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn cvtss2sd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtss2sd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF3, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn divss(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn divss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF3, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn maxss(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn maxss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF3, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn minss(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn minss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF3, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn mulss(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn mulss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF3, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn sqrtss(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF3, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn subss(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn subss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF3, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn addpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn addpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn andnpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x55);
    }

    #[inline]
    pub unsafe fn andnpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x55);
    }

    #[inline]
    pub unsafe fn andpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x54);
    }

    #[inline]
    pub unsafe fn andpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x54);
    }

    #[inline]
    pub unsafe fn divpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn divpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn maxpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn maxpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn minpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn minpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn mulpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn mulpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn orpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x56);
    }

    #[inline]
    pub unsafe fn orpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x56);
    }

    #[inline]
    pub unsafe fn packssdw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x6B);
    }

    #[inline]
    pub unsafe fn packssdw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x6B);
    }

    #[inline]
    pub unsafe fn packsswb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x63);
    }

    #[inline]
    pub unsafe fn packsswb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x63);
    }

    #[inline]
    pub unsafe fn packuswb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x67);
    }

    #[inline]
    pub unsafe fn packuswb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x67);
    }

    #[inline]
    pub unsafe fn paddb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xFC);
    }

    #[inline]
    pub unsafe fn paddb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xFC);
    }

    #[inline]
    pub unsafe fn paddd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xFE);
    }

    #[inline]
    pub unsafe fn paddd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xFE);
    }

    #[inline]
    pub unsafe fn paddq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD4);
    }

    #[inline]
    pub unsafe fn paddq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xD4);
    }

    #[inline]
    pub unsafe fn paddsb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xEC);
    }

    #[inline]
    pub unsafe fn paddsb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xEC);
    }

    #[inline]
    pub unsafe fn paddsw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xED);
    }

    #[inline]
    pub unsafe fn paddsw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xED);
    }

    #[inline]
    pub unsafe fn paddusb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDC);
    }

    #[inline]
    pub unsafe fn paddusb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xDC);
    }

    #[inline]
    pub unsafe fn paddusw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDD);
    }

    #[inline]
    pub unsafe fn paddusw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xDD);
    }

    #[inline]
    pub unsafe fn paddw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xFD);
    }

    #[inline]
    pub unsafe fn paddw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xFD);
    }

    #[inline]
    pub unsafe fn pand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDB);
    }

    #[inline]
    pub unsafe fn pand_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xDB);
    }

    #[inline]
    pub unsafe fn pandn(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDF);
    }

    #[inline]
    pub unsafe fn pandn_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xDF);
    }

    #[inline]
    pub unsafe fn pavgb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE0);
    }

    #[inline]
    pub unsafe fn pavgb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xE0);
    }

    #[inline]
    pub unsafe fn pavgw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE3);
    }

    #[inline]
    pub unsafe fn pavgw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xE3);
    }

    #[inline]
    pub unsafe fn pcmpeqb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x74);
    }

    #[inline]
    pub unsafe fn pcmpeqb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x74);
    }

    #[inline]
    pub unsafe fn pcmpeqd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x76);
    }

    #[inline]
    pub unsafe fn pcmpeqd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x76);
    }

    #[inline]
    pub unsafe fn pcmpeqw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x75);
    }

    #[inline]
    pub unsafe fn pcmpeqw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x75);
    }

    #[inline]
    pub unsafe fn pcmpgtb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x64);
    }

    #[inline]
    pub unsafe fn pcmpgtb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x64);
    }

    #[inline]
    pub unsafe fn pcmpgtd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x66);
    }

    #[inline]
    pub unsafe fn pcmpgtd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x66);
    }

    #[inline]
    pub unsafe fn pcmpgtw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x65);
    }

    #[inline]
    pub unsafe fn pcmpgtw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x65);
    }

    #[inline]
    pub unsafe fn pmaddwd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF5);
    }

    #[inline]
    pub unsafe fn pmaddwd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xF5);
    }

    #[inline]
    pub unsafe fn pmaxsw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xEE);
    }

    #[inline]
    pub unsafe fn pmaxsw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xEE);
    }

    #[inline]
    pub unsafe fn pmaxub(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDE);
    }

    #[inline]
    pub unsafe fn pmaxub_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xDE);
    }

    #[inline]
    pub unsafe fn pminsw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xEA);
    }

    #[inline]
    pub unsafe fn pminsw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xEA);
    }

    #[inline]
    pub unsafe fn pminub(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDA);
    }

    #[inline]
    pub unsafe fn pminub_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xDA);
    }

    #[inline]
    pub unsafe fn pmulhuw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE4);
    }

    #[inline]
    pub unsafe fn pmulhuw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xE4);
    }

    #[inline]
    pub unsafe fn pmulhw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE5);
    }

    #[inline]
    pub unsafe fn pmulhw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xE5);
    }

    #[inline]
    pub unsafe fn pmullw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD5);
    }

    #[inline]
    pub unsafe fn pmullw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xD5);
    }

    #[inline]
    pub unsafe fn pmuludq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF4);
    }

    #[inline]
    pub unsafe fn pmuludq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xF4);
    }

    #[inline]
    pub unsafe fn por(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xEB);
    }

    #[inline]
    pub unsafe fn por_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xEB);
    }

    #[inline]
    pub unsafe fn pslld_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF2);
    }

    #[inline]
    pub unsafe fn pslld_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xF2);
    }

    #[inline]
    pub unsafe fn psllq_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF3);
    }

    #[inline]
    pub unsafe fn psllq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xF3);
    }

    #[inline]
    pub unsafe fn psllw_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF1);
    }

    #[inline]
    pub unsafe fn psllw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xF1);
    }

    #[inline]
    pub unsafe fn psrad_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE2);
    }

    #[inline]
    pub unsafe fn psrad_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xE2);
    }

    #[inline]
    pub unsafe fn psraw_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE1);
    }

    #[inline]
    pub unsafe fn psraw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xE1);
    }

    #[inline]
    pub unsafe fn psrld_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD2);
    }

    #[inline]
    pub unsafe fn psrld_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xD2);
    }

    #[inline]
    pub unsafe fn psrlq_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD3);
    }

    #[inline]
    pub unsafe fn psrlq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xD3);
    }

    #[inline]
    pub unsafe fn psrlw_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD1);
    }

    #[inline]
    pub unsafe fn psrlw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xD1);
    }

    #[inline]
    pub unsafe fn psubb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF8);
    }

    #[inline]
    pub unsafe fn psubb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xF8);
    }

    #[inline]
    pub unsafe fn psubd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xFA);
    }

    #[inline]
    pub unsafe fn psubd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xFA);
    }

    #[inline]
    pub unsafe fn psubq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xFB);
    }

    #[inline]
    pub unsafe fn psubq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xFB);
    }

    #[inline]
    pub unsafe fn psubsb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE8);
    }

    #[inline]
    pub unsafe fn psubsb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xE8);
    }

    #[inline]
    pub unsafe fn psubsw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE9);
    }

    #[inline]
    pub unsafe fn psubsw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xE9);
    }

    #[inline]
    pub unsafe fn psubusb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD8);
    }

    #[inline]
    pub unsafe fn psubusb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xD8);
    }

    #[inline]
    pub unsafe fn psubusw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD9);
    }

    #[inline]
    pub unsafe fn psubusw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xD9);
    }

    #[inline]
    pub unsafe fn psubw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF9);
    }

    #[inline]
    pub unsafe fn psubw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xF9);
    }

    #[inline]
    pub unsafe fn punpckhbw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x68);
    }

    #[inline]
    pub unsafe fn punpckhbw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x68);
    }

    #[inline]
    pub unsafe fn punpckhdq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x6A);
    }

    #[inline]
    pub unsafe fn punpckhdq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x6A);
    }

    #[inline]
    pub unsafe fn punpckhqdq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x6D);
    }

    #[inline]
    pub unsafe fn punpckhqdq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x6D);
    }

    #[inline]
    pub unsafe fn punpckhwd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x69);
    }

    #[inline]
    pub unsafe fn punpckhwd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x69);
    }

    #[inline]
    pub unsafe fn punpcklbw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x60);
    }

    #[inline]
    pub unsafe fn punpcklbw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x60);
    }

    #[inline]
    pub unsafe fn punpckldq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x62);
    }

    #[inline]
    pub unsafe fn punpckldq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x62);
    }

    #[inline]
    pub unsafe fn punpcklqdq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x6C);
    }

    #[inline]
    pub unsafe fn punpcklqdq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x6C);
    }

    #[inline]
    pub unsafe fn punpcklwd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x61);
    }

    #[inline]
    pub unsafe fn punpcklwd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x61);
    }

    #[inline]
    pub unsafe fn pxor(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xEF);
    }

    #[inline]
    pub unsafe fn pxor_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xEF);
    }

    #[inline]
    pub unsafe fn subpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn subpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn xorpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x57);
    }

    #[inline]
    pub unsafe fn xorpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x57);
    }

    #[inline]
    pub unsafe fn addsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn addsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF2, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn cvtsd2ss(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtsd2ss_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF2, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn divsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn divsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF2, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn maxsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn maxsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF2, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn minsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn minsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF2, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn mulsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn mulsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF2, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn sqrtsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF2, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn subsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn subsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0xF2, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn cvtpd2ps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtpd2ps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtps2dq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5B);
    }

    #[inline]
    pub unsafe fn cvtps2dq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x5B);
    }

    #[inline]
    pub unsafe fn cvttpd2dq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE6);
    }

    #[inline]
    pub unsafe fn cvttpd2dq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0xE6);
    }

    #[inline]
    pub unsafe fn sqrtpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn ucomisd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x2E);
    }

    #[inline]
    pub unsafe fn ucomisd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x2E);
    }

    #[inline]
    pub unsafe fn sse2_instr_u8(
        this: *mut Self,
        reg: XMMRegister,
        imm8: u8,
        prefix: u8,
        escape: u8,
        opcode: u8,
        extension: i32,
    ) {
        let ext_reg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(extension as i8);
        Self::sse2_instr_XMMRegister(this, ext_reg, reg, prefix, escape, opcode);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn pslld(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x72, 6);
    }

    #[inline]
    pub unsafe fn psllq(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x73, 6);
    }

    #[inline]
    pub unsafe fn psllw(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x71, 6);
    }

    #[inline]
    pub unsafe fn psrad(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x72, 4);
    }

    #[inline]
    pub unsafe fn psraw(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x71, 4);
    }

    #[inline]
    pub unsafe fn psrld(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x72, 2);
    }

    #[inline]
    pub unsafe fn psrlq(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x73, 2);
    }

    #[inline]
    pub unsafe fn psrlw(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x71, 2);
    }

    #[inline]
    pub unsafe fn vaddpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x58, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vaddpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x58, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vaddpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x58, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vandnpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x55, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vandnpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x55, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vandnpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x55, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vandpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x54, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vandpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x54, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vandpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x54, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vdivpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5E, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vdivpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5E, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vdivpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x5E, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vmaxpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5F, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vmaxpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5F, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vmaxpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x5F, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vminpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5D, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vminpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5D, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vminpd_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(this, 0x5D, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vminpd_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vinstr_YMMRegister_6be9(this, 0x5D, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vmulpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x59, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vmulpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x59, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vmulpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x59, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vorpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x56, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vorpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x56, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vorpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x56, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vsubpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5C, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vsubpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5C, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vsubpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x5C, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vxorpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x57, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vxorpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x57, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vxorpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x57, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpackssdw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x6B, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpackssdw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x6B, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpackssdw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x6B, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpacksswb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x63, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpacksswb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x63, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpacksswb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x63, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpackuswb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x67, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpackuswb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x67, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpackuswb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x67, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpaddb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xFC, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xFC, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xFC, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpaddd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xFE, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xFE, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xFE, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpaddq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xD4, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xD4, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddq_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xD4, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpaddsb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xEC, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddsb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xEC, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddsb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xEC, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpaddsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xED, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddsw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xED, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddsw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xED, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpaddusb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xDC, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddusb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xDC, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddusb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xDC, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpaddusw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xDD, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddusw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xDD, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddusw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xDD, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpaddw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xFD, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xFD, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpaddw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xFD, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xDB, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpand_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xDB, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpand_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xDB, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpandn(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xDF, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpandn_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xDF, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpandn_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xDF, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpavgb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xE0, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpavgb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xE0, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpavgb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xE0, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpavgw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xE3, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpavgw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xE3, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpavgw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xE3, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpcmpeqb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x74, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x74, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x74, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpcmpeqd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x76, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x76, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x76, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpcmpeqw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x75, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x75, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x75, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpcmpgtb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x64, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x64, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x64, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpcmpgtd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x66, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x66, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x66, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpcmpgtw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x65, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x65, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x65, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmaddwd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xF5, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaddwd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xF5, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaddwd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xF5, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmaxsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xEE, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xEE, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsw_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(
            this,
            0xEE,
            dst,
            src1,
            src2,
            Self::k66,
            Self::k0F,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmaxsw_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vinstr_YMMRegister_6be9(this, 0xEE, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmaxub(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xDE, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxub_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xDE, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxub_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xDE, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpminsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xEA, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminsw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xEA, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminsw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xEA, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpminub(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xDA, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminub_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xDA, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminub_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xDA, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmulhuw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xE4, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmulhuw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xE4, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmulhw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xE5, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmulhw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xE5, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmullw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xD5, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmullw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xD5, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmullw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xD5, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmuludq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xF4, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmuludq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xF4, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmuludq_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xF4, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpor(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xEB, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpor_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xEB, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpor_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xEB, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsubb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xF8, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xF8, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xF8, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsubd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xFA, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xFA, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xFA, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsubq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xFB, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xFB, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubq_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xFB, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsubsb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xE8, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubsb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xE8, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubsb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xE8, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsubsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xE9, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubsw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xE9, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubsw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xE9, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsubusb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xD8, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubusb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xD8, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubusb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xD8, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsubusw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xD9, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubusw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xD9, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubusw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xD9, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsubw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xF9, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xF9, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsubw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xF9, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpunpckhbw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x68, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhbw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x68, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhdq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x6A, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhdq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x6A, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhdq_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x6A, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpunpckhqdq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x6D, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhqdq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x6D, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhwd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x69, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhwd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x69, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklbw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x60, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklbw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x60, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklbw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x60, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpunpckldq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x62, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpckldq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x62, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpckldq_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x62, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpunpcklqdq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x6C, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklqdq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x6C, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklwd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x61, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklwd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x61, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpxor(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xEF, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpxor_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xEF, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpxor_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0xEF, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpslld_Operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xF2, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpslld_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xF2, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpslld_YMMRegister_YMMRegister_XMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: XMMRegister,
    ) {
        Self::vinstr_YMMRegister_dc23(this, 0xF2, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsllq_Operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xF3, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsllq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xF3, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsllq_YMMRegister_YMMRegister_XMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: XMMRegister,
    ) {
        Self::vinstr_YMMRegister_dc23(this, 0xF3, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsllw_Operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xF1, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsllw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xF1, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsllw_YMMRegister_YMMRegister_XMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: XMMRegister,
    ) {
        Self::vinstr_YMMRegister_dc23(this, 0xF1, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsrad_Operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xE2, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsrad_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xE2, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsrad_YMMRegister_YMMRegister_XMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: XMMRegister,
    ) {
        Self::vinstr_YMMRegister_dc23(this, 0xE2, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsraw_Operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xE1, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsraw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xE1, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsraw_YMMRegister_YMMRegister_XMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: XMMRegister,
    ) {
        Self::vinstr_YMMRegister_dc23(this, 0xE1, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsrld_Operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xD2, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsrld_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xD2, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsrld_YMMRegister_YMMRegister_XMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: XMMRegister,
    ) {
        Self::vinstr_YMMRegister_dc23(this, 0xD2, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsrlq_Operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xD3, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsrlq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xD3, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsrlq_YMMRegister_YMMRegister_XMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: XMMRegister,
    ) {
        Self::vinstr_YMMRegister_dc23(this, 0xD3, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsrlw_Operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0xD1, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsrlw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xD1, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsrlw_YMMRegister_YMMRegister_XMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: XMMRegister,
    ) {
        Self::vinstr_YMMRegister_dc23(this, 0xD1, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vcvtpd2ps(this: *mut Self, dst: XMMRegister, src: Operand) { Self::vpd(this, 0x5A, dst, xmm0, src); }

    #[inline]
    pub unsafe fn vcvtpd2ps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd_XMMRegister(this, 0x5A, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vcvtps2dq(this: *mut Self, dst: XMMRegister, src: Operand) { Self::vpd(this, 0x5B, dst, xmm0, src); }

    #[inline]
    pub unsafe fn vcvtps2dq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd_XMMRegister(this, 0x5B, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vcvttpd2dq(this: *mut Self, dst: XMMRegister, src: Operand) { Self::vpd(this, 0xE6, dst, xmm0, src); }

    #[inline]
    pub unsafe fn vcvttpd2dq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd_XMMRegister(this, 0xE6, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vsqrtpd(this: *mut Self, dst: XMMRegister, src: Operand) { Self::vpd(this, 0x51, dst, xmm0, src); }

    #[inline]
    pub unsafe fn vsqrtpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd_XMMRegister(this, 0x51, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vucomisd(this: *mut Self, dst: XMMRegister, src: Operand) { Self::vpd(this, 0x2E, dst, xmm0, src); }

    #[inline]
    pub unsafe fn vucomisd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd_XMMRegister(this, 0x2E, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vsqrtpd_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vpd_u8_YMMRegister_YMMRegister_Operand(this, 0x51, dst, ymm0, src);
    }

    #[inline]
    pub unsafe fn vsqrtpd_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vpd_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x51, dst, ymm0, src);
    }

    #[inline]
    pub unsafe fn vcvtpd2ps_Operand256(this: *mut Self, dst: XMMRegister, src: Operand256) {
        Self::vpd_u8_XMMRegister_YMMRegister_Operand(this, 0x5A, dst, ymm0, src.base);
    }

    #[inline]
    pub unsafe fn vcvtpd2ps_YMMRegister(this: *mut Self, dst: XMMRegister, src: YMMRegister) {
        Self::vpd_u8_XMMRegister_YMMRegister_YMMRegister(this, 0x5A, dst, ymm0, src);
    }

    #[inline]
    pub unsafe fn vcvtps2dq_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vpd_u8_YMMRegister_YMMRegister_Operand(this, 0x5B, dst, ymm0, src);
    }

    #[inline]
    pub unsafe fn vcvtps2dq_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vpd_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x5B, dst, ymm0, src);
    }

    #[inline]
    pub unsafe fn vcvttpd2dq_Operand256(this: *mut Self, dst: XMMRegister, src: Operand256) {
        Self::vpd_u8_XMMRegister_YMMRegister_Operand(this, 0xE6, dst, ymm0, src.base);
    }

    #[inline]
    pub unsafe fn vcvttpd2dq_YMMRegister(this: *mut Self, dst: XMMRegister, src: YMMRegister) {
        Self::vpd_u8_XMMRegister_YMMRegister_YMMRegister(this, 0xE6, dst, ymm0, src);
    }

    #[inline]
    pub unsafe fn phaddd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 2);
    }

    #[inline]
    pub unsafe fn phaddd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 2);
    }

    #[inline]
    pub unsafe fn phaddw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 1);
    }

    #[inline]
    pub unsafe fn phaddw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 1);
    }

    #[inline]
    pub unsafe fn pmaddubsw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 4);
    }

    #[inline]
    pub unsafe fn pmaddubsw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 4);
    }

    #[inline]
    pub unsafe fn pmulhrsw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x0B);
    }

    #[inline]
    pub unsafe fn pmulhrsw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x0B);
    }

    #[inline]
    pub unsafe fn pshufb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0);
    }

    #[inline]
    pub unsafe fn pshufb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0);
    }

    #[inline]
    pub unsafe fn psignb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 8);
    }

    #[inline]
    pub unsafe fn psignb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 8);
    }

    #[inline]
    pub unsafe fn psignd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x0A);
    }

    #[inline]
    pub unsafe fn psignd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x0A);
    }

    #[inline]
    pub unsafe fn psignw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 9);
    }

    #[inline]
    pub unsafe fn psignw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 9);
    }

    #[inline]
    pub unsafe fn pabsb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x1C);
    }

    #[inline]
    pub unsafe fn pabsb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x1C);
    }

    #[inline]
    pub unsafe fn pabsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x1E);
    }

    #[inline]
    pub unsafe fn pabsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x1E);
    }

    #[inline]
    pub unsafe fn pabsw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x1D);
    }

    #[inline]
    pub unsafe fn pabsw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x1D);
    }

    #[inline]
    pub unsafe fn packusdw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x2B);
    }

    #[inline]
    pub unsafe fn packusdw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x2B);
    }

    #[inline]
    pub unsafe fn pcmpeqq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x29);
    }

    #[inline]
    pub unsafe fn pcmpeqq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x29);
    }

    #[inline]
    pub unsafe fn pmaxsb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3C);
    }

    #[inline]
    pub unsafe fn pmaxsb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x3C);
    }

    #[inline]
    pub unsafe fn pmaxsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3D);
    }

    #[inline]
    pub unsafe fn pmaxsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x3D);
    }

    #[inline]
    pub unsafe fn pmaxud(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3F);
    }

    #[inline]
    pub unsafe fn pmaxud_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x3F);
    }

    #[inline]
    pub unsafe fn pmaxuw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3E);
    }

    #[inline]
    pub unsafe fn pmaxuw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x3E);
    }

    #[inline]
    pub unsafe fn pminsb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x38);
    }

    #[inline]
    pub unsafe fn pminsb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x38);
    }

    #[inline]
    pub unsafe fn pminsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x39);
    }

    #[inline]
    pub unsafe fn pminsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x39);
    }

    #[inline]
    pub unsafe fn pminud(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3B);
    }

    #[inline]
    pub unsafe fn pminud_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x3B);
    }

    #[inline]
    pub unsafe fn pminuw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3A);
    }

    #[inline]
    pub unsafe fn pminuw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x3A);
    }

    #[inline]
    pub unsafe fn pmuldq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x28);
    }

    #[inline]
    pub unsafe fn pmuldq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x28);
    }

    #[inline]
    pub unsafe fn pmulld(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x40);
    }

    #[inline]
    pub unsafe fn pmulld_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x40);
    }

    #[inline]
    pub unsafe fn pmovsxbw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x20);
    }

    #[inline]
    pub unsafe fn pmovsxbw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x20);
    }

    #[inline]
    pub unsafe fn pmovsxdq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x25);
    }

    #[inline]
    pub unsafe fn pmovsxdq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x25);
    }

    #[inline]
    pub unsafe fn pmovsxwd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x23);
    }

    #[inline]
    pub unsafe fn pmovsxwd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x23);
    }

    #[inline]
    pub unsafe fn pmovzxbd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x31);
    }

    #[inline]
    pub unsafe fn pmovzxbd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x31);
    }

    #[inline]
    pub unsafe fn pmovzxbw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x30);
    }

    #[inline]
    pub unsafe fn pmovzxbw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x30);
    }

    #[inline]
    pub unsafe fn pmovzxdq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x35);
    }

    #[inline]
    pub unsafe fn pmovzxdq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x35);
    }

    #[inline]
    pub unsafe fn pmovzxwd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x33);
    }

    #[inline]
    pub unsafe fn pmovzxwd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x33);
    }

    #[inline]
    pub unsafe fn ptest(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x17);
    }

    #[inline]
    pub unsafe fn ptest_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x17);
    }

    #[inline]
    pub unsafe fn pblendvb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x10);
    }

    #[inline]
    pub unsafe fn blendvps(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x14);
    }

    #[inline]
    pub unsafe fn blendvps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x14);
    }

    #[inline]
    pub unsafe fn blendvpd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x15);
    }

    #[inline]
    pub unsafe fn blendvpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x15);
    }

    #[inline]
    pub unsafe fn extractps(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_Operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x17, imm8 as i8);
    }

    #[inline]
    pub unsafe fn extractps_Register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_Register_XMMRegister_u8_u8_u8_u8_i8(this, dst, src, 0x66, 0x0F, 0x3A, 0x17, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrb(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_Operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x14, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrb_Register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_Register_XMMRegister_u8_u8_u8_u8_i8(this, dst, src, 0x66, 0x0F, 0x3A, 0x14, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrd(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_Operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x16, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrd_Register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_Register_XMMRegister_u8_u8_u8_u8_i8(this, dst, src, 0x66, 0x0F, 0x3A, 0x16, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrw(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_Operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x15, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrw_Register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_Register_XMMRegister_u8_u8_u8_u8_i8(this, dst, src, 0x66, 0x0F, 0x3A, 0x15, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pcmpgtq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_2_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x37);
    }

    #[inline]
    pub unsafe fn pcmpgtq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_2_instr_XMMRegister(this, dst, src, 0x66, 0x0F, 0x38, 0x37);
    }

    #[inline]
    pub unsafe fn vphaddd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 2, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vphaddd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 2, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vphaddw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 1, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vphaddw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 1, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vphaddw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(this, 1, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmaddubsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 4, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaddubsw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 4, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaddubsw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 4, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmulhrsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x0B, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmulhrsw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x0B, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmulhrsw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x0B, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpshufb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpshufb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpshufb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsignb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 8, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsignb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 8, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsignb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 8, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsignd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x0A, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsignd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x0A, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsignd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x0A, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpsignw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 9, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsignw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 9, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpsignw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 9, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpackusdw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x2B, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpackusdw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x2B, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpackusdw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x2B, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpcmpeqq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x29, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x29, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqq_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x29, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmaxsb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x3C, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x3C, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x3C, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmaxsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x3D, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x3D, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x3D, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmaxud(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x3F, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxud_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x3F, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxud_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x3F, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmaxuw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x3E, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxuw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x3E, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmaxuw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x3E, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpminsb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x38, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminsb_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x38, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminsb_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x38, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpminsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x39, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminsd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x39, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminsd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x39, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpminud(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x3B, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminud_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x3B, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminud_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(
            this,
            0x3B,
            dst,
            src1,
            src2,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpminud_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vinstr_YMMRegister_6be9(this, 0x3B, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpminuw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x3A, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminuw_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x3A, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpminuw_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x3A, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmuldq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x28, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmuldq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x28, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmuldq_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x28, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmulld(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x40, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmulld_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x40, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmulld_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x40, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpcmpgtq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x37, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtq_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x37, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtq_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x37, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpabsb(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x1C, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpabsb_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x1C, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpabsb_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(
            this,
            0x1C,
            dst,
            ymm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpabsb_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x1C, dst, ymm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpabsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x1E, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpabsd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x1E, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpabsd_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x1E, dst, ymm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpabsw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x1D, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpabsw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x1D, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpabsw_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x1D, dst, ymm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpblendvb(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        mask: XMMRegister,
    ) {
        Self::vinstr_XMMRegister(this, 0x4C, dst, src1, src2, Self::k66, Self::k0F3A, Self::kW0, AVX);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        Self::emit(this, (mask.base.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vpblendvb_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        mask: YMMRegister,
    ) {
        Self::vinstr_YMMRegister_6be9(this, 0x4C, dst, src1, src2, Self::k66, Self::k0F3A, Self::kW0, AVX2);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        Self::emit(this, (mask.base.base.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vblendvps(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        mask: XMMRegister,
    ) {
        Self::vinstr_XMMRegister(this, 0x4A, dst, src1, src2, Self::k66, Self::k0F3A, Self::kW0, AVX);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        Self::emit(this, (mask.base.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vblendvps_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        mask: YMMRegister,
    ) {
        Self::vinstr_YMMRegister_6be9(this, 0x4A, dst, src1, src2, Self::k66, Self::k0F3A, Self::kW0, AVX);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        Self::emit(this, (mask.base.base.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vblendvpd(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        mask: XMMRegister,
    ) {
        Self::vinstr_XMMRegister(this, 0x4B, dst, src1, src2, Self::k66, Self::k0F3A, Self::kW0, AVX);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        Self::emit(this, (mask.base.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vblendvpd_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        mask: YMMRegister,
    ) {
        Self::vinstr_YMMRegister_6be9(this, 0x4B, dst, src1, src2, Self::k66, Self::k0F3A, Self::kW0, AVX);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        Self::emit(this, (mask.base.base.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vpmovsxbw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x20, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxbw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x20, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxdq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x25, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxdq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x25, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxwd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x23, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxwd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x23, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x31, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x31, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x30, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x30, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxdq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x35, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxdq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x35, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxwd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x33, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxwd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x33, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vptest(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x17, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vptest_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x17, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxbw_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(
            this,
            0x20,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovsxbw_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_YMMRegister_2829(this, 0x20, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmovsxdq_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(
            this,
            0x25,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovsxdq_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_YMMRegister_2829(this, 0x25, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmovsxwd_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(
            this,
            0x23,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovsxwd_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_YMMRegister_2829(this, 0x23, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmovzxbd_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(
            this,
            0x31,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxbd_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_YMMRegister_2829(this, 0x31, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmovzxbw_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(
            this,
            0x30,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxbw_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_YMMRegister_2829(this, 0x30, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmovzxdq_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(
            this,
            0x35,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxdq_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_YMMRegister_2829(this, 0x35, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpmovzxwd_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(
            this,
            0x33,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxwd_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_YMMRegister_2829(this, 0x33, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vptest_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x17, dst, ymm0, src, Self::k66, Self::k0F38, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vptest_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(
            this,
            0x17,
            dst,
            ymm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX,
        );
    }

    #[inline]
    pub unsafe fn vextractps(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::vinstr(this, 0x17, src, xmm0, dst, Self::k66, Self::k0F3A, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vextractps_Register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr_XMMRegister(this, 0x17, src, xmm0, idst, Self::k66, Self::k0F3A, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrb(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::vinstr(this, 0x14, src, xmm0, dst, Self::k66, Self::k0F3A, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrb_Register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr_XMMRegister(this, 0x14, src, xmm0, idst, Self::k66, Self::k0F3A, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrd(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr_XMMRegister(this, 0x16, src, xmm0, idst, Self::k66, Self::k0F3A, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrw(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::vinstr(this, 0x15, src, xmm0, dst, Self::k66, Self::k0F3A, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrw_Register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr_XMMRegister(this, 0x15, src, xmm0, idst, Self::k66, Self::k0F3A, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn pinsrw_plain_Register(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::pinsrw_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrw_plain(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        Self::pinsrw(p0, rt::same_bytes(p1), p2, p3)
    }

    pub unsafe fn pinsrb_plain_Register(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::pinsrb_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrb_plain(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        Self::pinsrb(p0, rt::same_bytes(p1), p2, p3)
    }

    pub unsafe fn pinsrd_plain_Register(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::pinsrd_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrd_plain(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        Self::pinsrd(p0, rt::same_bytes(p1), p2, p3)
    }

    pub unsafe fn pinsrq_plain_Register(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::pinsrq_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrq_plain(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        Self::pinsrq(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn cmpeqpd(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmppd(this, dst, src, 0); }

    #[inline]
    pub unsafe fn cmpeqpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmppd_XMMRegister(this, dst, src, 0);
    }

    #[inline]
    pub unsafe fn cmpeqps(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmpps(this, dst, src, 0); }

    #[inline]
    pub unsafe fn cmpeqps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmpps_XMMRegister(this, dst, src, 0);
    }

    #[inline]
    pub unsafe fn cmpltpd(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmppd(this, dst, src, 1); }

    #[inline]
    pub unsafe fn cmpltpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmppd_XMMRegister(this, dst, src, 1);
    }

    #[inline]
    pub unsafe fn cmpltps(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmpps(this, dst, src, 1); }

    #[inline]
    pub unsafe fn cmpltps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmpps_XMMRegister(this, dst, src, 1);
    }

    #[inline]
    pub unsafe fn cmplepd(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmppd(this, dst, src, 2); }

    #[inline]
    pub unsafe fn cmplepd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmppd_XMMRegister(this, dst, src, 2);
    }

    #[inline]
    pub unsafe fn cmpleps(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmpps(this, dst, src, 2); }

    #[inline]
    pub unsafe fn cmpleps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmpps_XMMRegister(this, dst, src, 2);
    }

    #[inline]
    pub unsafe fn cmpunordpd(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmppd(this, dst, src, 3); }

    #[inline]
    pub unsafe fn cmpunordpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmppd_XMMRegister(this, dst, src, 3);
    }

    #[inline]
    pub unsafe fn cmpunordps(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmpps(this, dst, src, 3); }

    #[inline]
    pub unsafe fn cmpunordps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmpps_XMMRegister(this, dst, src, 3);
    }

    #[inline]
    pub unsafe fn cmpneqpd(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmppd(this, dst, src, 4); }

    #[inline]
    pub unsafe fn cmpneqpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmppd_XMMRegister(this, dst, src, 4);
    }

    #[inline]
    pub unsafe fn cmpneqps(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmpps(this, dst, src, 4); }

    #[inline]
    pub unsafe fn cmpneqps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmpps_XMMRegister(this, dst, src, 4);
    }

    #[inline]
    pub unsafe fn cmpnltpd(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmppd(this, dst, src, 5); }

    #[inline]
    pub unsafe fn cmpnltpd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmppd_XMMRegister(this, dst, src, 5);
    }

    #[inline]
    pub unsafe fn cmpnltps(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmpps(this, dst, src, 5); }

    #[inline]
    pub unsafe fn cmpnltps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmpps_XMMRegister(this, dst, src, 5);
    }

    #[inline]
    pub unsafe fn cmpnlepd(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmppd(this, dst, src, 6); }

    #[inline]
    pub unsafe fn cmpnlepd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmppd_XMMRegister(this, dst, src, 6);
    }

    #[inline]
    pub unsafe fn cmpnleps(this: *mut Self, dst: XMMRegister, src: Operand) { Self::cmpps(this, dst, src, 6); }

    #[inline]
    pub unsafe fn cmpnleps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::cmpps_XMMRegister(this, dst, src, 6);
    }

    #[inline]
    pub unsafe fn movhlps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x12);
    }

    #[inline]
    pub unsafe fn movlhps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr_XMMRegister(this, dst, src, 0x0F, 0x16);
    }

    #[inline]
    pub unsafe fn vfmadd132pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x98,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132pd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x98, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfmadd132ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x98,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132ps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x98, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmadd132sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x99,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x99, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfmadd132ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x99,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x99, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmadd213pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xa8,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213pd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xa8, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfmadd213ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xa8,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213ps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xa8, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmadd213sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xa9,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xa9, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfmadd213ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xa9,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xa9, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmadd231pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xb8,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231pd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xb8, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfmadd231ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xb8,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231ps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xb8, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmadd231sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xb9,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xb9, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfmadd231ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xb9,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xb9, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmsub132sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x9b,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmsub132sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x9b, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfmsub132ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x9b,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmsub132ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x9b, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmsub213sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xab,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmsub213sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xab, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfmsub213ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xab,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmsub213ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xab, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmsub231sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xbb,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmsub231sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xbb, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfmsub231ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xbb,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmsub231ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xbb, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmadd132pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x9c,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132pd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x9c, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmadd132ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x9c,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132ps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x9c, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmadd132sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x9d,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x9d, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmadd132ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x9d,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x9d, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmadd213pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xac,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213pd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xac, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmadd213ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xac,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xac, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmadd213sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xad,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xad, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmadd213ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xad,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xad, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmadd231pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xbc,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231pd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xbc, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmadd231ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xbc,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231ps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xbc, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmadd231sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xbd,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xbd, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmadd231ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xbd,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xbd, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmsub132sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x9f,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub132sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x9f, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmsub132ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0x9f,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub132ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0x9f, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmsub213sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xaf,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub213sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xaf, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmsub213ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xaf,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub213ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xaf, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmsub231sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xbf,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub231sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xbf, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmsub231ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr_XMMRegister_XMMRegister_Operand(
            this,
            0xbf,
            dst,
            src1,
            src2,
            Self::kL128,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub231ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr_XMMRegister_3562(this, 0xbf, dst, src1, src2, Self::kL128, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmadd132ps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0x98,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132ps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0x98, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmadd213ps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0xa8,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213ps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0xa8, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmadd231ps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0xb8,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231ps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0xb8, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmadd132ps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0x9c,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132ps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0x9c, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmadd213ps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0xac,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0xac, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfnmadd231ps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0xbc,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231ps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0xbc, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW0);
    }

    #[inline]
    pub unsafe fn vfmadd132pd_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0x98,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132pd_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0x98, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfmadd213pd_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0xa8,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213pd_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0xa8, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfmadd231pd_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0xb8,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231pd_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0xb8, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmadd132pd_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0x9c,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132pd_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0x9c, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmadd213pd_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0xac,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213pd_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0xac, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vfnmadd231pd_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_YMMRegister_YMMRegister_Operand(
            this,
            0xbc,
            dst,
            src1,
            src2,
            Self::kL256,
            Self::k66,
            Self::k0F38,
            Self::kW1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231pd_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::fma_instr_YMMRegister_35f8(this, 0xbc, dst, src1, src2, Self::kL256, Self::k66, Self::k0F38, Self::kW1);
    }

    #[inline]
    pub unsafe fn vmovsd_XMMRegister_XMMRegister_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
    ) {
        Self::vsd_XMMRegister_XMMRegister(this, 0x10, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmovsd_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vsd_XMMRegister_Operand(this, 0x10, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vmovsd(this: *mut Self, dst: Operand, src: XMMRegister) {
        Self::vsd_XMMRegister_Operand(this, 0x11, src, xmm0, dst);
    }

    #[inline]
    pub unsafe fn vcvtdq2ps(this: *mut Self, dst: XMMRegister, src2: Operand) {
        Self::vps(this, 0x5B, dst, xmm0, src2);
    }

    #[inline]
    pub unsafe fn vcvtdq2ps_XMMRegister(this: *mut Self, dst: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x5B, dst, xmm0, src2);
    }

    #[inline]
    pub unsafe fn vcvtdq2ps_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src2: Operand) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x5B, dst, ymm0, src2);
    }

    #[inline]
    pub unsafe fn vcvtdq2ps_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src2: YMMRegister) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x5B, dst, ymm0, src2);
    }

    #[inline]
    pub unsafe fn vcvtps2pd(this: *mut Self, dst: XMMRegister, src2: Operand) {
        Self::vps(this, 0x5A, dst, xmm0, src2);
    }

    #[inline]
    pub unsafe fn vcvtps2pd_XMMRegister(this: *mut Self, dst: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x5A, dst, xmm0, src2);
    }

    #[inline]
    pub unsafe fn vcvtps2pd_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src2: Operand) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x5A, dst, ymm0, src2);
    }

    #[inline]
    pub unsafe fn vcvtps2pd_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src2: YMMRegister) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x5A, dst, ymm0, src2);
    }

    #[inline]
    pub unsafe fn vrcpps(this: *mut Self, dst: XMMRegister, src2: Operand) { Self::vps(this, 0x53, dst, xmm0, src2); }

    #[inline]
    pub unsafe fn vrcpps_XMMRegister(this: *mut Self, dst: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x53, dst, xmm0, src2);
    }

    #[inline]
    pub unsafe fn vrcpps_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src2: Operand) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x53, dst, ymm0, src2);
    }

    #[inline]
    pub unsafe fn vrcpps_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src2: YMMRegister) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x53, dst, ymm0, src2);
    }

    #[inline]
    pub unsafe fn vrsqrtps(this: *mut Self, dst: XMMRegister, src2: Operand) { Self::vps(this, 0x52, dst, xmm0, src2); }

    #[inline]
    pub unsafe fn vrsqrtps_XMMRegister(this: *mut Self, dst: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x52, dst, xmm0, src2);
    }

    #[inline]
    pub unsafe fn vrsqrtps_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src2: Operand) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x52, dst, ymm0, src2);
    }

    #[inline]
    pub unsafe fn vrsqrtps_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src2: YMMRegister) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x52, dst, ymm0, src2);
    }

    #[inline]
    pub unsafe fn vsqrtps(this: *mut Self, dst: XMMRegister, src2: Operand) { Self::vps(this, 0x51, dst, xmm0, src2); }

    #[inline]
    pub unsafe fn vsqrtps_XMMRegister(this: *mut Self, dst: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x51, dst, xmm0, src2);
    }

    #[inline]
    pub unsafe fn vsqrtps_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src2: Operand) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x51, dst, ymm0, src2);
    }

    #[inline]
    pub unsafe fn vsqrtps_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src2: YMMRegister) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x51, dst, ymm0, src2);
    }

    #[inline]
    pub unsafe fn vaddps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps(this, 0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps(this, 0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps(this, 0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps(this, 0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps(this, 0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps(this, 0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps(this, 0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps(this, 0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps(this, 0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps(this, 0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps(this, 0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vhaddps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vsd_XMMRegister_Operand(this, 0x7c, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vhaddps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vsd_XMMRegister_XMMRegister(this, 0x7c, dst, src1, src2);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn vhaddps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vsd_YMMRegister_Operand(this, 0x7c, dst, src1, src2);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn vhaddps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vsd_YMMRegister_YMMRegister(this, 0x7c, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x58, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vaddss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x58, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vcvtss2sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5A, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vcvtss2sd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5A, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vdivss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5E, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vdivss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5E, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vmaxss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5F, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vmaxss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5F, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vminss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5D, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vminss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5D, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vmulss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x59, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vmulss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x59, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vsqrtss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x51, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vsqrtss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x51, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vsubss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5C, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vsubss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5C, dst, src1, src2, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vaddsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x58, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vaddsd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x58, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vcvtsd2ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5A, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vcvtsd2ss_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5A, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vdivsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5E, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vdivsd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5E, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vmaxsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5F, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vmaxsd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5F, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vminsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5D, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vminsd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5D, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vmulsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x59, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vmulsd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x59, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vsqrtsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x51, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vsqrtsd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x51, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vsubsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x5C, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vsubsd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5C, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vpslld(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(6);
        Self::vinstr_XMMRegister(this, 0x72, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpslld_YMMRegister_YMMRegister_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(6);
        Self::vinstr_YMMRegister_6be9(this, 0x72, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsllq(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(6);
        Self::vinstr_XMMRegister(this, 0x73, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsllq_YMMRegister_YMMRegister_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(6);
        Self::vinstr_YMMRegister_6be9(this, 0x73, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsllw(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(6);
        Self::vinstr_XMMRegister(this, 0x71, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsllw_YMMRegister_YMMRegister_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(6);
        Self::vinstr_YMMRegister_6be9(this, 0x71, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrad(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(4);
        Self::vinstr_XMMRegister(this, 0x72, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrad_YMMRegister_YMMRegister_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(4);
        Self::vinstr_YMMRegister_6be9(this, 0x72, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsraw(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(4);
        Self::vinstr_XMMRegister(this, 0x71, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsraw_YMMRegister_YMMRegister_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(4);
        Self::vinstr_YMMRegister_6be9(this, 0x71, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrld(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(2);
        Self::vinstr_XMMRegister(this, 0x72, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrld_YMMRegister_YMMRegister_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(2);
        Self::vinstr_YMMRegister_6be9(this, 0x72, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrlq(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(2);
        Self::vinstr_XMMRegister(this, 0x73, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrlq_YMMRegister_YMMRegister_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(2);
        Self::vinstr_YMMRegister_6be9(this, 0x73, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrlw(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(2);
        Self::vinstr_XMMRegister(this, 0x71, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrlw_YMMRegister_YMMRegister_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(2);
        Self::vinstr_YMMRegister_6be9(this, 0x71, ext_reg, dst, src, Self::k66, Self::k0F, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vmovlhps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x16, dst, src1, src2, Self::kNoPrefix, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vmovhlps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x12, dst, src1, src2, Self::kNoPrefix, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vcvtdq2pd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0xe6, dst, xmm0, src, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vcvtdq2pd_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_YMMRegister_2829(this, 0xe6, dst, xmm0, src, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vcvtdq2pd(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(this, 0xe6, dst, xmm0, src, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vcvttps2dq_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x5b, dst, xmm0, src, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vcvttps2dq_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x5b, dst, ymm0, src, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vcvttps2dq(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(this, 0x5b, dst, ymm0, src, Self::kF3, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vcvtlsi2sd_Register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(src2.base.code());
        Self::vinstr_XMMRegister(this, 0x2a, dst, src1, isrc2, Self::kF2, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vcvtlsi2sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x2a, dst, src1, src2, Self::kF2, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vcvtlsi2ss_Register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(src2.base.code());
        Self::vinstr_XMMRegister(this, 0x2a, dst, src1, isrc2, Self::kF3, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vcvtlsi2ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x2a, dst, src1, src2, Self::kF3, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2ss_Register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(src2.base.code());
        Self::vinstr_XMMRegister(this, 0x2a, dst, src1, isrc2, Self::kF3, Self::k0F, Self::kW1, AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x2a, dst, src1, src2, Self::kF3, Self::k0F, Self::kW1, AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2sd_Register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(src2.base.code());
        Self::vinstr_XMMRegister(this, 0x2a, dst, src1, isrc2, Self::kF2, Self::k0F, Self::kW1, AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, 0x2a, dst, src1, src2, Self::kF2, Self::k0F, Self::kW1, AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2si_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr_XMMRegister(this, 0x2c, idst, xmm0, src, Self::kF3, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2si(this: *mut Self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr(this, 0x2c, idst, xmm0, src, Self::kF3, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2si_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr_XMMRegister(this, 0x2c, idst, xmm0, src, Self::kF2, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2si(this: *mut Self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr(this, 0x2c, idst, xmm0, src, Self::kF2, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2siq_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr_XMMRegister(this, 0x2c, idst, xmm0, src, Self::kF3, Self::k0F, Self::kW1, AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2siq(this: *mut Self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr(this, 0x2c, idst, xmm0, src, Self::kF3, Self::k0F, Self::kW1, AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2siq_XMMRegister(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr_XMMRegister(this, 0x2c, idst, xmm0, src, Self::kF2, Self::k0F, Self::kW1, AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2siq(this: *mut Self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr(this, 0x2c, idst, xmm0, src, Self::kF2, Self::k0F, Self::kW1, AVX);
    }

    #[inline]
    pub unsafe fn vcvtsd2si(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr_XMMRegister(this, 0x2d, idst, xmm0, src, Self::kF2, Self::k0F, Self::kW0, AVX);
    }

    #[inline]
    pub unsafe fn vroundss_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        mode: RoundingMode,
    ) {
        Self::vinstr_XMMRegister(this, 0x0a, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mode: RoundingMode) {
        Self::vinstr(this, 0x0a, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundsd_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        mode: RoundingMode,
    ) {
        Self::vinstr_XMMRegister(this, 0x0b, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mode: RoundingMode) {
        Self::vinstr(this, 0x0b, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundps(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::vinstr_XMMRegister(this, 8, dst, xmm0, src, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundps_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister, mode: RoundingMode) {
        Self::vinstr_YMMRegister_6be9(this, 8, dst, ymm0, src, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundpd(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::vinstr_XMMRegister(this, 9, dst, xmm0, src, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundpd_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister, mode: RoundingMode) {
        Self::vinstr_YMMRegister_6be9(this, 9, dst, ymm0, src, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vsd_XMMRegister_Operand(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr(this, op, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vsd_XMMRegister_XMMRegister(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
    ) {
        Self::vinstr_XMMRegister(this, op, dst, src1, src2, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vmovss_XMMRegister_XMMRegister_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
    ) {
        Self::vss_XMMRegister(this, 0x10, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmovss_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vss(this, 0x10, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vmovss(this: *mut Self, dst: Operand, src: XMMRegister) { Self::vss(this, 0x11, src, xmm0, dst); }

    #[inline]
    pub unsafe fn vshufps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister_u8(this, 0xC6, dst, src1, src2, imm8);
    }

    #[inline]
    pub unsafe fn vshufps_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        imm8: u8,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister_u8(this, 0xC6, dst, src1, src2, imm8);
    }

    #[inline]
    pub unsafe fn vmovaps_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x28, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vmovaps_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x28, dst, ymm0, src);
    }

    #[inline]
    pub unsafe fn vmovaps(this: *mut Self, dst: XMMRegister, src: Operand) { Self::vps(this, 0x28, dst, xmm0, src); }

    #[inline]
    pub unsafe fn vmovups_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x10, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vmovups_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x10, dst, ymm0, src);
    }

    #[inline]
    pub unsafe fn vmovups_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vps(this, 0x10, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vmovups_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x10, dst, ymm0, src);
    }

    #[inline]
    pub unsafe fn vmovups(this: *mut Self, dst: Operand, src: XMMRegister) { Self::vps(this, 0x11, src, xmm0, dst); }

    #[inline]
    pub unsafe fn vmovups_Operand_YMMRegister(this: *mut Self, dst: Operand, src: YMMRegister) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0x11, src, ymm0, dst);
    }

    #[inline]
    pub unsafe fn vmovapd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd_XMMRegister(this, 0x28, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vmovapd_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vpd_u8_YMMRegister_YMMRegister_YMMRegister(this, 0x28, dst, ymm0, src);
    }

    #[inline]
    pub unsafe fn vmovupd_XMMRegister(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vpd(this, 0x10, dst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vmovupd_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vpd_u8_YMMRegister_YMMRegister_Operand(this, 0x10, dst, ymm0, src);
    }

    #[inline]
    pub unsafe fn vmovupd(this: *mut Self, dst: Operand, src: XMMRegister) { Self::vpd(this, 0x11, src, xmm0, dst); }

    #[inline]
    pub unsafe fn vmovupd_Operand_YMMRegister(this: *mut Self, dst: Operand, src: YMMRegister) {
        Self::vpd_u8_YMMRegister_YMMRegister_Operand(this, 0x11, src, ymm0, dst);
    }

    #[inline]
    pub unsafe fn vmovmskps(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0x50, idst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vmovmskpd(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vpd_XMMRegister(this, 0x50, idst, xmm0, src);
    }

    #[inline]
    pub unsafe fn vcmpeqss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vss_XMMRegister(this, 0xC2, dst, dst, src);
        Self::emit(this, 0); // EQ == 0
    }

    #[inline]
    pub unsafe fn vcmpeqsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vsd_XMMRegister_XMMRegister(this, 0xC2, dst, dst, src);
        Self::emit(this, 0); // EQ == 0
    }

    #[inline]
    pub unsafe fn vcmpps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, cmp: i8) {
        Self::vps_u8_XMMRegister_XMMRegister_XMMRegister(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpps_YMMRegister_YMMRegister_YMMRegister_i8(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        cmp: i8,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_YMMRegister(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, cmp: i8) {
        Self::vps(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpps_YMMRegister_YMMRegister_Operand_i8(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        cmp: i8,
    ) {
        Self::vps_u8_YMMRegister_YMMRegister_Operand(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, cmp: i8) {
        Self::vpd_XMMRegister(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd_YMMRegister_YMMRegister_YMMRegister_i8(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        cmp: i8,
    ) {
        Self::vpd_u8_YMMRegister_YMMRegister_YMMRegister(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, cmp: i8) {
        Self::vpd(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd_YMMRegister_YMMRegister_Operand_i8(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        cmp: i8,
    ) {
        Self::vpd_u8_YMMRegister_YMMRegister_Operand(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpeqpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd_XMMRegister(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps_XMMRegister(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmppd_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqps_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmpps_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpltpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd_XMMRegister(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps_XMMRegister(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltpd_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vcmppd_YMMRegister_YMMRegister_Operand_i8(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltpd_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vcmppd_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltps_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmpps_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmplepd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmplepd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd_XMMRegister(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps_XMMRegister(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmplepd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmppd_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vcmpps_YMMRegister_YMMRegister_Operand_i8(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vcmpps_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpunordpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd_XMMRegister(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps_XMMRegister(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmppd_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vcmpps_YMMRegister_YMMRegister_Operand_i8(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vcmpps_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpneqpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd_XMMRegister(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps_XMMRegister(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmppd_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqps_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmpps_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpnltpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd(this, dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltpd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd_XMMRegister(this, dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps(this, dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps_XMMRegister(this, dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltpd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vcmppd_YMMRegister_YMMRegister_Operand_i8(this, dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnlepd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnlepd_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd_XMMRegister(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnleps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnleps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps_XMMRegister(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnlepd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vcmppd_YMMRegister_YMMRegister_Operand_i8(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnleps_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vcmpps_YMMRegister_YMMRegister_Operand_i8(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpgeps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps(this, dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgeps_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps_XMMRegister(this, dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgepd(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmppd_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgeps_YMMRegister_YMMRegister_Operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vcmpps_YMMRegister_YMMRegister_Operand_i8(this, dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgeps_YMMRegister_YMMRegister_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        Self::vcmpps_YMMRegister_YMMRegister_YMMRegister_i8(this, dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vlddqu(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0xF0, dst, xmm0, src, Self::kF2, Self::k0F, Self::kWIG, AVX);
    }

    #[inline]
    pub unsafe fn vinsertps_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        imm8: u8,
    ) {
        Self::vinstr_XMMRegister(this, 0x21, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vinsertps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr(this, 0x21, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrq(this: *mut Self, dst: Register, src: XMMRegister, imm8: i8) {
        let idst = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(dst.base.code());
        Self::vinstr_XMMRegister(this, 0x16, src, xmm0, idst, Self::k66, Self::k0F3A, Self::kW1, AVX);
        Self::emit(this, imm8 as u8);
    }

    #[inline]
    pub unsafe fn vpinsrb_Register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(src2.base.code());
        Self::vinstr_XMMRegister(this, 0x20, dst, src1, isrc, Self::k66, Self::k0F3A, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrb_plain_Register(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::vpinsrb_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr(this, 0x20, dst, src1, src2, Self::k66, Self::k0F3A, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrb_plain(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        Self::vpinsrb(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpinsrw_Register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(src2.base.code());
        Self::vinstr_XMMRegister(this, 0xc4, dst, src1, isrc, Self::k66, Self::k0F, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrw_plain_Register(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::vpinsrw_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr(this, 0xc4, dst, src1, src2, Self::k66, Self::k0F, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrw_plain(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        Self::vpinsrw(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpinsrd_Register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(src2.base.code());
        Self::vinstr_XMMRegister(this, 0x22, dst, src1, isrc, Self::k66, Self::k0F3A, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrd_plain_Register(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::vpinsrd_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr(this, 0x22, dst, src1, src2, Self::k66, Self::k0F3A, Self::kW0, AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrd_plain(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        Self::vpinsrd(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpinsrq_Register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(src2.base.code());
        Self::vinstr_XMMRegister(this, 0x22, dst, src1, isrc, Self::k66, Self::k0F3A, Self::kW1, AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrq_plain_Register(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::vpinsrq_Register(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr(this, 0x22, dst, src1, src2, Self::k66, Self::k0F3A, Self::kW1, AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrq_plain(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        Self::vpinsrq(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpshufd_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Self::vinstr_XMMRegister(this, 0x70, dst, xmm0, src, Self::k66, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufd_YMMRegister_YMMRegister_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        Self::vinstr_YMMRegister_6be9(this, 0x70, dst, ymm0, src, Self::k66, Self::k0F, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufd(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::vinstr(this, 0x70, dst, xmm0, src, Self::k66, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufd_YMMRegister_Operand_u8(this: *mut Self, dst: YMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(
            this,
            0x70,
            dst,
            ymm0,
            src,
            Self::k66,
            Self::k0F,
            Self::kWIG,
            AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Self::vinstr_XMMRegister(this, 0x70, dst, xmm0, src, Self::kF2, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw_YMMRegister_YMMRegister_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        Self::vinstr_YMMRegister_6be9(this, 0x70, dst, ymm0, src, Self::kF2, Self::k0F, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::vinstr(this, 0x70, dst, xmm0, src, Self::kF2, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw_YMMRegister_Operand_u8(this: *mut Self, dst: YMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(
            this,
            0x70,
            dst,
            ymm0,
            src,
            Self::kF2,
            Self::k0F,
            Self::kWIG,
            AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Self::vinstr_XMMRegister(this, 0x70, dst, xmm0, src, Self::kF3, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw_YMMRegister_YMMRegister_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        Self::vinstr_YMMRegister_6be9(this, 0x70, dst, ymm0, src, Self::kF3, Self::k0F, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::vinstr(this, 0x70, dst, xmm0, src, Self::kF3, Self::k0F, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw_YMMRegister_Operand_u8(this: *mut Self, dst: YMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(
            this,
            0x70,
            dst,
            ymm0,
            src,
            Self::kF3,
            Self::k0F,
            Self::kWIG,
            AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpblendw_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        mask: u8,
    ) {
        Self::vinstr_XMMRegister(this, 0x0E, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, mask);
    }

    #[inline]
    pub unsafe fn vpblendw_YMMRegister_YMMRegister_YMMRegister_u8(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        mask: u8,
    ) {
        Self::vinstr_YMMRegister_6be9(this, 0x0E, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX2);
        Self::emit(this, mask);
    }

    #[inline]
    pub unsafe fn vpblendw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mask: u8) {
        Self::vinstr(this, 0x0E, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, mask);
    }

    #[inline]
    pub unsafe fn vpblendw_YMMRegister_YMMRegister_Operand_u8(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        mask: u8,
    ) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(
            this,
            0x0E,
            dst,
            src1,
            src2,
            Self::k66,
            Self::k0F3A,
            Self::kWIG,
            AVX2,
        );
        Self::emit(this, mask);
    }

    #[inline]
    pub unsafe fn vpalignr_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        imm8: u8,
    ) {
        Self::vinstr_XMMRegister(this, 0x0F, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpalignr_YMMRegister_YMMRegister_YMMRegister_u8(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        imm8: u8,
    ) {
        Self::vinstr_YMMRegister_6be9(this, 0x0F, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX2);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpalignr(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr(this, 0x0F, dst, src1, src2, Self::k66, Self::k0F3A, Self::kWIG, AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpalignr_YMMRegister_YMMRegister_Operand_u8(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        imm8: u8,
    ) {
        Self::vinstr_YMMRegister_YMMRegister_Operand(
            this,
            0x0F,
            dst,
            src1,
            src2,
            Self::k66,
            Self::k0F3A,
            Self::kWIG,
            AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpbroadcastb_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x78, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastb_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x78, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastb_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(
            this,
            0x78,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpbroadcastb_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_YMMRegister_07b2(this, 0x78, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastd_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x58, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastd_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(
            this,
            0x58,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpbroadcastd_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_YMMRegister_2829(this, 0x58, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastd_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_YMMRegister_07b2(this, 0x58, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastq_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(
            this,
            0x59,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpbroadcastq_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_YMMRegister_07b2(this, 0x59, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastw_XMMRegister_Operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr(this, 0x79, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastw_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x79, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastw_YMMRegister_Operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_YMMRegister_XMMRegister_Operand(
            this,
            0x79,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpbroadcastw_YMMRegister_XMMRegister(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_YMMRegister_2829(this, 0x79, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    #[inline]
    pub unsafe fn vpbroadcastw_YMMRegister_YMMRegister(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_YMMRegister_07b2(this, 0x79, dst, xmm0, src, Self::k66, Self::k0F38, Self::kW0, AVX2);
    }

    /// AVX-VNNI instruction
    #[inline]
    pub unsafe fn vpdpbusd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x50, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX_VNNI);
    }

    #[inline]
    pub unsafe fn vpdpbusd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x50, dst, src1, src2, Self::k66, Self::k0F38, Self::kW0, AVX_VNNI);
    }

    /// AVX-VNNI-INT8 instruction
    #[inline]
    pub unsafe fn vpdpbssd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_XMMRegister(this, 0x50, dst, src1, src2, Self::kF2, Self::k0F38, Self::kW0, AVX_VNNI_INT8);
    }

    #[inline]
    pub unsafe fn vpdpbssd_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_YMMRegister_6be9(this, 0x50, dst, src1, src2, Self::kF2, Self::k0F38, Self::kW0, AVX_VNNI_INT8);
    }

    /// AVX10.1 instructions
    /// Packed FP16 addition, without masking, broadcast, or embedded rounding.
    #[inline]
    pub unsafe fn vaddph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
            0x58,
            dst,
            src1,
            src2,
            Self::kNoPrefix,
            Self::kMap5,
            Self::kW0,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vsubph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
            0x5c,
            dst,
            src1,
            src2,
            Self::kNoPrefix,
            Self::kMap5,
            Self::kW0,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vminph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
            0x5d,
            dst,
            src1,
            src2,
            Self::kNoPrefix,
            Self::kMap5,
            Self::kW0,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vmaxph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
            0x5f,
            dst,
            src1,
            src2,
            Self::kNoPrefix,
            Self::kMap5,
            Self::kW0,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vmulph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
            0x59,
            dst,
            src1,
            src2,
            Self::kNoPrefix,
            Self::kMap5,
            Self::kW0,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vdivph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
            0x5e,
            dst,
            src1,
            src2,
            Self::kNoPrefix,
            Self::kMap5,
            Self::kW0,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vsqrtph(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_evex(
            this,
            0x51,
            dst,
            xmm0,
            src,
            Self::kNoPrefix,
            Self::kMap5,
            Self::kW0,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vrndscaleph(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::vinstr_evex(
            this,
            8,
            dst,
            xmm0,
            src,
            Self::kNoPrefix,
            Self::k0F3A,
            Self::kW0,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
        Self::emit(this, mode as u8 | 8);
    }

    /// Packed FP16 FMA, without masking, broadcast, or embedded rounding.
    /// The destination is also the first multiplicand: (+/- dst * src1) + src2.
    #[inline]
    pub unsafe fn vfmadd213ph_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
            0xa8,
            dst,
            src1,
            src2,
            Self::k66,
            Self::kMap6,
            Self::kW0,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213ph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_evex_Operand(
            this,
            0xa8,
            dst,
            src1,
            src2,
            Self::k66,
            Self::kMap6,
            Self::kW0,
            Self::kFull,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ph_XMMRegister(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
            0xac,
            dst,
            src1,
            src2,
            Self::k66,
            Self::kMap6,
            Self::kW0,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_evex_Operand(
            this,
            0xac,
            dst,
            src1,
            src2,
            Self::k66,
            Self::kMap6,
            Self::kW0,
            Self::kFull,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vpmullq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
            0x40,
            dst,
            src1,
            src2,
            Self::k66,
            Self::k0F38,
            Self::kW1,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vpmullq_YMMRegister(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_evex_u8_YMMRegister_YMMRegister_YMMRegister_SIMDPref(
            this,
            0x40,
            dst,
            src1,
            src2,
            Self::k66,
            Self::k0F38,
            Self::kW1,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    /// vpsraq — variable count (xmm/m128). The count is always a 128-bit memory
    /// operand regardless of destination width, so the tuple type is Mem128.
    #[inline]
    pub unsafe fn vpsraq_XMMRegister_XMMRegister_XMMRegister(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
    ) {
        Self::vinstr_evex(
            this,
            0xE2,
            dst,
            src1,
            src2,
            Self::k66,
            Self::k0F,
            Self::kW1,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    /// vpabsq — unary (src1 unused)
    #[inline]
    pub unsafe fn vpabsq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_evex(
            this,
            0x1F,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW1,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    /// vpopcntb — unary (W0, src1 unused)
    #[inline]
    pub unsafe fn vpopcntb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_evex(
            this,
            0x54,
            dst,
            xmm0,
            src,
            Self::k66,
            Self::k0F38,
            Self::kW0,
            Self::k0,
            Self::kMerging,
            AVX10_1,
        );
    }

    /// vpternlogd/q — bitwise ternary logic.
    #[inline]
    pub unsafe fn vpternlogd(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        imm8: u8,
        mask: Assembler_OpMask,
        z: Assembler_MaskingType,
    ) {
        Self::vinstr_evex(this, 0x25, dst, src1, src2, Self::k66, Self::k0F3A, Self::kW0, mask, z, AVX10_1);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpternlogd_YMMRegister(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        imm8: u8,
        mask: Assembler_OpMask,
        z: Assembler_MaskingType,
    ) {
        Self::vinstr_evex_u8_YMMRegister_YMMRegister_YMMRegister_SIMDPref(
            this,
            0x25,
            dst,
            src1,
            src2,
            Self::k66,
            Self::k0F3A,
            Self::kW0,
            mask,
            z,
            AVX10_1,
        );
        Self::emit(this, imm8);
    }

    /// BMI instruction
    #[inline]
    pub unsafe fn andnq_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi1q_Register(this, 0xf2, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn andnq(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi1q(this, 0xf2, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn andnl_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi1l_Register(this, 0xf2, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn andnl(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi1l(this, 0xf2, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn bextrq_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi1q_Register(this, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bextrq(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi1q(this, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bextrl_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi1l_Register(this, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bextrl(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi1l(this, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn blsiq_Register(this: *mut Self, dst: Register, src: Register) {
        Self::bmi1q_Register(this, 0xf3, rbx, dst, src);
    }

    #[inline]
    pub unsafe fn blsiq(this: *mut Self, dst: Register, src: Operand) { Self::bmi1q(this, 0xf3, rbx, dst, src); }

    #[inline]
    pub unsafe fn blsil_Register(this: *mut Self, dst: Register, src: Register) {
        Self::bmi1l_Register(this, 0xf3, rbx, dst, src);
    }

    #[inline]
    pub unsafe fn blsil(this: *mut Self, dst: Register, src: Operand) { Self::bmi1l(this, 0xf3, rbx, dst, src); }

    #[inline]
    pub unsafe fn blsmskq_Register(this: *mut Self, dst: Register, src: Register) {
        Self::bmi1q_Register(this, 0xf3, rdx, dst, src);
    }

    #[inline]
    pub unsafe fn blsmskq(this: *mut Self, dst: Register, src: Operand) { Self::bmi1q(this, 0xf3, rdx, dst, src); }

    #[inline]
    pub unsafe fn blsmskl_Register(this: *mut Self, dst: Register, src: Register) {
        Self::bmi1l_Register(this, 0xf3, rdx, dst, src);
    }

    #[inline]
    pub unsafe fn blsmskl(this: *mut Self, dst: Register, src: Operand) { Self::bmi1l(this, 0xf3, rdx, dst, src); }

    #[inline]
    pub unsafe fn blsrq_Register(this: *mut Self, dst: Register, src: Register) {
        Self::bmi1q_Register(this, 0xf3, rcx, dst, src);
    }

    #[inline]
    pub unsafe fn blsrq(this: *mut Self, dst: Register, src: Operand) { Self::bmi1q(this, 0xf3, rcx, dst, src); }

    #[inline]
    pub unsafe fn blsrl_Register(this: *mut Self, dst: Register, src: Register) {
        Self::bmi1l_Register(this, 0xf3, rcx, dst, src);
    }

    #[inline]
    pub unsafe fn blsrl(this: *mut Self, dst: Register, src: Operand) { Self::bmi1l(this, 0xf3, rcx, dst, src); }

    #[inline]
    pub unsafe fn bzhiq_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q_Register(this, Self::kNoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bzhiq(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2q(this, Self::kNoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bzhil_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l_Register(this, Self::kNoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bzhil(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2l(this, Self::kNoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn mulxq_Register(this: *mut Self, dst1: Register, dst2: Register, src: Register) {
        Self::bmi2q_Register(this, Self::kF2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn mulxq(this: *mut Self, dst1: Register, dst2: Register, src: Operand) {
        Self::bmi2q(this, Self::kF2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn mulxl_Register(this: *mut Self, dst1: Register, dst2: Register, src: Register) {
        Self::bmi2l_Register(this, Self::kF2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn mulxl(this: *mut Self, dst1: Register, dst2: Register, src: Operand) {
        Self::bmi2l(this, Self::kF2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn pdepq_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q_Register(this, Self::kF2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pdepq(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi2q(this, Self::kF2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pdepl_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l_Register(this, Self::kF2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pdepl(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi2l(this, Self::kF2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextq_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q_Register(this, Self::kF3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextq(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi2q(this, Self::kF3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextl_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l_Register(this, Self::kF3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextl(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi2l(this, Self::kF3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn sarxq_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q_Register(this, Self::kF3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn sarxq(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2q(this, Self::kF3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn sarxl_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l_Register(this, Self::kF3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn sarxl(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2l(this, Self::kF3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxq_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q_Register(this, Self::k66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxq(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2q(this, Self::k66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxl_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l_Register(this, Self::k66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxl(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2l(this, Self::k66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxq_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q_Register(this, Self::kF2, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxq(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2q(this, Self::kF2, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxl_Register(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l_Register(this, Self::kF2, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxl(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2l(this, Self::kF2, 0xf7, dst, src2, src1);
    }

    /// Check the code size generated from label to here.
    #[inline]
    pub unsafe fn SizeOfCodeGeneratedSince(this: *mut Self, label: *mut Label) -> i32 {
        AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub((*label).pos())
    }

    /// Check if there is less than kGap bytes available in the buffer.
    /// If this is the case, we need to grow the buffer before emitting
    /// an instruction or relocation information.
    #[inline]
    pub unsafe fn buffer_overflow(this: *const Self) -> bool { Self::available_space(this) < Self::kGap }

    /// Get the number of bytes available in the buffer.
    #[inline]
    pub unsafe fn available_space(this: *const Self) -> i32 {
        rt::ptr_diff(RelocInfoWriter::pos(&raw const (*this).reloc_info_writer), (*this).base.pc_) as i32
    }

    #[inline]
    pub unsafe fn set_byte_at(this: *mut Self, pos: i32, value: u8) {
        *(*this).base.buffer_start_.offset(pos as isize) = value;
    }

    #[inline]
    pub unsafe fn addr_at(this: *mut Self, pos: i32) -> usize {
        (*this).base.buffer_start_.offset(pos as isize) as usize
    }

    #[inline]
    pub unsafe fn long_at(this: *mut Self, pos: i32) -> u32 {
        base_ReadUnalignedValue_usize_28_77a81::<u32>(Self::addr_at(this, pos))
    }

    #[inline]
    pub unsafe fn long_at_put(this: *mut Self, pos: i32, x: u32) {
        base_WriteUnalignedValue_usize_T_53_e5471::<u32>(Self::addr_at(this, pos), x);
    }

    #[inline]
    pub unsafe fn emit_u8_ptr<T: Copy>(pc: *mut u8, t: T) -> *mut u8 {
        base_WriteUnalignedValue_usize_T_53_e5471::<T>(pc as usize, t);
        pc.add(size_of::<T>())
    }

    #[inline]
    pub unsafe fn emit(this: *mut Self, x: u8) { (*this).base.pc_ = Self::emit_u8_ptr::<u8>((*this).base.pc_, x); }

    #[inline]
    pub unsafe fn emitw(this: *mut Self, x: u16) { (*this).base.pc_ = Self::emit_u8_ptr::<u16>((*this).base.pc_, x); }

    #[inline]
    pub unsafe fn emitl(this: *mut Self, x: u32) { (*this).base.pc_ = Self::emit_u8_ptr::<u32>((*this).base.pc_, x); }

    #[inline]
    pub unsafe fn emitq(this: *mut Self, x: usize) {
        (*this).base.pc_ = Self::emit_u8_ptr::<usize>((*this).base.pc_, x);
    }

    #[inline]
    pub unsafe fn emit_Immediate(this: *mut Self, x: Immediate) {
        if !RelocInfo::IsNoInfo(x.rmode_) {
            Self::RecordRelocInfo(this, x.rmode_, 0);
        }
        Self::emitl(this, x.value_ as u32);
    }

    #[inline]
    pub unsafe fn emit_Immediate64(this: *mut Self, x: Immediate64) {
        if !RelocInfo::IsNoInfo(x.rmode_) {
            Self::RecordRelocInfo(this, x.rmode_, 0);
        }
        Self::emitq(this, x.value_ as usize);
    }

    /// Emit a REX prefix that only sets REX.W to choose a 64-bit operand size.
    #[inline]
    pub unsafe fn emit_rex_64(this: *mut Self) { Self::emit(this, 0x48); }

    // Legacy extended EVEX prefix (APX): the 4-byte EVEX encoding (starting with
    // 0x62) repurposed for scalar integer instructions to support new data
    // destination (NDD) and no-flags-update (NF) semantics.

    /// Emits the EVEX escape byte 0x62.
    #[inline]
    pub unsafe fn emit_evex_byte0(this: *mut Self) { Self::emit(this, 0x62); }

    #[inline]
    pub unsafe fn emit_rex(this: *mut Self, size: i32) {
        if size == kInt64Size {
            Self::emit_rex_64(this);
        }
    }

    #[inline]
    pub unsafe fn emit_rex_Operand(this: *mut Self, p1: Operand, size: i32) {
        if size == kInt64Size {
            Self::emit_rex_64_Operand(this, p1);
        } else {
            Self::emit_optional_rex_32(this, p1);
        }
    }

    #[inline]
    pub unsafe fn emit_rex_Register(this: *mut Self, p1: Register, size: i32) {
        if size == kInt64Size {
            Self::emit_rex_64_Register(this, p1);
        } else {
            Self::emit_optional_rex_32_Register(this, p1);
        }
    }

    #[inline]
    pub unsafe fn emit_rex_Register_Operand(this: *mut Self, p1: Register, p2: Operand, size: i32) {
        if size == kInt64Size {
            Self::emit_rex_64_Register_Operand(this, p1, p2);
        } else {
            Self::emit_optional_rex_32_Register_Operand(this, p1, p2);
        }
    }

    #[inline]
    pub unsafe fn emit_rex_Register_Register(this: *mut Self, p1: Register, p2: Register, size: i32) {
        if size == kInt64Size {
            Self::emit_rex_64_Register_Register(this, p1, p2);
        } else {
            Self::emit_optional_rex_32_Register_Register(this, p1, p2);
        }
    }

    /// Emits the 0x0F escape byte if the opcode lives in legacy map 1. Only a
    /// legacy REX prefix needs this: a REX2 prefix carries the map in its M0 bit
    /// and must be the last byte before the opcode.
    #[inline]
    pub unsafe fn emit_legacy_map_escape(this: *mut Self, m: Assembler_Rex2MapID) {
        if m == Self::kRex2Map1 {
            Self::emit(this, 0x0F);
        }
    }

    /// emit_rex2_or_rex[_64|_32](operands..., m) emits everything between the
    /// legacy prefixes and the opcode of an instruction whose opcode lives in
    /// legacy map {m} -- kRex2Map0 for a one-byte opcode, kRex2Map1 for a
    /// 0x0F-escaped one:
    ///   - a single REX2 prefix, if any operand references r16-r31. REX2 encodes
    ///     the map itself, so it replaces the 0x0F escape byte.
    ///   - otherwise the legacy REX prefix, followed by the 0x0F escape byte if
    ///     {m} is kRex2Map1.
    /// The caller emits only the opcode, so the prefix and the escape byte cannot
    /// get out of sync. Any legacy prefix (0x66/0xF2/0xF3/segment override) must
    /// already have been emitted; REX and REX2 both come last.
    ///
    /// REX2 has a single map bit, so instructions in the 0x0F38 and 0x0F3A maps
    /// cannot use these helpers at all -- they need a VEX or EVEX encoding to
    /// reach the extended GPRs.
    ///
    /// Unlike the emit_rex_* helpers these do not accept an XMMRegister yet: the
    /// underlying emit_rex2_* emitters only take a GPR in the reg field.
    #[inline]
    pub unsafe fn emit_rex2_or_rex(this: *mut Self, size: i32, m: Assembler_Rex2MapID) {
        // Without operands there is no EGPR to encode, so REX2 is never needed.
        Self::emit_rex(this, size);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_Operand(this: *mut Self, p1: Operand, size: i32, m: Assembler_Rex2MapID) {
        Self::emit_rex_Operand(this, p1, size);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_Register(this: *mut Self, p1: Register, size: i32, m: Assembler_Rex2MapID) {
        Self::emit_rex_Register(this, p1, size);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_Register_Operand(
        this: *mut Self,
        p1: Register,
        p2: Operand,
        size: i32,
        m: Assembler_Rex2MapID,
    ) {
        Self::emit_rex_Register_Operand(this, p1, p2, size);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_Register_Register(
        this: *mut Self,
        p1: Register,
        p2: Register,
        size: i32,
        m: Assembler_Rex2MapID,
    ) {
        Self::emit_rex_Register_Register(this, p1, p2, size);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_64(this: *mut Self, m: Assembler_Rex2MapID) {
        Self::emit_rex_64(this);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_64_Operand(this: *mut Self, p1: Operand, m: Assembler_Rex2MapID) {
        Self::emit_rex_64_Operand(this, p1);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_64_Register(this: *mut Self, p1: Register, m: Assembler_Rex2MapID) {
        Self::emit_rex_64_Register(this, p1);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_64_Register_Operand(
        this: *mut Self,
        p1: Register,
        p2: Operand,
        m: Assembler_Rex2MapID,
    ) {
        Self::emit_rex_64_Register_Operand(this, p1, p2);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_64_Register_Register(
        this: *mut Self,
        p1: Register,
        p2: Register,
        m: Assembler_Rex2MapID,
    ) {
        Self::emit_rex_64_Register_Register(this, p1, p2);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_32_Register(this: *mut Self, p1: Register, m: Assembler_Rex2MapID) {
        Self::emit_rex_32(this, p1);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_32_Register_Operand(
        this: *mut Self,
        p1: Register,
        p2: Operand,
        m: Assembler_Rex2MapID,
    ) {
        Self::emit_rex_32_Operand(this, p1, p2);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_32_Register_Register(
        this: *mut Self,
        p1: Register,
        p2: Register,
        m: Assembler_Rex2MapID,
    ) {
        Self::emit_rex_32_Register(this, p1, p2);
        Self::emit_legacy_map_escape(this, m);
    }

    /// As emit_rex2_or_rex_32, but the REX prefix is omitted entirely when it
    /// would be all-zero. Only the REX fallback is optional: a REX2 prefix is
    /// always emitted when an operand needs one.
    #[inline]
    pub unsafe fn emit_optional_rex2_or_rex_32_Operand(this: *mut Self, p1: Operand, m: Assembler_Rex2MapID) {
        Self::emit_optional_rex_32(this, p1);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_optional_rex2_or_rex_32_Register(this: *mut Self, p1: Register, m: Assembler_Rex2MapID) {
        Self::emit_optional_rex_32_Register(this, p1);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_optional_rex2_or_rex_32_Register_Operand(
        this: *mut Self,
        p1: Register,
        p2: Operand,
        m: Assembler_Rex2MapID,
    ) {
        Self::emit_optional_rex_32_Register_Operand(this, p1, p2);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_optional_rex2_or_rex_32_Register_Register(
        this: *mut Self,
        p1: Register,
        p2: Register,
        m: Assembler_Rex2MapID,
    ) {
        Self::emit_optional_rex_32_Register_Register(this, p1, p2);
        Self::emit_legacy_map_escape(this, m);
    }

    /// Emit vex prefix
    #[inline]
    pub unsafe fn emit_vex2_byte0(this: *mut Self) { Self::emit(this, 0xc5); }

    #[inline]
    pub unsafe fn emit_vex3_byte0(this: *mut Self) { Self::emit(this, 0xc4); }

    /// Emit the ModR/M byte, and optionally the SIB byte and
    /// 1- or 4-byte offset for a memory operand.  Also encodes
    /// the second operand of the operation, a register or operation
    /// subcode, into the reg field of the ModR/M byte.
    #[inline]
    pub unsafe fn emit_operand_Register(this: *mut Self, reg: Register, adr: Operand) {
        Self::emit_operand(this, reg.low_bits(), adr);
    }

    /// Emit a ModR/M byte with registers coded in the reg and rm_reg fields.
    #[inline]
    pub unsafe fn emit_modrm_Register(this: *mut Self, reg: Register, rm_reg: Register) {
        Self::emit(this, (0xC0 | (reg.low_bits() << 3) | rm_reg.low_bits()) as u8);
    }

    /// Emit a ModR/M byte with an operation subcode in the reg field and
    /// a register in the rm_reg field.
    #[inline]
    pub unsafe fn emit_modrm(this: *mut Self, code: i32, rm_reg: Register) {
        Self::emit(this, (0xC0 | (code << 3) | rm_reg.low_bits()) as u8);
    }

    /// Arithmetics
    #[inline]
    pub unsafe fn emit_add_Register_Register_i32(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_Register(this, 3, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_add_Register_Immediate_i32(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_Register(this, 0, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_add_Register_Operand_i32(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 3, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_add(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Self::arithmetic_op(this, 1, src, dst, size);
    }

    #[inline]
    pub unsafe fn emit_add_Immediate(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 0, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_adc_Register(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_Register(this, 0x13, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_adc_Immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_Register(this, 2, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_adc(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x13, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and_Register(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_Register(this, 0x23, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x23, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and_Immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_Register(this, 4, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and_Operand(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 4, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_Register_Register_i32(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_Register(this, 0x3B, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_Register_Register_i32(this: *mut Self, dst: Register, src: Register, size: i32) {
        // /* cmp */ 3 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 9;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::emit_cmp_Register_Register_i32(this, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_Register_Operand_i32(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x3B, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_Register_Operand_i32(this: *mut Self, dst: Register, src: Operand, size: i32) {
        // /* cmp */ 8 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 14;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::emit_cmp_Register_Operand_i32(this, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Self::arithmetic_op(this, 0x39, src, dst, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp(this: *mut Self, dst: Operand, src: Register, size: i32) {
        // /* cmp */ 8 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 14;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::emit_cmp(this, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_Register_Immediate_i32(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_Register(this, 7, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_Register_Immediate_i32(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        // /* cmpl */ 7 + /* jcc */ 6
        // /* cmpq */ 11 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 9i32.wrapping_add(size);
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::emit_cmp_Register_Immediate_i32(this, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_Immediate(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 7, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_Immediate(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        // cmp can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::emit_cmp_Immediate(this, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or_Register_Register_i32(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_Register(this, 0x0B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or_Register_Operand_i32(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x0B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Self::arithmetic_op(this, 9, src, dst, size);
    }

    #[inline]
    pub unsafe fn emit_or_Register_Immediate_i32(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_Register(this, 1, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or_Immediate(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 1, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sbb_Register(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_Register(this, 0x1b, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sbb_Immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_Register(this, 3, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sbb(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x1b, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub_Register_Register_i32(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_Register(this, 0x2B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub_Register_Immediate_i32(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_Register(this, 5, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub_Register_Operand_i32(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x2B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Self::arithmetic_op(this, 0x29, src, dst, size);
    }

    #[inline]
    pub unsafe fn emit_sub_Immediate(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 5, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_Register_Register_i32(this: *mut Self, dst: Register, src: Register, size: i32) {
        // /* test */ 3 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 9;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::emit_test_Register_Register_i32(this, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_Register_Immediate_i32(this: *mut Self, reg: Register, mask: Immediate, size: i32) {
        // /* testl */ 7 + /* jcc */ 6
        // /* testq */ 11 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 9i32.wrapping_add(size);
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::emit_test_Register_Immediate_i32(this, reg, mask, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test(this: *mut Self, op: Operand, reg: Register, size: i32) {
        // /* test */ 8 + /* jcc */ 6
        let kMaxMacroFusionLength: i32 = 14;
        Self::AlignForJCCErratum(this, kMaxMacroFusionLength);
        Self::emit_test(this, op, reg, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_Immediate(this: *mut Self, op: Operand, mask: Immediate, size: i32) {
        // test can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::emit_test_Immediate(this, op, mask, size);
    }

    #[inline]
    pub unsafe fn emit_test_Register_Operand_i32(this: *mut Self, reg: Register, op: Operand, size: i32) {
        Self::emit_test(this, op, reg, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_Register_Operand_i32(this: *mut Self, reg: Register, op: Operand, size: i32) {
        Self::emit_aligned_test(this, op, reg, size);
    }

    #[inline]
    pub unsafe fn emit_xor_Register_Register_i32(this: *mut Self, dst: Register, src: Register, size: i32) {
        if size == kInt64Size && dst.base.code() == src.base.code() {
            // 32 bit operations zero the top 32 bits of 64 bit registers. Therefore
            // there is no need to make this a 64 bit operation.
            Self::arithmetic_op_Register(this, 0x33, dst, src, kInt32Size);
        } else {
            Self::arithmetic_op_Register(this, 0x33, dst, src, size);
        }
    }

    #[inline]
    pub unsafe fn emit_xor_Register_Operand_i32(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x33, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_xor_Register_Immediate_i32(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_Register(this, 6, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_xor_Immediate(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 6, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_xor(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Self::arithmetic_op(this, 0x31, src, dst, size);
    }
}

/// Helper class that ensures that there is enough space for generating
/// instructions and relocation information.  The constructor makes
/// sure that there is enough space and (in debug mode) the destructor
/// checks that we did not generate too much.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnsureSpace {
    pub assembler_: *mut Assembler,
}

impl EnsureSpace {
    #[inline(always)]
    pub unsafe fn new(assembler: *mut Assembler) -> Self {
        let this = Self { assembler_: assembler };
        if Assembler::buffer_overflow(this.assembler_) {
            Assembler::GrowBuffer(this.assembler_);
        }
        this
    }
}
