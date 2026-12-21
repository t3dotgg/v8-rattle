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

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::deque::deque;
use crate::lib::map::{MultimapI32, eq, ne};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::utility::{make_pair, pair};
use crate::lib::variant::{UnionZone, __traits_2, variant_3};
use crate::src::base::cpu::cpu::CPU;
use crate::src::base::enum_set::{CpuFeatureSet, OszcFlags};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::memory::{
    read_unaligned_value, read_unaligned_value_2, read_unaligned_value_3, write_unaligned_value,
    write_unaligned_value_2,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::{
    AssemblerBase, AssemblerBuffer, AssemblerOptions, BufferGrowthStrategy, CPU_FEATURES_SUPPORTED, HeapNumberRequest,
    JumpInfo, SUPPORTS_CETSS, SUPPORTS_SIMD_128,
};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache;
use crate::src::codegen::jump_table_info::JumpTableInfoWriter;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::reloc_info::{ICacheFlushMode, RelocInfo, RelocInfoMode, RelocInfoWriter, WritableRelocInfo};
use crate::src::codegen::safepoint_table_base::SafepointTableBuilderBase;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    Addsd, Addss, Andps, Cvtps2pd, Insertps, Movaps, Movd, Movddup, Movsd, Movss, Movups, Pblendw, Pextrb, Pextrw,
    Pmovsxbw, Pmovsxdq, Pmovsxwd, Pmovzxbw, Pmovzxdq, Pmovzxwd, Pshufb, Pshufhw, Pshuflw, Psllw, Psraw, Psrlq, Psrlw,
    Roundsd, Roundss, Sqrtsd, Ucomisd, Ucomiss, Vaddsd, Vaddss, Vandps, Vcvtps2pd, Vinsertps, Vmovd, Vmovddup, Vmovdqa,
    Vmovdqu, Vmovsd, Vmovss, Vmovups, Vpblendw, Vpextrb, Vpextrw, Vpmovsxbw, Vpmovsxdq, Vpmovsxwd, Vpmovzxbw,
    Vpmovzxdq, Vpmovzxwd, Vpshufb, Vpshufhw, Vpshuflw, Vpsllw, Vpsraw, Vpsrlq, Vpsrlw, Vroundsd, Vroundss, Vsqrtsd,
    Vucomisd, Vucomiss,
};
use crate::src::codegen::x64::register_x64::{
    RAX, RBP, RBX, RCX, RDX, RSP, Register, XMM0, XMM4, XMMRegister, YMM0, YMM4, YMMRegister,
};
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{INT32_SIZE, INT64_SIZE, SYSTEM_POINTER_SIZE, TAGGED_SIZE, WasmCodePointer};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::memcopy::mem_move;
use crate::src::utils::utils::{is_int8, is_uint16, is_uint8};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::SMI_TAG, include::v8_internal::SMI_TAG_MASK, src::base::bits::is_power_of_two_i32,
    src::builtins::builtins::Builtins, src::heap::heap_layout::TrustedHeapLayout, src::utils::utils::is_int32,
};

#[inline]
pub unsafe fn use_apx_setzucc() -> bool { false }

#[inline]
pub unsafe fn use_apx_cmovcc() -> bool { false }

#[inline]
pub unsafe fn use_apx_ccmp() -> bool { false }

#[inline]
pub unsafe fn use_avx10_1() -> bool { false }

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    Overflow = 0,
    NoOverflow = 1,
    Below = 2,
    AboveEqual = 3,
    Equal = 4,
    NotEqual = 5,
    BelowEqual = 6,
    Above = 7,
    Negative = 8,
    Positive = 9,
    ParityEven = 10,
    ParityOdd = 11,
    Less = 12,
    GreaterEqual = 13,
    LessEqual = 14,
    Greater = 15,
}

impl Condition {
    /// aliases
    pub const CARRY: Self = Self::Below;

    pub const NOT_CARRY: Self = Self::AboveEqual;

    pub const ZERO: Self = Self::Equal;

    pub const NOT_ZERO: Self = Self::NotEqual;

    pub const SIGN: Self = Self::Negative;

    pub const NOT_SIGN: Self = Self::Positive;

    /// Unified cross-platform condition names/aliases.
    pub const EQUAL: Self = Self::Equal;

    pub const NOT_EQUAL: Self = Self::NotEqual;

    pub const LESS_THAN: Self = Self::Less;

    pub const GREATER_THAN: Self = Self::Greater;

    pub const LESS_THAN_EQUAL: Self = Self::LessEqual;

    pub const GREATER_THAN_EQUAL: Self = Self::GreaterEqual;

    pub const UNSIGNED_LESS_THAN: Self = Self::Below;

    pub const UNSIGNED_GREATER_THAN: Self = Self::Above;

    pub const UNSIGNED_LESS_THAN_EQUAL: Self = Self::BelowEqual;

    pub const UNSIGNED_GREATER_THAN_EQUAL: Self = Self::AboveEqual;

    pub const OVERFLOW: Self = Self::Overflow;

    pub const NO_OVERFLOW: Self = Self::NoOverflow;

    pub const ZERO_: Self = Self::Equal;

    pub const NOT_ZERO_: Self = Self::NotEqual;
}

impl Condition {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Overflow as i32 || number > Self::Greater as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Returns the equivalent of !cc.
#[inline]
pub unsafe fn negate_condition(cc: Condition) -> Condition { Condition::from_raw(cc as i32 ^ 1) }

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RoundingMode {
    RoundToNearest = 0,
    RoundDown = 1,
    RoundUp = 2,
    RoundToZero = 3,
}

impl RoundingMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::RoundToZero as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OszcBit {
    CF = 0,
    ZF = 1,
    SF = 2,
    OF = 3,
}

// -----------------------------------------------------------------------------
// Machine instruction Immediates

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Immediate {
    pub value: i32,
    pub rmode: RelocInfoMode,
}

impl Immediate {
    #[inline]
    pub unsafe fn new(value: i32) -> Self { Self { value, rmode: RelocInfoMode::NO_INFO } }

    #[inline]
    pub unsafe fn with_rmode(value: i32, rmode: RelocInfoMode) -> Self { Self { value, rmode } }

    #[inline]
    // DCHECK(smi_values_are31_bits());  // Only available for 31-bit SMI.
    pub unsafe fn from_smi(value: TaggedSmi) -> Self {
        Self { value: value.ptr() as i32, rmode: RelocInfoMode::NO_INFO }
    }

    #[inline]
    pub unsafe fn value(self) -> i32 { self.value }

    #[inline]
    pub unsafe fn rmode(self) -> RelocInfoMode { self.rmode }
}

const _: () = assert!(
    size_of::<Immediate>() <= SYSTEM_POINTER_SIZE as usize,
    "Immediate must be small enough to pass it by value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Immediate64 {
    pub value: isize,
    pub rmode: RelocInfoMode,
}

impl Immediate64 {
    #[inline]
    pub unsafe fn new(value: isize) -> Self { Self { value, rmode: RelocInfoMode::NO_INFO } }

    #[inline]
    pub unsafe fn with_rmode(value: isize, rmode: RelocInfoMode) -> Self { Self { value, rmode } }

    #[inline]
    pub unsafe fn new_usize(value: usize, rmode: RelocInfoMode) -> Self { Self { value: value as isize, rmode } }
}

// -----------------------------------------------------------------------------
// Machine instruction Operands

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScaleFactor {
    Times1 = 0,
    Times2 = 1,
    Times4 = 2,
    Times8 = 3,
}

impl ScaleFactor {
    pub const TIMES_INT_SIZE: Self = Self::Times4;

    pub const TIMES_HALF_SYSTEM_POINTER_SIZE: Self = Self::Times4;

    pub const TIMES_SYSTEM_POINTER_SIZE: Self = Self::Times8;

    pub const TIMES_TAGGED_SIZE: Self = Self::Times4;

    pub const TIMES_EXTERNAL_POINTER_SIZE: Self = Self::Times4;
}

impl ScaleFactor {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i8) -> Self {
        if number < Self::Times1 as i8 || number > Self::Times8 as i8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operand {
    pub memory: MemoryOperand,
}

impl Operand {
    #[inline(always)]
    pub unsafe fn label_value(&self) -> Ptr<LabelOperand> { Ptr::new(&raw const self.memory as *mut LabelOperand) }
}
const _: () = assert!(offset_of!(LabelOperand, is_label_operand) == offset_of!(MemoryOperand, is_label_operand));
const _: () = assert!(offset_of!(LabelOperand, rex) == offset_of!(MemoryOperand, rex));
const _: () = assert!(
    size_of::<usize>() == SYSTEM_POINTER_SIZE as usize,
    "Length must have native word size to avoid spurious reloads after writing it."
);
const _: () = assert!(
    offset_of!(MemoryOperand, len) % SYSTEM_POINTER_SIZE as usize == 0,
    "Length must be aligned for fast access."
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelOperand {
    /// The first two fields are shared in {LabelOperand} and {MemoryOperand},
    /// but cannot be pulled out of the union, because otherwise the compiler
    /// introduces additional padding between them and the union, increasing the
    /// size unnecessarily.
    pub is_label_operand: bool,
    /// REX prefix, always zero for label operands.
    pub rex: u8,
    /// Used for rip + offset + addend operands.
    pub addend: i8,
    pub label: Ptr<Label>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryOperand {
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
    pub unsafe fn construct(&self, base: Register, disp: i32) {
        self.m().memory = MemoryOperand { is_label_operand: false, rex: 0, buf: [0; 6], len: 1 };
        // rsp/r12(/r20/r28 in APX_F) as base register always requires a SIB byte.
        if base.low_bits() == 4 {
            self.set_sib(ScaleFactor::Times1, RSP, base);
        }
        // rbp/r13(/r21/r29 in APX_F) as base register without a displacement must
        // be done using mod = 01 with a displacement of 0.
        if disp == 0 && base.low_bits() != 5 {
            self.set_modrm(0, base);
        } else if is_int8(disp as isize) {
            self.set_modrm(1, base);
            self.set_disp8(disp);
        } else {
            self.set_modrm(2, base);
            self.set_disp32(disp);
        }
    }

    /// [base + index*scale + disp/r]
    #[inline(always)]
    pub unsafe fn construct_with_index(&self, base: Register, index: Register, scale: ScaleFactor, disp: i32) {
        self.m().memory = MemoryOperand { is_label_operand: false, rex: 0, buf: [0; 6], len: 1 };
        // DCHECK(index != rsp);
        self.set_sib(scale, index, base);
        if disp == 0 && base.low_bits() != 5 {
            // This call to set_modrm doesn't overwrite the REX.B (or REX.X) bits
            // possibly set by set_sib.
            self.set_modrm(0, RSP);
        } else if is_int8(disp as isize) {
            self.set_modrm(1, RSP);
            self.set_disp8(disp);
        } else {
            self.set_modrm(2, RSP);
            self.set_disp32(disp);
        }
    }

    /// [index*scale + disp/r]
    #[inline(always)]
    pub unsafe fn construct_with_scale(&self, index: Register, scale: ScaleFactor, disp: i32) {
        self.m().memory = MemoryOperand { is_label_operand: false, rex: 0, buf: [0; 6], len: 1 };
        // The encoding generated by this constructor is longer than the
        // {register, displacement} constructor above. Hence only use this if the
        // scale factor is >1.
        // We could dynamically check this and do what the other constructor does,
        // but that adds unnecessary checks to a very commonly used constructor in
        // the Assembler, which should be as fast as possible.
        rt::dcheck!(!matches!(scale, ScaleFactor::Times1));
        // DCHECK(index != rsp);
        self.set_modrm(0, RSP);
        self.set_sib(scale, index, RBP);
        self.set_disp32(disp);
    }

    /// [rip + disp/r]
    #[inline(always)]
    pub unsafe fn new(label: Ptr<Label>, addend: i32) -> Self {
        let this = Self { memory: MemoryOperand { is_label_operand: false, rex: 0, buf: [0; 6], len: 1 } };
        rt::dcheck!(!label.is_null());
        rt::dcheck!(addend == 0 || (is_int8(addend as isize) && label.is_bound()));
        *this.label_value().m() = LabelOperand { is_label_operand: true, rex: 0, addend: 0, label: Ptr::null() };
        this.label_value().m().label = label;
        this.label_value().m().addend = addend as i8;
        this
    }

    #[inline(always)]
    pub unsafe fn is_label_operand(self) -> bool {
        // Since this field is in the common initial sequence of {label} and
        // {memory}, the access is valid regardless of the active union member.
        self.memory.is_label_operand
    }

    #[inline(always)]
    pub unsafe fn rex(self) -> u8 {
        // Since both fields are in the common initial sequence of {label} and
        // {memory}, the access is valid regardless of the active union member.
        // Label operands always have a REX prefix of zero.
        self.memory.rex
    }

    #[inline(always)]
    // DCHECK(!is_label_operand());
    pub unsafe fn memory(&self) -> Ptr<MemoryOperand> { self.memory.p() }

    #[inline(always)]
    // DCHECK(is_label_operand());
    pub unsafe fn label(&self) -> Ptr<LabelOperand> { self.label_value() }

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
    pub unsafe fn to_evex_cd8(&self, cd8_scale: u8) -> Self {
        // N is 0 ("no scaling") or a power of two.
        rt::dcheck!((cd8_scale as i32 & (cd8_scale as i32 - 1)) == 0);
        // N == 0: no compressed-displacement scaling requested.
        if cd8_scale == 0 {
            return *self;
        }
        // RIP-relative (label) operands are mod==00/rm==101 disp32 — no disp8 form
        // exists, so CD8 scaling never applies. Leave unchanged and let
        // emit_operand emit the RIP-relative disp32.
        if self.is_label_operand() {
            return *self;
        }
        // mod==00: no displacement (or a no-base disp32 that cannot shrink without
        // changing meaning); mod==11: register-direct r/m.
        let mod_ = ((self.memory.buf[0] & 0xc0) as i32 >> 6) as u8;
        if mod_ == 0 || mod_ == 3 {
            return *self;
        }
        // Read the current (unscaled) displacement. mod==01 stores a raw disp8 in
        // the last byte; mod==10 stores a disp32 in the last four bytes.
        let is_disp8 = mod_ == 1;
        let disp: i32 = if is_disp8 {
            let disp8: i8 = self.memory.buf.p().cast::<u8>().add(self.memory.len).sub(1).cast::<i8>().read_unaligned();
            disp8 as i32
        } else {
            self.memory.buf.p().cast::<u8>().add(self.memory.len).sub(4).cast::<i32>().read_unaligned()
        };
        // disp is not a multiple of N, so it cannot be represented as disp8*N.
        if (disp & (cd8_scale as i32 - 1)) != 0 {
            if is_disp8 {
                // EVEX has no un-scaled 8-bit displacement: any mod==01 disp8 is
                // decoded as disp8*N. An operand built with a raw disp8 (the generic
                // Operand ctors are EVEX-unaware) would therefore be misinterpreted
                // here, so promote it to a disp32, which EVEX does not scale: switch
                // mod=01 -> mod=10, drop the disp8 byte and append the full 32-bit
                // value.
                let mut new_operand = *self;
                new_operand.memory.buf[0] = (new_operand.memory.buf[0] & 0x3f) | (2 << 6);
                new_operand.memory.len = new_operand.memory.len.wrapping_sub(1);
                new_operand.set_disp32(disp);
                return new_operand;
            }
            // Already an (unscaled) disp32 — nothing to do.
            return *self;
        }
        // disp is a multiple of N; the compressed byte is disp/N. If it doesn't fit
        // in an int8, keep the (unscaled) disp32 form.
        let cdisp8 = disp / cd8_scale as i32;
        if !is_int8(cdisp8 as isize) {
            return *self;
        }
        // Emit disp8*N: set mod=10 -> mod=01 and store disp/N in a single byte,
        // shrinking a disp32 by dropping its trailing 3 bytes.
        let mut new_operand = *self;
        new_operand.memory.buf[0] = (new_operand.memory.buf[0] & 0x3f) | (1 << 6);
        if !is_disp8 {
            new_operand.memory.len = new_operand.memory.len.wrapping_sub(3);
        }
        *new_operand.memory.buf.p().cast::<u8>().add(new_operand.memory.len.wrapping_sub(1)).m() = cdisp8 as u8;
        new_operand
    }

    #[inline(always)]
    pub unsafe fn set_modrm(&self, mod_: i32, rm_reg: Register) {
        rt::dcheck!(!self.is_label_operand());
        // DCHECK(is_uint2(mod));
        self.m().memory.buf[0] = ((mod_ << 6) | rm_reg.low_bits()) as u8;
        // Set REX.B to the high bit of rm.code().
        self.m().memory.rex |= rm_reg.high_bit() as u8;
    }

    #[inline(always)]
    pub unsafe fn set_sib(&self, scale: ScaleFactor, index: Register, base: Register) {
        // DCHECK(is_uint2(scale));
        // Use SIB with no index register only for base rsp or r12(plus r20 or r28
        // if APX_F is enabled). Otherwise we would skip the SIB byte entirely.
        // DCHECK(index != rsp || base.low_bits() == 0x4);
        self.m().memory.buf[1] = (((scale as i32) << 6) | (index.low_bits() << 3) | base.low_bits()) as u8;
        self.m().memory.rex |= ((index.high_bit() << 1) | base.high_bit()) as u8;
        self.m().memory.len = 2;
    }

    #[inline(always)]
    pub unsafe fn set_disp8(&self, disp: i32) {
        rt::dcheck!(is_int8(disp as isize));
        *self.memory.buf.p().cast::<u8>().add(self.memory.len).m() = disp as u8;
        self.m().memory.len = self.memory.len.wrapping_add(size_of::<i8>());
    }

    #[inline(always)]
    pub unsafe fn set_disp32(&self, disp: i32) {
        let p = self.memory.buf.p().cast::<u8>().add(self.memory.len).raw() as usize;
        write_unaligned_value(p, disp);
        self.m().memory.len = self.memory.len.wrapping_add(size_of::<i32>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operand256 {
    pub base: Operand,
}

rt::derives!(Operand256, base: Operand);

impl Operand256 {
    /// [base + index*scale + disp/r]
    #[inline(always)]
    pub unsafe fn construct(&self, base: Register, index: Register, scale: ScaleFactor, disp: i32) {
        Operand::construct_with_index(self, base, index, scale, disp);
    }
}

const _: () = assert!(
    size_of::<Operand>() <= (2 * SYSTEM_POINTER_SIZE) as usize,
    "Operand must be small enough to pass it by value"
);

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
    pub assm: Ptr<Assembler>,
    /// Values, pc offsets of entries.
    pub entries: MultimapI32,
}

impl ConstPool {
    #[inline]
    pub unsafe fn destroy(&self) { self.entries.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, assm: Ptr<Assembler>) {
        self.m().assm = assm;
        self.entries.construct();
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.entries.empty() }

    /// Number of bytes taken up by the displacement of rip-relative addressing.
    /// 32-bit displacement.
    pub const RIP_RELATIVE_DISP_SIZE: i32 = 4;

    /// Distance between the address of the displacement in the rip-relative move
    /// instruction and the head address of the instruction.
    /// REX Opcode ModRM Displacement
    pub const MOVE_RIP_RELATIVE_DISP_OFFSET: i32 = 3;

    /// Distance between the address of the imm64 in the 'movq reg, imm64'
    /// instruction and the head address of the instruction.
    /// REX Opcode imm64
    pub const MOVE_IMM64_OFFSET: i32 = 2;

    /// A mask for rip-relative move instruction.
    pub const MOVE_RIP_RELATIVE_MASK: u32 = 0x00C7FFFB;

    /// The bits for a rip-relative move instruction after mask.
    pub const MOVE_RIP_RELATIVE_INSTR: u32 = 0x00058B48;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assembler {
    pub base: AssemblerBase,
    /// code generation
    pub reloc_info_writer: RelocInfoWriter,
    /// Internal reference positions, required for (potential) patching in
    /// grow_buffer(); contains only those internal references whose labels
    /// are already bound.
    pub internal_reference_positions: deque<i32>,
    pub constpool: ConstPool,
    pub builtin_jump_table_info_writer: JumpTableInfoWriter,
}

rt::derives!(Assembler, base: AssemblerBase);
const _: () = assert!(AssemblerBase::MINIMAL_BUFFER_SIZE >= 2 * Assembler::GAP);

/// VEX prefix encodings.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SIMDPrefix {
    NoPrefix = 0,
    _66 = 1,
    F3 = 2,
    F2 = 3,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AssemblerVectorLength {
    L128 = 0,
    L256 = 4,
}

impl AssemblerVectorLength {
    pub const LIG: Self = Self::L128;

    pub const LZ: Self = Self::L128;
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VexW {
    W0 = 0,
    W1 = 0x80,
}

impl VexW {
    pub const WIG: Self = Self::W0;
}

pub type LeadingOpcode = u32;
impl Assembler {
    pub const _0_F: LeadingOpcode = 1;
    pub const _0_F38: LeadingOpcode = 2;
    pub const _0_F3_A: LeadingOpcode = 3;
    /// EVEX only (FP16).
    pub const MAP5: LeadingOpcode = 5;
    /// EVEX only (FP16).
    pub const MAP6: LeadingOpcode = 6;
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OpMask {
    _0 = 0,
    _1 = 1,
    _2 = 2,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MaskingType {
    Merging = 0,
    Zeroing = 0x80,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AssemblerTupleType {
    Full,
    FullMem,
    Mem128,
    Tuple1_Scalar_b,
    Tuple1_Scalar_w,
    Tuple1_Scalar,
    Tuple1_Fixed_32,
    Tuple1_Fixed_64,
    Tuple2,
    Half,
    HalfMem,
    QuarterMem,
    Movddup,
    NoValue,
}

/// REX2 prefix encodings.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rex2MapID {
    Rex2Map0 = 0,
    Rex2Map1 = 0x80,
}

impl Assembler {
    /// We check before assembling an instruction that there is sufficient
    /// space to write an instruction and its relocation information.
    /// The relocation writer's position must be GAP bytes above the end of
    /// the generated instructions. This leaves enough space for the
    /// longest possible x64 instruction, 15 bytes, and the longest possible
    /// relocation information encoding, RelocInfoWriter::kMaxLength == 16.
    /// (There is a 15 byte limit on x64 instruction length that rules out some
    /// otherwise valid instructions.)
    /// This allows for a single, fast space check per instruction.
    pub const GAP: i32 = 32;

    /// For compatibility with assemblers that require a zone.
    #[inline]
    pub unsafe fn construct_zone(
        &self,
        p1: Ptr<variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>>,
        options: Ptr<AssemblerOptions>,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(buffer.p());
        self.construct(options, unique_ptr::new_move(buffer.p()));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ASSEMBLER_VTABLE));
        self.builtin_jump_table_info_writer.destroy();
        self.constpool.destroy();
        self.internal_reference_positions.destroy::<128, 128>();
        AssemblerBase::destroy(self);
    }

    /// get_code emits any pending (non-emitted) code and fills the descriptor desc.
    pub const NO_HANDLER_TABLE: i32 = 0;
}

pub static NO_SAFEPOINT_TABLE: rt::Const<Ptr<SafepointTableBuilderBase>> = rt::Const::new(Ptr::null());

impl Assembler {
    /// Distance between the address of the code target in the call instruction
    /// and the return address pushed on the stack.
    pub const CALL_TARGET_ADDRESS_OFFSET: i32 = 4;

    /// Convenience wrapper for code without safepoint or handler tables.
    #[inline]
    pub unsafe fn get_code(&self, isolate: Ptr<LocalIsolate>, desc: Ptr<CodeDesc>) {
        self.get_code_with_safepoint_table_builder(isolate, desc, *NO_SAFEPOINT_TABLE.p(), Self::NO_HANDLER_TABLE);
    }

    /// Number of bytes taken up by the branch target in the code.
    /// 32-bit displacement.
    pub const SPECIAL_TARGET_SIZE: i32 = 4;

    #[inline]
    pub unsafe fn adcq<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitAdc<Ps1>,
    {
        <Self as EmitAdc<Ps1>>::emit_adc(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn addl<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAdd<Ps0, Ps1>,
    {
        <Self as EmitAdd<Ps0, Ps1>>::emit_add(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn addq<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAdd<Ps0, Ps1>,
    {
        <Self as EmitAdd<Ps0, Ps1>>::emit_add(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn aligned_cmpl<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAlignedCmp<Ps0, Ps1>,
    {
        <Self as EmitAlignedCmp<Ps0, Ps1>>::emit_aligned_cmp(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn aligned_cmpq<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAlignedCmp<Ps0, Ps1>,
    {
        <Self as EmitAlignedCmp<Ps0, Ps1>>::emit_aligned_cmp(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn aligned_testl<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAlignedTest<Ps0, Ps1>,
    {
        <Self as EmitAlignedTest<Ps0, Ps1>>::emit_aligned_test(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn aligned_testq<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAlignedTest<Ps0, Ps1>,
    {
        <Self as EmitAlignedTest<Ps0, Ps1>>::emit_aligned_test(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn andl<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAnd<Ps0, Ps1>,
    {
        <Self as EmitAnd<Ps0, Ps1>>::emit_and(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn andl_register<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitAndRegister<Ps1>,
    {
        <Self as EmitAndRegister<Ps1>>::emit_and(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn andq<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAnd<Ps0, Ps1>,
    {
        <Self as EmitAnd<Ps0, Ps1>>::emit_and(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn andq_register<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitAndRegister<Ps1>,
    {
        <Self as EmitAndRegister<Ps1>>::emit_and(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn cmp_tagged<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitCmp<Ps0, Ps1>,
    {
        <Self as EmitCmp<Ps0, Ps1>>::emit_cmp(self, ps, ps_2, TAGGED_SIZE);
    }

    #[inline]
    pub unsafe fn cmpl<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitCmp<Ps0, Ps1>,
    {
        <Self as EmitCmp<Ps0, Ps1>>::emit_cmp(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn cmpq<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitCmp<Ps0, Ps1>,
    {
        <Self as EmitCmp<Ps0, Ps1>>::emit_cmp(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn decl<Ps0: Copy>(&self, ps: Ps0)
    where
        Self: EmitDec<Ps0>,
    {
        <Self as EmitDec<Ps0>>::emit_dec(self, ps, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn incl<Ps0: Copy>(&self, ps: Ps0)
    where
        Self: EmitInc<Ps0>,
    {
        <Self as EmitInc<Ps0>>::emit_inc(self, ps, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn incq<Ps0: Copy>(&self, ps: Ps0)
    where
        Self: EmitInc<Ps0>,
    {
        <Self as EmitInc<Ps0>>::emit_inc(self, ps, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn mov_tagged<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitMov<Register, Ps1>,
    {
        <Self as EmitMov<Register, Ps1>>::emit_mov(self, ps, ps_2, TAGGED_SIZE);
    }

    #[inline]
    pub unsafe fn movl<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitMov<Ps0, Ps1>,
    {
        <Self as EmitMov<Ps0, Ps1>>::emit_mov(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn movq<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitMov<Ps0, Ps1>,
    {
        <Self as EmitMov<Ps0, Ps1>>::emit_mov(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn movzxbl<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitMovzxb<Ps1>,
    {
        <Self as EmitMovzxb<Ps1>>::emit_movzxb(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn movzxwq<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitMovzxw<Ps1>,
    {
        <Self as EmitMovzxw<Ps1>>::emit_movzxw(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn orl<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitOr<Ps0, Ps1>,
    {
        <Self as EmitOr<Ps0, Ps1>>::emit_or(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn orl_register<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitOr<Register, Ps1>,
    {
        <Self as EmitOr<Register, Ps1>>::emit_or(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn orq_register<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitOr<Register, Ps1>,
    {
        <Self as EmitOr<Register, Ps1>>::emit_or(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn sbbq<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitSbb<Ps1>,
    {
        <Self as EmitSbb<Ps1>>::emit_sbb(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn subl<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitSub<Ps0, Ps1>,
    {
        <Self as EmitSub<Ps0, Ps1>>::emit_sub(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn subq_ps<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitSub<Ps0, Ps1>,
    {
        <Self as EmitSub<Ps0, Ps1>>::emit_sub(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn testl<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitTest<Ps0, Ps1>,
    {
        <Self as EmitTest<Ps0, Ps1>>::emit_test(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn testl_2<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitTest<Ps0, Ps1>,
    {
        <Self as EmitTest<Ps0, Ps1>>::emit_test(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn testq<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitTest<Ps0, Ps1>,
    {
        <Self as EmitTest<Ps0, Ps1>>::emit_test(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn testq_register<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitTest<Register, Ps1>,
    {
        <Self as EmitTest<Register, Ps1>>::emit_test(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn xchgq<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitXchg<Ps1>,
    {
        <Self as EmitXchg<Ps1>>::emit_xchg(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn xorl<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitXorOperand<Ps0, Ps1>,
    {
        <Self as EmitXorOperand<Ps0, Ps1>>::emit_xor(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn xorl_register<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitXor<Ps1>,
    {
        <Self as EmitXor<Ps1>>::emit_xor(self, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn xorq<Ps0: Copy, Ps1: Copy>(&self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitXorOperand<Ps0, Ps1>,
    {
        <Self as EmitXorOperand<Ps0, Ps1>>::emit_xor(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn xorq_register<Ps1: Copy>(&self, ps: Register, ps_2: Ps1)
    where
        Self: EmitXor<Ps1>,
    {
        <Self as EmitXor<Ps1>>::emit_xor(self, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn vsd<Op: Copy>(&self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Op)
    where
        Self: Vinstr<Op>,
    {
        <Self as Vinstr<Op>>::vinstr(self, op, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpbroadcastb_xmm_register<Op: Copy>(&self, dst: XMMRegister, src: Op)
    where
        Self: Vinstr<Op>,
    {
        <Self as Vinstr<Op>>::vinstr(
            self,
            0x78,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpbroadcastb<Op: Copy>(&self, dst: YMMRegister, src: Op)
    where
        Self: VinstrYmmRegister<Op>,
    {
        <Self as VinstrYmmRegister<Op>>::vinstr(
            self,
            0x78,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpbroadcastd_xmm_register<Op: Copy>(&self, dst: XMMRegister, src: Op)
    where
        Self: Vinstr<Op>,
    {
        <Self as Vinstr<Op>>::vinstr(
            self,
            0x58,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpbroadcastd<Op: Copy>(&self, dst: YMMRegister, src: Op)
    where
        Self: VinstrYmmRegister<Op>,
    {
        <Self as VinstrYmmRegister<Op>>::vinstr(
            self,
            0x58,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpbroadcastq<Op: Copy>(&self, dst: XMMRegister, src: Op)
    where
        Self: Vinstr<Op>,
    {
        <Self as Vinstr<Op>>::vinstr(
            self,
            0x59,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpbroadcastq_ymm_register<Op: Copy>(&self, dst: YMMRegister, src: Op)
    where
        Self: VinstrYmmRegister<Op>,
    {
        <Self as VinstrYmmRegister<Op>>::vinstr(
            self,
            0x59,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpbroadcastw_xmm_register<Op: Copy>(&self, dst: XMMRegister, src: Op)
    where
        Self: Vinstr<Op>,
    {
        <Self as Vinstr<Op>>::vinstr(
            self,
            0x79,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpbroadcastw<Op: Copy>(&self, dst: YMMRegister, src: Op)
    where
        Self: VinstrYmmRegister<Op>,
    {
        <Self as VinstrYmmRegister<Op>>::vinstr(
            self,
            0x79,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn emit_ptr<T: Copy>(pc: Ptr<u8>, t: T) -> Ptr<u8> {
        write_unaligned_value(pc.raw() as usize, t);
        pc.add(size_of::<T>())
    }

    #[inline]
    pub unsafe fn emit_rex_p1<P1: Copy>(&self, p1: P1, size: i32)
    where
        Self: EmitRex64<P1> + EmitOptionalRex32<P1>,
    {
        if size == INT64_SIZE {
            <Self as EmitRex64<P1>>::emit_rex_64(self, p1);
        } else {
            // DCHECK_EQ(size, INT32_SIZE);
            <Self as EmitOptionalRex32<P1>>::emit_optional_rex_32(self, p1);
        }
    }

    #[inline]
    pub unsafe fn emit_rex_register<P2: Copy>(&self, p1: Register, p2: P2, size: i32)
    where
        Self: EmitRex64WithReg<P2> + EmitOptionalRex32WithReg<P2>,
    {
        if size == INT64_SIZE {
            <Self as EmitRex64WithReg<P2>>::emit_rex_64(self, p1, p2);
        } else {
            // DCHECK_EQ(size, INT32_SIZE);
            <Self as EmitOptionalRex32WithReg<P2>>::emit_optional_rex_32(self, p1, p2);
        }
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_p1<P1: Copy>(&self, p1: P1, size: i32, m: Rex2MapID)
    where
        Self: EmitRex64<P1> + EmitOptionalRex32<P1>,
    {
        self.emit_rex_p1(p1, size);
        self.emit_legacy_map_escape(m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_register<P2: Copy>(&self, p1: Register, p2: P2, size: i32, m: Rex2MapID)
    where
        Self: EmitRex64WithReg<P2> + EmitOptionalRex32WithReg<P2>,
    {
        self.emit_rex_register(p1, p2, size);
        self.emit_legacy_map_escape(m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_64_p1<P1: Copy>(&self, p1: P1, m: Rex2MapID)
    where
        Self: EmitRex64<P1>,
    {
        <Self as EmitRex64<P1>>::emit_rex_64(self, p1);
        self.emit_legacy_map_escape(m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_64_register<P2: Copy>(&self, p1: Register, p2: P2, m: Rex2MapID)
    where
        Self: EmitRex64WithReg<P2>,
    {
        <Self as EmitRex64WithReg<P2>>::emit_rex_64(self, p1, p2);
        self.emit_legacy_map_escape(m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_32_p2<P2: Copy>(&self, p1: Register, p2: P2, m: Rex2MapID)
    where
        Self: EmitRex32<P2>,
    {
        <Self as EmitRex32<P2>>::emit_rex_32(self, p1, p2);
        self.emit_legacy_map_escape(m);
    }

    /// As emit_rex2_or_rex_32, but the REX prefix is omitted entirely when it
    /// would be all-zero. Only the REX fallback is optional: a REX2 prefix is
    /// always emitted when an operand needs one.
    #[inline]
    pub unsafe fn emit_optional_rex2_or_rex_32<P1: Copy>(&self, p1: P1, m: Rex2MapID)
    where
        Self: EmitOptionalRex32<P1>,
    {
        <Self as EmitOptionalRex32<P1>>::emit_optional_rex_32(self, p1);
        self.emit_legacy_map_escape(m);
    }

    #[inline]
    pub unsafe fn emit_optional_rex2_or_rex_32_register<P2: Copy>(&self, p1: Register, p2: P2, m: Rex2MapID)
    where
        Self: EmitOptionalRex32WithReg<P2>,
    {
        <Self as EmitOptionalRex32WithReg<P2>>::emit_optional_rex_32(self, p1, p2);
        self.emit_legacy_map_escape(m);
    }

    pub unsafe fn fma_instr<Op: Copy>(
        &self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Op,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
    ) where
        Self: EmitVexPrefix<Op> + EmitSseOperand<Op>,
    {
        // DCHECK(is_enabled(FMA3));
        EnsureSpace::new(self.p());
        <Self as EmitVexPrefix<Op>>::emit_vex_prefix(self, dst, src1, src2, l, pp, m, w);
        self.emit(op);
        <Self as EmitSseOperand<Op>>::emit_sse_operand(self, dst, src2);
    }

    pub unsafe fn vinstr_ymm_register_xmm_register<Op: Copy>(
        &self,
        op: u8,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: Op,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) where
        Self: EmitVexPrefix<Op> + EmitSseOperand<Op>,
    {
        // DCHECK(is_enabled(feature));
        // DCHECK(feature == AVX || feature == AVX2 || feature == AVX_VNNI || feature == AVX_VNNI_INT8);
        // DCHECK((std::is_same_v<Reg1, YMMRegister> || std::is_same_v<Reg2, YMMRegister>));
        EnsureSpace::new(self.p());
        <Self as EmitVexPrefix<Op>>::emit_vex_prefix(self, dst.base, src1, src2, AssemblerVectorLength::L256, pp, m, w);
        self.emit(op);
        <Self as EmitSseOperand<Op>>::emit_sse_operand(self, dst.base, src2);
    }

    pub unsafe fn vinstr_ymm_register<Op: Copy>(
        &self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Op,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) where
        Self: EmitVexPrefix<Op> + EmitSseOperand<Op>,
    {
        // DCHECK(is_enabled(feature));
        // DCHECK(feature == AVX || feature == AVX2 || feature == AVX_VNNI || feature == AVX_VNNI_INT8);
        // DCHECK((std::is_same_v<Reg1, YMMRegister> || std::is_same_v<Reg2, YMMRegister>));
        EnsureSpace::new(self.p());
        <Self as EmitVexPrefix<Op>>::emit_vex_prefix(
            self,
            dst.base,
            src1.base,
            src2,
            AssemblerVectorLength::L256,
            pp,
            m,
            w,
        );
        self.emit(op);
        <Self as EmitSseOperand<Op>>::emit_sse_operand(self, dst.base, src2);
    }

    #[inline]
    pub unsafe fn adcq_register(&self, ps: Register, ps_2: Register) { self.emit_adc(ps, ps_2, INT64_SIZE); }

    #[inline]
    pub unsafe fn addl_register(&self, ps: Register, ps_2: Operand) { self.emit_add_operand(ps, ps_2, INT32_SIZE); }

    pub unsafe fn andl_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).andl_register::<Register>(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn andq_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).andq_register::<Register>(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn cmpl_operand(&self, ps: Operand, ps_2: Register) {
        self.emit_cmp_operand_operand(ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn cmpxchgl(&self, ps: Operand, ps_2: Register) { self.emit_cmpxchg(ps, ps_2, INT32_SIZE); }

    #[inline]
    pub unsafe fn cmpxchgq(&self, ps: Operand, ps_2: Register) { self.emit_cmpxchg(ps, ps_2, INT64_SIZE); }

    #[inline]
    pub unsafe fn decq(&self, ps: Register) { self.emit_dec(ps, INT64_SIZE); }

    #[inline]
    pub unsafe fn divl(&self, ps: Register) { self.emit_div(ps, INT32_SIZE); }

    #[inline]
    pub unsafe fn divq(&self, ps: Register) { self.emit_div(ps, INT64_SIZE); }

    #[inline]
    pub unsafe fn idivl(&self, ps: Register) { self.emit_idiv(ps, INT32_SIZE); }

    #[inline]
    pub unsafe fn idivq(&self, ps: Register) { self.emit_idiv(ps, INT64_SIZE); }

    #[inline]
    pub unsafe fn imull(&self, ps: Operand) { self.emit_imul_operand(ps, INT32_SIZE); }

    #[inline]
    pub unsafe fn imull_register_with_2_ps(&self, ps: Register, ps_2: Operand, ps_3: Immediate) {
        self.emit_imul_operand_register_immediate(ps, ps_2, ps_3, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn imull_register_with_ps(&self, ps: Register, ps_2: Operand) {
        self.emit_imul_operand_register(ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn imull_register_with_2_ps_register(&self, ps: Register, ps_2: Register, ps_3: Immediate) {
        self.emit_imul_register_immediate(ps, ps_2, ps_3, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn imull_register_with_ps_register(&self, ps: Register, ps_2: Register) {
        self.emit_imul_register(ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn imull_register(&self, ps: Register) { self.emit_imul(ps, INT32_SIZE); }

    #[inline]
    pub unsafe fn imulq(&self, ps: Operand) { self.emit_imul_operand(ps, INT64_SIZE); }

    #[inline]
    pub unsafe fn imulq_register_with_2_ps(&self, ps: Register, ps_2: Operand, ps_3: Immediate) {
        self.emit_imul_operand_register_immediate(ps, ps_2, ps_3, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn imulq_register_with_ps(&self, ps: Register, ps_2: Operand) {
        self.emit_imul_operand_register(ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn imulq_register_with_2_ps_register(&self, ps: Register, ps_2: Register, ps_3: Immediate) {
        self.emit_imul_register_immediate(ps, ps_2, ps_3, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn imulq_register_with_ps_register(&self, ps: Register, ps_2: Register) {
        self.emit_imul_register(ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn imulq_register(&self, ps: Register) { self.emit_imul(ps, INT64_SIZE); }

    #[inline]
    pub unsafe fn leal(&self, ps: Register, ps_2: Operand) { self.emit_lea(ps, ps_2, INT32_SIZE); }

    #[inline]
    pub unsafe fn leaq(&self, ps: Register, ps_2: Operand) { self.emit_lea(ps, ps_2, INT64_SIZE); }

    #[inline]
    pub unsafe fn movzxbq(&self, ps: Register, ps_2: Operand) { self.emit_movzxb(ps, ps_2, INT64_SIZE); }

    #[inline]
    pub unsafe fn movzxbq_register(&self, ps: Register, ps_2: Register) {
        self.emit_movzxb_register(ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn movzxwl(&self, ps: Register, ps_2: Operand) { self.emit_movzxw(ps, ps_2, INT32_SIZE); }

    #[inline]
    pub unsafe fn movzxwl_register(&self, ps: Register, ps_2: Register) {
        self.emit_movzxw_register(ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn notl(&self, ps: Operand) { self.emit_not_operand(ps, INT32_SIZE); }

    #[inline]
    pub unsafe fn notl_register(&self, ps: Register) { self.emit_not(ps, INT32_SIZE); }

    #[inline]
    pub unsafe fn notq(&self, ps: Operand) { self.emit_not_operand(ps, INT64_SIZE); }

    #[inline]
    pub unsafe fn notq_register(&self, ps: Register) { self.emit_not(ps, INT64_SIZE); }

    pub unsafe fn orl_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).orl_register::<Register>(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn orq(&self, ps: Operand, ps_2: Immediate) {
        self.emit_or_operand_operand_immediate(ps, ps_2, INT64_SIZE);
    }

    pub unsafe fn orq_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).orq_register::<Register>(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn sbbl(&self, ps: Register, ps_2: Register) { self.emit_sbb(ps, ps_2, INT32_SIZE); }

    #[inline]
    pub unsafe fn sbbq_register(&self, ps: Register, ps_2: Register) { self.emit_sbb(ps, ps_2, INT64_SIZE); }

    #[inline]
    pub unsafe fn subl_register(&self, ps: Register, ps_2: Operand) { self.emit_sub_operand(ps, ps_2, INT32_SIZE); }

    #[inline]
    pub unsafe fn subq(&self, ps: Operand, ps_2: Immediate) {
        self.emit_sub_operand_operand_immediate(ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn test_tagged(&self, ps: Register, ps_2: Register) { self.emit_test_register(ps, ps_2, TAGGED_SIZE); }

    #[inline]
    pub unsafe fn xchgl(&self, ps: Register, ps_2: Operand) { self.emit_xchg_operand(ps, ps_2, INT32_SIZE); }

    pub unsafe fn xorl_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).xorl_register::<Register>(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn xorq_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).xorq_register::<Register>(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn cfcmovl(&self, cc: Condition, ndd: Register, p1: Register, p2: Operand) {
        self.emit_cfcmov_operand_register(cc, ndd, p1, p2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn cfcmovl_register(&self, cc: Condition, ndd: Register, p1: Register, p2: Register) {
        self.emit_cfcmov_register(cc, ndd, p1, p2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn cfcmovq(&self, cc: Condition, ndd: Register, p1: Register, p2: Operand) {
        self.emit_cfcmov_operand_register(cc, ndd, p1, p2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn cfcmovq_register(&self, cc: Condition, ndd: Register, p1: Register, p2: Register) {
        self.emit_cfcmov_register(cc, ndd, p1, p2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn switch_target_align(&self) { self.code_target_align(); }

    /// Loads a 64-bit immediate into a register, potentially using the constant
    /// pool.
    #[inline]
    pub unsafe fn movq_register(&self, dst: Register, value: isize) { self.movq(dst, Immediate64::new(value)); }

    #[inline]
    pub unsafe fn movq_register_usize(&self, dst: Register, value: usize) {
        self.movq(dst, Immediate64::new(value as isize));
    }

    #[inline]
    pub unsafe fn cmpb(&self, dst: Register, src: Immediate) { self.immediate_arithmetic_op_8_register(7, dst, src); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb(&self, dst: Register, src: Immediate) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmp */ 4 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 10;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.cmpb(dst, src);
    }

    #[inline]
    pub unsafe fn cmpb_register(&self, dst: Register, src: Register) { self.arithmetic_op_8_register(0x3A, dst, src); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_register(&self, dst: Register, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmp */ 3 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.cmpb_register(dst, src);
    }

    #[inline]
    pub unsafe fn cmpb_operand(&self, dst: Register, src: Operand) { self.arithmetic_op_8(0x3A, dst, src); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_operand(&self, dst: Register, src: Operand) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmp */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.cmpb_operand(dst, src);
    }

    #[inline]
    pub unsafe fn cmpb_operand_operand(&self, dst: Operand, src: Register) { self.arithmetic_op_8(0x38, src, dst); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_operand_operand(&self, dst: Operand, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmp */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.cmpb_operand_operand(dst, src);
    }

    #[inline]
    pub unsafe fn cmpb_operand_operand_immediate(&self, dst: Operand, src: Immediate) {
        self.immediate_arithmetic_op_8(7, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_operand_operand_immediate(&self, dst: Operand, src: Immediate) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // cmp can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        self.cmpb_operand_operand_immediate(dst, src);
    }

    #[inline]
    pub unsafe fn cmpw(&self, dst: Operand, src: Immediate) { self.immediate_arithmetic_op_16_operand(7, dst, src); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw(&self, dst: Operand, src: Immediate) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // cmp can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        self.cmpw(dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_register(&self, dst: Register, src: Immediate) { self.immediate_arithmetic_op_16(7, dst, src); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_register(&self, dst: Register, src: Immediate) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmp */ 6 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 12;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.cmpw_register(dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_register_operand(&self, dst: Register, src: Operand) {
        self.arithmetic_op_16_operand(0x3B, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_register_operand(&self, dst: Register, src: Operand) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmp */ 9 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 15;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.cmpw_register_operand(dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_2_registers(&self, dst: Register, src: Register) { self.arithmetic_op_16(0x3B, dst, src); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_2_registers(&self, dst: Register, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmp */ 4 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 10;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.cmpw_2_registers(dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_register_operand_operand(&self, dst: Operand, src: Register) {
        self.arithmetic_op_16_operand(0x39, src, dst);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_register_operand_operand(&self, dst: Operand, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmp */ 9 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 15;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.cmpw_register_operand_operand(dst, src);
    }

    #[inline]
    pub unsafe fn testb(&self, reg: Register, op: Operand) { self.testb_operand_register(op, reg); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb(&self, reg: Register, op: Operand) { self.aligned_testb_operand_register(op, reg); }

    #[inline]
    pub unsafe fn testw(&self, reg: Register, op: Operand) { self.testw_operand_register(op, reg); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw(&self, reg: Register, op: Operand) { self.aligned_testw_operand_register(op, reg); }

    #[inline]
    pub unsafe fn andb(&self, dst: Register, src: Immediate) { self.immediate_arithmetic_op_8_register(4, dst, src); }

    #[inline]
    pub unsafe fn rclq(&self, dst: Register, imm8: Immediate) { self.shift_immediate(dst, imm8, 2, INT64_SIZE); }

    #[inline]
    pub unsafe fn rcrq(&self, dst: Register, imm8: Immediate) { self.shift_immediate(dst, imm8, 3, INT64_SIZE); }

    #[inline]
    pub unsafe fn roll(&self, dst: Operand, imm8: Immediate) { self.shift_operand_immediate(dst, imm8, 0, INT32_SIZE); }

    #[inline]
    pub unsafe fn roll_register(&self, dst: Register, imm8: Immediate) {
        self.shift_immediate(dst, imm8, 0, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn roll_cl(&self, dst: Operand) { self.shift_operand(dst, 0, INT32_SIZE); }

    #[inline]
    pub unsafe fn roll_cl_register(&self, dst: Register) { self.shift(dst, 0, INT32_SIZE); }

    #[inline]
    pub unsafe fn rolq(&self, dst: Operand, imm8: Immediate) { self.shift_operand_immediate(dst, imm8, 0, INT64_SIZE); }

    #[inline]
    pub unsafe fn rolq_register(&self, dst: Register, imm8: Immediate) {
        self.shift_immediate(dst, imm8, 0, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn rolq_cl(&self, dst: Operand) { self.shift_operand(dst, 0, INT64_SIZE); }

    #[inline]
    pub unsafe fn rolq_cl_register(&self, dst: Register) { self.shift(dst, 0, INT64_SIZE); }

    pub unsafe fn rolq_cl_plain(p0: *mut Self, p1: u8) { (*p0).rolq_cl_register(rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn rorl(&self, dst: Operand, imm8: Immediate) { self.shift_operand_immediate(dst, imm8, 1, INT32_SIZE); }

    #[inline]
    pub unsafe fn rorl_register(&self, dst: Register, imm8: Immediate) {
        self.shift_immediate(dst, imm8, 1, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn rorl_cl(&self, dst: Operand) { self.shift_operand(dst, 1, INT32_SIZE); }

    #[inline]
    pub unsafe fn rorl_cl_register(&self, dst: Register) { self.shift(dst, 1, INT32_SIZE); }

    #[inline]
    pub unsafe fn rorq(&self, dst: Operand, imm8: Immediate) { self.shift_operand_immediate(dst, imm8, 1, INT64_SIZE); }

    #[inline]
    pub unsafe fn rorq_register(&self, dst: Register, imm8: Immediate) {
        self.shift_immediate(dst, imm8, 1, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn rorq_cl(&self, dst: Operand) { self.shift_operand(dst, 1, INT64_SIZE); }

    #[inline]
    pub unsafe fn rorq_cl_register(&self, dst: Register) { self.shift(dst, 1, INT64_SIZE); }

    pub unsafe fn rorq_cl_plain(p0: *mut Self, p1: u8) { (*p0).rorq_cl_register(rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn sarl(&self, dst: Operand, imm8: Immediate) { self.shift_operand_immediate(dst, imm8, 7, INT32_SIZE); }

    #[inline]
    pub unsafe fn sarl_register(&self, dst: Register, imm8: Immediate) {
        self.shift_immediate(dst, imm8, 7, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn sarl_cl(&self, dst: Operand) { self.shift_operand(dst, 7, INT32_SIZE); }

    #[inline]
    pub unsafe fn sarl_cl_register(&self, dst: Register) { self.shift(dst, 7, INT32_SIZE); }

    pub unsafe fn sarl_cl_plain(p0: *mut Self, p1: u8) { (*p0).sarl_cl_register(rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn sarq(&self, dst: Operand, imm8: Immediate) { self.shift_operand_immediate(dst, imm8, 7, INT64_SIZE); }

    #[inline]
    pub unsafe fn sarq_register(&self, dst: Register, imm8: Immediate) {
        self.shift_immediate(dst, imm8, 7, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn sarq_cl(&self, dst: Operand) { self.shift_operand(dst, 7, INT64_SIZE); }

    #[inline]
    pub unsafe fn sarq_cl_register(&self, dst: Register) { self.shift(dst, 7, INT64_SIZE); }

    pub unsafe fn sarq_cl_plain(p0: *mut Self, p1: u8) { (*p0).sarq_cl_register(rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shll(&self, dst: Operand, imm8: Immediate) { self.shift_operand_immediate(dst, imm8, 4, INT32_SIZE); }

    #[inline]
    pub unsafe fn shll_register(&self, dst: Register, imm8: Immediate) {
        self.shift_immediate(dst, imm8, 4, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn shll_cl(&self, dst: Operand) { self.shift_operand(dst, 4, INT32_SIZE); }

    #[inline]
    pub unsafe fn shll_cl_register(&self, dst: Register) { self.shift(dst, 4, INT32_SIZE); }

    pub unsafe fn shll_cl_plain(p0: *mut Self, p1: u8) { (*p0).shll_cl_register(rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shlq(&self, dst: Operand, imm8: Immediate) { self.shift_operand_immediate(dst, imm8, 4, INT64_SIZE); }

    #[inline]
    pub unsafe fn shlq_register(&self, dst: Register, imm8: Immediate) {
        self.shift_immediate(dst, imm8, 4, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn shlq_cl(&self, dst: Operand) { self.shift_operand(dst, 4, INT64_SIZE); }

    #[inline]
    pub unsafe fn shlq_cl_register(&self, dst: Register) { self.shift(dst, 4, INT64_SIZE); }

    pub unsafe fn shlq_cl_plain(p0: *mut Self, p1: u8) { (*p0).shlq_cl_register(rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shrl(&self, dst: Operand, imm8: Immediate) { self.shift_operand_immediate(dst, imm8, 5, INT32_SIZE); }

    #[inline]
    pub unsafe fn shrl_register(&self, dst: Register, imm8: Immediate) {
        self.shift_immediate(dst, imm8, 5, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn shrl_cl(&self, dst: Operand) { self.shift_operand(dst, 5, INT32_SIZE); }

    #[inline]
    pub unsafe fn shrl_cl_register(&self, dst: Register) { self.shift(dst, 5, INT32_SIZE); }

    pub unsafe fn shrl_cl_plain(p0: *mut Self, p1: u8) { (*p0).shrl_cl_register(rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shrq(&self, dst: Operand, imm8: Immediate) { self.shift_operand_immediate(dst, imm8, 5, INT64_SIZE); }

    #[inline]
    pub unsafe fn shrq_register(&self, dst: Register, imm8: Immediate) {
        self.shift_immediate(dst, imm8, 5, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn shrq_cl(&self, dst: Operand) { self.shift_operand(dst, 5, INT64_SIZE); }

    #[inline]
    pub unsafe fn shrq_cl_register(&self, dst: Register) { self.shift(dst, 5, INT64_SIZE); }

    pub unsafe fn shrq_cl_plain(p0: *mut Self, p1: u8) { (*p0).shrq_cl_register(rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn subb(&self, dst: Register, src: Immediate) { self.immediate_arithmetic_op_8_register(5, dst, src); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_register(&self, dst: Register, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* test */ 3 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.testb_register(dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_immediate(&self, reg: Register, mask: Immediate) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* test */ 4 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 10;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.testb_immediate(reg, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_operand(&self, op: Operand, mask: Immediate) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // test can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        self.testb_operand(op, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_operand_register(&self, op: Operand, reg: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* test */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.testb_operand_register(op, reg);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_register(&self, dst: Register, src: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* test */ 4 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 10;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.testw_register(dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_immediate(&self, reg: Register, mask: Immediate) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* test */ 6 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 12;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.testw_immediate(reg, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_operand(&self, op: Operand, mask: Immediate) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // test can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        self.testw_operand(op, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_operand_register(&self, op: Operand, reg: Register) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* test */ 9 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 15;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.testw_operand_register(op, reg);
    }

    #[inline]
    pub unsafe fn vpermq(&self, dst: YMMRegister, src: Operand, imm8: u8) {
        self.vinstr_ymm_register(0, dst, YMM0, src, SIMDPrefix::_66, Self::_0_F3_A, VexW::W1, CpuFeature::AVX2);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpermq_ymm_register(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        self.vinstr_ymm_register_ymm_register(
            0,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W1,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    /// Explicitly emit a near call / near jump. The displacement is relative to
    /// the next instructions (which starts at
    /// {pc_offset() + INTRA_SEGMENT_JMP_INSTR_SIZE}).
    pub const INTRA_SEGMENT_JMP_INSTR_SIZE: i32 = 5;

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_jmp(&self, l: Ptr<Label>, distance: LabelDistance) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        let inst_length: i32 = if matches!(distance, LabelDistance::Far) { 6 } else { 2 };
        self.align_for_jcc_erratum(inst_length);
        self.jmp(l, distance);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_j(&self, cc: Condition, l: Ptr<Label>, distance: LabelDistance) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        let inst_length: i32 = if matches!(distance, LabelDistance::Far) { 6 } else { 2 };
        self.align_for_jcc_erratum(inst_length);
        self.j(cc, l, distance);
    }

    /// Compressed-displacement (disp8*N) scale factor N in bytes, per Intel SDM
    /// Vol.2 §2.6.5, Tables 2-34..2-36. {vlen} is the vector length in bytes
    /// (16 for xmm/128-bit, 32 for ymm/256-bit). Broadcast (EVEX.b) is not yet
    /// supported. Most tuple types scale with the vector length; the rest are
    /// constant or depend on the element size selected by EVEX.W.
    #[inline]
    pub unsafe fn tuple_type_to_n(tuple_type: AssemblerTupleType, w: VexW, vlen: i32) -> u8 {
        // Element size for W-dependent tuples: 4 bytes (W0) or 8 bytes (W1).
        let elt: i32 = if matches!(w, VexW::W0) { 4 } else { 8 };
        match tuple_type {
            AssemblerTupleType::Full | AssemblerTupleType::FullMem => vlen as u8,
            AssemblerTupleType::Half | AssemblerTupleType::HalfMem => (vlen / 2) as u8,
            AssemblerTupleType::QuarterMem => (vlen / 4) as u8,
            AssemblerTupleType::Mem128 => 16,
            AssemblerTupleType::Tuple1_Scalar_b => 1,
            AssemblerTupleType::Tuple1_Scalar_w => 2,
            AssemblerTupleType::Tuple1_Scalar => elt as u8,
            AssemblerTupleType::Tuple1_Fixed_32 => 4,
            AssemblerTupleType::Tuple1_Fixed_64 => 8,
            AssemblerTupleType::Tuple2 => (2 * elt) as u8,
            AssemblerTupleType::Movddup => (if vlen == 16 { 8i32 } else { vlen / 2 }) as u8,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn cvtdq2ps_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse_instr_operand(dst, src, 0x0F, 0x5B);
    }

    #[inline]
    pub unsafe fn cvtdq2ps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x5B); }

    #[inline]
    pub unsafe fn cvtps2pd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse_instr_operand(dst, src, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtps2pd(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x5A); }

    #[inline]
    pub unsafe fn rcpps_operand(&self, dst: XMMRegister, src: Operand) { self.sse_instr_operand(dst, src, 0x0F, 0x53); }

    #[inline]
    pub unsafe fn rcpps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x53); }

    #[inline]
    pub unsafe fn rsqrtps_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse_instr_operand(dst, src, 0x0F, 0x52);
    }

    #[inline]
    pub unsafe fn rsqrtps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x52); }

    #[inline]
    pub unsafe fn sqrtps_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse_instr_operand(dst, src, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x51); }

    #[inline]
    pub unsafe fn addps_operand(&self, dst: XMMRegister, src: Operand) { self.sse_instr_operand(dst, src, 0x0F, 0x58); }

    #[inline]
    pub unsafe fn addps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x58); }

    #[inline]
    pub unsafe fn andnps_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse_instr_operand(dst, src, 0x0F, 0x55);
    }

    #[inline]
    pub unsafe fn andnps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x55); }

    #[inline]
    pub unsafe fn andps_operand(&self, dst: XMMRegister, src: Operand) { self.sse_instr_operand(dst, src, 0x0F, 0x54); }

    #[inline]
    pub unsafe fn andps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x54); }

    #[inline]
    pub unsafe fn divps_operand(&self, dst: XMMRegister, src: Operand) { self.sse_instr_operand(dst, src, 0x0F, 0x5E); }

    #[inline]
    pub unsafe fn divps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x5E); }

    #[inline]
    pub unsafe fn maxps_operand(&self, dst: XMMRegister, src: Operand) { self.sse_instr_operand(dst, src, 0x0F, 0x5F); }

    #[inline]
    pub unsafe fn maxps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x5F); }

    #[inline]
    pub unsafe fn minps_operand(&self, dst: XMMRegister, src: Operand) { self.sse_instr_operand(dst, src, 0x0F, 0x5D); }

    #[inline]
    pub unsafe fn minps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x5D); }

    #[inline]
    pub unsafe fn mulps_operand(&self, dst: XMMRegister, src: Operand) { self.sse_instr_operand(dst, src, 0x0F, 0x59); }

    #[inline]
    pub unsafe fn mulps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x59); }

    #[inline]
    pub unsafe fn orps_operand(&self, dst: XMMRegister, src: Operand) { self.sse_instr_operand(dst, src, 0x0F, 0x56); }

    #[inline]
    pub unsafe fn orps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x56); }

    #[inline]
    pub unsafe fn subps_operand(&self, dst: XMMRegister, src: Operand) { self.sse_instr_operand(dst, src, 0x0F, 0x5C); }

    #[inline]
    pub unsafe fn subps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x5C); }

    #[inline]
    pub unsafe fn unpcklps_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse_instr_operand(dst, src, 0x0F, 0x14);
    }

    #[inline]
    pub unsafe fn unpcklps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x14); }

    #[inline]
    pub unsafe fn xorps_operand(&self, dst: XMMRegister, src: Operand) { self.sse_instr_operand(dst, src, 0x0F, 0x57); }

    #[inline]
    pub unsafe fn xorps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x57); }

    #[inline]
    pub unsafe fn addss_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF3, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn addss(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF3, 0x0F, 0x58); }

    #[inline]
    pub unsafe fn cvtss2sd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF3, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtss2sd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF3, 0x0F, 0x5A); }

    #[inline]
    pub unsafe fn divss_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF3, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn divss(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF3, 0x0F, 0x5E); }

    #[inline]
    pub unsafe fn maxss_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF3, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn maxss(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF3, 0x0F, 0x5F); }

    #[inline]
    pub unsafe fn minss_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF3, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn minss(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF3, 0x0F, 0x5D); }

    #[inline]
    pub unsafe fn mulss_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF3, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn mulss(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF3, 0x0F, 0x59); }

    #[inline]
    pub unsafe fn sqrtss_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF3, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtss(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF3, 0x0F, 0x51); }

    #[inline]
    pub unsafe fn subss_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF3, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn subss(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF3, 0x0F, 0x5C); }

    #[inline]
    pub unsafe fn addpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn addpd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x58); }

    #[inline]
    pub unsafe fn andnpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x55);
    }

    #[inline]
    pub unsafe fn andnpd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x55); }

    #[inline]
    pub unsafe fn andpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x54);
    }

    #[inline]
    pub unsafe fn andpd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x54); }

    #[inline]
    pub unsafe fn divpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn divpd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x5E); }

    #[inline]
    pub unsafe fn maxpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn maxpd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x5F); }

    #[inline]
    pub unsafe fn minpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn minpd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x5D); }

    #[inline]
    pub unsafe fn mulpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn mulpd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x59); }

    #[inline]
    pub unsafe fn orpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x56);
    }

    #[inline]
    pub unsafe fn orpd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x56); }

    #[inline]
    pub unsafe fn packssdw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x6B);
    }

    #[inline]
    pub unsafe fn packssdw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x6B); }

    #[inline]
    pub unsafe fn packsswb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x63);
    }

    #[inline]
    pub unsafe fn packsswb(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x63); }

    #[inline]
    pub unsafe fn packuswb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x67);
    }

    #[inline]
    pub unsafe fn packuswb(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x67); }

    #[inline]
    pub unsafe fn paddb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xFC);
    }

    #[inline]
    pub unsafe fn paddb(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xFC); }

    #[inline]
    pub unsafe fn paddd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xFE);
    }

    #[inline]
    pub unsafe fn paddd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xFE); }

    #[inline]
    pub unsafe fn paddq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xD4);
    }

    #[inline]
    pub unsafe fn paddq(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xD4); }

    #[inline]
    pub unsafe fn paddsb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xEC);
    }

    #[inline]
    pub unsafe fn paddsb(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xEC); }

    #[inline]
    pub unsafe fn paddsw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xED);
    }

    #[inline]
    pub unsafe fn paddsw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xED); }

    #[inline]
    pub unsafe fn paddusb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xDC);
    }

    #[inline]
    pub unsafe fn paddusb(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xDC); }

    #[inline]
    pub unsafe fn paddusw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xDD);
    }

    #[inline]
    pub unsafe fn paddusw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xDD); }

    #[inline]
    pub unsafe fn paddw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xFD);
    }

    #[inline]
    pub unsafe fn paddw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xFD); }

    #[inline]
    pub unsafe fn pand_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xDB);
    }

    #[inline]
    pub unsafe fn pand(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xDB); }

    #[inline]
    pub unsafe fn pandn_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xDF);
    }

    #[inline]
    pub unsafe fn pandn(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xDF); }

    #[inline]
    pub unsafe fn pavgb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xE0);
    }

    #[inline]
    pub unsafe fn pavgb(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xE0); }

    #[inline]
    pub unsafe fn pavgw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xE3);
    }

    #[inline]
    pub unsafe fn pavgw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xE3); }

    #[inline]
    pub unsafe fn pcmpeqb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x74);
    }

    #[inline]
    pub unsafe fn pcmpeqb(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x74); }

    #[inline]
    pub unsafe fn pcmpeqd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x76);
    }

    #[inline]
    pub unsafe fn pcmpeqd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x76); }

    #[inline]
    pub unsafe fn pcmpeqw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x75);
    }

    #[inline]
    pub unsafe fn pcmpeqw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x75); }

    #[inline]
    pub unsafe fn pcmpgtb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x64);
    }

    #[inline]
    pub unsafe fn pcmpgtb(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x64); }

    #[inline]
    pub unsafe fn pcmpgtd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x66);
    }

    #[inline]
    pub unsafe fn pcmpgtd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x66); }

    #[inline]
    pub unsafe fn pcmpgtw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x65);
    }

    #[inline]
    pub unsafe fn pcmpgtw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x65); }

    #[inline]
    pub unsafe fn pmaddwd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xF5);
    }

    #[inline]
    pub unsafe fn pmaddwd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xF5); }

    #[inline]
    pub unsafe fn pmaxsw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xEE);
    }

    #[inline]
    pub unsafe fn pmaxsw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xEE); }

    #[inline]
    pub unsafe fn pmaxub_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xDE);
    }

    #[inline]
    pub unsafe fn pmaxub(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xDE); }

    #[inline]
    pub unsafe fn pminsw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xEA);
    }

    #[inline]
    pub unsafe fn pminsw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xEA); }

    #[inline]
    pub unsafe fn pminub_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xDA);
    }

    #[inline]
    pub unsafe fn pminub(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xDA); }

    #[inline]
    pub unsafe fn pmulhuw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xE4);
    }

    #[inline]
    pub unsafe fn pmulhuw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xE4); }

    #[inline]
    pub unsafe fn pmulhw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xE5);
    }

    #[inline]
    pub unsafe fn pmulhw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xE5); }

    #[inline]
    pub unsafe fn pmullw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xD5);
    }

    #[inline]
    pub unsafe fn pmullw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xD5); }

    #[inline]
    pub unsafe fn pmuludq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xF4);
    }

    #[inline]
    pub unsafe fn pmuludq(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xF4); }

    #[inline]
    pub unsafe fn por_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xEB);
    }

    #[inline]
    pub unsafe fn por(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xEB); }

    #[inline]
    pub unsafe fn pslld_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xF2);
    }

    #[inline]
    pub unsafe fn pslld(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xF2); }

    #[inline]
    pub unsafe fn psllq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xF3);
    }

    #[inline]
    pub unsafe fn psllq(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xF3); }

    #[inline]
    pub unsafe fn psllw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xF1);
    }

    #[inline]
    pub unsafe fn psllw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xF1); }

    #[inline]
    pub unsafe fn psrad_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xE2);
    }

    #[inline]
    pub unsafe fn psrad(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xE2); }

    #[inline]
    pub unsafe fn psraw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xE1);
    }

    #[inline]
    pub unsafe fn psraw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xE1); }

    #[inline]
    pub unsafe fn psrld_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xD2);
    }

    #[inline]
    pub unsafe fn psrld(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xD2); }

    #[inline]
    pub unsafe fn psrlq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xD3);
    }

    #[inline]
    pub unsafe fn psrlq(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xD3); }

    #[inline]
    pub unsafe fn psrlw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xD1);
    }

    #[inline]
    pub unsafe fn psrlw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xD1); }

    #[inline]
    pub unsafe fn psubb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xF8);
    }

    #[inline]
    pub unsafe fn psubb(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xF8); }

    #[inline]
    pub unsafe fn psubd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xFA);
    }

    #[inline]
    pub unsafe fn psubd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xFA); }

    #[inline]
    pub unsafe fn psubq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xFB);
    }

    #[inline]
    pub unsafe fn psubq(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xFB); }

    #[inline]
    pub unsafe fn psubsb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xE8);
    }

    #[inline]
    pub unsafe fn psubsb(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xE8); }

    #[inline]
    pub unsafe fn psubsw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xE9);
    }

    #[inline]
    pub unsafe fn psubsw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xE9); }

    #[inline]
    pub unsafe fn psubusb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xD8);
    }

    #[inline]
    pub unsafe fn psubusb(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xD8); }

    #[inline]
    pub unsafe fn psubusw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xD9);
    }

    #[inline]
    pub unsafe fn psubusw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xD9); }

    #[inline]
    pub unsafe fn psubw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xF9);
    }

    #[inline]
    pub unsafe fn psubw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xF9); }

    #[inline]
    pub unsafe fn punpckhbw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x68);
    }

    #[inline]
    pub unsafe fn punpckhbw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x68); }

    #[inline]
    pub unsafe fn punpckhdq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x6A);
    }

    #[inline]
    pub unsafe fn punpckhdq(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x6A); }

    #[inline]
    pub unsafe fn punpckhqdq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x6D);
    }

    #[inline]
    pub unsafe fn punpckhqdq(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x6D); }

    #[inline]
    pub unsafe fn punpckhwd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x69);
    }

    #[inline]
    pub unsafe fn punpckhwd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x69); }

    #[inline]
    pub unsafe fn punpcklbw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x60);
    }

    #[inline]
    pub unsafe fn punpcklbw(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x60); }

    #[inline]
    pub unsafe fn punpckldq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x62);
    }

    #[inline]
    pub unsafe fn punpckldq(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x62); }

    #[inline]
    pub unsafe fn punpcklqdq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x6C);
    }

    #[inline]
    pub unsafe fn punpcklqdq(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x6C); }

    #[inline]
    pub unsafe fn punpcklwd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x61);
    }

    #[inline]
    pub unsafe fn punpcklwd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x61); }

    #[inline]
    pub unsafe fn pxor_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xEF);
    }

    #[inline]
    pub unsafe fn pxor(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xEF); }

    #[inline]
    pub unsafe fn subpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn subpd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x5C); }

    #[inline]
    pub unsafe fn xorpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x57);
    }

    #[inline]
    pub unsafe fn xorpd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x57); }

    #[inline]
    pub unsafe fn addsd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF2, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn addsd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF2, 0x0F, 0x58); }

    #[inline]
    pub unsafe fn cvtsd2ss_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF2, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtsd2ss(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF2, 0x0F, 0x5A); }

    #[inline]
    pub unsafe fn divsd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF2, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn divsd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF2, 0x0F, 0x5E); }

    #[inline]
    pub unsafe fn maxsd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF2, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn maxsd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF2, 0x0F, 0x5F); }

    #[inline]
    pub unsafe fn minsd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF2, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn minsd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF2, 0x0F, 0x5D); }

    #[inline]
    pub unsafe fn mulsd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF2, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn mulsd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF2, 0x0F, 0x59); }

    #[inline]
    pub unsafe fn sqrtsd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF2, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtsd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF2, 0x0F, 0x51); }

    #[inline]
    pub unsafe fn subsd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0xF2, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn subsd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF2, 0x0F, 0x5C); }

    #[inline]
    pub unsafe fn cvtpd2ps_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtpd2ps(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x5A); }

    #[inline]
    pub unsafe fn cvtps2dq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x5B);
    }

    #[inline]
    pub unsafe fn cvtps2dq(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x5B); }

    #[inline]
    pub unsafe fn cvttpd2dq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0xE6);
    }

    #[inline]
    pub unsafe fn cvttpd2dq(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0xE6); }

    #[inline]
    pub unsafe fn sqrtpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtpd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x51); }

    #[inline]
    pub unsafe fn ucomisd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse2_instr_operand(dst, src, 0x66, 0x0F, 0x2E);
    }

    #[inline]
    pub unsafe fn ucomisd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0x66, 0x0F, 0x2E); }

    #[inline]
    pub unsafe fn sse2_instr_u8(&self, reg: XMMRegister, imm8: u8, prefix: u8, escape: u8, opcode: u8, extension: i32) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(extension as i8);
        self.sse2_instr(ext_reg, reg, prefix, escape, opcode);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn pslld_u8(&self, reg: XMMRegister, imm8: u8) { self.sse2_instr_u8(reg, imm8, 0x66, 0x0F, 0x72, 6); }

    #[inline]
    pub unsafe fn psllq_u8(&self, reg: XMMRegister, imm8: u8) { self.sse2_instr_u8(reg, imm8, 0x66, 0x0F, 0x73, 6); }

    #[inline]
    pub unsafe fn psllw_u8(&self, reg: XMMRegister, imm8: u8) { self.sse2_instr_u8(reg, imm8, 0x66, 0x0F, 0x71, 6); }

    #[inline]
    pub unsafe fn psrad_u8(&self, reg: XMMRegister, imm8: u8) { self.sse2_instr_u8(reg, imm8, 0x66, 0x0F, 0x72, 4); }

    #[inline]
    pub unsafe fn psraw_u8(&self, reg: XMMRegister, imm8: u8) { self.sse2_instr_u8(reg, imm8, 0x66, 0x0F, 0x71, 4); }

    #[inline]
    pub unsafe fn psrld_u8(&self, reg: XMMRegister, imm8: u8) { self.sse2_instr_u8(reg, imm8, 0x66, 0x0F, 0x72, 2); }

    #[inline]
    pub unsafe fn psrlq_u8(&self, reg: XMMRegister, imm8: u8) { self.sse2_instr_u8(reg, imm8, 0x66, 0x0F, 0x73, 2); }

    #[inline]
    pub unsafe fn psrlw_u8(&self, reg: XMMRegister, imm8: u8) { self.sse2_instr_u8(reg, imm8, 0x66, 0x0F, 0x71, 2); }

    #[inline]
    pub unsafe fn vaddpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x58, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vaddpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x58, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vaddpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x58,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vandnpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x55, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vandnpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x55, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vandnpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x55,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vandpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x54, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vandpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x54, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vandpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x54,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vdivpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x5E,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vmaxpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x5F,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vminpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminpd_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vinstr_ymm_register(0x5D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x5D,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vmulpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x59, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x59, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x59,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vorpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x56, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vorpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x56, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vorpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x56,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vsubpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x5C,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vxorpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x57, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vxorpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x57, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vxorpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x57,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vpackssdw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x6B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackssdw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x6B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackssdw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x6B,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpacksswb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x63, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpacksswb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x63, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpacksswb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x63,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpackuswb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x67, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackuswb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x67, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackuswb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x67,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpaddb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xFC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xFC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xFC,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpaddd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xFE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xFE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xFE,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpaddq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xD4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xD4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddq_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xD4,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpaddsb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xEC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddsb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xEC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddsb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xEC,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpaddsw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xED, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddsw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xED, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddsw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xED,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpaddusb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xDC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddusb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xDC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddusb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xDC,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpaddusw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xDD, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddusw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xDD, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddusw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xDD,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpaddw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xFD, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xFD, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xFD,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpand_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xDB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpand(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xDB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpand_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xDB,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpandn_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xDF, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpandn(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xDF, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpandn_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xDF,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpavgb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xE0, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpavgb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xE0, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpavgb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xE0,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpavgw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xE3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpavgw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xE3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpavgw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xE3,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpcmpeqb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x74, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x74, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x74,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpcmpeqd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x76, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x76, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x76,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpcmpeqw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x75, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x75, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x75,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpcmpgtb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x64, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x64, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x64,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpcmpgtd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x66, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x66, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x66,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpcmpgtw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x65, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x65, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x65,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmaddwd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xF5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaddwd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xF5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaddwd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xF5,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmaxsw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xEE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xEE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsw_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vinstr_ymm_register(0xEE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpmaxsw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xEE,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmaxub_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xDE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxub(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xDE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxub_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xDE,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpminsw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xEA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xEA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xEA,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpminub_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xDA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminub(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xDA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminub_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xDA,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmulhuw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xE4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulhuw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xE4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulhw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xE5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulhw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xE5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmullw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xD5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmullw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xD5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmullw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xD5,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmuludq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xF4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmuludq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xF4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmuludq_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xF4,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpor_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xEB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpor(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xEB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpor_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xEB,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpsubb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xF8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xF8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xF8,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpsubd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xFA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xFA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xFA,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpsubq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xFB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xFB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubq_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xFB,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpsubsb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xE8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubsb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xE8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubsb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xE8,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpsubsw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xE9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubsw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xE9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubsw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xE9,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpsubusb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xD8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubusb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xD8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubusb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xD8,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpsubusw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xD9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubusw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xD9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubusw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xD9,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpsubw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xF9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xF9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xF9,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpunpckhbw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x68, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhbw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x68, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhdq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x6A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhdq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x6A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhdq_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x6A,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpunpckhqdq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x6D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhqdq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x6D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhwd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x69, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhwd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x69, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklbw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x60, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklbw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x60, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklbw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x60,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpunpckldq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x62, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckldq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x62, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckldq_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x62,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpunpcklqdq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x6C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklqdq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x6C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklwd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x61, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklwd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x61, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpxor_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xEF, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpxor(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xEF, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpxor_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0xEF,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpslld_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xF2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpslld(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xF2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpslld_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        self.vinstr_ymm_register(0xF2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpsllq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xF3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsllq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xF3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsllq_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        self.vinstr_ymm_register(0xF3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpsllw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xF1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsllw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xF1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsllw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        self.vinstr_ymm_register(0xF1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpsrad_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xE2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrad(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xE2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrad_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        self.vinstr_ymm_register(0xE2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpsraw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xE1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsraw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xE1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsraw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        self.vinstr_ymm_register(0xE1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpsrld_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xD2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrld(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xD2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrld_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        self.vinstr_ymm_register(0xD2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpsrlq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xD3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrlq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xD3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrlq_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        self.vinstr_ymm_register(0xD3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpsrlw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0xD1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrlw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0xD1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrlw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        self.vinstr_ymm_register(0xD1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vcvtpd2ps_operand(&self, dst: XMMRegister, src: Operand) { self.vpd_operand(0x5A, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vcvtpd2ps(&self, dst: XMMRegister, src: XMMRegister) { self.vpd(0x5A, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vcvtps2dq_operand(&self, dst: XMMRegister, src: Operand) { self.vpd_operand(0x5B, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vcvtps2dq(&self, dst: XMMRegister, src: XMMRegister) { self.vpd(0x5B, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vcvttpd2dq_operand(&self, dst: XMMRegister, src: Operand) { self.vpd_operand(0xE6, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vcvttpd2dq(&self, dst: XMMRegister, src: XMMRegister) { self.vpd(0xE6, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vsqrtpd_operand(&self, dst: XMMRegister, src: Operand) { self.vpd_operand(0x51, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vsqrtpd(&self, dst: XMMRegister, src: XMMRegister) { self.vpd(0x51, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vucomisd_operand(&self, dst: XMMRegister, src: Operand) { self.vpd_operand(0x2E, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vucomisd(&self, dst: XMMRegister, src: XMMRegister) { self.vpd(0x2E, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vsqrtpd_ymm_register_operand(&self, dst: YMMRegister, src: Operand) {
        self.vpd_2_ymm_registers_operand(0x51, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vsqrtpd_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        self.vpd_2_ymm_registers(0x51, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vcvtpd2ps_operand256(&self, dst: XMMRegister, src: Operand256) {
        self.vpd_ymm_register_operand(0x5A, dst, YMM0, src.base);
    }

    #[inline]
    pub unsafe fn vcvtpd2ps_ymm_register(&self, dst: XMMRegister, src: YMMRegister) {
        self.vpd_ymm_register(0x5A, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vcvtps2dq_ymm_register_operand(&self, dst: YMMRegister, src: Operand) {
        self.vpd_2_ymm_registers_operand(0x5B, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vcvtps2dq_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        self.vpd_2_ymm_registers(0x5B, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vcvttpd2dq_operand256(&self, dst: XMMRegister, src: Operand256) {
        self.vpd_ymm_register_operand(0xE6, dst, YMM0, src.base);
    }

    #[inline]
    pub unsafe fn vcvttpd2dq_ymm_register(&self, dst: XMMRegister, src: YMMRegister) {
        self.vpd_ymm_register(0xE6, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn phaddd_operand(&self, dst: XMMRegister, src: Operand) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x38, 2);
    }

    #[inline]
    pub unsafe fn phaddd(&self, dst: XMMRegister, src: XMMRegister) { self.ssse3_instr(dst, src, 0x66, 0x0F, 0x38, 2); }

    #[inline]
    pub unsafe fn phaddw_operand(&self, dst: XMMRegister, src: Operand) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x38, 1);
    }

    #[inline]
    pub unsafe fn phaddw(&self, dst: XMMRegister, src: XMMRegister) { self.ssse3_instr(dst, src, 0x66, 0x0F, 0x38, 1); }

    #[inline]
    pub unsafe fn pmaddubsw_operand(&self, dst: XMMRegister, src: Operand) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x38, 4);
    }

    #[inline]
    pub unsafe fn pmaddubsw(&self, dst: XMMRegister, src: XMMRegister) {
        self.ssse3_instr(dst, src, 0x66, 0x0F, 0x38, 4);
    }

    #[inline]
    pub unsafe fn pmulhrsw_operand(&self, dst: XMMRegister, src: Operand) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x0B);
    }

    #[inline]
    pub unsafe fn pmulhrsw(&self, dst: XMMRegister, src: XMMRegister) {
        self.ssse3_instr(dst, src, 0x66, 0x0F, 0x38, 0x0B);
    }

    #[inline]
    pub unsafe fn pshufb_operand(&self, dst: XMMRegister, src: Operand) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0);
    }

    #[inline]
    pub unsafe fn pshufb(&self, dst: XMMRegister, src: XMMRegister) { self.ssse3_instr(dst, src, 0x66, 0x0F, 0x38, 0); }

    #[inline]
    pub unsafe fn psignb_operand(&self, dst: XMMRegister, src: Operand) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x38, 8);
    }

    #[inline]
    pub unsafe fn psignb(&self, dst: XMMRegister, src: XMMRegister) { self.ssse3_instr(dst, src, 0x66, 0x0F, 0x38, 8); }

    #[inline]
    pub unsafe fn psignd_operand(&self, dst: XMMRegister, src: Operand) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x0A);
    }

    #[inline]
    pub unsafe fn psignd(&self, dst: XMMRegister, src: XMMRegister) {
        self.ssse3_instr(dst, src, 0x66, 0x0F, 0x38, 0x0A);
    }

    #[inline]
    pub unsafe fn psignw_operand(&self, dst: XMMRegister, src: Operand) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x38, 9);
    }

    #[inline]
    pub unsafe fn psignw(&self, dst: XMMRegister, src: XMMRegister) { self.ssse3_instr(dst, src, 0x66, 0x0F, 0x38, 9); }

    #[inline]
    pub unsafe fn pabsb_operand(&self, dst: XMMRegister, src: Operand) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x1C);
    }

    #[inline]
    pub unsafe fn pabsb(&self, dst: XMMRegister, src: XMMRegister) {
        self.ssse3_instr(dst, src, 0x66, 0x0F, 0x38, 0x1C);
    }

    #[inline]
    pub unsafe fn pabsd_operand(&self, dst: XMMRegister, src: Operand) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x1E);
    }

    #[inline]
    pub unsafe fn pabsd(&self, dst: XMMRegister, src: XMMRegister) {
        self.ssse3_instr(dst, src, 0x66, 0x0F, 0x38, 0x1E);
    }

    #[inline]
    pub unsafe fn pabsw_operand(&self, dst: XMMRegister, src: Operand) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x1D);
    }

    #[inline]
    pub unsafe fn pabsw(&self, dst: XMMRegister, src: XMMRegister) {
        self.ssse3_instr(dst, src, 0x66, 0x0F, 0x38, 0x1D);
    }

    #[inline]
    pub unsafe fn packusdw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x2B);
    }

    #[inline]
    pub unsafe fn packusdw(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x2B);
    }

    #[inline]
    pub unsafe fn pcmpeqq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x29);
    }

    #[inline]
    pub unsafe fn pcmpeqq(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x29);
    }

    #[inline]
    pub unsafe fn pmaxsb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x3C);
    }

    #[inline]
    pub unsafe fn pmaxsb(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x3C);
    }

    #[inline]
    pub unsafe fn pmaxsd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x3D);
    }

    #[inline]
    pub unsafe fn pmaxsd(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x3D);
    }

    #[inline]
    pub unsafe fn pmaxud_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x3F);
    }

    #[inline]
    pub unsafe fn pmaxud(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x3F);
    }

    #[inline]
    pub unsafe fn pmaxuw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x3E);
    }

    #[inline]
    pub unsafe fn pmaxuw(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x3E);
    }

    #[inline]
    pub unsafe fn pminsb_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x38);
    }

    #[inline]
    pub unsafe fn pminsb(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x38);
    }

    #[inline]
    pub unsafe fn pminsd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x39);
    }

    #[inline]
    pub unsafe fn pminsd(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x39);
    }

    #[inline]
    pub unsafe fn pminud_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x3B);
    }

    #[inline]
    pub unsafe fn pminud(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x3B);
    }

    #[inline]
    pub unsafe fn pminuw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x3A);
    }

    #[inline]
    pub unsafe fn pminuw(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x3A);
    }

    #[inline]
    pub unsafe fn pmuldq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x28);
    }

    #[inline]
    pub unsafe fn pmuldq(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x28);
    }

    #[inline]
    pub unsafe fn pmulld_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x40);
    }

    #[inline]
    pub unsafe fn pmulld(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x40);
    }

    #[inline]
    pub unsafe fn pmovsxbw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x20);
    }

    #[inline]
    pub unsafe fn pmovsxbw(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x20);
    }

    #[inline]
    pub unsafe fn pmovsxdq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x25);
    }

    #[inline]
    pub unsafe fn pmovsxdq(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x25);
    }

    #[inline]
    pub unsafe fn pmovsxwd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x23);
    }

    #[inline]
    pub unsafe fn pmovsxwd(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x23);
    }

    #[inline]
    pub unsafe fn pmovzxbd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x31);
    }

    #[inline]
    pub unsafe fn pmovzxbd(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x31);
    }

    #[inline]
    pub unsafe fn pmovzxbw_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x30);
    }

    #[inline]
    pub unsafe fn pmovzxbw(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x30);
    }

    #[inline]
    pub unsafe fn pmovzxdq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x35);
    }

    #[inline]
    pub unsafe fn pmovzxdq(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x35);
    }

    #[inline]
    pub unsafe fn pmovzxwd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x33);
    }

    #[inline]
    pub unsafe fn pmovzxwd(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x33);
    }

    #[inline]
    pub unsafe fn ptest_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x17);
    }

    #[inline]
    pub unsafe fn ptest(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x17);
    }

    #[inline]
    pub unsafe fn pblendvb(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x10);
    }

    #[inline]
    pub unsafe fn blendvps_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x14);
    }

    #[inline]
    pub unsafe fn blendvps(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x14);
    }

    #[inline]
    pub unsafe fn blendvpd_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x15);
    }

    #[inline]
    pub unsafe fn blendvpd(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x38, 0x15);
    }

    #[inline]
    pub unsafe fn extractps(&self, dst: Operand, src: XMMRegister, imm8: u8) {
        self.sse4_instr_operand_operand(dst, src, 0x66, 0x0F, 0x3A, 0x17, imm8 as i8);
    }

    #[inline]
    pub unsafe fn extractps_register(&self, dst: Register, src: XMMRegister, imm8: u8) {
        self.sse4_instr_register_register(dst, src, 0x66, 0x0F, 0x3A, 0x17, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrb(&self, dst: Operand, src: XMMRegister, imm8: u8) {
        self.sse4_instr_operand_operand(dst, src, 0x66, 0x0F, 0x3A, 0x14, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrb_register(&self, dst: Register, src: XMMRegister, imm8: u8) {
        self.sse4_instr_register_register(dst, src, 0x66, 0x0F, 0x3A, 0x14, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrd(&self, dst: Operand, src: XMMRegister, imm8: u8) {
        self.sse4_instr_operand_operand(dst, src, 0x66, 0x0F, 0x3A, 0x16, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrd_register(&self, dst: Register, src: XMMRegister, imm8: u8) {
        self.sse4_instr_register_register(dst, src, 0x66, 0x0F, 0x3A, 0x16, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrw(&self, dst: Operand, src: XMMRegister, imm8: u8) {
        self.sse4_instr_operand_operand(dst, src, 0x66, 0x0F, 0x3A, 0x15, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrw_register(&self, dst: Register, src: XMMRegister, imm8: u8) {
        self.sse4_instr_register_register(dst, src, 0x66, 0x0F, 0x3A, 0x15, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pcmpgtq_operand(&self, dst: XMMRegister, src: Operand) {
        self.sse4_2_instr_operand(dst, src, 0x66, 0x0F, 0x38, 0x37);
    }

    #[inline]
    pub unsafe fn pcmpgtq(&self, dst: XMMRegister, src: XMMRegister) {
        self.sse4_2_instr(dst, src, 0x66, 0x0F, 0x38, 0x37);
    }

    #[inline]
    pub unsafe fn vphaddd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vphaddd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vphaddw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vphaddw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vphaddw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vinstr_ymm_register(1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpmaddubsw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaddubsw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaddubsw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            4,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmulhrsw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x0B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulhrsw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x0B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulhrsw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x0B,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpshufb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpshufb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpshufb_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vinstr_ymm_register(0, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpshufb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpsignb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            8,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpsignd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x0A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x0A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x0A,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpsignw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            9,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpackusdw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x2B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackusdw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x2B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackusdw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x2B,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpcmpeqq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x29, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x29, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqq_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x29,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmaxsb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x3C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x3C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x3C,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmaxsd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x3D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x3D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x3D,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmaxud_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x3F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxud(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x3F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxud_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x3F,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmaxuw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x3E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxuw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x3E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxuw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x3E,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpminsb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x38, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x38, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsb_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x38,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpminsd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x39, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x39, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x39,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpminud_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x3B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminud(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x3B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminud_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vinstr_ymm_register(0x3B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpminud_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x3B,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpminuw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x3A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminuw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x3A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminuw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x3A,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmuldq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x28, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmuldq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x28, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmuldq_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x28,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmulld_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x40, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulld(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x40, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulld_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x40,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpcmpgtq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x37, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x37, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtq_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x37,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpabsb_operand(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0x1C, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsb(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x1C, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsb_ymm_register_operand(&self, dst: YMMRegister, src: Operand) {
        self.vinstr_ymm_register(0x1C, dst, YMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX2);
    }

    #[inline]
    pub unsafe fn vpabsb_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x1C,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpabsd_operand(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0x1E, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsd(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x1E, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsd_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x1E,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpabsw_operand(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0x1D, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsw(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x1D, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsw_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x1D,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpblendvb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        self.vinstr(0x4C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        self.emit((mask.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vpblendvb_ymm_register(
        &self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        mask: YMMRegister,
    ) {
        self.vinstr_ymm_register_ymm_register(
            0x4C,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
            CpuFeature::AVX2,
        );
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        self.emit((mask.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vblendvps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        self.vinstr(0x4A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        self.emit((mask.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vblendvps_ymm_register(
        &self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        mask: YMMRegister,
    ) {
        self.vinstr_ymm_register_ymm_register(
            0x4A,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
            CpuFeature::AVX,
        );
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        self.emit((mask.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vblendvpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: XMMRegister) {
        self.vinstr(0x4B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        self.emit((mask.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vblendvpd_ymm_register(
        &self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        mask: YMMRegister,
    ) {
        self.vinstr_ymm_register_ymm_register(
            0x4B,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
            CpuFeature::AVX,
        );
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        self.emit((mask.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vpmovsxbw_operand(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0x20, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxbw(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x20, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxdq_operand(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0x25, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxdq(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x25, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxwd_operand(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0x23, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxwd(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x23, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbd_operand(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0x31, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbd(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x31, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbw_operand(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0x30, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbw(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x30, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxdq_operand(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0x35, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxdq(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x35, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxwd_operand(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0x33, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxwd(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x33, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vptest_operand(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0x17, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vptest(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x17, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxbw_ymm_register(&self, dst: YMMRegister, src: Operand) {
        self.vinstr_ymm_register_xmm_register(
            0x20,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovsxbw_ymm_register_xmm_register(&self, dst: YMMRegister, src: XMMRegister) {
        self.vinstr_ymm_register_xmm_register(
            0x20,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovsxdq_ymm_register(&self, dst: YMMRegister, src: Operand) {
        self.vinstr_ymm_register_xmm_register(
            0x25,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovsxdq_ymm_register_xmm_register(&self, dst: YMMRegister, src: XMMRegister) {
        self.vinstr_ymm_register_xmm_register(
            0x25,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovsxwd_ymm_register(&self, dst: YMMRegister, src: Operand) {
        self.vinstr_ymm_register_xmm_register(
            0x23,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovsxwd_ymm_register_xmm_register(&self, dst: YMMRegister, src: XMMRegister) {
        self.vinstr_ymm_register_xmm_register(
            0x23,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxbd_ymm_register(&self, dst: YMMRegister, src: Operand) {
        self.vinstr_ymm_register_xmm_register(
            0x31,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxbd_ymm_register_xmm_register(&self, dst: YMMRegister, src: XMMRegister) {
        self.vinstr_ymm_register_xmm_register(
            0x31,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxbw_ymm_register(&self, dst: YMMRegister, src: Operand) {
        self.vinstr_ymm_register_xmm_register(
            0x30,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxbw_ymm_register_xmm_register(&self, dst: YMMRegister, src: XMMRegister) {
        self.vinstr_ymm_register_xmm_register(
            0x30,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxdq_ymm_register(&self, dst: YMMRegister, src: Operand) {
        self.vinstr_ymm_register_xmm_register(
            0x35,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxdq_ymm_register_xmm_register(&self, dst: YMMRegister, src: XMMRegister) {
        self.vinstr_ymm_register_xmm_register(
            0x35,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxwd_ymm_register(&self, dst: YMMRegister, src: Operand) {
        self.vinstr_ymm_register_xmm_register(
            0x33,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vpmovzxwd_ymm_register_xmm_register(&self, dst: YMMRegister, src: XMMRegister) {
        self.vinstr_ymm_register_xmm_register(
            0x33,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX2,
        );
    }

    #[inline]
    pub unsafe fn vptest_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x17,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vptest_ymm_register_operand(&self, dst: YMMRegister, src: Operand) {
        self.vinstr_ymm_register(0x17, dst, YMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vextractps(&self, dst: Operand, src: XMMRegister, imm8: u8) {
        self.vinstr_operand(0x17, src, XMM0, dst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vextractps_register(&self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr(0x17, src, XMM0, idst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpextrb(&self, dst: Operand, src: XMMRegister, imm8: u8) {
        self.vinstr_operand(0x14, src, XMM0, dst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpextrb_register(&self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr(0x14, src, XMM0, idst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpextrd(&self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr(0x16, src, XMM0, idst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpextrw(&self, dst: Operand, src: XMMRegister, imm8: u8) {
        self.vinstr_operand(0x15, src, XMM0, dst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpextrw_register(&self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr(0x15, src, XMM0, idst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    pub unsafe fn pinsrw_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).pinsrw(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrw_plain_operand(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        (*p0).pinsrw_operand(rt::same_bytes(p1), p2, p3)
    }

    pub unsafe fn pinsrb_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).pinsrb(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrb_plain_operand(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        (*p0).pinsrb_operand(rt::same_bytes(p1), p2, p3)
    }

    pub unsafe fn pinsrd_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).pinsrd(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrd_plain_operand(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        (*p0).pinsrd_operand(rt::same_bytes(p1), p2, p3)
    }

    pub unsafe fn pinsrq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).pinsrq(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrq_plain_operand(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        (*p0).pinsrq_operand(rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn cmpeqpd_operand(&self, dst: XMMRegister, src: Operand) { self.cmppd_operand(dst, src, 0); }

    #[inline]
    pub unsafe fn cmpeqpd(&self, dst: XMMRegister, src: XMMRegister) { self.cmppd(dst, src, 0); }

    #[inline]
    pub unsafe fn cmpeqps_operand(&self, dst: XMMRegister, src: Operand) { self.cmpps_operand(dst, src, 0); }

    #[inline]
    pub unsafe fn cmpeqps(&self, dst: XMMRegister, src: XMMRegister) { self.cmpps(dst, src, 0); }

    #[inline]
    pub unsafe fn cmpltpd_operand(&self, dst: XMMRegister, src: Operand) { self.cmppd_operand(dst, src, 1); }

    #[inline]
    pub unsafe fn cmpltpd(&self, dst: XMMRegister, src: XMMRegister) { self.cmppd(dst, src, 1); }

    #[inline]
    pub unsafe fn cmpltps_operand(&self, dst: XMMRegister, src: Operand) { self.cmpps_operand(dst, src, 1); }

    #[inline]
    pub unsafe fn cmpltps(&self, dst: XMMRegister, src: XMMRegister) { self.cmpps(dst, src, 1); }

    #[inline]
    pub unsafe fn cmplepd_operand(&self, dst: XMMRegister, src: Operand) { self.cmppd_operand(dst, src, 2); }

    #[inline]
    pub unsafe fn cmplepd(&self, dst: XMMRegister, src: XMMRegister) { self.cmppd(dst, src, 2); }

    #[inline]
    pub unsafe fn cmpleps_operand(&self, dst: XMMRegister, src: Operand) { self.cmpps_operand(dst, src, 2); }

    #[inline]
    pub unsafe fn cmpleps(&self, dst: XMMRegister, src: XMMRegister) { self.cmpps(dst, src, 2); }

    #[inline]
    pub unsafe fn cmpunordpd_operand(&self, dst: XMMRegister, src: Operand) { self.cmppd_operand(dst, src, 3); }

    #[inline]
    pub unsafe fn cmpunordpd(&self, dst: XMMRegister, src: XMMRegister) { self.cmppd(dst, src, 3); }

    #[inline]
    pub unsafe fn cmpunordps_operand(&self, dst: XMMRegister, src: Operand) { self.cmpps_operand(dst, src, 3); }

    #[inline]
    pub unsafe fn cmpunordps(&self, dst: XMMRegister, src: XMMRegister) { self.cmpps(dst, src, 3); }

    #[inline]
    pub unsafe fn cmpneqpd_operand(&self, dst: XMMRegister, src: Operand) { self.cmppd_operand(dst, src, 4); }

    #[inline]
    pub unsafe fn cmpneqpd(&self, dst: XMMRegister, src: XMMRegister) { self.cmppd(dst, src, 4); }

    #[inline]
    pub unsafe fn cmpneqps_operand(&self, dst: XMMRegister, src: Operand) { self.cmpps_operand(dst, src, 4); }

    #[inline]
    pub unsafe fn cmpneqps(&self, dst: XMMRegister, src: XMMRegister) { self.cmpps(dst, src, 4); }

    #[inline]
    pub unsafe fn cmpnltpd_operand(&self, dst: XMMRegister, src: Operand) { self.cmppd_operand(dst, src, 5); }

    #[inline]
    pub unsafe fn cmpnltpd(&self, dst: XMMRegister, src: XMMRegister) { self.cmppd(dst, src, 5); }

    #[inline]
    pub unsafe fn cmpnltps_operand(&self, dst: XMMRegister, src: Operand) { self.cmpps_operand(dst, src, 5); }

    #[inline]
    pub unsafe fn cmpnltps(&self, dst: XMMRegister, src: XMMRegister) { self.cmpps(dst, src, 5); }

    #[inline]
    pub unsafe fn cmpnlepd_operand(&self, dst: XMMRegister, src: Operand) { self.cmppd_operand(dst, src, 6); }

    #[inline]
    pub unsafe fn cmpnlepd(&self, dst: XMMRegister, src: XMMRegister) { self.cmppd(dst, src, 6); }

    #[inline]
    pub unsafe fn cmpnleps_operand(&self, dst: XMMRegister, src: Operand) { self.cmpps_operand(dst, src, 6); }

    #[inline]
    pub unsafe fn cmpnleps(&self, dst: XMMRegister, src: XMMRegister) { self.cmpps(dst, src, 6); }

    #[inline]
    pub unsafe fn movhlps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x12); }

    #[inline]
    pub unsafe fn movlhps(&self, dst: XMMRegister, src: XMMRegister) { self.sse_instr(dst, src, 0x0F, 0x16); }

    #[inline]
    pub unsafe fn vfmadd132pd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x98, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd132pd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x98, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd132ps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x98, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd132ps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x98, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd132sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x99, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd132sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x99, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd132ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x99, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd132ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x99, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd213pd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xa8, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd213pd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xa8, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd213ps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xa8, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd213ps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xa8, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd213sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xa9, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd213sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xa9, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd213ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xa9, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd213ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xa9, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd231pd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xb8, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd231pd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xb8, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd231ps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xb8, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd231ps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xb8, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd231sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xb9, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd231sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xb9, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmadd231ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xb9, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd231ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xb9, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmsub132sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x9b, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmsub132sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x9b, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmsub132ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x9b, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmsub132ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x9b, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmsub213sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xab, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmsub213sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xab, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmsub213ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xab, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmsub213ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xab, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmsub231sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xbb, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmsub231sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xbb, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfmsub231ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xbb, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmsub231ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xbb, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd132pd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x9c, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd132pd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x9c, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd132ps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x9c, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd132ps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x9c, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd132sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x9d, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd132sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x9d, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd132ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x9d, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd132ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x9d, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd213pd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xac, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd213pd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xac, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd213ps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xac, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd213ps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xac, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd213sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xad, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd213sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xad, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd213ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xad, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd213ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xad, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd231pd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xbc, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd231pd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xbc, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd231ps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xbc, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd231ps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xbc, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd231sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xbd, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd231sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xbd, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmadd231ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xbd, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmadd231ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xbd, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmsub132sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x9f, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmsub132sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x9f, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmsub132ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0x9f, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmsub132ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0x9f, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmsub213sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xaf, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmsub213sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xaf, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmsub213ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xaf, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmsub213ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xaf, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmsub231sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xbf, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmsub231sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xbf, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W1);
    }

    #[inline]
    pub unsafe fn vfnmsub231ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.fma_instr(0xbf, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfnmsub231ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.fma_instr(0xbf, dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
    }

    #[inline]
    pub unsafe fn vfmadd132ps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0x98,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132ps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0x98,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213ps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0xa8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213ps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0xa8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231ps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0xb8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231ps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0xb8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132ps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0x9c,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132ps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0x9c,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0xac,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0xac,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231ps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0xbc,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231ps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0xbc,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132pd_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0x98,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132pd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0x98,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213pd_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0xa8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213pd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0xa8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231pd_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0xb8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231pd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0xb8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132pd_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0x9c,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132pd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0x9c,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213pd_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0xac,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213pd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0xac,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231pd_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.fma_instr_operand(
            0xbc,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231pd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.fma_instr_ymm_register(
            0xbc,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vmovsd_xmm_register(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vsd(0x10, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmovsd(&self, dst: XMMRegister, src: Operand) { self.vsd(0x10, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vmovsd_operand(&self, dst: Operand, src: XMMRegister) { self.vsd(0x11, src, XMM0, dst); }

    #[inline]
    pub unsafe fn vcvtdq2ps_operand(&self, dst: XMMRegister, src2: Operand) { self.vps_operand(0x5B, dst, XMM0, src2); }

    #[inline]
    pub unsafe fn vcvtdq2ps(&self, dst: XMMRegister, src2: XMMRegister) { self.vps(0x5B, dst, XMM0, src2); }

    #[inline]
    pub unsafe fn vcvtdq2ps_ymm_register_operand(&self, dst: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x5B, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vcvtdq2ps_ymm_register(&self, dst: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x5B, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vcvtps2pd_operand(&self, dst: XMMRegister, src2: Operand) { self.vps_operand(0x5A, dst, XMM0, src2); }

    #[inline]
    pub unsafe fn vcvtps2pd(&self, dst: XMMRegister, src2: XMMRegister) { self.vps(0x5A, dst, XMM0, src2); }

    #[inline]
    pub unsafe fn vcvtps2pd_ymm_register_operand(&self, dst: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x5A, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vcvtps2pd_ymm_register(&self, dst: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x5A, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vrcpps_operand(&self, dst: XMMRegister, src2: Operand) { self.vps_operand(0x53, dst, XMM0, src2); }

    #[inline]
    pub unsafe fn vrcpps(&self, dst: XMMRegister, src2: XMMRegister) { self.vps(0x53, dst, XMM0, src2); }

    #[inline]
    pub unsafe fn vrcpps_ymm_register_operand(&self, dst: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x53, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vrcpps_ymm_register(&self, dst: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x53, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vrsqrtps_operand(&self, dst: XMMRegister, src2: Operand) { self.vps_operand(0x52, dst, XMM0, src2); }

    #[inline]
    pub unsafe fn vrsqrtps(&self, dst: XMMRegister, src2: XMMRegister) { self.vps(0x52, dst, XMM0, src2); }

    #[inline]
    pub unsafe fn vrsqrtps_ymm_register_operand(&self, dst: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x52, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vrsqrtps_ymm_register(&self, dst: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x52, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vsqrtps_operand(&self, dst: XMMRegister, src2: Operand) { self.vps_operand(0x51, dst, XMM0, src2); }

    #[inline]
    pub unsafe fn vsqrtps(&self, dst: XMMRegister, src2: XMMRegister) { self.vps(0x51, dst, XMM0, src2); }

    #[inline]
    pub unsafe fn vsqrtps_ymm_register_operand(&self, dst: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x51, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vsqrtps_ymm_register(&self, dst: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x51, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vaddps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vps_operand(0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vps(0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vps_operand(0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vps(0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vps_operand(0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vps(0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vps_operand(0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vps(0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vps_operand(0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vps(0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vps_operand(0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vps(0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vps_operand(0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vps(0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vps_operand(0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vps(0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vps_operand(0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vps(0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vps_operand(0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vps(0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vps_operand(0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vps(0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vps_ymm_register_operand(0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vps_ymm_register(0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vhaddps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vsd(0x7c, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vhaddps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vsd(0x7c, dst, src1, src2);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn vhaddps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vsd_operand(0x7c, dst, src1, src2);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn vhaddps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vsd_ymm_register(0x7c, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x58, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vaddss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x58, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtss2sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5A, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtss2sd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5A, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5E, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5E, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5F, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5F, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5D, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5D, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x59, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x59, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsqrtss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x51, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsqrtss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x51, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5C, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5C, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vaddsd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x58, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vaddsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x58, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtsd2ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5A, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtsd2ss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5A, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivsd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5E, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5E, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxsd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5F, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5F, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminsd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5D, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5D, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulsd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x59, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x59, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsqrtsd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x51, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsqrtsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x51, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubsd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x5C, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x5C, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpslld_u8(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(6);
        self.vinstr(0x72, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpslld_ymm_register_u8(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(6);
        self.vinstr_ymm_register_ymm_register(
            0x72,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsllq_u8(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(6);
        self.vinstr(0x73, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsllq_ymm_register_u8(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(6);
        self.vinstr_ymm_register_ymm_register(
            0x73,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsllw_u8(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(6);
        self.vinstr(0x71, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsllw_ymm_register_u8(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(6);
        self.vinstr_ymm_register_ymm_register(
            0x71,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsrad_u8(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(4);
        self.vinstr(0x72, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsrad_ymm_register_u8(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(4);
        self.vinstr_ymm_register_ymm_register(
            0x72,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsraw_u8(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(4);
        self.vinstr(0x71, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsraw_ymm_register_u8(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(4);
        self.vinstr_ymm_register_ymm_register(
            0x71,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsrld_u8(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(2);
        self.vinstr(0x72, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsrld_ymm_register_u8(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(2);
        self.vinstr_ymm_register_ymm_register(
            0x72,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsrlq_u8(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(2);
        self.vinstr(0x73, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsrlq_ymm_register_u8(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(2);
        self.vinstr_ymm_register_ymm_register(
            0x73,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsrlw_u8(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(2);
        self.vinstr(0x71, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpsrlw_ymm_register_u8(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(2);
        self.vinstr_ymm_register_ymm_register(
            0x71,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vmovlhps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x16, dst, src1, src2, SIMDPrefix::NoPrefix, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmovhlps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x12, dst, src1, src2, SIMDPrefix::NoPrefix, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtdq2pd(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0xe6, dst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtdq2pd_ymm_register(&self, dst: YMMRegister, src: XMMRegister) {
        self.vinstr_ymm_register_xmm_register(
            0xe6,
            dst,
            XMM0,
            src,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vcvtdq2pd_ymm_register_operand(&self, dst: YMMRegister, src: Operand) {
        self.vinstr_ymm_register_xmm_register(
            0xe6,
            dst,
            XMM0,
            src,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vcvttps2dq(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr(0x5b, dst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttps2dq_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x5b,
            dst,
            YMM0,
            src,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX,
        );
    }

    #[inline]
    pub unsafe fn vcvttps2dq_ymm_register_operand(&self, dst: YMMRegister, src: Operand) {
        self.vinstr_ymm_register(0x5b, dst, YMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtlsi2sd(&self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::from_code(src2.code());
        self.vinstr(0x2a, dst, src1, isrc2, SIMDPrefix::F2, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtlsi2sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x2a, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtlsi2ss(&self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::from_code(src2.code());
        self.vinstr(0x2a, dst, src1, isrc2, SIMDPrefix::F3, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtlsi2ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x2a, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2ss(&self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::from_code(src2.code());
        self.vinstr(0x2a, dst, src1, isrc2, SIMDPrefix::F3, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2ss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x2a, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2sd(&self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::from_code(src2.code());
        self.vinstr(0x2a, dst, src1, isrc2, SIMDPrefix::F2, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2sd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_operand(0x2a, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2si(&self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr(0x2c, idst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2si_operand(&self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr_operand(0x2c, idst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2si(&self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr(0x2c, idst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2si_operand(&self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr_operand(0x2c, idst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2siq(&self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr(0x2c, idst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2siq_operand(&self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr_operand(0x2c, idst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2siq(&self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr(0x2c, idst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2siq_operand(&self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr_operand(0x2c, idst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtsd2si(&self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr(0x2d, idst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vroundss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mode: RoundingMode) {
        self.vinstr(0x0a, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundss_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mode: RoundingMode) {
        self.vinstr_operand(0x0a, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mode: RoundingMode) {
        self.vinstr(0x0b, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundsd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mode: RoundingMode) {
        self.vinstr_operand(0x0b, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundps(&self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        self.vinstr(8, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundps_ymm_register(&self, dst: YMMRegister, src: YMMRegister, mode: RoundingMode) {
        self.vinstr_ymm_register_ymm_register(
            8,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::WIG,
            CpuFeature::AVX,
        );
        self.emit(mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundpd(&self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        self.vinstr(9, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundpd_ymm_register(&self, dst: YMMRegister, src: YMMRegister, mode: RoundingMode) {
        self.vinstr_ymm_register_ymm_register(
            9,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::WIG,
            CpuFeature::AVX,
        );
        self.emit(mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vmovss_xmm_register(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vss(0x10, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmovss(&self, dst: XMMRegister, src: Operand) { self.vss_operand(0x10, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vmovss_operand(&self, dst: Operand, src: XMMRegister) { self.vss_operand(0x11, src, XMM0, dst); }

    #[inline]
    pub unsafe fn vshufps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        self.vps_with_imm8(0xC6, dst, src1, src2, imm8);
    }

    #[inline]
    pub unsafe fn vshufps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister, imm8: u8) {
        self.vps_ymm_register_with_imm8(0xC6, dst, src1, src2, imm8);
    }

    #[inline]
    pub unsafe fn vmovaps(&self, dst: XMMRegister, src: XMMRegister) { self.vps(0x28, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vmovaps_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        self.vps_ymm_register(0x28, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vmovaps_operand(&self, dst: XMMRegister, src: Operand) { self.vps_operand(0x28, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vmovups(&self, dst: XMMRegister, src: XMMRegister) { self.vps(0x10, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vmovups_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        self.vps_ymm_register(0x10, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vmovups_operand(&self, dst: XMMRegister, src: Operand) { self.vps_operand(0x10, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vmovups_ymm_register_operand(&self, dst: YMMRegister, src: Operand) {
        self.vps_ymm_register_operand(0x10, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vmovups_operand_operand(&self, dst: Operand, src: XMMRegister) {
        self.vps_operand(0x11, src, XMM0, dst);
    }

    #[inline]
    pub unsafe fn vmovups_operand_operand_ymm_register(&self, dst: Operand, src: YMMRegister) {
        self.vps_ymm_register_operand(0x11, src, YMM0, dst);
    }

    #[inline]
    pub unsafe fn vmovapd(&self, dst: XMMRegister, src: XMMRegister) { self.vpd(0x28, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vmovapd_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        self.vpd_2_ymm_registers(0x28, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vmovupd(&self, dst: XMMRegister, src: Operand) { self.vpd_operand(0x10, dst, XMM0, src); }

    #[inline]
    pub unsafe fn vmovupd_ymm_register(&self, dst: YMMRegister, src: Operand) {
        self.vpd_2_ymm_registers_operand(0x10, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vmovupd_operand(&self, dst: Operand, src: XMMRegister) { self.vpd_operand(0x11, src, XMM0, dst); }

    #[inline]
    pub unsafe fn vmovupd_operand_ymm_register(&self, dst: Operand, src: YMMRegister) {
        self.vpd_2_ymm_registers_operand(0x11, src, YMM0, dst);
    }

    #[inline]
    pub unsafe fn vmovmskps(&self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vps(0x50, idst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vmovmskpd(&self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vpd(0x50, idst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vcmpeqss(&self, dst: XMMRegister, src: XMMRegister) {
        self.vss(0xC2, dst, dst, src);
        self.emit(0); // EQ == 0
    }

    #[inline]
    pub unsafe fn vcmpeqsd(&self, dst: XMMRegister, src: XMMRegister) {
        self.vsd(0xC2, dst, dst, src);
        self.emit(0); // EQ == 0
    }

    #[inline]
    pub unsafe fn vcmpps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, cmp: i8) {
        self.vps(0xC2, dst, src1, src2);
        self.emit(cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister, cmp: i8) {
        self.vps_ymm_register(0xC2, dst, src1, src2);
        self.emit(cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, cmp: i8) {
        self.vps_operand(0xC2, dst, src1, src2);
        self.emit(cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand, cmp: i8) {
        self.vps_ymm_register_operand(0xC2, dst, src1, src2);
        self.emit(cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, cmp: i8) {
        self.vpd(0xC2, dst, src1, src2);
        self.emit(cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister, cmp: i8) {
        self.vpd_2_ymm_registers(0xC2, dst, src1, src2);
        self.emit(cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, cmp: i8) {
        self.vpd_operand(0xC2, dst, src1, src2);
        self.emit(cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand, cmp: i8) {
        self.vpd_2_ymm_registers_operand(0xC2, dst, src1, src2);
        self.emit(cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpeqpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmppd_operand(dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmppd(dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmpps_operand(dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmpps(dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmppd_ymm_register(dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmpps_ymm_register(dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpltpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmppd_operand(dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmppd(dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmpps_operand(dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmpps(dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltpd_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vcmppd_ymm_register_operand(dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmppd_ymm_register(dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmpps_ymm_register(dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmplepd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmppd_operand(dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmplepd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmppd(dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmpps_operand(dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmpps(dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmplepd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmppd_ymm_register(dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vcmpps_ymm_register_operand(dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmpps_ymm_register(dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpunordpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmppd_operand(dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmppd(dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmpps_operand(dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmpps(dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmppd_ymm_register(dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vcmpps_ymm_register_operand(dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmpps_ymm_register(dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpneqpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmppd_operand(dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmppd(dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmpps_operand(dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmpps(dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmppd_ymm_register(dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmpps_ymm_register(dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpnltpd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmppd_operand(dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltpd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmppd(dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmpps_operand(dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmpps(dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltpd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vcmppd_ymm_register_operand(dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnlepd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmppd_operand(dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnlepd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmppd(dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnleps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmpps_operand(dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnleps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmpps(dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnlepd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vcmppd_ymm_register_operand(dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnleps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vcmpps_ymm_register_operand(dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpgeps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vcmpps_operand(dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgeps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vcmpps(dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgepd(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmppd_ymm_register(dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgeps_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        self.vcmpps_ymm_register_operand(dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgeps_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vcmpps_ymm_register(dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vlddqu(&self, dst: XMMRegister, src: Operand) {
        self.vinstr_operand(0xF0, dst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vinsertps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        self.vinstr(0x21, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vinsertps_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        self.vinstr_operand(0x21, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpextrq(&self, dst: Register, src: XMMRegister, imm8: i8) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.vinstr(0x16, src, XMM0, idst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W1, CpuFeature::AVX);
        self.emit(imm8 as u8);
    }

    #[inline]
    pub unsafe fn vpinsrb(&self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::from_code(src2.code());
        self.vinstr(0x20, dst, src1, isrc, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    pub unsafe fn vpinsrb_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        (*p0).vpinsrb(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrb_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        self.vinstr_operand(0x20, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    pub unsafe fn vpinsrb_plain_operand(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        (*p0).vpinsrb_operand(rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpinsrw(&self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::from_code(src2.code());
        self.vinstr(0xc4, dst, src1, isrc, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    pub unsafe fn vpinsrw_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        (*p0).vpinsrw(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        self.vinstr_operand(0xc4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    pub unsafe fn vpinsrw_plain_operand(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        (*p0).vpinsrw_operand(rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpinsrd(&self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::from_code(src2.code());
        self.vinstr(0x22, dst, src1, isrc, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    pub unsafe fn vpinsrd_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        (*p0).vpinsrd(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrd_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        self.vinstr_operand(0x22, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        self.emit(imm8);
    }

    pub unsafe fn vpinsrd_plain_operand(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        (*p0).vpinsrd_operand(rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpinsrq(&self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::from_code(src2.code());
        self.vinstr(0x22, dst, src1, isrc, SIMDPrefix::_66, Self::_0_F3_A, VexW::W1, CpuFeature::AVX);
        self.emit(imm8);
    }

    pub unsafe fn vpinsrq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        (*p0).vpinsrq(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrq_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        self.vinstr_operand(0x22, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W1, CpuFeature::AVX);
        self.emit(imm8);
    }

    pub unsafe fn vpinsrq_plain_operand(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        (*p0).vpinsrq_operand(rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpshufd(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        self.vinstr(0x70, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpshufd_ymm_register(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        self.vinstr_ymm_register_ymm_register(
            0x70,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpshufd_operand(&self, dst: XMMRegister, src: Operand, imm8: u8) {
        self.vinstr_operand(0x70, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpshufd_ymm_register_operand(&self, dst: YMMRegister, src: Operand, imm8: u8) {
        self.vinstr_ymm_register(0x70, dst, YMM0, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX2);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        self.vinstr(0x70, dst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw_ymm_register(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        self.vinstr_ymm_register_ymm_register(
            0x70,
            dst,
            YMM0,
            src,
            SIMDPrefix::F2,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw_operand(&self, dst: XMMRegister, src: Operand, imm8: u8) {
        self.vinstr_operand(0x70, dst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw_ymm_register_operand(&self, dst: YMMRegister, src: Operand, imm8: u8) {
        self.vinstr_ymm_register(0x70, dst, YMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX2);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        self.vinstr(0x70, dst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw_ymm_register(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        self.vinstr_ymm_register_ymm_register(
            0x70,
            dst,
            YMM0,
            src,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw_operand(&self, dst: XMMRegister, src: Operand, imm8: u8) {
        self.vinstr_operand(0x70, dst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw_ymm_register_operand(&self, dst: YMMRegister, src: Operand, imm8: u8) {
        self.vinstr_ymm_register(0x70, dst, YMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX2);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpblendw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: u8) {
        self.vinstr(0x0E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(mask);
    }

    #[inline]
    pub unsafe fn vpblendw_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister, mask: u8) {
        self.vinstr_ymm_register_ymm_register(
            0x0E,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(mask);
    }

    #[inline]
    pub unsafe fn vpblendw_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mask: u8) {
        self.vinstr_operand(0x0E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(mask);
    }

    #[inline]
    pub unsafe fn vpblendw_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand, mask: u8) {
        self.vinstr_ymm_register(0x0E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX2);
        self.emit(mask);
    }

    #[inline]
    pub unsafe fn vpalignr(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        self.vinstr(0x0F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpalignr_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister, imm8: u8) {
        self.vinstr_ymm_register_ymm_register(
            0x0F,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpalignr_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        self.vinstr_operand(0x0F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpalignr_ymm_register_operand(&self, dst: YMMRegister, src1: YMMRegister, src2: Operand, imm8: u8) {
        self.vinstr_ymm_register(0x0F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX2);
        self.emit(imm8);
    }

    /// AVX-VNNI instruction
    #[inline]
    pub unsafe fn vpdpbusd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x50, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX_VNNI);
    }

    #[inline]
    pub unsafe fn vpdpbusd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x50,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX_VNNI,
        );
    }

    /// AVX-VNNI-INT8 instruction
    #[inline]
    pub unsafe fn vpdpbssd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr(0x50, dst, src1, src2, SIMDPrefix::F2, Self::_0_F38, VexW::W0, CpuFeature::AVX_VNNI_INT8);
    }

    #[inline]
    pub unsafe fn vpdpbssd_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_ymm_register_ymm_register(
            0x50,
            dst,
            src1,
            src2,
            SIMDPrefix::F2,
            Self::_0_F38,
            VexW::W0,
            CpuFeature::AVX_VNNI_INT8,
        );
    }

    /// AVX10.1 instructions
    /// Packed FP16 addition, without masking, broadcast, or embedded rounding.
    #[inline]
    pub unsafe fn vaddph(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr_evex(
            0x58,
            dst,
            src1,
            src2,
            SIMDPrefix::NoPrefix,
            Self::MAP5,
            VexW::W0,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vsubph(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr_evex(
            0x5c,
            dst,
            src1,
            src2,
            SIMDPrefix::NoPrefix,
            Self::MAP5,
            VexW::W0,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vminph(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr_evex(
            0x5d,
            dst,
            src1,
            src2,
            SIMDPrefix::NoPrefix,
            Self::MAP5,
            VexW::W0,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vmaxph(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr_evex(
            0x5f,
            dst,
            src1,
            src2,
            SIMDPrefix::NoPrefix,
            Self::MAP5,
            VexW::W0,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vmulph(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr_evex(
            0x59,
            dst,
            src1,
            src2,
            SIMDPrefix::NoPrefix,
            Self::MAP5,
            VexW::W0,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vdivph(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr_evex(
            0x5e,
            dst,
            src1,
            src2,
            SIMDPrefix::NoPrefix,
            Self::MAP5,
            VexW::W0,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vsqrtph(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr_evex(
            0x51,
            dst,
            XMM0,
            src,
            SIMDPrefix::NoPrefix,
            Self::MAP5,
            VexW::W0,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vrndscaleph(&self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        self.vinstr_evex(
            8,
            dst,
            XMM0,
            src,
            SIMDPrefix::NoPrefix,
            Self::_0_F3_A,
            VexW::W0,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
        self.emit(mode as u8 | 8);
    }

    /// Packed FP16 FMA, without masking, broadcast, or embedded rounding.
    /// The destination is also the first multiplicand: (+/- dst * src1) + src2.
    #[inline]
    pub unsafe fn vfmadd213ph(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr_evex(
            0xa8,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::MAP6,
            VexW::W0,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213ph_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_evex_operand(
            0xa8,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::MAP6,
            VexW::W0,
            AssemblerTupleType::Full,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ph(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr_evex(
            0xac,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::MAP6,
            VexW::W0,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ph_operand(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        self.vinstr_evex_operand(
            0xac,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::MAP6,
            VexW::W0,
            AssemblerTupleType::Full,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vpmullq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr_evex(
            0x40,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    #[inline]
    pub unsafe fn vpmullq_ymm_register(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        self.vinstr_evex_ymm_register(
            0x40,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    /// vpsraq — variable count (xmm/m128). The count is always a 128-bit memory
    /// operand regardless of destination width, so the tuple type is Mem128.
    #[inline]
    pub unsafe fn vpsraq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        self.vinstr_evex(
            0xE2,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W1,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    /// vpabsq — unary (src1 unused)
    #[inline]
    pub unsafe fn vpabsq(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr_evex(
            0x1F,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    /// vpopcntb — unary (W0, src1 unused)
    #[inline]
    pub unsafe fn vpopcntb(&self, dst: XMMRegister, src: XMMRegister) {
        self.vinstr_evex(
            0x54,
            dst,
            XMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
    }

    /// vpternlogd/q — bitwise ternary logic.
    #[inline]
    pub unsafe fn vpternlogd(
        &self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        imm8: u8,
        mask: OpMask,
        z: MaskingType,
    ) {
        self.vinstr_evex(0x25, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, mask, z, CpuFeature::AVX10_1);
        self.emit(imm8);
    }

    #[inline]
    pub unsafe fn vpternlogd_ymm_register(
        &self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        imm8: u8,
        mask: OpMask,
        z: MaskingType,
    ) {
        self.vinstr_evex_ymm_register(
            0x25,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
            mask,
            z,
            CpuFeature::AVX10_1,
        );
        self.emit(imm8);
    }

    /// BMI instruction
    #[inline]
    pub unsafe fn andnq(&self, dst: Register, src1: Register, src2: Register) { self.bmi1q(0xf2, dst, src1, src2); }

    #[inline]
    pub unsafe fn andnq_operand(&self, dst: Register, src1: Register, src2: Operand) {
        self.bmi1q_operand(0xf2, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn andnl(&self, dst: Register, src1: Register, src2: Register) { self.bmi1l(0xf2, dst, src1, src2); }

    #[inline]
    pub unsafe fn andnl_operand(&self, dst: Register, src1: Register, src2: Operand) {
        self.bmi1l_operand(0xf2, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn bextrq(&self, dst: Register, src1: Register, src2: Register) { self.bmi1q(0xf7, dst, src2, src1); }

    #[inline]
    pub unsafe fn bextrq_operand(&self, dst: Register, src1: Operand, src2: Register) {
        self.bmi1q_operand(0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bextrl(&self, dst: Register, src1: Register, src2: Register) { self.bmi1l(0xf7, dst, src2, src1); }

    #[inline]
    pub unsafe fn bextrl_operand(&self, dst: Register, src1: Operand, src2: Register) {
        self.bmi1l_operand(0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn blsiq(&self, dst: Register, src: Register) { self.bmi1q(0xf3, RBX, dst, src); }

    #[inline]
    pub unsafe fn blsiq_operand(&self, dst: Register, src: Operand) { self.bmi1q_operand(0xf3, RBX, dst, src); }

    #[inline]
    pub unsafe fn blsil(&self, dst: Register, src: Register) { self.bmi1l(0xf3, RBX, dst, src); }

    #[inline]
    pub unsafe fn blsil_operand(&self, dst: Register, src: Operand) { self.bmi1l_operand(0xf3, RBX, dst, src); }

    #[inline]
    pub unsafe fn blsmskq(&self, dst: Register, src: Register) { self.bmi1q(0xf3, RDX, dst, src); }

    #[inline]
    pub unsafe fn blsmskq_operand(&self, dst: Register, src: Operand) { self.bmi1q_operand(0xf3, RDX, dst, src); }

    #[inline]
    pub unsafe fn blsmskl(&self, dst: Register, src: Register) { self.bmi1l(0xf3, RDX, dst, src); }

    #[inline]
    pub unsafe fn blsmskl_operand(&self, dst: Register, src: Operand) { self.bmi1l_operand(0xf3, RDX, dst, src); }

    #[inline]
    pub unsafe fn blsrq(&self, dst: Register, src: Register) { self.bmi1q(0xf3, RCX, dst, src); }

    #[inline]
    pub unsafe fn blsrq_operand(&self, dst: Register, src: Operand) { self.bmi1q_operand(0xf3, RCX, dst, src); }

    #[inline]
    pub unsafe fn blsrl(&self, dst: Register, src: Register) { self.bmi1l(0xf3, RCX, dst, src); }

    #[inline]
    pub unsafe fn blsrl_operand(&self, dst: Register, src: Operand) { self.bmi1l_operand(0xf3, RCX, dst, src); }

    #[inline]
    pub unsafe fn bzhiq(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2q(SIMDPrefix::NoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bzhiq_operand(&self, dst: Register, src1: Operand, src2: Register) {
        self.bmi2q_operand(SIMDPrefix::NoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bzhil(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2l(SIMDPrefix::NoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bzhil_operand(&self, dst: Register, src1: Operand, src2: Register) {
        self.bmi2l_operand(SIMDPrefix::NoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn mulxq(&self, dst1: Register, dst2: Register, src: Register) {
        self.bmi2q(SIMDPrefix::F2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn mulxq_operand(&self, dst1: Register, dst2: Register, src: Operand) {
        self.bmi2q_operand(SIMDPrefix::F2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn mulxl(&self, dst1: Register, dst2: Register, src: Register) {
        self.bmi2l(SIMDPrefix::F2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn mulxl_operand(&self, dst1: Register, dst2: Register, src: Operand) {
        self.bmi2l_operand(SIMDPrefix::F2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn pdepq(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2q(SIMDPrefix::F2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pdepq_operand(&self, dst: Register, src1: Register, src2: Operand) {
        self.bmi2q_operand(SIMDPrefix::F2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pdepl(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2l(SIMDPrefix::F2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pdepl_operand(&self, dst: Register, src1: Register, src2: Operand) {
        self.bmi2l_operand(SIMDPrefix::F2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextq(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2q(SIMDPrefix::F3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextq_operand(&self, dst: Register, src1: Register, src2: Operand) {
        self.bmi2q_operand(SIMDPrefix::F3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextl(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2l(SIMDPrefix::F3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextl_operand(&self, dst: Register, src1: Register, src2: Operand) {
        self.bmi2l_operand(SIMDPrefix::F3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn sarxq(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2q(SIMDPrefix::F3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn sarxq_operand(&self, dst: Register, src1: Operand, src2: Register) {
        self.bmi2q_operand(SIMDPrefix::F3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn sarxl(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2l(SIMDPrefix::F3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn sarxl_operand(&self, dst: Register, src1: Operand, src2: Register) {
        self.bmi2l_operand(SIMDPrefix::F3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxq(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2q(SIMDPrefix::_66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxq_operand(&self, dst: Register, src1: Operand, src2: Register) {
        self.bmi2q_operand(SIMDPrefix::_66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxl(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2l(SIMDPrefix::_66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxl_operand(&self, dst: Register, src1: Operand, src2: Register) {
        self.bmi2l_operand(SIMDPrefix::_66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxq(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2q(SIMDPrefix::F2, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxq_operand(&self, dst: Register, src1: Operand, src2: Register) {
        self.bmi2q_operand(SIMDPrefix::F2, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxl(&self, dst: Register, src1: Register, src2: Register) {
        self.bmi2l(SIMDPrefix::F2, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxl_operand(&self, dst: Register, src1: Operand, src2: Register) {
        self.bmi2l_operand(SIMDPrefix::F2, 0xf7, dst, src2, src1);
    }

    /// Check the code size generated from label to here.
    #[inline]
    pub unsafe fn size_of_code_generated_since(&self, label: Ptr<Label>) -> i32 {
        self.pc_offset().wrapping_sub(label.pos())
    }

    /// Check if there is less than GAP bytes available in the buffer.
    /// If this is the case, we need to grow the buffer before emitting
    /// an instruction or relocation information.
    #[inline]
    pub unsafe fn buffer_overflow(&self) -> bool { self.available_space() < Self::GAP }

    /// Get the number of bytes available in the buffer.
    #[inline]
    // DCHECK_GE(reloc_info_writer.pos(), pc);
    // DCHECK_GE(MAX_INT, reloc_info_writer.pos() - pc);
    pub unsafe fn available_space(&self) -> i32 { rt::ptr_diff(self.reloc_info_writer.pos(), self.pc) as i32 }

    #[inline]
    pub unsafe fn set_byte_at(&self, pos: i32, value: u8) { *self.buffer_start.offset(pos as isize).m() = value; }

    #[inline]
    // DCHECK_GE(pos, 0);
    // DCHECK_LT(pos, pc_offset());
    pub unsafe fn addr_at(&self, pos: i32) -> usize { self.buffer_start.offset(pos as isize).raw() as usize }

    #[inline]
    pub unsafe fn long_at(&self, pos: i32) -> u32 { read_unaligned_value(self.addr_at(pos)) }

    #[inline]
    pub unsafe fn long_at_put(&self, pos: i32, x: u32) { write_unaligned_value(self.addr_at(pos), x); }

    #[inline]
    pub unsafe fn emit(&self, x: u8) { self.m().pc = Self::emit_ptr(self.pc, x); }

    #[inline]
    pub unsafe fn emitw(&self, x: u16) { self.m().pc = Self::emit_ptr(self.pc, x); }

    #[inline]
    pub unsafe fn emitl(&self, x: u32) { self.m().pc = Self::emit_ptr(self.pc, x); }

    #[inline]
    pub unsafe fn emitq(&self, x: usize) { self.m().pc = Self::emit_ptr(self.pc, x); }

    #[inline]
    pub unsafe fn emit_immediate(&self, x: Immediate) {
        if !RelocInfo::is_no_info(x.rmode) {
            self.record_reloc_info(x.rmode, 0);
        }
        self.emitl(x.value as u32);
    }

    #[inline]
    pub unsafe fn emit_immediate64(&self, x: Immediate64) {
        if !RelocInfo::is_no_info(x.rmode) {
            self.record_reloc_info(x.rmode, 0);
        }
        self.emitq(x.value as usize);
    }

    /// Emit a REX prefix that only sets REX.W to choose a 64-bit operand size.
    #[inline]
    pub unsafe fn emit_rex_64(&self) { self.emit(0x48); }

    // Legacy extended EVEX prefix (APX): the 4-byte EVEX encoding (starting with
    // 0x62) repurposed for scalar integer instructions to support new data
    // destination (NDD) and no-flags-update (NF) semantics.

    /// Emits the EVEX escape byte 0x62.
    #[inline]
    pub unsafe fn emit_evex_byte0(&self) { self.emit(0x62); }

    #[inline]
    pub unsafe fn emit_rex(&self, size: i32) {
        if size == INT64_SIZE {
            self.emit_rex_64();
            // DCHECK_EQ(size, INT32_SIZE);
        }
    }

    /// Emits the 0x0F escape byte if the opcode lives in legacy map 1. Only a
    /// legacy REX prefix needs this: a REX2 prefix carries the map in its M0 bit
    /// and must be the last byte before the opcode.
    #[inline]
    pub unsafe fn emit_legacy_map_escape(&self, m: Rex2MapID) {
        if matches!(m, Rex2MapID::Rex2Map1) {
            self.emit(0x0F);
        }
    }

    /// emit_rex2_or_rex[_64|_32](operands..., m) emits everything between the
    /// legacy prefixes and the opcode of an instruction whose opcode lives in
    /// legacy map {m} -- Rex2Map0 for a one-byte opcode, Rex2Map1 for a
    /// 0x0F-escaped one:
    ///   - a single REX2 prefix, if any operand references r16-r31. REX2 encodes
    ///     the map itself, so it replaces the 0x0F escape byte.
    ///   - otherwise the legacy REX prefix, followed by the 0x0F escape byte if
    ///     {m} is Rex2Map1.
    /// The caller emits only the opcode, so the prefix and the escape byte cannot
    /// get out of sync. Any legacy prefix (0x66/0xF2/0xF3/segment override) must
    /// already have been emitted; REX and REX2 both come last.
    ///
    /// REX2 has a single map bit, so instructions in the 0x0F38 and 0x0F3A maps
    /// cannot use these helpers at all -- they need a VEX or EVEX encoding to
    /// reach the extended GPRs.
    ///
    /// Unlike the emit_rex* helpers these do not accept an XMMRegister yet: the
    /// underlying emit_rex2* emitters only take a GPR in the reg field.
    #[inline]
    pub unsafe fn emit_rex2_or_rex(&self, size: i32, m: Rex2MapID) {
        // Without operands there is no EGPR to encode, so REX2 is never needed.
        self.emit_rex(size);
        self.emit_legacy_map_escape(m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_64(&self, m: Rex2MapID) {
        self.emit_rex_64();
        self.emit_legacy_map_escape(m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_32(&self, p1: Register, m: Rex2MapID) {
        self.emit_rex_32(p1);
        self.emit_legacy_map_escape(m);
    }

    /// Emit vex prefix
    #[inline]
    pub unsafe fn emit_vex2_byte0(&self) { self.emit(0xc5); }

    #[inline]
    pub unsafe fn emit_vex3_byte0(&self) { self.emit(0xc4); }

    /// Emit the ModR/M byte, and optionally the SIB byte and
    /// 1- or 4-byte offset for a memory operand.  Also encodes
    /// the second operand of the operation, a register or operation
    /// subcode, into the reg field of the ModR/M byte.
    #[inline]
    pub unsafe fn emit_operand(&self, reg: Register, adr: Operand) { self.emit_operand_i32(reg.low_bits(), adr); }

    /// Emit a ModR/M byte with registers coded in the reg and rm_reg fields.
    #[inline]
    pub unsafe fn emit_modrm(&self, reg: Register, rm_reg: Register) {
        self.emit((0xC0 | (reg.low_bits() << 3) | rm_reg.low_bits()) as u8);
    }

    /// Emit a ModR/M byte with an operation subcode in the reg field and
    /// a register in the rm_reg field.
    #[inline]
    pub unsafe fn emit_modrm_i32(&self, code: i32, rm_reg: Register) {
        // DCHECK(is_uint3(code));
        self.emit((0xC0 | (code << 3) | rm_reg.low_bits()) as u8);
    }

    /// Arithmetics
    #[inline]
    pub unsafe fn emit_add(&self, dst: Register, src: Register, size: i32) {
        self.arithmetic_op_register(3, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_add_immediate(&self, dst: Register, src: Immediate, size: i32) {
        self.immediate_arithmetic_op(0, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_add_operand(&self, dst: Register, src: Operand, size: i32) {
        self.arithmetic_op(3, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_add_operand_operand(&self, dst: Operand, src: Register, size: i32) {
        self.arithmetic_op(1, src, dst, size);
    }

    #[inline]
    pub unsafe fn emit_add_operand_operand_immediate(&self, dst: Operand, src: Immediate, size: i32) {
        self.immediate_arithmetic_op_operand(0, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_adc(&self, dst: Register, src: Register, size: i32) {
        self.arithmetic_op_register(0x13, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_adc_immediate(&self, dst: Register, src: Immediate, size: i32) {
        self.immediate_arithmetic_op(2, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_adc_operand(&self, dst: Register, src: Operand, size: i32) {
        self.arithmetic_op(0x13, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and(&self, dst: Register, src: Register, size: i32) {
        self.arithmetic_op_register(0x23, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and_operand(&self, dst: Register, src: Operand, size: i32) {
        self.arithmetic_op(0x23, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and_immediate(&self, dst: Register, src: Immediate, size: i32) {
        self.immediate_arithmetic_op(4, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and_operand_operand(&self, dst: Operand, src: Immediate, size: i32) {
        self.immediate_arithmetic_op_operand(4, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp(&self, dst: Register, src: Register, size: i32) {
        self.arithmetic_op_register(0x3B, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp(&self, dst: Register, src: Register, size: i32) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmp */ 3 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.emit_cmp(dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_operand(&self, dst: Register, src: Operand, size: i32) {
        self.arithmetic_op(0x3B, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_operand(&self, dst: Register, src: Operand, size: i32) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmp */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.emit_cmp_operand(dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_operand_operand(&self, dst: Operand, src: Register, size: i32) {
        self.arithmetic_op(0x39, src, dst, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_operand_operand(&self, dst: Operand, src: Register, size: i32) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmp */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.emit_cmp_operand_operand(dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_immediate(&self, dst: Register, src: Immediate, size: i32) {
        self.immediate_arithmetic_op(7, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_immediate(&self, dst: Register, src: Immediate, size: i32) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* cmpl */ 7 + /* jcc */ 6
        // /* cmpq */ 11 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9i32.wrapping_add(size);
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.emit_cmp_immediate(dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_operand_operand_immediate(&self, dst: Operand, src: Immediate, size: i32) {
        self.immediate_arithmetic_op_operand(7, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_operand_operand_immediate(&self, dst: Operand, src: Immediate, size: i32) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // cmp can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        self.emit_cmp_operand_operand_immediate(dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or(&self, dst: Register, src: Register, size: i32) {
        self.arithmetic_op_register(0x0B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or_operand(&self, dst: Register, src: Operand, size: i32) {
        self.arithmetic_op(0x0B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or_operand_operand(&self, dst: Operand, src: Register, size: i32) {
        self.arithmetic_op(9, src, dst, size);
    }

    #[inline]
    pub unsafe fn emit_or_immediate(&self, dst: Register, src: Immediate, size: i32) {
        self.immediate_arithmetic_op(1, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or_operand_operand_immediate(&self, dst: Operand, src: Immediate, size: i32) {
        self.immediate_arithmetic_op_operand(1, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sbb(&self, dst: Register, src: Register, size: i32) {
        self.arithmetic_op_register(0x1b, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sbb_immediate(&self, dst: Register, src: Immediate, size: i32) {
        self.immediate_arithmetic_op(3, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sbb_operand(&self, dst: Register, src: Operand, size: i32) {
        self.arithmetic_op(0x1b, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub(&self, dst: Register, src: Register, size: i32) {
        self.arithmetic_op_register(0x2B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub_immediate(&self, dst: Register, src: Immediate, size: i32) {
        self.immediate_arithmetic_op(5, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub_operand(&self, dst: Register, src: Operand, size: i32) {
        self.arithmetic_op(0x2B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub_operand_operand(&self, dst: Operand, src: Register, size: i32) {
        self.arithmetic_op(0x29, src, dst, size);
    }

    #[inline]
    pub unsafe fn emit_sub_operand_operand_immediate(&self, dst: Operand, src: Immediate, size: i32) {
        self.immediate_arithmetic_op_operand(5, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test(&self, dst: Register, src: Register, size: i32) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* test */ 3 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.emit_test_register(dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_immediate(&self, reg: Register, mask: Immediate, size: i32) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* testl */ 7 + /* jcc */ 6
        // /* testq */ 11 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9i32.wrapping_add(size);
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.emit_test_immediate(reg, mask, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_operand(&self, op: Operand, reg: Register, size: i32) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // /* test */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        self.align_for_jcc_erratum(max_macro_fusion_length);
        self.emit_test_operand_register(op, reg, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_operand_immediate(&self, op: Operand, mask: Immediate, size: i32) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
        // test can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        self.emit_test_operand(op, mask, size);
    }

    #[inline]
    pub unsafe fn emit_test(&self, reg: Register, op: Operand, size: i32) {
        self.emit_test_operand_register(op, reg, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_operand_register(&self, reg: Register, op: Operand, size: i32) {
        self.emit_aligned_test_operand(op, reg, size);
    }

    #[inline]
    pub unsafe fn emit_xor(&self, dst: Register, src: Register, size: i32) {
        if size == INT64_SIZE && dst.code() == src.code() {
            // 32 bit operations zero the top 32 bits of 64 bit registers. Therefore
            // there is no need to make this a 64 bit operation.
            self.arithmetic_op_register(0x33, dst, src, INT32_SIZE);
        } else {
            self.arithmetic_op_register(0x33, dst, src, size);
        }
    }

    #[inline]
    pub unsafe fn emit_xor_operand(&self, dst: Register, src: Operand, size: i32) {
        self.arithmetic_op(0x33, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_xor_immediate(&self, dst: Register, src: Immediate, size: i32) {
        self.immediate_arithmetic_op(6, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_xor_operand_operand(&self, dst: Operand, src: Immediate, size: i32) {
        self.immediate_arithmetic_op_operand(6, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_xor_operand_operand_register(&self, dst: Operand, src: Register, size: i32) {
        self.arithmetic_op(0x31, src, dst, size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerVtable {
    pub destroy: unsafe fn(*mut Assembler),
    pub delete: unsafe fn(*mut Assembler),
    pub aborted_code_generation: unsafe fn(*mut Assembler),
    pub patch_in_heap_number_request: unsafe fn(*mut Assembler, usize, usize),
}

impl rt::Destroy for Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Assembler) { Assembler::destroy(&*this) }
}

pub static ASSEMBLER_VTABLE: rt::Const<(rt::VTable<AssemblerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        aborted_code_generation: |p0| unsafe { Ptr::new(p0 as *mut AssemblerBase).aborted_code_generation() },
        patch_in_heap_number_request: |p0, p1, p2| unsafe {
            (*p0).patch_in_heap_number_request(p1, rt::same_bytes(p2))
        },
    },
},));

pub trait EmitDec<T>: Sized {
    unsafe fn emit_dec(&self, dst: T, size: i32);
}

pub trait EmitInc<T>: Sized {
    unsafe fn emit_inc(&self, dst: T, size: i32);
}

pub trait EmitMov<T, U>: Sized {
    unsafe fn emit_mov(&self, dst: T, value: U, size: i32);
}

pub trait EmitMovzxb<T>: Sized {
    unsafe fn emit_movzxb(&self, dst: Register, src: T, size: i32);
}

pub trait EmitMovzxw<T>: Sized {
    unsafe fn emit_movzxw(&self, dst: Register, src: T, size: i32);
}

pub trait EmitXchg<T>: Sized {
    unsafe fn emit_xchg(&self, dst: Register, src: T, size: i32);
}

pub trait EmitTest<T, U>: Sized {
    unsafe fn emit_test(&self, dst: T, src: U, size: i32);
}

pub trait EmitAdd<T, U>: Sized {
    unsafe fn emit_add(&self, dst: T, src: U, size: i32);
}

pub trait EmitAdc<T>: Sized {
    unsafe fn emit_adc(&self, dst: Register, src: T, size: i32);
}

pub trait EmitAndRegister<T>: Sized {
    unsafe fn emit_and(&self, dst: Register, src: T, size: i32);
}

pub trait EmitAnd<T, U>: Sized {
    unsafe fn emit_and(&self, dst: T, src: U, size: i32);
}

pub trait EmitCmp<T, U>: Sized {
    unsafe fn emit_cmp(&self, dst: T, src: U, size: i32);
}

pub trait EmitAlignedCmp<T, U>: Sized {
    unsafe fn emit_aligned_cmp(&self, dst: T, src: U, size: i32);
}

pub trait EmitOr<T, U>: Sized {
    unsafe fn emit_or(&self, dst: T, src: U, size: i32);
}

pub trait EmitSbb<T>: Sized {
    unsafe fn emit_sbb(&self, dst: Register, src: T, size: i32);
}

pub trait EmitSub<T, U>: Sized {
    unsafe fn emit_sub(&self, dst: T, src: U, size: i32);
}

pub trait EmitAlignedTest<T, U>: Sized {
    unsafe fn emit_aligned_test(&self, op: T, reg: U, size: i32);
}

pub trait EmitXor<T>: Sized {
    unsafe fn emit_xor(&self, dst: Register, src: T, size: i32);
}

pub trait EmitXorOperand<T, U>: Sized {
    unsafe fn emit_xor(&self, dst: T, src: U, size: i32);
}

rt::forward!(Assembler as Cvtps2pd<Operand>: cvtps2pd(&self, dst: XMMRegister, src: Operand) = Self::cvtps2pd_operand);
rt::forward!(Assembler as Cvtps2pd<XMMRegister>: cvtps2pd(&self, dst: XMMRegister, src: XMMRegister) = Self::cvtps2pd);
rt::forward!(Assembler as Andps<Operand>: andps(&self, dst: XMMRegister, src: Operand) = Self::andps_operand);
rt::forward!(Assembler as Andps<XMMRegister>: andps(&self, dst: XMMRegister, src: XMMRegister) = Self::andps);
rt::forward!(Assembler as Addss<Operand>: addss(&self, dst: XMMRegister, src: Operand) = Self::addss_operand);
rt::forward!(Assembler as Addss<XMMRegister>: addss(&self, dst: XMMRegister, src: XMMRegister) = Self::addss);
rt::forward!(Assembler as Psllw<XMMRegister>: psllw(&self, dst: XMMRegister, src: XMMRegister) = Self::psllw);
rt::forward!(Assembler as Psraw<XMMRegister>: psraw(&self, dst: XMMRegister, src: XMMRegister) = Self::psraw);
rt::forward!(Assembler as Psrlq<XMMRegister>: psrlq(&self, dst: XMMRegister, src: XMMRegister) = Self::psrlq);
rt::forward!(Assembler as Psrlw<XMMRegister>: psrlw(&self, dst: XMMRegister, src: XMMRegister) = Self::psrlw);
rt::forward!(Assembler as Addsd<Operand>: addsd(&self, dst: XMMRegister, src: Operand) = Self::addsd_operand);
rt::forward!(Assembler as Addsd<XMMRegister>: addsd(&self, dst: XMMRegister, src: XMMRegister) = Self::addsd);
rt::forward!(Assembler as Sqrtsd<Operand>: sqrtsd(&self, dst: XMMRegister, src: Operand) = Self::sqrtsd_operand);
rt::forward!(Assembler as Sqrtsd<XMMRegister>: sqrtsd(&self, dst: XMMRegister, src: XMMRegister) = Self::sqrtsd);
rt::forward!(Assembler as Ucomisd<Operand>: ucomisd(&self, dst: XMMRegister, src: Operand) = Self::ucomisd_operand);
rt::forward!(Assembler as Ucomisd<XMMRegister>: ucomisd(&self, dst: XMMRegister, src: XMMRegister) = Self::ucomisd);
rt::forward!(Assembler as Psllw<u8>: psllw(&self, reg: XMMRegister, imm8: u8) = Self::psllw_u8);
rt::forward!(Assembler as Psraw<u8>: psraw(&self, reg: XMMRegister, imm8: u8) = Self::psraw_u8);
rt::forward!(Assembler as Psrlq<u8>: psrlq(&self, reg: XMMRegister, imm8: u8) = Self::psrlq_u8);
rt::forward!(Assembler as Psrlw<u8>: psrlw(&self, reg: XMMRegister, imm8: u8) = Self::psrlw_u8);
rt::forward!(Assembler as Vpsllw<XMMRegister>: vpsllw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) = Self::vpsllw);
rt::forward!(Assembler as Vpsraw<XMMRegister>: vpsraw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) = Self::vpsraw);
rt::forward!(Assembler as Vpsrlq<XMMRegister>: vpsrlq(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) = Self::vpsrlq);
rt::forward!(Assembler as Vpsrlw<XMMRegister>: vpsrlw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) = Self::vpsrlw);
rt::forward!(Assembler as Vucomisd<Operand>: vucomisd(&self, dst: XMMRegister, src: Operand) = Self::vucomisd_operand);
rt::forward!(Assembler as Vucomisd<XMMRegister>: vucomisd(&self, dst: XMMRegister, src: XMMRegister) = Self::vucomisd);
rt::forward!(Assembler as Pshufb<Operand>: pshufb(&self, dst: XMMRegister, src: Operand) = Self::pshufb_operand);
rt::forward!(Assembler as Pshufb<XMMRegister>: pshufb(&self, dst: XMMRegister, src: XMMRegister) = Self::pshufb);
rt::forward!(Assembler as Pmovsxbw<Operand>: pmovsxbw(&self, dst: XMMRegister, src: Operand) = Self::pmovsxbw_operand);
rt::forward!(Assembler as Pmovsxbw<XMMRegister>: pmovsxbw(&self, dst: XMMRegister, src: XMMRegister) = Self::pmovsxbw);
rt::forward!(Assembler as Pmovsxdq<Operand>: pmovsxdq(&self, dst: XMMRegister, src: Operand) = Self::pmovsxdq_operand);
rt::forward!(Assembler as Pmovsxdq<XMMRegister>: pmovsxdq(&self, dst: XMMRegister, src: XMMRegister) = Self::pmovsxdq);
rt::forward!(Assembler as Pmovsxwd<Operand>: pmovsxwd(&self, dst: XMMRegister, src: Operand) = Self::pmovsxwd_operand);
rt::forward!(Assembler as Pmovsxwd<XMMRegister>: pmovsxwd(&self, dst: XMMRegister, src: XMMRegister) = Self::pmovsxwd);
rt::forward!(Assembler as Pmovzxbw<Operand>: pmovzxbw(&self, dst: XMMRegister, src: Operand) = Self::pmovzxbw_operand);
rt::forward!(Assembler as Pmovzxbw<XMMRegister>: pmovzxbw(&self, dst: XMMRegister, src: XMMRegister) = Self::pmovzxbw);
rt::forward!(Assembler as Pmovzxdq<Operand>: pmovzxdq(&self, dst: XMMRegister, src: Operand) = Self::pmovzxdq_operand);
rt::forward!(Assembler as Pmovzxdq<XMMRegister>: pmovzxdq(&self, dst: XMMRegister, src: XMMRegister) = Self::pmovzxdq);
rt::forward!(Assembler as Pmovzxwd<Operand>: pmovzxwd(&self, dst: XMMRegister, src: Operand) = Self::pmovzxwd_operand);
rt::forward!(Assembler as Pmovzxwd<XMMRegister>: pmovzxwd(&self, dst: XMMRegister, src: XMMRegister) = Self::pmovzxwd);
rt::forward!(Assembler as Pextrb<Operand>: pextrb(&self, dst: Operand, src: XMMRegister, imm8: u8) = Self::pextrb);
rt::forward!(Assembler as Pextrb<Register>: pextrb(&self, dst: Register, src: XMMRegister, imm8: u8) = Self::pextrb_register);
rt::forward!(Assembler as Pextrw<Operand>: pextrw(&self, dst: Operand, src: XMMRegister, imm8: u8) = Self::pextrw);
rt::forward!(Assembler as Pextrw<Register>: pextrw(&self, dst: Register, src: XMMRegister, imm8: u8) = Self::pextrw_register);
rt::forward!(Assembler as Vpshufb<Operand>: vpshufb(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) = Self::vpshufb_operand);
rt::forward!(Assembler as Vpshufb<XMMRegister>: vpshufb(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) = Self::vpshufb);
rt::forward!(Assembler as Vpmovsxbw<Operand>: vpmovsxbw(&self, dst: XMMRegister, src: Operand) = Self::vpmovsxbw_operand);
rt::forward!(Assembler as Vpmovsxbw<XMMRegister>: vpmovsxbw(&self, dst: XMMRegister, src: XMMRegister) = Self::vpmovsxbw);
rt::forward!(Assembler as Vpmovsxdq<Operand>: vpmovsxdq(&self, dst: XMMRegister, src: Operand) = Self::vpmovsxdq_operand);
rt::forward!(Assembler as Vpmovsxdq<XMMRegister>: vpmovsxdq(&self, dst: XMMRegister, src: XMMRegister) = Self::vpmovsxdq);
rt::forward!(Assembler as Vpmovsxwd<Operand>: vpmovsxwd(&self, dst: XMMRegister, src: Operand) = Self::vpmovsxwd_operand);
rt::forward!(Assembler as Vpmovsxwd<XMMRegister>: vpmovsxwd(&self, dst: XMMRegister, src: XMMRegister) = Self::vpmovsxwd);
rt::forward!(Assembler as Vpmovzxbw<Operand>: vpmovzxbw(&self, dst: XMMRegister, src: Operand) = Self::vpmovzxbw_operand);
rt::forward!(Assembler as Vpmovzxbw<XMMRegister>: vpmovzxbw(&self, dst: XMMRegister, src: XMMRegister) = Self::vpmovzxbw);
rt::forward!(Assembler as Vpmovzxdq<Operand>: vpmovzxdq(&self, dst: XMMRegister, src: Operand) = Self::vpmovzxdq_operand);
rt::forward!(Assembler as Vpmovzxdq<XMMRegister>: vpmovzxdq(&self, dst: XMMRegister, src: XMMRegister) = Self::vpmovzxdq);
rt::forward!(Assembler as Vpmovzxwd<Operand>: vpmovzxwd(&self, dst: XMMRegister, src: Operand) = Self::vpmovzxwd_operand);
rt::forward!(Assembler as Vpmovzxwd<XMMRegister>: vpmovzxwd(&self, dst: XMMRegister, src: XMMRegister) = Self::vpmovzxwd);
rt::forward!(Assembler as Vpextrb<Operand>: vpextrb(&self, dst: Operand, src: XMMRegister, imm8: u8) = Self::vpextrb);
rt::forward!(Assembler as Vpextrb<Register>: vpextrb(&self, dst: Register, src: XMMRegister, imm8: u8) = Self::vpextrb_register);
rt::forward!(Assembler as Vpextrw<Operand>: vpextrw(&self, dst: Operand, src: XMMRegister, imm8: u8) = Self::vpextrw);
rt::forward!(Assembler as Vpextrw<Register>: vpextrw(&self, dst: Register, src: XMMRegister, imm8: u8) = Self::vpextrw_register);
rt::forward!(Assembler as Vmovsd<XMMRegister, Operand>: vmovsd(&self, dst: XMMRegister, src: Operand) = Self::vmovsd);
rt::forward!(Assembler as Vmovsd<Operand, XMMRegister>: vmovsd(&self, dst: Operand, src: XMMRegister) = Self::vmovsd_operand);
rt::forward!(Assembler as Vcvtps2pd<Operand>: vcvtps2pd(&self, dst: XMMRegister, src2: Operand) = Self::vcvtps2pd_operand);
rt::forward!(Assembler as Vcvtps2pd<XMMRegister>: vcvtps2pd(&self, dst: XMMRegister, src2: XMMRegister) = Self::vcvtps2pd);
rt::forward!(Assembler as Vandps<Operand>: vandps(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) = Self::vandps_operand);
rt::forward!(Assembler as Vandps<XMMRegister>: vandps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) = Self::vandps);
rt::forward!(Assembler as Vaddss<Operand>: vaddss(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) = Self::vaddss_operand);
rt::forward!(Assembler as Vaddss<XMMRegister>: vaddss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) = Self::vaddss);
rt::forward!(Assembler as Vaddsd<Operand>: vaddsd(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) = Self::vaddsd_operand);
rt::forward!(Assembler as Vaddsd<XMMRegister>: vaddsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) = Self::vaddsd);
rt::forward!(Assembler as Vsqrtsd<Operand>: vsqrtsd(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) = Self::vsqrtsd_operand);
rt::forward!(Assembler as Vsqrtsd<XMMRegister>: vsqrtsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) = Self::vsqrtsd);
rt::forward!(Assembler as Vpsllw<u8>: vpsllw(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) = Self::vpsllw_u8);
rt::forward!(Assembler as Vpsraw<u8>: vpsraw(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) = Self::vpsraw_u8);
rt::forward!(Assembler as Vpsrlq<u8>: vpsrlq(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) = Self::vpsrlq_u8);
rt::forward!(Assembler as Vpsrlw<u8>: vpsrlw(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) = Self::vpsrlw_u8);
rt::forward!(Assembler as Vroundss<XMMRegister>: vroundss(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mode: RoundingMode) = Self::vroundss);
rt::forward!(Assembler as Vroundss<Operand>: vroundss(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mode: RoundingMode) = Self::vroundss_operand);
rt::forward!(Assembler as Vroundsd<XMMRegister>: vroundsd(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mode: RoundingMode) = Self::vroundsd);
rt::forward!(Assembler as Vroundsd<Operand>: vroundsd(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mode: RoundingMode) = Self::vroundsd_operand);

pub trait Vinstr<T>: Sized {
    unsafe fn vinstr(
        &self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: T,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    );
}

rt::forward!(Assembler as Vmovss<XMMRegister, Operand>: vmovss(&self, dst: XMMRegister, src: Operand) = Self::vmovss);
rt::forward!(Assembler as Vmovss<Operand, XMMRegister>: vmovss(&self, dst: Operand, src: XMMRegister) = Self::vmovss_operand);
rt::forward!(Assembler as Vmovups<XMMRegister, XMMRegister>: vmovups(&self, dst: XMMRegister, src: XMMRegister) = Self::vmovups);
rt::forward!(Assembler as Vmovups<XMMRegister, Operand>: vmovups(&self, dst: XMMRegister, src: Operand) = Self::vmovups_operand);
rt::forward!(Assembler as Vmovups<Operand, XMMRegister>: vmovups(&self, dst: Operand, src: XMMRegister) = Self::vmovups_operand_operand);
rt::forward!(Assembler as Vinsertps<XMMRegister>: vinsertps(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) = Self::vinsertps);
rt::forward!(Assembler as Vinsertps<Operand>: vinsertps(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) = Self::vinsertps_operand);
rt::forward!(Assembler as Vpshuflw<XMMRegister>: vpshuflw(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) = Self::vpshuflw);
rt::forward!(Assembler as Vpshuflw<Operand>: vpshuflw(&self, dst: XMMRegister, src: Operand, imm8: u8) = Self::vpshuflw_operand);
rt::forward!(Assembler as Vpshufhw<XMMRegister>: vpshufhw(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) = Self::vpshufhw);
rt::forward!(Assembler as Vpshufhw<Operand>: vpshufhw(&self, dst: XMMRegister, src: Operand, imm8: u8) = Self::vpshufhw_operand);
rt::forward!(Assembler as Vpblendw<XMMRegister>: vpblendw(&self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: u8) = Self::vpblendw);
rt::forward!(Assembler as Vpblendw<Operand>: vpblendw(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mask: u8) = Self::vpblendw_operand);

pub trait VinstrYmmRegister<Op>: Sized {
    unsafe fn vinstr(
        &self,
        op: u8,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: Op,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    );
}

pub trait EmitRex64<T>: Sized {
    unsafe fn emit_rex_64(&self, rm_reg: T);
}

pub trait EmitOptionalRex32<T>: Sized {
    unsafe fn emit_optional_rex_32(&self, rm_reg: T);
}

pub trait EmitRex64WithReg<T>: Sized {
    unsafe fn emit_rex_64(&self, reg: Register, rm_reg: T);
}

pub trait EmitOptionalRex32WithReg<T>: Sized {
    unsafe fn emit_optional_rex_32(&self, reg: Register, rm_reg: T);
}

pub trait EmitRex32<T>: Sized {
    unsafe fn emit_rex_32(&self, reg: Register, rm_reg: T);
}

rt::forward!(Assembler as EmitAdd<Register, Register>: emit_add(&self, dst: Register, src: Register, size: i32) = Self::emit_add);
rt::forward!(Assembler as EmitAdd<Register, Immediate>: emit_add(&self, dst: Register, src: Immediate, size: i32) = Self::emit_add_immediate);
rt::forward!(Assembler as EmitAdd<Register, Operand>: emit_add(&self, dst: Register, src: Operand, size: i32) = Self::emit_add_operand);
rt::forward!(Assembler as EmitAdd<Operand, Register>: emit_add(&self, dst: Operand, src: Register, size: i32) = Self::emit_add_operand_operand);
rt::forward!(Assembler as EmitAdd<Operand, Immediate>: emit_add(&self, dst: Operand, src: Immediate, size: i32) = Self::emit_add_operand_operand_immediate);
rt::forward!(Assembler as EmitAdc<Immediate>: emit_adc(&self, dst: Register, src: Immediate, size: i32) = Self::emit_adc_immediate);
rt::forward!(Assembler as EmitAdc<Operand>: emit_adc(&self, dst: Register, src: Operand, size: i32) = Self::emit_adc_operand);
rt::forward!(Assembler as EmitAndRegister<Register>: emit_and(&self, dst: Register, src: Register, size: i32) = Self::emit_and);
rt::forward!(Assembler as EmitAnd<Register, Operand>: emit_and(&self, dst: Register, src: Operand, size: i32) = Self::emit_and_operand);
rt::forward!(Assembler as EmitAndRegister<Immediate>: emit_and(&self, dst: Register, src: Immediate, size: i32) = Self::emit_and_immediate);
rt::forward!(Assembler as EmitAnd<Operand, Immediate>: emit_and(&self, dst: Operand, src: Immediate, size: i32) = Self::emit_and_operand_operand);
rt::forward!(Assembler as EmitCmp<Register, Register>: emit_cmp(&self, dst: Register, src: Register, size: i32) = Self::emit_cmp);
rt::forward!(Assembler as EmitAlignedCmp<Register, Register>: emit_aligned_cmp(&self, dst: Register, src: Register, size: i32) = Self::emit_aligned_cmp);
rt::forward!(Assembler as EmitCmp<Register, Operand>: emit_cmp(&self, dst: Register, src: Operand, size: i32) = Self::emit_cmp_operand);
rt::forward!(Assembler as EmitAlignedCmp<Register, Operand>: emit_aligned_cmp(&self, dst: Register, src: Operand, size: i32) = Self::emit_aligned_cmp_operand);
rt::forward!(Assembler as EmitCmp<Operand, Register>: emit_cmp(&self, dst: Operand, src: Register, size: i32) = Self::emit_cmp_operand_operand);
rt::forward!(Assembler as EmitAlignedCmp<Operand, Register>: emit_aligned_cmp(&self, dst: Operand, src: Register, size: i32) = Self::emit_aligned_cmp_operand_operand);
rt::forward!(Assembler as EmitCmp<Register, Immediate>: emit_cmp(&self, dst: Register, src: Immediate, size: i32) = Self::emit_cmp_immediate);
rt::forward!(Assembler as EmitAlignedCmp<Register, Immediate>: emit_aligned_cmp(&self, dst: Register, src: Immediate, size: i32) = Self::emit_aligned_cmp_immediate);
rt::forward!(Assembler as EmitCmp<Operand, Immediate>: emit_cmp(&self, dst: Operand, src: Immediate, size: i32) = Self::emit_cmp_operand_operand_immediate);
rt::forward!(Assembler as EmitAlignedCmp<Operand, Immediate>: emit_aligned_cmp(&self, dst: Operand, src: Immediate, size: i32) = Self::emit_aligned_cmp_operand_operand_immediate);
rt::forward!(Assembler as EmitOr<Register, Register>: emit_or(&self, dst: Register, src: Register, size: i32) = Self::emit_or);
rt::forward!(Assembler as EmitOr<Register, Operand>: emit_or(&self, dst: Register, src: Operand, size: i32) = Self::emit_or_operand);
rt::forward!(Assembler as EmitOr<Register, Immediate>: emit_or(&self, dst: Register, src: Immediate, size: i32) = Self::emit_or_immediate);
rt::forward!(Assembler as EmitOr<Operand, Immediate>: emit_or(&self, dst: Operand, src: Immediate, size: i32) = Self::emit_or_operand_operand_immediate);
rt::forward!(Assembler as EmitSbb<Immediate>: emit_sbb(&self, dst: Register, src: Immediate, size: i32) = Self::emit_sbb_immediate);
rt::forward!(Assembler as EmitSbb<Operand>: emit_sbb(&self, dst: Register, src: Operand, size: i32) = Self::emit_sbb_operand);
rt::forward!(Assembler as EmitSub<Register, Register>: emit_sub(&self, dst: Register, src: Register, size: i32) = Self::emit_sub);
rt::forward!(Assembler as EmitSub<Register, Immediate>: emit_sub(&self, dst: Register, src: Immediate, size: i32) = Self::emit_sub_immediate);
rt::forward!(Assembler as EmitSub<Register, Operand>: emit_sub(&self, dst: Register, src: Operand, size: i32) = Self::emit_sub_operand);
rt::forward!(Assembler as EmitSub<Operand, Register>: emit_sub(&self, dst: Operand, src: Register, size: i32) = Self::emit_sub_operand_operand);
rt::forward!(Assembler as EmitSub<Operand, Immediate>: emit_sub(&self, dst: Operand, src: Immediate, size: i32) = Self::emit_sub_operand_operand_immediate);
rt::forward!(Assembler as EmitAlignedTest<Register, Register>: emit_aligned_test(&self, dst: Register, src: Register, size: i32) = Self::emit_aligned_test);
rt::forward!(Assembler as EmitAlignedTest<Register, Immediate>: emit_aligned_test(&self, reg: Register, mask: Immediate, size: i32) = Self::emit_aligned_test_immediate);
rt::forward!(Assembler as EmitAlignedTest<Operand, Register>: emit_aligned_test(&self, op: Operand, reg: Register, size: i32) = Self::emit_aligned_test_operand);
rt::forward!(Assembler as EmitAlignedTest<Operand, Immediate>: emit_aligned_test(&self, op: Operand, mask: Immediate, size: i32) = Self::emit_aligned_test_operand_immediate);
rt::forward!(Assembler as EmitTest<Register, Operand>: emit_test(&self, reg: Register, op: Operand, size: i32) = Self::emit_test);
rt::forward!(Assembler as EmitAlignedTest<Register, Operand>: emit_aligned_test(&self, reg: Register, op: Operand, size: i32) = Self::emit_aligned_test_operand_register);
rt::forward!(Assembler as EmitXor<Register>: emit_xor(&self, dst: Register, src: Register, size: i32) = Self::emit_xor);
rt::forward!(Assembler as EmitXorOperand<Register, Operand>: emit_xor(&self, dst: Register, src: Operand, size: i32) = Self::emit_xor_operand);
rt::forward!(Assembler as EmitXor<Immediate>: emit_xor(&self, dst: Register, src: Immediate, size: i32) = Self::emit_xor_immediate);
rt::forward!(Assembler as EmitXorOperand<Operand, Immediate>: emit_xor(&self, dst: Operand, src: Immediate, size: i32) = Self::emit_xor_operand_operand);

/// Helper class that ensures that there is enough space for generating
/// instructions and relocation information.  The constructor makes
/// sure that there is enough space and (in debug mode) the destructor
/// checks that we did not generate too much.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnsureSpace {
    pub assembler: Ptr<Assembler>,
}

impl EnsureSpace {
    #[inline(always)]
    pub unsafe fn new(assembler: Ptr<Assembler>) -> Self {
        let this = Self { assembler };
        if this.assembler.buffer_overflow() {
            this.assembler.grow_buffer();
        }
        this
    }
}

impl CpuFeatures {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn supports_optimizer() -> bool { true }
}

impl Assembler {
    // -----------------------------------------------------------------------------
    // Implementation of Assembler

    #[inline]
    pub unsafe fn emit_rex_64_with_reg(&self, reg: Register, rm_reg: Register) {
        self.emit((0x48 | (reg.high_bit() << 2) | rm_reg.high_bit()) as u8);
    }
}

rt::forward!(Assembler as EmitRex64WithReg<Register>: emit_rex_64(&self, reg: Register, rm_reg: Register) = Self::emit_rex_64_with_reg);

impl Assembler {
    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of both register codes.
    /// High bit of reg goes to REX.R, high bit of rm_reg goes to REX.B.
    /// REX.W is set.
    #[inline]
    pub unsafe fn emit_rex_64_with_reg_xmm_register(&self, reg: XMMRegister, rm_reg: Register) {
        self.emit((0x48 | ((reg.code() & 8) as i32 >> 1) | (rm_reg.code() as i32 >> 3)) as u8);
    }

    #[inline]
    pub unsafe fn emit_rex_64_with_reg_xmm_register_register(&self, reg: Register, rm_reg: XMMRegister) {
        self.emit((0x48 | ((reg.code() & 8) as i32 >> 1) | (rm_reg.code() as i32 >> 3)) as u8);
    }

    #[inline]
    pub unsafe fn emit_rex_64_with_reg_2_xmm_registers(&self, reg: XMMRegister, rm_reg: XMMRegister) {
        self.emit((0x48 | ((reg.code() & 8) as i32 >> 1) | (rm_reg.code() as i32 >> 3)) as u8);
    }

    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of the destination, index, and base register codes.
    /// The high bit of reg is used for REX.R, the high bit of op's base
    /// register is used for REX.B, and the high bit of op's index register
    /// is used for REX.X.  REX.W is set.
    #[inline]
    pub unsafe fn emit_rex_64_with_reg_operand(&self, reg: Register, op: Operand) {
        self.emit(0x48 | ((reg.high_bit() as u8) << 2) | op.rex());
    }
}

rt::forward!(Assembler as EmitRex64WithReg<Operand>: emit_rex_64(&self, reg: Register, op: Operand) = Self::emit_rex_64_with_reg_operand);

impl Assembler {
    #[inline]
    pub unsafe fn emit_rex_64_with_reg_xmm_register_operand(&self, reg: XMMRegister, op: Operand) {
        self.emit(0x48 | ((reg.code() & 8) as i32 >> 1) as u8 | op.rex());
    }

    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of the register code.
    /// The high bit of register is used for REX.B.
    /// REX.W is set and REX.R and REX.X are clear.
    #[inline]
    pub unsafe fn emit_rex_64_with_rm_reg(&self, rm_reg: Register) {
        // DCHECK_EQ(rm_reg.code() & 0xf, rm_reg.code());
        self.emit((0x48 | rm_reg.high_bit()) as u8);
    }
}

rt::forward!(Assembler as EmitRex64<Register>: emit_rex_64(&self, rm_reg: Register) = Self::emit_rex_64_with_rm_reg);

impl Assembler {
    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of the index and base register codes.
    /// The high bit of op's base register is used for REX.B, and the high
    /// bit of op's index register is used for REX.X.
    /// REX.W is set and REX.R clear.
    #[inline]
    pub unsafe fn emit_rex_64_with_op(&self, op: Operand) { self.emit(0x48 | op.rex()); }
}

rt::forward!(Assembler as EmitRex64<Operand>: emit_rex_64(&self, op: Operand) = Self::emit_rex_64_with_op);

impl Assembler {
    /// High bit of reg goes to REX.R, high bit of rm_reg goes to REX.B.
    /// REX.W is clear.
    #[inline]
    pub unsafe fn emit_rex_32_with_rm_reg(&self, reg: Register, rm_reg: Register) {
        self.emit((0x40 | (reg.high_bit() << 2) | rm_reg.high_bit()) as u8);
    }
}

rt::forward!(Assembler as EmitRex32<Register>: emit_rex_32(&self, reg: Register, rm_reg: Register) = Self::emit_rex_32_with_rm_reg);

impl Assembler {
    /// The high bit of reg is used for REX.R, the high bit of op's base
    /// register is used for REX.B, and the high bit of op's index register
    /// is used for REX.X.  REX.W is cleared.
    #[inline]
    pub unsafe fn emit_rex_32_with_op(&self, reg: Register, op: Operand) {
        self.emit(0x40 | ((reg.high_bit() as u8) << 2) | op.rex());
    }
}

rt::forward!(Assembler as EmitRex32<Operand>: emit_rex_32(&self, reg: Register, op: Operand) = Self::emit_rex_32_with_op);

impl Assembler {
    /// High bit of rm_reg goes to REX.B.
    /// REX.W, REX.R and REX.X are clear.
    #[inline]
    pub unsafe fn emit_rex_32(&self, rm_reg: Register) { self.emit((0x40 | rm_reg.high_bit()) as u8); }

    /// High bit of reg goes to REX.R, high bit of rm_reg goes to REX.B.
    /// REX.W is cleared.  If no REX bits are set, no byte is emitted.
    #[inline]
    pub unsafe fn emit_optional_rex_32_with_rm_reg(&self, reg: Register, rm_reg: Register) {
        let rex_bits = ((reg.high_bit() << 2) | rm_reg.high_bit()) as u8;
        if rex_bits != 0 {
            self.emit(0x40 | rex_bits);
        }
    }
}

rt::forward!(Assembler as EmitOptionalRex32WithReg<Register>: emit_optional_rex_32(&self, reg: Register, rm_reg: Register) = Self::emit_optional_rex_32_with_rm_reg);

impl Assembler {
    /// The high bit of reg is used for REX.R, the high bit of op's base
    /// register is used for REX.B, and the high bit of op's index register
    /// is used for REX.X.  REX.W is cleared.  If no REX bits are set, nothing
    /// is emitted.
    #[inline]
    pub unsafe fn emit_optional_rex_32_with_op(&self, reg: Register, op: Operand) {
        let rex_bits = ((reg.high_bit() as u8) << 2) | op.rex();
        if rex_bits != 0 {
            self.emit(0x40 | rex_bits);
        }
    }
}

rt::forward!(Assembler as EmitOptionalRex32WithReg<Operand>: emit_optional_rex_32(&self, reg: Register, op: Operand) = Self::emit_optional_rex_32_with_op);

impl Assembler {
    /// As for emit_optional_rex_32(Register, Operand), except that
    /// the register is an XMM register.
    #[inline]
    pub unsafe fn emit_optional_rex_32_xmm_register_with_op(&self, reg: XMMRegister, op: Operand) {
        let rex_bits = ((reg.code() & 8) as i32 >> 1) as u8 | op.rex();
        if rex_bits != 0 {
            self.emit(0x40 | rex_bits);
        }
    }

    /// As for emit_optional_rex_32(Register, Register), except that
    /// the registers are XMM registers.
    #[inline]
    pub unsafe fn emit_optional_rex_32_xmm_register_with_base(&self, reg: XMMRegister, base: XMMRegister) {
        let rex_bits = (((reg.code() & 8) as i32 >> 1) | ((base.code() & 8) as i32 >> 3)) as u8;
        if rex_bits != 0 {
            self.emit(0x40 | rex_bits);
        }
    }

    /// As for emit_optional_rex_32(Register, Register), except that
    /// one of the registers is an XMM registers.
    #[inline]
    pub unsafe fn emit_optional_rex_32_xmm_register_with_base_register(&self, reg: XMMRegister, base: Register) {
        let rex_bits = (((reg.code() & 8) as i32 >> 1) | ((base.code() & 8) as i32 >> 3)) as u8;
        if rex_bits != 0 {
            self.emit(0x40 | rex_bits);
        }
    }

    /// As for emit_optional_rex_32(Register, Register), except that
    /// one of the registers is an XMM registers.
    #[inline]
    pub unsafe fn emit_optional_rex_32_with_base(&self, reg: Register, base: XMMRegister) {
        let rex_bits = (((reg.code() & 8) as i32 >> 1) | ((base.code() & 8) as i32 >> 3)) as u8;
        if rex_bits != 0 {
            self.emit(0x40 | rex_bits);
        }
    }

    /// Optionally do as emit_rex_32(Register) if the register number has
    /// the high bit set.
    #[inline]
    pub unsafe fn emit_optional_rex_32(&self, rm_reg: Register) {
        if rm_reg.high_bit() != 0 {
            self.emit(0x41);
        }
    }
}

rt::forward!(Assembler as EmitOptionalRex32<Register>: emit_optional_rex_32(&self, rm_reg: Register) = Self::emit_optional_rex_32);

impl Assembler {
    #[inline]
    pub unsafe fn emit_optional_rex_32_xmm_register(&self, rm_reg: XMMRegister) {
        if rm_reg.high_bit() != 0 {
            self.emit(0x41);
        }
    }

    /// Optionally do as emit_rex_32(Operand) if the operand register
    /// numbers have a high bit set.
    #[inline]
    pub unsafe fn emit_optional_rex_32_operand(&self, op: Operand) {
        if op.rex() != 0 {
            self.emit(0x40 | op.rex());
        }
    }
}

rt::forward!(Assembler as EmitOptionalRex32<Operand>: emit_optional_rex_32(&self, op: Operand) = Self::emit_optional_rex_32_operand);

impl Assembler {
    /// Prefix helpers for instructions with a byte-register operand. A REX (or
    /// REX2) prefix is required to address sil/dil/bpl/spl and r8b-r15b instead
    /// of ah/ch/dh/bh, so it is always emitted unless every byte operand is one of
    /// al, cl, dl and bl, in which case it is only emitted if the other operands
    /// need it. Extended registers are never byte registers, so they always get
    /// REX2.
    /// {byte_reg} is the only operand: no REX/REX2 prefix is emitted for al, bl,
    /// cl, dl (the 0F escape still is, for map 1).
    #[inline]
    pub unsafe fn emit_rex2_or_optional_rex_8(&self, byte_reg: Register, m: Rex2MapID) {
        if !byte_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            self.emit_rex2_or_rex_32(byte_reg, m);
        } else {
            // The only operand is one of al, bl, cl, dl: no REX/REX2 prefix is needed.
            self.emit_legacy_map_escape(m);
        }
    }

    #[inline]
    pub unsafe fn emit_rex2_or_optional_rex_8_operand(&self, byte_reg: Register, op: Operand, m: Rex2MapID) {
        if !byte_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            self.emit_rex2_or_rex_32_p2(byte_reg, op, m);
        } else {
            self.emit_optional_rex2_or_rex_32_register(byte_reg, op, m);
        }
    }

    /// Both registers are byte operands and the only operands: no REX/REX2 prefix
    /// is emitted if both are one of al, bl, cl, dl (the 0F escape still is, for
    /// map 1).
    #[inline]
    pub unsafe fn emit_rex2_or_optional_rex_8_register(&self, byte_reg: Register, byte_rm_reg: Register, m: Rex2MapID) {
        if !byte_reg.is_byte_register() || !byte_rm_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            self.emit_rex2_or_rex_32_p2(byte_reg, byte_rm_reg, m);
        } else {
            // Both operands are one of al, bl, cl, dl: no REX/REX2 prefix is needed.
            self.emit_legacy_map_escape(m);
        }
    }

    /// Only {byte_rm_reg} is a byte operand ({reg} is a full-width register), as
    /// in movzx/movsx from a byte register.
    #[inline]
    pub unsafe fn emit_rex2_or_optional_rex_8_rm(&self, reg: Register, byte_rm_reg: Register, m: Rex2MapID) {
        if !byte_rm_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            self.emit_rex2_or_rex_32_p2(reg, byte_rm_reg, m);
        } else {
            self.emit_optional_rex2_or_rex_32_register(reg, byte_rm_reg, m);
        }
    }

    /// byte 1 of 3-byte VEX
    #[inline]
    pub unsafe fn emit_vex3_byte1(&self, reg: XMMRegister, rm: XMMRegister, m: LeadingOpcode) {
        let rxb = (!((reg.high_bit() << 2) | rm.high_bit()) as u8) << 5;
        self.emit(rxb | m as u8);
    }

    /// byte 1 of 3-byte VEX
    #[inline]
    pub unsafe fn emit_vex3_byte1_operand(&self, reg: XMMRegister, rm: Operand, m: LeadingOpcode) {
        let rxb = !(((reg.high_bit() as u8) << 2) | rm.rex()) << 5;
        self.emit(rxb | m as u8);
    }

    /// byte 1 of 2-byte VEX
    #[inline]
    pub unsafe fn emit_vex2_byte1(&self, reg: XMMRegister, v: XMMRegister, l: AssemblerVectorLength, pp: SIMDPrefix) {
        // The 2-byte VEX prefix encodes can only address xmm0-15.
        // DCHECK_EQ(v.code() & 0xf, v.code());
        let rv = (!((reg.high_bit() << 4) | v.code() as i32) as u8) << 3;
        self.emit(rv | l as u8 | pp as u8);
    }

    /// byte 2 of 3-byte VEX
    #[inline]
    pub unsafe fn emit_vex3_byte2(&self, w: VexW, v: XMMRegister, l: AssemblerVectorLength, pp: SIMDPrefix) {
        self.emit(w as u8 | ((!(v.code() as u8) & 0xf) << 3) | l as u8 | pp as u8);
    }

    #[inline]
    pub unsafe fn emit_vex_prefix(
        &self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: XMMRegister,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
    ) {
        if rm.high_bit() != 0 || mm != Self::_0_F || !matches!(w, VexW::W0) {
            self.emit_vex3_byte0();
            self.emit_vex3_byte1(reg, rm, mm);
            self.emit_vex3_byte2(w, vreg, l, pp);
        } else {
            self.emit_vex2_byte0();
            self.emit_vex2_byte1(reg, vreg, l, pp);
        }
    }
}

rt::forward!(Assembler as EmitVexPrefix<XMMRegister>: emit_vex_prefix(&self, reg: XMMRegister, vreg: XMMRegister, rm: XMMRegister, l: AssemblerVectorLength, pp: SIMDPrefix, mm: LeadingOpcode, w: VexW) = Self::emit_vex_prefix);

impl Assembler {
    #[inline]
    pub unsafe fn emit_vex_prefix_register(
        &self,
        reg: Register,
        vreg: Register,
        rm: Register,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
    ) {
        let ireg = RegisterBase::<XMMRegister>::from_code(reg.code());
        let ivreg = RegisterBase::<XMMRegister>::from_code(vreg.code());
        let irm = RegisterBase::<XMMRegister>::from_code(rm.code());
        self.emit_vex_prefix(ireg, ivreg, irm, l, pp, mm, w);
    }

    #[inline]
    pub unsafe fn emit_vex_prefix_operand(
        &self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: Operand,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
    ) {
        if rm.rex() != 0 || mm != Self::_0_F || !matches!(w, VexW::W0) {
            self.emit_vex3_byte0();
            self.emit_vex3_byte1_operand(reg, rm, mm);
            self.emit_vex3_byte2(w, vreg, l, pp);
        } else {
            self.emit_vex2_byte0();
            self.emit_vex2_byte1(reg, vreg, l, pp);
        }
    }
}

rt::forward!(Assembler as EmitVexPrefix<Operand>: emit_vex_prefix(&self, reg: XMMRegister, vreg: XMMRegister, rm: Operand, l: AssemblerVectorLength, pp: SIMDPrefix, mm: LeadingOpcode, w: VexW) = Self::emit_vex_prefix_operand);

impl Assembler {
    #[inline]
    pub unsafe fn emit_vex_prefix_register_operand(
        &self,
        reg: Register,
        vreg: Register,
        rm: Operand,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
    ) {
        let ireg = RegisterBase::<XMMRegister>::from_code(reg.code());
        let ivreg = RegisterBase::<XMMRegister>::from_code(vreg.code());
        self.emit_vex_prefix_operand(ireg, ivreg, rm, l, pp, mm, w);
    }

    /// Emit the vector-form EVEX prefix (reuses emit_evex_byte0() above). Shared
    /// by any EVEX-encoded feature (AVX10, APX).
    /// Vector-form EVEX prefix, shared by AVX10.1 and APX.
    #[inline]
    pub unsafe fn emit_evex_byte1(&self, reg: XMMRegister, rm: XMMRegister, m: LeadingOpcode) {
        let rxb = (!((reg.high_bit() << 2) | (rm.bit4() << 1) | rm.high_bit()) as u8) << 5;
        let r1 = if reg.bit4() != 0 { 0i32 } else { 0x10i32 } as u8;
        self.emit(rxb | r1 | m as u8);
    }

    #[inline]
    pub unsafe fn emit_evex_byte1_operand(&self, reg: XMMRegister, rm: Operand, m: LeadingOpcode) {
        // Same base/index EGPR routing as the APX legacy-extended EVEX prefix; the
        // only vector-specific field here is the 3-bit map id (m).
        let r3 = (!reg.high_bit() & 1) as u8;
        let x3b3 = !rm.rex() & 3;
        let r4 = (!reg.bit4() & 1) as u8;
        let b4: u8 = 0;
        self.emit(
            (((r3 as LeadingOpcode) << 7)
                | ((x3b3 as LeadingOpcode) << 5)
                | ((r4 as LeadingOpcode) << 4)
                | ((b4 as LeadingOpcode) << 3)
                | m) as u8,
        );
    }

    #[inline]
    pub unsafe fn emit_evex_byte2(&self, w: VexW, v: XMMRegister, pp: SIMDPrefix) {
        // Register-direct r/m (ModRM.mod == 3): EVEX.U must be 1.
        self.emit(w as u8 | ((!(v.code() as u8) & 0xf) << 3) | 4 | pp as u8);
    }

    #[inline]
    pub unsafe fn emit_evex_byte2_operand(&self, w: VexW, v: XMMRegister, rm: Operand, pp: SIMDPrefix) {
        let u: u8 = 1;
        self.emit(w as u8 | ((!(v.code() as u8) & 0xf) << 3) | (u << 2) | pp as u8);
    }

    /// TODO(fanchen): support b(broadcast).
    #[inline]
    pub unsafe fn emit_evex_byte3(&self, l: AssemblerVectorLength, v: XMMRegister, aaa: OpMask, z: MaskingType) {
        let v1 = if v.bit4() != 0 { 0i32 } else { 8i32 } as u8;
        self.emit(z as u8 | ((l as u8) << 3) | v1 | aaa as u8);
    }

    #[inline]
    pub unsafe fn emit_evex_prefix(
        &self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: XMMRegister,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
        aaa: OpMask,
        z: MaskingType,
    ) {
        self.emit_evex_byte0();
        self.emit_evex_byte1(reg, rm, mm);
        self.emit_evex_byte2(w, vreg, pp);
        self.emit_evex_byte3(l, vreg, aaa, z);
    }

    #[inline]
    pub unsafe fn emit_evex_prefix_operand(
        &self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: Operand,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
        aaa: OpMask,
        z: MaskingType,
    ) {
        self.emit_evex_byte0();
        self.emit_evex_byte1_operand(reg, rm, mm);
        self.emit_evex_byte2_operand(w, vreg, rm, pp);
        self.emit_evex_byte3(l, vreg, aaa, z);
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
        (read_unaligned_value::<i32>(pc) as usize).wrapping_add(pc).wrapping_add(4)
    }

    #[inline]
    pub unsafe fn set_target_address_at(
        pc: usize,
        constant_pool: usize,
        target: usize,
        jit_allocation: Ptr<WritableJitAllocation>,
        icache_flush_mode: ICacheFlushMode,
    ) {
        if !jit_allocation.is_null() {
            jit_allocation.write_unaligned_value(pc, Self::relative_target_offset(target, pc));
        } else {
            write_unaligned_value(pc, Self::relative_target_offset(target, pc));
        }
        if !matches!(icache_flush_mode, ICacheFlushMode::SKIP_ICACHE_FLUSH) {
            flush_instruction_cache(pc, size_of::<i32>());
        }
    }

    #[inline]
    pub unsafe fn relative_target_offset(target: usize, pc: usize) -> i32 {
        let offset = target.wrapping_sub(pc).wrapping_sub(4);
        rt::dcheck!(is_int32(offset as isize));
        offset as i32
    }

    /// This sets the internal reference at the pc.
    #[inline]
    pub unsafe fn deserialization_set_target_internal_reference_at(
        pc: usize,
        target: usize,
        jit_allocation: Ptr<WritableJitAllocation>,
    ) {
        jit_allocation.write_unaligned_value(pc, target);
    }

    #[inline]
    pub unsafe fn code_target_object_handle_at(&self, pc: usize) -> DirectHandle<Code> {
        DirectHandle::from_handle(self.get_code_target(read_unaligned_value::<i32>(pc) as isize))
    }

    #[inline]
    pub unsafe fn compressed_embedded_object_handle_at(&self, pc: usize) -> DirectHandle<HeapObject> {
        DirectHandle::from_handle(self.get_embedded_object(read_unaligned_value::<u32>(pc) as usize))
    }

    /// During code generation builtin targets in PC-relative call/jump
    /// instructions are temporarily encoded as builtin ID until the generated
    /// code is moved into the code space.
    #[inline]
    pub unsafe fn target_builtin_at(pc: usize) -> Builtin {
        let builtin_id = read_unaligned_value::<i32>(pc);
        rt::dcheck!(Builtins::IsBuiltinId_2(builtin_id));
        builtin_id
    }

    /// Read/modify the uint32 constant used at pc.
    #[inline]
    pub unsafe fn uint32_constant_at(pc: usize, constant_pool: usize) -> u32 { read_unaligned_value(pc) }

    #[inline]
    pub unsafe fn set_uint32_constant_at(
        pc: usize,
        constant_pool: usize,
        new_constant: u32,
        jit_allocation: Ptr<WritableJitAllocation>,
        icache_flush_mode: ICacheFlushMode,
    ) {
        if !jit_allocation.is_null() {
            jit_allocation.write_unaligned_value(pc, new_constant);
        } else {
            write_unaligned_value(pc, new_constant);
        }
        if !matches!(icache_flush_mode, ICacheFlushMode::SKIP_ICACHE_FLUSH) {
            flush_instruction_cache(pc, size_of::<u32>());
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
    /// The modes possibly affected by apply must be in APPLY_MASK.
    #[inline(always)]
    pub unsafe fn apply(&self, delta: isize) {
        if RelocInfo::is_code_target(self.rmode)
            || RelocInfo::is_near_builtin_entry(self.rmode)
            || RelocInfo::is_wasm_stub_call(self.rmode)
        {
            self.jit_allocation
                .write_unaligned_value(self.pc, read_unaligned_value::<i32>(self.pc).wrapping_sub(delta as i32));
        } else if RelocInfo::is_internal_reference(self.rmode) {
            // Absolute code pointer inside code object moves with the code object.
            self.jit_allocation
                .write_unaligned_value(self.pc, read_unaligned_value::<usize>(self.pc).wrapping_add(delta as usize));
        }
    }
}

impl RelocInfo {
    /// this relocation applies to;
    /// can only be called if is_code_target(rmode)
    #[inline(always)]
    // DCHECK(is_code_target(rmode) || is_near_builtin_entry(rmode) || is_wasm_call(rmode) || is_wasm_stub_call(rmode));
    pub unsafe fn target_address(&self) -> usize { Assembler::target_address_at(self.pc, self.constant_pool) }

    /// Read the address of the word containing the target_address in an
    /// instruction stream.  What this means exactly is architecture-independent.
    /// The only architecture-independent user of this function is the serializer.
    /// The serializer uses it to find out how many raw bytes of instruction to
    /// output before the next target.  Architecture-independent code shouldn't
    /// dereference the pointer it gets back from this.
    #[inline(always)]
    // DCHECK(is_code_target(rmode) || is_wasm_call(rmode) || is_wasm_stub_call(rmode) || is_full_embedded_object(rmode)
    //     || is_compressed_embedded_object(rmode) || is_external_reference(rmode) || IsOffHeapTarget(rmode));
    pub unsafe fn target_address_address(&self) -> usize { self.pc }

    /// Returns the address of the constant pool entry where the target address
    /// is held.  This should only be called if is_in_constant_pool returns true.
    #[inline(always)]
    pub unsafe fn constant_pool_entry_address(&self) -> usize { unreachable!() }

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
    pub unsafe fn target_address_size(&self) -> i32 {
        if self.is_coded_specially() {
            Assembler::SPECIAL_TARGET_SIZE
        } else if Self::is_compressed_embedded_object(self.rmode) {
            TAGGED_SIZE
        } else {
            SYSTEM_POINTER_SIZE
        }
    }

    /// Cage base value is used for decompressing compressed embedded references.
    #[inline(always)]
    pub unsafe fn target_object(&self) -> TaggedHeapObject {
        rt::dcheck!(Self::is_code_target(self.rmode) || Self::is_embedded_object_mode(self.rmode));
        if Self::is_compressed_embedded_object(self.rmode) {
            let compressed = read_unaligned_value::<u32>(self.pc);
            rt::dcheck!(!((compressed as isize & SMI_TAG_MASK) == SMI_TAG as isize));
            let obj = TaggedObject::with_usize(V8HeapCompressionScheme::decompress_tagged(compressed));
            return cast::<HeapObject, Object, _, _>(obj);
        }
        rt::dcheck!(Self::is_full_embedded_object(self.rmode));
        cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(read_unaligned_value::<usize>(self.pc)))
    }

    #[inline(always)]
    pub unsafe fn target_object_handle(&self, origin: Ptr<Assembler>) -> DirectHandle<HeapObject> {
        rt::dcheck!(Self::is_code_target(self.rmode) || Self::is_embedded_object_mode(self.rmode));
        if Self::is_code_target(self.rmode) {
            <DirectHandle<HeapObject>>::from_direct_handle_code(origin.code_target_object_handle_at(self.pc))
        } else {
            if Self::is_compressed_embedded_object(self.rmode) {
                return origin.compressed_embedded_object_handle_at(self.pc);
            }
            rt::dcheck!(Self::is_full_embedded_object(self.rmode));
            <DirectHandle<HeapObject>>::from_handle(cast::<HeapObject, Object, _, Handle_2<HeapObject>>(
                read_unaligned_value_2::<Handle<Object>>(self.pc),
            ))
        }
    }

    /// Read the reference in the instruction this relocation
    /// applies to; can only be called if rmode is EXTERNAL_REFERENCE.
    #[inline(always)]
    // DCHECK(rmode == RelocInfo::EXTERNAL_REFERENCE);
    pub unsafe fn target_external_reference(&self) -> usize { read_unaligned_value(self.pc) }
}

impl WritableRelocInfo {
    #[inline(always)]
    pub unsafe fn set_target_external_reference(&self, target: usize, icache_flush_mode: ICacheFlushMode) {
        rt::dcheck!(matches!(self.rmode, RelocInfoMode::EXTERNAL_REFERENCE));
        self.jit_allocation.write_unaligned_value(self.pc, target);
        if !matches!(icache_flush_mode, ICacheFlushMode::SKIP_ICACHE_FLUSH) {
            flush_instruction_cache(self.pc, size_of::<usize>());
        }
    }

    #[inline(always)]
    pub unsafe fn set_wasm_code_pointer(&self, target: usize) {
        rt::dcheck!(matches!(self.rmode, RelocInfoMode::WASM_CODE_POINTER));
        self.jit_allocation.write_unaligned_value(self.pc, target);
    }
}

impl RelocInfo {
    #[inline(always)]
    // DCHECK(rmode == RelocInfo::WASM_CODE_POINTER_TABLE_ENTRY);
    pub unsafe fn wasm_code_pointer_table_entry(&self) -> WasmCodePointer {
        WasmCodePointer::with_value(read_unaligned_value::<u32>(self.pc))
    }
}

impl WritableRelocInfo {
    #[inline(always)]
    pub unsafe fn set_wasm_code_pointer_table_entry(
        &self,
        target: WasmCodePointer,
        icache_flush_mode: ICacheFlushMode,
    ) {
        rt::dcheck!(matches!(self.rmode, RelocInfoMode::WASM_CODE_POINTER_TABLE_ENTRY));
        self.jit_allocation.write_unaligned_value(self.pc, target.value());
        if !matches!(icache_flush_mode, ICacheFlushMode::SKIP_ICACHE_FLUSH) {
            flush_instruction_cache(self.pc, size_of::<usize>());
        }
    }
}

impl RelocInfo {
    /// Read the reference in the instruction this relocation
    /// applies to; can only be called if rmode is INTERNAL_REFERENCE.
    #[inline(always)]
    // DCHECK(rmode == INTERNAL_REFERENCE);
    pub unsafe fn target_internal_reference(&self) -> usize { read_unaligned_value(self.pc) }

    /// Return the JSDispatchHandle this relocation applies to;
    /// can only be called if rmode is JS_DISPATCH_HANDLE.
    #[inline(always)]
    // DCHECK(rmode == JS_DISPATCH_HANDLE);
    pub unsafe fn js_dispatch_handle(&self) -> JSDispatchHandle { read_unaligned_value_3(self.pc) }
}

impl WritableRelocInfo {
    /// Use this overload only when an InstructionStream host is not available.
    #[inline(always)]
    pub unsafe fn set_target_object(&self, target: TaggedHeapObject, icache_flush_mode: ICacheFlushMode) {
        rt::dcheck!(RelocInfo::is_code_target(self.rmode) || RelocInfo::is_embedded_object_mode(self.rmode));
        if RelocInfo::is_compressed_embedded_object(self.rmode) {
            // DCHECK(COMPRESS_POINTERS_BOOL);
            // We must not compress pointers to objects outside of the main pointer
            // compression cage as we wouldn't be able to decompress them with the
            // correct cage base.
            rt::dcheck!(!true || !TrustedHeapLayout::in_trusted_space(target));
            rt::dcheck!(!true || !TrustedHeapLayout::in_code_space(target));
            let tagged = V8HeapCompressionScheme::compress_object(target.base.ptr());
            self.jit_allocation.write_unaligned_value(self.pc, tagged);
        } else {
            rt::dcheck!(RelocInfo::is_full_embedded_object(self.rmode));
            self.jit_allocation.write_unaligned_value(self.pc, target.base.ptr());
        }
        if !matches!(icache_flush_mode, ICacheFlushMode::SKIP_ICACHE_FLUSH) {
            flush_instruction_cache(self.pc, size_of::<usize>());
        }
    }
}

impl RelocInfo {
    /// Decodes builtin ID encoded as a PC-relative offset. This encoding is used
    /// during code generation of call/jump with NEAR_BUILTIN_ENTRY.
    #[inline(always)]
    // DCHECK(is_near_builtin_entry(rmode));
    pub unsafe fn target_builtin_at(&self, origin: Ptr<Assembler>) -> Builtin { Assembler::target_builtin_at(self.pc) }
}

// -----------------------------------------------------------------------------
// Implementation of CpuFeatures

#[inline]
pub unsafe fn xgetbv(xcr: u32) -> usize { rt::xgetbv(xcr) as usize }

pub unsafe fn os_has_avx_support() -> bool {
    // Check whether OS claims to support AVX.
    let feature_mask = xgetbv(0); // XCR_XFEATURE_ENABLED_MASK
    (feature_mask & 6) == 6
}

impl CpuFeatures {
    pub unsafe fn supports_simd128() -> bool {
        if Self::is_supported(CpuFeature::SSE4_1) {
            return true;
        }
        false
    }
}

#[inline]
pub unsafe fn cpu_features_from_compiler() -> CpuFeatureSet {
    // Use compiler-defined macros to detect CPU features enabled by -march flags.
    // These macros are set by Clang/GCC based on the target architecture.
    // Note: SSE2 and CMOV are baseline x64 requirements and not in the enum.
    let features = CpuFeatureSet::new();
    features.add(CpuFeature::SAHF);
    features.add(CpuFeature::SSE3);
    features.add(CpuFeature::SSSE3);
    features.add(CpuFeature::SSE4_1);
    features.add(CpuFeature::SSE4_2);
    features.add(CpuFeature::AVX);
    features.add(CpuFeature::AVX2);
    features.add(CpuFeature::FMA3);
    features.add(CpuFeature::F16C);
    features.add(CpuFeature::BMI1);
    features.add(CpuFeature::BMI2);
    features.add(CpuFeature::LZCNT);
    features.add(CpuFeature::POPCNT);
    features
}

impl CpuFeatures {
    /// Platform-dependent implementation.
    pub unsafe fn probe_impl(cross_compile: bool) {
        // Only use statically determined features for cross compile (snapshot).
        if cross_compile {
            CPU_FEATURES_SUPPORTED.p().bitor_assign(cpu_features_from_compiler());
            return;
        }
        rt::local!(cpu = CPU::construct());
        // SSE2 support is mandatory.
        rt::check!(cpu.has_sse2(), v8_fatal, c"cpu.has_sse2()");
        // CMOV support is mandatory.
        rt::check!(cpu.has_cmov(), v8_fatal, c"cpu.has_cmov()");
        if cpu.has_sse42() {
            Self::set_supported(CpuFeature::SSE4_2);
        }
        if cpu.has_sse41() {
            Self::set_supported(CpuFeature::SSE4_1);
        }
        if cpu.has_ssse3() {
            Self::set_supported(CpuFeature::SSSE3);
        }
        if cpu.has_sse3() {
            Self::set_supported(CpuFeature::SSE3);
        }
        if cpu.has_f16c() {
            Self::set_supported(CpuFeature::F16C);
        }
        if cpu.has_avx() && cpu.has_osxsave() && os_has_avx_support() {
            Self::set_supported(CpuFeature::AVX);
            if cpu.has_avx2() {
                Self::set_supported(CpuFeature::AVX2);
            }
            if cpu.has_avx_vnni() {
                Self::set_supported(CpuFeature::AVX_VNNI);
            }
            if cpu.has_avx_vnni_int8() {
                Self::set_supported(CpuFeature::AVX_VNNI_INT8);
            }
            if cpu.has_fma3() {
                Self::set_supported(CpuFeature::FMA3);
            }
        }
        // SAHF is not generally available in long mode.
        if cpu.has_sahf() && V8_FLAGS.enable_sahf.to_value() {
            Self::set_supported(CpuFeature::SAHF);
        }
        if cpu.has_bmi1() && V8_FLAGS.enable_bmi1.to_value() {
            Self::set_supported(CpuFeature::BMI1);
        }
        if cpu.has_bmi2() && V8_FLAGS.enable_bmi2.to_value() {
            Self::set_supported(CpuFeature::BMI2);
        }
        if cpu.has_lzcnt() && V8_FLAGS.enable_lzcnt.to_value() {
            Self::set_supported(CpuFeature::LZCNT);
        }
        if cpu.has_popcnt() && V8_FLAGS.enable_popcnt.to_value() {
            Self::set_supported(CpuFeature::POPCNT);
        }
        if strcmp(V8_FLAGS.mcpu.to_value().raw(), c"auto".as_ptr()) == 0 {
            if cpu.is_atom() {
                Self::set_supported(CpuFeature::INTEL_ATOM);
            }
        } else if strcmp(V8_FLAGS.mcpu.to_value().raw(), c"atom".as_ptr()) == 0 {
            Self::set_supported(CpuFeature::INTEL_ATOM);
        }
        if cpu.has_intel_jcc_erratum() && V8_FLAGS.intel_jcc_erratum_mitigation.to_value() {
            Self::set_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION);
        }
        // Ensure that supported cpu features make sense. E.g. it is wrong to support
        // AVX but not SSE4_2, if we have --enable-avx and --no-enable-sse4-2, the
        // code above would set AVX to supported, and SSE4_2 to unsupported, then the
        // checks below will set AVX to unsupported.
        if !V8_FLAGS.enable_sse3.to_value() {
            Self::set_unsupported(CpuFeature::SSE3);
        }
        if !V8_FLAGS.enable_ssse3.to_value() || !Self::is_supported(CpuFeature::SSE3) {
            Self::set_unsupported(CpuFeature::SSSE3);
        }
        if !V8_FLAGS.enable_sse4_1.to_value() || !Self::is_supported(CpuFeature::SSSE3) {
            Self::set_unsupported(CpuFeature::SSE4_1);
        }
        if !V8_FLAGS.enable_sse4_2.to_value() || !Self::is_supported(CpuFeature::SSE4_1) {
            Self::set_unsupported(CpuFeature::SSE4_2);
        }
        if !V8_FLAGS.enable_avx.to_value() || !Self::is_supported(CpuFeature::SSE4_2) {
            Self::set_unsupported(CpuFeature::AVX);
        }
        if !V8_FLAGS.enable_avx2.to_value() || !Self::is_supported(CpuFeature::AVX) {
            Self::set_unsupported(CpuFeature::AVX2);
        }
        if !V8_FLAGS.enable_avx_vnni.to_value() || !Self::is_supported(CpuFeature::AVX) {
            Self::set_unsupported(CpuFeature::AVX_VNNI);
        }
        if !V8_FLAGS.enable_avx_vnni_int8.to_value() || !Self::is_supported(CpuFeature::AVX) {
            Self::set_unsupported(CpuFeature::AVX_VNNI_INT8);
        }
        if !V8_FLAGS.enable_fma3.to_value() || !Self::is_supported(CpuFeature::AVX) {
            Self::set_unsupported(CpuFeature::FMA3);
        }
        if !V8_FLAGS.enable_f16c.to_value() || !Self::is_supported(CpuFeature::AVX) {
            Self::set_unsupported(CpuFeature::F16C);
        }
        // Set a static value on whether Simd is supported.
        // This variable is only used for certain archs to query SupportWasmSimd128()
        // at runtime in builtins using an extern ref. Other callers should use
        // CpuFeatures::SupportWasmSimd128().
        *SUPPORTS_SIMD_128.p().m() = Self::supports_simd128();
        if cpu.has_cetss() {
            Self::set_supported(CpuFeature::CETSS);
        }
        // The static variable is used for codegen of certain CETSS instructions.
        *SUPPORTS_CETSS.p().m() =
            Self::is_supported(CpuFeature::CETSS) && OS::is_hardware_enforced_shadow_stacks_enabled();
    }

    pub unsafe fn print_information() {
        Self::probe(false);
        rt::printf(c"CPU features: SSE3=%d SSSE3=%d SSE4_1=%d SSE4_2=%d SAHF=%d AVX=%d AVX2=%d AVX_VNNI=%d AVX_VNNI_INT8=%d FMA3=%d F16C=%d BMI1=%d BMI2=%d LZCNT=%d POPCNT=%d APX_F=%d AVX10_1=%d ATOM=%d\n".p(), rt::va!(Self::is_supported(CpuFeature::SSE3) as i32, Self::is_supported(CpuFeature::SSSE3) as i32, Self::is_supported(CpuFeature::SSE4_1) as i32, Self::is_supported(CpuFeature::SSE4_2) as i32, Self::is_supported(CpuFeature::SAHF) as i32, Self::is_supported(CpuFeature::AVX) as i32, Self::is_supported(CpuFeature::AVX2) as i32, Self::is_supported(CpuFeature::AVX_VNNI) as i32, Self::is_supported(CpuFeature::AVX_VNNI_INT8) as i32, Self::is_supported(CpuFeature::FMA3) as i32, Self::is_supported(CpuFeature::F16C) as i32, Self::is_supported(CpuFeature::BMI1) as i32, Self::is_supported(CpuFeature::BMI2) as i32, Self::is_supported(CpuFeature::LZCNT) as i32, Self::is_supported(CpuFeature::POPCNT) as i32, Self::is_supported(CpuFeature::APX_F) as i32, Self::is_supported(CpuFeature::AVX10_1) as i32, Self::is_supported(CpuFeature::INTEL_ATOM) as i32));
    }
}

impl RelocInfo {
    // -----------------------------------------------------------------------------
    // Implementation of RelocInfo

    // DCHECK(rmode == WASM_CALL || rmode == WASM_STUB_CALL);
    pub unsafe fn wasm_call_tag(&self) -> u32 { read_unaligned_value(self.pc) }
}

impl Operand {
    // -----------------------------------------------------------------------------
    // Implementation of Operand

    /// Offset from existing memory operand.
    /// Offset is added to existing displacement as 32-bit signed values and
    /// this must not overflow.
    pub unsafe fn construct_with_operand(&self, operand: Self, offset: i32) {
        self.m().memory = MemoryOperand { is_label_operand: false, rex: 0, buf: [0; 6], len: 1 };
        rt::dcheck!(operand.memory().len >= 1);
        // Operand encodes REX ModR/M [SIB] [Disp].
        let modrm = operand.memory().buf[0];
        rt::dcheck!(modrm < 0xC0); // Disallow mode 3 (register target).
        let has_sib = (modrm & 7) == 4;
        let mode = modrm & 0xC0;
        let disp_offset: i32 = if has_sib { 2 } else { 1 };
        let base_reg = (if has_sib { operand.memory().buf[1] } else { modrm } & 7) as i32;
        // Mode 0 with rbp/r13 as ModR/M or SIB base register always has a 32-bit
        // displacement.
        let is_baseless = mode == 0 && base_reg == 5; // No base or RIP base.
        let mut disp_value: i32 = 0;
        if mode == 0x80 || is_baseless {
            // Mode 2 or mode 0 with rbp/r13 as base: Word displacement.
            disp_value = read_unaligned_value::<i32>(
                operand.memory().buf.p().cast::<u8>().offset(disp_offset as isize).raw() as usize,
            );
        } else if mode == 0x40 {
            // Mode 1: Byte displacement.
            disp_value = *operand.memory().buf.p().cast::<u8>().offset(disp_offset as isize) as i8 as i32;
        }
        // Write new operand with same registers, but with modified displacement.
        rt::dcheck!(if offset >= 0 {
            disp_value.wrapping_add(offset) > disp_value
        } else {
            disp_value.wrapping_add(offset) < disp_value
        }); // No overflow.
        disp_value = disp_value.wrapping_add(offset);
        self.m().memory.rex = operand.memory().rex;
        if !is_int8(disp_value as isize) || is_baseless {
            // Need 32 bits of displacement, mode 2 or mode 1 with register rbp/r13.
            self.m().memory.buf[0] = (modrm & 0x3F) | if is_baseless { 0i32 } else { 0x80i32 } as u8;
            self.m().memory.len = (disp_offset + 4) as usize;
            write_unaligned_value(
                self.memory.buf.p().cast::<u8>().offset(disp_offset as isize).raw() as usize,
                disp_value,
            );
        } else if disp_value != 0 || base_reg == 5 {
            // Need 8 bits of displacement.
            self.m().memory.buf[0] = (modrm & 0x3F) | 0x40; // Mode 1.
            self.m().memory.len = (disp_offset + 1) as usize;
            *self.memory.buf.p().cast::<u8>().offset(disp_offset as isize).m() = disp_value as u8;
        } else {
            // Need no displacement.
            self.m().memory.buf[0] = modrm & 0x3F; // Mode 0.
            self.m().memory.len = disp_offset as usize;
        }
        if has_sib {
            self.m().memory.buf[1] = operand.memory().buf[1];
        }
    }

    /// Checks whether either base or index register is the given register.
    /// Does not check the "reg" part of the Operand.
    pub unsafe fn address_uses_register(&self, reg: Register) -> bool {
        rt::dcheck!(!self.is_label_operand());
        let code = reg.code() as i32;
        rt::dcheck!((self.memory.buf[0] & 0xC0) != 0xC0);
        // Start with only low three bits of base register. Initial decoding
        // doesn't distinguish on the REX.B bit.
        let mut base_code = (self.memory.buf[0] & 7) as i32;
        if base_code == RSP.code() as i32 {
            // SIB byte present in buf[1].
            // Check the index register from the SIB byte + REX.X prefix.
            let index_code = ((self.memory.buf[1] as i32 >> 3) & 7) | (((self.memory.rex & 2) as i32) << 2);
            // Index code (including REX.X) of 0x04 (rsp) means no index register.
            if index_code != RSP.code() as i32 && index_code == code {
                return true;
            }
            // Add REX.B to get the full base register code.
            base_code = (self.memory.buf[1] & 7) as i32 | (((self.memory.rex & 1) as i32) << 3);
            // A base register of 0x05 (rbp) with mod = 0 means no base register.
            if base_code == RBP.code() as i32 && (self.memory.buf[0] & 0xC0) == 0 {
                return false;
            }
            code == base_code
        } else {
            // A base register with low bits of 0x05 (rbp or r13) and mod = 0 means
            // no base register.
            if base_code == RBP.code() as i32 && (self.memory.buf[0] & 0xC0) == 0 {
                return false;
            }
            base_code |= ((self.memory.rex & 1) as i32) << 3;
            code == base_code
        }
    }
}

impl Assembler {
    pub unsafe fn patch_in_heap_number_request(&self, pc: usize, heap_number: Handle_2<HeapNumber>) {
        write_unaligned_value_2(pc, heap_number);
    }
}

impl ConstPool {
    /// Adds a shared entry to entries. Returns true if this is not the first time
    /// we add this entry, false otherwise.
    /// Partial Constant Pool.
    pub unsafe fn add_shared_entry(&self, data: usize, offset: i32) -> bool {
        let existing = self.entries.find(data.p());
        if eq(existing, self.entries.end_mut()) {
            self.entries
                .insert(make_pair::<Ptr<usize>, i32, _, _, _, _>(data, offset.wrapping_add(Self::MOVE_IMM64_OFFSET)));
            return false;
        }
        // Make sure this is called with strictly ascending offsets.
        // DCHECK_GT(offset + MOVE_IMM64_OFFSET, existing->second);
        self.entries.insert(make_pair::<Ptr<usize>, i32, _, _, _, _>(
            data,
            offset.wrapping_add(Self::MOVE_RIP_RELATIVE_DISP_OFFSET),
        ));
        true
    }

    /// Returns true when partial constant pool is valid for this entry.
    pub unsafe fn try_record_entry(&self, data: isize, mode: RelocInfoMode) -> bool {
        if !V8_FLAGS.partial_constant_pool.to_value() {
            return false;
        }
        // DCHECK_WITH_MSG(v8_flags.text_is_readable, "The partial constant pool requires a readable .text section");
        if !RelocInfo::is_shareable_reloc_mode(mode) {
            return false;
        }
        // Currently, partial constant pool only handles the following kinds of
        // RelocInfo.
        if !matches!(mode, RelocInfoMode::NO_INFO | RelocInfoMode::EXTERNAL_REFERENCE | RelocInfoMode::OFF_HEAP_TARGET)
        {
            return false;
        }
        let raw_data = data as usize;
        let offset = self.assm.pc_offset();
        self.add_shared_entry(raw_data, offset)
    }

    /// Check if the instruction is a rip-relative move.
    pub unsafe fn is_move_rip_relative(&self, instr: usize) -> bool {
        (read_unaligned_value::<u32>(instr) & Self::MOVE_RIP_RELATIVE_MASK) == Self::MOVE_RIP_RELATIVE_INSTR
    }

    /// Discard any pending pool entries.
    pub unsafe fn clear(&self) { self.entries.clear(); }

    pub unsafe fn patch_entries(&self) {
        let iter = self.entries.begin_mut();
        if eq(iter, self.entries.end_mut()) {
            return;
        }
        // Read off the first value/offset pair before starting the loop proper.
        let first_entry_of_range = pair::from_pair_copy_2(*iter.deref());
        while {
            let p = iter.inc();
            let a = self.entries.end_mut();
            ne(*p, a)
        } {
            // Check if we've entered a new set of values.
            if first_entry_of_range.first != iter.arrow().first {
                // Make sure that this iterator is both the (exclusive) end of the
                // previous value's equal range, and the start of this value's equal
                // range.
                // DCHECK_EQ(entries.equal_range(first_entry_of_range.first).second, iter);
                // DCHECK_EQ(entries.equal_range(iter->first).first, iter);
                first_entry_of_range.assign_usize(iter.deref());
                continue;
            }
            let constant_entry_offset = first_entry_of_range.second;
            rt::dcheck!(constant_entry_offset > 0);
            // DCHECK_LT(constant_entry_offset, iter->second);
            let disp32 =
                constant_entry_offset.wrapping_sub(iter.arrow().second.wrapping_add(Self::RIP_RELATIVE_DISP_SIZE));
            let disp_addr = self.assm.addr_at(iter.arrow().second);
            // Check if the instruction is actually a rip-relative move.
            rt::dcheck!(
                self.is_move_rip_relative(disp_addr.wrapping_sub(Self::MOVE_RIP_RELATIVE_DISP_OFFSET as usize))
            );
            // The displacement of the rip-relative move should be 0 before patching.
            // DCHECK(ReadUnalignedValue<uint32_t>(disp_addr) == 0);
            write_unaligned_value(disp_addr, disp32);
        }
        self.clear();
    }
}

impl Assembler {
    /// Patch entries for partial constant pool.
    pub unsafe fn patch_const_pool(&self) {
        // There is nothing to do if there are no pending entries.
        if self.constpool.is_empty() {
            return;
        }
        self.constpool.patch_entries();
    }

    /// Check if use partial constant pool for this rmode.
    pub unsafe fn use_const_pool_for(rmode: RelocInfoMode) -> bool {
        if !V8_FLAGS.partial_constant_pool.to_value() {
            return false;
        }
        matches!(rmode, RelocInfoMode::NO_INFO | RelocInfoMode::EXTERNAL_REFERENCE | RelocInfoMode::OFF_HEAP_TARGET)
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
    pub unsafe fn construct(
        &self,
        options: Ptr<AssemblerOptions>,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(buffer.p());
        AssemblerBase::construct(self, options, unique_ptr::new_move(buffer.p()));
        self.m().vptr = Ptr::new(rt::table!(ASSEMBLER_VTABLE));
        self.m().reloc_info_writer = RelocInfoWriter::new();
        self.m().internal_reference_positions = deque::<i32>::new();
        self.constpool.construct(self.p());
        self.m().builtin_jump_table_info_writer = JumpTableInfoWriter::new();
        self.reloc_info_writer.reposition(self.buffer_start.offset(self.buffer.size() as isize), self.pc);
        if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            self.enable_cpu_feature(CpuFeature::SSE4_1);
        }
        if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            self.enable_cpu_feature(CpuFeature::SSSE3);
        }
        if CpuFeatures::is_supported(CpuFeature::SSSE3) {
            self.enable_cpu_feature(CpuFeature::SSE3);
        }
    }

    /// Convenience wrapper for allocating with an Isolate.
    pub unsafe fn get_code_isolate(&self, isolate: Ptr<Isolate>, desc: Ptr<CodeDesc>) {
        self.get_code(isolate.main_thread_local_isolate(), desc);
    }

    pub unsafe fn get_code_with_safepoint_table_builder(
        &self,
        isolate: Ptr<LocalIsolate>,
        desc: Ptr<CodeDesc>,
        safepoint_table_builder: Ptr<SafepointTableBuilderBase>,
        handler_table_offset: i32,
    ) {
        // As a crutch to avoid having to add manual Align calls wherever we use a
        // raw workflow to create InstructionStream objects (mostly in tests), add
        // another Align call here. It does no harm - the end of the InstructionStream
        // object is aligned to the (larger) CODE_ALIGNMENT anyways.
        // TODO(jgruber): Consider moving responsibility for proper alignment to
        // metadata table builders (safepoint, handler, constant pool, code
        // comments).
        self.data_align(InstructionStream::METADATA_ALIGNMENT);
        self.patch_const_pool();
        rt::dcheck!(self.constpool.is_empty());
        let code_comments_size = self.write_code_comments();
        let builtin_jump_table_info_size = self.write_builtin_jump_table_infos();
        // At this point overflow() may be true, but the gap ensures
        // that we are still not overlapping instructions and relocation info.
        rt::dcheck!(self.pc <= self.reloc_info_writer.pos()); // No overlap.
        self.allocate_and_install_requested_heap_numbers(isolate);
        // Set up code descriptor.
        // TODO(jgruber): Reconsider how these offsets and sizes are maintained up to
        // this point to make CodeDesc initialization less fiddly.

        let instruction_size = self.pc_offset();
        let builtin_jump_table_info_offset = instruction_size.wrapping_sub(builtin_jump_table_info_size);
        let code_comments_offset = builtin_jump_table_info_offset.wrapping_sub(code_comments_size);
        let constant_pool_offset = code_comments_offset - CONSTANT_POOL_SIZE;
        let handler_table_offset2: i32 =
            if handler_table_offset == Self::NO_HANDLER_TABLE { constant_pool_offset } else { handler_table_offset };
        let safepoint_table_offset: i32 = if safepoint_table_builder == *NO_SAFEPOINT_TABLE.p() {
            handler_table_offset2
        } else {
            safepoint_table_builder.safepoint_table_offset()
        };
        let reloc_info_offset = rt::ptr_diff(self.reloc_info_writer.pos(), self.buffer.start()) as i32;
        CodeDesc::initialize(
            desc,
            self.p(),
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

pub const CONSTANT_POOL_SIZE: i32 = 0;

impl Assembler {
    pub unsafe fn finalize_jump_optimization_info(&self) {
        // Collection stage
        let jump_opt = self.jump_optimization_info();
        if !jump_opt.is_null() && jump_opt.is_collecting() {
            let dict = jump_opt.may_optimizable_farjmp.p();
            let num = jump_opt.farjmps.size() as i32;
            if num != 0 && dict.empty() {
                let mut can_opt = false;
                let mut i: i32 = 0;
                while i < num {
                    let mut jmp_info = *jump_opt.farjmps.index_mut(i as usize);
                    let disp = self.long_at(jmp_info.pos.wrapping_add(jmp_info.opcode_size)) as i32;
                    if is_int8(disp as isize) {
                        jmp_info.distance = disp;
                        *dict.index_copy_5(i.p()).m() = jmp_info;
                        can_opt = true;
                    }
                    i = i.wrapping_add(1);
                }
                if can_opt {
                    jump_opt.set_optimizable();
                }
            }
        }
    }

    /// Insert the smallest number of nop instructions
    /// possible to align the pc offset to a multiple
    /// of m, where m must be a power of 2.
    pub unsafe fn align(&self, m: i32) {
        rt::dcheck!(is_power_of_two_i32(m));
        let delta = m.wrapping_sub(self.pc_offset() & m.wrapping_sub(1)) & m.wrapping_sub(1);
        self.nop_with_n(delta);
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
    pub unsafe fn align_for_jcc_erratum(&self, inst_size: i32) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION));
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
        if !self.jump_optimization_info().is_null() {
            return;
        }
        let jcc_erratum_alignment: i32 = 32;
        let delta = jcc_erratum_alignment - (self.pc_offset() & (32 - 1));
        if delta <= inst_size {
            self.nop_with_n(delta);
        }
    }

    /// Aligns code to something that's optimal for a jump target for the platform.
    pub unsafe fn code_target_align(&self) {
        self.align(16); // Preferred alignment of jump targets on x64.
        let jump_opt = self.jump_optimization_info();
        if !jump_opt.is_null() && jump_opt.is_collecting() {
            *jump_opt.align_pos_size.index_4(Ptr::to(&mut self.pc_offset())).m() = 16;
        }
    }

    pub unsafe fn loop_header_align(&self) {
        self.align(64); // Preferred alignment of loop header on x64.
        let jump_opt = self.jump_optimization_info();
        if !jump_opt.is_null() && jump_opt.is_collecting() {
            *jump_opt.align_pos_size.index_4(Ptr::to(&mut self.pc_offset())).m() = 64;
        }
    }

    pub unsafe fn is_nop(addr: usize) -> bool {
        let mut a = Ptr::new(addr as *mut u8);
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

    pub unsafe fn is_jmp_rel(addr: usize) -> bool {
        let a = Ptr::new(addr as *mut u8);
        *a == 0xEB || *a == 0xE9
    }

    /// labels
    /// void print(Label* L);
    pub unsafe fn bind_to(&self, l: Ptr<Label>, pos: i32) {
        rt::dcheck!(!l.is_bound()); // Label may only be bound once.
        rt::dcheck!(0 <= pos && pos <= AssemblerBase::pc_offset(self)); // Position must be valid.
        if l.is_linked() {
            let mut current = l.pos();
            let mut next = self.long_at(current) as i32;
            while next != current {
                if current >= 4 && self.long_at(current - 4) == 0 {
                    // Absolute address.
                    let imm64 = self.buffer_start.offset(pos as isize).raw() as usize as isize;
                    write_unaligned_value(self.addr_at(current - 4), imm64);
                    self.internal_reference_positions.push_back_move::<128>(Ptr::to(&mut (current - 4)));
                } else {
                    // Relative address, relative to point after address.
                    let imm32 = pos.wrapping_sub(current.wrapping_add(size_of::<i32>() as i32));
                    self.long_at_put(current, imm32 as u32);
                }
                current = next;
                next = self.long_at(next) as i32;
            }
            // Fix up last fixup on linked list.
            if current >= 4 && self.long_at(current - 4) == 0 {
                // Absolute address.
                let imm64 = self.buffer_start.offset(pos as isize).raw() as usize as isize;
                write_unaligned_value(self.addr_at(current - 4), imm64);
                self.internal_reference_positions.push_back_move::<128>(Ptr::to(&mut (current - 4)));
            } else {
                // Relative address, relative to point after address.
                let imm32 = pos.wrapping_sub(current.wrapping_add(size_of::<i32>() as i32));
                self.long_at_put(current, imm32 as u32);
            }
        }
        while l.is_near_linked() {
            let fixup_pos = l.near_link_pos();
            let offset_to_next = *Ptr::new(self.addr_at(fixup_pos) as *mut i8) as i32;
            rt::dcheck!(offset_to_next <= 0);
            let disp = pos.wrapping_sub(fixup_pos.wrapping_add(size_of::<i8>() as i32));
            check!(is_int8(disp as isize), c"is_int8(disp)");
            self.set_byte_at(fixup_pos, disp as u8);
            if offset_to_next < 0 {
                l.link_to(fixup_pos.wrapping_add(offset_to_next), LabelDistance::Near);
            } else {
                l.unuse_near();
            }
        }
        // Optimization stage
        let jump_opt = self.jump_optimization_info();
        if !jump_opt.is_null() && jump_opt.is_optimizing() {
            let it = jump_opt.label_farjmp_maps.find_mut(l.p());
            if ne(it, jump_opt.label_farjmp_maps.end_mut()) {
                let pos_vector = it.arrow().second.p();
                for fixup_pos in rt::values(pos_vector.begin_mut().__i, pos_vector.end_mut().__i) {
                    let disp = pos.wrapping_sub(fixup_pos.wrapping_add(size_of::<i8>() as i32));
                    check!(is_int8(disp as isize), c"is_int8(disp)");
                    self.set_byte_at(fixup_pos, disp as u8);
                }
                jump_opt.label_farjmp_maps.erase_tree_iterator(it);
            }
        }
        l.bind_to(pos);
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
    pub unsafe fn bind(&self, l: Ptr<Label>) { self.bind_to(l, self.pc_offset()); }

    /// record the position of jmp/jcc instruction
    pub unsafe fn record_farjmp_position(&self, l: Ptr<Label>, pos: i32) {
        let pos_vector = self.jump_optimization_info().label_farjmp_maps.index_copy(l.p());
        pos_vector.push_back_copy(pos);
    }

    pub unsafe fn is_optimizable_farjmp(&self, idx: i32) -> bool {
        if self.predictable_code_size() {
            return false;
        }
        let jump_opt = self.jump_optimization_info();
        check!(jump_opt.is_optimizing(), c"jump_opt->is_optimizing()");
        let dict = jump_opt.may_optimizable_farjmp.p();
        let it = dict.find_mut_2(idx.p());
        if ne(it, dict.end_mut_4()) {
            let record_jmp_info = it.arrow().second;
            let record_pos = record_jmp_info.pos;
            // 4 bytes for jmp rel32 operand.
            let operand_size: i32 = 4;
            let record_dest = record_jmp_info
                .pos
                .wrapping_add(record_jmp_info.opcode_size)
                .wrapping_add(operand_size)
                .wrapping_add(record_jmp_info.distance);
            let max_align_in_jmp_range = jump_opt.max_align_in_range(record_pos, record_dest);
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
                    .wrapping_sub(self.pc_offset())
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
    pub unsafe fn grow_buffer(&self) {
        rt::dcheck!(self.buffer_overflow());
        // Compute new buffer size.
        // DCHECK_EQ(buffer_start, buffer->start());
        let old_size = self.buffer.size();
        let new_size = self.compute_new_buffer_size(BufferGrowthStrategy::Double);
        // Set up new buffer.
        rt::scoped!(unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>, new_buffer = self.buffer.grow(new_size));
        // DCHECK_EQ(new_size, new_buffer->size());
        let new_start = new_buffer.start();
        // Copy the data.
        let pc_delta: isize = rt::ptr_diff(new_start, self.buffer_start);
        let rc_delta: isize =
            rt::ptr_diff(new_start.offset(new_size as isize), self.buffer_start.offset(old_size as isize));
        let reloc_size =
            rt::ptr_diff(self.buffer_start.offset(old_size as isize), self.reloc_info_writer.pos()) as usize;
        mem_move(new_start.cast(), self.buffer_start.cast(), self.pc_offset() as usize);
        mem_move(self.reloc_info_writer.pos().offset(rc_delta).cast(), self.reloc_info_writer.pos().cast(), reloc_size);
        // Switch buffers.
        self.buffer.assign_move::<(), (), ()>(new_buffer.p());
        self.m().buffer_start = new_start;
        self.m().pc = self.pc.offset(pc_delta);
        self.reloc_info_writer.reposition(
            self.reloc_info_writer.pos().offset(rc_delta),
            self.reloc_info_writer.last_pc().offset(pc_delta),
        );
        // Relocate internal references.
        let begin = self.internal_reference_positions.begin_mut::<128>();
        let end = self.internal_reference_positions.end_mut::<128>();
        while !crate::lib::deque::eq(begin, end) {
            let pos = *begin.deref();
            let p = self.buffer_start.offset(pos as isize).raw() as usize;
            write_unaligned_value(p, read_unaligned_value::<isize>(p).wrapping_add(pc_delta));
            begin.inc::<128>();
        }
        rt::dcheck!(!self.buffer_overflow());
    }

    /// Emit the ModR/M byte, and optionally the SIB byte and
    /// 1- or 4-byte offset for a memory operand.
    /// Also used to encode a three-bit opcode extension into the ModR/M byte.
    pub unsafe fn emit_operand_i32(&self, code: i32, adr: Operand) {
        // Redirect to {emit_label_operand} if {adr} contains a label.
        if adr.is_label_operand() {
            self.emit_label_operand(code, adr.label().label, adr.label().addend as i32);
            return;
        }
        let length = adr.memory().len;
        // Compute the opcode extension to be encoded in the ModR/M byte.
        rt::dcheck!((adr.memory().buf[0] & 0x38) == 0);
        let opcode_extension = (code << 3) as u8;
        // Use an optimized routine for copying the 1-6 bytes into the assembler
        // buffer. We execute up to two read and write instructions, while also
        // minimizing the number of branches.
        let src = adr.memory().buf.p().cast::<u8>().raw() as usize;
        let dst = self.pc.raw() as usize;
        if length > 4 {
            // Length is 5 or 6.
            // Copy range [0, 3] and [len-2, len-1] (might overlap).
            let mut lower_four_bytes = read_unaligned_value::<u32>(src);
            lower_four_bytes |= opcode_extension as u32;
            let upper_two_bytes = read_unaligned_value::<u16>(src.wrapping_add(length).wrapping_sub(2));
            write_unaligned_value(dst.wrapping_add(length).wrapping_sub(2), upper_two_bytes);
            write_unaligned_value(dst, lower_four_bytes);
        } else {
            // Length is in [1, 3].
            let mut first_byte = read_unaligned_value::<u8>(src);
            first_byte |= opcode_extension;
            if length != 1 {
                // Copy bytes [len-2, len-1].
                let upper_two_bytes = read_unaligned_value::<u16>(src.wrapping_add(length).wrapping_sub(2));
                write_unaligned_value(dst.wrapping_add(length).wrapping_sub(2), upper_two_bytes);
            }
            write_unaligned_value(dst, first_byte);
        }
        self.m().pc = self.pc.add(length);
    }

    /// Emit a RIP-relative operand.
    /// Also used to encode a three-bit opcode extension into the ModR/M byte.
    #[inline(never)]
    pub unsafe fn emit_label_operand(&self, code: i32, label: Ptr<Label>, addend: i32) {
        rt::dcheck!(addend == 0 || (is_int8(addend as isize) && label.is_bound()));
        let v = self.pc;
        self.m().pc = v.add(1);
        *v.m() = (5 | (code << 3)) as u8;
        if label.is_bound() {
            let offset =
                label.pos().wrapping_sub(self.pc_offset()).wrapping_sub(size_of::<i32>() as i32).wrapping_add(addend);
            rt::dcheck!(0 >= offset);
            self.emitl(offset as u32);
        } else if label.is_linked() {
            self.emitl(label.pos() as u32);
            label.link_to(self.pc_offset().wrapping_sub(size_of::<i32>() as i32), LabelDistance::Far);
        } else {
            rt::dcheck!(label.is_unused());
            let current = self.pc_offset();
            self.emitl(current as u32);
            label.link_to(current, LabelDistance::Far);
        }
    }

    // Assembler Instruction implementations.

    pub unsafe fn arithmetic_op(&self, opcode: u8, reg: Register, op: Operand, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(reg, op, size, Rex2MapID::Rex2Map0);
        self.emit(opcode);
        self.emit_operand(reg, op);
    }

    /// Operate on operands/registers with pointer size, 32-bit or 64-bit size.
    pub unsafe fn arithmetic_op_register(&self, opcode: u8, reg: Register, rm_reg: Register, size: i32) {
        EnsureSpace::new(self.p());
        rt::dcheck!((opcode & 0xC6) == 2);
        self.emit_rex2_or_rex_register(reg, rm_reg, size, Rex2MapID::Rex2Map0);
        self.emit(opcode);
        self.emit_modrm(reg, rm_reg);
    }

    pub unsafe fn arithmetic_op_16(&self, opcode: u8, reg: Register, rm_reg: Register) {
        EnsureSpace::new(self.p());
        rt::dcheck!((opcode & 0xC6) == 2);
        self.emit(0x66);
        self.emit_optional_rex2_or_rex_32_register(reg, rm_reg, Rex2MapID::Rex2Map0);
        self.emit(opcode);
        self.emit_modrm(reg, rm_reg);
    }

    pub unsafe fn arithmetic_op_16_operand(&self, opcode: u8, reg: Register, rm_reg: Operand) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex2_or_rex_32_register(reg, rm_reg, Rex2MapID::Rex2Map0);
        self.emit(opcode);
        self.emit_operand(reg, rm_reg);
    }

    pub unsafe fn arithmetic_op_8(&self, opcode: u8, reg: Register, op: Operand) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_optional_rex_8_operand(reg, op, Rex2MapID::Rex2Map0);
        self.emit(opcode);
        self.emit_operand(reg, op);
    }

    /// Emit machine code for one of the operations ADD, ADC, SUB, SBC,
    /// AND, OR, XOR, or CMP.  The encodings of these operations are all
    /// similar, differing just in the opcode or in the reg field of the
    /// ModR/M byte.
    pub unsafe fn arithmetic_op_8_register(&self, opcode: u8, reg: Register, rm_reg: Register) {
        EnsureSpace::new(self.p());
        rt::dcheck!((opcode & 0xC6) == 2);
        self.emit_rex2_or_optional_rex_8_register(reg, rm_reg, Rex2MapID::Rex2Map0);
        self.emit(opcode);
        self.emit_modrm(reg, rm_reg);
    }

    /// Operate on operands/registers with pointer size, 32-bit or 64-bit size.
    pub unsafe fn immediate_arithmetic_op(&self, subcode: u8, dst: Register, src: Immediate, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        if is_int8(src.value as isize) && RelocInfo::is_no_info(src.rmode) {
            self.emit(0x83);
            self.emit_modrm_i32(subcode as i32, dst);
            self.emit(src.value as u8);
        } else if dst.eq(RAX.base) {
            self.emit(5 | (subcode << 3));
            self.emit_immediate(src);
        } else {
            self.emit(0x81);
            self.emit_modrm_i32(subcode as i32, dst);
            self.emit_immediate(src);
        }
    }

    pub unsafe fn immediate_arithmetic_op_operand(&self, subcode: u8, dst: Operand, src: Immediate, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        if is_int8(src.value as isize) && RelocInfo::is_no_info(src.rmode) {
            self.emit(0x83);
            self.emit_operand_i32(subcode as i32, dst);
            self.emit(src.value as u8);
        } else {
            self.emit(0x81);
            self.emit_operand_i32(subcode as i32, dst);
            self.emit_immediate(src);
        }
    }

    /// Operate on a word in memory or register.
    pub unsafe fn immediate_arithmetic_op_16(&self, subcode: u8, dst: Register, src: Immediate) {
        EnsureSpace::new(self.p());
        self.emit(0x66); // Operand size override prefix.
        self.emit_optional_rex2_or_rex_32(dst, Rex2MapID::Rex2Map0);
        if is_int8(src.value as isize) {
            self.emit(0x83);
            self.emit_modrm_i32(subcode as i32, dst);
            self.emit(src.value as u8);
        } else if dst.eq(RAX.base) {
            self.emit(5 | (subcode << 3));
            self.emitw(src.value as u16);
        } else {
            self.emit(0x81);
            self.emit_modrm_i32(subcode as i32, dst);
            self.emitw(src.value as u16);
        }
    }

    pub unsafe fn immediate_arithmetic_op_16_operand(&self, subcode: u8, dst: Operand, src: Immediate) {
        EnsureSpace::new(self.p());
        self.emit(0x66); // Operand size override prefix.
        self.emit_optional_rex2_or_rex_32(dst, Rex2MapID::Rex2Map0);
        if is_int8(src.value as isize) {
            self.emit(0x83);
            self.emit_operand_i32(subcode as i32, dst);
            self.emit(src.value as u8);
        } else {
            self.emit(0x81);
            self.emit_operand_i32(subcode as i32, dst);
            self.emitw(src.value as u16);
        }
    }

    pub unsafe fn immediate_arithmetic_op_8(&self, subcode: u8, dst: Operand, src: Immediate) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(dst, Rex2MapID::Rex2Map0);
        rt::dcheck!(is_int8(src.value as isize) || is_uint8(src.value));
        self.emit(0x80);
        self.emit_operand_i32(subcode as i32, dst);
        self.emit(src.value as u8);
    }

    /// Operate on a byte in memory or register.
    pub unsafe fn immediate_arithmetic_op_8_register(&self, subcode: u8, dst: Register, src: Immediate) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_optional_rex_8(dst, Rex2MapID::Rex2Map0);
        rt::dcheck!(is_int8(src.value as isize) || is_uint8(src.value));
        if dst.eq(RAX.base) {
            self.emit(4 | (subcode << 3));
            self.emit(src.value as u8);
        } else {
            self.emit(0x80);
            self.emit_modrm_i32(subcode as i32, dst);
            self.emit(src.value as u8);
        }
    }

    pub unsafe fn shift_immediate(&self, dst: Register, shift_amount: Immediate, subcode: i32, size: i32) {
        EnsureSpace::new(self.p());
        // DCHECK(size == kInt64Size ? is_uint6(shift_amount.value_) : is_uint5(shift_amount.value_));
        if shift_amount.value == 1 {
            self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
            self.emit(0xD1);
            self.emit_modrm_i32(subcode, dst);
        } else {
            self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
            self.emit(0xC1);
            self.emit_modrm_i32(subcode, dst);
            self.emit(shift_amount.value as u8);
        }
    }

    /// Emit machine code for a shift operation.
    pub unsafe fn shift_operand_immediate(&self, dst: Operand, shift_amount: Immediate, subcode: i32, size: i32) {
        EnsureSpace::new(self.p());
        // DCHECK(size == kInt64Size ? is_uint6(shift_amount.value_) : is_uint5(shift_amount.value_));
        if shift_amount.value == 1 {
            self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
            self.emit(0xD1);
            self.emit_operand_i32(subcode, dst);
        } else {
            self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
            self.emit(0xC1);
            self.emit_operand_i32(subcode, dst);
            self.emit(shift_amount.value as u8);
        }
    }

    /// Shift dst by cl % 64 bits.
    pub unsafe fn shift(&self, dst: Register, subcode: i32, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        self.emit(0xD3);
        self.emit_modrm_i32(subcode, dst);
    }

    pub unsafe fn shift_operand(&self, dst: Operand, subcode: i32, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        self.emit(0xD3);
        self.emit_operand_i32(subcode, dst);
    }

    /// Bit operations.
    pub unsafe fn bswapl(&self, dst: Register) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(dst, Rex2MapID::Rex2Map1);
        self.emit(0xC8i32.wrapping_add(dst.low_bits()) as u8);
    }

    pub unsafe fn bswapq(&self, dst: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_p1(dst, Rex2MapID::Rex2Map1);
        self.emit(0xC8i32.wrapping_add(dst.low_bits()) as u8);
    }

    /// Uses the low 6 bits in src to select a bit in dst, setting the carry flag
    /// according to its value.  Does not write to dst.
    pub unsafe fn btq(&self, dst: Operand, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xA3);
        self.emit_operand(src, dst);
    }

    /// Uses the low 6 bits in src to select a bit in dst, setting the carry flag
    /// according to its value.  Does not write to dst.
    pub unsafe fn btq_register(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xA3);
        self.emit_modrm(src, dst);
    }

    /// Uses the low 5 bits in src to select a bit in dst, setting the carry flag
    /// according to its value.  Does not write to dst.
    pub unsafe fn btl(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32_register(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xA3);
        self.emit_modrm(src, dst);
    }

    pub unsafe fn btsq(&self, dst: Operand, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xAB);
        self.emit_operand(src, dst);
    }

    pub unsafe fn btsl(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32_register(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xAB);
        self.emit_modrm(src, dst);
    }

    pub unsafe fn btsq_register(&self, dst: Register, imm8: Immediate) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_p1(dst, Rex2MapID::Rex2Map1);
        self.emit(0xBA);
        self.emit_modrm_i32(5, dst);
        self.emit(imm8.value as u8);
    }

    pub unsafe fn btrq(&self, dst: Register, imm8: Immediate) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_p1(dst, Rex2MapID::Rex2Map1);
        self.emit(0xBA);
        self.emit_modrm_i32(6, dst);
        self.emit(imm8.value as u8);
    }

    pub unsafe fn bsrl(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBD);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn bsrl_operand(&self, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBD);
        self.emit_operand(dst, src);
    }

    pub unsafe fn bsrq(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBD);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn bsrq_operand(&self, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBD);
        self.emit_operand(dst, src);
    }

    pub unsafe fn bsfl(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBC);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn bsfl_operand(&self, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBC);
        self.emit_operand(dst, src);
    }

    pub unsafe fn bsfq(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBC);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn bsfq_operand(&self, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBC);
        self.emit_operand(dst, src);
    }

    pub unsafe fn pblendw(&self, dst: XMMRegister, src: Operand, mask: u8) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x3A, 0x0E);
        self.emit(mask);
    }
}

rt::forward!(Assembler as Pblendw<Operand>: pblendw(&self, dst: XMMRegister, src: Operand, mask: u8) = Self::pblendw);

impl Assembler {
    pub unsafe fn pblendw_xmm_register(&self, dst: XMMRegister, src: XMMRegister, mask: u8) {
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x3A, 0x0E);
        self.emit(mask);
    }
}

rt::forward!(Assembler as Pblendw<XMMRegister>: pblendw(&self, dst: XMMRegister, src: XMMRegister, mask: u8) = Self::pblendw_xmm_register);

impl Assembler {
    pub unsafe fn palignr(&self, dst: XMMRegister, src: Operand, mask: u8) {
        self.ssse3_instr_operand(dst, src, 0x66, 0x0F, 0x3A, 0x0F);
        self.emit(mask);
    }

    pub unsafe fn palignr_xmm_register(&self, dst: XMMRegister, src: XMMRegister, mask: u8) {
        self.ssse3_instr(dst, src, 0x66, 0x0F, 0x3A, 0x0F);
        self.emit(mask);
    }

    /// Calls
    /// Call near relative 32-bit displacement, relative to next instruction.
    pub unsafe fn call(&self, l: Ptr<Label>) {
        EnsureSpace::new(self.p());
        // 1110 1000 #32-bit disp.
        self.emit(0xE8);
        if l.is_bound() {
            let offset = l.pos().wrapping_sub(self.pc_offset()).wrapping_sub(size_of::<i32>() as i32);
            rt::dcheck!(offset <= 0);
            self.emitl(offset as u32);
        } else if l.is_linked() {
            self.emitl(l.pos() as u32);
            l.link_to(self.pc_offset().wrapping_sub(size_of::<i32>() as i32), LabelDistance::Far);
        } else {
            rt::dcheck!(l.is_unused());
            let current = self.pc_offset();
            self.emitl(current as u32);
            l.link_to(current, LabelDistance::Far);
        }
    }

    pub unsafe fn call_code(&self, target: Handle_2<Code>, rmode: RelocInfoMode) {
        rt::dcheck!(RelocInfo::is_code_target(rmode));
        EnsureSpace::new(self.p());
        // 1110 1000 #32-bit disp.
        self.emit(0xE8);
        self.record_reloc_info(rmode, 0);
        let code_target_index = self.add_code_target(target);
        self.emitl(code_target_index as u32);
    }

    pub unsafe fn near_call(&self, disp: isize, rmode: RelocInfoMode) {
        EnsureSpace::new(self.p());
        // 1110 1000 #32-bit disp.
        self.emit(0xE8);
        rt::dcheck!(is_int32(disp));
        self.record_reloc_info(rmode, 0);
        self.emitl(disp as u32);
    }

    pub unsafe fn near_jmp(&self, disp: isize, rmode: RelocInfoMode) {
        EnsureSpace::new(self.p());
        // 1110 1001 #32-bit disp.
        self.emit(0xE9);
        rt::dcheck!(is_int32(disp));
        if !RelocInfo::is_no_info(rmode) {
            self.record_reloc_info(rmode, 0);
        }
        self.emitl(disp as u32);
    }

    pub unsafe fn near_j(&self, cc: Condition, disp: isize, rmode: RelocInfoMode) {
        EnsureSpace::new(self.p());
        // 0000 1111 1000 tttn #32-bit disp.
        self.emit(0x0F);
        self.emit(0x80 | cc as u8);
        rt::dcheck!(is_int32(disp));
        if !RelocInfo::is_no_info(rmode) {
            self.record_reloc_info(rmode, 0);
        }
        self.emitl(disp as u32);
    }

    /// Call near absolute indirect, address in register
    pub unsafe fn call_register(&self, adr: Register) {
        EnsureSpace::new(self.p());
        // Opcode: FF /2 r64.
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xFF);
        self.emit_modrm_i32(2, adr);
    }

    /// Call near indirect
    pub unsafe fn call_operand(&self, op: Operand) {
        EnsureSpace::new(self.p());
        // Opcode: FF /2 m64.
        self.emit_optional_rex2_or_rex_32(op, Rex2MapID::Rex2Map0);
        self.emit(0xFF);
        self.emit_operand_i32(2, op);
    }

    /// Miscellaneous
    pub unsafe fn clc(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xF8);
    }

    pub unsafe fn cld(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xFC);
    }

    /// Sign-extends eax into edx:eax.
    pub unsafe fn cdq(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x99);
    }

    /// Conditional moves.
    pub unsafe fn cmovq(&self, cc: Condition, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        // Opcode: REX.W 0f 40 + cc /r.
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0x40i32.wrapping_add(cc as i32) as u8);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn cmovq_operand(&self, cc: Condition, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        // Opcode: REX.W 0f 40 + cc /r.
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0x40i32.wrapping_add(cc as i32) as u8);
        self.emit_operand(dst, src);
    }

    pub unsafe fn cmovl(&self, cc: Condition, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        // Opcode: 0f 40 + cc /r.
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0x40i32.wrapping_add(cc as i32) as u8);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn cmovl_operand(&self, cc: Condition, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        // Opcode: 0f 40 + cc /r.
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0x40i32.wrapping_add(cc as i32) as u8);
        self.emit_operand(dst, src);
    }

    pub unsafe fn cmpb_al(&self, imm8: Immediate) {
        rt::dcheck!(is_int8(imm8.value as isize) || is_uint8(imm8.value));
        EnsureSpace::new(self.p());
        self.emit(0x3C);
        self.emit(imm8.value as u8);
    }

    /// Lock prefix.
    pub unsafe fn lock(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xF0);
    }

    pub unsafe fn xaddb(&self, dst: Operand, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_optional_rex_8_operand(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xC0);
        self.emit_operand(src, dst);
    }

    pub unsafe fn xaddw(&self, dst: Operand, src: Register) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex2_or_rex_32_register(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xC1);
        self.emit_operand(src, dst);
    }

    pub unsafe fn xaddl(&self, dst: Operand, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32_register(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xC1);
        self.emit_operand(src, dst);
    }

    pub unsafe fn xaddq(&self, dst: Operand, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(src, dst, INT64_SIZE, Rex2MapID::Rex2Map1);
        self.emit(0xC1);
        self.emit_operand(src, dst);
    }

    pub unsafe fn cmpxchgb(&self, dst: Operand, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_optional_rex_8_operand(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xB0);
        self.emit_operand(src, dst);
    }

    pub unsafe fn cmpxchgw(&self, dst: Operand, src: Register) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex2_or_rex_32_register(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xB1);
        self.emit_operand(src, dst);
    }

    /// Compare {al,ax,eax,rax} with src.  If equal, set ZF and write dst into
    /// src. Otherwise clear ZF and write src into {al,ax,eax,rax}.  This
    /// operation is only atomic if prefixed by the lock instruction.
    pub unsafe fn emit_cmpxchg(&self, dst: Operand, src: Register, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(src, dst, size, Rex2MapID::Rex2Map1);
        self.emit(0xB1);
        self.emit_operand(src, dst);
    }

    pub unsafe fn mfence(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x0F);
        self.emit(0xAE);
        self.emit(0xF0);
    }

    pub unsafe fn lfence(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x0F);
        self.emit(0xAE);
        self.emit(0xE8);
    }

    pub unsafe fn stmxcsr(&self, dst: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_operand(dst);
        self.emit(0x0F);
        self.emit(0xAE);
        self.emit_operand_i32(3, dst);
    }

    /// Pkey support.
    /// Registers rcx and rdx must be zero, rax is the input/output value.
    pub unsafe fn rdpkru(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x0F);
        self.emit(1);
        self.emit(0xEE);
    }

    pub unsafe fn wrpkru(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x0F);
        self.emit(1);
        self.emit(0xEF);
    }

    pub unsafe fn cpuid(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x0F);
        self.emit(0xA2);
    }

    /// Sign-extends rax into rdx:rax.
    pub unsafe fn cqo(&self) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64(Rex2MapID::Rex2Map0);
        self.emit(0x99);
    }

    pub unsafe fn emit_dec(&self, dst: Register, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        self.emit(0xFF);
        self.emit_modrm_i32(1, dst);
    }
}

rt::forward!(Assembler as EmitDec<Register>: emit_dec(&self, dst: Register, size: i32) = Self::emit_dec);

impl Assembler {
    pub unsafe fn emit_dec_operand(&self, dst: Operand, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        self.emit(0xFF);
        self.emit_operand_i32(1, dst);
    }
}

rt::forward!(Assembler as EmitDec<Operand>: emit_dec(&self, dst: Operand, size: i32) = Self::emit_dec_operand);

impl Assembler {
    pub unsafe fn decb(&self, dst: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_optional_rex_8(dst, Rex2MapID::Rex2Map0);
        self.emit(0xFE);
        self.emit_modrm_i32(1, dst);
    }

    pub unsafe fn decb_operand(&self, dst: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(dst, Rex2MapID::Rex2Map0);
        self.emit(0xFE);
        self.emit_operand_i32(1, dst);
    }

    pub unsafe fn hlt(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xF4);
    }

    pub unsafe fn endbr64(&self) {}

    /// Divide rdx:rax by src.  Quotient in rax, remainder in rdx when size is 64.
    /// Divide edx:eax by lower 32 bits of src.  Quotient in eax, remainder in edx
    /// when size is 32.
    pub unsafe fn emit_idiv(&self, src: Register, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(src, size, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_modrm_i32(7, src);
    }

    pub unsafe fn emit_div(&self, src: Register, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(src, size, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_modrm_i32(6, src);
    }

    /// Signed multiply instructions.
    /// rdx:rax = rax * src when size is 64 or edx:eax = eax * src when size is 32.
    pub unsafe fn emit_imul(&self, src: Register, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(src, size, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_modrm_i32(5, src);
    }

    pub unsafe fn emit_imul_operand(&self, src: Operand, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(src, size, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_operand_i32(5, src);
    }

    pub unsafe fn emit_imul_register(&self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(dst, src, size, Rex2MapID::Rex2Map1);
        self.emit(0xAF);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn emit_imul_operand_register(&self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(dst, src, size, Rex2MapID::Rex2Map1);
        self.emit(0xAF);
        self.emit_operand(dst, src);
    }

    pub unsafe fn emit_imul_register_immediate(&self, dst: Register, src: Register, imm: Immediate, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(dst, src, size, Rex2MapID::Rex2Map0);
        if is_int8(imm.value as isize) {
            self.emit(0x6B);
            self.emit_modrm(dst, src);
            self.emit(imm.value as u8);
        } else {
            self.emit(0x69);
            self.emit_modrm(dst, src);
            self.emitl(imm.value as u32);
        }
    }

    pub unsafe fn emit_imul_operand_register_immediate(&self, dst: Register, src: Operand, imm: Immediate, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(dst, src, size, Rex2MapID::Rex2Map0);
        if is_int8(imm.value as isize) {
            self.emit(0x6B);
            self.emit_operand(dst, src);
            self.emit(imm.value as u8);
        } else {
            self.emit(0x69);
            self.emit_operand(dst, src);
            self.emitl(imm.value as u32);
        }
    }

    pub unsafe fn emit_inc(&self, dst: Register, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        self.emit(0xFF);
        self.emit_modrm_i32(0, dst);
    }
}

rt::forward!(Assembler as EmitInc<Register>: emit_inc(&self, dst: Register, size: i32) = Self::emit_inc);

impl Assembler {
    pub unsafe fn emit_inc_operand(&self, dst: Operand, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        self.emit(0xFF);
        self.emit_operand_i32(0, dst);
    }
}

rt::forward!(Assembler as EmitInc<Operand>: emit_inc(&self, dst: Operand, size: i32) = Self::emit_inc_operand);

impl Assembler {
    pub unsafe fn int3(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xCC);
    }

    /// Conditional jumps
    pub unsafe fn j(&self, cc: Condition, l: Ptr<Label>, distance: LabelDistance) {
        EnsureSpace::new(self.p());
        // DCHECK(is_uint4(cc));
        if l.is_bound() {
            let short_size: i32 = 2;
            let long_size: i32 = 6;
            let offs = l.pos().wrapping_sub(self.pc_offset());
            rt::dcheck!(offs <= 0);
            // Determine whether we can use 1-byte offsets for backwards branches,
            // which have a max range of 128 bytes.

            // We also need to check predictable_code_size() flag here, because on x64,
            // when the full code generator recompiles code for debugging, some places
            // need to be padded out to a certain size. The debugger is keeping track of
            // how often it did this so that it can adjust return addresses on the
            // stack, but if the size of jump instructions can also change, that's not
            // enough and the calculated offsets would be incorrect.
            if is_int8(offs.wrapping_sub(short_size) as isize) && !self.predictable_code_size() {
                // 0111 tttn #8-bit disp.
                self.emit(0x70 | cc as u8);
                self.emit((offs.wrapping_sub(short_size) & 0xFF) as u8);
            } else {
                // 0000 1111 1000 tttn #32-bit disp.
                self.emit(0x0F);
                self.emit(0x80 | cc as u8);
                self.emitl(offs.wrapping_sub(long_size) as u32);
            }
        } else if matches!(distance, LabelDistance::Near) {
            // 0111 tttn #8-bit disp
            self.emit(0x70 | cc as u8);
            let mut disp: u8 = 0;
            if l.is_near_linked() {
                let offset = l.near_link_pos().wrapping_sub(self.pc_offset());
                rt::dcheck!(is_int8(offset as isize));
                disp = (offset & 0xFF) as u8;
            }
            l.link_to(self.pc_offset(), LabelDistance::Near);
            self.emit(disp);
        } else {
            let jump_opt = self.jump_optimization_info();
            if !jump_opt.is_null() {
                if jump_opt.is_optimizing()
                    && self.is_optimizable_farjmp({
                        let v = jump_opt.farjmp_num;
                        jump_opt.m().farjmp_num = v.wrapping_add(1);
                        v
                    })
                {
                    // 0111 tttn #8-bit disp
                    self.emit(0x70 | cc as u8);
                    self.record_farjmp_position(l, self.pc_offset());
                    self.emit(0);
                    return;
                }
                if jump_opt.is_collecting() {
                    jump_opt.farjmps.push_back_move(JumpInfo { pos: self.pc_offset(), opcode_size: 2, distance: 0 });
                }
            }
            if l.is_linked() {
                // 0000 1111 1000 tttn #32-bit disp.
                self.emit(0x0F);
                self.emit(0x80 | cc as u8);
                self.emitl(l.pos() as u32);
                l.link_to(self.pc_offset().wrapping_sub(size_of::<i32>() as i32), LabelDistance::Far);
            } else {
                // If this fires a near label is reused for a far jump, missing an
                // optimization opportunity.
                rt::dcheck!(!l.is_near_linked());
                rt::dcheck!(l.is_unused());
                self.emit(0x0F);
                self.emit(0x80 | cc as u8);
                let current = self.pc_offset();
                self.emitl(current as u32);
                l.link_to(current, LabelDistance::Far);
            }
        }
    }

    pub unsafe fn j_usize(&self, cc: Condition, entry: usize, rmode: RelocInfoMode) {
        rt::dcheck!(RelocInfo::is_wasm_stub_call(rmode));
        EnsureSpace::new(self.p());
        // DCHECK(is_uint4(cc));
        self.emit(0x0F);
        self.emit(0x80 | cc as u8);
        self.record_reloc_info(rmode, 0);
        self.emitl(entry as u32);
    }

    pub unsafe fn j_code(&self, cc: Condition, target: Handle_2<Code>, rmode: RelocInfoMode) {
        EnsureSpace::new(self.p());
        // DCHECK(is_uint4(cc));
        // 0000 1111 1000 tttn #32-bit disp.
        self.emit(0x0F);
        self.emit(0x80 | cc as u8);
        rt::dcheck!(RelocInfo::is_code_target(rmode));
        self.record_reloc_info(rmode, 0);
        let code_target_index = self.add_code_target(target);
        self.emitl(code_target_index as u32);
    }

    /// Unconditional jump relative to the current address. Low-level routine,
    /// use with caution!
    pub unsafe fn jmp_rel(&self, offset: i32) {
        EnsureSpace::new(self.p());
        // The offset is encoded relative to the next instruction.
        let short_jmp_displacement = (1 + size_of::<i8>()) as i32;
        let near_jmp_displacement = (1 + size_of::<i32>()) as i32;
        rt::dcheck!(i32::MIN + (1 + size_of::<i32>()) as i32 <= offset);
        if is_int8(offset.wrapping_sub(short_jmp_displacement) as isize) && !self.predictable_code_size() {
            // 0xEB #8-bit disp.
            self.emit(0xEB);
            self.emit(offset.wrapping_sub(short_jmp_displacement) as u8);
        } else {
            // 0xE9 #32-bit disp.
            self.emit(0xE9);
            self.emitl(offset.wrapping_sub(near_jmp_displacement) as u32);
        }
    }

    /// Jumps
    /// Jump short or near relative.
    /// Use a 32-bit signed displacement.
    /// Unconditional jump to L
    pub unsafe fn jmp(&self, l: Ptr<Label>, distance: LabelDistance) {
        let long_size = size_of::<i32>() as i32;
        if l.is_bound() {
            let offset = l.pos().wrapping_sub(self.pc_offset());
            rt::dcheck!(offset <= 0); // backward jump.
            self.jmp_rel(offset);
            return;
        }
        EnsureSpace::new(self.p());
        if matches!(distance, LabelDistance::Near) {
            self.emit(0xEB);
            let mut disp: u8 = 0;
            if l.is_near_linked() {
                let offset = l.near_link_pos().wrapping_sub(self.pc_offset());
                rt::dcheck!(is_int8(offset as isize));
                disp = (offset & 0xFF) as u8;
            }
            l.link_to(self.pc_offset(), LabelDistance::Near);
            self.emit(disp);
        } else {
            let jump_opt = self.jump_optimization_info();
            if !jump_opt.is_null() {
                if jump_opt.is_optimizing()
                    && self.is_optimizable_farjmp({
                        let v = jump_opt.farjmp_num;
                        jump_opt.m().farjmp_num = v.wrapping_add(1);
                        v
                    })
                {
                    self.emit(0xEB);
                    self.record_farjmp_position(l, self.pc_offset());
                    self.emit(0);
                    return;
                }
                if jump_opt.is_collecting() {
                    jump_opt.farjmps.push_back_move(JumpInfo { pos: self.pc_offset(), opcode_size: 1, distance: 0 });
                }
            }
            if l.is_linked() {
                // 1110 1001 #32-bit disp.
                self.emit(0xE9);
                self.emitl(l.pos() as u32);
                l.link_to(self.pc_offset().wrapping_sub(long_size), LabelDistance::Far);
            } else {
                // 1110 1001 #32-bit disp.
                // If this fires a near label is reused for a far jump, missing an
                // optimization opportunity.
                rt::dcheck!(!l.is_near_linked());
                rt::dcheck!(l.is_unused());
                self.emit(0xE9);
                let current = self.pc_offset();
                self.emitl(current as u32);
                l.link_to(current, LabelDistance::Far);
            }
        }
    }

    pub unsafe fn jmp_code(&self, target: Handle_2<Code>, rmode: RelocInfoMode) {
        rt::dcheck!(RelocInfo::is_code_target(rmode));
        EnsureSpace::new(self.p());
        // 1110 1001 #32-bit disp.
        self.emit(0xE9);
        self.record_reloc_info(rmode, 0);
        let code_target_index = self.add_code_target(target);
        self.emitl(code_target_index as u32);
    }

    /// Jump near absolute indirect (r64)
    /// With notrack, add an optional prefix to disable CET IBT enforcement for
    /// this jump.
    pub unsafe fn jmp_register(&self, target: Register, notrack: bool) {
        EnsureSpace::new(self.p());
        // Opcode FF/4 r64.
        self.emit_optional_rex2_or_rex_32(target, Rex2MapID::Rex2Map0);
        self.emit(0xFF);
        self.emit_modrm_i32(4, target);
    }

    pub unsafe fn jmp_operand(&self, src: Operand, notrack: bool) {
        EnsureSpace::new(self.p());
        // Opcode FF/4 m64.
        self.emit_optional_rex2_or_rex_32(src, Rex2MapID::Rex2Map0);
        self.emit(0xFF);
        self.emit_operand_i32(4, src);
    }

    pub unsafe fn emit_lea(&self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(dst, src, size, Rex2MapID::Rex2Map0);
        self.emit(0x8D);
        self.emit_operand(dst, src);
    }

    /// Instruction to load from an immediate 64-bit pointer into RAX.
    pub unsafe fn load_rax_usize(&self, value: usize, mode: RelocInfoMode) {
        EnsureSpace::new(self.p());
        self.emit(0x48); // REX.W
        self.emit(0xA1);
        self.emit_immediate64(Immediate64::new_usize(value, mode));
    }

    pub unsafe fn load_rax(&self, ref_: ExternalReference) {
        self.load_rax_usize(ref_.address(), RelocInfoMode::EXTERNAL_REFERENCE);
    }

    pub unsafe fn leave(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xC9);
    }

    /// Moves
    pub unsafe fn movb(&self, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_optional_rex_8_operand(dst, src, Rex2MapID::Rex2Map0);
        self.emit(0x8A);
        self.emit_operand(dst, src);
    }

    pub unsafe fn movb_immediate(&self, dst: Register, imm: Immediate) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_optional_rex_8(dst, Rex2MapID::Rex2Map0);
        self.emit(0xB0i32.wrapping_add(dst.low_bits()) as u8);
        self.emit(imm.value as u8);
    }

    pub unsafe fn movb_operand(&self, dst: Operand, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_optional_rex_8_operand(src, dst, Rex2MapID::Rex2Map0);
        self.emit(0x88);
        self.emit_operand(src, dst);
    }

    pub unsafe fn movb_operand_immediate(&self, dst: Operand, imm: Immediate) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(dst, Rex2MapID::Rex2Map0);
        self.emit(0xC6);
        self.emit_operand_i32(0, dst);
        self.emit(imm.value as u8);
    }

    /// Move the low 16 bits of a 64-bit register value to a 16-bit
    /// memory location.
    pub unsafe fn movw(&self, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map0);
        self.emit(0x8B);
        self.emit_operand(dst, src);
    }

    pub unsafe fn movw_operand(&self, dst: Operand, src: Register) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex2_or_rex_32_register(src, dst, Rex2MapID::Rex2Map0);
        self.emit(0x89);
        self.emit_operand(src, dst);
    }

    pub unsafe fn movw_operand_immediate(&self, dst: Operand, imm: Immediate) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex2_or_rex_32(dst, Rex2MapID::Rex2Map0);
        self.emit(0xC7);
        self.emit_operand_i32(0, dst);
        self.emit((imm.value & 0xFF) as u8);
        self.emit((imm.value >> 8) as u8);
    }

    pub unsafe fn emit_mov(&self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(dst, src, size, Rex2MapID::Rex2Map0);
        self.emit(0x8B);
        self.emit_operand(dst, src);
    }
}

rt::forward!(Assembler as EmitMov<Register, Operand>: emit_mov(&self, dst: Register, src: Operand, size: i32) = Self::emit_mov);

impl Assembler {
    pub unsafe fn emit_mov_register(&self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(dst, src, size, Rex2MapID::Rex2Map0);
        self.emit(0x8B);
        self.emit_modrm(dst, src);
    }
}

rt::forward!(Assembler as EmitMov<Register, Register>: emit_mov(&self, dst: Register, src: Register, size: i32) = Self::emit_mov_register);

impl Assembler {
    pub unsafe fn emit_mov_operand(&self, dst: Operand, src: Register, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(src, dst, size, Rex2MapID::Rex2Map0);
        self.emit(0x89);
        self.emit_operand(src, dst);
    }
}

rt::forward!(Assembler as EmitMov<Operand, Register>: emit_mov(&self, dst: Operand, src: Register, size: i32) = Self::emit_mov_operand);

impl Assembler {
    pub unsafe fn emit_mov_immediate(&self, dst: Register, value: Immediate, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        if size == INT64_SIZE {
            self.emit(0xC7);
            self.emit_modrm_i32(0, dst);
        } else {
            rt::dcheck!(size == INT32_SIZE);
            self.emit(0xB8i32.wrapping_add(dst.low_bits()) as u8);
        }
        self.emit_immediate(value);
    }
}

rt::forward!(Assembler as EmitMov<Register, Immediate>: emit_mov(&self, dst: Register, value: Immediate, size: i32) = Self::emit_mov_immediate);

impl Assembler {
    pub unsafe fn emit_mov_operand_immediate(&self, dst: Operand, value: Immediate, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        self.emit(0xC7);
        self.emit_operand_i32(0, dst);
        self.emit_immediate(value);
    }
}

rt::forward!(Assembler as EmitMov<Operand, Immediate>: emit_mov(&self, dst: Operand, value: Immediate, size: i32) = Self::emit_mov_operand_immediate);

impl Assembler {
    pub unsafe fn emit_mov_immediate64(&self, dst: Register, value: Immediate64, size: i32) {
        rt::dcheck!(size == INT64_SIZE);
        if self.constpool.try_record_entry(value.value, value.rmode) {
            // Emit rip-relative move with offset = 0
            let mut label = Label::new();
            self.emit_mov(dst, Operand::new(label.p(), 0), size);
            self.bind(label.p());
        } else {
            EnsureSpace::new(self.p());
            self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
            self.emit((0xB8 | dst.low_bits()) as u8);
            self.emit_immediate64(value);
        }
    }
}

rt::forward!(Assembler as EmitMov<Register, Immediate64>: emit_mov(&self, dst: Register, value: Immediate64, size: i32) = Self::emit_mov_immediate64);

impl Assembler {
    /// Loads a 64-bit immediate into a register without using the constant pool.
    pub unsafe fn movq_imm64(&self, dst: Register, value: isize) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, INT64_SIZE, Rex2MapID::Rex2Map0);
        self.emit((0xB8 | dst.low_bits()) as u8);
        self.emitq(value as usize);
    }

    /// Load a heap number into a register.
    /// The heap number will not be allocated and embedded into the code right
    /// away. Instead, we emit the load of a dummy object. Later, when calling
    /// Assembler::get_code, the heap number will be allocated and the code will be
    /// patched by replacing the dummy with the actual object. The RelocInfo for
    /// the embedded object gets already recorded correctly when emitting the dummy
    /// move.
    pub unsafe fn movq_heap_number(&self, dst: Register, value: f64) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, INT64_SIZE, Rex2MapID::Rex2Map0);
        self.emit((0xB8 | dst.low_bits()) as u8);
        self.request_heap_number({
            rt::local!(v = HeapNumberRequest::construct(value, -1));
            *v
        });
        self.emit_immediate64(Immediate64::new_usize(NULL_ADDRESS, RelocInfoMode::FULL_EMBEDDED_OBJECT));
    }

    /// Move the offset of the label location relative to the current
    /// position (after the move) to the destination.
    /// Loads the ip-relative location of the src label into the target location
    /// (as a 32-bit offset sign extended to 64-bit).
    pub unsafe fn movl_operand(&self, dst: Operand, src: Ptr<Label>) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(dst, Rex2MapID::Rex2Map0);
        self.emit(0xC7);
        self.emit_operand_i32(0, dst);
        if src.is_bound() {
            let offset = src.pos().wrapping_sub(self.pc_offset()).wrapping_sub(size_of::<i32>() as i32);
            rt::dcheck!(offset <= 0);
            self.emitl(offset as u32);
        } else if src.is_linked() {
            self.emitl(src.pos() as u32);
            src.link_to(self.pc_offset().wrapping_sub(size_of::<i32>() as i32), LabelDistance::Far);
        } else {
            rt::dcheck!(src.is_unused());
            let current = self.pc_offset();
            self.emitl(current as u32);
            src.link_to(current, LabelDistance::Far);
        }
    }

    pub unsafe fn movsxbl(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_optional_rex_8_rm(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBE);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn movsxbl_operand(&self, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBE);
        self.emit_operand(dst, src);
    }

    pub unsafe fn movsxbq(&self, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBE);
        self.emit_operand(dst, src);
    }

    pub unsafe fn movsxbq_register(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBE);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn movsxwl(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBF);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn movsxwl_operand(&self, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBF);
        self.emit_operand(dst, src);
    }

    pub unsafe fn movsxwq(&self, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBF);
        self.emit_operand(dst, src);
    }

    pub unsafe fn movsxwq_register(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBF);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn movsxlq(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map0);
        self.emit(0x63);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn movsxlq_operand(&self, dst: Register, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map0);
        self.emit(0x63);
        self.emit_operand(dst, src);
    }

    pub unsafe fn emit_movzxb(&self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(self.p());
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xB6);
        self.emit_operand(dst, src);
    }
}

rt::forward!(Assembler as EmitMovzxb<Operand>: emit_movzxb(&self, dst: Register, src: Operand, size: i32) = Self::emit_movzxb);

impl Assembler {
    pub unsafe fn emit_movzxb_register(&self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(self.p());
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        self.emit_rex2_or_optional_rex_8_rm(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xB6);
        self.emit_modrm(dst, src);
    }
}

rt::forward!(Assembler as EmitMovzxb<Register>: emit_movzxb(&self, dst: Register, src: Register, size: i32) = Self::emit_movzxb_register);

impl Assembler {
    pub unsafe fn emit_movzxw(&self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(self.p());
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xB7);
        self.emit_operand(dst, src);
    }
}

rt::forward!(Assembler as EmitMovzxw<Operand>: emit_movzxw(&self, dst: Register, src: Operand, size: i32) = Self::emit_movzxw);

impl Assembler {
    pub unsafe fn emit_movzxw_register(&self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(self.p());
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xB7);
        self.emit_modrm(dst, src);
    }
}

rt::forward!(Assembler as EmitMovzxw<Register>: emit_movzxw(&self, dst: Register, src: Register, size: i32) = Self::emit_movzxw_register);

impl Assembler {
    /// Repeated moves.
    pub unsafe fn repmovsb(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit(0xA4);
    }

    pub unsafe fn repmovsw(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x66); // Operand size override.
        self.emit(0xF3);
        self.emit(0xA4);
    }

    pub unsafe fn emit_repmovs(&self, size: i32) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex2_or_rex(size, Rex2MapID::Rex2Map0);
        self.emit(0xA5);
    }

    /// Repeated store of doublewords (fill (E)CX bytes at ES:[(E)DI] with EAX).
    pub unsafe fn repstosl(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit(0xAB);
    }

    /// Repeated store of quadwords (fill RCX quadwords at [RDI] with RAX).
    pub unsafe fn repstosq(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex2_or_rex_64(Rex2MapID::Rex2Map0);
        self.emit(0xAB);
    }

    /// Multiply eax by src, put the result in edx:eax.
    pub unsafe fn mull(&self, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(src, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_modrm_i32(4, src);
    }

    pub unsafe fn mull_operand(&self, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(src, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_operand_i32(4, src);
    }

    /// Multiply rax by src, put the result in rdx:rax.
    pub unsafe fn mulq(&self, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_p1(src, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_modrm_i32(4, src);
    }

    pub unsafe fn mulq_operand(&self, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_p1(src, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_operand_i32(4, src);
    }

    pub unsafe fn negb(&self, reg: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_optional_rex_8(reg, Rex2MapID::Rex2Map0);
        self.emit(0xF6);
        self.emit_modrm_i32(3, reg);
    }

    pub unsafe fn negw(&self, reg: Register) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex2_or_rex_32(reg, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_modrm_i32(3, reg);
    }

    pub unsafe fn negl(&self, reg: Register) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(reg, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_modrm_i32(3, reg);
    }

    pub unsafe fn negq(&self, reg: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_p1(reg, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_modrm_i32(3, reg);
    }

    pub unsafe fn negb_operand(&self, op: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(op, Rex2MapID::Rex2Map0);
        self.emit(0xF6);
        self.emit_operand_i32(3, op);
    }

    pub unsafe fn negw_operand(&self, op: Operand) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex2_or_rex_32(op, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_operand_i32(3, op);
    }

    pub unsafe fn negl_operand(&self, op: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(op, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_operand_i32(3, op);
    }

    pub unsafe fn negq_operand(&self, op: Operand) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_p1(op, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_operand_i32(3, op);
    }

    pub unsafe fn nop(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x90);
    }

    pub unsafe fn emit_not(&self, dst: Register, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_modrm_i32(2, dst);
    }

    pub unsafe fn emit_not_operand(&self, dst: Operand, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_p1(dst, size, Rex2MapID::Rex2Map0);
        self.emit(0xF7);
        self.emit_operand_i32(2, dst);
    }

    pub unsafe fn nop_with_n(&self, mut n: i32) {
        rt::dcheck!(0 <= n);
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
        let nop_sequences =
            Ptr::new(b"f\x90\x0f\x1f\0\x0f\x1f@\0f\x0f\x1fD\0\0\x0f\x1f\x80\0\0\0\0f\x0f\x1f\x84\0\0\0\0\0\0".as_ptr()
                as *mut i8); // length 8 (@23) / 9 (@22)
        loop {
            EnsureSpace::new(self.p());
            let nop_bytes = n.min(9);
            let sequence = nop_sequences.offset(*NOP_OFFSETS.p().cast::<i8>().offset(nop_bytes as isize) as isize);
            rt::memcpy(self.pc.cast::<rt::c_void>(), sequence.cast::<rt::c_void>(), nop_bytes as usize);
            self.m().pc = self.pc.offset(nop_bytes as isize);
            n = n.wrapping_sub(nop_bytes);
            if n == 0 {
                break;
            }
        }
    }
}

pub static NOP_OFFSETS: rt::Const<[i8; 10]> = rt::Const::new([0, 1, 0, 2, 5, 10, 9, 15, 23, 22]);

impl Assembler {
    pub unsafe fn emit_trace_instruction(&self, markid: Immediate) {
        EnsureSpace::new(self.p());
        if !V8_FLAGS.wasm_trace_native.to_value().is_null()
            && strcmp(V8_FLAGS.wasm_trace_native.to_value().raw(), c"cpuid".as_ptr()) == 0
        {
            // This is the optionally selected cpuid sequence which computes a magic
            // number based upon the markid. The low 16 bits of the magic number are
            // 0x4711 and the high 16 bits are the low 16 bits of the markid. This
            // magic number gets moved into the eax register.
            let magic_num: u32 = 0x4711 | ((markid.value as u32) << 16);
            self.pushq(RAX);
            self.pushq(RBX);
            self.pushq(RCX);
            self.pushq(RDX);
            self.movl(RAX, Immediate::new(magic_num as i32));
            self.cpuid();
            self.popq(RDX);
            self.popq(RCX);
            self.popq(RBX);
            self.popq(RAX);
        } else {
            // This is the default triple-nop sequence, an sscmark. The markid is moved
            // into the ebx register and then the triple-nop sequence is executed. The
            // three nops are prefixed by prefix.64 and prefix.67. The entire sequence
            // becomes "prefix.64 prefix.67 nop nop nop".
            self.pushq(RBX);
            self.movl(RBX, markid);
            self.emit(0x64);
            self.emit(0x67);
            self.nop();
            self.nop();
            self.nop();
            self.popq(RBX);
        }
    }

    pub unsafe fn popq(&self, dst: Register) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(dst, Rex2MapID::Rex2Map0);
        self.emit((0x58 | dst.low_bits()) as u8);
    }

    pub unsafe fn popq_operand(&self, dst: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(dst, Rex2MapID::Rex2Map0);
        self.emit(0x8F);
        self.emit_operand_i32(0, dst);
    }

    pub unsafe fn popfq(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x9D);
    }

    pub unsafe fn pushq(&self, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(src, Rex2MapID::Rex2Map0);
        self.emit((0x50 | src.low_bits()) as u8);
    }

    pub unsafe fn pushq_operand(&self, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(src, Rex2MapID::Rex2Map0);
        self.emit(0xFF);
        self.emit_operand_i32(6, src);
    }

    pub unsafe fn pushq_immediate(&self, value: Immediate) {
        EnsureSpace::new(self.p());
        if is_int8(value.value as isize) {
            self.emit(0x6A);
            self.emit(value.value as u8); // Emit low byte of value.
        } else {
            self.emit(0x68);
            self.emitl(value.value as u32);
        }
    }

    pub unsafe fn pushq_imm32(&self, imm32: i32) {
        EnsureSpace::new(self.p());
        self.emit(0x68);
        self.emitl(imm32 as u32);
    }

    /// Stack
    pub unsafe fn pushfq(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x9C);
    }

    pub unsafe fn incsspq(&self, number_of_words: Register) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex2_or_rex_64_p1(number_of_words, Rex2MapID::Rex2Map1);
        self.emit(0xAE);
        self.emit((0xE8 | number_of_words.low_bits()) as u8);
    }

    pub unsafe fn ret(&self, imm16: i32) {
        EnsureSpace::new(self.p());
        rt::dcheck!(is_uint16(imm16));
        if imm16 == 0 {
            self.emit(0xC3);
        } else {
            self.emit(0xC2);
            self.emit((imm16 & 0xFF) as u8);
            self.emit(((imm16 >> 8) & 0xFF) as u8);
        }
    }

    pub unsafe fn ud2(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x0F);
        self.emit(0x0B);
    }

    pub unsafe fn setcc(&self, cc: Condition, reg: Register) {
        EnsureSpace::new(self.p());
        // DCHECK(is_uint4(cc));
        self.emit_rex2_or_optional_rex_8(reg, Rex2MapID::Rex2Map1);
        self.emit(0x90 | cc as u8);
        self.emit_modrm_i32(0, reg);
    }

    /// Shifts dst:src left by cl bits, affecting only dst.
    pub unsafe fn shld(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xA5);
        self.emit_modrm(src, dst);
    }

    /// Shifts src:dst right by cl bits, affecting only dst.
    pub unsafe fn shrd(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_64_register(src, dst, Rex2MapID::Rex2Map1);
        self.emit(0xAD);
        self.emit_modrm(src, dst);
    }

    pub unsafe fn xchgb(&self, reg: Register, op: Operand) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_optional_rex_8_operand(reg, op, Rex2MapID::Rex2Map0);
        self.emit(0x86);
        self.emit_operand(reg, op);
    }

    pub unsafe fn xchgw(&self, reg: Register, op: Operand) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex2_or_rex_32_register(reg, op, Rex2MapID::Rex2Map0);
        self.emit(0x87);
        self.emit_operand(reg, op);
    }

    pub unsafe fn emit_xchg(&self, mut dst: Register, mut src: Register, size: i32) {
        EnsureSpace::new(self.p());
        if src.eq(RAX.base) || dst.eq(RAX.base) {
            // Single-byte encoding
            let other = *if src.eq(RAX.base) { dst.p() } else { src.p() };
            self.emit_rex2_or_rex_p1(other, size, Rex2MapID::Rex2Map0);
            self.emit((0x90 | other.low_bits()) as u8);
        } else {
            self.emit_rex2_or_rex_register(dst, src, size, Rex2MapID::Rex2Map0);
            self.emit(0x87);
            self.emit_modrm(dst, src);
        }
    }
}

rt::forward!(Assembler as EmitXchg<Register>: emit_xchg(&self, dst: Register, src: Register, size: i32) = Self::emit_xchg);

impl Assembler {
    pub unsafe fn emit_xchg_operand(&self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(self.p());
        self.emit_rex2_or_rex_register(dst, src, size, Rex2MapID::Rex2Map0);
        self.emit(0x87);
        self.emit_operand(dst, src);
    }
}

rt::forward!(Assembler as EmitXchg<Operand>: emit_xchg(&self, dst: Register, src: Operand, size: i32) = Self::emit_xchg_operand);

impl Assembler {
    pub unsafe fn store_rax_usize(&self, dst: usize, mode: RelocInfoMode) {
        EnsureSpace::new(self.p());
        self.emit(0x48); // REX.W
        self.emit(0xA3);
        self.emit_immediate64(Immediate64::new_usize(dst, mode));
    }

    pub unsafe fn store_rax(&self, ref_: ExternalReference) {
        self.store_rax_usize(ref_.address(), RelocInfoMode::EXTERNAL_REFERENCE);
    }

    pub unsafe fn sub_sp_32(&self, imm: u32) {
        self.emit_rex2_or_rex_64(Rex2MapID::Rex2Map0);
        self.emit(0x81); // using a literal 32-bit immediate.
        self.emit_modrm_i32(5, RSP);
        self.emitl(imm);
    }

    pub unsafe fn testb_register(&self, dst: Register, src: Register) {
        EnsureSpace::new(self.p());
        self.emit_test_register(dst, src, size_of::<i8>() as i32);
    }

    pub unsafe fn testb_immediate(&self, reg: Register, mask: Immediate) {
        rt::dcheck!(is_int8(mask.value as isize) || is_uint8(mask.value));
        self.emit_test_immediate(reg, mask, size_of::<i8>() as i32);
    }

    pub unsafe fn testb_operand(&self, op: Operand, mask: Immediate) {
        rt::dcheck!(is_int8(mask.value as isize) || is_uint8(mask.value));
        self.emit_test_operand(op, mask, size_of::<i8>() as i32);
    }

    pub unsafe fn testb_operand_register(&self, op: Operand, reg: Register) {
        self.emit_test_operand_register(op, reg, size_of::<i8>() as i32);
    }

    pub unsafe fn testw_register(&self, dst: Register, src: Register) {
        self.emit_test_register(dst, src, size_of::<u16>() as i32);
    }

    pub unsafe fn testw_immediate(&self, reg: Register, mask: Immediate) {
        self.emit_test_immediate(reg, mask, size_of::<i16>() as i32);
    }

    pub unsafe fn testw_operand(&self, op: Operand, mask: Immediate) {
        self.emit_test_operand(op, mask, size_of::<i16>() as i32);
    }

    pub unsafe fn testw_operand_register(&self, op: Operand, reg: Register) {
        self.emit_test_operand_register(op, reg, size_of::<i16>() as i32);
    }

    pub unsafe fn emit_test_register(&self, dst: Register, src: Register, mut size: i32) {
        EnsureSpace::new(self.p());
        if size as usize == size_of::<i16>() {
            self.emit(0x66);
            size = size_of::<i32>() as i32;
        }
        let byte_operand = size as usize == size_of::<i8>();
        if byte_operand {
            size = size_of::<i32>() as i32;
            self.emit_rex2_or_optional_rex_8_register(dst, src, Rex2MapID::Rex2Map0);
        } else {
            self.emit_rex2_or_rex_register(dst, src, size, Rex2MapID::Rex2Map0);
        }
        self.emit(if byte_operand { 0x84i32 } else { 0x85i32 } as u8);
        self.emit_modrm(dst, src);
    }
}

rt::forward!(Assembler as EmitTest<Register, Register>: emit_test(&self, dst: Register, src: Register, size: i32) = Self::emit_test_register);

impl Assembler {
    pub unsafe fn emit_test_immediate(&self, reg: Register, mask: Immediate, mut size: i32) {
        if is_uint8(mask.value) {
            size = size_of::<i8>() as i32;
        } else if is_uint16(mask.value) {
            size = size_of::<i16>() as i32;
        }
        EnsureSpace::new(self.p());
        let half_word = size as usize == size_of::<i16>();
        if half_word {
            self.emit(0x66);
            size = size_of::<i32>() as i32;
        }
        let byte_operand = size as usize == size_of::<i8>();
        if byte_operand {
            size = size_of::<i32>() as i32;
            self.emit_rex2_or_optional_rex_8(reg, Rex2MapID::Rex2Map0);
        } else {
            self.emit_rex2_or_rex_p1(reg, size, Rex2MapID::Rex2Map0);
        }
        if reg.eq(RAX.base) {
            self.emit(if byte_operand { 0xA8i32 } else { 0xA9i32 } as u8);
        } else {
            self.emit(if byte_operand { 0xF6i32 } else { 0xF7i32 } as u8);
            self.emit_modrm_i32(0, reg);
        }
        if byte_operand {
            self.emit(mask.value as u8);
        } else if half_word {
            self.emitw(mask.value as u16);
        } else {
            self.emit_immediate(mask);
        }
    }
}

rt::forward!(Assembler as EmitTest<Register, Immediate>: emit_test(&self, reg: Register, mask: Immediate, size: i32) = Self::emit_test_immediate);

impl Assembler {
    pub unsafe fn emit_test_operand(&self, op: Operand, mask: Immediate, mut size: i32) {
        if is_uint8(mask.value) {
            size = size_of::<i8>() as i32;
        } else if is_uint16(mask.value) {
            size = size_of::<i16>() as i32;
        }
        EnsureSpace::new(self.p());
        let half_word = size as usize == size_of::<i16>();
        if half_word {
            self.emit(0x66);
            size = size_of::<i32>() as i32;
        }
        let byte_operand = size as usize == size_of::<i8>();
        if byte_operand {
            size = size_of::<i32>() as i32;
        }
        self.emit_rex2_or_rex_register(RAX, op, size, Rex2MapID::Rex2Map0);
        self.emit(if byte_operand { 0xF6i32 } else { 0xF7i32 } as u8);
        self.emit_operand(RAX, op); // Operation code 0
        if byte_operand {
            self.emit(mask.value as u8);
        } else if half_word {
            self.emitw(mask.value as u16);
        } else {
            self.emit_immediate(mask);
        }
    }
}

rt::forward!(Assembler as EmitTest<Operand, Immediate>: emit_test(&self, op: Operand, mask: Immediate, size: i32) = Self::emit_test_operand);

impl Assembler {
    pub unsafe fn emit_test_operand_register(&self, op: Operand, reg: Register, mut size: i32) {
        EnsureSpace::new(self.p());
        if size as usize == size_of::<i16>() {
            self.emit(0x66);
            size = size_of::<i32>() as i32;
        }
        let byte_operand = size as usize == size_of::<i8>();
        if byte_operand {
            size = size_of::<i32>() as i32;
            self.emit_rex2_or_optional_rex_8_operand(reg, op, Rex2MapID::Rex2Map0);
        } else {
            self.emit_rex2_or_rex_register(reg, op, size, Rex2MapID::Rex2Map0);
        }
        self.emit(if byte_operand { 0x84i32 } else { 0x85i32 } as u8);
        self.emit_operand(reg, op);
    }
}

rt::forward!(Assembler as EmitTest<Operand, Register>: emit_test(&self, op: Operand, reg: Register, size: i32) = Self::emit_test_operand_register);

impl Assembler {
    // FPU instructions.

    /// Floating-point operations
    pub unsafe fn fld(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xD9, 0xC0, i);
    }

    pub unsafe fn fld1(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xE8);
    }

    pub unsafe fn fldz(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xEE);
    }

    pub unsafe fn fldpi(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xEB);
    }

    pub unsafe fn fldln2(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xED);
    }

    pub unsafe fn fld_s(&self, adr: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xD9);
        self.emit_operand_i32(0, adr);
    }

    pub unsafe fn fld_d(&self, adr: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xDD);
        self.emit_operand_i32(0, adr);
    }

    pub unsafe fn fstp_s(&self, adr: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xD9);
        self.emit_operand_i32(3, adr);
    }

    pub unsafe fn fstp_d(&self, adr: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xDD);
        self.emit_operand_i32(3, adr);
    }

    pub unsafe fn fstp(&self, index: i32) {
        // DCHECK(is_uint3(index));
        EnsureSpace::new(self.p());
        self.emit_farith(0xDD, 0xD8, index);
    }

    pub unsafe fn fild_s(&self, adr: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xDB);
        self.emit_operand_i32(0, adr);
    }

    pub unsafe fn fild_d(&self, adr: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xDF);
        self.emit_operand_i32(5, adr);
    }

    pub unsafe fn fistp_s(&self, adr: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xDB);
        self.emit_operand_i32(3, adr);
    }

    pub unsafe fn fisttp_s(&self, adr: Operand) {
        // DCHECK(is_enabled(SSE3));
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xDB);
        self.emit_operand_i32(1, adr);
    }

    pub unsafe fn fisttp_d(&self, adr: Operand) {
        // DCHECK(is_enabled(SSE3));
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xDD);
        self.emit_operand_i32(1, adr);
    }

    pub unsafe fn fist_s(&self, adr: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xDB);
        self.emit_operand_i32(2, adr);
    }

    pub unsafe fn fistp_d(&self, adr: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xDF);
        self.emit_operand_i32(7, adr);
    }

    pub unsafe fn fabs(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xE1);
    }

    pub unsafe fn fchs(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xE0);
    }

    pub unsafe fn fcos(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xFF);
    }

    pub unsafe fn fsin(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xFE);
    }

    pub unsafe fn fptan(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xF2);
    }

    pub unsafe fn fyl2x(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xF1);
    }

    pub unsafe fn f2xm1(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xF0);
    }

    pub unsafe fn fscale(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xFD);
    }

    pub unsafe fn fninit(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xDB);
        self.emit(0xE3);
    }

    pub unsafe fn fadd(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xDC, 0xC0, i);
    }

    pub unsafe fn fsub(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xDC, 0xE8, i);
    }

    pub unsafe fn fisub_s(&self, adr: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex2_or_rex_32(adr, Rex2MapID::Rex2Map0);
        self.emit(0xDA);
        self.emit_operand_i32(4, adr);
    }

    pub unsafe fn fmul(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xDC, 0xC8, i);
    }

    pub unsafe fn fdiv(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xDC, 0xF8, i);
    }

    pub unsafe fn faddp(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xDE, 0xC0, i);
    }

    pub unsafe fn fsubp(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xDE, 0xE8, i);
    }

    pub unsafe fn fsubrp(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xDE, 0xE0, i);
    }

    pub unsafe fn fmulp(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xDE, 0xC8, i);
    }

    pub unsafe fn fdivp(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xDE, 0xF8, i);
    }

    pub unsafe fn fprem(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xF8);
    }

    pub unsafe fn fprem1(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xF5);
    }

    pub unsafe fn fxch(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xD9, 0xC8, i);
    }

    pub unsafe fn fincstp(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xF7);
    }

    pub unsafe fn ffree(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xDD, 0xC0, i);
    }

    pub unsafe fn ftst(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xE4);
    }

    pub unsafe fn fucomp(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit_farith(0xDD, 0xE8, i);
    }

    pub unsafe fn fucompp(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xDA);
        self.emit(0xE9);
    }

    pub unsafe fn fucomi(&self, i: i32) {
        EnsureSpace::new(self.p());
        self.emit(0xDB);
        self.emit(0xE8i32.wrapping_add(i) as u8);
    }

    pub unsafe fn fucomip(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xDF);
        self.emit(0xE9);
    }

    pub unsafe fn fcompp(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xDE);
        self.emit(0xD9);
    }

    pub unsafe fn fnstsw_ax(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xDF);
        self.emit(0xE0);
    }

    pub unsafe fn fwait(&self) {
        EnsureSpace::new(self.p());
        self.emit(0x9B);
    }

    pub unsafe fn frndint(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xD9);
        self.emit(0xFC);
    }

    pub unsafe fn fnclex(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xDB);
        self.emit(0xE2);
    }

    pub unsafe fn sahf(&self) {
        // TODO(X64): Test for presence. Not all 64-bit intel CPU's have sahf
        // in 64-bit mode. Test CpuID.
        // DCHECK(is_enabled(SAHF));
        EnsureSpace::new(self.p());
        self.emit(0x9E);
    }

    pub unsafe fn emit_farith(&self, b1: i32, b2: i32, i: i32) {
        rt::dcheck!(is_uint8(b1) && is_uint8(b2)); // wrong opcode
        // DCHECK(is_uint3(i));  // illegal stack offset
        self.emit(b1 as u8);
        self.emit(b2.wrapping_add(i) as u8);
    }

    // SSE 2 operations.

    pub unsafe fn movd(&self, dst: XMMRegister, src: Register) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_base_register(dst, src);
        self.emit(0x0F);
        self.emit(0x6E);
        self.emit_sse_operand_with_src_register(dst, src);
    }
}

rt::forward!(Assembler as Movd<XMMRegister, Register>: movd(&self, dst: XMMRegister, src: Register) = Self::movd);

impl Assembler {
    pub unsafe fn movd_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x6E);
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Movd<XMMRegister, Operand>: movd(&self, dst: XMMRegister, src: Operand) = Self::movd_operand);

impl Assembler {
    pub unsafe fn movd_register(&self, dst: Register, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_base_register(src, dst);
        self.emit(0x0F);
        self.emit(0x7E);
        self.emit_sse_operand_with_src_register(src, dst);
    }
}

rt::forward!(Assembler as Movd<Register, XMMRegister>: movd(&self, dst: Register, src: XMMRegister) = Self::movd_register);

impl Assembler {
    pub unsafe fn movq_xmm_register(&self, dst: XMMRegister, src: Register) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_rex_64_with_reg_xmm_register(dst, src);
        self.emit(0x0F);
        self.emit(0x6E);
        self.emit_sse_operand_with_src_register(dst, src);
    }

    pub unsafe fn movq_xmm_register_operand(&self, dst: XMMRegister, src: Operand) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_rex_64_with_reg_xmm_register_operand(dst, src);
        self.emit(0x0F);
        self.emit(0x6E);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn movq_register_xmm_register(&self, dst: Register, src: XMMRegister) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_rex_64_with_reg_xmm_register(src, dst);
        self.emit(0x0F);
        self.emit(0x7E);
        self.emit_sse_operand_with_src_register(src, dst);
    }

    pub unsafe fn movq_2_xmm_registers(&self, dst: XMMRegister, src: XMMRegister) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x7E);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn movdqa(&self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_rex_64_with_reg_xmm_register_operand(src, dst);
        self.emit(0x0F);
        self.emit(0x7F);
        self.emit_sse_operand_with_adr(src, dst);
    }

    pub unsafe fn movdqa_xmm_register(&self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_rex_64_with_reg_xmm_register_operand(dst, src);
        self.emit(0x0F);
        self.emit(0x6F);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn movdqa_2_xmm_registers(&self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_rex_64_with_reg_2_xmm_registers(src, dst);
        self.emit(0x0F);
        self.emit(0x7F);
        self.emit_sse_operand_with_src(src, dst);
    }

    pub unsafe fn movdqu(&self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex_64_with_reg_xmm_register_operand(src, dst);
        self.emit(0x0F);
        self.emit(0x7F);
        self.emit_sse_operand_with_adr(src, dst);
    }

    pub unsafe fn movdqu_xmm_register(&self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex_64_with_reg_xmm_register_operand(dst, src);
        self.emit(0x0F);
        self.emit(0x6F);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn movdqu_2_xmm_registers(&self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex_64_with_reg_2_xmm_registers(dst, src);
        self.emit(0x0F);
        self.emit(0x6F);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn pinsrw(&self, dst: XMMRegister, src: Register, imm8: u8) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_base_register(dst, src);
        self.emit(0x0F);
        self.emit(0xC4);
        self.emit_sse_operand_with_src_register(dst, src);
        self.emit(imm8);
    }

    pub unsafe fn pinsrw_operand(&self, dst: XMMRegister, src: Operand, imm8: u8) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0xC4);
        self.emit_sse_operand_with_adr(dst, src);
        self.emit(imm8);
    }

    pub unsafe fn pextrq(&self, dst: Register, src: XMMRegister, imm8: i8) {
        // DCHECK(is_enabled(SSE4_1));
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_rex_64_with_reg_xmm_register(src, dst);
        self.emit(0x0F);
        self.emit(0x3A);
        self.emit(0x16);
        self.emit_sse_operand_with_src_register(src, dst);
        self.emit(imm8 as u8);
    }

    pub unsafe fn pinsrq(&self, dst: XMMRegister, src: Register, imm8: u8) {
        // DCHECK(is_enabled(SSE4_1));
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_rex_64_with_reg_xmm_register(dst, src);
        self.emit(0x0F);
        self.emit(0x3A);
        self.emit(0x22);
        self.emit_sse_operand_with_src_register(dst, src);
        self.emit(imm8);
    }

    pub unsafe fn pinsrq_operand(&self, dst: XMMRegister, src: Operand, imm8: u8) {
        // DCHECK(is_enabled(SSE4_1));
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_rex_64_with_reg_xmm_register_operand(dst, src);
        self.emit(0x0F);
        self.emit(0x3A);
        self.emit(0x22);
        self.emit_sse_operand_with_adr(dst, src);
        self.emit(imm8);
    }

    pub unsafe fn pinsrd(&self, dst: XMMRegister, src: Register, imm8: u8) {
        self.sse4_instr_register(dst, src, 0x66, 0x0F, 0x3A, 0x22, imm8 as i8);
    }

    pub unsafe fn pinsrd_operand(&self, dst: XMMRegister, src: Operand, imm8: u8) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x3A, 0x22);
        self.emit(imm8);
    }

    pub unsafe fn pinsrb(&self, dst: XMMRegister, src: Register, imm8: u8) {
        self.sse4_instr_register(dst, src, 0x66, 0x0F, 0x3A, 0x20, imm8 as i8);
    }

    pub unsafe fn pinsrb_operand(&self, dst: XMMRegister, src: Operand, imm8: u8) {
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x3A, 0x20);
        self.emit(imm8);
    }

    /// SSE 4.1 instruction
    pub unsafe fn insertps(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        // DCHECK(is_uint8(imm8));
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x3A, 0x21);
        self.emit(imm8);
    }
}

rt::forward!(Assembler as Insertps<XMMRegister>: insertps(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) = Self::insertps);

impl Assembler {
    pub unsafe fn insertps_operand(&self, dst: XMMRegister, src: Operand, imm8: u8) {
        // DCHECK(is_uint8(imm8));
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x3A, 0x21);
        self.emit(imm8);
    }
}

rt::forward!(Assembler as Insertps<Operand>: insertps(&self, dst: XMMRegister, src: Operand, imm8: u8) = Self::insertps_operand);

impl Assembler {
    pub unsafe fn movsd(&self, dst: Operand, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2); // double
        self.emit_optional_rex_32_xmm_register_with_op(src, dst);
        self.emit(0x0F);
        self.emit(0x11); // store
        self.emit_sse_operand_with_adr(src, dst);
    }
}

rt::forward!(Assembler as Movsd<Operand, XMMRegister>: movsd(&self, dst: Operand, src: XMMRegister) = Self::movsd);

impl Assembler {
    /// Don't use this unless it's important to keep the
    /// top half of the destination register unchanged.
    /// Use movapd when moving double values and movq for integer
    /// values in xmm registers.
    pub unsafe fn movsd_xmm_register(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2); // double
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x10); // load
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn movsd_xmm_register_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2); // double
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x10); // load
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Movsd<XMMRegister, Operand>: movsd(&self, dst: XMMRegister, src: Operand) = Self::movsd_xmm_register_operand);

impl Assembler {
    pub unsafe fn movaps(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x28);
        self.emit_sse_operand_with_src(dst, src);
    }
}

rt::forward!(Assembler as Movaps<XMMRegister>: movaps(&self, dst: XMMRegister, src: XMMRegister) = Self::movaps);

impl Assembler {
    pub unsafe fn movaps_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x28);
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Movaps<Operand>: movaps(&self, dst: XMMRegister, src: Operand) = Self::movaps_operand);

impl Assembler {
    pub unsafe fn shufps(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        // DCHECK(is_uint8(imm8));
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0xC6);
        self.emit_sse_operand_with_src(dst, src);
        self.emit(imm8);
    }

    pub unsafe fn shufpd(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        // DCHECK(is_uint8(imm8));
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0xC6);
        self.emit_sse_operand_with_src(dst, src);
        self.emit(imm8);
    }

    pub unsafe fn movapd(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x28);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn movupd(&self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x10);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn movupd_operand(&self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_op(src, dst);
        self.emit(0x0F);
        self.emit(0x11);
        self.emit_sse_operand_with_adr(src, dst);
    }

    pub unsafe fn ucomiss(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x2E);
        self.emit_sse_operand_with_src(dst, src);
    }
}

rt::forward!(Assembler as Ucomiss<XMMRegister>: ucomiss(&self, dst: XMMRegister, src: XMMRegister) = Self::ucomiss);

impl Assembler {
    pub unsafe fn ucomiss_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x2E);
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Ucomiss<Operand>: ucomiss(&self, dst: XMMRegister, src: Operand) = Self::ucomiss_operand);

impl Assembler {
    /// Don't use this unless it's important to keep the
    /// top half of the destination register unchanged.
    /// Use movaps when moving float values and movd for integer
    /// values in xmm registers.
    pub unsafe fn movss(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3); // single
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x10); // load
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn movss_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3); // single
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x10); // load
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Movss<XMMRegister, Operand>: movss(&self, dst: XMMRegister, src: Operand) = Self::movss_operand);

impl Assembler {
    pub unsafe fn movss_operand_operand(&self, src: Operand, dst: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3); // single
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x11); // store
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Movss<Operand, XMMRegister>: movss(&self, src: Operand, dst: XMMRegister) = Self::movss_operand_operand);

impl Assembler {
    pub unsafe fn movlps(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x12);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn movlps_operand(&self, src: Operand, dst: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x13);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn movhps(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x16);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn movhps_operand(&self, src: Operand, dst: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x17);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn cmpps(&self, dst: XMMRegister, src: XMMRegister, cmp: i8) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0xC2);
        self.emit_sse_operand_with_src(dst, src);
        self.emit(cmp as u8);
    }

    pub unsafe fn cmpps_operand(&self, dst: XMMRegister, src: Operand, cmp: i8) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0xC2);
        self.emit_sse_operand_with_adr(dst, src);
        self.emit(cmp as u8);
    }

    pub unsafe fn cmppd(&self, dst: XMMRegister, src: XMMRegister, cmp: i8) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0xC2);
        self.emit_sse_operand_with_src(dst, src);
        self.emit(cmp as u8);
    }

    pub unsafe fn cmppd_operand(&self, dst: XMMRegister, src: Operand, cmp: i8) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0xC2);
        self.emit_sse_operand_with_adr(dst, src);
        self.emit(cmp as u8);
    }

    pub unsafe fn cvtdq2pd(&self, dst: XMMRegister, src: XMMRegister) { self.sse2_instr(dst, src, 0xF3, 0x0F, 0xE6); }

    pub unsafe fn cvttss2si(&self, dst: Register, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex_32_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x2C);
        self.emit_operand(dst, src);
    }

    pub unsafe fn cvttss2si_xmm_register(&self, dst: Register, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex_32_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x2C);
        self.emit_sse_operand_register_xmm_register(dst, src);
    }

    pub unsafe fn cvttsd2si(&self, dst: Register, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x2C);
        self.emit_operand(dst, src);
    }

    pub unsafe fn cvttsd2si_xmm_register(&self, dst: Register, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x2C);
        self.emit_sse_operand_register_xmm_register(dst, src);
    }

    pub unsafe fn cvttss2siq(&self, dst: Register, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex_64_with_reg_xmm_register_register(dst, src);
        self.emit(0x0F);
        self.emit(0x2C);
        self.emit_sse_operand_register_xmm_register(dst, src);
    }

    pub unsafe fn cvttss2siq_operand(&self, dst: Register, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex_64_with_reg_operand(dst, src);
        self.emit(0x0F);
        self.emit(0x2C);
        self.emit_sse_operand_register(dst, src);
    }

    pub unsafe fn cvttsd2siq(&self, dst: Register, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_rex_64_with_reg_xmm_register_register(dst, src);
        self.emit(0x0F);
        self.emit(0x2C);
        self.emit_sse_operand_register_xmm_register(dst, src);
    }

    pub unsafe fn cvttsd2siq_operand(&self, dst: Register, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_rex_64_with_reg_operand(dst, src);
        self.emit(0x0F);
        self.emit(0x2C);
        self.emit_sse_operand_register(dst, src);
    }

    pub unsafe fn cvttps2dq(&self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex_64_with_reg_xmm_register_operand(dst, src);
        self.emit(0x0F);
        self.emit(0x5B);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn cvttps2dq_xmm_register(&self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex_64_with_reg_2_xmm_registers(dst, src);
        self.emit(0x0F);
        self.emit(0x5B);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn cvtlsi2sd(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x2A);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn cvtlsi2sd_register(&self, dst: XMMRegister, src: Register) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_xmm_register_with_base_register(dst, src);
        self.emit(0x0F);
        self.emit(0x2A);
        self.emit_sse_operand_with_src_register(dst, src);
    }

    pub unsafe fn cvtlsi2ss(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x2A);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn cvtlsi2ss_register(&self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex_32_xmm_register_with_base_register(dst, src);
        self.emit(0x0F);
        self.emit(0x2A);
        self.emit_sse_operand_with_src_register(dst, src);
    }

    pub unsafe fn cvtqsi2ss(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex_64_with_reg_xmm_register_operand(dst, src);
        self.emit(0x0F);
        self.emit(0x2A);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn cvtqsi2ss_register(&self, dst: XMMRegister, src: Register) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex_64_with_reg_xmm_register(dst, src);
        self.emit(0x0F);
        self.emit(0x2A);
        self.emit_sse_operand_with_src_register(dst, src);
    }

    pub unsafe fn cvtqsi2sd(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_rex_64_with_reg_xmm_register_operand(dst, src);
        self.emit(0x0F);
        self.emit(0x2A);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn cvtqsi2sd_register(&self, dst: XMMRegister, src: Register) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_rex_64_with_reg_xmm_register(dst, src);
        self.emit(0x0F);
        self.emit(0x2A);
        self.emit_sse_operand_with_src_register(dst, src);
    }

    pub unsafe fn cvtsd2si(&self, dst: Register, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x2D);
        self.emit_sse_operand_register_xmm_register(dst, src);
    }

    pub unsafe fn cvtsd2siq(&self, dst: Register, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_rex_64_with_reg_xmm_register_register(dst, src);
        self.emit(0x0F);
        self.emit(0x2D);
        self.emit_sse_operand_register_xmm_register(dst, src);
    }

    pub unsafe fn haddps(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(SSE3));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x7C);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn haddps_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(is_enabled(SSE3));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x7C);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn cmpeqss(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0xC2);
        self.emit_sse_operand_with_src(dst, src);
        self.emit(0); // EQ == 0
    }

    pub unsafe fn cmpeqsd(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(!is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0xC2);
        self.emit_sse_operand_with_src(dst, src);
        self.emit(0); // EQ == 0
    }

    pub unsafe fn cmpltsd(&self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0xC2);
        self.emit_sse_operand_with_src(dst, src);
        self.emit(1); // LT == 1
    }

    pub unsafe fn roundss(&self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        // DCHECK(!is_enabled(AVX));
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x3A, 0x0A);
        // Mask precision exception.
        self.emit(mode as u8 | 8);
    }
}

rt::forward!(Assembler as Roundss<XMMRegister>: roundss(&self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) = Self::roundss);

impl Assembler {
    pub unsafe fn roundss_operand(&self, dst: XMMRegister, src: Operand, mode: RoundingMode) {
        // DCHECK(!is_enabled(AVX));
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x3A, 0x0A);
        // Mask precision exception.
        self.emit(mode as u8 | 8);
    }
}

rt::forward!(Assembler as Roundss<Operand>: roundss(&self, dst: XMMRegister, src: Operand, mode: RoundingMode) = Self::roundss_operand);

impl Assembler {
    pub unsafe fn roundsd(&self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        // DCHECK(!is_enabled(AVX));
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x3A, 0x0B);
        // Mask precision exception.
        self.emit(mode as u8 | 8);
    }
}

rt::forward!(Assembler as Roundsd<XMMRegister>: roundsd(&self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) = Self::roundsd);

impl Assembler {
    pub unsafe fn roundsd_operand(&self, dst: XMMRegister, src: Operand, mode: RoundingMode) {
        // DCHECK(!is_enabled(AVX));
        self.sse4_instr_operand(dst, src, 0x66, 0x0F, 0x3A, 0x0B);
        // Mask precision exception.
        self.emit(mode as u8 | 8);
    }
}

rt::forward!(Assembler as Roundsd<Operand>: roundsd(&self, dst: XMMRegister, src: Operand, mode: RoundingMode) = Self::roundsd_operand);

impl Assembler {
    pub unsafe fn roundps(&self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        // DCHECK(!is_enabled(AVX));
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x3A, 8);
        // Mask precision exception.
        self.emit(mode as u8 | 8);
    }

    pub unsafe fn roundpd(&self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        // DCHECK(!is_enabled(AVX));
        self.sse4_instr(dst, src, 0x66, 0x0F, 0x3A, 9);
        // Mask precision exception.
        self.emit(mode as u8 | 8);
    }

    pub unsafe fn movmskpd(&self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x50);
        self.emit_sse_operand_register_xmm_register(dst, src);
    }

    pub unsafe fn movmskps(&self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x50);
        self.emit_sse_operand_register_xmm_register(dst, src);
    }

    pub unsafe fn pmovmskb(&self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0xD7);
        self.emit_sse_operand_register_xmm_register(dst, src);
    }

    pub unsafe fn vmovddup_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::F2,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x12);
        self.emit_sse_operand_with_adr(dst, src);
    }

    /// AVX instruction
    pub unsafe fn vmovddup(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst, XMM0, src, AssemblerVectorLength::L128, SIMDPrefix::F2, Self::_0_F, VexW::WIG);
        self.emit(0x12);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn vmovshdup(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst, XMM0, src, AssemblerVectorLength::L128, SIMDPrefix::F3, Self::_0_F, VexW::WIG);
        self.emit(0x16);
        self.emit_sse_operand_with_src(dst, src);
    }
}

rt::forward!(Assembler as Vmovddup<Operand>: vmovddup(&self, dst: XMMRegister, src: Operand) = Self::vmovddup_operand);
rt::forward!(Assembler as Vmovddup<XMMRegister>: vmovddup(&self, dst: XMMRegister, src: XMMRegister) = Self::vmovddup);

impl Assembler {
    pub unsafe fn vmovddup_ymm_register_operand(&self, dst: YMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst.base,
            XMM0,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::F2,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x12);
        self.emit_sse_operand_with_adr(dst.base, src);
    }

    pub unsafe fn vmovddup_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            dst.base,
            XMM0,
            src.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::F2,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x12);
        self.emit_sse_operand_with_src(dst.base, src.base);
    }

    pub unsafe fn vmovshdup_ymm_register(&self, dst: YMMRegister, src: YMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            dst.base,
            XMM0,
            src.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x16);
        self.emit_sse_operand_with_src(dst.base, src.base);
    }

    pub unsafe fn vbroadcastss_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        self.emit(0x18);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn vbroadcastss(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(AVX2));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst, XMM0, src, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
        self.emit(0x18);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn vbroadcastss_ymm_register(&self, dst: YMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst.base,
            XMM0,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        self.emit(0x18);
        self.emit_sse_operand_with_adr(dst.base, src);
    }

    pub unsafe fn vbroadcastss_ymm_register_xmm_register(&self, dst: YMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(AVX2));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst.base, XMM0, src, AssemblerVectorLength::L256, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
        self.emit(0x18);
        self.emit_sse_operand_with_src(dst.base, src);
    }

    pub unsafe fn vbroadcastsd(&self, dst: YMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst.base,
            XMM0,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        self.emit(0x19);
        self.emit_sse_operand_with_adr(dst.base, src);
    }

    pub unsafe fn vbroadcastsd_xmm_register(&self, dst: YMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(AVX2));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst.base, XMM0, src, AssemblerVectorLength::L256, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
        self.emit(0x19);
        self.emit_sse_operand_with_src(dst.base, src);
    }

    pub unsafe fn vinserti128(&self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister, imm8: u8) {
        // DCHECK(is_enabled(AVX2));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            dst.base,
            src1.base,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
        );
        self.emit(0x38);
        self.emit_sse_operand_with_src(dst.base, src2);
        self.emit(imm8);
    }

    pub unsafe fn vperm2f128(&self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister, imm8: u8) {
        // DCHECK(is_enabled(AVX));
        // DCHECK(is_uint8(imm8));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            dst.base,
            src1.base,
            src2.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
        );
        self.emit(6);
        self.emit_sse_operand_with_src(dst.base, src2.base);
        self.emit(imm8);
    }

    pub unsafe fn vextractf128(&self, dst: XMMRegister, src: YMMRegister, imm8: u8) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            src.base,
            XMM0,
            dst,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
        );
        self.emit(0x19);
        self.emit_sse_operand_with_src(src.base, dst);
        self.emit(imm8);
    }
}

pub trait EmitVexPrefix<T>: Sized {
    unsafe fn emit_vex_prefix(
        &self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: T,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
    );
}

impl Assembler {
    pub unsafe fn fma_instr_operand(
        &self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
    ) {
        // DCHECK(is_enabled(FMA3));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(dst.base, src1.base, src2, l, pp, m, w);
        self.emit(op);
        self.emit_sse_operand_with_adr(dst.base, src2);
    }

    pub unsafe fn fma_instr_ymm_register(
        &self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
    ) {
        // DCHECK(is_enabled(FMA3));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst.base, src1.base, src2.base, l, pp, m, w);
        self.emit(op);
        self.emit_sse_operand_with_src(dst.base, src2.base);
    }
}

pub trait EmitSseOperand<T>: Sized {
    unsafe fn emit_sse_operand(&self, dst: XMMRegister, src: T);
}

impl Assembler {
    pub unsafe fn vmovd(&self, dst: XMMRegister, src: Register) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        let isrc = RegisterBase::<XMMRegister>::from_code(src.code());
        self.emit_vex_prefix(dst, XMM0, isrc, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F, VexW::W0);
        self.emit(0x6E);
        self.emit_sse_operand_with_src_register(dst, src);
    }
}

rt::forward!(Assembler as Vmovd<XMMRegister, Register>: vmovd(&self, dst: XMMRegister, src: Register) = Self::vmovd);

impl Assembler {
    pub unsafe fn vmovd_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
        );
        self.emit(0x6E);
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Vmovd<XMMRegister, Operand>: vmovd(&self, dst: XMMRegister, src: Operand) = Self::vmovd_operand);

impl Assembler {
    pub unsafe fn vmovd_register(&self, dst: Register, src: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.emit_vex_prefix(src, XMM0, idst, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F, VexW::W0);
        self.emit(0x7E);
        self.emit_sse_operand_with_src_register(src, dst);
    }
}

rt::forward!(Assembler as Vmovd<Register, XMMRegister>: vmovd(&self, dst: Register, src: XMMRegister) = Self::vmovd_register);

impl Assembler {
    pub unsafe fn vmovq(&self, dst: XMMRegister, src: Register) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        let isrc = RegisterBase::<XMMRegister>::from_code(src.code());
        self.emit_vex_prefix(dst, XMM0, isrc, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F, VexW::W1);
        self.emit(0x6E);
        self.emit_sse_operand_with_src_register(dst, src);
    }

    pub unsafe fn vmovq_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W1,
        );
        self.emit(0x6E);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn vmovq_register(&self, dst: Register, src: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        self.emit_vex_prefix(src, XMM0, idst, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F, VexW::W1);
        self.emit(0x7E);
        self.emit_sse_operand_with_src_register(src, dst);
    }

    pub unsafe fn vmovdqa(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x6F);
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Vmovdqa<Operand>: vmovdqa(&self, dst: XMMRegister, src: Operand) = Self::vmovdqa);

impl Assembler {
    pub unsafe fn vmovdqa_xmm_register(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst, XMM0, src, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F, VexW::WIG);
        self.emit(0x6F);
        self.emit_sse_operand_with_src(dst, src);
    }
}

rt::forward!(Assembler as Vmovdqa<XMMRegister>: vmovdqa(&self, dst: XMMRegister, src: XMMRegister) = Self::vmovdqa_xmm_register);

impl Assembler {
    pub unsafe fn vmovdqa_ymm_register(&self, dst: YMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst.base,
            YMM0.base,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x6F);
        self.emit_sse_operand_with_adr(dst.base, src);
    }

    pub unsafe fn vmovdqa_2_ymm_registers(&self, dst: YMMRegister, src: YMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            dst.base,
            YMM0.base,
            src.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x6F);
        self.emit_sse_operand_with_src(dst.base, src.base);
    }

    pub unsafe fn vmovdqu(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x6F);
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Vmovdqu<XMMRegister, Operand>: vmovdqu(&self, dst: XMMRegister, src: Operand) = Self::vmovdqu);

impl Assembler {
    pub unsafe fn vmovdqu_operand(&self, dst: Operand, src: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            src,
            XMM0,
            dst,
            AssemblerVectorLength::L128,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x7F);
        self.emit_sse_operand_with_adr(src, dst);
    }
}

rt::forward!(Assembler as Vmovdqu<Operand, XMMRegister>: vmovdqu(&self, dst: Operand, src: XMMRegister) = Self::vmovdqu_operand);

impl Assembler {
    pub unsafe fn vmovdqu_xmm_register(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(src, XMM0, dst, AssemblerVectorLength::L128, SIMDPrefix::F3, Self::_0_F, VexW::WIG);
        self.emit(0x7F);
        self.emit_sse_operand_with_src(src, dst);
    }
}

rt::forward!(Assembler as Vmovdqu<XMMRegister, XMMRegister>: vmovdqu(&self, dst: XMMRegister, src: XMMRegister) = Self::vmovdqu_xmm_register);

impl Assembler {
    pub unsafe fn vmovdqu_ymm_register(&self, dst: YMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst.base,
            YMM0.base,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x6F);
        self.emit_sse_operand_with_adr(dst.base, src);
    }

    pub unsafe fn vmovdqu_operand_ymm_register(&self, dst: Operand, src: YMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            src.base,
            YMM0.base,
            dst,
            AssemblerVectorLength::L256,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x7F);
        self.emit_sse_operand_with_adr(src.base, dst);
    }

    pub unsafe fn vmovdqu_2_ymm_registers(&self, dst: YMMRegister, src: YMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            src.base,
            YMM0.base,
            dst.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x7F);
        self.emit_sse_operand_with_src(src.base, dst.base);
    }

    /// Clears the upper halves of all 256-bit registers.
    pub unsafe fn vzeroupper(&self) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            XMM0,
            XMM0,
            XMM0,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x77);
    }

    pub unsafe fn vmovlps_xmm_register(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x12);
        self.emit_sse_operand_with_adr(dst, src2);
    }

    pub unsafe fn vmovlps(&self, dst: Operand, src: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            src,
            XMM0,
            dst,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x13);
        self.emit_sse_operand_with_adr(src, dst);
    }

    pub unsafe fn vmovhps_xmm_register(&self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x16);
        self.emit_sse_operand_with_adr(dst, src2);
    }

    pub unsafe fn vmovhps(&self, dst: Operand, src: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            src,
            XMM0,
            dst,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x17);
        self.emit_sse_operand_with_adr(src, dst);
    }

    pub unsafe fn vinstr(
        &self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        // DCHECK(is_enabled(feature));
        rt::dcheck!(matches!(
            feature,
            CpuFeature::AVX | CpuFeature::AVX2 | CpuFeature::AVX_VNNI | CpuFeature::AVX_VNNI_INT8
        ));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst, src1, src2, AssemblerVectorLength::LIG, pp, m, w);
        self.emit(op);
        self.emit_sse_operand_with_src(dst, src2);
    }
}

rt::forward!(Assembler as Vinstr<XMMRegister>: vinstr(&self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, pp: SIMDPrefix, m: LeadingOpcode, w: VexW, feature: CpuFeature) = Self::vinstr);

impl Assembler {
    pub unsafe fn vinstr_operand(
        &self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        // DCHECK(is_enabled(feature));
        rt::dcheck!(matches!(feature, CpuFeature::AVX | CpuFeature::AVX2));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(dst, src1, src2, AssemblerVectorLength::LIG, pp, m, w);
        self.emit(op);
        self.emit_sse_operand_with_adr(dst, src2);
    }
}

rt::forward!(Assembler as Vinstr<Operand>: vinstr(&self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Operand, pp: SIMDPrefix, m: LeadingOpcode, w: VexW, feature: CpuFeature) = Self::vinstr_operand);

impl Assembler {
    pub unsafe fn vinstr_ymm_register_xmm_register_ymm_register(
        &self,
        op: u8,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: YMMRegister,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        // DCHECK(is_enabled(feature));
        // DCHECK(feature == AVX || feature == AVX2 || feature == AVX_VNNI || feature == AVX_VNNI_INT8);
        // DCHECK((std::is_same_v<Reg1, YMMRegister> || std::is_same_v<Reg2, YMMRegister>));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst.base, src1, src2.base, AssemblerVectorLength::L256, pp, m, w);
        self.emit(op);
        self.emit_sse_operand_with_src(dst.base, src2.base);
    }

    pub unsafe fn vinstr_ymm_register_ymm_register(
        &self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        // DCHECK(is_enabled(feature));
        // DCHECK(feature == AVX || feature == AVX2 || feature == AVX_VNNI || feature == AVX_VNNI_INT8);
        // DCHECK((std::is_same_v<Reg1, YMMRegister> || std::is_same_v<Reg2, YMMRegister>));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst.base, src1.base, src2.base, AssemblerVectorLength::L256, pp, m, w);
        self.emit(op);
        self.emit_sse_operand_with_src(dst.base, src2.base);
    }
}

rt::forward!(Assembler as VinstrYmmRegister<Operand>: vinstr(&self, op: u8, dst: YMMRegister, src1: XMMRegister, src2: Operand, pp: SIMDPrefix, m: LeadingOpcode, w: VexW, feature: CpuFeature) = Self::vinstr_ymm_register_xmm_register::<Operand>);
rt::forward!(Assembler as VinstrYmmRegister<XMMRegister>: vinstr(&self, op: u8, dst: YMMRegister, src1: XMMRegister, src2: XMMRegister, pp: SIMDPrefix, m: LeadingOpcode, w: VexW, feature: CpuFeature) = Self::vinstr_ymm_register_xmm_register::<XMMRegister>);
rt::forward!(Assembler as VinstrYmmRegister<YMMRegister>: vinstr(&self, op: u8, dst: YMMRegister, src1: XMMRegister, src2: YMMRegister, pp: SIMDPrefix, m: LeadingOpcode, w: VexW, feature: CpuFeature) = Self::vinstr_ymm_register_xmm_register_ymm_register);

impl Assembler {
    pub unsafe fn vps(&self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::NoPrefix, Self::_0_F, VexW::WIG);
        self.emit(op);
        self.emit_sse_operand_with_src(dst, src2);
    }

    pub unsafe fn vps_ymm_register(&self, op: u8, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            dst.base,
            src1.base,
            src2.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(op);
        self.emit_sse_operand_with_src(dst.base, src2.base);
    }

    pub unsafe fn vps_operand(&self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(op);
        self.emit_sse_operand_with_adr(dst, src2);
    }

    pub unsafe fn vps_ymm_register_operand(&self, op: u8, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst.base,
            src1.base,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(op);
        self.emit_sse_operand_with_adr(dst.base, src2);
    }

    pub unsafe fn vps_with_imm8(&self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::NoPrefix, Self::_0_F, VexW::WIG);
        self.emit(op);
        self.emit_sse_operand_with_src(dst, src2);
        self.emit(imm8);
    }

    pub unsafe fn vps_ymm_register_with_imm8(
        &self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        imm8: u8,
    ) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            dst.base,
            src1.base,
            src2.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(op);
        self.emit_sse_operand_with_src(dst.base, src2.base);
        self.emit(imm8);
    }

    pub unsafe fn vpd_operand(&self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(op);
        self.emit_sse_operand_with_adr(dst, src2);
    }

    pub unsafe fn vpd(&self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst, src1, src2, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F, VexW::WIG);
        self.emit(op);
        self.emit_sse_operand_with_src(dst, src2);
    }

    pub unsafe fn vpd_ymm_register_operand(&self, op: u8, dst: XMMRegister, src1: YMMRegister, src2: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            src1.base,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(op);
        self.emit_sse_operand_with_adr(dst, src2);
    }

    pub unsafe fn vpd_ymm_register(&self, op: u8, dst: XMMRegister, src1: YMMRegister, src2: YMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            dst,
            src1.base,
            src2.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(op);
        self.emit_sse_operand_with_src(dst, src2.base);
    }

    pub unsafe fn vpd_2_ymm_registers_operand(&self, op: u8, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst.base,
            src1.base,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(op);
        self.emit_sse_operand_with_adr(dst.base, src2);
    }

    pub unsafe fn vpd_2_ymm_registers(&self, op: u8, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            dst.base,
            src1.base,
            src2.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(op);
        self.emit_sse_operand_with_src(dst.base, src2.base);
    }

    /// F16C Instructions.
    pub unsafe fn vcvtph2ps(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(F16C));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst, XMM0, src, AssemblerVectorLength::LIG, SIMDPrefix::_66, Self::_0_F38, VexW::W0);
        self.emit(0x13);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn vcvtph2ps_ymm_register(&self, dst: YMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(F16C));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            dst.base,
            YMM0.base,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        self.emit(0x13);
        self.emit_sse_operand_with_src(dst.base, src);
    }

    pub unsafe fn vcvtps2ph(&self, dst: XMMRegister, src: YMMRegister, imm8: u8) {
        // DCHECK(is_enabled(F16C));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            src.base,
            XMM0,
            dst,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
        );
        self.emit(0x1D);
        self.emit_sse_operand_with_src(src.base, dst);
        self.emit(imm8);
    }

    pub unsafe fn vcvtps2ph_xmm_register(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        // DCHECK(is_enabled(F16C));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(src, YMM0.base, dst, AssemblerVectorLength::LIG, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0);
        self.emit(0x1D);
        self.emit_sse_operand_with_src(src, dst);
        self.emit(imm8);
    }

    pub unsafe fn vucomiss(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst, XMM0, src, AssemblerVectorLength::LIG, SIMDPrefix::NoPrefix, Self::_0_F, VexW::WIG);
        self.emit(0x2E);
        self.emit_sse_operand_with_src(dst, src);
    }
}

rt::forward!(Assembler as Vucomiss<XMMRegister>: vucomiss(&self, dst: XMMRegister, src: XMMRegister) = Self::vucomiss);

impl Assembler {
    pub unsafe fn vucomiss_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            XMM0,
            src,
            AssemblerVectorLength::LIG,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0x2E);
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Vucomiss<Operand>: vucomiss(&self, dst: XMMRegister, src: Operand) = Self::vucomiss_operand);

impl Assembler {
    pub unsafe fn vpmovmskb(&self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.code());
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(idst, XMM0, src, AssemblerVectorLength::L128, SIMDPrefix::_66, Self::_0_F, VexW::WIG);
        self.emit(0xD7);
        self.emit_sse_operand_with_src(idst, src);
    }

    pub unsafe fn vpmovmskb_ymm_register(&self, dst: Register, src: YMMRegister) {
        let idst = YMMRegister::from_code(dst.code() as i32);
        // DCHECK(is_enabled(AVX2));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(
            idst.base,
            YMM0.base,
            src.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(0xD7);
        self.emit_sse_operand_with_src(idst.base, src.base);
    }

    pub unsafe fn vss(&self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix(dst, src1, src2, AssemblerVectorLength::LIG, SIMDPrefix::F3, Self::_0_F, VexW::WIG);
        self.emit(op);
        self.emit_sse_operand_with_src(dst, src2);
    }

    pub unsafe fn vss_operand(&self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        // DCHECK(is_enabled(AVX));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_operand(
            dst,
            src1,
            src2,
            AssemblerVectorLength::LIG,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        self.emit(op);
        self.emit_sse_operand_with_adr(dst, src2);
    }

    /// Most BMI instructions are similar.
    pub unsafe fn bmi1q(&self, op: u8, reg: Register, vreg: Register, rm: Register) {
        // DCHECK(is_enabled(BMI1));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register(
            reg,
            vreg,
            rm,
            AssemblerVectorLength::LZ,
            SIMDPrefix::NoPrefix,
            Self::_0_F38,
            VexW::W1,
        );
        self.emit(op);
        self.emit_modrm(reg, rm);
    }

    pub unsafe fn bmi1q_operand(&self, op: u8, reg: Register, vreg: Register, rm: Operand) {
        // DCHECK(is_enabled(BMI1));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register_operand(
            reg,
            vreg,
            rm,
            AssemblerVectorLength::LZ,
            SIMDPrefix::NoPrefix,
            Self::_0_F38,
            VexW::W1,
        );
        self.emit(op);
        self.emit_operand(reg, rm);
    }

    pub unsafe fn bmi1l(&self, op: u8, reg: Register, vreg: Register, rm: Register) {
        // DCHECK(is_enabled(BMI1));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register(
            reg,
            vreg,
            rm,
            AssemblerVectorLength::LZ,
            SIMDPrefix::NoPrefix,
            Self::_0_F38,
            VexW::W0,
        );
        self.emit(op);
        self.emit_modrm(reg, rm);
    }

    pub unsafe fn bmi1l_operand(&self, op: u8, reg: Register, vreg: Register, rm: Operand) {
        // DCHECK(is_enabled(BMI1));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register_operand(
            reg,
            vreg,
            rm,
            AssemblerVectorLength::LZ,
            SIMDPrefix::NoPrefix,
            Self::_0_F38,
            VexW::W0,
        );
        self.emit(op);
        self.emit_operand(reg, rm);
    }

    pub unsafe fn tzcntq(&self, dst: Register, src: Register) {
        // DCHECK(is_enabled(BMI1));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBC);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn tzcntq_operand(&self, dst: Register, src: Operand) {
        // DCHECK(is_enabled(BMI1));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBC);
        self.emit_operand(dst, src);
    }

    pub unsafe fn tzcntl(&self, dst: Register, src: Register) {
        // DCHECK(is_enabled(BMI1));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBC);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn tzcntl_operand(&self, dst: Register, src: Operand) {
        // DCHECK(is_enabled(BMI1));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBC);
        self.emit_operand(dst, src);
    }

    pub unsafe fn lzcntq(&self, dst: Register, src: Register) {
        // DCHECK(is_enabled(LZCNT));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBD);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn lzcntq_operand(&self, dst: Register, src: Operand) {
        // DCHECK(is_enabled(LZCNT));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBD);
        self.emit_operand(dst, src);
    }

    pub unsafe fn lzcntl(&self, dst: Register, src: Register) {
        // DCHECK(is_enabled(LZCNT));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBD);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn lzcntl_operand(&self, dst: Register, src: Operand) {
        // DCHECK(is_enabled(LZCNT));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xBD);
        self.emit_operand(dst, src);
    }

    pub unsafe fn popcntq(&self, dst: Register, src: Register) {
        // DCHECK(is_enabled(POPCNT));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xB8);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn popcntq_operand(&self, dst: Register, src: Operand) {
        // DCHECK(is_enabled(POPCNT));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_rex2_or_rex_64_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xB8);
        self.emit_operand(dst, src);
    }

    pub unsafe fn popcntl(&self, dst: Register, src: Register) {
        // DCHECK(is_enabled(POPCNT));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xB8);
        self.emit_modrm(dst, src);
    }

    pub unsafe fn popcntl_operand(&self, dst: Register, src: Operand) {
        // DCHECK(is_enabled(POPCNT));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex2_or_rex_32_register(dst, src, Rex2MapID::Rex2Map1);
        self.emit(0xB8);
        self.emit_operand(dst, src);
    }

    pub unsafe fn bmi2q(&self, pp: SIMDPrefix, op: u8, reg: Register, vreg: Register, rm: Register) {
        // DCHECK(is_enabled(BMI2));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register(reg, vreg, rm, AssemblerVectorLength::LZ, pp, Self::_0_F38, VexW::W1);
        self.emit(op);
        self.emit_modrm(reg, rm);
    }

    pub unsafe fn bmi2q_operand(&self, pp: SIMDPrefix, op: u8, reg: Register, vreg: Register, rm: Operand) {
        // DCHECK(is_enabled(BMI2));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register_operand(reg, vreg, rm, AssemblerVectorLength::LZ, pp, Self::_0_F38, VexW::W1);
        self.emit(op);
        self.emit_operand(reg, rm);
    }

    pub unsafe fn bmi2l(&self, pp: SIMDPrefix, op: u8, reg: Register, vreg: Register, rm: Register) {
        // DCHECK(is_enabled(BMI2));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register(reg, vreg, rm, AssemblerVectorLength::LZ, pp, Self::_0_F38, VexW::W0);
        self.emit(op);
        self.emit_modrm(reg, rm);
    }

    pub unsafe fn bmi2l_operand(&self, pp: SIMDPrefix, op: u8, reg: Register, vreg: Register, rm: Operand) {
        // DCHECK(is_enabled(BMI2));
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register_operand(reg, vreg, rm, AssemblerVectorLength::LZ, pp, Self::_0_F38, VexW::W0);
        self.emit(op);
        self.emit_operand(reg, rm);
    }

    pub unsafe fn rorxq(&self, dst: Register, src: Register, imm8: u8) {
        // DCHECK(is_enabled(BMI2));
        // DCHECK(is_uint8(imm8));
        let vreg = RegisterBase::<Register>::from_code(0); // VEX.vvvv unused
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register(
            dst,
            vreg,
            src,
            AssemblerVectorLength::LZ,
            SIMDPrefix::F2,
            Self::_0_F3_A,
            VexW::W1,
        );
        self.emit(0xF0);
        self.emit_modrm(dst, src);
        self.emit(imm8);
    }

    pub unsafe fn rorxq_operand(&self, dst: Register, src: Operand, imm8: u8) {
        // DCHECK(is_enabled(BMI2));
        // DCHECK(is_uint8(imm8));
        let vreg = RegisterBase::<Register>::from_code(0); // VEX.vvvv unused
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register_operand(
            dst,
            vreg,
            src,
            AssemblerVectorLength::LZ,
            SIMDPrefix::F2,
            Self::_0_F3_A,
            VexW::W1,
        );
        self.emit(0xF0);
        self.emit_operand(dst, src);
        self.emit(imm8);
    }

    pub unsafe fn rorxl(&self, dst: Register, src: Register, imm8: u8) {
        // DCHECK(is_enabled(BMI2));
        // DCHECK(is_uint8(imm8));
        let vreg = RegisterBase::<Register>::from_code(0); // VEX.vvvv unused
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register(
            dst,
            vreg,
            src,
            AssemblerVectorLength::LZ,
            SIMDPrefix::F2,
            Self::_0_F3_A,
            VexW::W0,
        );
        self.emit(0xF0);
        self.emit_modrm(dst, src);
        self.emit(imm8);
    }

    pub unsafe fn rorxl_operand(&self, dst: Register, src: Operand, imm8: u8) {
        // DCHECK(is_enabled(BMI2));
        // DCHECK(is_uint8(imm8));
        let vreg = RegisterBase::<Register>::from_code(0); // VEX.vvvv unused
        EnsureSpace::new(self.p());
        self.emit_vex_prefix_register_operand(
            dst,
            vreg,
            src,
            AssemblerVectorLength::LZ,
            SIMDPrefix::F2,
            Self::_0_F3_A,
            VexW::W0,
        );
        self.emit(0xF0);
        self.emit_operand(dst, src);
        self.emit(imm8);
    }

    pub unsafe fn pause(&self) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit(0x90);
    }

    pub unsafe fn movups(&self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x10);
        self.emit_sse_operand_with_src(dst, src);
    }
}

rt::forward!(Assembler as Movups<XMMRegister, XMMRegister>: movups(&self, dst: XMMRegister, src: XMMRegister) = Self::movups);

impl Assembler {
    pub unsafe fn movups_operand(&self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x10);
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Movups<XMMRegister, Operand>: movups(&self, dst: XMMRegister, src: Operand) = Self::movups_operand);

impl Assembler {
    pub unsafe fn movups_operand_operand(&self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_op(src, dst);
        self.emit(0x0F);
        self.emit(0x11);
        self.emit_sse_operand_with_adr(src, dst);
    }
}

rt::forward!(Assembler as Movups<Operand, XMMRegister>: movups(&self, dst: Operand, src: XMMRegister) = Self::movups_operand_operand);

impl Assembler {
    /// SSE instructions
    pub unsafe fn sse_instr(&self, dst: XMMRegister, src: XMMRegister, escape: u8, opcode: u8) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(escape);
        self.emit(opcode);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn sse_instr_operand(&self, dst: XMMRegister, src: Operand, escape: u8, opcode: u8) {
        EnsureSpace::new(self.p());
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(escape);
        self.emit(opcode);
        self.emit_sse_operand_with_adr(dst, src);
    }

    /// SSE instructions with prefix and SSE2 instructions
    pub unsafe fn sse2_instr(&self, dst: XMMRegister, src: XMMRegister, prefix: u8, escape: u8, opcode: u8) {
        EnsureSpace::new(self.p());
        self.emit(prefix);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(escape);
        self.emit(opcode);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn sse2_instr_operand(&self, dst: XMMRegister, src: Operand, prefix: u8, escape: u8, opcode: u8) {
        EnsureSpace::new(self.p());
        self.emit(prefix);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(escape);
        self.emit(opcode);
        self.emit_sse_operand_with_adr(dst, src);
    }

    /// SSSE3
    pub unsafe fn ssse3_instr(
        &self,
        dst: XMMRegister,
        src: XMMRegister,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        // DCHECK(is_enabled(SSSE3));
        EnsureSpace::new(self.p());
        self.emit(prefix);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(escape1);
        self.emit(escape2);
        self.emit(opcode);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn ssse3_instr_operand(
        &self,
        dst: XMMRegister,
        src: Operand,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        // DCHECK(is_enabled(SSSE3));
        EnsureSpace::new(self.p());
        self.emit(prefix);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(escape1);
        self.emit(escape2);
        self.emit(opcode);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn sse4_instr_register(
        &self,
        dst: XMMRegister,
        src: Register,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
        imm8: i8,
    ) {
        // DCHECK(is_uint8(imm8));
        // DCHECK(is_enabled(SSE4_1));
        EnsureSpace::new(self.p());
        self.emit(prefix);
        self.emit_optional_rex_32_xmm_register_with_base_register(dst, src);
        self.emit(escape1);
        self.emit(escape2);
        self.emit(opcode);
        self.emit_sse_operand_with_src_register(dst, src);
        self.emit(imm8 as u8);
    }

    pub unsafe fn sse4_instr(
        &self,
        dst: XMMRegister,
        src: XMMRegister,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        // DCHECK(is_enabled(SSE4_1));
        EnsureSpace::new(self.p());
        self.emit(prefix);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(escape1);
        self.emit(escape2);
        self.emit(opcode);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn sse4_instr_operand(
        &self,
        dst: XMMRegister,
        src: Operand,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        // DCHECK(is_enabled(SSE4_1));
        EnsureSpace::new(self.p());
        self.emit(prefix);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(escape1);
        self.emit(escape2);
        self.emit(opcode);
        self.emit_sse_operand_with_adr(dst, src);
    }

    /// SSE4
    pub unsafe fn sse4_instr_register_register(
        &self,
        dst: Register,
        src: XMMRegister,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
        imm8: i8,
    ) {
        // DCHECK(is_uint8(imm8));
        // DCHECK(is_enabled(SSE4_1));
        EnsureSpace::new(self.p());
        self.emit(prefix);
        self.emit_optional_rex_32_xmm_register_with_base_register(src, dst);
        self.emit(escape1);
        self.emit(escape2);
        self.emit(opcode);
        self.emit_sse_operand_with_src_register(src, dst);
        self.emit(imm8 as u8);
    }

    pub unsafe fn sse4_instr_operand_operand(
        &self,
        dst: Operand,
        src: XMMRegister,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
        imm8: i8,
    ) {
        // DCHECK(is_uint8(imm8));
        // DCHECK(is_enabled(SSE4_1));
        EnsureSpace::new(self.p());
        self.emit(prefix);
        self.emit_optional_rex_32_xmm_register_with_op(src, dst);
        self.emit(escape1);
        self.emit(escape2);
        self.emit(opcode);
        self.emit_sse_operand_with_adr(src, dst);
        self.emit(imm8 as u8);
    }

    /// SSE4.2
    pub unsafe fn sse4_2_instr(
        &self,
        dst: XMMRegister,
        src: XMMRegister,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        // DCHECK(is_enabled(SSE4_2));
        EnsureSpace::new(self.p());
        self.emit(prefix);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(escape1);
        self.emit(escape2);
        self.emit(opcode);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn sse4_2_instr_operand(
        &self,
        dst: XMMRegister,
        src: Operand,
        prefix: u8,
        escape1: u8,
        escape2: u8,
        opcode: u8,
    ) {
        // DCHECK(is_enabled(SSE4_2));
        EnsureSpace::new(self.p());
        self.emit(prefix);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(escape1);
        self.emit(escape2);
        self.emit(opcode);
        self.emit_sse_operand_with_adr(dst, src);
    }

    /// SSE3
    pub unsafe fn lddqu(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(is_enabled(SSE3));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0xF0);
        self.emit_sse_operand_with_adr(dst, src);
    }

    pub unsafe fn movddup(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(SSE3));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x12);
        self.emit_sse_operand_with_src(dst, src);
    }
}

rt::forward!(Assembler as Movddup<XMMRegister>: movddup(&self, dst: XMMRegister, src: XMMRegister) = Self::movddup);

impl Assembler {
    pub unsafe fn movddup_operand(&self, dst: XMMRegister, src: Operand) {
        // DCHECK(is_enabled(SSE3));
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x12);
        self.emit_sse_operand_with_adr(dst, src);
    }
}

rt::forward!(Assembler as Movddup<Operand>: movddup(&self, dst: XMMRegister, src: Operand) = Self::movddup_operand);

impl Assembler {
    pub unsafe fn movshdup(&self, dst: XMMRegister, src: XMMRegister) {
        // DCHECK(is_enabled(SSE3));
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x16);
        self.emit_sse_operand_with_src(dst, src);
    }

    pub unsafe fn psrldq(&self, dst: XMMRegister, shift: u8) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register(dst);
        self.emit(0x0F);
        self.emit(0x73);
        self.emit_sse_operand(dst);
        self.emit(shift);
    }

    pub unsafe fn pshufhw(&self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x70);
        self.emit_sse_operand_with_src(dst, src);
        self.emit(shuffle);
    }
}

rt::forward!(Assembler as Pshufhw<XMMRegister>: pshufhw(&self, dst: XMMRegister, src: XMMRegister, shuffle: u8) = Self::pshufhw);

impl Assembler {
    pub unsafe fn pshufhw_operand(&self, dst: XMMRegister, src: Operand, shuffle: u8) {
        EnsureSpace::new(self.p());
        self.emit(0xF3);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x70);
        self.emit_sse_operand_with_adr(dst, src);
        self.emit(shuffle);
    }
}

rt::forward!(Assembler as Pshufhw<Operand>: pshufhw(&self, dst: XMMRegister, src: Operand, shuffle: u8) = Self::pshufhw_operand);

impl Assembler {
    pub unsafe fn pshuflw(&self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x70);
        self.emit_sse_operand_with_src(dst, src);
        self.emit(shuffle);
    }
}

rt::forward!(Assembler as Pshuflw<XMMRegister>: pshuflw(&self, dst: XMMRegister, src: XMMRegister, shuffle: u8) = Self::pshuflw);

impl Assembler {
    pub unsafe fn pshuflw_operand(&self, dst: XMMRegister, src: Operand, shuffle: u8) {
        EnsureSpace::new(self.p());
        self.emit(0xF2);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x70);
        self.emit_sse_operand_with_adr(dst, src);
        self.emit(shuffle);
    }
}

rt::forward!(Assembler as Pshuflw<Operand>: pshuflw(&self, dst: XMMRegister, src: Operand, shuffle: u8) = Self::pshuflw_operand);

impl Assembler {
    pub unsafe fn pshufd(&self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_base(dst, src);
        self.emit(0x0F);
        self.emit(0x70);
        self.emit_sse_operand_with_src(dst, src);
        self.emit(shuffle);
    }

    pub unsafe fn pshufd_operand(&self, dst: XMMRegister, src: Operand, shuffle: u8) {
        EnsureSpace::new(self.p());
        self.emit(0x66);
        self.emit_optional_rex_32_xmm_register_with_op(dst, src);
        self.emit(0x0F);
        self.emit(0x70);
        self.emit_sse_operand_with_adr(dst, src);
        self.emit(shuffle);
    }

    pub unsafe fn emit_sse_operand_with_adr(&self, reg: XMMRegister, adr: Operand) {
        let ireg = RegisterBase::<Register>::from_code(reg.code());
        self.emit_operand(ireg, adr);
    }
}

rt::forward!(Assembler as EmitSseOperand<Operand>: emit_sse_operand(&self, reg: XMMRegister, adr: Operand) = Self::emit_sse_operand_with_adr);

impl Assembler {
    pub unsafe fn emit_sse_operand_register(&self, reg: Register, adr: Operand) { self.emit_operand(reg, adr); }

    /// The first argument is the reg field, the second argument is the r/m field.
    pub unsafe fn emit_sse_operand_with_src(&self, dst: XMMRegister, src: XMMRegister) {
        self.emit((0xC0 | (dst.low_bits() << 3) | src.low_bits()) as u8);
    }
}

rt::forward!(Assembler as EmitSseOperand<XMMRegister>: emit_sse_operand(&self, dst: XMMRegister, src: XMMRegister) = Self::emit_sse_operand_with_src);

impl Assembler {
    pub unsafe fn emit_sse_operand_with_src_register(&self, dst: XMMRegister, src: Register) {
        self.emit((0xC0 | (dst.low_bits() << 3) | src.low_bits()) as u8);
    }

    pub unsafe fn emit_sse_operand_register_xmm_register(&self, dst: Register, src: XMMRegister) {
        self.emit((0xC0 | (dst.low_bits() << 3) | src.low_bits()) as u8);
    }

    pub unsafe fn emit_sse_operand(&self, dst: XMMRegister) { self.emit((0xD8 | dst.low_bits()) as u8); }

    pub unsafe fn emit_sse_operand_with_adr_and_cd8_scale(&self, reg: XMMRegister, mut adr: Operand, cd8_scale: u8) {
        if cd8_scale > 0 {
            adr = adr.to_evex_cd8(cd8_scale);
        }
        // The high register bits (for xmm8-31) are carried by the EVEX prefix; the
        // ModR/M reg field only encodes the low 3 bits.
        self.emit_operand_i32(reg.low_bits(), adr);
    }

    pub unsafe fn vinstr_evex(
        &self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        mask: OpMask,
        z: MaskingType,
        feature: CpuFeature,
    ) {
        // DCHECK(is_enabled(feature));
        EnsureSpace::new(self.p());
        self.emit_evex_prefix(dst, src1, src2, AssemblerVectorLength::L128, pp, m, w, mask, z);
        self.emit(op);
        self.emit_sse_operand_with_src(dst, src2);
    }

    pub unsafe fn vinstr_evex_operand(
        &self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        tuple_type: AssemblerTupleType,
        mask: OpMask,
        z: MaskingType,
        feature: CpuFeature,
    ) {
        // DCHECK(is_enabled(feature));
        EnsureSpace::new(self.p());
        self.emit_evex_prefix_operand(dst, src1, src2, AssemblerVectorLength::L128, pp, m, w, mask, z);
        self.emit(op);
        let cd8_scale = Self::tuple_type_to_n(tuple_type, w, /* vlen= */ 16);
        self.emit_sse_operand_with_adr_and_cd8_scale(dst, src2, cd8_scale);
    }

    pub unsafe fn vinstr_evex_ymm_register(
        &self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        mask: OpMask,
        z: MaskingType,
        feature: CpuFeature,
    ) {
        // DCHECK(is_enabled(feature));
        EnsureSpace::new(self.p());
        self.emit_evex_prefix(dst.base, src1.base, src2.base, AssemblerVectorLength::L256, pp, m, w, mask, z);
        self.emit(op);
        self.emit_sse_operand_with_src(dst.base, src2.base);
    }

    pub unsafe fn vinstr_evex_ymm_register_operand(
        &self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        tuple_type: AssemblerTupleType,
        mask: OpMask,
        z: MaskingType,
        feature: CpuFeature,
    ) {
        // DCHECK(is_enabled(feature));
        EnsureSpace::new(self.p());
        self.emit_evex_prefix_operand(dst.base, src1.base, src2, AssemblerVectorLength::L256, pp, m, w, mask, z);
        self.emit(op);
        let cd8_scale = Self::tuple_type_to_n(tuple_type, w, /* vlen= */ 32);
        self.emit_sse_operand_with_adr_and_cd8_scale(dst.base, src2, cd8_scale);
    }

    /// vpsraq — imm8 (opcode 0x72 /4; dst goes in EVEX.vvvv)
    pub unsafe fn vpsraq_u8(&self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        // Opcode 0x72 /4: reg field carries the /4 extension (xmm4); the shift dst is
        // encoded in EVEX.vvvv, the source in ModR/M.rm.
        self.vinstr_evex(
            0x72,
            XMM4,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W1,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
        self.emit(imm8);
    }

    pub unsafe fn vpsraq_ymm_register(&self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        self.vinstr_evex_ymm_register(
            0x72,
            YMM4,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W1,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
        self.emit(imm8);
    }

    pub unsafe fn vpsraq_operand(&self, dst: XMMRegister, src: Operand, imm8: u8) {
        self.vinstr_evex_operand(
            0x72,
            XMM4,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W1,
            AssemblerTupleType::Full,
            OpMask::_0,
            MaskingType::Merging,
            CpuFeature::AVX10_1,
        );
        self.emit(imm8);
    }

    /// Writes a single word of data in the code stream.
    /// Used for inline tables, e.g., jump-tables.
    pub unsafe fn db(&self, data: u8) {
        EnsureSpace::new(self.p());
        self.emit(data);
    }

    pub unsafe fn dd(&self, data: u32, rmode: RelocInfoMode) {
        EnsureSpace::new(self.p());
        if !RelocInfo::is_no_info(rmode) {
            self.record_reloc_info(rmode, 0);
        }
        self.emitl(data);
    }

    pub unsafe fn dq_usize(&self, data: usize, rmode: RelocInfoMode) {
        EnsureSpace::new(self.p());
        if !RelocInfo::is_no_info(rmode) {
            self.record_reloc_info(rmode, 0);
        }
        self.emitq(data);
    }

    pub unsafe fn dq(&self, label: Ptr<Label>) {
        EnsureSpace::new(self.p());
        if label.is_bound() {
            self.internal_reference_positions.push_back_move::<128>(Ptr::to(&mut self.pc_offset()));
            self.emit_immediate64(Immediate64::new_usize(
                (self.buffer_start.raw() as usize).wrapping_add(label.pos() as usize),
                RelocInfoMode::INTERNAL_REFERENCE,
            ));
        } else {
            self.record_reloc_info(RelocInfoMode::INTERNAL_REFERENCE, 0);
            self.emitl(0); // Zero for the first 32bit marks it as 64bit absolute address.
            if label.is_linked() {
                self.emitl(label.pos() as u32);
                label.link_to(self.pc_offset().wrapping_sub(size_of::<i32>() as i32), LabelDistance::Far);
            } else {
                rt::dcheck!(label.is_unused());
                let current = self.pc_offset();
                self.emitl(current as u32);
                label.link_to(current, LabelDistance::Far);
            }
        }
    }

    pub unsafe fn write_builtin_jump_table_entry(&self, label: Ptr<Label>, table_pos: i32) {
        EnsureSpace::new(self.p());
        check!(label.is_bound(), c"label->is_bound()");
        let value = label.pos().wrapping_sub(table_pos);
        self.emitl(value as u32);
    }

    pub unsafe fn write_builtin_jump_table_infos(&self) -> i32 {
        if self.builtin_jump_table_info_writer.entry_count() == 0 {
            return 0;
        }
        check!(false, c"V8_JUMP_TABLE_INFO_BOOL");
        let offset = self.pc_offset();
        self.builtin_jump_table_info_writer.emit(self.p());
        let size = self.pc_offset().wrapping_sub(offset);
        rt::dcheck!(size as i128 == self.builtin_jump_table_info_writer.size_in_bytes() as i128);
        size
    }

    // Relocation information implementations.

    /// record reloc info for current pc
    pub unsafe fn record_reloc_info(&self, rmode: RelocInfoMode, data: isize) {
        if !self.should_record_reloc_info(rmode) {
            return;
        }
        let mut rinfo = RelocInfo::with_data(self.pc.raw() as usize, rmode, data, NULL_ADDRESS);
        self.reloc_info_writer.write(rinfo.p());
    }
}

pub static APPLY_MASK: rt::Const<i32> = rt::Const::new(
    (1 << RelocInfoMode::CODE_TARGET as i32)
        | (1 << RelocInfoMode::NEAR_BUILTIN_ENTRY as i32)
        | (1 << RelocInfoMode::INTERNAL_REFERENCE as i32)
        | (1 << RelocInfoMode::WASM_CALL as i32)
        | (1 << RelocInfoMode::WASM_STUB_CALL as i32),
);

impl RelocInfo {
    /// Is the pointer this relocation info refers to coded like a plain pointer
    /// or is it strange in some way (e.g. relative or patched into a series of
    /// instructions).
    pub unsafe fn is_coded_specially(&self) -> bool {
        // The deserializer needs to know whether a pointer is specially coded.  Being
        // specially coded on x64 means that it is a relative 32 bit address, as used
        // by branch instructions.
        (1i32.wrapping_shl(self.rmode as u32) & *APPLY_MASK.p()) != 0
    }

    /// If true, the pointer this relocation info refers to is an entry in the
    /// constant pool, otherwise the pointer is embedded in the instruction stream.
    pub unsafe fn is_in_constant_pool(&self) -> bool { false }
}

impl Assembler {
    pub unsafe fn poppq(&self, dst: Register) { unreachable!() }

    /// APX instructions
    pub unsafe fn pushpq(&self, src: Register) { unreachable!() }

    pub unsafe fn push2q(&self, src1: Register, src2: Register) { unreachable!() }

    pub unsafe fn push2pq(&self, src1: Register, src2: Register) { unreachable!() }

    pub unsafe fn pop2q(&self, dst1: Register, dst2: Register) { unreachable!() }

    pub unsafe fn pop2pq(&self, dst1: Register, dst2: Register) { unreachable!() }

    /// Emit machine code for conditional instructions in APX
    pub unsafe fn ccmp_ctest_op(&self, op: u8, dst: Register, rm: Register, dcc: OszcFlags, scc: Condition, size: i32) {
        unreachable!()
    }

    pub unsafe fn ccmp_ctest_op_operand(
        &self,
        op: u8,
        dst: Register,
        rm: Operand,
        dcc: OszcFlags,
        scc: Condition,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn immediate_ccmp_op(
        &self,
        subcode: u8,
        dst: Operand,
        src: Immediate,
        dcc: OszcFlags,
        scc: Condition,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn immediate_ccmp_op_register(
        &self,
        subcode: u8,
        dst: Register,
        src: Immediate,
        dcc: OszcFlags,
        scc: Condition,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn immediate_ctest_op(
        &self,
        subcode: u8,
        dst: Operand,
        src: Immediate,
        dcc: OszcFlags,
        scc: Condition,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn immediate_ctest_op_register(
        &self,
        subcode: u8,
        dst: Register,
        src: Immediate,
        dcc: OszcFlags,
        scc: Condition,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn setzucc(&self, cc: Condition, reg: Register) { unreachable!() }

    pub unsafe fn jmpabs(&self, target: Immediate64) { unreachable!() }

    /// CMOVcc
    pub unsafe fn emit_cmov(&self, cc: Condition, ndd: Register, reg: Register, rm: Register, size: i32) {
        unreachable!()
    }

    pub unsafe fn emit_cmov_operand(&self, cc: Condition, ndd: Register, reg: Register, rm: Operand, size: i32) {
        unreachable!()
    }

    /// CFCMOVcc
    pub unsafe fn emit_cfcmov(&self, cc: Condition, reg: Register, rm: Register, size: i32) { unreachable!() }

    pub unsafe fn emit_cfcmov_operand(&self, cc: Condition, reg: Register, rm: Operand, size: i32) { unreachable!() }

    pub unsafe fn emit_cfcmov_operand_operand(&self, cc: Condition, rm: Operand, reg: Register, size: i32) {
        unreachable!()
    }

    pub unsafe fn emit_cfcmov_register(&self, cc: Condition, ndd: Register, reg: Register, rm: Register, size: i32) {
        unreachable!()
    }

    pub unsafe fn emit_cfcmov_operand_register(
        &self,
        cc: Condition,
        ndd: Register,
        reg: Register,
        rm: Operand,
        size: i32,
    ) {
        unreachable!()
    }

    /// Emit NDD version machine code for one of the operations ADD, SUB, AND, OR
    /// XOR and IMUL. The encodings of these operations are all similar, differing
    /// just in the opcode or in the reg field of the ModR/M byte.
    /// Operate on operands/registers with pointer size, 32-bit or 64-bit size.
    pub unsafe fn ndd_arithmetic_op(&self, opcode: u8, dst: Register, reg: Register, rm_reg: Register, size: i32) {
        unreachable!()
    }

    pub unsafe fn ndd_arithmetic_op_operand(&self, opcode: u8, dst: Register, reg: Register, op: Operand, size: i32) {
        unreachable!()
    }

    /// Operate on operands/registers with pointer size, 32-bit or 64-bit size.
    pub unsafe fn ndd_immediate_arithmetic_op(
        &self,
        subcode: u8,
        dst: Register,
        src1: Register,
        src2: Immediate,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn ndd_immediate_arithmetic_op_operand(
        &self,
        subcode: u8,
        dst: Register,
        src1: Operand,
        src2: Immediate,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn emit_not_register(&self, dst: Register, src: Register, size: i32) { unreachable!() }

    pub unsafe fn emit_not_operand_register(&self, dst: Register, src: Operand, size: i32) { unreachable!() }

    /// APX NDD neg
    pub unsafe fn negl_with_src(&self, dst: Register, src: Register) { unreachable!() }

    pub unsafe fn negl_with_src_operand(&self, dst: Register, src: Operand) { unreachable!() }

    pub unsafe fn negq_with_src(&self, dst: Register, src: Register) { unreachable!() }

    pub unsafe fn negq_with_src_operand(&self, dst: Register, src: Operand) { unreachable!() }

    /// Emit NDD version machine code for a shift operation.
    pub unsafe fn shift_register_immediate(
        &self,
        dst: Register,
        src: Register,
        shift_amount: Immediate,
        subcode: i32,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn shift_operand_register_immediate(
        &self,
        dst: Register,
        src: Operand,
        shift_amount: Immediate,
        subcode: i32,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn shift_register(&self, dst: Register, src: Register, subcode: i32, size: i32) { unreachable!() }

    pub unsafe fn shift_operand_register(&self, dst: Register, src: Operand, subcode: i32, size: i32) { unreachable!() }
}
