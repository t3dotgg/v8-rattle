// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/reloc-info-inl.h, src/codegen/reloc-info.cc, src/codegen/reloc-info.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::bounds::is_in_range_reloc_info_mode;
use crate::src::base::strong_alias::{StrongAlias, eq_2};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::base::vlq::{Call, Call_2, vlq_decode_unsigned, vlq_encode_unsigned};
use crate::src::codegen::code_reference::CodeReference;
use crate::src::codegen::x64::assembler_x64::{APPLY_MASK, Assembler};
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{BITS_PER_BYTE, BITS_PER_INT, INT_SIZE, JS_DISPATCH_HANDLE_SIZE, NULL_JS_DISPATCH_HANDLE};
use crate::src::flags::flags::FlagValues;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBaseTrustedByteArray;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitorVtable};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::utils::is_uintn;

/// Specifies whether to perform icache flush operations on RelocInfo updates.
/// If FLUSH_ICACHE_IF_NEEDED, the icache will always be flushed if an
/// instruction was modified. If SKIP_ICACHE_FLUSH the flush will always be
/// skipped (only use this if you will flush the icache manually before it is
/// executed).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ICacheFlushMode {
    FLUSH_ICACHE_IF_NEEDED,
    SKIP_ICACHE_FLUSH,
}

// -----------------------------------------------------------------------------
// Implementation of RelocInfoWriter and RelocIterator
//
// Relocation information is written backwards in memory, from high addresses
// towards low addresses, byte by byte.  Therefore, in the encodings listed
// below, the first byte listed it at the highest address, and successive
// bytes in the record are at progressively lower addresses.
//
// Encoding
//
// The most common modes are given single-byte encodings.  Also, it is
// easy to identify the type of reloc info and skip unwanted modes in
// an iteration.
//
// The encoding relies on the fact that there are fewer than 14
// different relocation modes using standard non-compact encoding.
//
// The first byte of a relocation record has a tag in its low 2 bits:
// Here are the record schemes, depending on the low tag and optional higher
// tags.
//
// Low tag:
//   00: embedded_object:      [6-bit pc delta] 00
//
//   01: code_target:          [6-bit pc delta] 01
//
//   10: wasm_stub_call:       [6-bit pc delta] 10
//
//   11: long_record           [6 bit reloc mode] 11
//                             followed by pc delta
//                             followed by optional data depending on type.
//
//  If a pc delta exceeds 6 bits, it is split into a remainder that fits into
//  6 bits and a part that does not. The latter is encoded as a long record
//  with PC_JUMP as pseudo reloc info mode. The former is encoded as part of
//  the following record in the usual way. The long pc jump record has variable
//  length:
//               pc-jump:        [PC_JUMP] 11
//                               1 [7 bits data]
//                                  ...
//                               0 [7 bits data]
//               (Bits 6..31 of pc delta, encoded with VLQ.)

pub const TAG_BITS: i32 = 2;

pub const TAG_MASK: i32 = (1 << TAG_BITS) - 1;

pub const LONG_TAG_BITS: i32 = 6;

pub const EMBEDDED_OBJECT_TAG: i32 = 0;

pub const CODE_TARGET_TAG: i32 = 1;

pub const WASM_STUB_CALL_TAG: i32 = 2;

pub const DEFAULT_TAG: i32 = 3;

pub const SMALL_PC_DELTA_BITS: i32 = BITS_PER_BYTE - TAG_BITS;

pub const SMALL_PC_DELTA_MASK: i32 = (1 << SMALL_PC_DELTA_BITS) - 1;

// -----------------------------------------------------------------------------
// Relocation information

// Relocation information consists of the address (pc) of the datum
// to which the relocation information applies, the relocation mode
// (rmode), and an optional data field. The relocation mode may be
// "descriptive" and not indicate a need for relocation, but simply
// describe a property of the datum. Such rmodes are useful for GC
// and nice disassembly output.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocInfo {
    /// On ARM/ARM64, note that pc is the address of the instruction referencing
    /// the constant pool and not the address of the constant pool entry.
    pub pc: usize,
    pub rmode: RelocInfoMode,
    pub data: isize,
    pub constant_pool: usize,
}
const _: () = assert!(RelocInfoMode::NUMBER_OF_MODES as i32 <= BITS_PER_INT);

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RelocInfoMode {
    // Please note the order is important (see IsRealRelocMode, is_gc_reloc_mode,
    // and is_shareable_reloc_mode predicates below).
    /// Never recorded value. Most common one, hence value 0.
    NO_INFO,
    CODE_TARGET,
    /// TODO(ishell): rename to NEAR_CODE_TARGET.
    /// LAST_CODE_TARGET_MODE
    RELATIVE_CODE_TARGET,
    COMPRESSED_EMBEDDED_OBJECT,
    FULL_EMBEDDED_OBJECT,
    /// An integer JSDispatchHandle, referring to an entry in the
    /// JSDispatchTable.
    /// LAST_GCED_ENUM
    JS_DISPATCH_HANDLE,
    /// FIRST_SHAREABLE_RELOC_MODE
    WASM_CALL,
    WASM_STUB_CALL,
    WASM_CODE_POINTER_TABLE_ENTRY,
    WASM_CANONICAL_SIG_ID,
    WASM_CODE_POINTER,
    /// The address of an external C++ function.
    EXTERNAL_REFERENCE,
    /// An address inside the same function.
    INTERNAL_REFERENCE,
    /// Encoded internal reference, used only on RISCV64, RISCV32, MIPS64
    /// and PPC.
    INTERNAL_REFERENCE_ENCODED,
    /// An off-heap instruction stream target. See:
    /// https://docs.google.com/document/d/1XmiXT54FQ0qqroWzRc8nzrpSSo_xoyFRkVgmonONEJk
    /// TODO(ishell): rename to BUILTIN_ENTRY.
    /// FIRST_BUILTIN_ENTRY_MODE
    OFF_HEAP_TARGET,
    /// An un-embedded off-heap instruction stream target.
    /// See http://crbug.com/v8/11527 for details.
    /// LAST_BUILTIN_ENTRY_MODE
    NEAR_BUILTIN_ENTRY,
    /// Marks constant and veneer pools. Only used on ARM and ARM64.
    /// They use a custom noncompact encoding.
    CONST_POOL,
    VENEER_POOL,
    DEOPT_SCRIPT_OFFSET,
    /// Deoptimization source position.
    DEOPT_INLINING_ID,
    /// Deoptimization reason index.
    DEOPT_REASON,
    /// Deoptimization inlining id.
    DEOPT_ID,
    /// Id of the node that caused deoptimization. This
    /// information is only recorded in debug builds.
    DEOPT_NODE_ID,
    /// This is not an actual reloc mode, but used to encode a long pc jump that
    /// cannot be encoded as part of another record.
    PC_JUMP,
    /// Pseudo-types
    NUMBER_OF_MODES,
}

impl RelocInfoMode {
    pub const LAST_CODE_TARGET_MODE: Self = Self::RELATIVE_CODE_TARGET;

    pub const FIRST_REAL_RELOC_MODE: Self = Self::CODE_TARGET;

    pub const LAST_REAL_RELOC_MODE: Self = Self::VENEER_POOL;

    pub const FIRST_EMBEDDED_OBJECT_RELOC_MODE: Self = Self::COMPRESSED_EMBEDDED_OBJECT;

    pub const LAST_EMBEDDED_OBJECT_RELOC_MODE: Self = Self::FULL_EMBEDDED_OBJECT;

    pub const LAST_GCED_ENUM: Self = Self::JS_DISPATCH_HANDLE;

    pub const FIRST_BUILTIN_ENTRY_MODE: Self = Self::OFF_HEAP_TARGET;

    pub const LAST_BUILTIN_ENTRY_MODE: Self = Self::NEAR_BUILTIN_ENTRY;

    pub const FIRST_SHAREABLE_RELOC_MODE: Self = Self::WASM_CALL;

    pub const FIRST_DEOPT_MODE: Self = Self::DEOPT_SCRIPT_OFFSET;

    pub const LAST_DEOPT_MODE: Self = Self::DEOPT_NODE_ID;
}

impl RelocInfoMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn mode(number: i8) -> Self {
        if !matches!(number, 0..=24) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl RelocInfo {
    #[inline]
    pub unsafe fn with_data(pc: usize, rmode: RelocInfoMode, data: isize, constant_pool: usize) -> Self {
        Self { pc, rmode, data, constant_pool }
    }

    /// Convenience ctor.
    #[inline]
    pub unsafe fn new(pc: usize, rmode: RelocInfoMode) -> Self { Self::with_data(pc, rmode, 0, NULL_ADDRESS) }

    /// Is the relocation mode affected by GC?
    #[inline]
    pub unsafe fn is_gc_reloc_mode(mode: RelocInfoMode) -> bool { mode as i32 <= RelocInfoMode::LAST_GCED_ENUM as i32 }

    #[inline]
    pub unsafe fn is_shareable_reloc_mode(mode: RelocInfoMode) -> bool {
        matches!(mode, RelocInfoMode::NO_INFO) || mode as i32 >= RelocInfoMode::FIRST_SHAREABLE_RELOC_MODE as i32
    }

    #[inline]
    pub unsafe fn is_code_target(mode: RelocInfoMode) -> bool { matches!(mode, RelocInfoMode::CODE_TARGET) }

    #[inline]
    pub unsafe fn is_code_target_mode(mode: RelocInfoMode) -> bool {
        mode as i32 <= RelocInfoMode::LAST_CODE_TARGET_MODE as i32
    }

    #[inline]
    pub unsafe fn is_full_embedded_object(mode: RelocInfoMode) -> bool {
        matches!(mode, RelocInfoMode::FULL_EMBEDDED_OBJECT)
    }

    #[inline]
    pub unsafe fn is_compressed_embedded_object(mode: RelocInfoMode) -> bool {
        matches!(mode, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT)
    }

    #[inline]
    pub unsafe fn is_embedded_object_mode(mode: RelocInfoMode) -> bool {
        is_in_range_reloc_info_mode(
            mode,
            RelocInfoMode::FIRST_EMBEDDED_OBJECT_RELOC_MODE,
            RelocInfoMode::LAST_EMBEDDED_OBJECT_RELOC_MODE,
        )
    }

    #[inline]
    pub unsafe fn is_wasm_call(mode: RelocInfoMode) -> bool { matches!(mode, RelocInfoMode::WASM_CALL) }

    #[inline]
    pub unsafe fn is_wasm_stub_call(mode: RelocInfoMode) -> bool { matches!(mode, RelocInfoMode::WASM_STUB_CALL) }

    #[inline]
    pub unsafe fn is_wasm_code_pointer(mode: RelocInfoMode) -> bool { matches!(mode, RelocInfoMode::WASM_CODE_POINTER) }

    #[inline]
    pub unsafe fn is_wasm_code_pointer_table_entry(mode: RelocInfoMode) -> bool {
        matches!(mode, RelocInfoMode::WASM_CODE_POINTER_TABLE_ENTRY)
    }

    #[inline]
    pub unsafe fn is_const_pool(mode: RelocInfoMode) -> bool { matches!(mode, RelocInfoMode::CONST_POOL) }

    #[inline]
    pub unsafe fn is_veneer_pool(mode: RelocInfoMode) -> bool { matches!(mode, RelocInfoMode::VENEER_POOL) }

    #[inline]
    pub unsafe fn is_deopt_position(mode: RelocInfoMode) -> bool {
        matches!(mode, RelocInfoMode::DEOPT_SCRIPT_OFFSET | RelocInfoMode::DEOPT_INLINING_ID)
    }

    #[inline]
    pub unsafe fn is_deopt_reason(mode: RelocInfoMode) -> bool { matches!(mode, RelocInfoMode::DEOPT_REASON) }

    #[inline]
    pub unsafe fn is_deopt_id(mode: RelocInfoMode) -> bool { matches!(mode, RelocInfoMode::DEOPT_ID) }

    #[inline]
    pub unsafe fn is_deopt_node_id(mode: RelocInfoMode) -> bool { matches!(mode, RelocInfoMode::DEOPT_NODE_ID) }

    #[inline]
    pub unsafe fn is_external_reference(mode: RelocInfoMode) -> bool {
        matches!(mode, RelocInfoMode::EXTERNAL_REFERENCE)
    }

    #[inline]
    pub unsafe fn is_internal_reference(mode: RelocInfoMode) -> bool {
        matches!(mode, RelocInfoMode::INTERNAL_REFERENCE)
    }

    #[inline]
    pub unsafe fn is_internal_reference_encoded(mode: RelocInfoMode) -> bool {
        matches!(mode, RelocInfoMode::INTERNAL_REFERENCE_ENCODED)
    }

    #[inline]
    pub unsafe fn is_near_builtin_entry(mode: RelocInfoMode) -> bool {
        matches!(mode, RelocInfoMode::NEAR_BUILTIN_ENTRY)
    }

    #[inline]
    pub unsafe fn is_builtin_entry_mode(mode: RelocInfoMode) -> bool {
        is_in_range_reloc_info_mode(
            mode,
            RelocInfoMode::FIRST_BUILTIN_ENTRY_MODE,
            RelocInfoMode::LAST_BUILTIN_ENTRY_MODE,
        )
    }

    #[inline]
    pub unsafe fn is_js_dispatch_handle(mode: RelocInfoMode) -> bool {
        matches!(mode, RelocInfoMode::JS_DISPATCH_HANDLE)
    }

    #[inline]
    pub unsafe fn is_no_info(mode: RelocInfoMode) -> bool { matches!(mode, RelocInfoMode::NO_INFO) }

    #[inline]
    pub unsafe fn is_only_for_serializer(mode: RelocInfoMode) -> bool {
        matches!(mode, RelocInfoMode::EXTERNAL_REFERENCE | RelocInfoMode::OFF_HEAP_TARGET)
    }

    #[inline]
    pub unsafe fn mode_mask(mode: RelocInfoMode) -> i32 { 1i32.wrapping_shl(mode as u32) }

    /// Accessors
    #[inline]
    pub unsafe fn pc(this: *const Self) -> usize { (*this).pc }

    #[inline]
    pub unsafe fn rmode(this: *const Self) -> RelocInfoMode { (*this).rmode }

    #[inline]
    pub unsafe fn data(this: *const Self) -> isize { (*this).data }

    #[inline]
    pub unsafe fn embedded_object_mode_mask() -> i32 {
        Self::mode_mask(RelocInfoMode::FULL_EMBEDDED_OBJECT)
            | Self::mode_mask(RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT)
    }

    #[inline]
    pub unsafe fn js_dispatch_handle_mode_mask() -> i32 { Self::mode_mask(RelocInfoMode::JS_DISPATCH_HANDLE) }

    /// In addition to modes covered by the apply mask (which is applied at GC
    /// time, among others), this covers all modes that are relocated by
    /// InstructionStream::CopyFromNoFlush after code generation.
    #[inline]
    pub unsafe fn post_codegen_relocation_mask() -> i32 {
        Self::mode_mask(RelocInfoMode::CODE_TARGET)
            | Self::mode_mask(RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT)
            | Self::mode_mask(RelocInfoMode::FULL_EMBEDDED_OBJECT)
            | Self::mode_mask(RelocInfoMode::NEAR_BUILTIN_ENTRY)
            | Self::mode_mask(RelocInfoMode::WASM_STUB_CALL)
            | Self::mode_mask(RelocInfoMode::RELATIVE_CODE_TARGET)
            | Self::js_dispatch_handle_mode_mask()
            | *APPLY_MASK.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableRelocInfo {
    pub base: RelocInfo,
    pub jit_allocation: *mut WritableJitAllocation,
}

impl WritableRelocInfo {
    #[inline]
    pub unsafe fn new(jit_allocation: *mut WritableJitAllocation, pc: usize, rmode: RelocInfoMode) -> Self {
        Self { base: RelocInfo::new(pc, rmode), jit_allocation }
    }

    #[inline]
    pub unsafe fn with_data(
        jit_allocation: *mut WritableJitAllocation,
        pc: usize,
        rmode: RelocInfoMode,
        data: isize,
        constant_pool: usize,
    ) -> Self {
        Self { base: RelocInfo::with_data(pc, rmode, data, constant_pool), jit_allocation }
    }
}

/// RelocInfoWriter serializes a stream of relocation info. It writes towards
/// lower addresses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocInfoWriter {
    pub pos: *mut u8,
    pub last_pc: *mut u8,
}

impl RelocInfoWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { pos: std::ptr::null_mut::<u8>(), last_pc: std::ptr::null_mut::<u8>() } }

    #[inline]
    pub unsafe fn pos(this: *const Self) -> *mut u8 { (*this).pos }

    #[inline]
    pub unsafe fn last_pc(this: *const Self) -> *mut u8 { (*this).last_pc }

    /// Update the state of the stream after reloc info buffer
    /// and/or code is moved while the stream is active.
    #[inline]
    pub unsafe fn reposition(this: *mut Self, pos: *mut u8, pc: *mut u8) {
        (*this).pos = pos;
        (*this).last_pc = pc;
    }
}

/// A RelocIterator iterates over relocation information.
/// Typical use:
///
///   for (RelocIterator it(code); !it.done(); it.next()) {
///     // do something with it.rinfo() here
///   }
///
/// A mask can be specified to skip unwanted modes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocIteratorBase<RelocInfoT> {
    pub pos: *const u8,
    pub end: *const u8,
    pub rinfo: RelocInfoT,
    pub done: bool,
    pub mode_mask: i32,
}

pub const ALL_MODES_MASK: i32 = -1;

impl<RelocInfoT: Copy> RelocIteratorBase<RelocInfoT> {
    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).done }

    /// The returned pointer is valid until the next call to next().
    #[inline]
    pub unsafe fn rinfo(this: *mut Self) -> *mut RelocInfoT { &raw mut (*this).rinfo }

    #[inline]
    pub unsafe fn get_mode(this: *const Self) -> RelocInfoMode {
        RelocInfoMode::mode(((*(*this).pos as i32 >> TAG_BITS) & ((1 << LONG_TAG_BITS) - 1)) as i8)
    }

    #[inline]
    pub unsafe fn advance(this: *mut Self, bytes: i32) {
        (*this).pos = (*this).pos.offset((bytes as isize).wrapping_neg());
    }

    #[inline]
    pub unsafe fn advance_get_tag(this: *mut Self) -> i32 {
        (*this).pos = (*this).pos.sub(1);
        *(*this).pos as i32 & TAG_MASK
    }

    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, reloc_info: RelocInfoT, pos: *const u8, end: *const u8, mode_mask: i32)
    where
        Self: ReadShortTaggedPc + SetMode + AdvanceReadLongPcJump + AdvanceReadPc + ReadShortData + AdvanceReadInt,
    {
        (*this).pos = pos;
        (*this).end = end;
        (*this).rinfo = reloc_info;
        (*this).done = false;
        (*this).mode_mask = mode_mask;
        // Relocation info is read backwards.
        if (*this).mode_mask == 0 {
            (*this).pos = (*this).end;
        }
        Self::next(this);
    }

    pub unsafe fn next(this: *mut Self)
    where
        Self: ReadShortTaggedPc + SetMode + AdvanceReadLongPcJump + AdvanceReadPc + ReadShortData + AdvanceReadInt,
    {
        // Basically, do the opposite of RelocInfoWriter::Write.
        // Reading of data is as far as possible avoided for unwanted modes,
        // but we must always update the pc.
        //
        // We exit this loop by returning when we find a mode we want.
        while (*this).pos > (*this).end {
            let tag = Self::advance_get_tag(this);
            if tag == EMBEDDED_OBJECT_TAG {
                <Self as ReadShortTaggedPc>::read_short_tagged_pc(this);
                if <Self as SetMode>::set_mode(this, RelocInfoMode::FULL_EMBEDDED_OBJECT) {
                    return;
                }
            } else if tag == CODE_TARGET_TAG {
                <Self as ReadShortTaggedPc>::read_short_tagged_pc(this);
                if <Self as SetMode>::set_mode(this, RelocInfoMode::CODE_TARGET) {
                    return;
                }
            } else if tag == WASM_STUB_CALL_TAG {
                <Self as ReadShortTaggedPc>::read_short_tagged_pc(this);
                if <Self as SetMode>::set_mode(this, RelocInfoMode::WASM_STUB_CALL) {
                    return;
                }
            } else {
                let rmode = Self::get_mode(this);
                if matches!(rmode, RelocInfoMode::PC_JUMP) {
                    <Self as AdvanceReadLongPcJump>::advance_read_long_pc_jump(this);
                } else {
                    <Self as AdvanceReadPc>::advance_read_pc(this);
                    if RelocInfo::is_deopt_reason(rmode) {
                        Self::advance(this, 1);
                        if <Self as SetMode>::set_mode(this, rmode) {
                            <Self as ReadShortData>::read_short_data(this);
                            return;
                        }
                    } else if RelocInfo::is_const_pool(rmode)
                        || RelocInfo::is_veneer_pool(rmode)
                        || RelocInfo::is_deopt_id(rmode)
                        || RelocInfo::is_deopt_position(rmode)
                        || RelocInfo::is_deopt_node_id(rmode)
                    {
                        if <Self as SetMode>::set_mode(this, rmode) {
                            <Self as AdvanceReadInt>::advance_read_int(this);
                            return;
                        }
                        Self::advance(this, INT_SIZE);
                    } else if <Self as SetMode>::set_mode(this, rmode) {
                        return;
                    }
                }
            }
        }
        (*this).done = true;
    }
}

impl RelocIteratorBase<RelocInfo> {
    /// Used for efficiently skipping unwanted modes.
    #[inline]
    pub unsafe fn set_mode(this: *mut Self, mode: RelocInfoMode) -> bool {
        if ((*this).mode_mask & 1i32.wrapping_shl(mode as u32)) == 0 {
            return false;
        }
        (*this).rinfo.rmode = mode;
        true
    }

    #[inline]
    pub unsafe fn advance_read_pc(this: *mut Self) {
        (*this).pos = (*this).pos.sub(1);
        let v = *(*this).pos as usize;
        (*this).rinfo.pc = (*this).rinfo.pc.wrapping_add(v);
    }

    #[inline]
    pub unsafe fn read_short_tagged_pc(this: *mut Self) {
        (*this).rinfo.pc = (*this).rinfo.pc.wrapping_add((*(*this).pos as i32 >> TAG_BITS) as usize);
    }

    pub unsafe fn advance_read_int(this: *mut Self) {
        let mut x: i32 = 0;
        for i in 0..INT_SIZE {
            (*this).pos = (*this).pos.sub(1);
            x |= (*(*this).pos as i32) << (i * BITS_PER_BYTE);
        }
        (*this).rinfo.data = x as isize;
    }

    pub unsafe fn advance_read_long_pc_jump(this: *mut Self) {
        // Read the 32-kSmallPCDeltaBits most significant bits of the
        // pc jump as a VLQ encoded integer.
        let pc_jump =
            vlq_decode_unsigned::<AdvanceReadLongPCJumpClosure<RelocInfo>>(&mut AdvanceReadLongPCJumpClosure::<
                RelocInfo,
            > {
                this_: this,
            });
        // The least significant SMALL_PC_DELTA_BITS bits will be added
        // later.
        (*this).rinfo.pc = (*this).rinfo.pc.wrapping_add((pc_jump << SMALL_PC_DELTA_BITS) as usize);
    }

    #[inline]
    pub unsafe fn read_short_data(this: *mut Self) {
        let unsigned_b = *(*this).pos;
        (*this).rinfo.data = unsigned_b as isize;
    }
}

impl RelocIteratorBase<WritableRelocInfo> {
    #[inline]
    pub unsafe fn set_mode(this: *mut Self, mode: RelocInfoMode) -> bool {
        if ((*this).mode_mask & 1i32.wrapping_shl(mode as u32)) == 0 {
            return false;
        }
        (*this).rinfo.base.rmode = mode;
        true
    }

    #[inline]
    pub unsafe fn advance_read_pc(this: *mut Self) {
        (*this).pos = (*this).pos.sub(1);
        let v = *(*this).pos as usize;
        (*this).rinfo.base.pc = (*this).rinfo.base.pc.wrapping_add(v);
    }

    #[inline]
    pub unsafe fn read_short_tagged_pc(this: *mut Self) {
        (*this).rinfo.base.pc = (*this).rinfo.base.pc.wrapping_add((*(*this).pos as i32 >> TAG_BITS) as usize);
    }

    pub unsafe fn advance_read_int(this: *mut Self) {
        let mut x: i32 = 0;
        for i in 0..INT_SIZE {
            (*this).pos = (*this).pos.sub(1);
            x |= (*(*this).pos as i32) << (i * BITS_PER_BYTE);
        }
        (*this).rinfo.base.data = x as isize;
    }

    pub unsafe fn advance_read_long_pc_jump(this: *mut Self) {
        // Read the 32-kSmallPCDeltaBits most significant bits of the
        // pc jump as a VLQ encoded integer.
        let pc_jump = vlq_decode_unsigned::<AdvanceReadLongPCJumpClosure<WritableRelocInfo>>(
            &mut AdvanceReadLongPCJumpClosure::<WritableRelocInfo> { this_: this },
        );
        // The least significant SMALL_PC_DELTA_BITS bits will be added
        // later.
        (*this).rinfo.base.pc = (*this).rinfo.base.pc.wrapping_add((pc_jump << SMALL_PC_DELTA_BITS) as usize);
    }

    #[inline]
    pub unsafe fn read_short_data(this: *mut Self) {
        let unsigned_b = *(*this).pos;
        (*this).rinfo.base.data = unsigned_b as isize;
    }
}

pub trait SetMode: Sized {
    unsafe fn set_mode(this: *mut Self, mode: RelocInfoMode) -> bool;
}

impl SetMode for RelocIteratorBase<RelocInfo> {
    #[inline(always)]
    unsafe fn set_mode(this: *mut Self, mode: RelocInfoMode) -> bool {
        RelocIteratorBase::<RelocInfo>::set_mode(this, mode)
    }
}

impl SetMode for RelocIteratorBase<WritableRelocInfo> {
    #[inline(always)]
    unsafe fn set_mode(this: *mut Self, mode: RelocInfoMode) -> bool {
        RelocIteratorBase::<WritableRelocInfo>::set_mode(this, mode)
    }
}

pub trait AdvanceReadPc: Sized {
    unsafe fn advance_read_pc(this: *mut Self);
}

impl AdvanceReadPc for RelocIteratorBase<RelocInfo> {
    #[inline(always)]
    unsafe fn advance_read_pc(this: *mut Self) { RelocIteratorBase::<RelocInfo>::advance_read_pc(this) }
}

impl AdvanceReadPc for RelocIteratorBase<WritableRelocInfo> {
    #[inline(always)]
    unsafe fn advance_read_pc(this: *mut Self) { RelocIteratorBase::<WritableRelocInfo>::advance_read_pc(this) }
}

pub trait ReadShortTaggedPc: Sized {
    unsafe fn read_short_tagged_pc(this: *mut Self);
}

impl ReadShortTaggedPc for RelocIteratorBase<RelocInfo> {
    #[inline(always)]
    unsafe fn read_short_tagged_pc(this: *mut Self) { RelocIteratorBase::<RelocInfo>::read_short_tagged_pc(this) }
}

impl ReadShortTaggedPc for RelocIteratorBase<WritableRelocInfo> {
    #[inline(always)]
    unsafe fn read_short_tagged_pc(this: *mut Self) {
        RelocIteratorBase::<WritableRelocInfo>::read_short_tagged_pc(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocIterator {
    pub base: RelocIteratorBase<RelocInfo>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableRelocIterator {
    pub base: RelocIteratorBase<WritableRelocInfo>,
}

impl RelocInfo {
    // Include the non-inl header before the rest of the headers.

    pub unsafe fn visit(this: *mut Self, host: Tagged<InstructionStream>, visitor: *mut ObjectVisitor) {
        let mode = Self::rmode(this);
        if Self::is_embedded_object_mode(mode) {
            ((**(visitor as *const *const ObjectVisitorVtable)).visit_embedded_pointer)(
                visitor,
                rt::same_bytes(host),
                this,
            );
        } else if Self::is_code_target_mode(mode) {
            ((**(visitor as *const *const ObjectVisitorVtable)).visit_code_target)(visitor, rt::same_bytes(host), this);
        } else if Self::is_external_reference(mode) {
            ((**(visitor as *const *const ObjectVisitorVtable)).visit_external_reference)(
                visitor,
                rt::same_bytes(host),
                this,
            );
        } else if Self::is_internal_reference(mode) || Self::is_internal_reference_encoded(mode) {
            ((**(visitor as *const *const ObjectVisitorVtable)).visit_internal_reference)(
                visitor,
                rt::same_bytes(host),
                this,
            );
        } else if Self::is_builtin_entry_mode(mode) {
            ((**(visitor as *const *const ObjectVisitorVtable)).visit_off_heap_target)(
                visitor,
                rt::same_bytes(host),
                this,
            );
        } else if Self::is_js_dispatch_handle(mode) {
            // This would need to pass the RelocInfo if dispatch entries were allowed
            // to move and we needed to update this slot.
            ((**(visitor as *const *const ObjectVisitorVtable)).visit_js_dispatch_table_entry_2)(
                visitor,
                rt::same_bytes(host),
                rt::same_bytes(Self::js_dispatch_handle(this)),
            );
        }
    }
}

impl WritableRelocInfo {
    #[inline(always)]
    pub unsafe fn set_target_object_instruction_stream(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        target: TaggedHeapObject,
        write_barrier_mode: WriteBarrierMode,
        icache_flush_mode: ICacheFlushMode,
    ) {
        Self::set_target_object(this, target, icache_flush_mode);
        if !FlagValues::DISABLE_WRITE_BARRIERS.to_bool() {
            WriteBarrier::for_reloc_info(host, this as *mut RelocInfo, target, write_barrier_mode);
        }
    }
}

impl RelocInfo {
    /// Returns address and size of a slot for garbage collection reasons. Only
    /// usable if `is_gc_reloc_mode()` is true.
    #[inline(always)]
    pub unsafe fn target_address_address_for_gc(this: *mut Self) -> usize {
        if matches!((*this).rmode, RelocInfoMode::JS_DISPATCH_HANDLE) {
            return (*this).pc;
        }
        Self::target_address_address(this)
    }

    #[inline(always)]
    pub unsafe fn target_address_size_for_gc(this: *mut Self) -> u32 {
        if matches!((*this).rmode, RelocInfoMode::JS_DISPATCH_HANDLE) {
            return JS_DISPATCH_HANDLE_SIZE as u32;
        }
        Self::target_address_size(this) as u32
    }
}

impl RelocInfoWriter {
    #[inline]
    pub unsafe fn write_long_pc_jump(this: *mut Self, pc_delta: u32) -> u32 {
        // Return if the pc_delta can fit in SMALL_PC_DELTA_BITS bits.
        // Otherwise write a variable length PC jump for the bits that do
        // not fit in the SMALL_PC_DELTA_BITS bits.
        if is_uintn(pc_delta as isize, SMALL_PC_DELTA_BITS as u32) {
            return pc_delta;
        }
        Self::write_mode(this, RelocInfoMode::PC_JUMP);
        let pc_jump = pc_delta >> SMALL_PC_DELTA_BITS;
        vlq_encode_unsigned::<WriteLongPCJumpClosure>(&mut WriteLongPCJumpClosure { this_: this }, pc_jump);
        // Return the remaining SMALL_PC_DELTA_BITS of the pc_delta.
        pc_delta & SMALL_PC_DELTA_MASK as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteLongPCJumpClosure {
    pub this_: *mut RelocInfoWriter,
}

impl WriteLongPCJumpClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, byte: u8) {
        let p = &raw mut (*(*this).this_).pos;
        *p = (*p).sub(1);
        **p = byte;
    }
}

impl Call for WriteLongPCJumpClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, byte: u8) { WriteLongPCJumpClosure::call(this, byte) }
}

impl RelocInfoWriter {
    #[inline]
    pub unsafe fn write_short_tagged_pc(this: *mut Self, mut pc_delta: u32, tag: i32) {
        // Write a byte of tagged pc-delta, possibly preceded by an explicit pc-jump.
        pc_delta = Self::write_long_pc_jump(this, pc_delta);
        (*this).pos = (*this).pos.sub(1);
        *(*this).pos = ((pc_delta << TAG_BITS) | tag as u32) as u8;
    }

    #[inline]
    pub unsafe fn write_short_data(this: *mut Self, data_delta: u8) {
        (*this).pos = (*this).pos.sub(1);
        *(*this).pos = data_delta;
    }

    #[inline]
    pub unsafe fn write_mode(this: *mut Self, rmode: RelocInfoMode) {
        const { assert!(RelocInfoMode::NUMBER_OF_MODES as i32 <= 1 << LONG_TAG_BITS) };
        (*this).pos = (*this).pos.sub(1);
        *(*this).pos = (((rmode as i32) << TAG_BITS) | DEFAULT_TAG) as u8;
    }

    #[inline]
    pub unsafe fn write_mode_and_pc(this: *mut Self, mut pc_delta: u32, rmode: RelocInfoMode) {
        // Write two-byte tagged pc-delta, possibly preceded by var. length pc-jump.
        pc_delta = Self::write_long_pc_jump(this, pc_delta);
        Self::write_mode(this, rmode);
        (*this).pos = (*this).pos.sub(1);
        *(*this).pos = pc_delta as u8;
    }

    #[inline]
    pub unsafe fn write_int_data(this: *mut Self, mut number: i32) {
        for _ in 0..INT_SIZE {
            (*this).pos = (*this).pos.sub(1);
            *(*this).pos = number as u8;
            // Signed right shift is arithmetic shift.  Tested in test-utils.cc.
            number = number >> BITS_PER_BYTE;
        }
    }

    pub unsafe fn write(this: *mut Self, rinfo: *const RelocInfo) {
        let rmode = RelocInfo::rmode(rinfo);
        // Use unsigned delta-encoding for pc.
        let pc_delta = RelocInfo::pc(rinfo).wrapping_sub((*this).last_pc as usize) as u32;
        // The two most common modes are given small tags, and usually fit in a byte.
        if matches!(rmode, RelocInfoMode::FULL_EMBEDDED_OBJECT) {
            Self::write_short_tagged_pc(this, pc_delta, EMBEDDED_OBJECT_TAG);
        } else if matches!(rmode, RelocInfoMode::CODE_TARGET) {
            Self::write_short_tagged_pc(this, pc_delta, CODE_TARGET_TAG);
        } else if matches!(rmode, RelocInfoMode::WASM_STUB_CALL) {
            Self::write_short_tagged_pc(this, pc_delta, WASM_STUB_CALL_TAG);
        } else {
            Self::write_mode_and_pc(this, pc_delta, rmode);
            if RelocInfo::is_deopt_reason(rmode) {
                Self::write_short_data(this, RelocInfo::data(rinfo) as u8);
            } else if RelocInfo::is_const_pool(rmode)
                || RelocInfo::is_veneer_pool(rmode)
                || RelocInfo::is_deopt_id(rmode)
                || RelocInfo::is_deopt_position(rmode)
                || RelocInfo::is_deopt_node_id(rmode)
            {
                Self::write_int_data(this, RelocInfo::data(rinfo) as i32);
            }
        }
        (*this).last_pc = RelocInfo::pc(rinfo) as *mut u8;
    }
}

pub trait AdvanceReadInt: Sized {
    unsafe fn advance_read_int(this: *mut Self);
}

impl AdvanceReadInt for RelocIteratorBase<RelocInfo> {
    #[inline(always)]
    unsafe fn advance_read_int(this: *mut Self) { RelocIteratorBase::<RelocInfo>::advance_read_int(this) }
}

impl AdvanceReadInt for RelocIteratorBase<WritableRelocInfo> {
    #[inline(always)]
    unsafe fn advance_read_int(this: *mut Self) { RelocIteratorBase::<WritableRelocInfo>::advance_read_int(this) }
}

pub trait AdvanceReadLongPcJump: Sized {
    unsafe fn advance_read_long_pc_jump(this: *mut Self);
}

impl AdvanceReadLongPcJump for RelocIteratorBase<RelocInfo> {
    #[inline(always)]
    unsafe fn advance_read_long_pc_jump(this: *mut Self) {
        RelocIteratorBase::<RelocInfo>::advance_read_long_pc_jump(this)
    }
}

impl AdvanceReadLongPcJump for RelocIteratorBase<WritableRelocInfo> {
    #[inline(always)]
    unsafe fn advance_read_long_pc_jump(this: *mut Self) {
        RelocIteratorBase::<WritableRelocInfo>::advance_read_long_pc_jump(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvanceReadLongPCJumpClosure<RelocInfoT> {
    pub this_: *mut RelocIteratorBase<RelocInfoT>,
}

impl<RelocInfoT: Copy> AdvanceReadLongPCJumpClosure<RelocInfoT> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u8 {
        let p = &raw mut (*(*this).this_).pos;
        *p = (*p).sub(1);
        **p
    }
}

impl<RelocInfoT: Copy> Call_2 for AdvanceReadLongPCJumpClosure<RelocInfoT> {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> u8 { AdvanceReadLongPCJumpClosure::<RelocInfoT>::call(this) }
}

pub trait ReadShortData: Sized {
    unsafe fn read_short_data(this: *mut Self);
}

impl ReadShortData for RelocIteratorBase<RelocInfo> {
    #[inline(always)]
    unsafe fn read_short_data(this: *mut Self) { RelocIteratorBase::<RelocInfo>::read_short_data(this) }
}

impl ReadShortData for RelocIteratorBase<WritableRelocInfo> {
    #[inline(always)]
    unsafe fn read_short_data(this: *mut Self) { RelocIteratorBase::<WritableRelocInfo>::read_short_data(this) }
}

impl RelocIterator {
    /// Convenience wrapper.
    pub unsafe fn construct_with_code(this: *mut Self, code: Tagged<Code>, mode_mask: i32) {
        Self::construct_with_istream(this, Code::instruction_stream(code.arrow()), mode_mask);
    }

    /// Prefer using this ctor when possible:
    pub unsafe fn construct_with_istream(this: *mut Self, istream: Tagged<InstructionStream>, mode_mask: i32) {
        Self::construct_with_pc(
            this,
            InstructionStream::instruction_start(istream.arrow()),
            InstructionStream::constant_pool(istream.arrow()),
            PrimitiveArrayBaseTrustedByteArray::end(
                InstructionStream::unchecked_relocation_info(istream.arrow()).arrow()
                    as *mut PrimitiveArrayBaseTrustedByteArray,
            ),
            PrimitiveArrayBaseTrustedByteArray::begin(
                InstructionStream::unchecked_relocation_info(istream.arrow()).arrow()
                    as *mut PrimitiveArrayBaseTrustedByteArray,
            ),
            mode_mask,
        );
    }

    /// For the disassembler.
    pub unsafe fn construct(this: *mut Self, code_reference: CodeReference) {
        Self::construct_with_pc(
            this,
            CodeReference::instruction_start(&raw const code_reference),
            CodeReference::constant_pool(&raw const code_reference),
            CodeReference::relocation_end(&raw const code_reference),
            CodeReference::relocation_start(&raw const code_reference),
            ALL_MODES_MASK,
        );
    }

    /// For finalize_embedded_code_targets when creating embedded builtins.
    pub unsafe fn construct_with_embedded_data(
        this: *mut Self,
        embedded_data: *mut EmbeddedData,
        code: Tagged<Code>,
        mode_mask: i32,
    ) {
        Self::construct_with_pc(
            this,
            EmbeddedData::instruction_start_of(embedded_data, Code::builtin_id(code.arrow())),
            Code::constant_pool(code.arrow()),
            Code::relocation_end(code.arrow()),
            Code::relocation_start(code.arrow()),
            mode_mask,
        );
    }

    /// For Wasm.
    pub unsafe fn construct_with_instructions(
        this: *mut Self,
        instructions: Vector<u8>,
        reloc_info: ConstVector<u8>,
        const_pool: usize,
        mode_mask: i32,
    ) {
        Self::construct_with_pc(
            this,
            instructions.begin() as usize,
            const_pool,
            reloc_info.begin().add(reloc_info.size()),
            reloc_info.begin(),
            mode_mask,
        );
    }

    pub unsafe fn construct_with_pc(
        this: *mut Self,
        pc: usize,
        constant_pool: usize,
        pos: *const u8,
        end: *const u8,
        mode_mask: i32,
    ) {
        RelocIteratorBase::<RelocInfo>::construct(
            this as *mut RelocIteratorBase<RelocInfo>,
            RelocInfo::with_data(pc, RelocInfoMode::NO_INFO, 0, constant_pool),
            pos,
            end,
            mode_mask,
        );
    }
}

impl WritableRelocIterator {
    /// Constructor for iterating InstructionStreams.
    pub unsafe fn construct(
        this: *mut Self,
        jit_allocation: *mut WritableJitAllocation,
        istream: Tagged<InstructionStream>,
        constant_pool: usize,
        mode_mask: i32,
    ) {
        RelocIteratorBase::<WritableRelocInfo>::construct(
            this as *mut RelocIteratorBase<WritableRelocInfo>,
            WritableRelocInfo::with_data(
                jit_allocation,
                InstructionStream::instruction_start(istream.arrow()),
                RelocInfoMode::NO_INFO,
                0,
                constant_pool,
            ),
            PrimitiveArrayBaseTrustedByteArray::end(
                InstructionStream::unchecked_relocation_info(istream.arrow()).arrow()
                    as *mut PrimitiveArrayBaseTrustedByteArray,
            ),
            PrimitiveArrayBaseTrustedByteArray::begin(
                InstructionStream::unchecked_relocation_info(istream.arrow()).arrow()
                    as *mut PrimitiveArrayBaseTrustedByteArray,
            ),
            mode_mask,
        );
    }

    /// Constructor for iterating Wasm code.
    pub unsafe fn construct_with_instructions(
        this: *mut Self,
        jit_allocation: *mut WritableJitAllocation,
        instructions: Vector<u8>,
        reloc_info: ConstVector<u8>,
        constant_pool: usize,
        mode_mask: i32,
    ) {
        RelocIteratorBase::<WritableRelocInfo>::construct(
            this as *mut RelocIteratorBase<WritableRelocInfo>,
            WritableRelocInfo::with_data(
                jit_allocation,
                instructions.begin() as usize,
                RelocInfoMode::NO_INFO,
                0,
                constant_pool,
            ),
            reloc_info.begin().add(reloc_info.size()),
            reloc_info.begin(),
            mode_mask,
        );
    }
}

impl RelocInfo {
    // -----------------------------------------------------------------------------
    // Implementation of RelocInfo

    /// The static pendant to is_coded_specially, just for off-heap targets. Used
    /// during deserialization, when we don't actually have a RelocInfo handy.
    pub unsafe fn off_heap_target_is_coded_specially() -> bool { false }

    pub unsafe fn wasm_call_address(this: *const Self) -> usize {
        Assembler::target_address_at((*this).pc, (*this).constant_pool)
    }
}

impl WritableRelocInfo {
    pub unsafe fn set_wasm_call_address(this: *mut Self, address: usize) {
        Assembler::set_target_address_at(
            (*this).base.pc,
            (*this).base.constant_pool,
            address,
            (*this).jit_allocation,
            ICacheFlushMode::SKIP_ICACHE_FLUSH,
        );
    }
}

impl RelocInfo {
    pub unsafe fn wasm_stub_call_address(this: *const Self) -> usize {
        Assembler::target_address_at((*this).pc, (*this).constant_pool)
    }
}

impl WritableRelocInfo {
    pub unsafe fn set_wasm_stub_call_address(this: *mut Self, address: usize) {
        Assembler::set_target_address_at(
            (*this).base.pc,
            (*this).base.constant_pool,
            address,
            (*this).jit_allocation,
            ICacheFlushMode::SKIP_ICACHE_FLUSH,
        );
    }
}

impl RelocInfo {
    pub unsafe fn wasm_canonical_sig_id(this: *const Self) -> u32 {
        Assembler::uint32_constant_at((*this).pc, (*this).constant_pool)
    }
}

impl WritableRelocInfo {
    pub unsafe fn set_wasm_canonical_sig_id(this: *mut Self, canonical_sig_id: u32) {
        Assembler::set_uint32_constant_at(
            (*this).base.pc,
            (*this).base.constant_pool,
            canonical_sig_id,
            (*this).jit_allocation,
            ICacheFlushMode::SKIP_ICACHE_FLUSH,
        );
    }

    /// Use this overload only when an InstructionStream host is not available.
    pub unsafe fn set_target_address(this: *mut Self, target: usize, icache_flush_mode: ICacheFlushMode) {
        Assembler::set_target_address_at(
            (*this).base.pc,
            (*this).base.constant_pool,
            target,
            (*this).jit_allocation,
            icache_flush_mode,
        );
    }

    pub unsafe fn set_target_address_instruction_stream(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        target: usize,
        write_barrier_mode: WriteBarrierMode,
        icache_flush_mode: ICacheFlushMode,
    ) {
        Self::set_target_address(this, target, icache_flush_mode);
        if RelocInfo::is_code_target_mode((*this).base.rmode) && !FlagValues::DISABLE_WRITE_BARRIERS.to_bool() {
            let target_code = InstructionStream::from_target_address(target);
            WriteBarrier::for_reloc_info(host, this as *mut RelocInfo, target_code.base, write_barrier_mode);
        }
    }

    pub unsafe fn set_js_dispatch_handle(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        mut handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        write_barrier_mode: WriteBarrierMode,
        icache_flush_mode: ICacheFlushMode,
    ) {
        Assembler::set_uint32_constant_at(
            (*this).base.pc,
            (*this).base.constant_pool,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::deref(&raw mut handle),
            (*this).jit_allocation,
            icache_flush_mode,
        );
        if !FlagValues::DISABLE_WRITE_BARRIERS.to_bool()
            && !eq_2::<JSDispatchHandleAliasTag>(handle, NULL_JS_DISPATCH_HANDLE)
        {
            WriteBarrier::for_js_dispatch_handle(host.base, handle, write_barrier_mode);
        }
    }
}

impl RelocInfo {
    pub unsafe fn set_off_heap_target_address(this: *mut Self, target: usize, icache_flush_mode: ICacheFlushMode) {
        Assembler::set_target_address_at(
            (*this).pc,
            (*this).constant_pool,
            target,
            std::ptr::null_mut::<WritableJitAllocation>(),
            icache_flush_mode,
        );
    }

    pub unsafe fn has_target_address_address(this: *const Self) -> bool {
        // TODO(jgruber): Investigate whether WASM_CALL is still appropriate on
        // non-intel platforms now that wasm code is no longer on the heap.

        (Self::mode_mask((*this).rmode) & TARGET_ADDRESS_ADDRESS_MODE_MASK) != 0
    }
}

// TODO(jgruber): Investigate whether WASM_CALL is still appropriate on
// non-intel platforms now that wasm code is no longer on the heap.

pub const TARGET_ADDRESS_ADDRESS_MODE_MASK: i32 = 18650;
