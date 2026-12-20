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
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::deque::{DequeIteratorI32Ref, deque};
use crate::lib::map::{MapI32I32PairAllocator, MapI32Vector, MapJumpInfo, MultimapI32, __map_iterator, eq, ne};
use crate::lib::memory::UniquePtrAssemblerBuffer;
use crate::lib::tree::{
    TreeIteratorI32Usize, TreeIteratorI32Vector, TreeIteratorJumpInfo, TreeNodeI32Usize, TreeNodeI32Vector,
    TreeNodeJumpInfo,
};
use crate::lib::utility::{make_pair, pair};
use crate::lib::variant::variant_2;
use crate::lib::vector::{VectorI32Allocator, VectorJumpInfo};
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::cpu::cpu::CPU;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::memory::{
    read_unaligned_value, read_unaligned_value_2, read_unaligned_value_3, write_unaligned_value,
    write_unaligned_value_2,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::{
    AssemblerBase, AssemblerBuffer, AssemblerBufferVtable, AssemblerOptions, BufferGrowthStrategy,
    CPU_FEATURES_SUPPORTED, HeapNumberRequest, JumpInfo, JumpOptimizationInfo, SUPPORTS_CETSS, SUPPORTS_SIMD_128,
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
use crate::src::codegen::x64::register_x64::{
    RAX, RBP, RBX, RCX, RDX, RSP, Register, XMM0, XMM4, XMMRegister, YMM0, YMM4, YMMRegister,
};
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{INT32_SIZE, INT64_SIZE, SYSTEM_POINTER_SIZE, TAGGED_SIZE, WasmCodePointer};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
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
    overflow = 0,
    no_overflow = 1,
    below = 2,
    above_equal = 3,
    equal = 4,
    not_equal = 5,
    below_equal = 6,
    above = 7,
    negative = 8,
    positive = 9,
    parity_even = 10,
    parity_odd = 11,
    less = 12,
    greater_equal = 13,
    less_equal = 14,
    greater = 15,
}

impl Condition {
    /// aliases
    pub const carry: Self = Self::below;

    pub const not_carry: Self = Self::above_equal;

    pub const zero: Self = Self::equal;

    pub const not_zero: Self = Self::not_equal;

    pub const sign: Self = Self::negative;

    pub const not_sign: Self = Self::positive;

    /// Unified cross-platform condition names/aliases.
    pub const Equal: Self = Self::equal;

    pub const NotEqual: Self = Self::not_equal;

    pub const LessThan: Self = Self::less;

    pub const GreaterThan: Self = Self::greater;

    pub const LessThanEqual: Self = Self::less_equal;

    pub const GreaterThanEqual: Self = Self::greater_equal;

    pub const UnsignedLessThan: Self = Self::below;

    pub const UnsignedGreaterThan: Self = Self::above;

    pub const UnsignedLessThanEqual: Self = Self::below_equal;

    pub const UnsignedGreaterThanEqual: Self = Self::above_equal;

    pub const Overflow: Self = Self::overflow;

    pub const NoOverflow: Self = Self::no_overflow;

    pub const Zero: Self = Self::equal;

    pub const NotZero: Self = Self::not_equal;
}

impl Condition {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn condition(number: i32) -> Self {
        if !matches!(number, 0..=15) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Returns the equivalent of !cc.
#[inline]
pub unsafe fn negate_condition(cc: Condition) -> Condition { Condition::condition(cc as i32 ^ 1) }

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
    pub const fn rounding_mode(number: u32) -> Self {
        if !matches!(number, 0..=3) {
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
    pub unsafe fn from_smi(value: TaggedSmi) -> Self {
        Self { value: value.base.ptr() as i32, rmode: RelocInfoMode::NO_INFO }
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
    times_1 = 0,
    times_2 = 1,
    times_4 = 2,
    times_8 = 3,
}

impl ScaleFactor {
    pub const times_int_size: Self = Self::times_4;

    pub const times_half_system_pointer_size: Self = Self::times_4;

    pub const times_system_pointer_size: Self = Self::times_8;

    pub const times_tagged_size: Self = Self::times_4;

    pub const times_external_pointer_size: Self = Self::times_4;
}

impl ScaleFactor {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn scale_factor(number: i8) -> Self {
        if !matches!(number, 0..=3) {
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
    pub unsafe fn label_value(&self) -> *mut LabelOperand { &raw const self.memory as *mut LabelOperand }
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
    pub label: *mut Label,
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
    pub unsafe fn construct(this: *mut Self, base: Register, disp: i32) {
        (*this).memory = MemoryOperand { is_label_operand: false, rex: 0, buf: [0; 6], len: 1 };
        // rsp/r12(/r20/r28 in APX_F) as base register always requires a SIB byte.
        if base.low_bits() == 4 {
            Self::set_sib(this, ScaleFactor::times_1, RSP, base);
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
    pub unsafe fn construct_with_index(
        this: *mut Self,
        base: Register,
        index: Register,
        scale: ScaleFactor,
        disp: i32,
    ) {
        (*this).memory = MemoryOperand { is_label_operand: false, rex: 0, buf: [0; 6], len: 1 };
        Self::set_sib(this, scale, index, base);
        if disp == 0 && base.low_bits() != 5 {
            // This call to set_modrm doesn't overwrite the REX.B (or REX.X) bits
            // possibly set by set_sib.
            Self::set_modrm(this, 0, RSP);
        } else if is_int8(disp as isize) {
            Self::set_modrm(this, 1, RSP);
            Self::set_disp8(this, disp);
        } else {
            Self::set_modrm(this, 2, RSP);
            Self::set_disp32(this, disp);
        }
    }

    /// [index*scale + disp/r]
    #[inline(always)]
    pub unsafe fn construct_with_scale(this: *mut Self, index: Register, scale: ScaleFactor, disp: i32) {
        (*this).memory = MemoryOperand { is_label_operand: false, rex: 0, buf: [0; 6], len: 1 };
        // The encoding generated by this constructor is longer than the
        // {register, displacement} constructor above. Hence only use this if the
        // scale factor is >1.
        // We could dynamically check this and do what the other constructor does,
        // but that adds unnecessary checks to a very commonly used constructor in
        // the Assembler, which should be as fast as possible.
        Self::set_modrm(this, 0, RSP);
        Self::set_sib(this, scale, index, RBP);
        Self::set_disp32(this, disp);
    }

    /// [rip + disp/r]
    #[inline(always)]
    pub unsafe fn new(label: *mut Label, addend: i32) -> Self {
        let mut this = Self { memory: MemoryOperand { is_label_operand: false, rex: 0, buf: [0; 6], len: 1 } };
        *this.label_value() =
            LabelOperand { is_label_operand: true, rex: 0, addend: 0, label: std::ptr::null_mut::<Label>() };
        (*this.label_value()).label = label;
        (*this.label_value()).addend = addend as i8;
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
    pub unsafe fn memory(this: *const Self) -> *const MemoryOperand { &raw const (*this).memory }

    #[inline(always)]
    pub unsafe fn label(this: *const Self) -> *const LabelOperand { (*this).label_value() }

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
        let mod_ = (((*this).memory.buf[0] & 0xc0) as i32 >> 6) as u8;
        if mod_ == 0 || mod_ == 3 {
            return *this;
        }
        // Read the current (unscaled) displacement. mod==01 stores a raw disp8 in
        // the last byte; mod==10 stores a disp32 in the last four bytes.
        let is_disp8 = mod_ == 1;
        let disp: i32 = if is_disp8 {
            let disp8: i8 = ((&raw const (*this).memory.buf as *const u8).add((*this).memory.len).sub(1) as *const i8)
                .read_unaligned();
            disp8 as i32
        } else {
            ((&raw const (*this).memory.buf as *const u8).add((*this).memory.len).sub(4) as *const i32).read_unaligned()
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
                let mut new_operand = *this;
                new_operand.memory.buf[0] = (new_operand.memory.buf[0] & 0x3f) | (2 << 6);
                new_operand.memory.len = new_operand.memory.len.wrapping_sub(1);
                Self::set_disp32(&raw mut new_operand, disp);
                return new_operand;
            }
            // Already an (unscaled) disp32 — nothing to do.
            return *this;
        }
        // disp is a multiple of N; the compressed byte is disp/N. If it doesn't fit
        // in an int8, keep the (unscaled) disp32 form.
        let cdisp8 = disp / cd8_scale as i32;
        if !is_int8(cdisp8 as isize) {
            return *this;
        }
        // Emit disp8*N: set mod=10 -> mod=01 and store disp/N in a single byte,
        // shrinking a disp32 by dropping its trailing 3 bytes.
        let mut new_operand = *this;
        new_operand.memory.buf[0] = (new_operand.memory.buf[0] & 0x3f) | (1 << 6);
        if !is_disp8 {
            new_operand.memory.len = new_operand.memory.len.wrapping_sub(3);
        }
        *(&raw mut new_operand.memory.buf as *mut u8).add(new_operand.memory.len.wrapping_sub(1)) = cdisp8 as u8;
        new_operand
    }

    #[inline(always)]
    pub unsafe fn set_modrm(this: *mut Self, mod_: i32, rm_reg: Register) {
        (*this).memory.buf[0] = ((mod_ << 6) | rm_reg.low_bits()) as u8;
        // Set REX.B to the high bit of rm.code().
        (*this).memory.rex |= rm_reg.high_bit() as u8;
    }

    #[inline(always)]
    pub unsafe fn set_sib(this: *mut Self, scale: ScaleFactor, index: Register, base: Register) {
        // Use SIB with no index register only for base rsp or r12(plus r20 or r28
        // if APX_F is enabled). Otherwise we would skip the SIB byte entirely.
        (*this).memory.buf[1] = (((scale as i32) << 6) | (index.low_bits() << 3) | base.low_bits()) as u8;
        (*this).memory.rex |= ((index.high_bit() << 1) | base.high_bit()) as u8;
        (*this).memory.len = 2;
    }

    #[inline(always)]
    pub unsafe fn set_disp8(this: *mut Self, disp: i32) {
        *(&raw mut (*this).memory.buf as *mut u8).add((*this).memory.len) = disp as u8;
        (*this).memory.len = (*this).memory.len.wrapping_add(size_of::<i8>());
    }

    #[inline(always)]
    pub unsafe fn set_disp32(this: *mut Self, disp: i32) {
        let p = (&raw mut (*this).memory.buf as *mut u8).add((*this).memory.len) as usize;
        write_unaligned_value::<i32>(p, disp);
        (*this).memory.len = (*this).memory.len.wrapping_add(size_of::<i32>());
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
    pub unsafe fn construct(this: *mut Self, base: Register, index: Register, scale: ScaleFactor, disp: i32) {
        Operand::construct_with_index(this as *mut Operand, base, index, scale, disp);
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
    pub assm: *mut Assembler,
    /// Values, pc offsets of entries.
    pub entries: MultimapI32,
}

impl ConstPool {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultimapI32::destroy_2(&raw mut (*this).entries); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, assm: *mut Assembler) {
        (*this).assm = assm;
        MultimapI32::construct(&raw mut (*this).entries);
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { MultimapI32::empty(&raw const (*this).entries) }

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
        this: *mut Self,
        p1: *const variant_2<*mut Zone, *mut AccountingAllocator>,
        options: *const AssemblerOptions,
        mut buffer: UniquePtrAssemblerBuffer,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Self::construct(this, options, UniquePtrAssemblerBuffer::new_move(&raw mut buffer));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        JumpTableInfoWriter::destroy(&raw mut (*this).builtin_jump_table_info_writer);
        ConstPool::destroy(&raw mut (*this).constpool);
        deque::<i32>::destroy::<128, 128>(&raw mut (*this).internal_reference_positions);
        AssemblerBase::destroy(this as *mut AssemblerBase);
    }

    /// get_code emits any pending (non-emitted) code and fills the descriptor desc.
    pub const NO_HANDLER_TABLE: i32 = 0;
}

pub static NO_SAFEPOINT_TABLE: rt::Const<*mut SafepointTableBuilderBase> =
    rt::Const::new(std::ptr::null_mut::<SafepointTableBuilderBase>());

impl Assembler {
    /// Distance between the address of the code target in the call instruction
    /// and the return address pushed on the stack.
    pub const CALL_TARGET_ADDRESS_OFFSET: i32 = 4;

    /// Convenience wrapper for code without safepoint or handler tables.
    #[inline]
    pub unsafe fn get_code(this: *mut Self, isolate: *mut LocalIsolate, desc: *mut CodeDesc) {
        Self::get_code_with_safepoint_table_builder(
            this,
            isolate,
            desc,
            *NO_SAFEPOINT_TABLE.p(),
            Self::NO_HANDLER_TABLE,
        );
    }

    /// Number of bytes taken up by the branch target in the code.
    /// 32-bit displacement.
    pub const SPECIAL_TARGET_SIZE: i32 = 4;

    #[inline]
    pub unsafe fn adcq<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitAdc<Ps1>,
    {
        <Self as EmitAdc<Ps1>>::emit_adc(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn addl<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAdd<Ps0, Ps1>,
    {
        <Self as EmitAdd<Ps0, Ps1>>::emit_add(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn addq<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAdd<Ps0, Ps1>,
    {
        <Self as EmitAdd<Ps0, Ps1>>::emit_add(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn aligned_cmpl<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAlignedCmp<Ps0, Ps1>,
    {
        <Self as EmitAlignedCmp<Ps0, Ps1>>::emit_aligned_cmp(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn aligned_cmpq<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAlignedCmp<Ps0, Ps1>,
    {
        <Self as EmitAlignedCmp<Ps0, Ps1>>::emit_aligned_cmp(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn aligned_testl<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAlignedTest<Ps0, Ps1>,
    {
        <Self as EmitAlignedTest<Ps0, Ps1>>::emit_aligned_test(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn aligned_testq<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAlignedTest<Ps0, Ps1>,
    {
        <Self as EmitAlignedTest<Ps0, Ps1>>::emit_aligned_test(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn andl<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAnd_2<Ps0, Ps1>,
    {
        <Self as EmitAnd_2<Ps0, Ps1>>::emit_and(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn andl_register<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitAnd<Ps1>,
    {
        <Self as EmitAnd<Ps1>>::emit_and(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn andq<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitAnd_2<Ps0, Ps1>,
    {
        <Self as EmitAnd_2<Ps0, Ps1>>::emit_and(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn andq_register<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitAnd<Ps1>,
    {
        <Self as EmitAnd<Ps1>>::emit_and(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn cmp_tagged<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitCmp<Ps0, Ps1>,
    {
        <Self as EmitCmp<Ps0, Ps1>>::emit_cmp(this, ps, ps_2, TAGGED_SIZE);
    }

    #[inline]
    pub unsafe fn cmpl<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitCmp<Ps0, Ps1>,
    {
        <Self as EmitCmp<Ps0, Ps1>>::emit_cmp(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn cmpq<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitCmp<Ps0, Ps1>,
    {
        <Self as EmitCmp<Ps0, Ps1>>::emit_cmp(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn decl<Ps0: Copy>(this: *mut Self, ps: Ps0)
    where
        Self: EmitDec<Ps0>,
    {
        <Self as EmitDec<Ps0>>::emit_dec(this, ps, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn incl<Ps0: Copy>(this: *mut Self, ps: Ps0)
    where
        Self: EmitInc<Ps0>,
    {
        <Self as EmitInc<Ps0>>::emit_inc(this, ps, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn incq<Ps0: Copy>(this: *mut Self, ps: Ps0)
    where
        Self: EmitInc<Ps0>,
    {
        <Self as EmitInc<Ps0>>::emit_inc(this, ps, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn mov_tagged<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitMov<Register, Ps1>,
    {
        <Self as EmitMov<Register, Ps1>>::emit_mov(this, ps, ps_2, TAGGED_SIZE);
    }

    #[inline]
    pub unsafe fn movl<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitMov<Ps0, Ps1>,
    {
        <Self as EmitMov<Ps0, Ps1>>::emit_mov(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn movq<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitMov<Ps0, Ps1>,
    {
        <Self as EmitMov<Ps0, Ps1>>::emit_mov(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn movzxbl<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitMovzxb<Ps1>,
    {
        <Self as EmitMovzxb<Ps1>>::emit_movzxb(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn movzxwq<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitMovzxw<Ps1>,
    {
        <Self as EmitMovzxw<Ps1>>::emit_movzxw(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn notq<Ps0: Copy>(this: *mut Self, ps: Ps0)
    where
        Self: EmitNot<Ps0>,
    {
        <Self as EmitNot<Ps0>>::emit_not(this, ps, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn orl<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitOr<Ps0, Ps1>,
    {
        <Self as EmitOr<Ps0, Ps1>>::emit_or(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn orl_register<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitOr<Register, Ps1>,
    {
        <Self as EmitOr<Register, Ps1>>::emit_or(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn orq_register<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitOr<Register, Ps1>,
    {
        <Self as EmitOr<Register, Ps1>>::emit_or(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn sbbq<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitSbb<Ps1>,
    {
        <Self as EmitSbb<Ps1>>::emit_sbb(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn subl<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitSub<Ps0, Ps1>,
    {
        <Self as EmitSub<Ps0, Ps1>>::emit_sub(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn subq_ps<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitSub<Ps0, Ps1>,
    {
        <Self as EmitSub<Ps0, Ps1>>::emit_sub(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn testl<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitTest<Ps0, Ps1>,
    {
        <Self as EmitTest<Ps0, Ps1>>::emit_test(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn testl_2<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitTest<Ps0, Ps1>,
    {
        <Self as EmitTest<Ps0, Ps1>>::emit_test(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn testq<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitTest<Ps0, Ps1>,
    {
        <Self as EmitTest<Ps0, Ps1>>::emit_test(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn testq_register<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitTest<Register, Ps1>,
    {
        <Self as EmitTest<Register, Ps1>>::emit_test(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn xchgq<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitXchg<Ps1>,
    {
        <Self as EmitXchg<Ps1>>::emit_xchg(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn xorl<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitXor_2<Ps0, Ps1>,
    {
        <Self as EmitXor_2<Ps0, Ps1>>::emit_xor(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn xorl_register<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitXor<Ps1>,
    {
        <Self as EmitXor<Ps1>>::emit_xor(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn xorq<Ps0: Copy, Ps1: Copy>(this: *mut Self, ps: Ps0, ps_2: Ps1)
    where
        Self: EmitXor_2<Ps0, Ps1>,
    {
        <Self as EmitXor_2<Ps0, Ps1>>::emit_xor(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn xorq_register<Ps1: Copy>(this: *mut Self, ps: Register, ps_2: Ps1)
    where
        Self: EmitXor<Ps1>,
    {
        <Self as EmitXor<Ps1>>::emit_xor(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn vsd<Op: Copy>(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Op)
    where
        Self: Vinstr<Op>,
    {
        <Self as Vinstr<Op>>::vinstr(this, op, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpbroadcastb_xmm_register<Op: Copy>(this: *mut Self, dst: XMMRegister, src: Op)
    where
        Self: Vinstr<Op>,
    {
        <Self as Vinstr<Op>>::vinstr(
            this,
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
    pub unsafe fn vpbroadcastb<Op: Copy>(this: *mut Self, dst: YMMRegister, src: Op)
    where
        Self: Vinstr_2<Op>,
    {
        <Self as Vinstr_2<Op>>::vinstr(
            this,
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
    pub unsafe fn vpbroadcastd_xmm_register<Op: Copy>(this: *mut Self, dst: XMMRegister, src: Op)
    where
        Self: Vinstr<Op>,
    {
        <Self as Vinstr<Op>>::vinstr(
            this,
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
    pub unsafe fn vpbroadcastd<Op: Copy>(this: *mut Self, dst: YMMRegister, src: Op)
    where
        Self: Vinstr_2<Op>,
    {
        <Self as Vinstr_2<Op>>::vinstr(
            this,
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
    pub unsafe fn vpbroadcastq<Op: Copy>(this: *mut Self, dst: XMMRegister, src: Op)
    where
        Self: Vinstr<Op>,
    {
        <Self as Vinstr<Op>>::vinstr(
            this,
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
    pub unsafe fn vpbroadcastq_ymm_register<Op: Copy>(this: *mut Self, dst: YMMRegister, src: Op)
    where
        Self: Vinstr_2<Op>,
    {
        <Self as Vinstr_2<Op>>::vinstr(
            this,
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
    pub unsafe fn vpbroadcastw_xmm_register<Op: Copy>(this: *mut Self, dst: XMMRegister, src: Op)
    where
        Self: Vinstr<Op>,
    {
        <Self as Vinstr<Op>>::vinstr(
            this,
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
    pub unsafe fn vpbroadcastw<Op: Copy>(this: *mut Self, dst: YMMRegister, src: Op)
    where
        Self: Vinstr_2<Op>,
    {
        <Self as Vinstr_2<Op>>::vinstr(
            this,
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
    pub unsafe fn emit_ptr<T: Copy>(pc: *mut u8, t: T) -> *mut u8 {
        write_unaligned_value::<T>(pc as usize, t);
        pc.add(size_of::<T>())
    }

    #[inline]
    pub unsafe fn emit_rex_p1<P1: Copy>(this: *mut Self, p1: P1, size: i32)
    where
        Self: EmitRex64_2<P1> + EmitOptionalRex32_2<P1>,
    {
        if size == INT64_SIZE {
            <Self as EmitRex64_2<P1>>::emit_rex_64(this, p1);
        } else {
            <Self as EmitOptionalRex32_2<P1>>::emit_optional_rex_32(this, p1);
        }
    }

    #[inline]
    pub unsafe fn emit_rex_register<P2: Copy>(this: *mut Self, p1: Register, p2: P2, size: i32)
    where
        Self: EmitRex64<P2> + EmitOptionalRex32<P2>,
    {
        if size == INT64_SIZE {
            <Self as EmitRex64<P2>>::emit_rex_64(this, p1, p2);
        } else {
            <Self as EmitOptionalRex32<P2>>::emit_optional_rex_32(this, p1, p2);
        }
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_p1<P1: Copy>(this: *mut Self, p1: P1, size: i32, m: Rex2MapID)
    where
        Self: EmitRex64_2<P1> + EmitOptionalRex32_2<P1>,
    {
        Self::emit_rex_p1::<P1>(this, p1, size);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_register<P2: Copy>(this: *mut Self, p1: Register, p2: P2, size: i32, m: Rex2MapID)
    where
        Self: EmitRex64<P2> + EmitOptionalRex32<P2>,
    {
        Self::emit_rex_register::<P2>(this, p1, p2, size);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_64_p1<P1: Copy>(this: *mut Self, p1: P1, m: Rex2MapID)
    where
        Self: EmitRex64_2<P1>,
    {
        <Self as EmitRex64_2<P1>>::emit_rex_64(this, p1);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_64_register<P2: Copy>(this: *mut Self, p1: Register, p2: P2, m: Rex2MapID)
    where
        Self: EmitRex64<P2>,
    {
        <Self as EmitRex64<P2>>::emit_rex_64(this, p1, p2);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_32_p2<P2: Copy>(this: *mut Self, p1: Register, p2: P2, m: Rex2MapID)
    where
        Self: EmitRex32<P2>,
    {
        <Self as EmitRex32<P2>>::emit_rex_32(this, p1, p2);
        Self::emit_legacy_map_escape(this, m);
    }

    /// As emit_rex2_or_rex_32, but the REX prefix is omitted entirely when it
    /// would be all-zero. Only the REX fallback is optional: a REX2 prefix is
    /// always emitted when an operand needs one.
    #[inline]
    pub unsafe fn emit_optional_rex2_or_rex_32<P1: Copy>(this: *mut Self, p1: P1, m: Rex2MapID)
    where
        Self: EmitOptionalRex32_2<P1>,
    {
        <Self as EmitOptionalRex32_2<P1>>::emit_optional_rex_32(this, p1);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_optional_rex2_or_rex_32_register<P2: Copy>(this: *mut Self, p1: Register, p2: P2, m: Rex2MapID)
    where
        Self: EmitOptionalRex32<P2>,
    {
        <Self as EmitOptionalRex32<P2>>::emit_optional_rex_32(this, p1, p2);
        Self::emit_legacy_map_escape(this, m);
    }

    pub unsafe fn fma_instr<Op: Copy>(
        this: *mut Self,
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
        EnsureSpace::new(this);
        <Self as EmitVexPrefix<Op>>::emit_vex_prefix(this, dst, src1, src2, l, pp, m, w);
        Self::emit(this, op);
        <Self as EmitSseOperand<Op>>::emit_sse_operand(this, dst, src2);
    }

    pub unsafe fn vinstr_ymm_register_xmm_register<Op: Copy>(
        this: *mut Self,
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
        EnsureSpace::new(this);
        <Self as EmitVexPrefix<Op>>::emit_vex_prefix(this, dst.base, src1, src2, AssemblerVectorLength::L256, pp, m, w);
        Self::emit(this, op);
        <Self as EmitSseOperand<Op>>::emit_sse_operand(this, dst.base, src2);
    }

    pub unsafe fn vinstr_ymm_register<Op: Copy>(
        this: *mut Self,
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
        EnsureSpace::new(this);
        <Self as EmitVexPrefix<Op>>::emit_vex_prefix(
            this,
            dst.base,
            src1.base,
            src2,
            AssemblerVectorLength::L256,
            pp,
            m,
            w,
        );
        Self::emit(this, op);
        <Self as EmitSseOperand<Op>>::emit_sse_operand(this, dst.base, src2);
    }

    #[inline]
    pub unsafe fn adcq_register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_adc(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn addl_register(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_add_operand(this, ps, ps_2, INT32_SIZE);
    }

    pub unsafe fn andl_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::andl_register::<Register>(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn andq_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::andq_register::<Register>(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn cmpl_operand(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_cmp_operand_operand(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn cmpxchgl(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_cmpxchg(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn cmpxchgq(this: *mut Self, ps: Operand, ps_2: Register) {
        Self::emit_cmpxchg(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn decq(this: *mut Self, ps: Register) { Self::emit_dec(this, ps, INT64_SIZE); }

    #[inline]
    pub unsafe fn divl(this: *mut Self, ps: Register) { Self::emit_div(this, ps, INT32_SIZE); }

    #[inline]
    pub unsafe fn divq(this: *mut Self, ps: Register) { Self::emit_div(this, ps, INT64_SIZE); }

    #[inline]
    pub unsafe fn idivl(this: *mut Self, ps: Register) { Self::emit_idiv(this, ps, INT32_SIZE); }

    #[inline]
    pub unsafe fn idivq(this: *mut Self, ps: Register) { Self::emit_idiv(this, ps, INT64_SIZE); }

    #[inline]
    pub unsafe fn imull(this: *mut Self, ps: Operand) { Self::emit_imul_operand(this, ps, INT32_SIZE); }

    #[inline]
    pub unsafe fn imull_register_with_ps_and_ps(this: *mut Self, ps: Register, ps_2: Operand, ps_3: Immediate) {
        Self::emit_imul_operand_register_immediate(this, ps, ps_2, ps_3, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn imull_register_with_ps(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_imul_operand_register(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn imull_register_with_ps_register_with_ps(
        this: *mut Self,
        ps: Register,
        ps_2: Register,
        ps_3: Immediate,
    ) {
        Self::emit_imul_register_immediate(this, ps, ps_2, ps_3, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn imull_register_with_ps_register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_imul_register(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn imull_register(this: *mut Self, ps: Register) { Self::emit_imul(this, ps, INT32_SIZE); }

    #[inline]
    pub unsafe fn imulq(this: *mut Self, ps: Operand) { Self::emit_imul_operand(this, ps, INT64_SIZE); }

    #[inline]
    pub unsafe fn imulq_register_with_ps_and_ps(this: *mut Self, ps: Register, ps_2: Operand, ps_3: Immediate) {
        Self::emit_imul_operand_register_immediate(this, ps, ps_2, ps_3, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn imulq_register_with_ps(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_imul_operand_register(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn imulq_register_with_ps_register_with_ps(
        this: *mut Self,
        ps: Register,
        ps_2: Register,
        ps_3: Immediate,
    ) {
        Self::emit_imul_register_immediate(this, ps, ps_2, ps_3, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn imulq_register_with_ps_register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_imul_register(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn imulq_register(this: *mut Self, ps: Register) { Self::emit_imul(this, ps, INT64_SIZE); }

    #[inline]
    pub unsafe fn leal(this: *mut Self, ps: Register, ps_2: Operand) { Self::emit_lea(this, ps, ps_2, INT32_SIZE); }

    #[inline]
    pub unsafe fn leaq(this: *mut Self, ps: Register, ps_2: Operand) { Self::emit_lea(this, ps, ps_2, INT64_SIZE); }

    #[inline]
    pub unsafe fn movzxbq(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_movzxb(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn movzxbq_register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_movzxb_register(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn movzxwl(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_movzxw(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn movzxwl_register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_movzxw_register(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn notl(this: *mut Self, ps: Operand) { Self::emit_not_operand(this, ps, INT32_SIZE); }

    #[inline]
    pub unsafe fn notl_register(this: *mut Self, ps: Register) { Self::emit_not(this, ps, INT32_SIZE); }

    pub unsafe fn orl_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::orl_register::<Register>(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn orq(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_or_operand_operand_immediate(this, ps, ps_2, INT64_SIZE);
    }

    pub unsafe fn orq_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::orq_register::<Register>(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn sbbl(this: *mut Self, ps: Register, ps_2: Register) { Self::emit_sbb(this, ps, ps_2, INT32_SIZE); }

    #[inline]
    pub unsafe fn sbbq_register(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_sbb(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn subl_register(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_sub_operand(this, ps, ps_2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn subq(this: *mut Self, ps: Operand, ps_2: Immediate) {
        Self::emit_sub_operand_operand_immediate(this, ps, ps_2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn test_tagged(this: *mut Self, ps: Register, ps_2: Register) {
        Self::emit_test_register(this, ps, ps_2, TAGGED_SIZE);
    }

    #[inline]
    pub unsafe fn xchgl(this: *mut Self, ps: Register, ps_2: Operand) {
        Self::emit_xchg_operand(this, ps, ps_2, INT32_SIZE);
    }

    pub unsafe fn xorl_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::xorl_register::<Register>(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn xorq_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::xorq_register::<Register>(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn cfcmovl(this: *mut Self, cc: Condition, ndd: Register, p1: Register, p2: Operand) {
        Self::emit_cfcmov_operand_register(this, cc, ndd, p1, p2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn cfcmovl_register(this: *mut Self, cc: Condition, ndd: Register, p1: Register, p2: Register) {
        Self::emit_cfcmov_register(this, cc, ndd, p1, p2, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn cfcmovq(this: *mut Self, cc: Condition, ndd: Register, p1: Register, p2: Operand) {
        Self::emit_cfcmov_operand_register(this, cc, ndd, p1, p2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn cfcmovq_register(this: *mut Self, cc: Condition, ndd: Register, p1: Register, p2: Register) {
        Self::emit_cfcmov_register(this, cc, ndd, p1, p2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn switch_target_align(this: *mut Self) { Self::code_target_align(this); }

    /// Loads a 64-bit immediate into a register, potentially using the constant
    /// pool.
    #[inline]
    pub unsafe fn movq_register(this: *mut Self, dst: Register, value: isize) {
        Self::movq::<Register, Immediate64>(this, dst, Immediate64::new(value));
    }

    #[inline]
    pub unsafe fn movq_register_usize(this: *mut Self, dst: Register, value: usize) {
        Self::movq::<Register, Immediate64>(this, dst, Immediate64::new(value as isize));
    }

    #[inline]
    pub unsafe fn cmpb(this: *mut Self, dst: Register, src: Immediate) {
        Self::immediate_arithmetic_op_8_register(this, 7, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb(this: *mut Self, dst: Register, src: Immediate) {
        // /* cmp */ 4 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 10;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::cmpb(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpb_register(this: *mut Self, dst: Register, src: Register) {
        Self::arithmetic_op_8_register(this, 0x3A, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_register(this: *mut Self, dst: Register, src: Register) {
        // /* cmp */ 3 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::cmpb_register(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpb_operand(this: *mut Self, dst: Register, src: Operand) {
        Self::arithmetic_op_8(this, 0x3A, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_operand(this: *mut Self, dst: Register, src: Operand) {
        // /* cmp */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::cmpb_operand(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpb_operand_operand(this: *mut Self, dst: Operand, src: Register) {
        Self::arithmetic_op_8(this, 0x38, src, dst);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_operand_operand(this: *mut Self, dst: Operand, src: Register) {
        // /* cmp */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::cmpb_operand_operand(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpb_operand_operand_immediate(this: *mut Self, dst: Operand, src: Immediate) {
        Self::immediate_arithmetic_op_8(this, 7, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpb_operand_operand_immediate(this: *mut Self, dst: Operand, src: Immediate) {
        // cmp can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::cmpb_operand_operand_immediate(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpw(this: *mut Self, dst: Operand, src: Immediate) {
        Self::immediate_arithmetic_op_16_operand(this, 7, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw(this: *mut Self, dst: Operand, src: Immediate) {
        // cmp can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::cmpw(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_register(this: *mut Self, dst: Register, src: Immediate) {
        Self::immediate_arithmetic_op_16(this, 7, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_register(this: *mut Self, dst: Register, src: Immediate) {
        // /* cmp */ 6 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 12;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::cmpw_register(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_register_operand(this: *mut Self, dst: Register, src: Operand) {
        Self::arithmetic_op_16_operand(this, 0x3B, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_register_operand(this: *mut Self, dst: Register, src: Operand) {
        // /* cmp */ 9 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 15;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::cmpw_register_operand(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_register_register(this: *mut Self, dst: Register, src: Register) {
        Self::arithmetic_op_16(this, 0x3B, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_register_register(this: *mut Self, dst: Register, src: Register) {
        // /* cmp */ 4 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 10;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::cmpw_register_register(this, dst, src);
    }

    #[inline]
    pub unsafe fn cmpw_register_operand_operand(this: *mut Self, dst: Operand, src: Register) {
        Self::arithmetic_op_16_operand(this, 0x39, src, dst);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_cmpw_register_operand_operand(this: *mut Self, dst: Operand, src: Register) {
        // /* cmp */ 9 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 15;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::cmpw_register_operand_operand(this, dst, src);
    }

    #[inline]
    pub unsafe fn testb(this: *mut Self, reg: Register, op: Operand) { Self::testb_operand_register(this, op, reg); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb(this: *mut Self, reg: Register, op: Operand) {
        Self::aligned_testb_operand_register(this, op, reg);
    }

    #[inline]
    pub unsafe fn testw(this: *mut Self, reg: Register, op: Operand) { Self::testw_operand_register(this, op, reg); }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw(this: *mut Self, reg: Register, op: Operand) {
        Self::aligned_testw_operand_register(this, op, reg);
    }

    #[inline]
    pub unsafe fn andb(this: *mut Self, dst: Register, src: Immediate) {
        Self::immediate_arithmetic_op_8_register(this, 4, dst, src);
    }

    #[inline]
    pub unsafe fn rclq(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 2, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn rcrq(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 3, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn roll(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_operand_immediate(this, dst, imm8, 0, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn roll_register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 0, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn roll_cl(this: *mut Self, dst: Operand) { Self::shift_operand(this, dst, 0, INT32_SIZE); }

    #[inline]
    pub unsafe fn roll_cl_register(this: *mut Self, dst: Register) { Self::shift(this, dst, 0, INT32_SIZE); }

    #[inline]
    pub unsafe fn rolq(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_operand_immediate(this, dst, imm8, 0, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn rolq_register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 0, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn rolq_cl(this: *mut Self, dst: Operand) { Self::shift_operand(this, dst, 0, INT64_SIZE); }

    #[inline]
    pub unsafe fn rolq_cl_register(this: *mut Self, dst: Register) { Self::shift(this, dst, 0, INT64_SIZE); }

    pub unsafe fn rolq_cl_plain(p0: *mut Self, p1: u8) { Self::rolq_cl_register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn rorl(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_operand_immediate(this, dst, imm8, 1, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn rorl_register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 1, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn rorl_cl(this: *mut Self, dst: Operand) { Self::shift_operand(this, dst, 1, INT32_SIZE); }

    #[inline]
    pub unsafe fn rorl_cl_register(this: *mut Self, dst: Register) { Self::shift(this, dst, 1, INT32_SIZE); }

    #[inline]
    pub unsafe fn rorq(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_operand_immediate(this, dst, imm8, 1, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn rorq_register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 1, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn rorq_cl(this: *mut Self, dst: Operand) { Self::shift_operand(this, dst, 1, INT64_SIZE); }

    #[inline]
    pub unsafe fn rorq_cl_register(this: *mut Self, dst: Register) { Self::shift(this, dst, 1, INT64_SIZE); }

    pub unsafe fn rorq_cl_plain(p0: *mut Self, p1: u8) { Self::rorq_cl_register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn sarl(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_operand_immediate(this, dst, imm8, 7, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn sarl_register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 7, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn sarl_cl(this: *mut Self, dst: Operand) { Self::shift_operand(this, dst, 7, INT32_SIZE); }

    #[inline]
    pub unsafe fn sarl_cl_register(this: *mut Self, dst: Register) { Self::shift(this, dst, 7, INT32_SIZE); }

    pub unsafe fn sarl_cl_plain(p0: *mut Self, p1: u8) { Self::sarl_cl_register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn sarq(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_operand_immediate(this, dst, imm8, 7, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn sarq_register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 7, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn sarq_cl(this: *mut Self, dst: Operand) { Self::shift_operand(this, dst, 7, INT64_SIZE); }

    #[inline]
    pub unsafe fn sarq_cl_register(this: *mut Self, dst: Register) { Self::shift(this, dst, 7, INT64_SIZE); }

    pub unsafe fn sarq_cl_plain(p0: *mut Self, p1: u8) { Self::sarq_cl_register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shll(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_operand_immediate(this, dst, imm8, 4, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn shll_register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 4, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn shll_cl(this: *mut Self, dst: Operand) { Self::shift_operand(this, dst, 4, INT32_SIZE); }

    #[inline]
    pub unsafe fn shll_cl_register(this: *mut Self, dst: Register) { Self::shift(this, dst, 4, INT32_SIZE); }

    pub unsafe fn shll_cl_plain(p0: *mut Self, p1: u8) { Self::shll_cl_register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shlq(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_operand_immediate(this, dst, imm8, 4, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn shlq_register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 4, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn shlq_cl(this: *mut Self, dst: Operand) { Self::shift_operand(this, dst, 4, INT64_SIZE); }

    #[inline]
    pub unsafe fn shlq_cl_register(this: *mut Self, dst: Register) { Self::shift(this, dst, 4, INT64_SIZE); }

    pub unsafe fn shlq_cl_plain(p0: *mut Self, p1: u8) { Self::shlq_cl_register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shrl(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_operand_immediate(this, dst, imm8, 5, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn shrl_register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 5, INT32_SIZE);
    }

    #[inline]
    pub unsafe fn shrl_cl(this: *mut Self, dst: Operand) { Self::shift_operand(this, dst, 5, INT32_SIZE); }

    #[inline]
    pub unsafe fn shrl_cl_register(this: *mut Self, dst: Register) { Self::shift(this, dst, 5, INT32_SIZE); }

    pub unsafe fn shrl_cl_plain(p0: *mut Self, p1: u8) { Self::shrl_cl_register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn shrq(this: *mut Self, dst: Operand, imm8: Immediate) {
        Self::shift_operand_immediate(this, dst, imm8, 5, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn shrq_register(this: *mut Self, dst: Register, imm8: Immediate) {
        Self::shift_immediate(this, dst, imm8, 5, INT64_SIZE);
    }

    #[inline]
    pub unsafe fn shrq_cl(this: *mut Self, dst: Operand) { Self::shift_operand(this, dst, 5, INT64_SIZE); }

    #[inline]
    pub unsafe fn shrq_cl_register(this: *mut Self, dst: Register) { Self::shift(this, dst, 5, INT64_SIZE); }

    pub unsafe fn shrq_cl_plain(p0: *mut Self, p1: u8) { Self::shrq_cl_register(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn subb(this: *mut Self, dst: Register, src: Immediate) {
        Self::immediate_arithmetic_op_8_register(this, 5, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_register(this: *mut Self, dst: Register, src: Register) {
        // /* test */ 3 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::testb_register(this, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_immediate(this: *mut Self, reg: Register, mask: Immediate) {
        // /* test */ 4 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 10;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::testb_immediate(this, reg, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_operand(this: *mut Self, op: Operand, mask: Immediate) {
        // test can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::testb_operand(this, op, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testb_operand_register(this: *mut Self, op: Operand, reg: Register) {
        // /* test */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::testb_operand_register(this, op, reg);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_register(this: *mut Self, dst: Register, src: Register) {
        // /* test */ 4 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 10;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::testw_register(this, dst, src);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_immediate(this: *mut Self, reg: Register, mask: Immediate) {
        // /* test */ 6 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 12;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::testw_immediate(this, reg, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_operand(this: *mut Self, op: Operand, mask: Immediate) {
        // test can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::testw_operand(this, op, mask);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_testw_operand_register(this: *mut Self, op: Operand, reg: Register) {
        // /* test */ 9 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 15;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::testw_operand_register(this, op, reg);
    }

    #[inline]
    pub unsafe fn vpermq(this: *mut Self, dst: YMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_ymm_register::<Operand>(
            this,
            0,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W1,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpermq_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        Self::vinstr_ymm_register_ymm_register(
            this,
            0,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W1,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    /// Explicitly emit a near call / near jump. The displacement is relative to
    /// the next instructions (which starts at
    /// {pc_offset() + INTRA_SEGMENT_JMP_INSTR_SIZE}).
    pub const INTRA_SEGMENT_JMP_INSTR_SIZE: i32 = 5;

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_jmp(this: *mut Self, l: *mut Label, distance: LabelDistance) {
        let inst_length: i32 = if matches!(distance, LabelDistance::Far) { 6 } else { 2 };
        Self::align_for_jcc_erratum(this, inst_length);
        Self::jmp(this, l, distance);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn aligned_j(this: *mut Self, cc: Condition, l: *mut Label, distance: LabelDistance) {
        let inst_length: i32 = if matches!(distance, LabelDistance::Far) { 6 } else { 2 };
        Self::align_for_jcc_erratum(this, inst_length);
        Self::j(this, cc, l, distance);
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
    pub unsafe fn cvtdq2ps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x5B);
    }

    #[inline]
    pub unsafe fn cvtdq2ps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5B);
    }

    #[inline]
    pub unsafe fn cvtps2pd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtps2pd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn rcpps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x53);
    }

    #[inline]
    pub unsafe fn rcpps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x53);
    }

    #[inline]
    pub unsafe fn rsqrtps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x52);
    }

    #[inline]
    pub unsafe fn rsqrtps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x52);
    }

    #[inline]
    pub unsafe fn sqrtps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn addps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn addps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn andnps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x55);
    }

    #[inline]
    pub unsafe fn andnps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x55);
    }

    #[inline]
    pub unsafe fn andps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x54);
    }

    #[inline]
    pub unsafe fn andps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x54);
    }

    #[inline]
    pub unsafe fn divps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn divps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn maxps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn maxps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn minps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn minps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn mulps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn mulps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn orps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x56);
    }

    #[inline]
    pub unsafe fn orps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x56);
    }

    #[inline]
    pub unsafe fn subps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn subps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn unpcklps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x14);
    }

    #[inline]
    pub unsafe fn unpcklps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x14);
    }

    #[inline]
    pub unsafe fn xorps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse_instr_operand(this, dst, src, 0x0F, 0x57);
    }

    #[inline]
    pub unsafe fn xorps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x57);
    }

    #[inline]
    pub unsafe fn addss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF3, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn addss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn cvtss2sd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF3, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtss2sd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn divss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF3, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn divss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn maxss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF3, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn maxss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn minss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF3, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn minss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn mulss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF3, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn mulss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn sqrtss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF3, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn subss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF3, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn subss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn addpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn addpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn andnpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x55);
    }

    #[inline]
    pub unsafe fn andnpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x55);
    }

    #[inline]
    pub unsafe fn andpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x54);
    }

    #[inline]
    pub unsafe fn andpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x54);
    }

    #[inline]
    pub unsafe fn divpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn divpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn maxpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn maxpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn minpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn minpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn mulpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn mulpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn orpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x56);
    }

    #[inline]
    pub unsafe fn orpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x56);
    }

    #[inline]
    pub unsafe fn packssdw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x6B);
    }

    #[inline]
    pub unsafe fn packssdw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x6B);
    }

    #[inline]
    pub unsafe fn packsswb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x63);
    }

    #[inline]
    pub unsafe fn packsswb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x63);
    }

    #[inline]
    pub unsafe fn packuswb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x67);
    }

    #[inline]
    pub unsafe fn packuswb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x67);
    }

    #[inline]
    pub unsafe fn paddb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xFC);
    }

    #[inline]
    pub unsafe fn paddb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xFC);
    }

    #[inline]
    pub unsafe fn paddd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xFE);
    }

    #[inline]
    pub unsafe fn paddd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xFE);
    }

    #[inline]
    pub unsafe fn paddq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xD4);
    }

    #[inline]
    pub unsafe fn paddq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD4);
    }

    #[inline]
    pub unsafe fn paddsb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xEC);
    }

    #[inline]
    pub unsafe fn paddsb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xEC);
    }

    #[inline]
    pub unsafe fn paddsw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xED);
    }

    #[inline]
    pub unsafe fn paddsw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xED);
    }

    #[inline]
    pub unsafe fn paddusb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xDC);
    }

    #[inline]
    pub unsafe fn paddusb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDC);
    }

    #[inline]
    pub unsafe fn paddusw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xDD);
    }

    #[inline]
    pub unsafe fn paddusw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDD);
    }

    #[inline]
    pub unsafe fn paddw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xFD);
    }

    #[inline]
    pub unsafe fn paddw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xFD);
    }

    #[inline]
    pub unsafe fn pand_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xDB);
    }

    #[inline]
    pub unsafe fn pand(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDB);
    }

    #[inline]
    pub unsafe fn pandn_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xDF);
    }

    #[inline]
    pub unsafe fn pandn(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDF);
    }

    #[inline]
    pub unsafe fn pavgb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xE0);
    }

    #[inline]
    pub unsafe fn pavgb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE0);
    }

    #[inline]
    pub unsafe fn pavgw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xE3);
    }

    #[inline]
    pub unsafe fn pavgw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE3);
    }

    #[inline]
    pub unsafe fn pcmpeqb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x74);
    }

    #[inline]
    pub unsafe fn pcmpeqb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x74);
    }

    #[inline]
    pub unsafe fn pcmpeqd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x76);
    }

    #[inline]
    pub unsafe fn pcmpeqd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x76);
    }

    #[inline]
    pub unsafe fn pcmpeqw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x75);
    }

    #[inline]
    pub unsafe fn pcmpeqw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x75);
    }

    #[inline]
    pub unsafe fn pcmpgtb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x64);
    }

    #[inline]
    pub unsafe fn pcmpgtb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x64);
    }

    #[inline]
    pub unsafe fn pcmpgtd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x66);
    }

    #[inline]
    pub unsafe fn pcmpgtd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x66);
    }

    #[inline]
    pub unsafe fn pcmpgtw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x65);
    }

    #[inline]
    pub unsafe fn pcmpgtw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x65);
    }

    #[inline]
    pub unsafe fn pmaddwd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xF5);
    }

    #[inline]
    pub unsafe fn pmaddwd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF5);
    }

    #[inline]
    pub unsafe fn pmaxsw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xEE);
    }

    #[inline]
    pub unsafe fn pmaxsw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xEE);
    }

    #[inline]
    pub unsafe fn pmaxub_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xDE);
    }

    #[inline]
    pub unsafe fn pmaxub(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDE);
    }

    #[inline]
    pub unsafe fn pminsw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xEA);
    }

    #[inline]
    pub unsafe fn pminsw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xEA);
    }

    #[inline]
    pub unsafe fn pminub_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xDA);
    }

    #[inline]
    pub unsafe fn pminub(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xDA);
    }

    #[inline]
    pub unsafe fn pmulhuw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xE4);
    }

    #[inline]
    pub unsafe fn pmulhuw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE4);
    }

    #[inline]
    pub unsafe fn pmulhw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xE5);
    }

    #[inline]
    pub unsafe fn pmulhw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE5);
    }

    #[inline]
    pub unsafe fn pmullw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xD5);
    }

    #[inline]
    pub unsafe fn pmullw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD5);
    }

    #[inline]
    pub unsafe fn pmuludq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xF4);
    }

    #[inline]
    pub unsafe fn pmuludq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF4);
    }

    #[inline]
    pub unsafe fn por_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xEB);
    }

    #[inline]
    pub unsafe fn por(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xEB);
    }

    #[inline]
    pub unsafe fn pslld_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xF2);
    }

    #[inline]
    pub unsafe fn pslld(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF2);
    }

    #[inline]
    pub unsafe fn psllq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xF3);
    }

    #[inline]
    pub unsafe fn psllq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF3);
    }

    #[inline]
    pub unsafe fn psllw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xF1);
    }

    #[inline]
    pub unsafe fn psllw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF1);
    }

    #[inline]
    pub unsafe fn psrad_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xE2);
    }

    #[inline]
    pub unsafe fn psrad(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE2);
    }

    #[inline]
    pub unsafe fn psraw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xE1);
    }

    #[inline]
    pub unsafe fn psraw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE1);
    }

    #[inline]
    pub unsafe fn psrld_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xD2);
    }

    #[inline]
    pub unsafe fn psrld(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD2);
    }

    #[inline]
    pub unsafe fn psrlq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xD3);
    }

    #[inline]
    pub unsafe fn psrlq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD3);
    }

    #[inline]
    pub unsafe fn psrlw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xD1);
    }

    #[inline]
    pub unsafe fn psrlw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD1);
    }

    #[inline]
    pub unsafe fn psubb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xF8);
    }

    #[inline]
    pub unsafe fn psubb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF8);
    }

    #[inline]
    pub unsafe fn psubd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xFA);
    }

    #[inline]
    pub unsafe fn psubd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xFA);
    }

    #[inline]
    pub unsafe fn psubq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xFB);
    }

    #[inline]
    pub unsafe fn psubq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xFB);
    }

    #[inline]
    pub unsafe fn psubsb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xE8);
    }

    #[inline]
    pub unsafe fn psubsb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE8);
    }

    #[inline]
    pub unsafe fn psubsw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xE9);
    }

    #[inline]
    pub unsafe fn psubsw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE9);
    }

    #[inline]
    pub unsafe fn psubusb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xD8);
    }

    #[inline]
    pub unsafe fn psubusb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD8);
    }

    #[inline]
    pub unsafe fn psubusw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xD9);
    }

    #[inline]
    pub unsafe fn psubusw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xD9);
    }

    #[inline]
    pub unsafe fn psubw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xF9);
    }

    #[inline]
    pub unsafe fn psubw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xF9);
    }

    #[inline]
    pub unsafe fn punpckhbw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x68);
    }

    #[inline]
    pub unsafe fn punpckhbw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x68);
    }

    #[inline]
    pub unsafe fn punpckhdq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x6A);
    }

    #[inline]
    pub unsafe fn punpckhdq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x6A);
    }

    #[inline]
    pub unsafe fn punpckhqdq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x6D);
    }

    #[inline]
    pub unsafe fn punpckhqdq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x6D);
    }

    #[inline]
    pub unsafe fn punpckhwd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x69);
    }

    #[inline]
    pub unsafe fn punpckhwd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x69);
    }

    #[inline]
    pub unsafe fn punpcklbw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x60);
    }

    #[inline]
    pub unsafe fn punpcklbw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x60);
    }

    #[inline]
    pub unsafe fn punpckldq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x62);
    }

    #[inline]
    pub unsafe fn punpckldq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x62);
    }

    #[inline]
    pub unsafe fn punpcklqdq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x6C);
    }

    #[inline]
    pub unsafe fn punpcklqdq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x6C);
    }

    #[inline]
    pub unsafe fn punpcklwd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x61);
    }

    #[inline]
    pub unsafe fn punpcklwd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x61);
    }

    #[inline]
    pub unsafe fn pxor_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xEF);
    }

    #[inline]
    pub unsafe fn pxor(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xEF);
    }

    #[inline]
    pub unsafe fn subpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn subpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn xorpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x57);
    }

    #[inline]
    pub unsafe fn xorpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x57);
    }

    #[inline]
    pub unsafe fn addsd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF2, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn addsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x58);
    }

    #[inline]
    pub unsafe fn cvtsd2ss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF2, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtsd2ss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn divsd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF2, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn divsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x5E);
    }

    #[inline]
    pub unsafe fn maxsd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF2, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn maxsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x5F);
    }

    #[inline]
    pub unsafe fn minsd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF2, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn minsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x5D);
    }

    #[inline]
    pub unsafe fn mulsd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF2, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn mulsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x59);
    }

    #[inline]
    pub unsafe fn sqrtsd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF2, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn subsd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0xF2, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn subsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF2, 0x0F, 0x5C);
    }

    #[inline]
    pub unsafe fn cvtpd2ps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtpd2ps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5A);
    }

    #[inline]
    pub unsafe fn cvtps2dq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x5B);
    }

    #[inline]
    pub unsafe fn cvtps2dq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x5B);
    }

    #[inline]
    pub unsafe fn cvttpd2dq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0xE6);
    }

    #[inline]
    pub unsafe fn cvttpd2dq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0xE6);
    }

    #[inline]
    pub unsafe fn sqrtpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn sqrtpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x51);
    }

    #[inline]
    pub unsafe fn ucomisd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse2_instr_operand(this, dst, src, 0x66, 0x0F, 0x2E);
    }

    #[inline]
    pub unsafe fn ucomisd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0x66, 0x0F, 0x2E);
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
        let ext_reg = RegisterBase::<XMMRegister>::from_code(extension as i8);
        Self::sse2_instr(this, ext_reg, reg, prefix, escape, opcode);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn pslld_u8(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x72, 6);
    }

    #[inline]
    pub unsafe fn psllq_u8(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x73, 6);
    }

    #[inline]
    pub unsafe fn psllw_u8(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x71, 6);
    }

    #[inline]
    pub unsafe fn psrad_u8(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x72, 4);
    }

    #[inline]
    pub unsafe fn psraw_u8(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x71, 4);
    }

    #[inline]
    pub unsafe fn psrld_u8(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x72, 2);
    }

    #[inline]
    pub unsafe fn psrlq_u8(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x73, 2);
    }

    #[inline]
    pub unsafe fn psrlw_u8(this: *mut Self, reg: XMMRegister, imm8: u8) {
        Self::sse2_instr_u8(this, reg, imm8, 0x66, 0x0F, 0x71, 2);
    }

    #[inline]
    pub unsafe fn vaddpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x58, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vaddpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x58, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vaddpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vandnpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x55, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vandnpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x55, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vandnpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vandpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x54, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vandpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x54, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vandpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vdivpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vmaxpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vminpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminpd_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vinstr_ymm_register::<Operand>(
            this,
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
    pub unsafe fn vminpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vmulpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x59, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x59, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vorpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x56, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vorpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x56, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vorpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vsubpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vxorpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x57, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vxorpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x57, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vxorpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpackssdw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x6B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackssdw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x6B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackssdw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpacksswb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x63, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpacksswb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x63, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpacksswb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpackuswb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x67, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackuswb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x67, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackuswb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpaddb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xFC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xFC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpaddd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xFE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xFE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpaddq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xD4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xD4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddq_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpaddsb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xEC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddsb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xEC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddsb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpaddsw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xED, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xED, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddsw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpaddusb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xDC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddusb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xDC, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddusb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpaddusw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xDD, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddusw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xDD, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddusw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpaddw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xFD, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xFD, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpaddw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpand_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xDB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xDB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpand_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpandn_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xDF, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpandn(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xDF, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpandn_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpavgb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xE0, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpavgb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xE0, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpavgb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpavgw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xE3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpavgw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xE3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpavgw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpcmpeqb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x74, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x74, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpcmpeqd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x76, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x76, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpcmpeqw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x75, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x75, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpcmpgtb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x64, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x64, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpcmpgtd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x66, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x66, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpcmpgtw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x65, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x65, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmaddwd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xF5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaddwd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xF5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaddwd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmaxsw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xEE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xEE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsw_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vinstr_ymm_register::<Operand>(
            this,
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
    pub unsafe fn vpmaxsw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmaxub_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xDE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxub(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xDE, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxub_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpminsw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xEA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xEA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpminub_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xDA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminub(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xDA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminub_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmulhuw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xE4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulhuw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xE4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulhw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xE5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulhw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xE5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmullw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xD5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmullw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xD5, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmullw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmuludq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xF4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmuludq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xF4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmuludq_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpor_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xEB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpor(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xEB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpor_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpsubb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xF8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xF8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpsubd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xFA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xFA, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpsubq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xFB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xFB, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubq_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpsubsb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xE8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubsb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xE8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubsb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpsubsw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xE9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xE9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubsw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpsubusb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xD8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubusb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xD8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubusb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpsubusw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xD9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubusw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xD9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubusw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpsubw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xF9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xF9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsubw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpunpckhbw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x68, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhbw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x68, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhdq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x6A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhdq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x6A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhdq_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpunpckhqdq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x6D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhqdq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x6D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhwd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x69, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckhwd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x69, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklbw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x60, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklbw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x60, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklbw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpunpckldq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x62, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckldq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x62, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpckldq_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpunpcklqdq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x6C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklqdq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x6C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklwd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x61, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpunpcklwd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x61, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpxor_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xEF, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpxor(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xEF, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpxor_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpslld_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xF2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpslld(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xF2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpslld_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        Self::vinstr_ymm_register::<XMMRegister>(
            this,
            0xF2,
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
    pub unsafe fn vpsllq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xF3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsllq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xF3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsllq_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        Self::vinstr_ymm_register::<XMMRegister>(
            this,
            0xF3,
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
    pub unsafe fn vpsllw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xF1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsllw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xF1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsllw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        Self::vinstr_ymm_register::<XMMRegister>(
            this,
            0xF1,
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
    pub unsafe fn vpsrad_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xE2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrad(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xE2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrad_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        Self::vinstr_ymm_register::<XMMRegister>(
            this,
            0xE2,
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
    pub unsafe fn vpsraw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xE1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsraw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xE1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsraw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        Self::vinstr_ymm_register::<XMMRegister>(
            this,
            0xE1,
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
    pub unsafe fn vpsrld_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xD2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrld(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xD2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrld_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        Self::vinstr_ymm_register::<XMMRegister>(
            this,
            0xD2,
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
    pub unsafe fn vpsrlq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xD3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrlq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xD3, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrlq_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        Self::vinstr_ymm_register::<XMMRegister>(
            this,
            0xD3,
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
    pub unsafe fn vpsrlw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0xD1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrlw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0xD1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsrlw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister) {
        Self::vinstr_ymm_register::<XMMRegister>(
            this,
            0xD1,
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
    pub unsafe fn vcvtpd2ps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vpd_operand(this, 0x5A, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vcvtpd2ps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd(this, 0x5A, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vcvtps2dq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vpd_operand(this, 0x5B, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vcvtps2dq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd(this, 0x5B, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vcvttpd2dq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vpd_operand(this, 0xE6, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vcvttpd2dq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd(this, 0xE6, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vsqrtpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vpd_operand(this, 0x51, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vsqrtpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd(this, 0x51, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vucomisd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vpd_operand(this, 0x2E, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vucomisd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd(this, 0x2E, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vsqrtpd_ymm_register_operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vpd_ymm_register_ymm_register_operand(this, 0x51, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vsqrtpd_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vpd_ymm_register_ymm_register(this, 0x51, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vcvtpd2ps_operand256(this: *mut Self, dst: XMMRegister, src: Operand256) {
        Self::vpd_ymm_register_operand(this, 0x5A, dst, YMM0, src.base);
    }

    #[inline]
    pub unsafe fn vcvtpd2ps_ymm_register(this: *mut Self, dst: XMMRegister, src: YMMRegister) {
        Self::vpd_ymm_register(this, 0x5A, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vcvtps2dq_ymm_register_operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vpd_ymm_register_ymm_register_operand(this, 0x5B, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vcvtps2dq_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vpd_ymm_register_ymm_register(this, 0x5B, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vcvttpd2dq_operand256(this: *mut Self, dst: XMMRegister, src: Operand256) {
        Self::vpd_ymm_register_operand(this, 0xE6, dst, YMM0, src.base);
    }

    #[inline]
    pub unsafe fn vcvttpd2dq_ymm_register(this: *mut Self, dst: XMMRegister, src: YMMRegister) {
        Self::vpd_ymm_register(this, 0xE6, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn phaddd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 2);
    }

    #[inline]
    pub unsafe fn phaddd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 2);
    }

    #[inline]
    pub unsafe fn phaddw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 1);
    }

    #[inline]
    pub unsafe fn phaddw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 1);
    }

    #[inline]
    pub unsafe fn pmaddubsw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 4);
    }

    #[inline]
    pub unsafe fn pmaddubsw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 4);
    }

    #[inline]
    pub unsafe fn pmulhrsw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x0B);
    }

    #[inline]
    pub unsafe fn pmulhrsw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x0B);
    }

    #[inline]
    pub unsafe fn pshufb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0);
    }

    #[inline]
    pub unsafe fn pshufb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0);
    }

    #[inline]
    pub unsafe fn psignb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 8);
    }

    #[inline]
    pub unsafe fn psignb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 8);
    }

    #[inline]
    pub unsafe fn psignd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x0A);
    }

    #[inline]
    pub unsafe fn psignd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x0A);
    }

    #[inline]
    pub unsafe fn psignw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 9);
    }

    #[inline]
    pub unsafe fn psignw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 9);
    }

    #[inline]
    pub unsafe fn pabsb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x1C);
    }

    #[inline]
    pub unsafe fn pabsb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x1C);
    }

    #[inline]
    pub unsafe fn pabsd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x1E);
    }

    #[inline]
    pub unsafe fn pabsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x1E);
    }

    #[inline]
    pub unsafe fn pabsw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x1D);
    }

    #[inline]
    pub unsafe fn pabsw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x1D);
    }

    #[inline]
    pub unsafe fn packusdw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x2B);
    }

    #[inline]
    pub unsafe fn packusdw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x2B);
    }

    #[inline]
    pub unsafe fn pcmpeqq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x29);
    }

    #[inline]
    pub unsafe fn pcmpeqq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x29);
    }

    #[inline]
    pub unsafe fn pmaxsb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x3C);
    }

    #[inline]
    pub unsafe fn pmaxsb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3C);
    }

    #[inline]
    pub unsafe fn pmaxsd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x3D);
    }

    #[inline]
    pub unsafe fn pmaxsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3D);
    }

    #[inline]
    pub unsafe fn pmaxud_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x3F);
    }

    #[inline]
    pub unsafe fn pmaxud(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3F);
    }

    #[inline]
    pub unsafe fn pmaxuw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x3E);
    }

    #[inline]
    pub unsafe fn pmaxuw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3E);
    }

    #[inline]
    pub unsafe fn pminsb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x38);
    }

    #[inline]
    pub unsafe fn pminsb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x38);
    }

    #[inline]
    pub unsafe fn pminsd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x39);
    }

    #[inline]
    pub unsafe fn pminsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x39);
    }

    #[inline]
    pub unsafe fn pminud_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x3B);
    }

    #[inline]
    pub unsafe fn pminud(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3B);
    }

    #[inline]
    pub unsafe fn pminuw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x3A);
    }

    #[inline]
    pub unsafe fn pminuw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x3A);
    }

    #[inline]
    pub unsafe fn pmuldq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x28);
    }

    #[inline]
    pub unsafe fn pmuldq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x28);
    }

    #[inline]
    pub unsafe fn pmulld_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x40);
    }

    #[inline]
    pub unsafe fn pmulld(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x40);
    }

    #[inline]
    pub unsafe fn pmovsxbw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x20);
    }

    #[inline]
    pub unsafe fn pmovsxbw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x20);
    }

    #[inline]
    pub unsafe fn pmovsxdq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x25);
    }

    #[inline]
    pub unsafe fn pmovsxdq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x25);
    }

    #[inline]
    pub unsafe fn pmovsxwd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x23);
    }

    #[inline]
    pub unsafe fn pmovsxwd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x23);
    }

    #[inline]
    pub unsafe fn pmovzxbd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x31);
    }

    #[inline]
    pub unsafe fn pmovzxbd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x31);
    }

    #[inline]
    pub unsafe fn pmovzxbw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x30);
    }

    #[inline]
    pub unsafe fn pmovzxbw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x30);
    }

    #[inline]
    pub unsafe fn pmovzxdq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x35);
    }

    #[inline]
    pub unsafe fn pmovzxdq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x35);
    }

    #[inline]
    pub unsafe fn pmovzxwd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x33);
    }

    #[inline]
    pub unsafe fn pmovzxwd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x33);
    }

    #[inline]
    pub unsafe fn ptest_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x17);
    }

    #[inline]
    pub unsafe fn ptest(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x17);
    }

    #[inline]
    pub unsafe fn pblendvb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x10);
    }

    #[inline]
    pub unsafe fn blendvps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x14);
    }

    #[inline]
    pub unsafe fn blendvps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x14);
    }

    #[inline]
    pub unsafe fn blendvpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x15);
    }

    #[inline]
    pub unsafe fn blendvpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x15);
    }

    #[inline]
    pub unsafe fn extractps(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_operand_operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x17, imm8 as i8);
    }

    #[inline]
    pub unsafe fn extractps_register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_register_register(this, dst, src, 0x66, 0x0F, 0x3A, 0x17, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrb(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_operand_operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x14, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrb_register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_register_register(this, dst, src, 0x66, 0x0F, 0x3A, 0x14, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrd(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_operand_operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x16, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrd_register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_register_register(this, dst, src, 0x66, 0x0F, 0x3A, 0x16, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrw(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_operand_operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x15, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pextrw_register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Self::sse4_instr_register_register(this, dst, src, 0x66, 0x0F, 0x3A, 0x15, imm8 as i8);
    }

    #[inline]
    pub unsafe fn pcmpgtq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::sse4_2_instr_operand(this, dst, src, 0x66, 0x0F, 0x38, 0x37);
    }

    #[inline]
    pub unsafe fn pcmpgtq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse4_2_instr(this, dst, src, 0x66, 0x0F, 0x38, 0x37);
    }

    #[inline]
    pub unsafe fn vphaddd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vphaddd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 2, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vphaddw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vphaddw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 1, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vphaddw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vinstr_ymm_register::<Operand>(
            this,
            1,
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
    pub unsafe fn vpmaddubsw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaddubsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaddubsw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmulhrsw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x0B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulhrsw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x0B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulhrsw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpshufb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpshufb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpshufb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpsignb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 8, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpsignd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x0A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x0A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpsignw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 9, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpsignw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpackusdw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x2B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackusdw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x2B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpackusdw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpcmpeqq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x29, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x29, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpeqq_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmaxsb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x3C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x3C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmaxsd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x3D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x3D, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxsd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmaxud_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x3F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxud(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x3F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxud_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmaxuw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x3E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxuw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x3E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmaxuw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpminsb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x38, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x38, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsb_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpminsd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x39, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x39, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminsd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpminud_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x3B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminud(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x3B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminud_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vinstr_ymm_register::<Operand>(
            this,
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
    pub unsafe fn vpminud_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpminuw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x3A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminuw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x3A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpminuw_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmuldq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x28, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmuldq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x28, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmuldq_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpmulld_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x40, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulld(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x40, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmulld_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpcmpgtq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x37, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x37, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpcmpgtq_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpabsb_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0x1C, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x1C, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsb_ymm_register_operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_ymm_register::<Operand>(
            this,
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
    pub unsafe fn vpabsb_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpabsd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0x1E, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x1E, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsd_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpabsw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0x1D, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x1D, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpabsw_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpblendvb(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        mask: XMMRegister,
    ) {
        Self::vinstr(this, 0x4C, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        Self::emit(this, (mask.base.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vpblendvb_ymm_register(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        mask: YMMRegister,
    ) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
        Self::vinstr(this, 0x4A, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        Self::emit(this, (mask.base.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vblendvps_ymm_register(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        mask: YMMRegister,
    ) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
        Self::vinstr(this, 0x4B, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        // The mask operand is encoded in bits[7:4] of the immediate byte.
        Self::emit(this, (mask.base.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vblendvpd_ymm_register(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        mask: YMMRegister,
    ) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
        Self::emit(this, (mask.base.base.code() as u8) << 4);
    }

    #[inline]
    pub unsafe fn vpmovsxbw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0x20, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxbw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x20, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxdq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0x25, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxdq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x25, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxwd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0x23, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxwd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x23, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0x31, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x31, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbw_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0x30, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxbw(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x30, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxdq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0x35, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxdq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x35, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxwd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0x33, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovzxwd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x33, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vptest_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0x17, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vptest(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x17, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpmovsxbw_ymm_register(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_ymm_register_xmm_register::<Operand>(
            this,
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
    pub unsafe fn vpmovsxbw_ymm_register_xmm_register(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_ymm_register_xmm_register::<XMMRegister>(
            this,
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
    pub unsafe fn vpmovsxdq_ymm_register(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_ymm_register_xmm_register::<Operand>(
            this,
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
    pub unsafe fn vpmovsxdq_ymm_register_xmm_register(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_ymm_register_xmm_register::<XMMRegister>(
            this,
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
    pub unsafe fn vpmovsxwd_ymm_register(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_ymm_register_xmm_register::<Operand>(
            this,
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
    pub unsafe fn vpmovsxwd_ymm_register_xmm_register(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_ymm_register_xmm_register::<XMMRegister>(
            this,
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
    pub unsafe fn vpmovzxbd_ymm_register(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_ymm_register_xmm_register::<Operand>(
            this,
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
    pub unsafe fn vpmovzxbd_ymm_register_xmm_register(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_ymm_register_xmm_register::<XMMRegister>(
            this,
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
    pub unsafe fn vpmovzxbw_ymm_register(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_ymm_register_xmm_register::<Operand>(
            this,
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
    pub unsafe fn vpmovzxbw_ymm_register_xmm_register(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_ymm_register_xmm_register::<XMMRegister>(
            this,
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
    pub unsafe fn vpmovzxdq_ymm_register(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_ymm_register_xmm_register::<Operand>(
            this,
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
    pub unsafe fn vpmovzxdq_ymm_register_xmm_register(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_ymm_register_xmm_register::<XMMRegister>(
            this,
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
    pub unsafe fn vpmovzxwd_ymm_register(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_ymm_register_xmm_register::<Operand>(
            this,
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
    pub unsafe fn vpmovzxwd_ymm_register_xmm_register(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_ymm_register_xmm_register::<XMMRegister>(
            this,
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
    pub unsafe fn vptest_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vptest_ymm_register_operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_ymm_register::<Operand>(
            this,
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
    pub unsafe fn vextractps(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::vinstr_operand(this, 0x17, src, XMM0, dst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vextractps_register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr(this, 0x17, src, XMM0, idst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrb(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::vinstr_operand(this, 0x14, src, XMM0, dst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrb_register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr(this, 0x14, src, XMM0, idst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrd(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr(this, 0x16, src, XMM0, idst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrw(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Self::vinstr_operand(this, 0x15, src, XMM0, dst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrw_register(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr(this, 0x15, src, XMM0, idst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn pinsrw_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::pinsrw(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrw_plain_operand(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        Self::pinsrw_operand(p0, rt::same_bytes(p1), p2, p3)
    }

    pub unsafe fn pinsrb_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::pinsrb(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrb_plain_operand(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        Self::pinsrb_operand(p0, rt::same_bytes(p1), p2, p3)
    }

    pub unsafe fn pinsrd_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::pinsrd(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrd_plain_operand(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        Self::pinsrd_operand(p0, rt::same_bytes(p1), p2, p3)
    }

    pub unsafe fn pinsrq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::pinsrq(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn pinsrq_plain_operand(p0: *mut Self, p1: u8, p2: Operand, p3: u8) {
        Self::pinsrq_operand(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn cmpeqpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmppd_operand(this, dst, src, 0);
    }

    #[inline]
    pub unsafe fn cmpeqpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmppd(this, dst, src, 0); }

    #[inline]
    pub unsafe fn cmpeqps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmpps_operand(this, dst, src, 0);
    }

    #[inline]
    pub unsafe fn cmpeqps(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmpps(this, dst, src, 0); }

    #[inline]
    pub unsafe fn cmpltpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmppd_operand(this, dst, src, 1);
    }

    #[inline]
    pub unsafe fn cmpltpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmppd(this, dst, src, 1); }

    #[inline]
    pub unsafe fn cmpltps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmpps_operand(this, dst, src, 1);
    }

    #[inline]
    pub unsafe fn cmpltps(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmpps(this, dst, src, 1); }

    #[inline]
    pub unsafe fn cmplepd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmppd_operand(this, dst, src, 2);
    }

    #[inline]
    pub unsafe fn cmplepd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmppd(this, dst, src, 2); }

    #[inline]
    pub unsafe fn cmpleps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmpps_operand(this, dst, src, 2);
    }

    #[inline]
    pub unsafe fn cmpleps(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmpps(this, dst, src, 2); }

    #[inline]
    pub unsafe fn cmpunordpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmppd_operand(this, dst, src, 3);
    }

    #[inline]
    pub unsafe fn cmpunordpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmppd(this, dst, src, 3); }

    #[inline]
    pub unsafe fn cmpunordps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmpps_operand(this, dst, src, 3);
    }

    #[inline]
    pub unsafe fn cmpunordps(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmpps(this, dst, src, 3); }

    #[inline]
    pub unsafe fn cmpneqpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmppd_operand(this, dst, src, 4);
    }

    #[inline]
    pub unsafe fn cmpneqpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmppd(this, dst, src, 4); }

    #[inline]
    pub unsafe fn cmpneqps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmpps_operand(this, dst, src, 4);
    }

    #[inline]
    pub unsafe fn cmpneqps(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmpps(this, dst, src, 4); }

    #[inline]
    pub unsafe fn cmpnltpd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmppd_operand(this, dst, src, 5);
    }

    #[inline]
    pub unsafe fn cmpnltpd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmppd(this, dst, src, 5); }

    #[inline]
    pub unsafe fn cmpnltps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmpps_operand(this, dst, src, 5);
    }

    #[inline]
    pub unsafe fn cmpnltps(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmpps(this, dst, src, 5); }

    #[inline]
    pub unsafe fn cmpnlepd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmppd_operand(this, dst, src, 6);
    }

    #[inline]
    pub unsafe fn cmpnlepd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmppd(this, dst, src, 6); }

    #[inline]
    pub unsafe fn cmpnleps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::cmpps_operand(this, dst, src, 6);
    }

    #[inline]
    pub unsafe fn cmpnleps(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Self::cmpps(this, dst, src, 6); }

    #[inline]
    pub unsafe fn movhlps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x12);
    }

    #[inline]
    pub unsafe fn movlhps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse_instr(this, dst, src, 0x0F, 0x16);
    }

    #[inline]
    pub unsafe fn vfmadd132pd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x98,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x98,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132ps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x98,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x98,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x99,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x99,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x99,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x99,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213pd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xa8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xa8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213ps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xa8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xa8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xa9,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xa9,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xa9,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd213ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xa9,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231pd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xb8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xb8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231ps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xb8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xb8,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xb9,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xb9,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xb9,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd231ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xb9,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmsub132sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x9b,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmsub132sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x9b,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmsub132ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x9b,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmsub132ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x9b,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmsub213sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xab,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmsub213sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xab,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmsub213ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xab,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmsub213ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xab,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmsub231sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xbb,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmsub231sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xbb,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfmsub231ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xbb,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmsub231ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xbb,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132pd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x9c,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x9c,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132ps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x9c,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x9c,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x9d,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x9d,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x9d,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd132ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x9d,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213pd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xac,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xac,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xac,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xac,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xad,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xad,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xad,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd213ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xad,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231pd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xbc,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231pd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xbc,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231ps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xbc,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231ps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xbc,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xbd,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xbd,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xbd,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmadd231ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xbd,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub132sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x9f,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub132sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x9f,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub132ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0x9f,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub132ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0x9f,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub213sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xaf,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub213sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xaf,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub213ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xaf,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub213ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xaf,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub231sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xbf,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub231sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xbf,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W1,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub231ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::fma_instr::<Operand>(
            this,
            0xbf,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfnmsub231ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::fma_instr::<XMMRegister>(
            this,
            0xbf,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
    }

    #[inline]
    pub unsafe fn vfmadd132ps_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfmadd132ps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vfmadd213ps_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfmadd213ps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vfmadd231ps_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfmadd231ps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vfnmadd132ps_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfnmadd132ps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vfnmadd213ps_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfnmadd213ps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vfnmadd231ps_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfnmadd231ps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vfmadd132pd_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfmadd132pd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vfmadd213pd_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfmadd213pd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vfmadd231pd_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfmadd231pd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vfnmadd132pd_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfnmadd132pd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vfnmadd213pd_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfnmadd213pd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vfnmadd231pd_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::fma_instr_operand(
            this,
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
    pub unsafe fn vfnmadd231pd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::fma_instr_ymm_register(
            this,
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
    pub unsafe fn vmovsd_xmm_register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vsd::<XMMRegister>(this, 0x10, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmovsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vsd::<Operand>(this, 0x10, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vmovsd_operand(this: *mut Self, dst: Operand, src: XMMRegister) {
        Self::vsd::<Operand>(this, 0x11, src, XMM0, dst);
    }

    #[inline]
    pub unsafe fn vcvtdq2ps_operand(this: *mut Self, dst: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x5B, dst, XMM0, src2);
    }

    #[inline]
    pub unsafe fn vcvtdq2ps(this: *mut Self, dst: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x5B, dst, XMM0, src2);
    }

    #[inline]
    pub unsafe fn vcvtdq2ps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x5B, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vcvtdq2ps_ymm_register(this: *mut Self, dst: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x5B, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vcvtps2pd_operand(this: *mut Self, dst: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x5A, dst, XMM0, src2);
    }

    #[inline]
    pub unsafe fn vcvtps2pd(this: *mut Self, dst: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x5A, dst, XMM0, src2);
    }

    #[inline]
    pub unsafe fn vcvtps2pd_ymm_register_operand(this: *mut Self, dst: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x5A, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vcvtps2pd_ymm_register(this: *mut Self, dst: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x5A, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vrcpps_operand(this: *mut Self, dst: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x53, dst, XMM0, src2);
    }

    #[inline]
    pub unsafe fn vrcpps(this: *mut Self, dst: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x53, dst, XMM0, src2);
    }

    #[inline]
    pub unsafe fn vrcpps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x53, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vrcpps_ymm_register(this: *mut Self, dst: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x53, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vrsqrtps_operand(this: *mut Self, dst: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x52, dst, XMM0, src2);
    }

    #[inline]
    pub unsafe fn vrsqrtps(this: *mut Self, dst: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x52, dst, XMM0, src2);
    }

    #[inline]
    pub unsafe fn vrsqrtps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x52, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vrsqrtps_ymm_register(this: *mut Self, dst: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x52, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vsqrtps_operand(this: *mut Self, dst: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x51, dst, XMM0, src2);
    }

    #[inline]
    pub unsafe fn vsqrtps(this: *mut Self, dst: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x51, dst, XMM0, src2);
    }

    #[inline]
    pub unsafe fn vsqrtps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x51, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vsqrtps_ymm_register(this: *mut Self, dst: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x51, dst, YMM0, src2);
    }

    #[inline]
    pub unsafe fn vaddps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x58, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandnps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x55, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vandps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x54, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vdivps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x5E, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmaxps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x5F, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vminps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x5D, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmulps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x59, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vorps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x56, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vsubps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x5C, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vunpcklps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x14, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vps_operand(this, 0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vps(this, 0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vps_ymm_register_operand(this, 0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vxorps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vps_ymm_register(this, 0x57, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vhaddps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vsd::<Operand>(this, 0x7c, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vhaddps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vsd::<XMMRegister>(this, 0x7c, dst, src1, src2);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn vhaddps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vsd_operand(this, 0x7c, dst, src1, src2);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn vhaddps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vsd_ymm_register(this, 0x7c, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vaddss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x58, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vaddss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x58, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtss2sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5A, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtss2sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5A, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5E, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5E, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5F, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5F, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5D, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5D, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x59, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x59, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsqrtss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x51, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsqrtss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x51, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5C, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5C, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vaddsd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x58, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vaddsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x58, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtsd2ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5A, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtsd2ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5A, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivsd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5E, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vdivsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5E, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxsd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5F, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmaxsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5F, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminsd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5D, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vminsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5D, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulsd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x59, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmulsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x59, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsqrtsd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x51, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsqrtsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x51, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubsd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x5C, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vsubsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x5C, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vpslld_u8(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(6);
        Self::vinstr(this, 0x72, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpslld_ymm_register_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(6);
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x72,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsllq_u8(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(6);
        Self::vinstr(this, 0x73, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsllq_ymm_register_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(6);
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x73,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsllw_u8(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(6);
        Self::vinstr(this, 0x71, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsllw_ymm_register_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(6);
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x71,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrad_u8(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(4);
        Self::vinstr(this, 0x72, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrad_ymm_register_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(4);
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x72,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsraw_u8(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(4);
        Self::vinstr(this, 0x71, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsraw_ymm_register_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(4);
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x71,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrld_u8(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(2);
        Self::vinstr(this, 0x72, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrld_ymm_register_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(2);
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x72,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrlq_u8(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(2);
        Self::vinstr(this, 0x73, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrlq_ymm_register_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(2);
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x73,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrlw_u8(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        let ext_reg = RegisterBase::<XMMRegister>::from_code(2);
        Self::vinstr(this, 0x71, ext_reg, dst, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpsrlw_ymm_register_u8(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        let ext_reg = YMMRegister::from_code(2);
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x71,
            ext_reg,
            dst,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vmovlhps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x16, dst, src1, src2, SIMDPrefix::NoPrefix, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vmovhlps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x12, dst, src1, src2, SIMDPrefix::NoPrefix, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtdq2pd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0xe6, dst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtdq2pd_ymm_register(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        Self::vinstr_ymm_register_xmm_register::<XMMRegister>(
            this,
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
    pub unsafe fn vcvtdq2pd_ymm_register_operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_ymm_register_xmm_register::<Operand>(
            this,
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
    pub unsafe fn vcvttps2dq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr(this, 0x5b, dst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttps2dq_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vcvttps2dq_ymm_register_operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vinstr_ymm_register::<Operand>(
            this,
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
    pub unsafe fn vcvtlsi2sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::from_code(src2.base.code());
        Self::vinstr(this, 0x2a, dst, src1, isrc2, SIMDPrefix::F2, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtlsi2sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x2a, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtlsi2ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::from_code(src2.base.code());
        Self::vinstr(this, 0x2a, dst, src1, isrc2, SIMDPrefix::F3, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtlsi2ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x2a, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2ss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::from_code(src2.base.code());
        Self::vinstr(this, 0x2a, dst, src1, isrc2, SIMDPrefix::F3, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2ss_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x2a, dst, src1, src2, SIMDPrefix::F3, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2sd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register) {
        let isrc2 = RegisterBase::<XMMRegister>::from_code(src2.base.code());
        Self::vinstr(this, 0x2a, dst, src1, isrc2, SIMDPrefix::F2, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtqsi2sd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_operand(this, 0x2a, dst, src1, src2, SIMDPrefix::F2, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2si(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr(this, 0x2c, idst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2si_operand(this: *mut Self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr_operand(this, 0x2c, idst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2si(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr(this, 0x2c, idst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2si_operand(this: *mut Self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr_operand(this, 0x2c, idst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2siq(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr(this, 0x2c, idst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttss2siq_operand(this: *mut Self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr_operand(this, 0x2c, idst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2siq(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr(this, 0x2c, idst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvttsd2siq_operand(this: *mut Self, dst: Register, src: Operand) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr_operand(this, 0x2c, idst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::W1, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vcvtsd2si(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr(this, 0x2d, idst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::W0, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vroundss(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        mode: RoundingMode,
    ) {
        Self::vinstr(this, 0x0a, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundss_operand(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        mode: RoundingMode,
    ) {
        Self::vinstr_operand(this, 0x0a, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundsd(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        mode: RoundingMode,
    ) {
        Self::vinstr(this, 0x0b, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundsd_operand(
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        mode: RoundingMode,
    ) {
        Self::vinstr_operand(this, 0x0b, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundps(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::vinstr(this, 8, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundps_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister, mode: RoundingMode) {
        Self::vinstr_ymm_register_ymm_register(
            this,
            8,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::WIG,
            CpuFeature::AVX,
        );
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundpd(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::vinstr(this, 9, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vroundpd_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister, mode: RoundingMode) {
        Self::vinstr_ymm_register_ymm_register(
            this,
            9,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::WIG,
            CpuFeature::AVX,
        );
        Self::emit(this, mode as u8 | 8); // Mask precision exception.
    }

    #[inline]
    pub unsafe fn vmovss_xmm_register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vss(this, 0x10, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn vmovss(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vss_operand(this, 0x10, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vmovss_operand(this: *mut Self, dst: Operand, src: XMMRegister) {
        Self::vss_operand(this, 0x11, src, XMM0, dst);
    }

    #[inline]
    pub unsafe fn vshufps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        Self::vps_with_imm8(this, 0xC6, dst, src1, src2, imm8);
    }

    #[inline]
    pub unsafe fn vshufps_ymm_register(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        imm8: u8,
    ) {
        Self::vps_ymm_register_with_imm8(this, 0xC6, dst, src1, src2, imm8);
    }

    #[inline]
    pub unsafe fn vmovaps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vps(this, 0x28, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vmovaps_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vps_ymm_register(this, 0x28, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vmovaps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vps_operand(this, 0x28, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vmovups(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vps(this, 0x10, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vmovups_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vps_ymm_register(this, 0x10, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vmovups_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vps_operand(this, 0x10, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vmovups_ymm_register_operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vps_ymm_register_operand(this, 0x10, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vmovups_operand_operand(this: *mut Self, dst: Operand, src: XMMRegister) {
        Self::vps_operand(this, 0x11, src, XMM0, dst);
    }

    #[inline]
    pub unsafe fn vmovups_operand_operand_ymm_register(this: *mut Self, dst: Operand, src: YMMRegister) {
        Self::vps_ymm_register_operand(this, 0x11, src, YMM0, dst);
    }

    #[inline]
    pub unsafe fn vmovapd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vpd(this, 0x28, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vmovapd_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        Self::vpd_ymm_register_ymm_register(this, 0x28, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vmovupd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vpd_operand(this, 0x10, dst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vmovupd_ymm_register(this: *mut Self, dst: YMMRegister, src: Operand) {
        Self::vpd_ymm_register_ymm_register_operand(this, 0x10, dst, YMM0, src);
    }

    #[inline]
    pub unsafe fn vmovupd_operand(this: *mut Self, dst: Operand, src: XMMRegister) {
        Self::vpd_operand(this, 0x11, src, XMM0, dst);
    }

    #[inline]
    pub unsafe fn vmovupd_operand_ymm_register(this: *mut Self, dst: Operand, src: YMMRegister) {
        Self::vpd_ymm_register_ymm_register_operand(this, 0x11, src, YMM0, dst);
    }

    #[inline]
    pub unsafe fn vmovmskps(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vps(this, 0x50, idst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vmovmskpd(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vpd(this, 0x50, idst, XMM0, src);
    }

    #[inline]
    pub unsafe fn vcmpeqss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vss(this, 0xC2, dst, dst, src);
        Self::emit(this, 0); // EQ == 0
    }

    #[inline]
    pub unsafe fn vcmpeqsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vsd::<XMMRegister>(this, 0xC2, dst, dst, src);
        Self::emit(this, 0); // EQ == 0
    }

    #[inline]
    pub unsafe fn vcmpps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, cmp: i8) {
        Self::vps(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpps_ymm_register(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        cmp: i8,
    ) {
        Self::vps_ymm_register(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, cmp: i8) {
        Self::vps_operand(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpps_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        cmp: i8,
    ) {
        Self::vps_ymm_register_operand(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, cmp: i8) {
        Self::vpd(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd_ymm_register(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        cmp: i8,
    ) {
        Self::vpd_ymm_register_ymm_register(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, cmp: i8) {
        Self::vpd_operand(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmppd_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        cmp: i8,
    ) {
        Self::vpd_ymm_register_ymm_register_operand(this, 0xC2, dst, src1, src2);
        Self::emit(this, cmp as u8);
    }

    #[inline]
    pub unsafe fn vcmpeqpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd_operand(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps_operand(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmppd_ymm_register(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpeqps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmpps_ymm_register(this, dst, src1, src2, 0);
    }

    #[inline]
    pub unsafe fn vcmpltpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd_operand(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps_operand(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltpd_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vcmppd_ymm_register_operand(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmppd_ymm_register(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmpltps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmpps_ymm_register(this, dst, src1, src2, 1);
    }

    #[inline]
    pub unsafe fn vcmplepd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd_operand(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmplepd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps_operand(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmplepd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmppd_ymm_register(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vcmpps_ymm_register_operand(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpleps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmpps_ymm_register(this, dst, src1, src2, 2);
    }

    #[inline]
    pub unsafe fn vcmpunordpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd_operand(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps_operand(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmppd_ymm_register(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        Self::vcmpps_ymm_register_operand(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpunordps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmpps_ymm_register(this, dst, src1, src2, 3);
    }

    #[inline]
    pub unsafe fn vcmpneqpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd_operand(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps_operand(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmppd_ymm_register(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpneqps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmpps_ymm_register(this, dst, src1, src2, 4);
    }

    #[inline]
    pub unsafe fn vcmpnltpd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd_operand(this, dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltpd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd(this, dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps_operand(this, dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps(this, dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnltpd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vcmppd_ymm_register_operand(this, dst, src1, src2, 5);
    }

    #[inline]
    pub unsafe fn vcmpnlepd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmppd_operand(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnlepd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmppd(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnleps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps_operand(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnleps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnlepd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vcmppd_ymm_register_operand(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpnleps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vcmpps_ymm_register_operand(this, dst, src1, src2, 6);
    }

    #[inline]
    pub unsafe fn vcmpgeps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vcmpps_operand(this, dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgeps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vcmpps(this, dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgepd(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmppd_ymm_register(this, dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgeps_ymm_register_operand(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: Operand) {
        Self::vcmpps_ymm_register_operand(this, dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vcmpgeps_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vcmpps_ymm_register(this, dst, src1, src2, 0xd);
    }

    #[inline]
    pub unsafe fn vlddqu(this: *mut Self, dst: XMMRegister, src: Operand) {
        Self::vinstr_operand(this, 0xF0, dst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
    }

    #[inline]
    pub unsafe fn vinsertps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        Self::vinstr(this, 0x21, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vinsertps_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr_operand(this, 0x21, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpextrq(this: *mut Self, dst: Register, src: XMMRegister, imm8: i8) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::vinstr(this, 0x16, src, XMM0, idst, SIMDPrefix::_66, Self::_0_F3_A, VexW::W1, CpuFeature::AVX);
        Self::emit(this, imm8 as u8);
    }

    #[inline]
    pub unsafe fn vpinsrb(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::from_code(src2.base.code());
        Self::vinstr(this, 0x20, dst, src1, isrc, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrb_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::vpinsrb(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrb_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr_operand(this, 0x20, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrb_plain_operand(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        Self::vpinsrb_operand(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpinsrw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::from_code(src2.base.code());
        Self::vinstr(this, 0xc4, dst, src1, isrc, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrw_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::vpinsrw(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr_operand(this, 0xc4, dst, src1, src2, SIMDPrefix::_66, Self::_0_F, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrw_plain_operand(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        Self::vpinsrw_operand(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpinsrd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::from_code(src2.base.code());
        Self::vinstr(this, 0x22, dst, src1, isrc, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrd_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::vpinsrd(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrd_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr_operand(this, 0x22, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W0, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrd_plain_operand(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        Self::vpinsrd_operand(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpinsrq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Register, imm8: u8) {
        let isrc = RegisterBase::<XMMRegister>::from_code(src2.base.code());
        Self::vinstr(this, 0x22, dst, src1, isrc, SIMDPrefix::_66, Self::_0_F3_A, VexW::W1, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::vpinsrq(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn vpinsrq_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr_operand(this, 0x22, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::W1, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpinsrq_plain_operand(p0: *mut Self, p1: u8, p2: u8, p3: Operand, p4: u8) {
        Self::vpinsrq_operand(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
    }

    #[inline]
    pub unsafe fn vpshufd(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Self::vinstr(this, 0x70, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufd_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x70,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufd_operand(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_operand(this, 0x70, dst, XMM0, src, SIMDPrefix::_66, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufd_ymm_register_operand(this: *mut Self, dst: YMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_ymm_register::<Operand>(
            this,
            0x70,
            dst,
            YMM0,
            src,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Self::vinstr(this, 0x70, dst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x70,
            dst,
            YMM0,
            src,
            SIMDPrefix::F2,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw_operand(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_operand(this, 0x70, dst, XMM0, src, SIMDPrefix::F2, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshuflw_ymm_register_operand(this: *mut Self, dst: YMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_ymm_register::<Operand>(
            this,
            0x70,
            dst,
            YMM0,
            src,
            SIMDPrefix::F2,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Self::vinstr(this, 0x70, dst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x70,
            dst,
            YMM0,
            src,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw_operand(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_operand(this, 0x70, dst, XMM0, src, SIMDPrefix::F3, Self::_0_F, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpshufhw_ymm_register_operand(this: *mut Self, dst: YMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_ymm_register::<Operand>(
            this,
            0x70,
            dst,
            YMM0,
            src,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpblendw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: u8) {
        Self::vinstr(this, 0x0E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, mask);
    }

    #[inline]
    pub unsafe fn vpblendw_ymm_register(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        mask: u8,
    ) {
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x0E,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, mask);
    }

    #[inline]
    pub unsafe fn vpblendw_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mask: u8) {
        Self::vinstr_operand(this, 0x0E, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, mask);
    }

    #[inline]
    pub unsafe fn vpblendw_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        mask: u8,
    ) {
        Self::vinstr_ymm_register::<Operand>(
            this,
            0x0E,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, mask);
    }

    #[inline]
    pub unsafe fn vpalignr(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        Self::vinstr(this, 0x0F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpalignr_ymm_register(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        imm8: u8,
    ) {
        Self::vinstr_ymm_register_ymm_register(
            this,
            0x0F,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpalignr_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Self::vinstr_operand(this, 0x0F, dst, src1, src2, SIMDPrefix::_66, Self::_0_F3_A, VexW::WIG, CpuFeature::AVX);
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpalignr_ymm_register_operand(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        imm8: u8,
    ) {
        Self::vinstr_ymm_register::<Operand>(
            this,
            0x0F,
            dst,
            src1,
            src2,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::WIG,
            CpuFeature::AVX2,
        );
        Self::emit(this, imm8);
    }

    /// AVX-VNNI instruction
    #[inline]
    pub unsafe fn vpdpbusd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x50, dst, src1, src2, SIMDPrefix::_66, Self::_0_F38, VexW::W0, CpuFeature::AVX_VNNI);
    }

    #[inline]
    pub unsafe fn vpdpbusd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vpdpbssd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr(this, 0x50, dst, src1, src2, SIMDPrefix::F2, Self::_0_F38, VexW::W0, CpuFeature::AVX_VNNI_INT8);
    }

    #[inline]
    pub unsafe fn vpdpbssd_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_ymm_register_ymm_register(
            this,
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
    pub unsafe fn vaddph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vsubph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vminph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vmaxph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vmulph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vdivph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vsqrtph(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vrndscaleph(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::vinstr_evex(
            this,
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
        Self::emit(this, mode as u8 | 8);
    }

    /// Packed FP16 FMA, without masking, broadcast, or embedded rounding.
    /// The destination is also the first multiplicand: (+/- dst * src1) + src2.
    #[inline]
    pub unsafe fn vfmadd213ph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vfmadd213ph_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_evex_operand(
            this,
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
    pub unsafe fn vfnmadd213ph(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vfnmadd213ph_operand(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Self::vinstr_evex_operand(
            this,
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
    pub unsafe fn vpmullq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vpmullq_ymm_register(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        Self::vinstr_evex_ymm_register(
            this,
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
    pub unsafe fn vpsraq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vpabsq(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_evex(
            this,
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
    pub unsafe fn vpopcntb(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::vinstr_evex(
            this,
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
        this: *mut Self,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        imm8: u8,
        mask: OpMask,
        z: MaskingType,
    ) {
        Self::vinstr_evex(
            this,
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
        Self::emit(this, imm8);
    }

    #[inline]
    pub unsafe fn vpternlogd_ymm_register(
        this: *mut Self,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        imm8: u8,
        mask: OpMask,
        z: MaskingType,
    ) {
        Self::vinstr_evex_ymm_register(
            this,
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
        Self::emit(this, imm8);
    }

    /// BMI instruction
    #[inline]
    pub unsafe fn andnq(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi1q(this, 0xf2, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn andnq_operand(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi1q_operand(this, 0xf2, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn andnl(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi1l(this, 0xf2, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn andnl_operand(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi1l_operand(this, 0xf2, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn bextrq(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi1q(this, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bextrq_operand(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi1q_operand(this, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bextrl(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi1l(this, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bextrl_operand(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi1l_operand(this, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn blsiq(this: *mut Self, dst: Register, src: Register) { Self::bmi1q(this, 0xf3, RBX, dst, src); }

    #[inline]
    pub unsafe fn blsiq_operand(this: *mut Self, dst: Register, src: Operand) {
        Self::bmi1q_operand(this, 0xf3, RBX, dst, src);
    }

    #[inline]
    pub unsafe fn blsil(this: *mut Self, dst: Register, src: Register) { Self::bmi1l(this, 0xf3, RBX, dst, src); }

    #[inline]
    pub unsafe fn blsil_operand(this: *mut Self, dst: Register, src: Operand) {
        Self::bmi1l_operand(this, 0xf3, RBX, dst, src);
    }

    #[inline]
    pub unsafe fn blsmskq(this: *mut Self, dst: Register, src: Register) { Self::bmi1q(this, 0xf3, RDX, dst, src); }

    #[inline]
    pub unsafe fn blsmskq_operand(this: *mut Self, dst: Register, src: Operand) {
        Self::bmi1q_operand(this, 0xf3, RDX, dst, src);
    }

    #[inline]
    pub unsafe fn blsmskl(this: *mut Self, dst: Register, src: Register) { Self::bmi1l(this, 0xf3, RDX, dst, src); }

    #[inline]
    pub unsafe fn blsmskl_operand(this: *mut Self, dst: Register, src: Operand) {
        Self::bmi1l_operand(this, 0xf3, RDX, dst, src);
    }

    #[inline]
    pub unsafe fn blsrq(this: *mut Self, dst: Register, src: Register) { Self::bmi1q(this, 0xf3, RCX, dst, src); }

    #[inline]
    pub unsafe fn blsrq_operand(this: *mut Self, dst: Register, src: Operand) {
        Self::bmi1q_operand(this, 0xf3, RCX, dst, src);
    }

    #[inline]
    pub unsafe fn blsrl(this: *mut Self, dst: Register, src: Register) { Self::bmi1l(this, 0xf3, RCX, dst, src); }

    #[inline]
    pub unsafe fn blsrl_operand(this: *mut Self, dst: Register, src: Operand) {
        Self::bmi1l_operand(this, 0xf3, RCX, dst, src);
    }

    #[inline]
    pub unsafe fn bzhiq(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q(this, SIMDPrefix::NoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bzhiq_operand(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2q_operand(this, SIMDPrefix::NoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bzhil(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l(this, SIMDPrefix::NoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn bzhil_operand(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2l_operand(this, SIMDPrefix::NoPrefix, 0xf5, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn mulxq(this: *mut Self, dst1: Register, dst2: Register, src: Register) {
        Self::bmi2q(this, SIMDPrefix::F2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn mulxq_operand(this: *mut Self, dst1: Register, dst2: Register, src: Operand) {
        Self::bmi2q_operand(this, SIMDPrefix::F2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn mulxl(this: *mut Self, dst1: Register, dst2: Register, src: Register) {
        Self::bmi2l(this, SIMDPrefix::F2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn mulxl_operand(this: *mut Self, dst1: Register, dst2: Register, src: Operand) {
        Self::bmi2l_operand(this, SIMDPrefix::F2, 0xf6, dst1, dst2, src);
    }

    #[inline]
    pub unsafe fn pdepq(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q(this, SIMDPrefix::F2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pdepq_operand(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi2q_operand(this, SIMDPrefix::F2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pdepl(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l(this, SIMDPrefix::F2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pdepl_operand(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi2l_operand(this, SIMDPrefix::F2, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextq(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q(this, SIMDPrefix::F3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextq_operand(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi2q_operand(this, SIMDPrefix::F3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextl(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l(this, SIMDPrefix::F3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn pextl_operand(this: *mut Self, dst: Register, src1: Register, src2: Operand) {
        Self::bmi2l_operand(this, SIMDPrefix::F3, 0xf5, dst, src1, src2);
    }

    #[inline]
    pub unsafe fn sarxq(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q(this, SIMDPrefix::F3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn sarxq_operand(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2q_operand(this, SIMDPrefix::F3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn sarxl(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l(this, SIMDPrefix::F3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn sarxl_operand(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2l_operand(this, SIMDPrefix::F3, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxq(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q(this, SIMDPrefix::_66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxq_operand(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2q_operand(this, SIMDPrefix::_66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxl(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l(this, SIMDPrefix::_66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shlxl_operand(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2l_operand(this, SIMDPrefix::_66, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxq(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2q(this, SIMDPrefix::F2, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxq_operand(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2q_operand(this, SIMDPrefix::F2, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxl(this: *mut Self, dst: Register, src1: Register, src2: Register) {
        Self::bmi2l(this, SIMDPrefix::F2, 0xf7, dst, src2, src1);
    }

    #[inline]
    pub unsafe fn shrxl_operand(this: *mut Self, dst: Register, src1: Operand, src2: Register) {
        Self::bmi2l_operand(this, SIMDPrefix::F2, 0xf7, dst, src2, src1);
    }

    /// Check the code size generated from label to here.
    #[inline]
    pub unsafe fn size_of_code_generated_since(this: *mut Self, label: *mut Label) -> i32 {
        AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub((*label).pos())
    }

    /// Check if there is less than GAP bytes available in the buffer.
    /// If this is the case, we need to grow the buffer before emitting
    /// an instruction or relocation information.
    #[inline]
    pub unsafe fn buffer_overflow(this: *const Self) -> bool { Self::available_space(this) < Self::GAP }

    /// Get the number of bytes available in the buffer.
    #[inline]
    pub unsafe fn available_space(this: *const Self) -> i32 {
        rt::ptr_diff(RelocInfoWriter::pos(&raw const (*this).reloc_info_writer), (*this).base.pc) as i32
    }

    #[inline]
    pub unsafe fn set_byte_at(this: *mut Self, pos: i32, value: u8) {
        *(*this).base.buffer_start.offset(pos as isize) = value;
    }

    #[inline]
    pub unsafe fn addr_at(this: *mut Self, pos: i32) -> usize {
        (*this).base.buffer_start.offset(pos as isize) as usize
    }

    #[inline]
    pub unsafe fn long_at(this: *mut Self, pos: i32) -> u32 { read_unaligned_value::<u32>(Self::addr_at(this, pos)) }

    #[inline]
    pub unsafe fn long_at_put(this: *mut Self, pos: i32, x: u32) {
        write_unaligned_value::<u32>(Self::addr_at(this, pos), x);
    }

    #[inline]
    pub unsafe fn emit(this: *mut Self, x: u8) { (*this).base.pc = Self::emit_ptr::<u8>((*this).base.pc, x); }

    #[inline]
    pub unsafe fn emitw(this: *mut Self, x: u16) { (*this).base.pc = Self::emit_ptr::<u16>((*this).base.pc, x); }

    #[inline]
    pub unsafe fn emitl(this: *mut Self, x: u32) { (*this).base.pc = Self::emit_ptr::<u32>((*this).base.pc, x); }

    #[inline]
    pub unsafe fn emitq(this: *mut Self, x: usize) { (*this).base.pc = Self::emit_ptr::<usize>((*this).base.pc, x); }

    #[inline]
    pub unsafe fn emit_immediate(this: *mut Self, x: Immediate) {
        if !RelocInfo::is_no_info(x.rmode) {
            Self::record_reloc_info(this, x.rmode, 0);
        }
        Self::emitl(this, x.value as u32);
    }

    #[inline]
    pub unsafe fn emit_immediate64(this: *mut Self, x: Immediate64) {
        if !RelocInfo::is_no_info(x.rmode) {
            Self::record_reloc_info(this, x.rmode, 0);
        }
        Self::emitq(this, x.value as usize);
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
        if size == INT64_SIZE {
            Self::emit_rex_64(this);
        }
    }

    /// Emits the 0x0F escape byte if the opcode lives in legacy map 1. Only a
    /// legacy REX prefix needs this: a REX2 prefix carries the map in its M0 bit
    /// and must be the last byte before the opcode.
    #[inline]
    pub unsafe fn emit_legacy_map_escape(this: *mut Self, m: Rex2MapID) {
        if matches!(m, Rex2MapID::Rex2Map1) {
            Self::emit(this, 0x0F);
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
    pub unsafe fn emit_rex2_or_rex(this: *mut Self, size: i32, m: Rex2MapID) {
        // Without operands there is no EGPR to encode, so REX2 is never needed.
        Self::emit_rex(this, size);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_64(this: *mut Self, m: Rex2MapID) {
        Self::emit_rex_64(this);
        Self::emit_legacy_map_escape(this, m);
    }

    #[inline]
    pub unsafe fn emit_rex2_or_rex_32(this: *mut Self, p1: Register, m: Rex2MapID) {
        Self::emit_rex_32(this, p1);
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
    pub unsafe fn emit_operand(this: *mut Self, reg: Register, adr: Operand) {
        Self::emit_operand_i32(this, reg.low_bits(), adr);
    }

    /// Emit a ModR/M byte with registers coded in the reg and rm_reg fields.
    #[inline]
    pub unsafe fn emit_modrm(this: *mut Self, reg: Register, rm_reg: Register) {
        Self::emit(this, (0xC0 | (reg.low_bits() << 3) | rm_reg.low_bits()) as u8);
    }

    /// Emit a ModR/M byte with an operation subcode in the reg field and
    /// a register in the rm_reg field.
    #[inline]
    pub unsafe fn emit_modrm_i32(this: *mut Self, code: i32, rm_reg: Register) {
        Self::emit(this, (0xC0 | (code << 3) | rm_reg.low_bits()) as u8);
    }

    /// Arithmetics
    #[inline]
    pub unsafe fn emit_add(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_register(this, 3, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_add_immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 0, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_add_operand(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 3, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_add_operand_operand(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Self::arithmetic_op(this, 1, src, dst, size);
    }

    #[inline]
    pub unsafe fn emit_add_operand_operand_immediate(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_operand(this, 0, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_adc(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_register(this, 0x13, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_adc_immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 2, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_adc_operand(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x13, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_register(this, 0x23, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and_operand(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x23, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and_immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 4, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_and_operand_operand(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_operand(this, 4, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_register(this, 0x3B, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp(this: *mut Self, dst: Register, src: Register, size: i32) {
        // /* cmp */ 3 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::emit_cmp(this, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_operand(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x3B, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_operand(this: *mut Self, dst: Register, src: Operand, size: i32) {
        // /* cmp */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::emit_cmp_operand(this, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_operand_operand(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Self::arithmetic_op(this, 0x39, src, dst, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_operand_operand(this: *mut Self, dst: Operand, src: Register, size: i32) {
        // /* cmp */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::emit_cmp_operand_operand(this, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 7, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        // /* cmpl */ 7 + /* jcc */ 6
        // /* cmpq */ 11 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9i32.wrapping_add(size);
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::emit_cmp_immediate(this, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_cmp_operand_operand_immediate(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_operand(this, 7, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_cmp_operand_operand_immediate(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        // cmp can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::emit_cmp_operand_operand_immediate(this, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_register(this, 0x0B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or_operand(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x0B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or_operand_operand(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Self::arithmetic_op(this, 9, src, dst, size);
    }

    #[inline]
    pub unsafe fn emit_or_immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 1, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_or_operand_operand_immediate(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_operand(this, 1, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sbb(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_register(this, 0x1b, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sbb_immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 3, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sbb_operand(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x1b, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub(this: *mut Self, dst: Register, src: Register, size: i32) {
        Self::arithmetic_op_register(this, 0x2B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub_immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 5, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub_operand(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x2B, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_sub_operand_operand(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Self::arithmetic_op(this, 0x29, src, dst, size);
    }

    #[inline]
    pub unsafe fn emit_sub_operand_operand_immediate(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_operand(this, 5, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test(this: *mut Self, dst: Register, src: Register, size: i32) {
        // /* test */ 3 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::emit_test_register(this, dst, src, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_immediate(this: *mut Self, reg: Register, mask: Immediate, size: i32) {
        // /* testl */ 7 + /* jcc */ 6
        // /* testq */ 11 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 9i32.wrapping_add(size);
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::emit_test_immediate(this, reg, mask, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_operand(this: *mut Self, op: Operand, reg: Register, size: i32) {
        // /* test */ 8 + /* jcc */ 6
        let max_macro_fusion_length: i32 = 14;
        Self::align_for_jcc_erratum(this, max_macro_fusion_length);
        Self::emit_test_operand_register(this, op, reg, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_operand_immediate(this: *mut Self, op: Operand, mask: Immediate, size: i32) {
        // test can not be fused when comparing MEM-IMM, so we would not align this
        // instruction.
        Self::emit_test_operand(this, op, mask, size);
    }

    #[inline]
    pub unsafe fn emit_test(this: *mut Self, reg: Register, op: Operand, size: i32) {
        Self::emit_test_operand_register(this, op, reg, size);
    }

    /// Used for JCC erratum performance mitigation.
    #[inline]
    pub unsafe fn emit_aligned_test_operand_register(this: *mut Self, reg: Register, op: Operand, size: i32) {
        Self::emit_aligned_test_operand(this, op, reg, size);
    }

    #[inline]
    pub unsafe fn emit_xor(this: *mut Self, dst: Register, src: Register, size: i32) {
        if size == INT64_SIZE && dst.base.code() == src.base.code() {
            // 32 bit operations zero the top 32 bits of 64 bit registers. Therefore
            // there is no need to make this a 64 bit operation.
            Self::arithmetic_op_register(this, 0x33, dst, src, INT32_SIZE);
        } else {
            Self::arithmetic_op_register(this, 0x33, dst, src, size);
        }
    }

    #[inline]
    pub unsafe fn emit_xor_operand(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Self::arithmetic_op(this, 0x33, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_xor_immediate(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op(this, 6, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_xor_operand_operand(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Self::immediate_arithmetic_op_operand(this, 6, dst, src, size);
    }

    #[inline]
    pub unsafe fn emit_xor_operand_operand_register(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Self::arithmetic_op(this, 0x31, src, dst, size);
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
    unsafe fn destroy(this: *mut Assembler) { Assembler::destroy(this) }
}

pub static ASSEMBLER_VTABLE: rt::Const<(rt::VTable<AssemblerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerVtable {
        destroy: Assembler::destroy,
        delete: |p0| unsafe {
            Assembler::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        aborted_code_generation: |p0| unsafe { AssemblerBase::aborted_code_generation(p0 as *mut AssemblerBase) },
        patch_in_heap_number_request: |p0, p1, p2| unsafe {
            Assembler::patch_in_heap_number_request(p0, p1, rt::same_bytes(p2))
        },
    },
},));

pub trait Cvtps2pd<T>: Sized {
    unsafe fn cvtps2pd(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Cvtps2pd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn cvtps2pd(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::cvtps2pd_operand(this, dst, src) }
}

impl Cvtps2pd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn cvtps2pd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::cvtps2pd(this, dst, src) }
}

pub trait Andps<T>: Sized {
    unsafe fn andps(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Andps<Operand> for Assembler {
    #[inline(always)]
    unsafe fn andps(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::andps_operand(this, dst, src) }
}

impl Andps<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn andps(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::andps(this, dst, src) }
}

pub trait Addss<T>: Sized {
    unsafe fn addss(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Addss<Operand> for Assembler {
    #[inline(always)]
    unsafe fn addss(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::addss_operand(this, dst, src) }
}

impl Addss<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn addss(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::addss(this, dst, src) }
}

pub trait Psllw<T>: Sized {
    unsafe fn psllw(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Psraw<T>: Sized {
    unsafe fn psraw(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Psrlq<T>: Sized {
    unsafe fn psrlq(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Psrlw<T>: Sized {
    unsafe fn psrlw(this: *mut Assembler, reg: XMMRegister, imm8: T);
}

impl Psllw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn psllw(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::psllw(this, dst, src) }
}

impl Psraw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn psraw(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::psraw(this, dst, src) }
}

impl Psrlq<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn psrlq(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::psrlq(this, dst, src) }
}

impl Psrlw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn psrlw(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::psrlw(this, dst, src) }
}

pub trait Addsd<T>: Sized {
    unsafe fn addsd(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Sqrtsd<T>: Sized {
    unsafe fn sqrtsd(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Addsd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn addsd(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::addsd_operand(this, dst, src) }
}

impl Addsd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn addsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::addsd(this, dst, src) }
}

impl Sqrtsd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn sqrtsd(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::sqrtsd_operand(this, dst, src) }
}

impl Sqrtsd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn sqrtsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::sqrtsd(this, dst, src) }
}

pub trait Ucomisd<T>: Sized {
    unsafe fn ucomisd(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Ucomisd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn ucomisd(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::ucomisd_operand(this, dst, src) }
}

impl Ucomisd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn ucomisd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::ucomisd(this, dst, src) }
}

impl Psllw<u8> for Assembler {
    #[inline(always)]
    unsafe fn psllw(this: *mut Self, reg: XMMRegister, imm8: u8) { Assembler::psllw_u8(this, reg, imm8) }
}

impl Psraw<u8> for Assembler {
    #[inline(always)]
    unsafe fn psraw(this: *mut Self, reg: XMMRegister, imm8: u8) { Assembler::psraw_u8(this, reg, imm8) }
}

impl Psrlq<u8> for Assembler {
    #[inline(always)]
    unsafe fn psrlq(this: *mut Self, reg: XMMRegister, imm8: u8) { Assembler::psrlq_u8(this, reg, imm8) }
}

impl Psrlw<u8> for Assembler {
    #[inline(always)]
    unsafe fn psrlw(this: *mut Self, reg: XMMRegister, imm8: u8) { Assembler::psrlw_u8(this, reg, imm8) }
}

pub trait Vpsllw<T>: Sized {
    unsafe fn vpsllw(this: *mut Assembler, dst: XMMRegister, src: XMMRegister, imm8: T);
}

pub trait Vpsraw<T>: Sized {
    unsafe fn vpsraw(this: *mut Assembler, dst: XMMRegister, src: XMMRegister, imm8: T);
}

pub trait Vpsrlq<T>: Sized {
    unsafe fn vpsrlq(this: *mut Assembler, dst: XMMRegister, src: XMMRegister, imm8: T);
}

pub trait Vpsrlw<T>: Sized {
    unsafe fn vpsrlw(this: *mut Assembler, dst: XMMRegister, src1: XMMRegister, src2: T);
}

impl Vpsllw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpsllw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Assembler::vpsllw(this, dst, src1, src2)
    }
}

impl Vpsraw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpsraw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Assembler::vpsraw(this, dst, src1, src2)
    }
}

impl Vpsrlq<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpsrlq(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Assembler::vpsrlq(this, dst, src1, src2)
    }
}

impl Vpsrlw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpsrlw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Assembler::vpsrlw(this, dst, src1, src2)
    }
}

pub trait Vucomisd<T>: Sized {
    unsafe fn vucomisd(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Vucomisd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vucomisd(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::vucomisd_operand(this, dst, src) }
}

impl Vucomisd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vucomisd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::vucomisd(this, dst, src) }
}

pub trait Pmovsxbw<T>: Sized {
    unsafe fn pmovsxbw(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Pmovsxdq<T>: Sized {
    unsafe fn pmovsxdq(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Pmovsxwd<T>: Sized {
    unsafe fn pmovsxwd(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Pmovzxbw<T>: Sized {
    unsafe fn pmovzxbw(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Pmovzxdq<T>: Sized {
    unsafe fn pmovzxdq(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Pmovzxwd<T>: Sized {
    unsafe fn pmovzxwd(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Pmovsxbw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn pmovsxbw(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::pmovsxbw_operand(this, dst, src) }
}

impl Pmovsxbw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn pmovsxbw(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::pmovsxbw(this, dst, src) }
}

impl Pmovsxdq<Operand> for Assembler {
    #[inline(always)]
    unsafe fn pmovsxdq(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::pmovsxdq_operand(this, dst, src) }
}

impl Pmovsxdq<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn pmovsxdq(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::pmovsxdq(this, dst, src) }
}

impl Pmovsxwd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn pmovsxwd(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::pmovsxwd_operand(this, dst, src) }
}

impl Pmovsxwd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn pmovsxwd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::pmovsxwd(this, dst, src) }
}

impl Pmovzxbw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn pmovzxbw(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::pmovzxbw_operand(this, dst, src) }
}

impl Pmovzxbw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn pmovzxbw(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::pmovzxbw(this, dst, src) }
}

impl Pmovzxdq<Operand> for Assembler {
    #[inline(always)]
    unsafe fn pmovzxdq(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::pmovzxdq_operand(this, dst, src) }
}

impl Pmovzxdq<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn pmovzxdq(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::pmovzxdq(this, dst, src) }
}

impl Pmovzxwd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn pmovzxwd(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::pmovzxwd_operand(this, dst, src) }
}

impl Pmovzxwd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn pmovzxwd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::pmovzxwd(this, dst, src) }
}

pub trait Pextrb<T>: Sized {
    unsafe fn pextrb(this: *mut Assembler, dst: T, src: XMMRegister, imm8: u8);
}

pub trait Pextrw<T>: Sized {
    unsafe fn pextrw(this: *mut Assembler, dst: T, src: XMMRegister, imm8: u8);
}

impl Pextrb<Operand> for Assembler {
    #[inline(always)]
    unsafe fn pextrb(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Assembler::pextrb(this, dst, src, imm8)
    }
}

impl Pextrb<Register> for Assembler {
    #[inline(always)]
    unsafe fn pextrb(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Assembler::pextrb_register(this, dst, src, imm8)
    }
}

impl Pextrw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn pextrw(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Assembler::pextrw(this, dst, src, imm8)
    }
}

impl Pextrw<Register> for Assembler {
    #[inline(always)]
    unsafe fn pextrw(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Assembler::pextrw_register(this, dst, src, imm8)
    }
}

pub trait Vpmovsxbw<T>: Sized {
    unsafe fn vpmovsxbw(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Vpmovsxdq<T>: Sized {
    unsafe fn vpmovsxdq(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Vpmovsxwd<T>: Sized {
    unsafe fn vpmovsxwd(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Vpmovzxbw<T>: Sized {
    unsafe fn vpmovzxbw(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Vpmovzxdq<T>: Sized {
    unsafe fn vpmovzxdq(this: *mut Assembler, dst: XMMRegister, src: T);
}

pub trait Vpmovzxwd<T>: Sized {
    unsafe fn vpmovzxwd(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Vpmovsxbw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vpmovsxbw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Assembler::vpmovsxbw_operand(this, dst, src)
    }
}

impl Vpmovsxbw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpmovsxbw(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::vpmovsxbw(this, dst, src) }
}

impl Vpmovsxdq<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vpmovsxdq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Assembler::vpmovsxdq_operand(this, dst, src)
    }
}

impl Vpmovsxdq<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpmovsxdq(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::vpmovsxdq(this, dst, src) }
}

impl Vpmovsxwd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vpmovsxwd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Assembler::vpmovsxwd_operand(this, dst, src)
    }
}

impl Vpmovsxwd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpmovsxwd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::vpmovsxwd(this, dst, src) }
}

impl Vpmovzxbw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vpmovzxbw(this: *mut Self, dst: XMMRegister, src: Operand) {
        Assembler::vpmovzxbw_operand(this, dst, src)
    }
}

impl Vpmovzxbw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpmovzxbw(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::vpmovzxbw(this, dst, src) }
}

impl Vpmovzxdq<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vpmovzxdq(this: *mut Self, dst: XMMRegister, src: Operand) {
        Assembler::vpmovzxdq_operand(this, dst, src)
    }
}

impl Vpmovzxdq<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpmovzxdq(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::vpmovzxdq(this, dst, src) }
}

impl Vpmovzxwd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vpmovzxwd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Assembler::vpmovzxwd_operand(this, dst, src)
    }
}

impl Vpmovzxwd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpmovzxwd(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::vpmovzxwd(this, dst, src) }
}

pub trait Vpextrb<T>: Sized {
    unsafe fn vpextrb(this: *mut Assembler, dst: T, src: XMMRegister, imm8: u8);
}

pub trait Vpextrw<T>: Sized {
    unsafe fn vpextrw(this: *mut Assembler, dst: T, src: XMMRegister, imm8: u8);
}

impl Vpextrb<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vpextrb(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Assembler::vpextrb(this, dst, src, imm8)
    }
}

impl Vpextrb<Register> for Assembler {
    #[inline(always)]
    unsafe fn vpextrb(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Assembler::vpextrb_register(this, dst, src, imm8)
    }
}

impl Vpextrw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vpextrw(this: *mut Self, dst: Operand, src: XMMRegister, imm8: u8) {
        Assembler::vpextrw(this, dst, src, imm8)
    }
}

impl Vpextrw<Register> for Assembler {
    #[inline(always)]
    unsafe fn vpextrw(this: *mut Self, dst: Register, src: XMMRegister, imm8: u8) {
        Assembler::vpextrw_register(this, dst, src, imm8)
    }
}

pub trait Vmovsd<T, U>: Sized {
    unsafe fn vmovsd(this: *mut Assembler, dst: T, src: U);
}

impl Vmovsd<XMMRegister, Operand> for Assembler {
    #[inline(always)]
    unsafe fn vmovsd(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::vmovsd(this, dst, src) }
}

impl Vmovsd<Operand, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vmovsd(this: *mut Self, dst: Operand, src: XMMRegister) { Assembler::vmovsd_operand(this, dst, src) }
}

pub trait Vcvtps2pd<T>: Sized {
    unsafe fn vcvtps2pd(this: *mut Assembler, dst: XMMRegister, src2: T);
}

impl Vcvtps2pd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vcvtps2pd(this: *mut Self, dst: XMMRegister, src2: Operand) {
        Assembler::vcvtps2pd_operand(this, dst, src2)
    }
}

impl Vcvtps2pd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vcvtps2pd(this: *mut Self, dst: XMMRegister, src2: XMMRegister) { Assembler::vcvtps2pd(this, dst, src2) }
}

pub trait Vandps<T>: Sized {
    unsafe fn vandps(this: *mut Assembler, dst: XMMRegister, src1: XMMRegister, src2: T);
}

impl Vandps<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vandps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Assembler::vandps_operand(this, dst, src1, src2)
    }
}

impl Vandps<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vandps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Assembler::vandps(this, dst, src1, src2)
    }
}

pub trait Vaddss<T>: Sized {
    unsafe fn vaddss(this: *mut Assembler, dst: XMMRegister, src1: XMMRegister, src2: T);
}

impl Vaddss<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vaddss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Assembler::vaddss_operand(this, dst, src1, src2)
    }
}

impl Vaddss<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vaddss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Assembler::vaddss(this, dst, src1, src2)
    }
}

pub trait Vaddsd<T>: Sized {
    unsafe fn vaddsd(this: *mut Assembler, dst: XMMRegister, src1: XMMRegister, src2: T);
}

pub trait Vsqrtsd<T>: Sized {
    unsafe fn vsqrtsd(this: *mut Assembler, dst: XMMRegister, src1: XMMRegister, src2: T);
}

impl Vaddsd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vaddsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Assembler::vaddsd_operand(this, dst, src1, src2)
    }
}

impl Vaddsd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vaddsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Assembler::vaddsd(this, dst, src1, src2)
    }
}

impl Vsqrtsd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vsqrtsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        Assembler::vsqrtsd_operand(this, dst, src1, src2)
    }
}

impl Vsqrtsd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vsqrtsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        Assembler::vsqrtsd(this, dst, src1, src2)
    }
}

impl Vpsllw<u8> for Assembler {
    #[inline(always)]
    unsafe fn vpsllw(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Assembler::vpsllw_u8(this, dst, src, imm8)
    }
}

impl Vpsraw<u8> for Assembler {
    #[inline(always)]
    unsafe fn vpsraw(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Assembler::vpsraw_u8(this, dst, src, imm8)
    }
}

impl Vpsrlq<u8> for Assembler {
    #[inline(always)]
    unsafe fn vpsrlq(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Assembler::vpsrlq_u8(this, dst, src, imm8)
    }
}

impl Vpsrlw<u8> for Assembler {
    #[inline(always)]
    unsafe fn vpsrlw(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Assembler::vpsrlw_u8(this, dst, src, imm8)
    }
}

pub trait Vroundss<T>: Sized {
    unsafe fn vroundss(this: *mut Assembler, dst: XMMRegister, src1: XMMRegister, src2: T, mode: RoundingMode);
}

impl Vroundss<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vroundss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mode: RoundingMode) {
        Assembler::vroundss(this, dst, src1, src2, mode)
    }
}

impl Vroundss<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vroundss(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mode: RoundingMode) {
        Assembler::vroundss_operand(this, dst, src1, src2, mode)
    }
}

pub trait Vroundsd<T>: Sized {
    unsafe fn vroundsd(this: *mut Assembler, dst: XMMRegister, src1: XMMRegister, src2: T, mode: RoundingMode);
}

impl Vroundsd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vroundsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mode: RoundingMode) {
        Assembler::vroundsd(this, dst, src1, src2, mode)
    }
}

impl Vroundsd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vroundsd(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mode: RoundingMode) {
        Assembler::vroundsd_operand(this, dst, src1, src2, mode)
    }
}

pub trait Vmovss<T, U>: Sized {
    unsafe fn vmovss(this: *mut Assembler, dst: T, src: U);
}

impl Vmovss<XMMRegister, Operand> for Assembler {
    #[inline(always)]
    unsafe fn vmovss(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::vmovss(this, dst, src) }
}

impl Vmovss<Operand, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vmovss(this: *mut Self, dst: Operand, src: XMMRegister) { Assembler::vmovss_operand(this, dst, src) }
}

pub trait Vmovups<T, U>: Sized {
    unsafe fn vmovups(this: *mut Assembler, dst: T, src: U);
}

impl Vmovups<XMMRegister, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vmovups(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::vmovups(this, dst, src) }
}

impl Vmovups<XMMRegister, Operand> for Assembler {
    #[inline(always)]
    unsafe fn vmovups(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::vmovups_operand(this, dst, src) }
}

impl Vmovups<Operand, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vmovups(this: *mut Self, dst: Operand, src: XMMRegister) {
        Assembler::vmovups_operand_operand(this, dst, src)
    }
}

pub trait Vinsertps<T>: Sized {
    unsafe fn vinsertps(this: *mut Assembler, dst: XMMRegister, src1: XMMRegister, src2: T, imm8: u8);
}

impl Vinsertps<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vinsertps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, imm8: u8) {
        Assembler::vinsertps(this, dst, src1, src2, imm8)
    }
}

impl Vinsertps<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vinsertps(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, imm8: u8) {
        Assembler::vinsertps_operand(this, dst, src1, src2, imm8)
    }
}

pub trait Vpshuflw<T>: Sized {
    unsafe fn vpshuflw(this: *mut Assembler, dst: XMMRegister, src: T, imm8: u8);
}

impl Vpshuflw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpshuflw(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Assembler::vpshuflw(this, dst, src, imm8)
    }
}

impl Vpshuflw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vpshuflw(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Assembler::vpshuflw_operand(this, dst, src, imm8)
    }
}

pub trait Vpshufhw<T>: Sized {
    unsafe fn vpshufhw(this: *mut Assembler, dst: XMMRegister, src: T, imm8: u8);
}

impl Vpshufhw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpshufhw(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Assembler::vpshufhw(this, dst, src, imm8)
    }
}

impl Vpshufhw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vpshufhw(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Assembler::vpshufhw_operand(this, dst, src, imm8)
    }
}

pub trait Vpblendw<T>: Sized {
    unsafe fn vpblendw(this: *mut Assembler, dst: XMMRegister, src1: XMMRegister, src2: T, mask: u8);
}

impl Vpblendw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vpblendw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister, mask: u8) {
        Assembler::vpblendw(this, dst, src1, src2, mask)
    }
}

impl Vpblendw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vpblendw(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand, mask: u8) {
        Assembler::vpblendw_operand(this, dst, src1, src2, mask)
    }
}

pub trait EmitAdd<T, U>: Sized {
    unsafe fn emit_add(this: *mut Assembler, dst: T, src: U, size: i32);
}

impl EmitAdd<Register, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_add(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_add(this, dst, src, size)
    }
}

impl EmitAdd<Register, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_add(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Assembler::emit_add_immediate(this, dst, src, size)
    }
}

impl EmitAdd<Register, Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_add(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_add_operand(this, dst, src, size)
    }
}

impl EmitAdd<Operand, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_add(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Assembler::emit_add_operand_operand(this, dst, src, size)
    }
}

impl EmitAdd<Operand, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_add(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Assembler::emit_add_operand_operand_immediate(this, dst, src, size)
    }
}

pub trait EmitAdc<T>: Sized {
    unsafe fn emit_adc(this: *mut Assembler, dst: Register, src: T, size: i32);
}

impl EmitAdc<Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_adc(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Assembler::emit_adc_immediate(this, dst, src, size)
    }
}

impl EmitAdc<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_adc(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_adc_operand(this, dst, src, size)
    }
}

pub trait EmitAnd<T>: Sized {
    unsafe fn emit_and(this: *mut Assembler, dst: Register, src: T, size: i32);
}

impl EmitAnd<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_and(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_and(this, dst, src, size)
    }
}

pub trait EmitAnd_2<T, U>: Sized {
    unsafe fn emit_and(this: *mut Assembler, dst: T, src: U, size: i32);
}

impl EmitAnd_2<Register, Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_and(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_and_operand(this, dst, src, size)
    }
}

impl EmitAnd<Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_and(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Assembler::emit_and_immediate(this, dst, src, size)
    }
}

impl EmitAnd_2<Operand, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_and(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Assembler::emit_and_operand_operand(this, dst, src, size)
    }
}

pub trait EmitCmp<T, U>: Sized {
    unsafe fn emit_cmp(this: *mut Assembler, dst: T, src: U, size: i32);
}

impl EmitCmp<Register, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_cmp(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_cmp(this, dst, src, size)
    }
}

pub trait EmitAlignedCmp<T, U>: Sized {
    unsafe fn emit_aligned_cmp(this: *mut Assembler, dst: T, src: U, size: i32);
}

impl EmitAlignedCmp<Register, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_aligned_cmp(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_aligned_cmp(this, dst, src, size)
    }
}

impl EmitCmp<Register, Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_cmp(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_cmp_operand(this, dst, src, size)
    }
}

impl EmitAlignedCmp<Register, Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_aligned_cmp(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_aligned_cmp_operand(this, dst, src, size)
    }
}

impl EmitCmp<Operand, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_cmp(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Assembler::emit_cmp_operand_operand(this, dst, src, size)
    }
}

impl EmitAlignedCmp<Operand, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_aligned_cmp(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Assembler::emit_aligned_cmp_operand_operand(this, dst, src, size)
    }
}

impl EmitCmp<Register, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_cmp(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Assembler::emit_cmp_immediate(this, dst, src, size)
    }
}

impl EmitAlignedCmp<Register, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_aligned_cmp(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Assembler::emit_aligned_cmp_immediate(this, dst, src, size)
    }
}

impl EmitCmp<Operand, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_cmp(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Assembler::emit_cmp_operand_operand_immediate(this, dst, src, size)
    }
}

impl EmitAlignedCmp<Operand, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_aligned_cmp(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Assembler::emit_aligned_cmp_operand_operand_immediate(this, dst, src, size)
    }
}

pub trait EmitOr<T, U>: Sized {
    unsafe fn emit_or(this: *mut Assembler, dst: T, src: U, size: i32);
}

impl EmitOr<Register, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_or(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_or(this, dst, src, size)
    }
}

impl EmitOr<Register, Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_or(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_or_operand(this, dst, src, size)
    }
}

impl EmitOr<Register, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_or(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Assembler::emit_or_immediate(this, dst, src, size)
    }
}

impl EmitOr<Operand, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_or(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Assembler::emit_or_operand_operand_immediate(this, dst, src, size)
    }
}

pub trait EmitSbb<T>: Sized {
    unsafe fn emit_sbb(this: *mut Assembler, dst: Register, src: T, size: i32);
}

impl EmitSbb<Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_sbb(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Assembler::emit_sbb_immediate(this, dst, src, size)
    }
}

impl EmitSbb<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_sbb(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_sbb_operand(this, dst, src, size)
    }
}

pub trait EmitSub<T, U>: Sized {
    unsafe fn emit_sub(this: *mut Assembler, dst: T, src: U, size: i32);
}

impl EmitSub<Register, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_sub(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_sub(this, dst, src, size)
    }
}

impl EmitSub<Register, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_sub(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Assembler::emit_sub_immediate(this, dst, src, size)
    }
}

impl EmitSub<Register, Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_sub(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_sub_operand(this, dst, src, size)
    }
}

impl EmitSub<Operand, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_sub(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Assembler::emit_sub_operand_operand(this, dst, src, size)
    }
}

impl EmitSub<Operand, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_sub(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Assembler::emit_sub_operand_operand_immediate(this, dst, src, size)
    }
}

pub trait EmitAlignedTest<T, U>: Sized {
    unsafe fn emit_aligned_test(this: *mut Assembler, op: T, reg: U, size: i32);
}

impl EmitAlignedTest<Register, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_aligned_test(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_aligned_test(this, dst, src, size)
    }
}

impl EmitAlignedTest<Register, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_aligned_test(this: *mut Self, reg: Register, mask: Immediate, size: i32) {
        Assembler::emit_aligned_test_immediate(this, reg, mask, size)
    }
}

impl EmitAlignedTest<Operand, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_aligned_test(this: *mut Self, op: Operand, reg: Register, size: i32) {
        Assembler::emit_aligned_test_operand(this, op, reg, size)
    }
}

impl EmitAlignedTest<Operand, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_aligned_test(this: *mut Self, op: Operand, mask: Immediate, size: i32) {
        Assembler::emit_aligned_test_operand_immediate(this, op, mask, size)
    }
}

impl EmitTest<Register, Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_test(this: *mut Self, reg: Register, op: Operand, size: i32) {
        Assembler::emit_test(this, reg, op, size)
    }
}

impl EmitAlignedTest<Register, Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_aligned_test(this: *mut Self, reg: Register, op: Operand, size: i32) {
        Assembler::emit_aligned_test_operand_register(this, reg, op, size)
    }
}

pub trait EmitXor<T>: Sized {
    unsafe fn emit_xor(this: *mut Assembler, dst: Register, src: T, size: i32);
}

impl EmitXor<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_xor(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_xor(this, dst, src, size)
    }
}

pub trait EmitXor_2<T, U>: Sized {
    unsafe fn emit_xor(this: *mut Assembler, dst: T, src: U, size: i32);
}

impl EmitXor_2<Register, Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_xor(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_xor_operand(this, dst, src, size)
    }
}

impl EmitXor<Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_xor(this: *mut Self, dst: Register, src: Immediate, size: i32) {
        Assembler::emit_xor_immediate(this, dst, src, size)
    }
}

impl EmitXor_2<Operand, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_xor(this: *mut Self, dst: Operand, src: Immediate, size: i32) {
        Assembler::emit_xor_operand_operand(this, dst, src, size)
    }
}

/// Helper class that ensures that there is enough space for generating
/// instructions and relocation information.  The constructor makes
/// sure that there is enough space and (in debug mode) the destructor
/// checks that we did not generate too much.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnsureSpace {
    pub assembler: *mut Assembler,
}

impl EnsureSpace {
    #[inline(always)]
    pub unsafe fn new(assembler: *mut Assembler) -> Self {
        let this = Self { assembler };
        if Assembler::buffer_overflow(this.assembler) {
            Assembler::grow_buffer(this.assembler);
        }
        this
    }
}

impl CpuFeatures {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn supports_optimizer() -> bool { true }
}

pub trait EmitRex64<T>: Sized {
    unsafe fn emit_rex_64(this: *mut Assembler, reg: Register, rm_reg: T);
}

impl Assembler {
    // -----------------------------------------------------------------------------
    // Implementation of Assembler

    #[inline]
    pub unsafe fn emit_rex_64_with_reg(this: *mut Self, reg: Register, rm_reg: Register) {
        Self::emit(this, (0x48 | (reg.high_bit() << 2) | rm_reg.high_bit()) as u8);
    }
}

impl EmitRex64<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_rex_64(this: *mut Self, reg: Register, rm_reg: Register) {
        Assembler::emit_rex_64_with_reg(this, reg, rm_reg)
    }
}

impl Assembler {
    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of both register codes.
    /// High bit of reg goes to REX.R, high bit of rm_reg goes to REX.B.
    /// REX.W is set.
    #[inline]
    pub unsafe fn emit_rex_64_with_reg_xmm_register(this: *mut Self, reg: XMMRegister, rm_reg: Register) {
        Self::emit(this, (0x48 | ((reg.base.code() & 8) as i32 >> 1) | (rm_reg.base.code() as i32 >> 3)) as u8);
    }

    #[inline]
    pub unsafe fn emit_rex_64_with_reg_xmm_register_register(this: *mut Self, reg: Register, rm_reg: XMMRegister) {
        Self::emit(this, (0x48 | ((reg.base.code() & 8) as i32 >> 1) | (rm_reg.base.code() as i32 >> 3)) as u8);
    }

    #[inline]
    pub unsafe fn emit_rex_64_with_reg_xmm_register_xmm_register(
        this: *mut Self,
        reg: XMMRegister,
        rm_reg: XMMRegister,
    ) {
        Self::emit(this, (0x48 | ((reg.base.code() & 8) as i32 >> 1) | (rm_reg.base.code() as i32 >> 3)) as u8);
    }

    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of the destination, index, and base register codes.
    /// The high bit of reg is used for REX.R, the high bit of op's base
    /// register is used for REX.B, and the high bit of op's index register
    /// is used for REX.X.  REX.W is set.
    #[inline]
    pub unsafe fn emit_rex_64_with_reg_operand(this: *mut Self, reg: Register, op: Operand) {
        Self::emit(this, 0x48 | ((reg.high_bit() as u8) << 2) | op.rex());
    }
}

impl EmitRex64<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_rex_64(this: *mut Self, reg: Register, op: Operand) {
        Assembler::emit_rex_64_with_reg_operand(this, reg, op)
    }
}

impl Assembler {
    #[inline]
    pub unsafe fn emit_rex_64_with_reg_xmm_register_operand(this: *mut Self, reg: XMMRegister, op: Operand) {
        Self::emit(this, 0x48 | ((reg.base.code() & 8) as i32 >> 1) as u8 | op.rex());
    }
}

pub trait EmitRex64_2<T>: Sized {
    unsafe fn emit_rex_64(this: *mut Assembler, rm_reg: T);
}

impl Assembler {
    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of the register code.
    /// The high bit of register is used for REX.B.
    /// REX.W is set and REX.R and REX.X are clear.
    #[inline]
    pub unsafe fn emit_rex_64_with_rm_reg(this: *mut Self, rm_reg: Register) {
        Self::emit(this, (0x48 | rm_reg.high_bit()) as u8);
    }
}

impl EmitRex64_2<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_rex_64(this: *mut Self, rm_reg: Register) { Assembler::emit_rex_64_with_rm_reg(this, rm_reg) }
}

impl Assembler {
    /// Emits a REX prefix that encodes a 64-bit operand size and
    /// the top bit of the index and base register codes.
    /// The high bit of op's base register is used for REX.B, and the high
    /// bit of op's index register is used for REX.X.
    /// REX.W is set and REX.R clear.
    #[inline]
    pub unsafe fn emit_rex_64_with_op(this: *mut Self, op: Operand) { Self::emit(this, 0x48 | op.rex()); }
}

impl EmitRex64_2<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_rex_64(this: *mut Self, op: Operand) { Assembler::emit_rex_64_with_op(this, op) }
}

pub trait EmitRex32<T>: Sized {
    unsafe fn emit_rex_32(this: *mut Assembler, reg: Register, rm_reg: T);
}

impl Assembler {
    /// High bit of reg goes to REX.R, high bit of rm_reg goes to REX.B.
    /// REX.W is clear.
    #[inline]
    pub unsafe fn emit_rex_32_with_rm_reg(this: *mut Self, reg: Register, rm_reg: Register) {
        Self::emit(this, (0x40 | (reg.high_bit() << 2) | rm_reg.high_bit()) as u8);
    }
}

impl EmitRex32<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_rex_32(this: *mut Self, reg: Register, rm_reg: Register) {
        Assembler::emit_rex_32_with_rm_reg(this, reg, rm_reg)
    }
}

impl Assembler {
    /// The high bit of reg is used for REX.R, the high bit of op's base
    /// register is used for REX.B, and the high bit of op's index register
    /// is used for REX.X.  REX.W is cleared.
    #[inline]
    pub unsafe fn emit_rex_32_with_op(this: *mut Self, reg: Register, op: Operand) {
        Self::emit(this, 0x40 | ((reg.high_bit() as u8) << 2) | op.rex());
    }
}

impl EmitRex32<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_rex_32(this: *mut Self, reg: Register, op: Operand) { Assembler::emit_rex_32_with_op(this, reg, op) }
}

impl Assembler {
    /// High bit of rm_reg goes to REX.B.
    /// REX.W, REX.R and REX.X are clear.
    #[inline]
    pub unsafe fn emit_rex_32(this: *mut Self, rm_reg: Register) { Self::emit(this, (0x40 | rm_reg.high_bit()) as u8); }
}

pub trait EmitOptionalRex32<T>: Sized {
    unsafe fn emit_optional_rex_32(this: *mut Assembler, reg: Register, rm_reg: T);
}

impl Assembler {
    /// High bit of reg goes to REX.R, high bit of rm_reg goes to REX.B.
    /// REX.W is cleared.  If no REX bits are set, no byte is emitted.
    #[inline]
    pub unsafe fn emit_optional_rex_32_with_rm_reg(this: *mut Self, reg: Register, rm_reg: Register) {
        let rex_bits = ((reg.high_bit() << 2) | rm_reg.high_bit()) as u8;
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }
}

impl EmitOptionalRex32<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_optional_rex_32(this: *mut Self, reg: Register, rm_reg: Register) {
        Assembler::emit_optional_rex_32_with_rm_reg(this, reg, rm_reg)
    }
}

impl Assembler {
    /// The high bit of reg is used for REX.R, the high bit of op's base
    /// register is used for REX.B, and the high bit of op's index register
    /// is used for REX.X.  REX.W is cleared.  If no REX bits are set, nothing
    /// is emitted.
    #[inline]
    pub unsafe fn emit_optional_rex_32_with_op(this: *mut Self, reg: Register, op: Operand) {
        let rex_bits = ((reg.high_bit() as u8) << 2) | op.rex();
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }
}

impl EmitOptionalRex32<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_optional_rex_32(this: *mut Self, reg: Register, op: Operand) {
        Assembler::emit_optional_rex_32_with_op(this, reg, op)
    }
}

impl Assembler {
    /// As for emit_optional_rex_32(Register, Operand), except that
    /// the register is an XMM register.
    #[inline]
    pub unsafe fn emit_optional_rex_32_xmm_register_with_op(this: *mut Self, reg: XMMRegister, op: Operand) {
        let rex_bits = ((reg.base.code() & 8) as i32 >> 1) as u8 | op.rex();
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }

    /// As for emit_optional_rex_32(Register, Register), except that
    /// the registers are XMM registers.
    #[inline]
    pub unsafe fn emit_optional_rex_32_xmm_register_with_base(this: *mut Self, reg: XMMRegister, base: XMMRegister) {
        let rex_bits = (((reg.base.code() & 8) as i32 >> 1) | ((base.base.code() & 8) as i32 >> 3)) as u8;
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }

    /// As for emit_optional_rex_32(Register, Register), except that
    /// one of the registers is an XMM registers.
    #[inline]
    pub unsafe fn emit_optional_rex_32_xmm_register_with_base_register(
        this: *mut Self,
        reg: XMMRegister,
        base: Register,
    ) {
        let rex_bits = (((reg.base.code() & 8) as i32 >> 1) | ((base.base.code() & 8) as i32 >> 3)) as u8;
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }

    /// As for emit_optional_rex_32(Register, Register), except that
    /// one of the registers is an XMM registers.
    #[inline]
    pub unsafe fn emit_optional_rex_32_with_base(this: *mut Self, reg: Register, base: XMMRegister) {
        let rex_bits = (((reg.base.code() & 8) as i32 >> 1) | ((base.base.code() & 8) as i32 >> 3)) as u8;
        if rex_bits != 0 {
            Self::emit(this, 0x40 | rex_bits);
        }
    }
}

pub trait EmitOptionalRex32_2<T>: Sized {
    unsafe fn emit_optional_rex_32(this: *mut Assembler, rm_reg: T);
}

impl Assembler {
    /// Optionally do as emit_rex_32(Register) if the register number has
    /// the high bit set.
    #[inline]
    pub unsafe fn emit_optional_rex_32(this: *mut Self, rm_reg: Register) {
        if rm_reg.high_bit() != 0 {
            Self::emit(this, 0x41);
        }
    }
}

impl EmitOptionalRex32_2<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_optional_rex_32(this: *mut Self, rm_reg: Register) { Assembler::emit_optional_rex_32(this, rm_reg) }
}

impl Assembler {
    #[inline]
    pub unsafe fn emit_optional_rex_32_xmm_register(this: *mut Self, rm_reg: XMMRegister) {
        if rm_reg.high_bit() != 0 {
            Self::emit(this, 0x41);
        }
    }

    /// Optionally do as emit_rex_32(Operand) if the operand register
    /// numbers have a high bit set.
    #[inline]
    pub unsafe fn emit_optional_rex_32_operand(this: *mut Self, op: Operand) {
        if op.rex() != 0 {
            Self::emit(this, 0x40 | op.rex());
        }
    }
}

impl EmitOptionalRex32_2<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_optional_rex_32(this: *mut Self, op: Operand) { Assembler::emit_optional_rex_32_operand(this, op) }
}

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
    pub unsafe fn emit_rex2_or_optional_rex_8(this: *mut Self, byte_reg: Register, m: Rex2MapID) {
        if !byte_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            Self::emit_rex2_or_rex_32(this, byte_reg, m);
        } else {
            // The only operand is one of al, bl, cl, dl: no REX/REX2 prefix is needed.
            Self::emit_legacy_map_escape(this, m);
        }
    }

    #[inline]
    pub unsafe fn emit_rex2_or_optional_rex_8_operand(this: *mut Self, byte_reg: Register, op: Operand, m: Rex2MapID) {
        if !byte_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            Self::emit_rex2_or_rex_32_p2::<Operand>(this, byte_reg, op, m);
        } else {
            Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, byte_reg, op, m);
        }
    }

    /// Both registers are byte operands and the only operands: no REX/REX2 prefix
    /// is emitted if both are one of al, bl, cl, dl (the 0F escape still is, for
    /// map 1).
    #[inline]
    pub unsafe fn emit_rex2_or_optional_rex_8_register(
        this: *mut Self,
        byte_reg: Register,
        byte_rm_reg: Register,
        m: Rex2MapID,
    ) {
        if !byte_reg.is_byte_register() || !byte_rm_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            Self::emit_rex2_or_rex_32_p2::<Register>(this, byte_reg, byte_rm_reg, m);
        } else {
            // Both operands are one of al, bl, cl, dl: no REX/REX2 prefix is needed.
            Self::emit_legacy_map_escape(this, m);
        }
    }

    /// Only {byte_rm_reg} is a byte operand ({reg} is a full-width register), as
    /// in movzx/movsx from a byte register.
    #[inline]
    pub unsafe fn emit_rex2_or_optional_rex_8_rm(this: *mut Self, reg: Register, byte_rm_reg: Register, m: Rex2MapID) {
        if !byte_rm_reg.is_byte_register() {
            // Register is not one of al, bl, cl, dl.  Its encoding needs REX.
            Self::emit_rex2_or_rex_32_p2::<Register>(this, reg, byte_rm_reg, m);
        } else {
            Self::emit_optional_rex2_or_rex_32_register::<Register>(this, reg, byte_rm_reg, m);
        }
    }

    /// byte 1 of 3-byte VEX
    #[inline]
    pub unsafe fn emit_vex3_byte1(this: *mut Self, reg: XMMRegister, rm: XMMRegister, m: LeadingOpcode) {
        let rxb = (!((reg.high_bit() << 2) | rm.high_bit()) as u8) << 5;
        Self::emit(this, rxb | m as u8);
    }

    /// byte 1 of 3-byte VEX
    #[inline]
    pub unsafe fn emit_vex3_byte1_operand(this: *mut Self, reg: XMMRegister, rm: Operand, m: LeadingOpcode) {
        let rxb = !(((reg.high_bit() as u8) << 2) | rm.rex()) << 5;
        Self::emit(this, rxb | m as u8);
    }

    /// byte 1 of 2-byte VEX
    #[inline]
    pub unsafe fn emit_vex2_byte1(
        this: *mut Self,
        reg: XMMRegister,
        v: XMMRegister,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
    ) {
        // The 2-byte VEX prefix encodes can only address xmm0-15.
        let rv = (!((reg.high_bit() << 4) | v.base.code() as i32) as u8) << 3;
        Self::emit(this, rv | l as u8 | pp as u8);
    }

    /// byte 2 of 3-byte VEX
    #[inline]
    pub unsafe fn emit_vex3_byte2(this: *mut Self, w: VexW, v: XMMRegister, l: AssemblerVectorLength, pp: SIMDPrefix) {
        Self::emit(this, w as u8 | ((!(v.base.code() as u8) & 0xf) << 3) | l as u8 | pp as u8);
    }
}

pub trait EmitVexPrefix<T>: Sized {
    unsafe fn emit_vex_prefix(
        this: *mut Assembler,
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
    #[inline]
    pub unsafe fn emit_vex_prefix(
        this: *mut Self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: XMMRegister,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
    ) {
        if rm.high_bit() != 0 || mm != Self::_0_F || !matches!(w, VexW::W0) {
            Self::emit_vex3_byte0(this);
            Self::emit_vex3_byte1(this, reg, rm, mm);
            Self::emit_vex3_byte2(this, w, vreg, l, pp);
        } else {
            Self::emit_vex2_byte0(this);
            Self::emit_vex2_byte1(this, reg, vreg, l, pp);
        }
    }
}

impl EmitVexPrefix<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn emit_vex_prefix(
        this: *mut Self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: XMMRegister,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
    ) {
        Assembler::emit_vex_prefix(this, reg, vreg, rm, l, pp, mm, w)
    }
}

impl Assembler {
    #[inline]
    pub unsafe fn emit_vex_prefix_register(
        this: *mut Self,
        reg: Register,
        vreg: Register,
        rm: Register,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
    ) {
        let ireg = RegisterBase::<XMMRegister>::from_code(reg.base.code());
        let ivreg = RegisterBase::<XMMRegister>::from_code(vreg.base.code());
        let irm = RegisterBase::<XMMRegister>::from_code(rm.base.code());
        Self::emit_vex_prefix(this, ireg, ivreg, irm, l, pp, mm, w);
    }

    #[inline]
    pub unsafe fn emit_vex_prefix_operand(
        this: *mut Self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: Operand,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
    ) {
        if rm.rex() != 0 || mm != Self::_0_F || !matches!(w, VexW::W0) {
            Self::emit_vex3_byte0(this);
            Self::emit_vex3_byte1_operand(this, reg, rm, mm);
            Self::emit_vex3_byte2(this, w, vreg, l, pp);
        } else {
            Self::emit_vex2_byte0(this);
            Self::emit_vex2_byte1(this, reg, vreg, l, pp);
        }
    }
}

impl EmitVexPrefix<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_vex_prefix(
        this: *mut Self,
        reg: XMMRegister,
        vreg: XMMRegister,
        rm: Operand,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
    ) {
        Assembler::emit_vex_prefix_operand(this, reg, vreg, rm, l, pp, mm, w)
    }
}

impl Assembler {
    #[inline]
    pub unsafe fn emit_vex_prefix_register_operand(
        this: *mut Self,
        reg: Register,
        vreg: Register,
        rm: Operand,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        mm: LeadingOpcode,
        w: VexW,
    ) {
        let ireg = RegisterBase::<XMMRegister>::from_code(reg.base.code());
        let ivreg = RegisterBase::<XMMRegister>::from_code(vreg.base.code());
        Self::emit_vex_prefix_operand(this, ireg, ivreg, rm, l, pp, mm, w);
    }

    /// Emit the vector-form EVEX prefix (reuses emit_evex_byte0() above). Shared
    /// by any EVEX-encoded feature (AVX10, APX).
    /// Vector-form EVEX prefix, shared by AVX10.1 and APX.
    #[inline]
    pub unsafe fn emit_evex_byte1(this: *mut Self, reg: XMMRegister, rm: XMMRegister, m: LeadingOpcode) {
        let rxb = (!((reg.high_bit() << 2) | (rm.bit4() << 1) | rm.high_bit()) as u8) << 5;
        let r1 = if reg.bit4() != 0 { 0i32 } else { 0x10i32 } as u8;
        Self::emit(this, rxb | r1 | m as u8);
    }

    #[inline]
    pub unsafe fn emit_evex_byte1_operand(this: *mut Self, reg: XMMRegister, rm: Operand, m: LeadingOpcode) {
        // Same base/index EGPR routing as the APX legacy-extended EVEX prefix; the
        // only vector-specific field here is the 3-bit map id (m).
        let r3 = (!reg.high_bit() & 1) as u8;
        let x3b3 = !rm.rex() & 3;
        let r4 = (!reg.bit4() & 1) as u8;
        let b4: u8 = 0;
        Self::emit(
            this,
            (((r3 as LeadingOpcode) << 7)
                | ((x3b3 as LeadingOpcode) << 5)
                | ((r4 as LeadingOpcode) << 4)
                | ((b4 as LeadingOpcode) << 3)
                | m) as u8,
        );
    }

    #[inline]
    pub unsafe fn emit_evex_byte2(this: *mut Self, w: VexW, v: XMMRegister, pp: SIMDPrefix) {
        // Register-direct r/m (ModRM.mod == 3): EVEX.U must be 1.
        Self::emit(this, w as u8 | ((!(v.base.code() as u8) & 0xf) << 3) | 4 | pp as u8);
    }

    #[inline]
    pub unsafe fn emit_evex_byte2_operand(this: *mut Self, w: VexW, v: XMMRegister, rm: Operand, pp: SIMDPrefix) {
        let u: u8 = 1;
        Self::emit(this, w as u8 | ((!(v.base.code() as u8) & 0xf) << 3) | (u << 2) | pp as u8);
    }

    /// TODO(fanchen): support b(broadcast).
    #[inline]
    pub unsafe fn emit_evex_byte3(
        this: *mut Self,
        l: AssemblerVectorLength,
        v: XMMRegister,
        aaa: OpMask,
        z: MaskingType,
    ) {
        let v1 = if v.bit4() != 0 { 0i32 } else { 8i32 } as u8;
        Self::emit(this, z as u8 | ((l as u8) << 3) | v1 | aaa as u8);
    }

    #[inline]
    pub unsafe fn emit_evex_prefix(
        this: *mut Self,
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
        Self::emit_evex_byte0(this);
        Self::emit_evex_byte1(this, reg, rm, mm);
        Self::emit_evex_byte2(this, w, vreg, pp);
        Self::emit_evex_byte3(this, l, vreg, aaa, z);
    }

    #[inline]
    pub unsafe fn emit_evex_prefix_operand(
        this: *mut Self,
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
        Self::emit_evex_byte0(this);
        Self::emit_evex_byte1_operand(this, reg, rm, mm);
        Self::emit_evex_byte2_operand(this, w, vreg, rm, pp);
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
        (read_unaligned_value::<i32>(pc) as usize).wrapping_add(pc).wrapping_add(4)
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
            WritableJitAllocation::write_unaligned_value::<i32>(
                jit_allocation,
                pc,
                Self::relative_target_offset(target, pc),
            );
        } else {
            write_unaligned_value::<i32>(pc, Self::relative_target_offset(target, pc));
        }
        if !matches!(icache_flush_mode, ICacheFlushMode::SKIP_ICACHE_FLUSH) {
            flush_instruction_cache(pc, size_of::<i32>());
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
    ) {
        WritableJitAllocation::write_unaligned_value::<usize>(jit_allocation, pc, target);
    }

    #[inline]
    pub unsafe fn code_target_object_handle_at(this: *mut Self, pc: usize) -> DirectHandle<Code> {
        DirectHandle::<Code>::from_handle(AssemblerBase::get_code_target(
            this as *const AssemblerBase,
            read_unaligned_value::<i32>(pc) as isize,
        ))
    }

    #[inline]
    pub unsafe fn compressed_embedded_object_handle_at(this: *mut Self, pc: usize) -> DirectHandle<HeapObject> {
        DirectHandle::<HeapObject>::from_handle(AssemblerBase::get_embedded_object(
            this as *const AssemblerBase,
            read_unaligned_value::<u32>(pc) as usize,
        ))
    }

    /// During code generation builtin targets in PC-relative call/jump
    /// instructions are temporarily encoded as builtin ID until the generated
    /// code is moved into the code space.
    #[inline]
    pub unsafe fn target_builtin_at(pc: usize) -> Builtin {
        let builtin_id = read_unaligned_value::<i32>(pc);
        builtin_id
    }

    /// Read/modify the uint32 constant used at pc.
    #[inline]
    pub unsafe fn uint32_constant_at(pc: usize, constant_pool: usize) -> u32 { read_unaligned_value::<u32>(pc) }

    #[inline]
    pub unsafe fn set_uint32_constant_at(
        pc: usize,
        constant_pool: usize,
        new_constant: u32,
        jit_allocation: *mut WritableJitAllocation,
        icache_flush_mode: ICacheFlushMode,
    ) {
        if !jit_allocation.is_null() {
            WritableJitAllocation::write_unaligned_value::<u32>(jit_allocation, pc, new_constant);
        } else {
            write_unaligned_value::<u32>(pc, new_constant);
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
    pub unsafe fn apply(this: *mut Self, delta: isize) {
        if RelocInfo::is_code_target((*this).base.rmode)
            || RelocInfo::is_near_builtin_entry((*this).base.rmode)
            || RelocInfo::is_wasm_stub_call((*this).base.rmode)
        {
            WritableJitAllocation::write_unaligned_value::<i32>(
                (*this).jit_allocation,
                (*this).base.pc,
                read_unaligned_value::<i32>((*this).base.pc).wrapping_sub(delta as i32),
            );
        } else if RelocInfo::is_internal_reference((*this).base.rmode) {
            // Absolute code pointer inside code object moves with the code object.
            WritableJitAllocation::write_unaligned_value::<usize>(
                (*this).jit_allocation,
                (*this).base.pc,
                read_unaligned_value::<usize>((*this).base.pc).wrapping_add(delta as usize),
            );
        }
    }
}

impl RelocInfo {
    /// this relocation applies to;
    /// can only be called if is_code_target(rmode)
    #[inline(always)]
    pub unsafe fn target_address(this: *mut Self) -> usize {
        Assembler::target_address_at((*this).pc, (*this).constant_pool)
    }

    /// Read the address of the word containing the target_address in an
    /// instruction stream.  What this means exactly is architecture-independent.
    /// The only architecture-independent user of this function is the serializer.
    /// The serializer uses it to find out how many raw bytes of instruction to
    /// output before the next target.  Architecture-independent code shouldn't
    /// dereference the pointer it gets back from this.
    #[inline(always)]
    pub unsafe fn target_address_address(this: *mut Self) -> usize { (*this).pc }

    /// Returns the address of the constant pool entry where the target address
    /// is held.  This should only be called if is_in_constant_pool returns true.
    #[inline(always)]
    pub unsafe fn constant_pool_entry_address(this: *mut Self) -> usize { unreachable!() }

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
        if Self::is_coded_specially(this) {
            Assembler::SPECIAL_TARGET_SIZE
        } else if Self::is_compressed_embedded_object((*this).rmode) {
            TAGGED_SIZE
        } else {
            SYSTEM_POINTER_SIZE
        }
    }

    /// Cage base value is used for decompressing compressed embedded references.
    #[inline(always)]
    pub unsafe fn target_object(this: *mut Self) -> TaggedHeapObject {
        if Self::is_compressed_embedded_object((*this).rmode) {
            let compressed = read_unaligned_value::<u32>((*this).pc);
            let obj = TaggedObject::with_o(V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged(compressed));
            return cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj);
        }
        cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(read_unaligned_value::<usize>(
            (*this).pc,
        )))
    }

    #[inline(always)]
    pub unsafe fn target_object_handle(this: *mut Self, origin: *mut Assembler) -> DirectHandle<HeapObject> {
        if Self::is_code_target((*this).rmode) {
            DirectHandle::<HeapObject>::from_direct_handle_code(Assembler::code_target_object_handle_at(
                origin,
                (*this).pc,
            ))
        } else {
            if Self::is_compressed_embedded_object((*this).rmode) {
                return Assembler::compressed_embedded_object_handle_at(origin, (*this).pc);
            }
            DirectHandle::<HeapObject>::from_handle(cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(
                read_unaligned_value_3::<Handle<Object>>((*this).pc),
            ))
        }
    }

    /// Read the reference in the instruction this relocation
    /// applies to; can only be called if rmode is EXTERNAL_REFERENCE.
    #[inline(always)]
    pub unsafe fn target_external_reference(this: *mut Self) -> usize { read_unaligned_value::<usize>((*this).pc) }
}

impl WritableRelocInfo {
    #[inline(always)]
    pub unsafe fn set_target_external_reference(this: *mut Self, target: usize, icache_flush_mode: ICacheFlushMode) {
        WritableJitAllocation::write_unaligned_value::<usize>((*this).jit_allocation, (*this).base.pc, target);
        if !matches!(icache_flush_mode, ICacheFlushMode::SKIP_ICACHE_FLUSH) {
            flush_instruction_cache((*this).base.pc, size_of::<usize>());
        }
    }

    #[inline(always)]
    pub unsafe fn set_wasm_code_pointer(this: *mut Self, target: usize) {
        WritableJitAllocation::write_unaligned_value::<usize>((*this).jit_allocation, (*this).base.pc, target);
    }
}

impl RelocInfo {
    #[inline(always)]
    pub unsafe fn wasm_code_pointer_table_entry(this: *const Self) -> WasmCodePointer {
        WasmCodePointer::with_value(read_unaligned_value::<u32>((*this).pc))
    }
}

impl WritableRelocInfo {
    #[inline(always)]
    pub unsafe fn set_wasm_code_pointer_table_entry(
        this: *mut Self,
        target: WasmCodePointer,
        icache_flush_mode: ICacheFlushMode,
    ) {
        WritableJitAllocation::write_unaligned_value::<u32>((*this).jit_allocation, (*this).base.pc, target.value());
        if !matches!(icache_flush_mode, ICacheFlushMode::SKIP_ICACHE_FLUSH) {
            flush_instruction_cache((*this).base.pc, size_of::<usize>());
        }
    }
}

impl RelocInfo {
    /// Read the reference in the instruction this relocation
    /// applies to; can only be called if rmode is INTERNAL_REFERENCE.
    #[inline(always)]
    pub unsafe fn target_internal_reference(this: *mut Self) -> usize { read_unaligned_value::<usize>((*this).pc) }

    /// Return the JSDispatchHandle this relocation applies to;
    /// can only be called if rmode is JS_DISPATCH_HANDLE.
    #[inline(always)]
    pub unsafe fn js_dispatch_handle(this: *mut Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        read_unaligned_value_2::<StrongAlias<JSDispatchHandleAliasTag, u32>>((*this).pc)
    }
}

impl WritableRelocInfo {
    /// Use this overload only when an InstructionStream host is not available.
    #[inline(always)]
    pub unsafe fn set_target_object(this: *mut Self, target: TaggedHeapObject, icache_flush_mode: ICacheFlushMode) {
        if RelocInfo::is_compressed_embedded_object((*this).base.rmode) {
            // We must not compress pointers to objects outside of the main pointer
            // compression cage as we wouldn't be able to decompress them with the
            // correct cage base.
            let tagged = V8HeapCompressionSchemeImpl::<MainCage>::compress_object(target.base.ptr());
            WritableJitAllocation::write_unaligned_value::<u32>((*this).jit_allocation, (*this).base.pc, tagged);
        } else {
            WritableJitAllocation::write_unaligned_value::<usize>(
                (*this).jit_allocation,
                (*this).base.pc,
                target.base.ptr(),
            );
        }
        if !matches!(icache_flush_mode, ICacheFlushMode::SKIP_ICACHE_FLUSH) {
            flush_instruction_cache((*this).base.pc, size_of::<usize>());
        }
    }
}

impl RelocInfo {
    /// Decodes builtin ID encoded as a PC-relative offset. This encoding is used
    /// during code generation of call/jump with NEAR_BUILTIN_ENTRY.
    #[inline(always)]
    pub unsafe fn target_builtin_at(this: *mut Self, origin: *mut Assembler) -> Builtin {
        Assembler::target_builtin_at((*this).pc)
    }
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
pub unsafe fn cpu_features_from_compiler() -> EnumSet<CpuFeature, u32> {
    // Use compiler-defined macros to detect CPU features enabled by -march flags.
    // These macros are set by Clang/GCC based on the target architecture.
    // Note: SSE2 and CMOV are baseline x64 requirements and not in the enum.
    let mut features = EnumSet::<CpuFeature, u32>::new_cpu_feature();
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::SAHF);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::SSE3);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::SSSE3);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::SSE4_1);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::SSE4_2);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::AVX);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::AVX2);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::FMA3);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::F16C);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::BMI1);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::BMI2);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::LZCNT);
    EnumSet::<CpuFeature, u32>::add_cpu_feature(&raw mut features, CpuFeature::POPCNT);
    features
}

impl CpuFeatures {
    /// Platform-dependent implementation.
    pub unsafe fn probe_impl(cross_compile: bool) {
        // Only use statically determined features for cross compile (snapshot).
        if cross_compile {
            EnumSet::<CpuFeature, u32>::bitor_assign_cpu_feature(
                CPU_FEATURES_SUPPORTED.p(),
                cpu_features_from_compiler(),
            );
            return;
        }
        rt::local!(cpu = CPU::construct());
        // SSE2 support is mandatory.
        rt::check!(CPU::has_sse2(cpu), v8_fatal, c"cpu.has_sse2()");
        // CMOV support is mandatory.
        rt::check!(CPU::has_cmov(cpu), v8_fatal, c"cpu.has_cmov()");
        if CPU::has_sse42(cpu) {
            Self::set_supported(CpuFeature::SSE4_2);
        }
        if CPU::has_sse41(cpu) {
            Self::set_supported(CpuFeature::SSE4_1);
        }
        if CPU::has_ssse3(cpu) {
            Self::set_supported(CpuFeature::SSSE3);
        }
        if CPU::has_sse3(cpu) {
            Self::set_supported(CpuFeature::SSE3);
        }
        if CPU::has_f16c(cpu) {
            Self::set_supported(CpuFeature::F16C);
        }
        if CPU::has_avx(cpu) && CPU::has_osxsave(cpu) && os_has_avx_support() {
            Self::set_supported(CpuFeature::AVX);
            if CPU::has_avx2(cpu) {
                Self::set_supported(CpuFeature::AVX2);
            }
            if CPU::has_avx_vnni(cpu) {
                Self::set_supported(CpuFeature::AVX_VNNI);
            }
            if CPU::has_avx_vnni_int8(cpu) {
                Self::set_supported(CpuFeature::AVX_VNNI_INT8);
            }
            if CPU::has_fma3(cpu) {
                Self::set_supported(CpuFeature::FMA3);
            }
        }
        // SAHF is not generally available in long mode.
        if CPU::has_sahf(cpu) && (*V8_FLAGS.p()).enable_sahf.to_bool() {
            Self::set_supported(CpuFeature::SAHF);
        }
        if CPU::has_bmi1(cpu) && (*V8_FLAGS.p()).enable_bmi1.to_bool() {
            Self::set_supported(CpuFeature::BMI1);
        }
        if CPU::has_bmi2(cpu) && (*V8_FLAGS.p()).enable_bmi2.to_bool() {
            Self::set_supported(CpuFeature::BMI2);
        }
        if CPU::has_lzcnt(cpu) && (*V8_FLAGS.p()).enable_lzcnt.to_bool() {
            Self::set_supported(CpuFeature::LZCNT);
        }
        if CPU::has_popcnt(cpu) && (*V8_FLAGS.p()).enable_popcnt.to_bool() {
            Self::set_supported(CpuFeature::POPCNT);
        }
        if strcmp((*V8_FLAGS.p()).mcpu.to_str(), c"auto".as_ptr()) == 0 {
            if CPU::is_atom(cpu) {
                Self::set_supported(CpuFeature::INTEL_ATOM);
            }
        } else if strcmp((*V8_FLAGS.p()).mcpu.to_str(), c"atom".as_ptr()) == 0 {
            Self::set_supported(CpuFeature::INTEL_ATOM);
        }
        if CPU::has_intel_jcc_erratum(cpu) && (*V8_FLAGS.p()).intel_jcc_erratum_mitigation.to_bool() {
            Self::set_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION);
        }
        // Ensure that supported cpu features make sense. E.g. it is wrong to support
        // AVX but not SSE4_2, if we have --enable-avx and --no-enable-sse4-2, the
        // code above would set AVX to supported, and SSE4_2 to unsupported, then the
        // checks below will set AVX to unsupported.
        if !(*V8_FLAGS.p()).enable_sse3.to_bool() {
            Self::set_unsupported(CpuFeature::SSE3);
        }
        if !(*V8_FLAGS.p()).enable_ssse3.to_bool() || !Self::is_supported(CpuFeature::SSE3) {
            Self::set_unsupported(CpuFeature::SSSE3);
        }
        if !(*V8_FLAGS.p()).enable_sse4_1.to_bool() || !Self::is_supported(CpuFeature::SSSE3) {
            Self::set_unsupported(CpuFeature::SSE4_1);
        }
        if !(*V8_FLAGS.p()).enable_sse4_2.to_bool() || !Self::is_supported(CpuFeature::SSE4_1) {
            Self::set_unsupported(CpuFeature::SSE4_2);
        }
        if !(*V8_FLAGS.p()).enable_avx.to_bool() || !Self::is_supported(CpuFeature::SSE4_2) {
            Self::set_unsupported(CpuFeature::AVX);
        }
        if !(*V8_FLAGS.p()).enable_avx2.to_bool() || !Self::is_supported(CpuFeature::AVX) {
            Self::set_unsupported(CpuFeature::AVX2);
        }
        if !(*V8_FLAGS.p()).enable_avx_vnni.to_bool() || !Self::is_supported(CpuFeature::AVX) {
            Self::set_unsupported(CpuFeature::AVX_VNNI);
        }
        if !(*V8_FLAGS.p()).enable_avx_vnni_int8.to_bool() || !Self::is_supported(CpuFeature::AVX) {
            Self::set_unsupported(CpuFeature::AVX_VNNI_INT8);
        }
        if !(*V8_FLAGS.p()).enable_fma3.to_bool() || !Self::is_supported(CpuFeature::AVX) {
            Self::set_unsupported(CpuFeature::FMA3);
        }
        if !(*V8_FLAGS.p()).enable_f16c.to_bool() || !Self::is_supported(CpuFeature::AVX) {
            Self::set_unsupported(CpuFeature::F16C);
        }
        // Set a static value on whether Simd is supported.
        // This variable is only used for certain archs to query SupportWasmSimd128()
        // at runtime in builtins using an extern ref. Other callers should use
        // CpuFeatures::SupportWasmSimd128().
        *SUPPORTS_SIMD_128.p() = Self::supports_simd128();
        if CPU::has_cetss(cpu) {
            Self::set_supported(CpuFeature::CETSS);
        }
        // The static variable is used for codegen of certain CETSS instructions.
        *SUPPORTS_CETSS.p() = Self::is_supported(CpuFeature::CETSS) && OS::is_hardware_enforced_shadow_stacks_enabled();
    }

    pub unsafe fn print_information() {
        Self::probe(false);
        rt::printf(c"CPU features: SSE3=%d SSSE3=%d SSE4_1=%d SSE4_2=%d SAHF=%d AVX=%d AVX2=%d AVX_VNNI=%d AVX_VNNI_INT8=%d FMA3=%d F16C=%d BMI1=%d BMI2=%d LZCNT=%d POPCNT=%d APX_F=%d AVX10_1=%d ATOM=%d\n".as_ptr(), rt::va!(Self::is_supported(CpuFeature::SSE3) as i32, Self::is_supported(CpuFeature::SSSE3) as i32, Self::is_supported(CpuFeature::SSE4_1) as i32, Self::is_supported(CpuFeature::SSE4_2) as i32, Self::is_supported(CpuFeature::SAHF) as i32, Self::is_supported(CpuFeature::AVX) as i32, Self::is_supported(CpuFeature::AVX2) as i32, Self::is_supported(CpuFeature::AVX_VNNI) as i32, Self::is_supported(CpuFeature::AVX_VNNI_INT8) as i32, Self::is_supported(CpuFeature::FMA3) as i32, Self::is_supported(CpuFeature::F16C) as i32, Self::is_supported(CpuFeature::BMI1) as i32, Self::is_supported(CpuFeature::BMI2) as i32, Self::is_supported(CpuFeature::LZCNT) as i32, Self::is_supported(CpuFeature::POPCNT) as i32, Self::is_supported(CpuFeature::APX_F) as i32, Self::is_supported(CpuFeature::AVX10_1) as i32, Self::is_supported(CpuFeature::INTEL_ATOM) as i32));
    }
}

impl RelocInfo {
    // -----------------------------------------------------------------------------
    // Implementation of RelocInfo

    pub unsafe fn wasm_call_tag(this: *const Self) -> u32 { read_unaligned_value::<u32>((*this).pc) }
}

impl Operand {
    // -----------------------------------------------------------------------------
    // Implementation of Operand

    /// Offset from existing memory operand.
    /// Offset is added to existing displacement as 32-bit signed values and
    /// this must not overflow.
    pub unsafe fn construct_with_operand(this: *mut Self, operand: Self, offset: i32) {
        (*this).memory = MemoryOperand { is_label_operand: false, rex: 0, buf: [0; 6], len: 1 };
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
            disp_value = read_unaligned_value::<i32>(
                (&raw const (*Self::memory(&raw const operand)).buf as *const u8).offset(disp_offset as isize) as usize,
            );
        } else if mode == 0x40 {
            // Mode 1: Byte displacement.
            disp_value = *(&raw const (*Self::memory(&raw const operand)).buf as *const u8).offset(disp_offset as isize)
                as i8 as i32;
        }
        // Write new operand with same registers, but with modified displacement.
        disp_value = disp_value.wrapping_add(offset);
        (*this).memory.rex = (*Self::memory(&raw const operand)).rex;
        if !is_int8(disp_value as isize) || is_baseless {
            // Need 32 bits of displacement, mode 2 or mode 1 with register rbp/r13.
            (*this).memory.buf[0] = (modrm & 0x3F) | if is_baseless { 0i32 } else { 0x80i32 } as u8;
            (*this).memory.len = (disp_offset + 4) as usize;
            write_unaligned_value::<i32>(
                (&raw mut (*this).memory.buf as *mut u8).offset(disp_offset as isize) as usize,
                disp_value,
            );
        } else if disp_value != 0 || base_reg == 5 {
            // Need 8 bits of displacement.
            (*this).memory.buf[0] = (modrm & 0x3F) | 0x40; // Mode 1.
            (*this).memory.len = (disp_offset + 1) as usize;
            *(&raw mut (*this).memory.buf as *mut u8).offset(disp_offset as isize) = disp_value as u8;
        } else {
            // Need no displacement.
            (*this).memory.buf[0] = modrm & 0x3F; // Mode 0.
            (*this).memory.len = disp_offset as usize;
        }
        if has_sib {
            (*this).memory.buf[1] = (*Self::memory(&raw const operand)).buf[1];
        }
    }

    /// Checks whether either base or index register is the given register.
    /// Does not check the "reg" part of the Operand.
    pub unsafe fn address_uses_register(this: *const Self, reg: Register) -> bool {
        let code = reg.base.code() as i32;
        // Start with only low three bits of base register. Initial decoding
        // doesn't distinguish on the REX.B bit.
        let mut base_code = ((*this).memory.buf[0] & 7) as i32;
        if base_code == RSP.base.code() as i32 {
            // SIB byte present in buf[1].
            // Check the index register from the SIB byte + REX.X prefix.
            let index_code = (((*this).memory.buf[1] as i32 >> 3) & 7) | ((((*this).memory.rex & 2) as i32) << 2);
            // Index code (including REX.X) of 0x04 (rsp) means no index register.
            if index_code != RSP.base.code() as i32 && index_code == code {
                return true;
            }
            // Add REX.B to get the full base register code.
            base_code = ((*this).memory.buf[1] & 7) as i32 | ((((*this).memory.rex & 1) as i32) << 3);
            // A base register of 0x05 (rbp) with mod = 0 means no base register.
            if base_code == RBP.base.code() as i32 && ((*this).memory.buf[0] & 0xC0) == 0 {
                return false;
            }
            code == base_code
        } else {
            // A base register with low bits of 0x05 (rbp or r13) and mod = 0 means
            // no base register.
            if base_code == RBP.base.code() as i32 && ((*this).memory.buf[0] & 0xC0) == 0 {
                return false;
            }
            base_code |= (((*this).memory.rex & 1) as i32) << 3;
            code == base_code
        }
    }
}

impl Assembler {
    pub unsafe fn patch_in_heap_number_request(this: *mut Self, pc: usize, heap_number: Handle<HeapNumber>) {
        write_unaligned_value_2::<Handle<HeapNumber>>(pc, heap_number);
    }
}

impl ConstPool {
    /// Adds a shared entry to entries. Returns true if this is not the first time
    /// we add this entry, false otherwise.
    /// Partial Constant Pool.
    pub unsafe fn add_shared_entry(this: *mut Self, data: usize, offset: i32) -> bool {
        let existing = MultimapI32::find(&raw mut (*this).entries, &raw const data);
        if eq::<usize, i32, TreeNodeI32Usize>(existing, MultimapI32::end(&raw mut (*this).entries)) {
            MultimapI32::insert(
                &raw mut (*this).entries,
                make_pair::<usize, i32>(data, offset.wrapping_add(Self::MOVE_IMM64_OFFSET)),
            );
            return false;
        }
        // Make sure this is called with strictly ascending offsets.
        MultimapI32::insert(
            &raw mut (*this).entries,
            make_pair::<usize, i32>(data, offset.wrapping_add(Self::MOVE_RIP_RELATIVE_DISP_OFFSET)),
        );
        true
    }

    /// Returns true when partial constant pool is valid for this entry.
    pub unsafe fn try_record_entry(this: *mut Self, data: isize, mode: RelocInfoMode) -> bool {
        if !(*V8_FLAGS.p()).partial_constant_pool.to_bool() {
            return false;
        }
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
        let offset = AssemblerBase::pc_offset((*this).assm as *const AssemblerBase);
        Self::add_shared_entry(this, raw_data, offset)
    }

    /// Check if the instruction is a rip-relative move.
    pub unsafe fn is_move_rip_relative(this: *mut Self, instr: usize) -> bool {
        (read_unaligned_value::<u32>(instr) & Self::MOVE_RIP_RELATIVE_MASK) == Self::MOVE_RIP_RELATIVE_INSTR
    }

    /// Discard any pending pool entries.
    pub unsafe fn clear(this: *mut Self) { MultimapI32::clear(&raw mut (*this).entries); }

    pub unsafe fn patch_entries(this: *mut Self) {
        let mut iter = MultimapI32::begin(&raw mut (*this).entries);
        if eq::<usize, i32, TreeNodeI32Usize>(iter, MultimapI32::end(&raw mut (*this).entries)) {
            return;
        }
        // Read off the first value/offset pair before starting the loop proper.
        let mut first_entry_of_range =
            pair::<usize, i32>::from_pair_2(*__map_iterator::<TreeIteratorI32Usize>::deref(&raw const iter));
        while {
            let p = __map_iterator::<TreeIteratorI32Usize>::inc(&raw mut iter)
                as *const __map_iterator<TreeIteratorI32Usize>;
            let a = MultimapI32::end(&raw mut (*this).entries);
            ne::<usize, i32, TreeNodeI32Usize>(*p, a)
        } {
            // Check if we've entered a new set of values.
            if first_entry_of_range.first != (*__map_iterator::<TreeIteratorI32Usize>::arrow(&raw const iter)).first {
                // Make sure that this iterator is both the (exclusive) end of the
                // previous value's equal range, and the start of this value's equal
                // range.
                pair::<usize, i32>::assign_usize(
                    &raw mut first_entry_of_range,
                    __map_iterator::<TreeIteratorI32Usize>::deref(&raw const iter),
                );
                continue;
            }
            let constant_entry_offset = first_entry_of_range.second;
            let disp32 = constant_entry_offset.wrapping_sub(
                (*__map_iterator::<TreeIteratorI32Usize>::arrow(&raw const iter))
                    .second
                    .wrapping_add(Self::RIP_RELATIVE_DISP_SIZE),
            );
            let disp_addr = Assembler::addr_at(
                (*this).assm,
                (*__map_iterator::<TreeIteratorI32Usize>::arrow(&raw const iter)).second,
            );
            // Check if the instruction is actually a rip-relative move.
            // The displacement of the rip-relative move should be 0 before patching.
            write_unaligned_value::<i32>(disp_addr, disp32);
        }
        Self::clear(this);
    }
}

impl Assembler {
    /// Patch entries for partial constant pool.
    pub unsafe fn patch_const_pool(this: *mut Self) {
        // There is nothing to do if there are no pending entries.
        if ConstPool::is_empty(&raw const (*this).constpool) {
            return;
        }
        ConstPool::patch_entries(&raw mut (*this).constpool);
    }

    /// Check if use partial constant pool for this rmode.
    pub unsafe fn use_const_pool_for(rmode: RelocInfoMode) -> bool {
        if !(*V8_FLAGS.p()).partial_constant_pool.to_bool() {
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
    pub unsafe fn construct(this: *mut Self, options: *const AssemblerOptions, mut buffer: UniquePtrAssemblerBuffer) {
        let _buffer = rt::guard(&raw mut buffer);
        AssemblerBase::construct(
            this as *mut AssemblerBase,
            options,
            UniquePtrAssemblerBuffer::new_move(&raw mut buffer),
        );
        (*this).base.vptr = &raw const ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).reloc_info_writer = RelocInfoWriter::new();
        (*this).internal_reference_positions = deque::<i32>::new();
        ConstPool::construct(&raw mut (*this).constpool, this);
        (*this).builtin_jump_table_info_writer = JumpTableInfoWriter::new();
        RelocInfoWriter::reposition(
            &raw mut (*this).reloc_info_writer,
            (*this).base.buffer_start.offset({
                let object = (*this).base.buffer.arrow() as *const AssemblerBuffer;
                ((**(object as *const *const AssemblerBufferVtable)).size)(object)
            } as isize),
            (*this).base.pc,
        );
        if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            AssemblerBase::enable_cpu_feature(this as *mut AssemblerBase, CpuFeature::SSE4_1);
        }
        if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            AssemblerBase::enable_cpu_feature(this as *mut AssemblerBase, CpuFeature::SSSE3);
        }
        if CpuFeatures::is_supported(CpuFeature::SSSE3) {
            AssemblerBase::enable_cpu_feature(this as *mut AssemblerBase, CpuFeature::SSE3);
        }
    }

    /// Convenience wrapper for allocating with an Isolate.
    pub unsafe fn get_code_isolate(this: *mut Self, isolate: *mut Isolate, desc: *mut CodeDesc) {
        Self::get_code(this, Isolate::main_thread_local_isolate(isolate), desc);
    }

    pub unsafe fn get_code_with_safepoint_table_builder(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        desc: *mut CodeDesc,
        safepoint_table_builder: *mut SafepointTableBuilderBase,
        handler_table_offset: i32,
    ) {
        // As a crutch to avoid having to add manual Align calls wherever we use a
        // raw workflow to create InstructionStream objects (mostly in tests), add
        // another Align call here. It does no harm - the end of the InstructionStream
        // object is aligned to the (larger) CODE_ALIGNMENT anyways.
        // TODO(jgruber): Consider moving responsibility for proper alignment to
        // metadata table builders (safepoint, handler, constant pool, code
        // comments).
        Self::data_align(this, InstructionStream::METADATA_ALIGNMENT);
        Self::patch_const_pool(this);
        let code_comments_size = Self::write_code_comments(this);
        let builtin_jump_table_info_size = Self::write_builtin_jump_table_infos(this);
        // At this point overflow() may be true, but the gap ensures
        // that we are still not overlapping instructions and relocation info.
        AssemblerBase::allocate_and_install_requested_heap_numbers(this as *mut AssemblerBase, isolate);
        // Set up code descriptor.
        // TODO(jgruber): Reconsider how these offsets and sizes are maintained up to
        // this point to make CodeDesc initialization less fiddly.

        let instruction_size = AssemblerBase::pc_offset(this as *const AssemblerBase);
        let builtin_jump_table_info_offset = instruction_size.wrapping_sub(builtin_jump_table_info_size);
        let code_comments_offset = builtin_jump_table_info_offset.wrapping_sub(code_comments_size);
        let constant_pool_offset = code_comments_offset - CONSTANT_POOL_SIZE;
        let handler_table_offset2: i32 =
            if handler_table_offset == Self::NO_HANDLER_TABLE { constant_pool_offset } else { handler_table_offset };
        let safepoint_table_offset: i32 = if safepoint_table_builder == *NO_SAFEPOINT_TABLE.p() {
            handler_table_offset2
        } else {
            (*safepoint_table_builder).safepoint_table_offset()
        };
        let reloc_info_offset = rt::ptr_diff(RelocInfoWriter::pos(&raw const (*this).reloc_info_writer), {
            let object = (*this).base.buffer.arrow() as *const AssemblerBuffer;
            ((**(object as *const *const AssemblerBufferVtable)).start)(object)
        }) as i32;
        CodeDesc::initialize(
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

pub const CONSTANT_POOL_SIZE: i32 = 0;

impl Assembler {
    pub unsafe fn finalize_jump_optimization_info(this: *mut Self) {
        // Collection stage
        let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
        if !jump_opt.is_null() && JumpOptimizationInfo::is_collecting(jump_opt) {
            let dict = &raw mut (*jump_opt).may_optimizable_farjmp;
            let num = VectorJumpInfo::size(&raw const (*jump_opt).farjmps) as i32;
            if num != 0 && MapJumpInfo::empty(dict) {
                let mut can_opt = false;
                let mut i: i32 = 0;
                while i < num {
                    let mut jmp_info = *VectorJumpInfo::index(&raw mut (*jump_opt).farjmps, i as usize);
                    let disp = Self::long_at(this, jmp_info.pos.wrapping_add(jmp_info.opcode_size)) as i32;
                    if is_int8(disp as isize) {
                        jmp_info.distance = disp;
                        *MapJumpInfo::index_6(dict, &raw const i) = jmp_info;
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
    pub unsafe fn align(this: *mut Self, m: i32) {
        let delta = m.wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase) & m.wrapping_sub(1))
            & m.wrapping_sub(1);
        Self::nop_with_n(this, delta);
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
    pub unsafe fn align_for_jcc_erratum(this: *mut Self, inst_size: i32) {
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
        let jcc_erratum_alignment: i32 = 32;
        let delta = jcc_erratum_alignment - (AssemblerBase::pc_offset(this as *const AssemblerBase) & (32 - 1));
        if delta <= inst_size {
            Self::nop_with_n(this, delta);
        }
    }

    /// Aligns code to something that's optimal for a jump target for the platform.
    pub unsafe fn code_target_align(this: *mut Self) {
        Self::align(this, 16); // Preferred alignment of jump targets on x64.
        let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
        if !jump_opt.is_null() && JumpOptimizationInfo::is_collecting(jump_opt) {
            *MapI32I32PairAllocator::index_move_3(
                &raw mut (*jump_opt).align_pos_size,
                &mut AssemblerBase::pc_offset(this as *const AssemblerBase),
            ) = 16;
        }
    }

    pub unsafe fn loop_header_align(this: *mut Self) {
        Self::align(this, 64); // Preferred alignment of loop header on x64.
        let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
        if !jump_opt.is_null() && JumpOptimizationInfo::is_collecting(jump_opt) {
            *MapI32I32PairAllocator::index_move_3(
                &raw mut (*jump_opt).align_pos_size,
                &mut AssemblerBase::pc_offset(this as *const AssemblerBase),
            ) = 64;
        }
    }

    pub unsafe fn is_nop(addr: usize) -> bool {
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

    pub unsafe fn is_jmp_rel(addr: usize) -> bool {
        let a = addr as *mut u8;
        *a == 0xEB || *a == 0xE9
    }

    /// labels
    /// void print(Label* L);
    pub unsafe fn bind_to(this: *mut Self, l: *mut Label, pos: i32) {
        if (*l).is_linked() {
            let mut current = (*l).pos();
            let mut next = Self::long_at(this, current) as i32;
            while next != current {
                if current >= 4 && Self::long_at(this, current - 4) == 0 {
                    // Absolute address.
                    let imm64 = (*this).base.buffer_start.offset(pos as isize) as usize as isize;
                    write_unaligned_value::<isize>(Self::addr_at(this, current - 4), imm64);
                    deque::<i32>::push_back_move::<128>(
                        &raw mut (*this).internal_reference_positions,
                        &mut (current - 4),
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
            if current >= 4 && Self::long_at(this, current - 4) == 0 {
                // Absolute address.
                let imm64 = (*this).base.buffer_start.offset(pos as isize) as usize as isize;
                write_unaligned_value::<isize>(Self::addr_at(this, current - 4), imm64);
                deque::<i32>::push_back_move::<128>(&raw mut (*this).internal_reference_positions, &mut (current - 4));
            } else {
                // Relative address, relative to point after address.
                let imm32 = pos.wrapping_sub(current.wrapping_add(size_of::<i32>() as i32));
                Self::long_at_put(this, current, imm32 as u32);
            }
        }
        while (*l).is_near_linked() {
            let fixup_pos = (*l).near_link_pos();
            let offset_to_next = *(Self::addr_at(this, fixup_pos) as *mut i8) as i32;
            let disp = pos.wrapping_sub(fixup_pos.wrapping_add(size_of::<i8>() as i32));
            check!(is_int8(disp as isize), c"is_int8(disp)");
            Self::set_byte_at(this, fixup_pos, disp as u8);
            if offset_to_next < 0 {
                Label::link_to(l, fixup_pos.wrapping_add(offset_to_next), LabelDistance::Near);
            } else {
                Label::unuse_near(l);
            }
        }
        // Optimization stage
        let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
        if !jump_opt.is_null() && JumpOptimizationInfo::is_optimizing(jump_opt) {
            let it = MapI32Vector::find(&raw mut (*jump_opt).label_farjmp_maps, &raw const l);
            if ne::<*mut Label, VectorI32Allocator, TreeNodeI32Vector>(
                it,
                MapI32Vector::end(&raw mut (*jump_opt).label_farjmp_maps),
            ) {
                let pos_vector = &raw mut (*__map_iterator::<TreeIteratorI32Vector>::arrow(&raw const it)).second;
                for fixup_pos in
                    rt::values(VectorI32Allocator::begin(pos_vector).__i, VectorI32Allocator::end(pos_vector).__i)
                {
                    let disp = pos.wrapping_sub(fixup_pos.wrapping_add(size_of::<i8>() as i32));
                    check!(is_int8(disp as isize), c"is_int8(disp)");
                    Self::set_byte_at(this, fixup_pos, disp as u8);
                }
                MapI32Vector::erase_tree_iterator_value_type___tree_iterator___map_iterator(
                    &raw mut (*jump_opt).label_farjmp_maps,
                    it,
                );
            }
        }
        Label::bind_to(l, pos);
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
    pub unsafe fn bind(this: *mut Self, l: *mut Label) {
        Self::bind_to(this, l, AssemblerBase::pc_offset(this as *const AssemblerBase));
    }

    /// record the position of jmp/jcc instruction
    pub unsafe fn record_farjmp_position(this: *mut Self, l: *mut Label, pos: i32) {
        let pos_vector = MapI32Vector::index(
            &raw mut (*AssemblerBase::jump_optimization_info(this as *mut AssemblerBase)).label_farjmp_maps,
            &raw const l,
        );
        VectorI32Allocator::push_back(pos_vector, pos);
    }

    pub unsafe fn is_optimizable_farjmp(this: *mut Self, idx: i32) -> bool {
        if AssemblerBase::predictable_code_size(this as *const AssemblerBase) {
            return false;
        }
        let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
        check!(JumpOptimizationInfo::is_optimizing(jump_opt), c"jump_opt->is_optimizing()");
        let dict = &raw mut (*jump_opt).may_optimizable_farjmp;
        let it = MapJumpInfo::find_2(dict, &raw const idx);
        if ne::<i32, JumpInfo, TreeNodeJumpInfo>(it, MapJumpInfo::end_3(dict)) {
            let record_jmp_info = (*__map_iterator::<TreeIteratorJumpInfo>::arrow(&raw const it)).second;
            let record_pos = record_jmp_info.pos;
            // 4 bytes for jmp rel32 operand.
            let operand_size: i32 = 4;
            let record_dest = record_jmp_info
                .pos
                .wrapping_add(record_jmp_info.opcode_size)
                .wrapping_add(operand_size)
                .wrapping_add(record_jmp_info.distance);
            let max_align_in_jmp_range = JumpOptimizationInfo::max_align_in_range(jump_opt, record_pos, record_dest);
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
    pub unsafe fn grow_buffer(this: *mut Self) {
        // Compute new buffer size.
        let object = (*this).base.buffer.arrow() as *const AssemblerBuffer;
        let old_size: i32 = ((**(object as *const *const AssemblerBufferVtable)).size)(object);
        let new_size = AssemblerBase::compute_new_buffer_size(this as *mut AssemblerBase, BufferGrowthStrategy::Double);
        // Set up new buffer.
        let object_2 = (*this).base.buffer.arrow();
        rt::scoped!(
            UniquePtrAssemblerBuffer,
            new_buffer = ((**(object_2 as *const *const AssemblerBufferVtable)).grow)(object_2, new_size)
        );
        let object_3 = new_buffer.arrow() as *const AssemblerBuffer;
        let new_start: *mut u8 = ((**(object_3 as *const *const AssemblerBufferVtable)).start)(object_3);
        // Copy the data.
        let pc_delta: isize = rt::ptr_diff(new_start, (*this).base.buffer_start);
        let rc_delta: isize =
            rt::ptr_diff(new_start.offset(new_size as isize), (*this).base.buffer_start.offset(old_size as isize));
        let reloc_size = rt::ptr_diff(
            (*this).base.buffer_start.offset(old_size as isize),
            RelocInfoWriter::pos(&raw const (*this).reloc_info_writer),
        ) as usize;
        mem_move(
            new_start as *mut rt::c_void,
            (*this).base.buffer_start as *const rt::c_void,
            AssemblerBase::pc_offset(this as *const AssemblerBase) as usize,
        );
        mem_move(
            RelocInfoWriter::pos(&raw const (*this).reloc_info_writer).offset(rc_delta) as *mut rt::c_void,
            RelocInfoWriter::pos(&raw const (*this).reloc_info_writer) as *const rt::c_void,
            reloc_size,
        );
        // Switch buffers.
        UniquePtrAssemblerBuffer::assign_move::<(), ()>(&raw mut (*this).base.buffer, &raw mut new_buffer);
        (*this).base.buffer_start = new_start;
        (*this).base.pc = (*this).base.pc.offset(pc_delta);
        RelocInfoWriter::reposition(
            &raw mut (*this).reloc_info_writer,
            RelocInfoWriter::pos(&raw const (*this).reloc_info_writer).offset(rc_delta),
            RelocInfoWriter::last_pc(&raw const (*this).reloc_info_writer).offset(pc_delta),
        );
        // Relocate internal references.
        let mut begin = deque::<i32>::begin::<128>(&raw mut (*this).internal_reference_positions);
        let end = deque::<i32>::end::<128>(&raw mut (*this).internal_reference_positions);
        while !crate::lib::deque::eq::<i32>(begin, end) {
            let pos = *begin.deref();
            let p = (*this).base.buffer_start.offset(pos as isize) as usize;
            write_unaligned_value::<isize>(p, read_unaligned_value::<isize>(p).wrapping_add(pc_delta));
            DequeIteratorI32Ref::inc::<128>(&raw mut begin);
        }
    }

    /// Emit the ModR/M byte, and optionally the SIB byte and
    /// 1- or 4-byte offset for a memory operand.
    /// Also used to encode a three-bit opcode extension into the ModR/M byte.
    pub unsafe fn emit_operand_i32(this: *mut Self, code: i32, adr: Operand) {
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
        let dst = (*this).base.pc as usize;
        if length > 4 {
            // Length is 5 or 6.
            // Copy range [0, 3] and [len-2, len-1] (might overlap).
            let mut lower_four_bytes = read_unaligned_value::<u32>(src);
            lower_four_bytes |= opcode_extension as u32;
            let upper_two_bytes = read_unaligned_value::<u16>(src.wrapping_add(length).wrapping_sub(2));
            write_unaligned_value::<u16>(dst.wrapping_add(length).wrapping_sub(2), upper_two_bytes);
            write_unaligned_value::<u32>(dst, lower_four_bytes);
        } else {
            // Length is in [1, 3].
            let mut first_byte = read_unaligned_value::<u8>(src);
            first_byte |= opcode_extension;
            if length != 1 {
                // Copy bytes [len-2, len-1].
                let upper_two_bytes = read_unaligned_value::<u16>(src.wrapping_add(length).wrapping_sub(2));
                write_unaligned_value::<u16>(dst.wrapping_add(length).wrapping_sub(2), upper_two_bytes);
            }
            write_unaligned_value::<u8>(dst, first_byte);
        }
        (*this).base.pc = (*this).base.pc.add(length);
    }

    /// Emit a RIP-relative operand.
    /// Also used to encode a three-bit opcode extension into the ModR/M byte.
    #[inline(never)]
    pub unsafe fn emit_label_operand(this: *mut Self, code: i32, label: *mut Label, addend: i32) {
        let v = (*this).base.pc;
        (*this).base.pc = v.add(1);
        *v = (5 | (code << 3)) as u8;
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
                LabelDistance::Far,
            );
        } else {
            let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
            Self::emitl(this, current as u32);
            Label::link_to(label, current, LabelDistance::Far);
        }
    }

    // Assembler Instruction implementations.

    pub unsafe fn arithmetic_op(this: *mut Self, opcode: u8, reg: Register, op: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Operand>(this, reg, op, size, Rex2MapID::Rex2Map0);
        Self::emit(this, opcode);
        Self::emit_operand(this, reg, op);
    }

    /// Operate on operands/registers with pointer size, 32-bit or 64-bit size.
    pub unsafe fn arithmetic_op_register(this: *mut Self, opcode: u8, reg: Register, rm_reg: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Register>(this, reg, rm_reg, size, Rex2MapID::Rex2Map0);
        Self::emit(this, opcode);
        Self::emit_modrm(this, reg, rm_reg);
    }

    pub unsafe fn arithmetic_op_16(this: *mut Self, opcode: u8, reg: Register, rm_reg: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_register::<Register>(this, reg, rm_reg, Rex2MapID::Rex2Map0);
        Self::emit(this, opcode);
        Self::emit_modrm(this, reg, rm_reg);
    }

    pub unsafe fn arithmetic_op_16_operand(this: *mut Self, opcode: u8, reg: Register, rm_reg: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, reg, rm_reg, Rex2MapID::Rex2Map0);
        Self::emit(this, opcode);
        Self::emit_operand(this, reg, rm_reg);
    }

    pub unsafe fn arithmetic_op_8(this: *mut Self, opcode: u8, reg: Register, op: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_operand(this, reg, op, Rex2MapID::Rex2Map0);
        Self::emit(this, opcode);
        Self::emit_operand(this, reg, op);
    }

    /// Emit machine code for one of the operations ADD, ADC, SUB, SBC,
    /// AND, OR, XOR, or CMP.  The encodings of these operations are all
    /// similar, differing just in the opcode or in the reg field of the
    /// ModR/M byte.
    pub unsafe fn arithmetic_op_8_register(this: *mut Self, opcode: u8, reg: Register, rm_reg: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_register(this, reg, rm_reg, Rex2MapID::Rex2Map0);
        Self::emit(this, opcode);
        Self::emit_modrm(this, reg, rm_reg);
    }

    /// Operate on operands/registers with pointer size, 32-bit or 64-bit size.
    pub unsafe fn immediate_arithmetic_op(this: *mut Self, subcode: u8, dst: Register, src: Immediate, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Register>(this, dst, size, Rex2MapID::Rex2Map0);
        if is_int8(src.value as isize) && RelocInfo::is_no_info(src.rmode) {
            Self::emit(this, 0x83);
            Self::emit_modrm_i32(this, subcode as i32, dst);
            Self::emit(this, src.value as u8);
        } else if dst.base.eq(RAX.base) {
            Self::emit(this, 5 | (subcode << 3));
            Self::emit_immediate(this, src);
        } else {
            Self::emit(this, 0x81);
            Self::emit_modrm_i32(this, subcode as i32, dst);
            Self::emit_immediate(this, src);
        }
    }

    pub unsafe fn immediate_arithmetic_op_operand(
        this: *mut Self,
        subcode: u8,
        dst: Operand,
        src: Immediate,
        size: i32,
    ) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Operand>(this, dst, size, Rex2MapID::Rex2Map0);
        if is_int8(src.value as isize) && RelocInfo::is_no_info(src.rmode) {
            Self::emit(this, 0x83);
            Self::emit_operand_i32(this, subcode as i32, dst);
            Self::emit(this, src.value as u8);
        } else {
            Self::emit(this, 0x81);
            Self::emit_operand_i32(this, subcode as i32, dst);
            Self::emit_immediate(this, src);
        }
    }

    /// Operate on a word in memory or register.
    pub unsafe fn immediate_arithmetic_op_16(this: *mut Self, subcode: u8, dst: Register, src: Immediate) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66); // Operand size override prefix.
        Self::emit_optional_rex2_or_rex_32::<Register>(this, dst, Rex2MapID::Rex2Map0);
        if is_int8(src.value as isize) {
            Self::emit(this, 0x83);
            Self::emit_modrm_i32(this, subcode as i32, dst);
            Self::emit(this, src.value as u8);
        } else if dst.base.eq(RAX.base) {
            Self::emit(this, 5 | (subcode << 3));
            Self::emitw(this, src.value as u16);
        } else {
            Self::emit(this, 0x81);
            Self::emit_modrm_i32(this, subcode as i32, dst);
            Self::emitw(this, src.value as u16);
        }
    }

    pub unsafe fn immediate_arithmetic_op_16_operand(this: *mut Self, subcode: u8, dst: Operand, src: Immediate) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66); // Operand size override prefix.
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, dst, Rex2MapID::Rex2Map0);
        if is_int8(src.value as isize) {
            Self::emit(this, 0x83);
            Self::emit_operand_i32(this, subcode as i32, dst);
            Self::emit(this, src.value as u8);
        } else {
            Self::emit(this, 0x81);
            Self::emit_operand_i32(this, subcode as i32, dst);
            Self::emitw(this, src.value as u16);
        }
    }

    pub unsafe fn immediate_arithmetic_op_8(this: *mut Self, subcode: u8, dst: Operand, src: Immediate) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, dst, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x80);
        Self::emit_operand_i32(this, subcode as i32, dst);
        Self::emit(this, src.value as u8);
    }

    /// Operate on a byte in memory or register.
    pub unsafe fn immediate_arithmetic_op_8_register(this: *mut Self, subcode: u8, dst: Register, src: Immediate) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8(this, dst, Rex2MapID::Rex2Map0);
        if dst.base.eq(RAX.base) {
            Self::emit(this, 4 | (subcode << 3));
            Self::emit(this, src.value as u8);
        } else {
            Self::emit(this, 0x80);
            Self::emit_modrm_i32(this, subcode as i32, dst);
            Self::emit(this, src.value as u8);
        }
    }

    pub unsafe fn shift_immediate(this: *mut Self, dst: Register, shift_amount: Immediate, subcode: i32, size: i32) {
        EnsureSpace::new(this);
        if shift_amount.value == 1 {
            Self::emit_rex2_or_rex_p1::<Register>(this, dst, size, Rex2MapID::Rex2Map0);
            Self::emit(this, 0xD1);
            Self::emit_modrm_i32(this, subcode, dst);
        } else {
            Self::emit_rex2_or_rex_p1::<Register>(this, dst, size, Rex2MapID::Rex2Map0);
            Self::emit(this, 0xC1);
            Self::emit_modrm_i32(this, subcode, dst);
            Self::emit(this, shift_amount.value as u8);
        }
    }

    /// Emit machine code for a shift operation.
    pub unsafe fn shift_operand_immediate(
        this: *mut Self,
        dst: Operand,
        shift_amount: Immediate,
        subcode: i32,
        size: i32,
    ) {
        EnsureSpace::new(this);
        if shift_amount.value == 1 {
            Self::emit_rex2_or_rex_p1::<Operand>(this, dst, size, Rex2MapID::Rex2Map0);
            Self::emit(this, 0xD1);
            Self::emit_operand_i32(this, subcode, dst);
        } else {
            Self::emit_rex2_or_rex_p1::<Operand>(this, dst, size, Rex2MapID::Rex2Map0);
            Self::emit(this, 0xC1);
            Self::emit_operand_i32(this, subcode, dst);
            Self::emit(this, shift_amount.value as u8);
        }
    }

    /// Shift dst by cl % 64 bits.
    pub unsafe fn shift(this: *mut Self, dst: Register, subcode: i32, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Register>(this, dst, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xD3);
        Self::emit_modrm_i32(this, subcode, dst);
    }

    pub unsafe fn shift_operand(this: *mut Self, dst: Operand, subcode: i32, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Operand>(this, dst, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xD3);
        Self::emit_operand_i32(this, subcode, dst);
    }

    /// Bit operations.
    pub unsafe fn bswapl(this: *mut Self, dst: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Register>(this, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xC8i32.wrapping_add(dst.low_bits()) as u8);
    }

    pub unsafe fn bswapq(this: *mut Self, dst: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_p1::<Register>(this, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xC8i32.wrapping_add(dst.low_bits()) as u8);
    }

    /// Uses the low 6 bits in src to select a bit in dst, setting the carry flag
    /// according to its value.  Does not write to dst.
    pub unsafe fn btq(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Operand>(this, src, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xA3);
        Self::emit_operand(this, src, dst);
    }

    /// Uses the low 6 bits in src to select a bit in dst, setting the carry flag
    /// according to its value.  Does not write to dst.
    pub unsafe fn btq_register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Register>(this, src, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xA3);
        Self::emit_modrm(this, src, dst);
    }

    /// Uses the low 5 bits in src to select a bit in dst, setting the carry flag
    /// according to its value.  Does not write to dst.
    pub unsafe fn btl(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_register::<Register>(this, src, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xA3);
        Self::emit_modrm(this, src, dst);
    }

    pub unsafe fn btsq(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Operand>(this, src, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xAB);
        Self::emit_operand(this, src, dst);
    }

    pub unsafe fn btsq_register(this: *mut Self, dst: Register, imm8: Immediate) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_p1::<Register>(this, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBA);
        Self::emit_modrm_i32(this, 5, dst);
        Self::emit(this, imm8.value as u8);
    }

    pub unsafe fn btrq(this: *mut Self, dst: Register, imm8: Immediate) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_p1::<Register>(this, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBA);
        Self::emit_modrm_i32(this, 6, dst);
        Self::emit(this, imm8.value as u8);
    }

    pub unsafe fn bsrl(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn bsrl_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn bsrq(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn bsrq_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn bsfl(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn bsfl_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn bsfq(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn bsfq_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_operand(this, dst, src);
    }
}

pub trait Pblendw<T>: Sized {
    unsafe fn pblendw(this: *mut Assembler, dst: XMMRegister, src: T, mask: u8);
}

impl Assembler {
    pub unsafe fn pblendw(this: *mut Self, dst: XMMRegister, src: Operand, mask: u8) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x0E);
        Self::emit(this, mask);
    }
}

impl Pblendw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn pblendw(this: *mut Self, dst: XMMRegister, src: Operand, mask: u8) {
        Assembler::pblendw(this, dst, src, mask)
    }
}

impl Assembler {
    pub unsafe fn pblendw_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister, mask: u8) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x0E);
        Self::emit(this, mask);
    }
}

impl Pblendw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn pblendw(this: *mut Self, dst: XMMRegister, src: XMMRegister, mask: u8) {
        Assembler::pblendw_xmm_register(this, dst, src, mask)
    }
}

impl Assembler {
    pub unsafe fn palignr(this: *mut Self, dst: XMMRegister, src: Operand, mask: u8) {
        Self::ssse3_instr_operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x0F);
        Self::emit(this, mask);
    }

    pub unsafe fn palignr_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister, mask: u8) {
        Self::ssse3_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x0F);
        Self::emit(this, mask);
    }

    /// Calls
    /// Call near relative 32-bit displacement, relative to next instruction.
    pub unsafe fn call(this: *mut Self, l: *mut Label) {
        EnsureSpace::new(this);
        // 1110 1000 #32-bit disp.
        Self::emit(this, 0xE8);
        if (*l).is_bound() {
            let offset = (*l)
                .pos()
                .wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase))
                .wrapping_sub(size_of::<i32>() as i32);
            Self::emitl(this, offset as u32);
        } else if (*l).is_linked() {
            Self::emitl(this, (*l).pos() as u32);
            Label::link_to(
                l,
                AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(size_of::<i32>() as i32),
                LabelDistance::Far,
            );
        } else {
            let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
            Self::emitl(this, current as u32);
            Label::link_to(l, current, LabelDistance::Far);
        }
    }

    pub unsafe fn call_code(this: *mut Self, target: Handle<Code>, rmode: RelocInfoMode) {
        EnsureSpace::new(this);
        // 1110 1000 #32-bit disp.
        Self::emit(this, 0xE8);
        Self::record_reloc_info(this, rmode, 0);
        let code_target_index = AssemblerBase::add_code_target(this as *mut AssemblerBase, target);
        Self::emitl(this, code_target_index as u32);
    }

    pub unsafe fn near_call(this: *mut Self, disp: isize, rmode: RelocInfoMode) {
        EnsureSpace::new(this);
        // 1110 1000 #32-bit disp.
        Self::emit(this, 0xE8);
        Self::record_reloc_info(this, rmode, 0);
        Self::emitl(this, disp as u32);
    }

    pub unsafe fn near_jmp(this: *mut Self, disp: isize, rmode: RelocInfoMode) {
        EnsureSpace::new(this);
        // 1110 1001 #32-bit disp.
        Self::emit(this, 0xE9);
        if !RelocInfo::is_no_info(rmode) {
            Self::record_reloc_info(this, rmode, 0);
        }
        Self::emitl(this, disp as u32);
    }

    pub unsafe fn near_j(this: *mut Self, cc: Condition, disp: isize, rmode: RelocInfoMode) {
        EnsureSpace::new(this);
        // 0000 1111 1000 tttn #32-bit disp.
        Self::emit(this, 0x0F);
        Self::emit(this, 0x80 | cc as u8);
        if !RelocInfo::is_no_info(rmode) {
            Self::record_reloc_info(this, rmode, 0);
        }
        Self::emitl(this, disp as u32);
    }

    /// Call near absolute indirect, address in register
    pub unsafe fn call_register(this: *mut Self, adr: Register) {
        EnsureSpace::new(this);
        // Opcode: FF /2 r64.
        Self::emit_optional_rex2_or_rex_32::<Register>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_modrm_i32(this, 2, adr);
    }

    /// Call near indirect
    pub unsafe fn call_operand(this: *mut Self, op: Operand) {
        EnsureSpace::new(this);
        // Opcode: FF /2 m64.
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, op, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_operand_i32(this, 2, op);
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
    pub unsafe fn cmovq(this: *mut Self, cc: Condition, dst: Register, src: Register) {
        EnsureSpace::new(this);
        // Opcode: REX.W 0f 40 + cc /r.
        Self::emit_rex2_or_rex_64_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0x40i32.wrapping_add(cc as i32) as u8);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn cmovq_operand(this: *mut Self, cc: Condition, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        // Opcode: REX.W 0f 40 + cc /r.
        Self::emit_rex2_or_rex_64_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0x40i32.wrapping_add(cc as i32) as u8);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn cmovl(this: *mut Self, cc: Condition, dst: Register, src: Register) {
        EnsureSpace::new(this);
        // Opcode: 0f 40 + cc /r.
        Self::emit_optional_rex2_or_rex_32_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0x40i32.wrapping_add(cc as i32) as u8);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn cmovl_operand(this: *mut Self, cc: Condition, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        // Opcode: 0f 40 + cc /r.
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0x40i32.wrapping_add(cc as i32) as u8);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn cmpb_al(this: *mut Self, imm8: Immediate) {
        EnsureSpace::new(this);
        Self::emit(this, 0x3C);
        Self::emit(this, imm8.value as u8);
    }

    /// Lock prefix.
    pub unsafe fn lock(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF0);
    }

    pub unsafe fn xaddb(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_operand(this, src, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xC0);
        Self::emit_operand(this, src, dst);
    }

    pub unsafe fn xaddw(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, src, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xC1);
        Self::emit_operand(this, src, dst);
    }

    pub unsafe fn xaddl(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, src, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xC1);
        Self::emit_operand(this, src, dst);
    }

    pub unsafe fn xaddq(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Operand>(this, src, dst, INT64_SIZE, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xC1);
        Self::emit_operand(this, src, dst);
    }

    pub unsafe fn cmpxchgb(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_operand(this, src, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xB0);
        Self::emit_operand(this, src, dst);
    }

    pub unsafe fn cmpxchgw(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, src, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xB1);
        Self::emit_operand(this, src, dst);
    }

    /// Compare {al,ax,eax,rax} with src.  If equal, set ZF and write dst into
    /// src. Otherwise clear ZF and write src into {al,ax,eax,rax}.  This
    /// operation is only atomic if prefixed by the lock instruction.
    pub unsafe fn emit_cmpxchg(this: *mut Self, dst: Operand, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Operand>(this, src, dst, size, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xB1);
        Self::emit_operand(this, src, dst);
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
        Self::emit_optional_rex_32_operand(this, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xAE);
        Self::emit_operand_i32(this, 3, dst);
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
        Self::emit_rex2_or_rex_64(this, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x99);
    }
}

pub trait EmitDec<T>: Sized {
    unsafe fn emit_dec(this: *mut Assembler, dst: T, size: i32);
}

impl Assembler {
    pub unsafe fn emit_dec(this: *mut Self, dst: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Register>(this, dst, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_modrm_i32(this, 1, dst);
    }
}

impl EmitDec<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_dec(this: *mut Self, dst: Register, size: i32) { Assembler::emit_dec(this, dst, size) }
}

impl Assembler {
    pub unsafe fn emit_dec_operand(this: *mut Self, dst: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Operand>(this, dst, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_operand_i32(this, 1, dst);
    }
}

impl EmitDec<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_dec(this: *mut Self, dst: Operand, size: i32) { Assembler::emit_dec_operand(this, dst, size) }
}

impl Assembler {
    pub unsafe fn decb(this: *mut Self, dst: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8(this, dst, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xFE);
        Self::emit_modrm_i32(this, 1, dst);
    }

    pub unsafe fn decb_operand(this: *mut Self, dst: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, dst, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xFE);
        Self::emit_operand_i32(this, 1, dst);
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
        Self::emit_rex2_or_rex_p1::<Register>(this, src, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm_i32(this, 7, src);
    }

    pub unsafe fn emit_div(this: *mut Self, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Register>(this, src, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm_i32(this, 6, src);
    }

    /// Signed multiply instructions.
    /// rdx:rax = rax * src when size is 64 or edx:eax = eax * src when size is 32.
    pub unsafe fn emit_imul(this: *mut Self, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Register>(this, src, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm_i32(this, 5, src);
    }

    pub unsafe fn emit_imul_operand(this: *mut Self, src: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Operand>(this, src, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand_i32(this, 5, src);
    }

    pub unsafe fn emit_imul_register(this: *mut Self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Register>(this, dst, src, size, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xAF);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn emit_imul_operand_register(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Operand>(this, dst, src, size, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xAF);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn emit_imul_register_immediate(
        this: *mut Self,
        dst: Register,
        src: Register,
        imm: Immediate,
        size: i32,
    ) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Register>(this, dst, src, size, Rex2MapID::Rex2Map0);
        if is_int8(imm.value as isize) {
            Self::emit(this, 0x6B);
            Self::emit_modrm(this, dst, src);
            Self::emit(this, imm.value as u8);
        } else {
            Self::emit(this, 0x69);
            Self::emit_modrm(this, dst, src);
            Self::emitl(this, imm.value as u32);
        }
    }

    pub unsafe fn emit_imul_operand_register_immediate(
        this: *mut Self,
        dst: Register,
        src: Operand,
        imm: Immediate,
        size: i32,
    ) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Operand>(this, dst, src, size, Rex2MapID::Rex2Map0);
        if is_int8(imm.value as isize) {
            Self::emit(this, 0x6B);
            Self::emit_operand(this, dst, src);
            Self::emit(this, imm.value as u8);
        } else {
            Self::emit(this, 0x69);
            Self::emit_operand(this, dst, src);
            Self::emitl(this, imm.value as u32);
        }
    }
}

pub trait EmitInc<T>: Sized {
    unsafe fn emit_inc(this: *mut Assembler, dst: T, size: i32);
}

impl Assembler {
    pub unsafe fn emit_inc(this: *mut Self, dst: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Register>(this, dst, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_modrm_i32(this, 0, dst);
    }
}

impl EmitInc<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_inc(this: *mut Self, dst: Register, size: i32) { Assembler::emit_inc(this, dst, size) }
}

impl Assembler {
    pub unsafe fn emit_inc_operand(this: *mut Self, dst: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Operand>(this, dst, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_operand_i32(this, 0, dst);
    }
}

impl EmitInc<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_inc(this: *mut Self, dst: Operand, size: i32) { Assembler::emit_inc_operand(this, dst, size) }
}

impl Assembler {
    pub unsafe fn int3(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xCC);
    }

    /// Conditional jumps
    pub unsafe fn j(this: *mut Self, cc: Condition, l: *mut Label, distance: LabelDistance) {
        EnsureSpace::new(this);
        if (*l).is_bound() {
            let short_size: i32 = 2;
            let long_size: i32 = 6;
            let offs = (*l).pos().wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase));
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
                Self::emit(this, 0x70 | cc as u8);
                Self::emit(this, (offs.wrapping_sub(short_size) & 0xFF) as u8);
            } else {
                // 0000 1111 1000 tttn #32-bit disp.
                Self::emit(this, 0x0F);
                Self::emit(this, 0x80 | cc as u8);
                Self::emitl(this, offs.wrapping_sub(long_size) as u32);
            }
        } else if matches!(distance, LabelDistance::Near) {
            // 0111 tttn #8-bit disp
            Self::emit(this, 0x70 | cc as u8);
            let mut disp: u8 = 0;
            if (*l).is_near_linked() {
                let offset = (*l).near_link_pos().wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase));
                disp = (offset & 0xFF) as u8;
            }
            Label::link_to(l, AssemblerBase::pc_offset(this as *const AssemblerBase), LabelDistance::Near);
            Self::emit(this, disp);
        } else {
            let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
            if !jump_opt.is_null() {
                if JumpOptimizationInfo::is_optimizing(jump_opt)
                    && Self::is_optimizable_farjmp(this, {
                        let v = (*jump_opt).farjmp_num;
                        (*jump_opt).farjmp_num = v.wrapping_add(1);
                        v
                    })
                {
                    // 0111 tttn #8-bit disp
                    Self::emit(this, 0x70 | cc as u8);
                    Self::record_farjmp_position(this, l, AssemblerBase::pc_offset(this as *const AssemblerBase));
                    Self::emit(this, 0);
                    return;
                }
                if JumpOptimizationInfo::is_collecting(jump_opt) {
                    VectorJumpInfo::push_back_move_move(
                        &raw mut (*jump_opt).farjmps,
                        JumpInfo {
                            pos: AssemblerBase::pc_offset(this as *const AssemblerBase),
                            opcode_size: 2,
                            distance: 0,
                        },
                    );
                }
            }
            if (*l).is_linked() {
                // 0000 1111 1000 tttn #32-bit disp.
                Self::emit(this, 0x0F);
                Self::emit(this, 0x80 | cc as u8);
                Self::emitl(this, (*l).pos() as u32);
                Label::link_to(
                    l,
                    AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(size_of::<i32>() as i32),
                    LabelDistance::Far,
                );
            } else {
                // If this fires a near label is reused for a far jump, missing an
                // optimization opportunity.
                Self::emit(this, 0x0F);
                Self::emit(this, 0x80 | cc as u8);
                let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
                Self::emitl(this, current as u32);
                Label::link_to(l, current, LabelDistance::Far);
            }
        }
    }

    pub unsafe fn j_usize(this: *mut Self, cc: Condition, entry: usize, rmode: RelocInfoMode) {
        EnsureSpace::new(this);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x80 | cc as u8);
        Self::record_reloc_info(this, rmode, 0);
        Self::emitl(this, entry as u32);
    }

    pub unsafe fn j_code(this: *mut Self, cc: Condition, target: Handle<Code>, rmode: RelocInfoMode) {
        EnsureSpace::new(this);
        // 0000 1111 1000 tttn #32-bit disp.
        Self::emit(this, 0x0F);
        Self::emit(this, 0x80 | cc as u8);
        Self::record_reloc_info(this, rmode, 0);
        let code_target_index = AssemblerBase::add_code_target(this as *mut AssemblerBase, target);
        Self::emitl(this, code_target_index as u32);
    }

    /// Unconditional jump relative to the current address. Low-level routine,
    /// use with caution!
    pub unsafe fn jmp_rel(this: *mut Self, offset: i32) {
        EnsureSpace::new(this);
        // The offset is encoded relative to the next instruction.
        let short_jmp_displacement = (1 + size_of::<i8>()) as i32;
        let near_jmp_displacement = (1 + size_of::<i32>()) as i32;
        if is_int8(offset.wrapping_sub(short_jmp_displacement) as isize)
            && !AssemblerBase::predictable_code_size(this as *const AssemblerBase)
        {
            // 0xEB #8-bit disp.
            Self::emit(this, 0xEB);
            Self::emit(this, offset.wrapping_sub(short_jmp_displacement) as u8);
        } else {
            // 0xE9 #32-bit disp.
            Self::emit(this, 0xE9);
            Self::emitl(this, offset.wrapping_sub(near_jmp_displacement) as u32);
        }
    }

    /// Jumps
    /// Jump short or near relative.
    /// Use a 32-bit signed displacement.
    /// Unconditional jump to L
    pub unsafe fn jmp(this: *mut Self, l: *mut Label, distance: LabelDistance) {
        let long_size = size_of::<i32>() as i32;
        if (*l).is_bound() {
            let offset = (*l).pos().wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase));
            Self::jmp_rel(this, offset);
            return;
        }
        EnsureSpace::new(this);
        if matches!(distance, LabelDistance::Near) {
            Self::emit(this, 0xEB);
            let mut disp: u8 = 0;
            if (*l).is_near_linked() {
                let offset = (*l).near_link_pos().wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase));
                disp = (offset & 0xFF) as u8;
            }
            Label::link_to(l, AssemblerBase::pc_offset(this as *const AssemblerBase), LabelDistance::Near);
            Self::emit(this, disp);
        } else {
            let jump_opt = AssemblerBase::jump_optimization_info(this as *mut AssemblerBase);
            if !jump_opt.is_null() {
                if JumpOptimizationInfo::is_optimizing(jump_opt)
                    && Self::is_optimizable_farjmp(this, {
                        let v = (*jump_opt).farjmp_num;
                        (*jump_opt).farjmp_num = v.wrapping_add(1);
                        v
                    })
                {
                    Self::emit(this, 0xEB);
                    Self::record_farjmp_position(this, l, AssemblerBase::pc_offset(this as *const AssemblerBase));
                    Self::emit(this, 0);
                    return;
                }
                if JumpOptimizationInfo::is_collecting(jump_opt) {
                    VectorJumpInfo::push_back_move_move(
                        &raw mut (*jump_opt).farjmps,
                        JumpInfo {
                            pos: AssemblerBase::pc_offset(this as *const AssemblerBase),
                            opcode_size: 1,
                            distance: 0,
                        },
                    );
                }
            }
            if (*l).is_linked() {
                // 1110 1001 #32-bit disp.
                Self::emit(this, 0xE9);
                Self::emitl(this, (*l).pos() as u32);
                Label::link_to(
                    l,
                    AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(long_size),
                    LabelDistance::Far,
                );
            } else {
                // 1110 1001 #32-bit disp.
                // If this fires a near label is reused for a far jump, missing an
                // optimization opportunity.
                Self::emit(this, 0xE9);
                let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
                Self::emitl(this, current as u32);
                Label::link_to(l, current, LabelDistance::Far);
            }
        }
    }

    pub unsafe fn jmp_code(this: *mut Self, target: Handle<Code>, rmode: RelocInfoMode) {
        EnsureSpace::new(this);
        // 1110 1001 #32-bit disp.
        Self::emit(this, 0xE9);
        Self::record_reloc_info(this, rmode, 0);
        let code_target_index = AssemblerBase::add_code_target(this as *mut AssemblerBase, target);
        Self::emitl(this, code_target_index as u32);
    }

    /// Jump near absolute indirect (r64)
    /// With notrack, add an optional prefix to disable CET IBT enforcement for
    /// this jump.
    pub unsafe fn jmp_register(this: *mut Self, target: Register, notrack: bool) {
        EnsureSpace::new(this);
        // Opcode FF/4 r64.
        Self::emit_optional_rex2_or_rex_32::<Register>(this, target, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_modrm_i32(this, 4, target);
    }

    pub unsafe fn jmp_operand(this: *mut Self, src: Operand, notrack: bool) {
        EnsureSpace::new(this);
        // Opcode FF/4 m64.
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, src, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_operand_i32(this, 4, src);
    }

    pub unsafe fn emit_lea(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Operand>(this, dst, src, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x8D);
        Self::emit_operand(this, dst, src);
    }

    /// Instruction to load from an immediate 64-bit pointer into RAX.
    pub unsafe fn load_rax_usize(this: *mut Self, value: usize, mode: RelocInfoMode) {
        EnsureSpace::new(this);
        Self::emit(this, 0x48); // REX.W
        Self::emit(this, 0xA1);
        Self::emit_immediate64(this, Immediate64::new_usize(value, mode));
    }

    pub unsafe fn load_rax(this: *mut Self, ref_: ExternalReference) {
        Self::load_rax_usize(this, ExternalReference::address(&raw const ref_), RelocInfoMode::EXTERNAL_REFERENCE);
    }

    pub unsafe fn leave(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xC9);
    }

    /// Moves
    pub unsafe fn movb(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_operand(this, dst, src, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x8A);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn movb_immediate(this: *mut Self, dst: Register, imm: Immediate) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8(this, dst, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xB0i32.wrapping_add(dst.low_bits()) as u8);
        Self::emit(this, imm.value as u8);
    }

    pub unsafe fn movb_operand(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_operand(this, src, dst, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x88);
        Self::emit_operand(this, src, dst);
    }

    pub unsafe fn movb_operand_immediate(this: *mut Self, dst: Operand, imm: Immediate) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, dst, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xC6);
        Self::emit_operand_i32(this, 0, dst);
        Self::emit(this, imm.value as u8);
    }

    /// Move the low 16 bits of a 64-bit register value to a 16-bit
    /// memory location.
    pub unsafe fn movw(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x8B);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn movw_operand(this: *mut Self, dst: Operand, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, src, dst, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x89);
        Self::emit_operand(this, src, dst);
    }

    pub unsafe fn movw_operand_immediate(this: *mut Self, dst: Operand, imm: Immediate) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, dst, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xC7);
        Self::emit_operand_i32(this, 0, dst);
        Self::emit(this, (imm.value & 0xFF) as u8);
        Self::emit(this, (imm.value >> 8) as u8);
    }
}

pub trait EmitMov<T, U>: Sized {
    unsafe fn emit_mov(this: *mut Assembler, dst: T, value: U, size: i32);
}

impl Assembler {
    pub unsafe fn emit_mov(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Operand>(this, dst, src, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x8B);
        Self::emit_operand(this, dst, src);
    }
}

impl EmitMov<Register, Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_mov(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_mov(this, dst, src, size)
    }
}

impl Assembler {
    pub unsafe fn emit_mov_register(this: *mut Self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Register>(this, dst, src, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x8B);
        Self::emit_modrm(this, dst, src);
    }
}

impl EmitMov<Register, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_mov(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_mov_register(this, dst, src, size)
    }
}

impl Assembler {
    pub unsafe fn emit_mov_operand(this: *mut Self, dst: Operand, src: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Operand>(this, src, dst, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x89);
        Self::emit_operand(this, src, dst);
    }
}

impl EmitMov<Operand, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_mov(this: *mut Self, dst: Operand, src: Register, size: i32) {
        Assembler::emit_mov_operand(this, dst, src, size)
    }
}

impl Assembler {
    pub unsafe fn emit_mov_immediate(this: *mut Self, dst: Register, value: Immediate, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Register>(this, dst, size, Rex2MapID::Rex2Map0);
        if size == INT64_SIZE {
            Self::emit(this, 0xC7);
            Self::emit_modrm_i32(this, 0, dst);
        } else {
            Self::emit(this, 0xB8i32.wrapping_add(dst.low_bits()) as u8);
        }
        Self::emit_immediate(this, value);
    }
}

impl EmitMov<Register, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_mov(this: *mut Self, dst: Register, value: Immediate, size: i32) {
        Assembler::emit_mov_immediate(this, dst, value, size)
    }
}

impl Assembler {
    pub unsafe fn emit_mov_operand_immediate(this: *mut Self, dst: Operand, value: Immediate, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Operand>(this, dst, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xC7);
        Self::emit_operand_i32(this, 0, dst);
        Self::emit_immediate(this, value);
    }
}

impl EmitMov<Operand, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_mov(this: *mut Self, dst: Operand, value: Immediate, size: i32) {
        Assembler::emit_mov_operand_immediate(this, dst, value, size)
    }
}

impl Assembler {
    pub unsafe fn emit_mov_immediate64(this: *mut Self, dst: Register, value: Immediate64, size: i32) {
        if ConstPool::try_record_entry(&raw mut (*this).constpool, value.value, value.rmode) {
            // Emit rip-relative move with offset = 0
            let mut label = Label::new();
            Self::emit_mov(this, dst, Operand::new(&raw mut label, 0), size);
            Self::bind(this, &raw mut label);
        } else {
            EnsureSpace::new(this);
            Self::emit_rex2_or_rex_p1::<Register>(this, dst, size, Rex2MapID::Rex2Map0);
            Self::emit(this, (0xB8 | dst.low_bits()) as u8);
            Self::emit_immediate64(this, value);
        }
    }
}

impl EmitMov<Register, Immediate64> for Assembler {
    #[inline(always)]
    unsafe fn emit_mov(this: *mut Self, dst: Register, value: Immediate64, size: i32) {
        Assembler::emit_mov_immediate64(this, dst, value, size)
    }
}

impl Assembler {
    /// Loads a 64-bit immediate into a register without using the constant pool.
    pub unsafe fn movq_imm64(this: *mut Self, dst: Register, value: isize) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Register>(this, dst, INT64_SIZE, Rex2MapID::Rex2Map0);
        Self::emit(this, (0xB8 | dst.low_bits()) as u8);
        Self::emitq(this, value as usize);
    }

    /// Load a heap number into a register.
    /// The heap number will not be allocated and embedded into the code right
    /// away. Instead, we emit the load of a dummy object. Later, when calling
    /// Assembler::get_code, the heap number will be allocated and the code will be
    /// patched by replacing the dummy with the actual object. The RelocInfo for
    /// the embedded object gets already recorded correctly when emitting the dummy
    /// move.
    pub unsafe fn movq_heap_number(this: *mut Self, dst: Register, value: f64) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Register>(this, dst, INT64_SIZE, Rex2MapID::Rex2Map0);
        Self::emit(this, (0xB8 | dst.low_bits()) as u8);
        AssemblerBase::request_heap_number(this as *mut AssemblerBase, {
            rt::local!(v = HeapNumberRequest::construct(value, -1));
            *v
        });
        Self::emit_immediate64(this, Immediate64::new_usize(NULL_ADDRESS, RelocInfoMode::FULL_EMBEDDED_OBJECT));
    }

    /// Move the offset of the label location relative to the current
    /// position (after the move) to the destination.
    /// Loads the ip-relative location of the src label into the target location
    /// (as a 32-bit offset sign extended to 64-bit).
    pub unsafe fn movl_operand(this: *mut Self, dst: Operand, src: *mut Label) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, dst, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xC7);
        Self::emit_operand_i32(this, 0, dst);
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
                LabelDistance::Far,
            );
        } else {
            let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
            Self::emitl(this, current as u32);
            Label::link_to(src, current, LabelDistance::Far);
        }
    }

    pub unsafe fn movsxbl(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_rm(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBE);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn movsxbl_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBE);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn movsxbq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBE);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn movsxbq_register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBE);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn movsxwl(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBF);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn movsxwl_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBF);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn movsxwq(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBF);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn movsxwq_register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBF);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn movsxlq(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Register>(this, dst, src, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x63);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn movsxlq_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x63);
        Self::emit_operand(this, dst, src);
    }
}

pub trait EmitMovzxb<T>: Sized {
    unsafe fn emit_movzxb(this: *mut Assembler, dst: Register, src: T, size: i32);
}

impl Assembler {
    pub unsafe fn emit_movzxb(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xB6);
        Self::emit_operand(this, dst, src);
    }
}

impl EmitMovzxb<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_movzxb(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_movzxb(this, dst, src, size)
    }
}

impl Assembler {
    pub unsafe fn emit_movzxb_register(this: *mut Self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(this);
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        Self::emit_rex2_or_optional_rex_8_rm(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xB6);
        Self::emit_modrm(this, dst, src);
    }
}

impl EmitMovzxb<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_movzxb(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_movzxb_register(this, dst, src, size)
    }
}

pub trait EmitMovzxw<T>: Sized {
    unsafe fn emit_movzxw(this: *mut Assembler, dst: Register, src: T, size: i32);
}

impl Assembler {
    pub unsafe fn emit_movzxw(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xB7);
        Self::emit_operand(this, dst, src);
    }
}

impl EmitMovzxw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_movzxw(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_movzxw(this, dst, src, size)
    }
}

impl Assembler {
    pub unsafe fn emit_movzxw_register(this: *mut Self, dst: Register, src: Register, size: i32) {
        EnsureSpace::new(this);
        // 32 bit operations zero the top 32 bits of 64 bit registers.  Therefore
        // there is no need to make this a 64 bit operation.
        Self::emit_optional_rex2_or_rex_32_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xB7);
        Self::emit_modrm(this, dst, src);
    }
}

impl EmitMovzxw<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_movzxw(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_movzxw_register(this, dst, src, size)
    }
}

impl Assembler {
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
        Self::emit_rex2_or_rex(this, size, Rex2MapID::Rex2Map0);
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
        Self::emit_rex2_or_rex_64(this, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xAB);
    }

    /// Multiply eax by src, put the result in edx:eax.
    pub unsafe fn mull(this: *mut Self, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Register>(this, src, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm_i32(this, 4, src);
    }

    pub unsafe fn mull_operand(this: *mut Self, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, src, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand_i32(this, 4, src);
    }

    /// Multiply rax by src, put the result in rdx:rax.
    pub unsafe fn mulq(this: *mut Self, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_p1::<Register>(this, src, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm_i32(this, 4, src);
    }

    pub unsafe fn mulq_operand(this: *mut Self, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_p1::<Operand>(this, src, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand_i32(this, 4, src);
    }

    pub unsafe fn negb(this: *mut Self, reg: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8(this, reg, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF6);
        Self::emit_modrm_i32(this, 3, reg);
    }

    pub unsafe fn negw(this: *mut Self, reg: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32::<Register>(this, reg, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm_i32(this, 3, reg);
    }

    pub unsafe fn negl(this: *mut Self, reg: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Register>(this, reg, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm_i32(this, 3, reg);
    }

    pub unsafe fn negq(this: *mut Self, reg: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_p1::<Register>(this, reg, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm_i32(this, 3, reg);
    }

    pub unsafe fn negb_operand(this: *mut Self, op: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, op, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF6);
        Self::emit_operand_i32(this, 3, op);
    }

    pub unsafe fn negw_operand(this: *mut Self, op: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, op, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand_i32(this, 3, op);
    }

    pub unsafe fn negl_operand(this: *mut Self, op: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, op, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand_i32(this, 3, op);
    }

    pub unsafe fn negq_operand(this: *mut Self, op: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_p1::<Operand>(this, op, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand_i32(this, 3, op);
    }

    pub unsafe fn nop(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x90);
    }
}

pub trait EmitNot<T>: Sized {
    unsafe fn emit_not(this: *mut Assembler, dst: T, size: i32);
}

impl Assembler {
    pub unsafe fn emit_not(this: *mut Self, dst: Register, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Register>(this, dst, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_modrm_i32(this, 2, dst);
    }
}

impl EmitNot<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_not(this: *mut Self, dst: Register, size: i32) { Assembler::emit_not(this, dst, size) }
}

impl Assembler {
    pub unsafe fn emit_not_operand(this: *mut Self, dst: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_p1::<Operand>(this, dst, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xF7);
        Self::emit_operand_i32(this, 2, dst);
    }
}

impl EmitNot<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_not(this: *mut Self, dst: Operand, size: i32) { Assembler::emit_not_operand(this, dst, size) }
}

impl Assembler {
    pub unsafe fn nop_with_n(this: *mut Self, mut n: i32) {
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
        let nop_sequences = b"f\x90\x0f\x1f\0\x0f\x1f@\0f\x0f\x1fD\0\0\x0f\x1f\x80\0\0\0\0f\x0f\x1f\x84\0\0\0\0\0\0"
            .as_ptr() as *const i8; // length 8 (@23) / 9 (@22)
        loop {
            EnsureSpace::new(this);
            let nop_bytes = n.min(9);
            let sequence = nop_sequences.offset(*(NOP_OFFSETS.p() as *const i8).offset(nop_bytes as isize) as isize);
            rt::memcpy((*this).base.pc as *mut rt::c_void, sequence as *const rt::c_void, nop_bytes as usize);
            (*this).base.pc = (*this).base.pc.offset(nop_bytes as isize);
            n = n.wrapping_sub(nop_bytes);
            if n == 0 {
                break;
            }
        }
    }
}

pub static NOP_OFFSETS: rt::Const<[i8; 10]> = rt::Const::new([0, 1, 0, 2, 5, 10, 9, 15, 23, 22]);

impl Assembler {
    pub unsafe fn emit_trace_instruction(this: *mut Self, markid: Immediate) {
        EnsureSpace::new(this);
        if !(*V8_FLAGS.p()).wasm_trace_native.to_str().is_null()
            && strcmp((*V8_FLAGS.p()).wasm_trace_native.to_str(), c"cpuid".as_ptr()) == 0
        {
            // This is the optionally selected cpuid sequence which computes a magic
            // number based upon the markid. The low 16 bits of the magic number are
            // 0x4711 and the high 16 bits are the low 16 bits of the markid. This
            // magic number gets moved into the eax register.
            let magic_num: u32 = 0x4711 | ((markid.value as u32) << 16);
            Self::pushq(this, RAX);
            Self::pushq(this, RBX);
            Self::pushq(this, RCX);
            Self::pushq(this, RDX);
            Self::movl::<Register, Immediate>(this, RAX, Immediate::new(magic_num as i32));
            Self::cpuid(this);
            Self::popq(this, RDX);
            Self::popq(this, RCX);
            Self::popq(this, RBX);
            Self::popq(this, RAX);
        } else {
            // This is the default triple-nop sequence, an sscmark. The markid is moved
            // into the ebx register and then the triple-nop sequence is executed. The
            // three nops are prefixed by prefix.64 and prefix.67. The entire sequence
            // becomes "prefix.64 prefix.67 nop nop nop".
            Self::pushq(this, RBX);
            Self::movl::<Register, Immediate>(this, RBX, markid);
            Self::emit(this, 0x64);
            Self::emit(this, 0x67);
            Self::nop(this);
            Self::nop(this);
            Self::nop(this);
            Self::popq(this, RBX);
        }
    }

    pub unsafe fn popq(this: *mut Self, dst: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Register>(this, dst, Rex2MapID::Rex2Map0);
        Self::emit(this, (0x58 | dst.low_bits()) as u8);
    }

    pub unsafe fn popq_operand(this: *mut Self, dst: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, dst, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x8F);
        Self::emit_operand_i32(this, 0, dst);
    }

    pub unsafe fn popfq(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0x9D);
    }

    pub unsafe fn pushq(this: *mut Self, src: Register) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Register>(this, src, Rex2MapID::Rex2Map0);
        Self::emit(this, (0x50 | src.low_bits()) as u8);
    }

    pub unsafe fn pushq_operand(this: *mut Self, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, src, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xFF);
        Self::emit_operand_i32(this, 6, src);
    }

    pub unsafe fn pushq_immediate(this: *mut Self, value: Immediate) {
        EnsureSpace::new(this);
        if is_int8(value.value as isize) {
            Self::emit(this, 0x6A);
            Self::emit(this, value.value as u8); // Emit low byte of value.
        } else {
            Self::emit(this, 0x68);
            Self::emitl(this, value.value as u32);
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
        Self::emit_rex2_or_rex_64_p1::<Register>(this, number_of_words, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xAE);
        Self::emit(this, (0xE8 | number_of_words.low_bits()) as u8);
    }

    pub unsafe fn ret(this: *mut Self, imm16: i32) {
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
        Self::emit_rex2_or_optional_rex_8(this, reg, Rex2MapID::Rex2Map1);
        Self::emit(this, 0x90 | cc as u8);
        Self::emit_modrm_i32(this, 0, reg);
    }

    /// Shifts dst:src left by cl bits, affecting only dst.
    pub unsafe fn shld(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Register>(this, src, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xA5);
        Self::emit_modrm(this, src, dst);
    }

    /// Shifts src:dst right by cl bits, affecting only dst.
    pub unsafe fn shrd(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_64_register::<Register>(this, src, dst, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xAD);
        Self::emit_modrm(this, src, dst);
    }

    pub unsafe fn xchgb(this: *mut Self, reg: Register, op: Operand) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_optional_rex_8_operand(this, reg, op, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x86);
        Self::emit_operand(this, reg, op);
    }

    pub unsafe fn xchgw(this: *mut Self, reg: Register, op: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, reg, op, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x87);
        Self::emit_operand(this, reg, op);
    }
}

pub trait EmitXchg<T>: Sized {
    unsafe fn emit_xchg(this: *mut Assembler, dst: Register, src: T, size: i32);
}

impl Assembler {
    pub unsafe fn emit_xchg(this: *mut Self, mut dst: Register, mut src: Register, size: i32) {
        EnsureSpace::new(this);
        if src.base.eq(RAX.base) || dst.base.eq(RAX.base) {
            // Single-byte encoding
            let other = *if src.base.eq(RAX.base) { &raw mut dst } else { &raw mut src };
            Self::emit_rex2_or_rex_p1::<Register>(this, other, size, Rex2MapID::Rex2Map0);
            Self::emit(this, (0x90 | other.low_bits()) as u8);
        } else {
            Self::emit_rex2_or_rex_register::<Register>(this, dst, src, size, Rex2MapID::Rex2Map0);
            Self::emit(this, 0x87);
            Self::emit_modrm(this, dst, src);
        }
    }
}

impl EmitXchg<Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_xchg(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_xchg(this, dst, src, size)
    }
}

impl Assembler {
    pub unsafe fn emit_xchg_operand(this: *mut Self, dst: Register, src: Operand, size: i32) {
        EnsureSpace::new(this);
        Self::emit_rex2_or_rex_register::<Operand>(this, dst, src, size, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x87);
        Self::emit_operand(this, dst, src);
    }
}

impl EmitXchg<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_xchg(this: *mut Self, dst: Register, src: Operand, size: i32) {
        Assembler::emit_xchg_operand(this, dst, src, size)
    }
}

impl Assembler {
    pub unsafe fn store_rax_usize(this: *mut Self, dst: usize, mode: RelocInfoMode) {
        EnsureSpace::new(this);
        Self::emit(this, 0x48); // REX.W
        Self::emit(this, 0xA3);
        Self::emit_immediate64(this, Immediate64::new_usize(dst, mode));
    }

    pub unsafe fn store_rax(this: *mut Self, ref_: ExternalReference) {
        Self::store_rax_usize(this, ExternalReference::address(&raw const ref_), RelocInfoMode::EXTERNAL_REFERENCE);
    }

    pub unsafe fn sub_sp_32(this: *mut Self, imm: u32) {
        Self::emit_rex2_or_rex_64(this, Rex2MapID::Rex2Map0);
        Self::emit(this, 0x81); // using a literal 32-bit immediate.
        Self::emit_modrm_i32(this, 5, RSP);
        Self::emitl(this, imm);
    }

    pub unsafe fn testb_register(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit_test_register(this, dst, src, size_of::<i8>() as i32);
    }

    pub unsafe fn testb_immediate(this: *mut Self, reg: Register, mask: Immediate) {
        Self::emit_test_immediate(this, reg, mask, size_of::<i8>() as i32);
    }

    pub unsafe fn testb_operand(this: *mut Self, op: Operand, mask: Immediate) {
        Self::emit_test_operand(this, op, mask, size_of::<i8>() as i32);
    }

    pub unsafe fn testb_operand_register(this: *mut Self, op: Operand, reg: Register) {
        Self::emit_test_operand_register(this, op, reg, size_of::<i8>() as i32);
    }

    pub unsafe fn testw_register(this: *mut Self, dst: Register, src: Register) {
        Self::emit_test_register(this, dst, src, size_of::<u16>() as i32);
    }

    pub unsafe fn testw_immediate(this: *mut Self, reg: Register, mask: Immediate) {
        Self::emit_test_immediate(this, reg, mask, size_of::<i16>() as i32);
    }

    pub unsafe fn testw_operand(this: *mut Self, op: Operand, mask: Immediate) {
        Self::emit_test_operand(this, op, mask, size_of::<i16>() as i32);
    }

    pub unsafe fn testw_operand_register(this: *mut Self, op: Operand, reg: Register) {
        Self::emit_test_operand_register(this, op, reg, size_of::<i16>() as i32);
    }
}

pub trait EmitTest<T, U>: Sized {
    unsafe fn emit_test(this: *mut Assembler, dst: T, src: U, size: i32);
}

impl Assembler {
    pub unsafe fn emit_test_register(this: *mut Self, dst: Register, src: Register, mut size: i32) {
        EnsureSpace::new(this);
        if size as usize == size_of::<i16>() {
            Self::emit(this, 0x66);
            size = size_of::<i32>() as i32;
        }
        let byte_operand = size as usize == size_of::<i8>();
        if byte_operand {
            size = size_of::<i32>() as i32;
            Self::emit_rex2_or_optional_rex_8_register(this, dst, src, Rex2MapID::Rex2Map0);
        } else {
            Self::emit_rex2_or_rex_register::<Register>(this, dst, src, size, Rex2MapID::Rex2Map0);
        }
        Self::emit(this, if byte_operand { 0x84i32 } else { 0x85i32 } as u8);
        Self::emit_modrm(this, dst, src);
    }
}

impl EmitTest<Register, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_test(this: *mut Self, dst: Register, src: Register, size: i32) {
        Assembler::emit_test_register(this, dst, src, size)
    }
}

impl Assembler {
    pub unsafe fn emit_test_immediate(this: *mut Self, reg: Register, mask: Immediate, mut size: i32) {
        if is_uint8(mask.value) {
            size = size_of::<i8>() as i32;
        } else if is_uint16(mask.value) {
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
            Self::emit_rex2_or_optional_rex_8(this, reg, Rex2MapID::Rex2Map0);
        } else {
            Self::emit_rex2_or_rex_p1::<Register>(this, reg, size, Rex2MapID::Rex2Map0);
        }
        if reg.base.eq(RAX.base) {
            Self::emit(this, if byte_operand { 0xA8i32 } else { 0xA9i32 } as u8);
        } else {
            Self::emit(this, if byte_operand { 0xF6i32 } else { 0xF7i32 } as u8);
            Self::emit_modrm_i32(this, 0, reg);
        }
        if byte_operand {
            Self::emit(this, mask.value as u8);
        } else if half_word {
            Self::emitw(this, mask.value as u16);
        } else {
            Self::emit_immediate(this, mask);
        }
    }
}

impl EmitTest<Register, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_test(this: *mut Self, reg: Register, mask: Immediate, size: i32) {
        Assembler::emit_test_immediate(this, reg, mask, size)
    }
}

impl Assembler {
    pub unsafe fn emit_test_operand(this: *mut Self, op: Operand, mask: Immediate, mut size: i32) {
        if is_uint8(mask.value) {
            size = size_of::<i8>() as i32;
        } else if is_uint16(mask.value) {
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
        Self::emit_rex2_or_rex_register::<Operand>(this, RAX, op, size, Rex2MapID::Rex2Map0);
        Self::emit(this, if byte_operand { 0xF6i32 } else { 0xF7i32 } as u8);
        Self::emit_operand(this, RAX, op); // Operation code 0
        if byte_operand {
            Self::emit(this, mask.value as u8);
        } else if half_word {
            Self::emitw(this, mask.value as u16);
        } else {
            Self::emit_immediate(this, mask);
        }
    }
}

impl EmitTest<Operand, Immediate> for Assembler {
    #[inline(always)]
    unsafe fn emit_test(this: *mut Self, op: Operand, mask: Immediate, size: i32) {
        Assembler::emit_test_operand(this, op, mask, size)
    }
}

impl Assembler {
    pub unsafe fn emit_test_operand_register(this: *mut Self, op: Operand, reg: Register, mut size: i32) {
        EnsureSpace::new(this);
        if size as usize == size_of::<i16>() {
            Self::emit(this, 0x66);
            size = size_of::<i32>() as i32;
        }
        let byte_operand = size as usize == size_of::<i8>();
        if byte_operand {
            size = size_of::<i32>() as i32;
            Self::emit_rex2_or_optional_rex_8_operand(this, reg, op, Rex2MapID::Rex2Map0);
        } else {
            Self::emit_rex2_or_rex_register::<Operand>(this, reg, op, size, Rex2MapID::Rex2Map0);
        }
        Self::emit(this, if byte_operand { 0x84i32 } else { 0x85i32 } as u8);
        Self::emit_operand(this, reg, op);
    }
}

impl EmitTest<Operand, Register> for Assembler {
    #[inline(always)]
    unsafe fn emit_test(this: *mut Self, op: Operand, reg: Register, size: i32) {
        Assembler::emit_test_operand_register(this, op, reg, size)
    }
}

impl Assembler {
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
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xD9);
        Self::emit_operand_i32(this, 0, adr);
    }

    pub unsafe fn fld_d(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xDD);
        Self::emit_operand_i32(this, 0, adr);
    }

    pub unsafe fn fstp_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xD9);
        Self::emit_operand_i32(this, 3, adr);
    }

    pub unsafe fn fstp_d(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xDD);
        Self::emit_operand_i32(this, 3, adr);
    }

    pub unsafe fn fstp(this: *mut Self, index: i32) {
        EnsureSpace::new(this);
        Self::emit_farith(this, 0xDD, 0xD8, index);
    }

    pub unsafe fn fild_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xDB);
        Self::emit_operand_i32(this, 0, adr);
    }

    pub unsafe fn fild_d(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xDF);
        Self::emit_operand_i32(this, 5, adr);
    }

    pub unsafe fn fistp_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xDB);
        Self::emit_operand_i32(this, 3, adr);
    }

    pub unsafe fn fisttp_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xDB);
        Self::emit_operand_i32(this, 1, adr);
    }

    pub unsafe fn fisttp_d(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xDD);
        Self::emit_operand_i32(this, 1, adr);
    }

    pub unsafe fn fist_s(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xDB);
        Self::emit_operand_i32(this, 2, adr);
    }

    pub unsafe fn fistp_d(this: *mut Self, adr: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xDF);
        Self::emit_operand_i32(this, 7, adr);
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
        Self::emit_optional_rex2_or_rex_32::<Operand>(this, adr, Rex2MapID::Rex2Map0);
        Self::emit(this, 0xDA);
        Self::emit_operand_i32(this, 4, adr);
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
}

pub trait Movd<T, U>: Sized {
    unsafe fn movd(this: *mut Assembler, dst: T, src: U);
}

impl Assembler {
    // SSE 2 operations.

    pub unsafe fn movd(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_base_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_with_src_register(this, dst, src);
    }
}

impl Movd<XMMRegister, Register> for Assembler {
    #[inline(always)]
    unsafe fn movd(this: *mut Self, dst: XMMRegister, src: Register) { Assembler::movd(this, dst, src) }
}

impl Assembler {
    pub unsafe fn movd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }
}

impl Movd<XMMRegister, Operand> for Assembler {
    #[inline(always)]
    unsafe fn movd(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::movd_operand(this, dst, src) }
}

impl Assembler {
    pub unsafe fn movd_register(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_base_register(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7E);
        Self::emit_sse_operand_with_src_register(this, src, dst);
    }
}

impl Movd<Register, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn movd(this: *mut Self, dst: Register, src: XMMRegister) { Assembler::movd_register(this, dst, src) }
}

impl Assembler {
    pub unsafe fn movq_xmm_register(this: *mut Self, dst: XMMRegister, src: Register) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_with_reg_xmm_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_with_src_register(this, dst, src);
    }

    pub unsafe fn movq_xmm_register_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_with_reg_xmm_register_operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn movq_register_xmm_register(this: *mut Self, dst: Register, src: XMMRegister) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_with_reg_xmm_register(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7E);
        Self::emit_sse_operand_with_src_register(this, src, dst);
    }

    pub unsafe fn movq_xmm_register_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        // Mixing AVX and non-AVX is expensive, catch those cases
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7E);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn movdqa(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_with_reg_xmm_register_operand(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_with_adr(this, src, dst);
    }

    pub unsafe fn movdqa_xmm_register(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_with_reg_xmm_register_operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn movdqa_xmm_register_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_with_reg_xmm_register_xmm_register(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_with_src(this, src, dst);
    }

    pub unsafe fn movdqu(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_with_reg_xmm_register_operand(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_with_adr(this, src, dst);
    }

    pub unsafe fn movdqu_xmm_register(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_with_reg_xmm_register_operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn movdqu_xmm_register_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_with_reg_xmm_register_xmm_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn pinsrw(this: *mut Self, dst: XMMRegister, src: Register, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_base_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC4);
        Self::emit_sse_operand_with_src_register(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn pinsrw_operand(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC4);
        Self::emit_sse_operand_with_adr(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn pextrq(this: *mut Self, dst: Register, src: XMMRegister, imm8: i8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_with_reg_xmm_register(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x3A);
        Self::emit(this, 0x16);
        Self::emit_sse_operand_with_src_register(this, src, dst);
        Self::emit(this, imm8 as u8);
    }

    pub unsafe fn pinsrq(this: *mut Self, dst: XMMRegister, src: Register, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_with_reg_xmm_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x3A);
        Self::emit(this, 0x22);
        Self::emit_sse_operand_with_src_register(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn pinsrq_operand(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_rex_64_with_reg_xmm_register_operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x3A);
        Self::emit(this, 0x22);
        Self::emit_sse_operand_with_adr(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn pinsrd(this: *mut Self, dst: XMMRegister, src: Register, imm8: u8) {
        Self::sse4_instr_register(this, dst, src, 0x66, 0x0F, 0x3A, 0x22, imm8 as i8);
    }

    pub unsafe fn pinsrd_operand(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x22);
        Self::emit(this, imm8);
    }

    pub unsafe fn pinsrb(this: *mut Self, dst: XMMRegister, src: Register, imm8: u8) {
        Self::sse4_instr_register(this, dst, src, 0x66, 0x0F, 0x3A, 0x20, imm8 as i8);
    }

    pub unsafe fn pinsrb_operand(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x20);
        Self::emit(this, imm8);
    }
}

pub trait Insertps<T>: Sized {
    unsafe fn insertps(this: *mut Assembler, dst: XMMRegister, src: T, imm8: u8);
}

impl Assembler {
    /// SSE 4.1 instruction
    pub unsafe fn insertps(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x21);
        Self::emit(this, imm8);
    }
}

impl Insertps<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn insertps(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        Assembler::insertps(this, dst, src, imm8)
    }
}

impl Assembler {
    pub unsafe fn insertps_operand(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x21);
        Self::emit(this, imm8);
    }
}

impl Insertps<Operand> for Assembler {
    #[inline(always)]
    unsafe fn insertps(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Assembler::insertps_operand(this, dst, src, imm8)
    }
}

pub trait Movsd<T, U>: Sized {
    unsafe fn movsd(this: *mut Assembler, dst: T, src: U);
}

impl Assembler {
    pub unsafe fn movsd(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2); // double
        Self::emit_optional_rex_32_xmm_register_with_op(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x11); // store
        Self::emit_sse_operand_with_adr(this, src, dst);
    }
}

impl Movsd<Operand, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn movsd(this: *mut Self, dst: Operand, src: XMMRegister) { Assembler::movsd(this, dst, src) }
}

impl Assembler {
    /// Don't use this unless it's important to keep the
    /// top half of the destination register unchanged.
    /// Use movapd when moving double values and movq for integer
    /// values in xmm registers.
    pub unsafe fn movsd_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2); // double
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10); // load
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn movsd_xmm_register_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2); // double
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10); // load
        Self::emit_sse_operand_with_adr(this, dst, src);
    }
}

impl Movsd<XMMRegister, Operand> for Assembler {
    #[inline(always)]
    unsafe fn movsd(this: *mut Self, dst: XMMRegister, src: Operand) {
        Assembler::movsd_xmm_register_operand(this, dst, src)
    }
}

impl Assembler {
    pub unsafe fn movaps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x28);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn movaps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x28);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn shufps(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC6);
        Self::emit_sse_operand_with_src(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn shufpd(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC6);
        Self::emit_sse_operand_with_src(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn movapd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x28);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn movupd(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn movupd_operand(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_op(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x11);
        Self::emit_sse_operand_with_adr(this, src, dst);
    }
}

pub trait Ucomiss<T>: Sized {
    unsafe fn ucomiss(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Assembler {
    pub unsafe fn ucomiss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2E);
        Self::emit_sse_operand_with_src(this, dst, src);
    }
}

impl Ucomiss<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn ucomiss(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::ucomiss(this, dst, src) }
}

impl Assembler {
    pub unsafe fn ucomiss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2E);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }
}

impl Ucomiss<Operand> for Assembler {
    #[inline(always)]
    unsafe fn ucomiss(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::ucomiss_operand(this, dst, src) }
}

impl Assembler {
    /// Don't use this unless it's important to keep the
    /// top half of the destination register unchanged.
    /// Use movaps when moving float values and movd for integer
    /// values in xmm registers.
    pub unsafe fn movss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3); // single
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10); // load
        Self::emit_sse_operand_with_src(this, dst, src);
    }
}

pub trait Movss<T, U>: Sized {
    unsafe fn movss(this: *mut Assembler, dst: T, src: U);
}

impl Assembler {
    pub unsafe fn movss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3); // single
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10); // load
        Self::emit_sse_operand_with_adr(this, dst, src);
    }
}

impl Movss<XMMRegister, Operand> for Assembler {
    #[inline(always)]
    unsafe fn movss(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::movss_operand(this, dst, src) }
}

impl Assembler {
    pub unsafe fn movss_operand_operand(this: *mut Self, src: Operand, dst: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3); // single
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x11); // store
        Self::emit_sse_operand_with_adr(this, dst, src);
    }
}

impl Movss<Operand, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn movss(this: *mut Self, src: Operand, dst: XMMRegister) {
        Assembler::movss_operand_operand(this, src, dst)
    }
}

impl Assembler {
    pub unsafe fn movlps(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x12);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn movlps_operand(this: *mut Self, src: Operand, dst: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x13);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn movhps(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x16);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn movhps_operand(this: *mut Self, src: Operand, dst: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x17);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn cmpps(this: *mut Self, dst: XMMRegister, src: XMMRegister, cmp: i8) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_with_src(this, dst, src);
        Self::emit(this, cmp as u8);
    }

    pub unsafe fn cmpps_operand(this: *mut Self, dst: XMMRegister, src: Operand, cmp: i8) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_with_adr(this, dst, src);
        Self::emit(this, cmp as u8);
    }

    pub unsafe fn cmppd(this: *mut Self, dst: XMMRegister, src: XMMRegister, cmp: i8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_with_src(this, dst, src);
        Self::emit(this, cmp as u8);
    }

    pub unsafe fn cmppd_operand(this: *mut Self, dst: XMMRegister, src: Operand, cmp: i8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_with_adr(this, dst, src);
        Self::emit(this, cmp as u8);
    }

    pub unsafe fn cvtdq2pd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::sse2_instr(this, dst, src, 0xF3, 0x0F, 0xE6);
    }

    pub unsafe fn cvttss2si(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn cvttss2si_xmm_register(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_register_xmm_register(this, dst, src);
    }

    pub unsafe fn cvttsd2si(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn cvttsd2si_xmm_register(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_register_xmm_register(this, dst, src);
    }

    pub unsafe fn cvttss2siq(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_with_reg_xmm_register_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_register_xmm_register(this, dst, src);
    }

    pub unsafe fn cvttss2siq_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_with_reg_operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_register(this, dst, src);
    }

    pub unsafe fn cvttsd2siq(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_rex_64_with_reg_xmm_register_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_register_xmm_register(this, dst, src);
    }

    pub unsafe fn cvttsd2siq_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_rex_64_with_reg_operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2C);
        Self::emit_sse_operand_register(this, dst, src);
    }

    pub unsafe fn cvttps2dq(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_with_reg_xmm_register_operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x5B);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn cvttps2dq_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_with_reg_xmm_register_xmm_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x5B);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn cvtlsi2sd(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn cvtlsi2sd_register(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_xmm_register_with_base_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_with_src_register(this, dst, src);
    }

    pub unsafe fn cvtlsi2ss(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn cvtlsi2ss_register(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_xmm_register_with_base_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_with_src_register(this, dst, src);
    }

    pub unsafe fn cvtqsi2ss(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_with_reg_xmm_register_operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn cvtqsi2ss_register(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex_64_with_reg_xmm_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_with_src_register(this, dst, src);
    }

    pub unsafe fn cvtqsi2sd(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_rex_64_with_reg_xmm_register_operand(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn cvtqsi2sd_register(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_rex_64_with_reg_xmm_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2A);
        Self::emit_sse_operand_with_src_register(this, dst, src);
    }

    pub unsafe fn cvtsd2si(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2D);
        Self::emit_sse_operand_register_xmm_register(this, dst, src);
    }

    pub unsafe fn cvtsd2siq(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_rex_64_with_reg_xmm_register_register(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x2D);
        Self::emit_sse_operand_register_xmm_register(this, dst, src);
    }

    pub unsafe fn haddps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7C);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn haddps_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x7C);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn cmpeqss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_with_src(this, dst, src);
        Self::emit(this, 0); // EQ == 0
    }

    pub unsafe fn cmpeqsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_with_src(this, dst, src);
        Self::emit(this, 0); // EQ == 0
    }

    pub unsafe fn cmpltsd(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xC2);
        Self::emit_sse_operand_with_src(this, dst, src);
        Self::emit(this, 1); // LT == 1
    }
}

pub trait Roundss<T>: Sized {
    unsafe fn roundss(this: *mut Assembler, dst: XMMRegister, src: T, mode: RoundingMode);
}

impl Assembler {
    pub unsafe fn roundss(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x0A);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }
}

impl Roundss<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn roundss(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Assembler::roundss(this, dst, src, mode)
    }
}

impl Assembler {
    pub unsafe fn roundss_operand(this: *mut Self, dst: XMMRegister, src: Operand, mode: RoundingMode) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x0A);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }
}

impl Roundss<Operand> for Assembler {
    #[inline(always)]
    unsafe fn roundss(this: *mut Self, dst: XMMRegister, src: Operand, mode: RoundingMode) {
        Assembler::roundss_operand(this, dst, src, mode)
    }
}

pub trait Roundsd<T>: Sized {
    unsafe fn roundsd(this: *mut Assembler, dst: XMMRegister, src: T, mode: RoundingMode);
}

impl Assembler {
    pub unsafe fn roundsd(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 0x0B);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }
}

impl Roundsd<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn roundsd(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Assembler::roundsd(this, dst, src, mode)
    }
}

impl Assembler {
    pub unsafe fn roundsd_operand(this: *mut Self, dst: XMMRegister, src: Operand, mode: RoundingMode) {
        Self::sse4_instr_operand(this, dst, src, 0x66, 0x0F, 0x3A, 0x0B);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }
}

impl Roundsd<Operand> for Assembler {
    #[inline(always)]
    unsafe fn roundsd(this: *mut Self, dst: XMMRegister, src: Operand, mode: RoundingMode) {
        Assembler::roundsd_operand(this, dst, src, mode)
    }
}

impl Assembler {
    pub unsafe fn roundps(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 8);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }

    pub unsafe fn roundpd(this: *mut Self, dst: XMMRegister, src: XMMRegister, mode: RoundingMode) {
        Self::sse4_instr(this, dst, src, 0x66, 0x0F, 0x3A, 9);
        // Mask precision exception.
        Self::emit(this, mode as u8 | 8);
    }

    pub unsafe fn movmskpd(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x50);
        Self::emit_sse_operand_register_xmm_register(this, dst, src);
    }

    pub unsafe fn movmskps(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x50);
        Self::emit_sse_operand_register_xmm_register(this, dst, src);
    }

    pub unsafe fn pmovmskb(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xD7);
        Self::emit_sse_operand_register_xmm_register(this, dst, src);
    }
}

pub trait Vmovddup<T>: Sized {
    unsafe fn vmovddup(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Assembler {
    pub unsafe fn vmovddup_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::F2,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x12);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    /// AVX instruction
    pub unsafe fn vmovddup(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, dst, XMM0, src, AssemblerVectorLength::L128, SIMDPrefix::F2, Self::_0_F, VexW::WIG);
        Self::emit(this, 0x12);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn vmovshdup(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, dst, XMM0, src, AssemblerVectorLength::L128, SIMDPrefix::F3, Self::_0_F, VexW::WIG);
        Self::emit(this, 0x16);
        Self::emit_sse_operand_with_src(this, dst, src);
    }
}

impl Vmovddup<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vmovddup(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::vmovddup_operand(this, dst, src) }
}

impl Vmovddup<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vmovddup(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::vmovddup(this, dst, src) }
}

impl Assembler {
    pub unsafe fn vmovddup_ymm_register_operand(this: *mut Self, dst: YMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst.base,
            XMM0,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::F2,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x12);
        Self::emit_sse_operand_with_adr(this, dst.base, src);
    }

    pub unsafe fn vmovddup_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst.base,
            XMM0,
            src.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::F2,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x12);
        Self::emit_sse_operand_with_src(this, dst.base, src.base);
    }

    pub unsafe fn vmovshdup_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst.base,
            XMM0,
            src.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x16);
        Self::emit_sse_operand_with_src(this, dst.base, src.base);
    }

    pub unsafe fn vbroadcastss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        Self::emit(this, 0x18);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn vbroadcastss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        Self::emit(this, 0x18);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn vbroadcastss_ymm_register(this: *mut Self, dst: YMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst.base,
            XMM0,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        Self::emit(this, 0x18);
        Self::emit_sse_operand_with_adr(this, dst.base, src);
    }

    pub unsafe fn vbroadcastss_ymm_register_xmm_register(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst.base,
            XMM0,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        Self::emit(this, 0x18);
        Self::emit_sse_operand_with_src(this, dst.base, src);
    }

    pub unsafe fn vbroadcastsd(this: *mut Self, dst: YMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst.base,
            XMM0,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        Self::emit(this, 0x19);
        Self::emit_sse_operand_with_adr(this, dst.base, src);
    }

    pub unsafe fn vbroadcastsd_xmm_register(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst.base,
            XMM0,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        Self::emit(this, 0x19);
        Self::emit_sse_operand_with_src(this, dst.base, src);
    }

    pub unsafe fn vinserti128(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: XMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst.base,
            src1.base,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
        );
        Self::emit(this, 0x38);
        Self::emit_sse_operand_with_src(this, dst.base, src2);
        Self::emit(this, imm8);
    }

    pub unsafe fn vperm2f128(this: *mut Self, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst.base,
            src1.base,
            src2.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
        );
        Self::emit(this, 6);
        Self::emit_sse_operand_with_src(this, dst.base, src2.base);
        Self::emit(this, imm8);
    }

    pub unsafe fn vextractf128(this: *mut Self, dst: XMMRegister, src: YMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            src.base,
            XMM0,
            dst,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
        );
        Self::emit(this, 0x19);
        Self::emit_sse_operand_with_src(this, src.base, dst);
        Self::emit(this, imm8);
    }

    pub unsafe fn fma_instr_operand(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(this, dst.base, src1.base, src2, l, pp, m, w);
        Self::emit(this, op);
        Self::emit_sse_operand_with_adr(this, dst.base, src2);
    }

    pub unsafe fn fma_instr_ymm_register(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        l: AssemblerVectorLength,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, dst.base, src1.base, src2.base, l, pp, m, w);
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst.base, src2.base);
    }
}

pub trait Vmovd<T, U>: Sized {
    unsafe fn vmovd(this: *mut Assembler, dst: T, src: U);
}

impl Assembler {
    pub unsafe fn vmovd(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        let isrc = RegisterBase::<XMMRegister>::from_code(src.base.code());
        Self::emit_vex_prefix(
            this,
            dst,
            XMM0,
            isrc,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
        );
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_with_src_register(this, dst, src);
    }
}

impl Vmovd<XMMRegister, Register> for Assembler {
    #[inline(always)]
    unsafe fn vmovd(this: *mut Self, dst: XMMRegister, src: Register) { Assembler::vmovd(this, dst, src) }
}

impl Assembler {
    pub unsafe fn vmovd_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
        );
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }
}

impl Vmovd<XMMRegister, Operand> for Assembler {
    #[inline(always)]
    unsafe fn vmovd(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::vmovd_operand(this, dst, src) }
}

impl Assembler {
    pub unsafe fn vmovd_register(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::emit_vex_prefix(
            this,
            src,
            XMM0,
            idst,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W0,
        );
        Self::emit(this, 0x7E);
        Self::emit_sse_operand_with_src_register(this, src, dst);
    }
}

impl Vmovd<Register, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vmovd(this: *mut Self, dst: Register, src: XMMRegister) { Assembler::vmovd_register(this, dst, src) }
}

impl Assembler {
    pub unsafe fn vmovq(this: *mut Self, dst: XMMRegister, src: Register) {
        EnsureSpace::new(this);
        let isrc = RegisterBase::<XMMRegister>::from_code(src.base.code());
        Self::emit_vex_prefix(
            this,
            dst,
            XMM0,
            isrc,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W1,
        );
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_with_src_register(this, dst, src);
    }

    pub unsafe fn vmovq_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W1,
        );
        Self::emit(this, 0x6E);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn vmovq_register(this: *mut Self, dst: Register, src: XMMRegister) {
        EnsureSpace::new(this);
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        Self::emit_vex_prefix(
            this,
            src,
            XMM0,
            idst,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::W1,
        );
        Self::emit(this, 0x7E);
        Self::emit_sse_operand_with_src_register(this, src, dst);
    }

    pub unsafe fn vmovdqa(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn vmovdqa_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn vmovdqa_ymm_register(this: *mut Self, dst: YMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst.base,
            YMM0.base,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_with_adr(this, dst.base, src);
    }

    pub unsafe fn vmovdqa_ymm_register_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst.base,
            YMM0.base,
            src.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_with_src(this, dst.base, src.base);
    }
}

pub trait Vmovdqu<T, U>: Sized {
    unsafe fn vmovdqu(this: *mut Assembler, dst: T, src: U);
}

impl Assembler {
    pub unsafe fn vmovdqu(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }
}

impl Vmovdqu<XMMRegister, Operand> for Assembler {
    #[inline(always)]
    unsafe fn vmovdqu(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::vmovdqu(this, dst, src) }
}

impl Assembler {
    pub unsafe fn vmovdqu_operand(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            src,
            XMM0,
            dst,
            AssemblerVectorLength::L128,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_with_adr(this, src, dst);
    }
}

impl Vmovdqu<Operand, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vmovdqu(this: *mut Self, dst: Operand, src: XMMRegister) { Assembler::vmovdqu_operand(this, dst, src) }
}

impl Assembler {
    pub unsafe fn vmovdqu_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, src, XMM0, dst, AssemblerVectorLength::L128, SIMDPrefix::F3, Self::_0_F, VexW::WIG);
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_with_src(this, src, dst);
    }
}

impl Vmovdqu<XMMRegister, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vmovdqu(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Assembler::vmovdqu_xmm_register(this, dst, src)
    }
}

impl Assembler {
    pub unsafe fn vmovdqu_ymm_register(this: *mut Self, dst: YMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst.base,
            YMM0.base,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x6F);
        Self::emit_sse_operand_with_adr(this, dst.base, src);
    }

    pub unsafe fn vmovdqu_operand_ymm_register(this: *mut Self, dst: Operand, src: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            src.base,
            YMM0.base,
            dst,
            AssemblerVectorLength::L256,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_with_adr(this, src.base, dst);
    }

    pub unsafe fn vmovdqu_ymm_register_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            src.base,
            YMM0.base,
            dst.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x7F);
        Self::emit_sse_operand_with_src(this, src.base, dst.base);
    }

    pub unsafe fn vmovlps_xmm_register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x12);
        Self::emit_sse_operand_with_adr(this, dst, src2);
    }

    pub unsafe fn vmovlps(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            src,
            XMM0,
            dst,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x13);
        Self::emit_sse_operand_with_adr(this, src, dst);
    }

    pub unsafe fn vmovhps_xmm_register(this: *mut Self, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x16);
        Self::emit_sse_operand_with_adr(this, dst, src2);
    }

    pub unsafe fn vmovhps(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            src,
            XMM0,
            dst,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x17);
        Self::emit_sse_operand_with_adr(this, src, dst);
    }
}

pub trait Vinstr<T>: Sized {
    unsafe fn vinstr(
        this: *mut Assembler,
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

impl Assembler {
    pub unsafe fn vinstr(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, dst, src1, src2, AssemblerVectorLength::LIG, pp, m, w);
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst, src2);
    }
}

impl Vinstr<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vinstr(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        Assembler::vinstr(this, op, dst, src1, src2, pp, m, w, feature)
    }
}

impl Assembler {
    pub unsafe fn vinstr_operand(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(this, dst, src1, src2, AssemblerVectorLength::LIG, pp, m, w);
        Self::emit(this, op);
        Self::emit_sse_operand_with_adr(this, dst, src2);
    }
}

impl Vinstr<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vinstr(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: Operand,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        Assembler::vinstr_operand(this, op, dst, src1, src2, pp, m, w, feature)
    }
}

pub trait Vinstr_2<Op>: Sized {
    unsafe fn vinstr(
        this: *mut Assembler,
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

impl Assembler {
    pub unsafe fn vinstr_ymm_register_xmm_register_ymm_register(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: YMMRegister,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, dst.base, src1, src2.base, AssemblerVectorLength::L256, pp, m, w);
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst.base, src2.base);
    }

    pub unsafe fn vinstr_ymm_register_ymm_register(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, dst.base, src1.base, src2.base, AssemblerVectorLength::L256, pp, m, w);
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst.base, src2.base);
    }
}

impl Vinstr_2<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vinstr(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: Operand,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        Assembler::vinstr_ymm_register_xmm_register::<Operand>(this, op, dst, src1, src2, pp, m, w, feature)
    }
}

impl Vinstr_2<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vinstr(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        Assembler::vinstr_ymm_register_xmm_register::<XMMRegister>(this, op, dst, src1, src2, pp, m, w, feature)
    }
}

impl Vinstr_2<YMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vinstr(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: XMMRegister,
        src2: YMMRegister,
        pp: SIMDPrefix,
        m: LeadingOpcode,
        w: VexW,
        feature: CpuFeature,
    ) {
        Assembler::vinstr_ymm_register_xmm_register_ymm_register(this, op, dst, src1, src2, pp, m, w, feature)
    }
}

impl Assembler {
    pub unsafe fn vps(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst, src2);
    }

    pub unsafe fn vps_ymm_register(this: *mut Self, op: u8, dst: YMMRegister, src1: YMMRegister, src2: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst.base,
            src1.base,
            src2.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst.base, src2.base);
    }

    pub unsafe fn vps_operand(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_adr(this, dst, src2);
    }

    pub unsafe fn vps_ymm_register_operand(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst.base,
            src1.base,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_adr(this, dst.base, src2);
    }

    pub unsafe fn vps_with_imm8(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: XMMRegister,
        src2: XMMRegister,
        imm8: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst, src2);
        Self::emit(this, imm8);
    }

    pub unsafe fn vps_ymm_register_with_imm8(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
        imm8: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst.base,
            src1.base,
            src2.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst.base, src2.base);
        Self::emit(this, imm8);
    }

    pub unsafe fn vpd_operand(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_adr(this, dst, src2);
    }

    pub unsafe fn vpd(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst,
            src1,
            src2,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst, src2);
    }

    pub unsafe fn vpd_ymm_register_operand(
        this: *mut Self,
        op: u8,
        dst: XMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            src1.base,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_adr(this, dst, src2);
    }

    pub unsafe fn vpd_ymm_register(this: *mut Self, op: u8, dst: XMMRegister, src1: YMMRegister, src2: YMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst,
            src1.base,
            src2.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst, src2.base);
    }

    pub unsafe fn vpd_ymm_register_ymm_register_operand(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: Operand,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst.base,
            src1.base,
            src2,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_adr(this, dst.base, src2);
    }

    pub unsafe fn vpd_ymm_register_ymm_register(
        this: *mut Self,
        op: u8,
        dst: YMMRegister,
        src1: YMMRegister,
        src2: YMMRegister,
    ) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst.base,
            src1.base,
            src2.base,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst.base, src2.base);
    }

    /// F16C Instructions.
    pub unsafe fn vcvtph2ps(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst,
            XMM0,
            src,
            AssemblerVectorLength::LIG,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        Self::emit(this, 0x13);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn vcvtph2ps_ymm_register(this: *mut Self, dst: YMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst.base,
            YMM0.base,
            src,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F38,
            VexW::W0,
        );
        Self::emit(this, 0x13);
        Self::emit_sse_operand_with_src(this, dst.base, src);
    }

    pub unsafe fn vcvtps2ph(this: *mut Self, dst: XMMRegister, src: YMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            src.base,
            XMM0,
            dst,
            AssemblerVectorLength::L256,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
        );
        Self::emit(this, 0x1D);
        Self::emit_sse_operand_with_src(this, src.base, dst);
        Self::emit(this, imm8);
    }

    pub unsafe fn vcvtps2ph_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            src,
            YMM0.base,
            dst,
            AssemblerVectorLength::LIG,
            SIMDPrefix::_66,
            Self::_0_F3_A,
            VexW::W0,
        );
        Self::emit(this, 0x1D);
        Self::emit_sse_operand_with_src(this, src, dst);
        Self::emit(this, imm8);
    }
}

pub trait Vucomiss<T>: Sized {
    unsafe fn vucomiss(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Assembler {
    pub unsafe fn vucomiss(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            dst,
            XMM0,
            src,
            AssemblerVectorLength::LIG,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x2E);
        Self::emit_sse_operand_with_src(this, dst, src);
    }
}

impl Vucomiss<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn vucomiss(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::vucomiss(this, dst, src) }
}

impl Assembler {
    pub unsafe fn vucomiss_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            XMM0,
            src,
            AssemblerVectorLength::LIG,
            SIMDPrefix::NoPrefix,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0x2E);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }
}

impl Vucomiss<Operand> for Assembler {
    #[inline(always)]
    unsafe fn vucomiss(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::vucomiss_operand(this, dst, src) }
}

impl Assembler {
    pub unsafe fn vpmovmskb(this: *mut Self, dst: Register, src: XMMRegister) {
        let idst = RegisterBase::<XMMRegister>::from_code(dst.base.code());
        EnsureSpace::new(this);
        Self::emit_vex_prefix(
            this,
            idst,
            XMM0,
            src,
            AssemblerVectorLength::L128,
            SIMDPrefix::_66,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, 0xD7);
        Self::emit_sse_operand_with_src(this, idst, src);
    }

    pub unsafe fn vss(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix(this, dst, src1, src2, AssemblerVectorLength::LIG, SIMDPrefix::F3, Self::_0_F, VexW::WIG);
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst, src2);
    }

    pub unsafe fn vss_operand(this: *mut Self, op: u8, dst: XMMRegister, src1: XMMRegister, src2: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_operand(
            this,
            dst,
            src1,
            src2,
            AssemblerVectorLength::LIG,
            SIMDPrefix::F3,
            Self::_0_F,
            VexW::WIG,
        );
        Self::emit(this, op);
        Self::emit_sse_operand_with_adr(this, dst, src2);
    }

    /// Most BMI instructions are similar.
    pub unsafe fn bmi1q(this: *mut Self, op: u8, reg: Register, vreg: Register, rm: Register) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register(
            this,
            reg,
            vreg,
            rm,
            AssemblerVectorLength::LZ,
            SIMDPrefix::NoPrefix,
            Self::_0_F38,
            VexW::W1,
        );
        Self::emit(this, op);
        Self::emit_modrm(this, reg, rm);
    }

    pub unsafe fn bmi1q_operand(this: *mut Self, op: u8, reg: Register, vreg: Register, rm: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register_operand(
            this,
            reg,
            vreg,
            rm,
            AssemblerVectorLength::LZ,
            SIMDPrefix::NoPrefix,
            Self::_0_F38,
            VexW::W1,
        );
        Self::emit(this, op);
        Self::emit_operand(this, reg, rm);
    }

    pub unsafe fn bmi1l(this: *mut Self, op: u8, reg: Register, vreg: Register, rm: Register) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register(
            this,
            reg,
            vreg,
            rm,
            AssemblerVectorLength::LZ,
            SIMDPrefix::NoPrefix,
            Self::_0_F38,
            VexW::W0,
        );
        Self::emit(this, op);
        Self::emit_modrm(this, reg, rm);
    }

    pub unsafe fn bmi1l_operand(this: *mut Self, op: u8, reg: Register, vreg: Register, rm: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register_operand(
            this,
            reg,
            vreg,
            rm,
            AssemblerVectorLength::LZ,
            SIMDPrefix::NoPrefix,
            Self::_0_F38,
            VexW::W0,
        );
        Self::emit(this, op);
        Self::emit_operand(this, reg, rm);
    }

    pub unsafe fn tzcntq(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn tzcntq_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn tzcntl(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn tzcntl_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBC);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn lzcntq(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn lzcntq_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn lzcntl(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn lzcntl_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xBD);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn popcntq(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xB8);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn popcntq_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_rex2_or_rex_64_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xB8);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn popcntl(this: *mut Self, dst: Register, src: Register) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_register::<Register>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xB8);
        Self::emit_modrm(this, dst, src);
    }

    pub unsafe fn popcntl_operand(this: *mut Self, dst: Register, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex2_or_rex_32_register::<Operand>(this, dst, src, Rex2MapID::Rex2Map1);
        Self::emit(this, 0xB8);
        Self::emit_operand(this, dst, src);
    }

    pub unsafe fn bmi2q(this: *mut Self, pp: SIMDPrefix, op: u8, reg: Register, vreg: Register, rm: Register) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register(this, reg, vreg, rm, AssemblerVectorLength::LZ, pp, Self::_0_F38, VexW::W1);
        Self::emit(this, op);
        Self::emit_modrm(this, reg, rm);
    }

    pub unsafe fn bmi2q_operand(this: *mut Self, pp: SIMDPrefix, op: u8, reg: Register, vreg: Register, rm: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register_operand(
            this,
            reg,
            vreg,
            rm,
            AssemblerVectorLength::LZ,
            pp,
            Self::_0_F38,
            VexW::W1,
        );
        Self::emit(this, op);
        Self::emit_operand(this, reg, rm);
    }

    pub unsafe fn bmi2l(this: *mut Self, pp: SIMDPrefix, op: u8, reg: Register, vreg: Register, rm: Register) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register(this, reg, vreg, rm, AssemblerVectorLength::LZ, pp, Self::_0_F38, VexW::W0);
        Self::emit(this, op);
        Self::emit_modrm(this, reg, rm);
    }

    pub unsafe fn bmi2l_operand(this: *mut Self, pp: SIMDPrefix, op: u8, reg: Register, vreg: Register, rm: Operand) {
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register_operand(
            this,
            reg,
            vreg,
            rm,
            AssemblerVectorLength::LZ,
            pp,
            Self::_0_F38,
            VexW::W0,
        );
        Self::emit(this, op);
        Self::emit_operand(this, reg, rm);
    }

    pub unsafe fn rorxq(this: *mut Self, dst: Register, src: Register, imm8: u8) {
        let vreg = RegisterBase::<Register>::from_code(0); // VEX.vvvv unused
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register(
            this,
            dst,
            vreg,
            src,
            AssemblerVectorLength::LZ,
            SIMDPrefix::F2,
            Self::_0_F3_A,
            VexW::W1,
        );
        Self::emit(this, 0xF0);
        Self::emit_modrm(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn rorxq_operand(this: *mut Self, dst: Register, src: Operand, imm8: u8) {
        let vreg = RegisterBase::<Register>::from_code(0); // VEX.vvvv unused
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register_operand(
            this,
            dst,
            vreg,
            src,
            AssemblerVectorLength::LZ,
            SIMDPrefix::F2,
            Self::_0_F3_A,
            VexW::W1,
        );
        Self::emit(this, 0xF0);
        Self::emit_operand(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn rorxl(this: *mut Self, dst: Register, src: Register, imm8: u8) {
        let vreg = RegisterBase::<Register>::from_code(0); // VEX.vvvv unused
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register(
            this,
            dst,
            vreg,
            src,
            AssemblerVectorLength::LZ,
            SIMDPrefix::F2,
            Self::_0_F3_A,
            VexW::W0,
        );
        Self::emit(this, 0xF0);
        Self::emit_modrm(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn rorxl_operand(this: *mut Self, dst: Register, src: Operand, imm8: u8) {
        let vreg = RegisterBase::<Register>::from_code(0); // VEX.vvvv unused
        EnsureSpace::new(this);
        Self::emit_vex_prefix_register_operand(
            this,
            dst,
            vreg,
            src,
            AssemblerVectorLength::LZ,
            SIMDPrefix::F2,
            Self::_0_F3_A,
            VexW::W0,
        );
        Self::emit(this, 0xF0);
        Self::emit_operand(this, dst, src);
        Self::emit(this, imm8);
    }

    pub unsafe fn pause(this: *mut Self) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit(this, 0x90);
    }
}

pub trait Movups<T, U>: Sized {
    unsafe fn movups(this: *mut Assembler, dst: T, src: U);
}

impl Assembler {
    pub unsafe fn movups(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10);
        Self::emit_sse_operand_with_src(this, dst, src);
    }
}

impl Movups<XMMRegister, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn movups(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::movups(this, dst, src) }
}

impl Assembler {
    pub unsafe fn movups_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x10);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }
}

impl Movups<XMMRegister, Operand> for Assembler {
    #[inline(always)]
    unsafe fn movups(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::movups_operand(this, dst, src) }
}

impl Assembler {
    pub unsafe fn movups_operand_operand(this: *mut Self, dst: Operand, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_op(this, src, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x11);
        Self::emit_sse_operand_with_adr(this, src, dst);
    }
}

impl Movups<Operand, XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn movups(this: *mut Self, dst: Operand, src: XMMRegister) {
        Assembler::movups_operand_operand(this, dst, src)
    }
}

impl Assembler {
    /// SSE instructions
    pub unsafe fn sse_instr(this: *mut Self, dst: XMMRegister, src: XMMRegister, escape: u8, opcode: u8) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, escape);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn sse_instr_operand(this: *mut Self, dst: XMMRegister, src: Operand, escape: u8, opcode: u8) {
        EnsureSpace::new(this);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, escape);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    /// SSE instructions with prefix and SSE2 instructions
    pub unsafe fn sse2_instr(this: *mut Self, dst: XMMRegister, src: XMMRegister, prefix: u8, escape: u8, opcode: u8) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, escape);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn sse2_instr_operand(
        this: *mut Self,
        dst: XMMRegister,
        src: Operand,
        prefix: u8,
        escape: u8,
        opcode: u8,
    ) {
        EnsureSpace::new(this);
        Self::emit(this, prefix);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, escape);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    /// SSSE3
    pub unsafe fn ssse3_instr(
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
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn ssse3_instr_operand(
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
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    pub unsafe fn sse4_instr_register(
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
        Self::emit_optional_rex_32_xmm_register_with_base_register(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_src_register(this, dst, src);
        Self::emit(this, imm8 as u8);
    }

    pub unsafe fn sse4_instr(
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
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn sse4_instr_operand(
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
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    /// SSE4
    pub unsafe fn sse4_instr_register_register(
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
        Self::emit_optional_rex_32_xmm_register_with_base_register(this, src, dst);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_src_register(this, src, dst);
        Self::emit(this, imm8 as u8);
    }

    pub unsafe fn sse4_instr_operand_operand(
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
        Self::emit_optional_rex_32_xmm_register_with_op(this, src, dst);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_adr(this, src, dst);
        Self::emit(this, imm8 as u8);
    }

    /// SSE4.2
    pub unsafe fn sse4_2_instr(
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
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn sse4_2_instr_operand(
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
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, escape1);
        Self::emit(this, escape2);
        Self::emit(this, opcode);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }

    /// SSE3
    pub unsafe fn lddqu(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0xF0);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }
}

pub trait Movddup<T>: Sized {
    unsafe fn movddup(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Assembler {
    pub unsafe fn movddup(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x12);
        Self::emit_sse_operand_with_src(this, dst, src);
    }
}

impl Movddup<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn movddup(this: *mut Self, dst: XMMRegister, src: XMMRegister) { Assembler::movddup(this, dst, src) }
}

impl Assembler {
    pub unsafe fn movddup_operand(this: *mut Self, dst: XMMRegister, src: Operand) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x12);
        Self::emit_sse_operand_with_adr(this, dst, src);
    }
}

impl Movddup<Operand> for Assembler {
    #[inline(always)]
    unsafe fn movddup(this: *mut Self, dst: XMMRegister, src: Operand) { Assembler::movddup_operand(this, dst, src) }
}

impl Assembler {
    pub unsafe fn movshdup(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x16);
        Self::emit_sse_operand_with_src(this, dst, src);
    }

    pub unsafe fn psrldq(this: *mut Self, dst: XMMRegister, shift: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register(this, dst);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x73);
        Self::emit_sse_operand(this, dst);
        Self::emit(this, shift);
    }
}

pub trait Pshufhw<T>: Sized {
    unsafe fn pshufhw(this: *mut Assembler, dst: XMMRegister, src: T, shuffle: u8);
}

impl Assembler {
    pub unsafe fn pshufhw(this: *mut Self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_with_src(this, dst, src);
        Self::emit(this, shuffle);
    }
}

impl Pshufhw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn pshufhw(this: *mut Self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        Assembler::pshufhw(this, dst, src, shuffle)
    }
}

impl Assembler {
    pub unsafe fn pshufhw_operand(this: *mut Self, dst: XMMRegister, src: Operand, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF3);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_with_adr(this, dst, src);
        Self::emit(this, shuffle);
    }
}

impl Pshufhw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn pshufhw(this: *mut Self, dst: XMMRegister, src: Operand, shuffle: u8) {
        Assembler::pshufhw_operand(this, dst, src, shuffle)
    }
}

pub trait Pshuflw<T>: Sized {
    unsafe fn pshuflw(this: *mut Assembler, dst: XMMRegister, src: T, shuffle: u8);
}

impl Assembler {
    pub unsafe fn pshuflw(this: *mut Self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_with_src(this, dst, src);
        Self::emit(this, shuffle);
    }
}

impl Pshuflw<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn pshuflw(this: *mut Self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        Assembler::pshuflw(this, dst, src, shuffle)
    }
}

impl Assembler {
    pub unsafe fn pshuflw_operand(this: *mut Self, dst: XMMRegister, src: Operand, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0xF2);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_with_adr(this, dst, src);
        Self::emit(this, shuffle);
    }
}

impl Pshuflw<Operand> for Assembler {
    #[inline(always)]
    unsafe fn pshuflw(this: *mut Self, dst: XMMRegister, src: Operand, shuffle: u8) {
        Assembler::pshuflw_operand(this, dst, src, shuffle)
    }
}

impl Assembler {
    pub unsafe fn pshufd(this: *mut Self, dst: XMMRegister, src: XMMRegister, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_base(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_with_src(this, dst, src);
        Self::emit(this, shuffle);
    }

    pub unsafe fn pshufd_operand(this: *mut Self, dst: XMMRegister, src: Operand, shuffle: u8) {
        EnsureSpace::new(this);
        Self::emit(this, 0x66);
        Self::emit_optional_rex_32_xmm_register_with_op(this, dst, src);
        Self::emit(this, 0x0F);
        Self::emit(this, 0x70);
        Self::emit_sse_operand_with_adr(this, dst, src);
        Self::emit(this, shuffle);
    }
}

pub trait EmitSseOperand<T>: Sized {
    unsafe fn emit_sse_operand(this: *mut Assembler, dst: XMMRegister, src: T);
}

impl Assembler {
    pub unsafe fn emit_sse_operand_with_adr(this: *mut Self, reg: XMMRegister, adr: Operand) {
        let ireg = RegisterBase::<Register>::from_code(reg.base.code());
        Self::emit_operand(this, ireg, adr);
    }
}

impl EmitSseOperand<Operand> for Assembler {
    #[inline(always)]
    unsafe fn emit_sse_operand(this: *mut Self, reg: XMMRegister, adr: Operand) {
        Assembler::emit_sse_operand_with_adr(this, reg, adr)
    }
}

impl Assembler {
    pub unsafe fn emit_sse_operand_register(this: *mut Self, reg: Register, adr: Operand) {
        Self::emit_operand(this, reg, adr);
    }

    /// The first argument is the reg field, the second argument is the r/m field.
    pub unsafe fn emit_sse_operand_with_src(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Self::emit(this, (0xC0 | (dst.low_bits() << 3) | src.low_bits()) as u8);
    }
}

impl EmitSseOperand<XMMRegister> for Assembler {
    #[inline(always)]
    unsafe fn emit_sse_operand(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        Assembler::emit_sse_operand_with_src(this, dst, src)
    }
}

impl Assembler {
    pub unsafe fn emit_sse_operand_with_src_register(this: *mut Self, dst: XMMRegister, src: Register) {
        Self::emit(this, (0xC0 | (dst.low_bits() << 3) | src.low_bits()) as u8);
    }

    pub unsafe fn emit_sse_operand_register_xmm_register(this: *mut Self, dst: Register, src: XMMRegister) {
        Self::emit(this, (0xC0 | (dst.low_bits() << 3) | src.low_bits()) as u8);
    }

    pub unsafe fn emit_sse_operand(this: *mut Self, dst: XMMRegister) {
        Self::emit(this, (0xD8 | dst.low_bits()) as u8);
    }

    pub unsafe fn emit_sse_operand_with_adr_and_cd8_scale(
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
        Self::emit_operand_i32(this, reg.low_bits(), adr);
    }

    pub unsafe fn vinstr_evex(
        this: *mut Self,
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
        EnsureSpace::new(this);
        Self::emit_evex_prefix(this, dst, src1, src2, AssemblerVectorLength::L128, pp, m, w, mask, z);
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst, src2);
    }

    pub unsafe fn vinstr_evex_operand(
        this: *mut Self,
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
        EnsureSpace::new(this);
        Self::emit_evex_prefix_operand(this, dst, src1, src2, AssemblerVectorLength::L128, pp, m, w, mask, z);
        Self::emit(this, op);
        let cd8_scale = Self::tuple_type_to_n(tuple_type, w, /* vlen= */ 16);
        Self::emit_sse_operand_with_adr_and_cd8_scale(this, dst, src2, cd8_scale);
    }

    pub unsafe fn vinstr_evex_ymm_register(
        this: *mut Self,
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
        EnsureSpace::new(this);
        Self::emit_evex_prefix(this, dst.base, src1.base, src2.base, AssemblerVectorLength::L256, pp, m, w, mask, z);
        Self::emit(this, op);
        Self::emit_sse_operand_with_src(this, dst.base, src2.base);
    }

    pub unsafe fn vinstr_evex_ymm_register_operand(
        this: *mut Self,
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
        EnsureSpace::new(this);
        Self::emit_evex_prefix_operand(this, dst.base, src1.base, src2, AssemblerVectorLength::L256, pp, m, w, mask, z);
        Self::emit(this, op);
        let cd8_scale = Self::tuple_type_to_n(tuple_type, w, /* vlen= */ 32);
        Self::emit_sse_operand_with_adr_and_cd8_scale(this, dst.base, src2, cd8_scale);
    }

    /// vpsraq — imm8 (opcode 0x72 /4; dst goes in EVEX.vvvv)
    pub unsafe fn vpsraq_u8(this: *mut Self, dst: XMMRegister, src: XMMRegister, imm8: u8) {
        // Opcode 0x72 /4: reg field carries the /4 extension (xmm4); the shift dst is
        // encoded in EVEX.vvvv, the source in ModR/M.rm.
        Self::vinstr_evex(
            this,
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
        Self::emit(this, imm8);
    }

    pub unsafe fn vpsraq_ymm_register(this: *mut Self, dst: YMMRegister, src: YMMRegister, imm8: u8) {
        Self::vinstr_evex_ymm_register(
            this,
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
        Self::emit(this, imm8);
    }

    pub unsafe fn vpsraq_operand(this: *mut Self, dst: XMMRegister, src: Operand, imm8: u8) {
        Self::vinstr_evex_operand(
            this,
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

    pub unsafe fn dq_label(this: *mut Self, label: *mut Label) {
        EnsureSpace::new(this);
        if (*label).is_bound() {
            deque::<i32>::push_back_move::<128>(
                &raw mut (*this).internal_reference_positions,
                &mut AssemblerBase::pc_offset(this as *const AssemblerBase),
            );
            Self::emit_immediate64(
                this,
                Immediate64::new_usize(
                    ((*this).base.buffer_start as usize).wrapping_add((*label).pos() as usize),
                    RelocInfoMode::INTERNAL_REFERENCE,
                ),
            );
        } else {
            Self::record_reloc_info(this, RelocInfoMode::INTERNAL_REFERENCE, 0);
            Self::emitl(this, 0); // Zero for the first 32bit marks it as 64bit absolute address.
            if (*label).is_linked() {
                Self::emitl(this, (*label).pos() as u32);
                Label::link_to(
                    label,
                    AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(size_of::<i32>() as i32),
                    LabelDistance::Far,
                );
            } else {
                let current = AssemblerBase::pc_offset(this as *const AssemblerBase);
                Self::emitl(this, current as u32);
                Label::link_to(label, current, LabelDistance::Far);
            }
        }
    }

    pub unsafe fn write_builtin_jump_table_entry(this: *mut Self, label: *mut Label, table_pos: i32) {
        EnsureSpace::new(this);
        check!((*label).is_bound(), c"label->is_bound()");
        let value = (*label).pos().wrapping_sub(table_pos);
        Self::emitl(this, value as u32);
    }

    pub unsafe fn write_builtin_jump_table_infos(this: *mut Self) -> i32 {
        if JumpTableInfoWriter::entry_count(&raw const (*this).builtin_jump_table_info_writer) == 0 {
            return 0;
        }
        check!(false, c"V8_JUMP_TABLE_INFO_BOOL");
        let offset = AssemblerBase::pc_offset(this as *const AssemblerBase);
        JumpTableInfoWriter::emit(&raw mut (*this).builtin_jump_table_info_writer, this);
        let size = AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(offset);
        size
    }

    // Relocation information implementations.

    /// record reloc info for current pc
    pub unsafe fn record_reloc_info(this: *mut Self, rmode: RelocInfoMode, data: isize) {
        if !AssemblerBase::should_record_reloc_info(this as *const AssemblerBase, rmode) {
            return;
        }
        let rinfo = RelocInfo::with_data((*this).base.pc as usize, rmode, data, NULL_ADDRESS);
        RelocInfoWriter::write(&raw mut (*this).reloc_info_writer, &raw const rinfo);
    }
}

pub static APPLY_MASK: rt::Const<i32> = rt::Const::new(37058);

impl RelocInfo {
    /// Is the pointer this relocation info refers to coded like a plain pointer
    /// or is it strange in some way (e.g. relative or patched into a series of
    /// instructions).
    pub unsafe fn is_coded_specially(this: *mut Self) -> bool {
        // The deserializer needs to know whether a pointer is specially coded.  Being
        // specially coded on x64 means that it is a relative 32 bit address, as used
        // by branch instructions.
        (1i32.wrapping_shl((*this).rmode as u32) & *APPLY_MASK.p()) != 0
    }

    /// If true, the pointer this relocation info refers to is an entry in the
    /// constant pool, otherwise the pointer is embedded in the instruction stream.
    pub unsafe fn is_in_constant_pool(this: *mut Self) -> bool { false }
}

impl Assembler {
    pub unsafe fn poppq(this: *mut Self, dst: Register) { unreachable!() }

    /// APX instructions
    pub unsafe fn pushpq(this: *mut Self, src: Register) { unreachable!() }

    pub unsafe fn push2q(this: *mut Self, src1: Register, src2: Register) { unreachable!() }

    pub unsafe fn push2pq(this: *mut Self, src1: Register, src2: Register) { unreachable!() }

    pub unsafe fn pop2q(this: *mut Self, dst1: Register, dst2: Register) { unreachable!() }

    pub unsafe fn pop2pq(this: *mut Self, dst1: Register, dst2: Register) { unreachable!() }

    /// Emit machine code for conditional instructions in APX
    pub unsafe fn ccmp_ctest_op(
        this: *mut Self,
        op: u8,
        dst: Register,
        rm: Register,
        dcc: EnumSet<OszcBit, u8>,
        scc: Condition,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn ccmp_ctest_op_operand(
        this: *mut Self,
        op: u8,
        dst: Register,
        rm: Operand,
        dcc: EnumSet<OszcBit, u8>,
        scc: Condition,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn immediate_ccmp_op(
        this: *mut Self,
        subcode: u8,
        dst: Operand,
        src: Immediate,
        dcc: EnumSet<OszcBit, u8>,
        scc: Condition,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn immediate_ccmp_op_register(
        this: *mut Self,
        subcode: u8,
        dst: Register,
        src: Immediate,
        dcc: EnumSet<OszcBit, u8>,
        scc: Condition,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn immediate_ctest_op(
        this: *mut Self,
        subcode: u8,
        dst: Operand,
        src: Immediate,
        dcc: EnumSet<OszcBit, u8>,
        scc: Condition,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn immediate_ctest_op_register(
        this: *mut Self,
        subcode: u8,
        dst: Register,
        src: Immediate,
        dcc: EnumSet<OszcBit, u8>,
        scc: Condition,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn setzucc(this: *mut Self, cc: Condition, reg: Register) { unreachable!() }

    pub unsafe fn jmpabs(this: *mut Self, target: Immediate64) { unreachable!() }

    /// CMOVcc
    pub unsafe fn emit_cmov(this: *mut Self, cc: Condition, ndd: Register, reg: Register, rm: Register, size: i32) {
        unreachable!()
    }

    pub unsafe fn emit_cmov_operand(
        this: *mut Self,
        cc: Condition,
        ndd: Register,
        reg: Register,
        rm: Operand,
        size: i32,
    ) {
        unreachable!()
    }

    /// CFCMOVcc
    pub unsafe fn emit_cfcmov(this: *mut Self, cc: Condition, reg: Register, rm: Register, size: i32) { unreachable!() }

    pub unsafe fn emit_cfcmov_operand(this: *mut Self, cc: Condition, reg: Register, rm: Operand, size: i32) {
        unreachable!()
    }

    pub unsafe fn emit_cfcmov_operand_operand(this: *mut Self, cc: Condition, rm: Operand, reg: Register, size: i32) {
        unreachable!()
    }

    pub unsafe fn emit_cfcmov_register(
        this: *mut Self,
        cc: Condition,
        ndd: Register,
        reg: Register,
        rm: Register,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn emit_cfcmov_operand_register(
        this: *mut Self,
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
    pub unsafe fn ndd_arithmetic_op(
        this: *mut Self,
        opcode: u8,
        dst: Register,
        reg: Register,
        rm_reg: Register,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn ndd_arithmetic_op_operand(
        this: *mut Self,
        opcode: u8,
        dst: Register,
        reg: Register,
        op: Operand,
        size: i32,
    ) {
        unreachable!()
    }

    /// Operate on operands/registers with pointer size, 32-bit or 64-bit size.
    pub unsafe fn ndd_immediate_arithmetic_op(
        this: *mut Self,
        subcode: u8,
        dst: Register,
        src1: Register,
        src2: Immediate,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn ndd_immediate_arithmetic_op_operand(
        this: *mut Self,
        subcode: u8,
        dst: Register,
        src1: Operand,
        src2: Immediate,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn emit_not_register(this: *mut Self, dst: Register, src: Register, size: i32) { unreachable!() }

    pub unsafe fn emit_not_operand_register(this: *mut Self, dst: Register, src: Operand, size: i32) { unreachable!() }

    /// APX NDD neg
    pub unsafe fn negl_with_src(this: *mut Self, dst: Register, src: Register) { unreachable!() }

    pub unsafe fn negl_with_src_operand(this: *mut Self, dst: Register, src: Operand) { unreachable!() }

    pub unsafe fn negq_with_src(this: *mut Self, dst: Register, src: Register) { unreachable!() }

    pub unsafe fn negq_with_src_operand(this: *mut Self, dst: Register, src: Operand) { unreachable!() }

    /// Emit NDD version machine code for a shift operation.
    pub unsafe fn shift_register_immediate(
        this: *mut Self,
        dst: Register,
        src: Register,
        shift_amount: Immediate,
        subcode: i32,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn shift_operand_register_immediate(
        this: *mut Self,
        dst: Register,
        src: Operand,
        shift_amount: Immediate,
        subcode: i32,
        size: i32,
    ) {
        unreachable!()
    }

    pub unsafe fn shift_register(this: *mut Self, dst: Register, src: Register, subcode: i32, size: i32) {
        unreachable!()
    }

    pub unsafe fn shift_operand_register(this: *mut Self, dst: Register, src: Operand, subcode: i32, size: i32) {
        unreachable!()
    }
}
