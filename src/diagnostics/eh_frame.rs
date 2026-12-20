// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/eh-frame.cc, src/diagnostics/eh-frame.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::src::base::memory::{base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::register_x64::{Register, no_reg};
use crate::src::common::globals::{kInt32Size, kMaxUInt16, kMaxUInt8, kSystemPointerSize};
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::diagnostics::x64::eh_frame_x64::{
    EhFrameConstants_kCodeAlignmentFactor, EhFrameConstants_kDataAlignmentFactor,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl EhFrameWriter {
    /// The empty frame is a hack to trigger fp-based unwinding in Linux perf
    /// compiled with libunwind support when processing DWARF-based call graphs.
    ///
    /// It is effectively a valid eh_frame_hdr with an empty look up table.
    ///
    pub unsafe fn WriteEmptyEhFrame(stream: *mut ostream) {
        ostream::put(stream, EhFrameConstants::kEhFrameHdrVersion as i8);
        // .eh_frame pointer encoding specifier.
        ostream::put(stream, EhFrameConstants::kSData4 as i8 | EhFrameConstants::kPcRel as i8);
        // Lookup table size encoding.
        ostream::put(stream, EhFrameConstants::kUData4 as i8);
        // Lookup table entries encoding.
        ostream::put(stream, EhFrameConstants::kSData4 as i8 | EhFrameConstants::kDataRel as i8);
        // Dummy pointers and 0 entries in the lookup table.
        let dummy_data: [i8; (EhFrameConstants::kEhFrameHdrSize - 4) as usize] =
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        ostream::write(
            stream,
            &raw const dummy_data[0],
            size_of::<[i8; (EhFrameConstants::kEhFrameHdrSize - 4) as usize]>() as isize,
        );
    }

    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).cie_size_ = 0;
        (*this).last_pc_offset_ = 0;
        (*this).writer_state_ = eh_frame_writer_internal_state::kUndefined;
        (*this).base_register_ = no_reg;
        (*this).base_offset_ = 0;
        (*this).eh_frame_buffer_ = ZoneVector::<u8>::new(zone);
    }

    /// Write the CIE and FDE header. Call it before any other method.
    pub unsafe fn Initialize(this: *mut Self) {
        ZoneVector::<u8>::internal_reserve_usize_5e1d3(&raw mut (*this).eh_frame_buffer_, 128);
        (*this).writer_state_ = eh_frame_writer_internal_state::kInitialized;
        Self::WriteCie(this);
        Self::WriteFdeHeader(this);
    }

    /// Write the common information entry, which includes encoding specifiers,
    /// alignment factors, the return address (pseudo) register code and the
    /// directives to construct the initial state of the unwinding table.
    pub unsafe fn WriteCie(this: *mut Self) {
        // Placeholder for the size of the CIE.
        let size_offset = Self::eh_frame_offset(this);
        Self::WriteInt32(this, Self::kInt32Placeholder);
        // CIE identifier and version.
        let record_start_offset = Self::eh_frame_offset(this);
        Self::WriteInt32(this, EhFrameWriter_WriteCie_kCIEIdentifier as u32);
        Self::WriteByte(this, EhFrameWriter_WriteCie_kCIEVersion as u8);
        // Augmentation data contents descriptor: LSDA and FDE encoding.
        Self::WriteBytes(
            this,
            &raw const (*EhFrameWriter_WriteCie_kAugmentationString.p())[0],
            size_of::<[u8; 4]>() as i32,
        );
        // Alignment factors.
        Self::WriteSLeb128(this, *EhFrameConstants_kCodeAlignmentFactor.p());
        Self::WriteSLeb128(this, *EhFrameConstants_kDataAlignmentFactor.p());
        Self::WriteReturnAddressRegisterCode(this);
        // Augmentation data.
        Self::WriteULeb128(this, EhFrameWriter_WriteCie_kAugmentationDataSize as u32);
        // No language-specific data area (LSDA).
        Self::WriteByte(this, EhFrameConstants::kOmit);
        // FDE pointers encoding.
        Self::WriteByte(this, EhFrameConstants::kSData4 | EhFrameConstants::kPcRel);
        // Write directives to build the initial state of the unwinding table.
        Self::WriteInitialStateInCie(this);
        Self::WritePaddingToAlignedSize(this, Self::eh_frame_offset(this).wrapping_sub(record_start_offset));
        let record_end_offset = Self::eh_frame_offset(this);
        let encoded_cie_size = record_end_offset.wrapping_sub(record_start_offset);
        (*this).cie_size_ = record_end_offset.wrapping_sub(size_offset);
        // Patch the size of the CIE now that we know it.
        Self::PatchInt32(this, size_offset, encoded_cie_size as u32);
    }
}

pub const EhFrameWriter_WriteCie_kCIEIdentifier: i32 = 0;

pub const EhFrameWriter_WriteCie_kCIEVersion: i32 = 3;

pub const EhFrameWriter_WriteCie_kAugmentationDataSize: i32 = 2;

pub static EhFrameWriter_WriteCie_kAugmentationString: rt::Const<[u8; 4]> = rt::Const::new([b'z', b'L', b'R', 0]);

impl EhFrameWriter {
    /// Write the header of the function data entry, containing a pointer to the
    /// correspondent CIE and the position and size of the associated routine.
    pub unsafe fn WriteFdeHeader(this: *mut Self) {
        // Placeholder for size of the FDE. Will be filled in Finish().
        Self::WriteInt32(this, Self::kInt32Placeholder);
        // Backwards offset to the CIE.
        Self::WriteInt32(this, (*this).cie_size_.wrapping_add(kInt32Size) as u32);
        // Placeholder for pointer to procedure. Will be filled in Finish().
        Self::WriteInt32(this, Self::kInt32Placeholder);
        // Placeholder for size of the procedure. Will be filled in Finish().
        Self::WriteInt32(this, Self::kInt32Placeholder);
        // No augmentation data.
        Self::WriteByte(this, 0);
    }

    /// Write the contents of the .eh_frame_hdr section, including encoding
    /// specifiers and the routine => FDE lookup table.
    pub unsafe fn WriteEhFrameHdr(this: *mut Self, code_size: i32) {
        //
        // In order to calculate offsets in the .eh_frame_hdr, we must know the layout
        // of the DSO generated by perf inject, which is assumed to be the following:
        //
        //  |      ...      |                        |
        //  +---------------+ <-- (F) ---            |  Larger offsets in file
        //  |               |           ^            |
        //  |  Instructions |           | .text      v
        //  |               |           v
        //  +---------------+ <-- (E) ---
        //  |///////////////|
        //  |////Padding////|
        //  |///////////////|
        //  +---------------+ <-- (D) ---
        //  |               |           ^
        //  |      CIE      |           |
        //  |               |           |
        //  +---------------+ <-- (C)   |
        //  |               |           | .eh_frame
        //  |      FDE      |           |
        //  |               |           |
        //  +---------------+           |
        //  |   terminator  |           v
        //  +---------------+ <-- (B) ---
        //  |    version    |           ^
        //  +---------------+           |
        //  |   encoding    |           |
        //  |  specifiers   |           |
        //  +---------------+ <---(A)   | .eh_frame_hdr
        //  |   offset to   |           |
        //  |   .eh_frame   |           |
        //  +---------------+           |
        //  |      ...      |          ...
        //
        // (F) is aligned to a 16-byte boundary.
        // (D) is aligned to a  8-byte boundary.
        // (B) is aligned to a  4-byte boundary.
        // (C), (E) and (A) have no alignment requirements.
        //
        // The distance between (A) and (B) is 4 bytes.
        //
        // The size of the FDE is required to be a multiple of the pointer size, which
        // means that (B) will be naturally aligned to a 4-byte boundary on all the
        // architectures we support.
        //
        // Because (E) has no alignment requirements, there is padding between (E) and
        // (D). (F) is aligned at a 16-byte boundary, thus to a 8-byte one as well.
        //

        let eh_frame_size = Self::eh_frame_offset(this);
        Self::WriteByte(this, EhFrameConstants::kEhFrameHdrVersion as u8);
        // .eh_frame pointer encoding specifier.
        Self::WriteByte(this, EhFrameConstants::kSData4 | EhFrameConstants::kPcRel);
        // Lookup table size encoding specifier.
        Self::WriteByte(this, EhFrameConstants::kUData4);
        // Lookup table entries encoding specifier.
        Self::WriteByte(this, EhFrameConstants::kSData4 | EhFrameConstants::kDataRel);
        // Pointer to .eh_frame, relative to this offset (A -> D in the diagram).
        Self::WriteInt32(
            this,
            eh_frame_size
                .wrapping_add(EhFrameConstants::kFdeVersionSize)
                .wrapping_add(EhFrameConstants::kFdeEncodingSpecifiersSize)
                .wrapping_neg() as u32,
        );
        // Number of entries in the LUT, one for the only routine.
        Self::WriteInt32(this, 1);
        // Pointer to the start of the routine, relative to the beginning of the
        // .eh_frame_hdr (B -> F in the diagram).
        Self::WriteInt32(this, RoundUp_i32(code_size, 8).wrapping_add(eh_frame_size).wrapping_neg() as u32);
        // Pointer to the start of the associated FDE, relative to the start of the
        // .eh_frame_hdr (B -> C  in the diagram).
        Self::WriteInt32(this, eh_frame_size.wrapping_sub((*this).cie_size_).wrapping_neg() as u32);
    }

    /// Write nops until the size reaches a multiple of 8 bytes.
    pub unsafe fn WritePaddingToAlignedSize(this: *mut Self, unpadded_size: i32) {
        let padding_size = RoundUp_i32(unpadded_size, kSystemPointerSize as isize).wrapping_sub(unpadded_size);
        let nop = eh_frame_constants_dwarf_opcodes::kNop;
        if EhFrameWriter_WritePaddingToAlignedSize_kPadding_guard.begin() {
            *EhFrameWriter_WritePaddingToAlignedSize_kPadding.start() = [nop, nop, nop, nop, nop, nop, nop, nop];
            EhFrameWriter_WritePaddingToAlignedSize_kPadding_guard.end();
        }
        Self::WriteBytes(this, &raw const (*EhFrameWriter_WritePaddingToAlignedSize_kPadding.p())[0], padding_size);
    }
}

pub static EhFrameWriter_WritePaddingToAlignedSize_kPadding: rt::Late<[u8; 8]> = rt::Late::zeroed();

pub static EhFrameWriter_WritePaddingToAlignedSize_kPadding_guard: rt::StaticGuard = rt::StaticGuard::new();

impl EhFrameWriter {
    pub unsafe fn AdvanceLocation(this: *mut Self, pc_offset: i32) {
        let delta = pc_offset.wrapping_sub((*this).last_pc_offset_) as u32;
        let factored_delta: u32 = rt::div(delta, *EhFrameConstants_kCodeAlignmentFactor.p() as u32);
        if factored_delta <= EhFrameConstants::kLocationMask as u32 {
            Self::WriteByte(
                this,
                ((EhFrameConstants::kLocationTag << EhFrameConstants::kLocationMaskSize)
                    | (factored_delta as i32 & EhFrameConstants::kLocationMask)) as u8,
            );
        } else if factored_delta <= kMaxUInt8 as u32 {
            Self::WriteOpcode(this, eh_frame_constants_dwarf_opcodes::kAdvanceLoc1);
            Self::WriteByte(this, factored_delta as u8);
        } else if factored_delta <= kMaxUInt16 as u32 {
            Self::WriteOpcode(this, eh_frame_constants_dwarf_opcodes::kAdvanceLoc2);
            Self::WriteInt16(this, factored_delta as u16);
        } else {
            Self::WriteOpcode(this, eh_frame_constants_dwarf_opcodes::kAdvanceLoc4);
            Self::WriteInt32(this, factored_delta);
        }
        (*this).last_pc_offset_ = pc_offset;
    }

    pub unsafe fn SetBaseAddressOffset(this: *mut Self, base_offset: i32) {
        Self::WriteOpcode(this, eh_frame_constants_dwarf_opcodes::kDefCfaOffset);
        Self::WriteULeb128(this, base_offset as u32);
        (*this).base_offset_ = base_offset;
    }

    /// The <base_address> is the one to which all <offset>s in SaveRegisterToStack
    /// directives are relative. It is given by <base_register> + <base_offset>.
    ///
    /// The <base_offset> must be positive or 0.
    ///
    pub unsafe fn SetBaseAddressRegister(this: *mut Self, base_register: Register) {
        let code = Self::RegisterToDwarfCode(base_register);
        Self::WriteOpcode(this, eh_frame_constants_dwarf_opcodes::kDefCfaRegister);
        Self::WriteULeb128(this, code as u32);
        (*this).base_register_ = base_register;
    }

    pub unsafe fn SetBaseAddressRegisterAndOffset(this: *mut Self, base_register: Register, base_offset: i32) {
        let code = Self::RegisterToDwarfCode(base_register);
        Self::WriteOpcode(this, eh_frame_constants_dwarf_opcodes::kDefCfa);
        Self::WriteULeb128(this, code as u32);
        Self::WriteULeb128(this, base_offset as u32);
        (*this).base_offset_ = base_offset;
        (*this).base_register_ = base_register;
    }

    /// Directly accepts a DWARF register code, needed for
    /// handling pseudo-registers on some platforms.
    pub unsafe fn RecordRegisterSavedToStack(this: *mut Self, dwarf_register_code: i32, offset: i32) {
        let factored_offset: i32 = rt::div(offset, *EhFrameConstants_kDataAlignmentFactor.p());
        if factored_offset >= 0 {
            Self::WriteByte(
                this,
                ((EhFrameConstants::kSavedRegisterTag << EhFrameConstants::kSavedRegisterMaskSize)
                    | (dwarf_register_code & EhFrameConstants::kSavedRegisterMask)) as u8,
            );
            Self::WriteULeb128(this, factored_offset as u32);
        } else {
            Self::WriteOpcode(this, eh_frame_constants_dwarf_opcodes::kOffsetExtendedSf);
            Self::WriteULeb128(this, dwarf_register_code as u32);
            Self::WriteSLeb128(this, factored_offset);
        }
    }

    /// The register has not been modified from the previous frame.
    pub unsafe fn RecordRegisterNotModified_Register(this: *mut Self, name: Register) {
        Self::RecordRegisterNotModified(this, Self::RegisterToDwarfCode(name));
    }

    pub unsafe fn RecordRegisterNotModified(this: *mut Self, dwarf_register_code: i32) {
        Self::WriteOpcode(this, eh_frame_constants_dwarf_opcodes::kSameValue);
        Self::WriteULeb128(this, dwarf_register_code as u32);
    }

    /// The register follows the rule defined in the CIE.
    pub unsafe fn RecordRegisterFollowsInitialRule_Register(this: *mut Self, name: Register) {
        Self::RecordRegisterFollowsInitialRule(this, Self::RegisterToDwarfCode(name));
    }

    pub unsafe fn RecordRegisterFollowsInitialRule(this: *mut Self, dwarf_register_code: i32) {
        if dwarf_register_code <= EhFrameConstants::kFollowInitialRuleMask {
            Self::WriteByte(
                this,
                ((EhFrameConstants::kFollowInitialRuleTag << EhFrameConstants::kFollowInitialRuleMaskSize)
                    | (dwarf_register_code & EhFrameConstants::kFollowInitialRuleMask)) as u8,
            );
        } else {
            Self::WriteOpcode(this, eh_frame_constants_dwarf_opcodes::kRestoreExtended);
            Self::WriteULeb128(this, dwarf_register_code as u32);
        }
    }

    pub unsafe fn Finish(this: *mut Self, code_size: i32) {
        Self::WritePaddingToAlignedSize(
            this,
            Self::eh_frame_offset(this).wrapping_sub(Self::fde_offset(this)).wrapping_sub(kInt32Size),
        );
        // Write the size of the FDE now that we know it.
        // The encoded size does not include the size field itself.
        let encoded_fde_size =
            Self::eh_frame_offset(this).wrapping_sub(Self::fde_offset(this)).wrapping_sub(kInt32Size);
        Self::PatchInt32(this, Self::fde_offset(this), encoded_fde_size as u32);
        // Write size and offset to procedure.
        Self::PatchInt32(
            this,
            Self::GetProcedureAddressOffset(this),
            RoundUp_i32(code_size, 8).wrapping_add(Self::GetProcedureAddressOffset(this)).wrapping_neg() as u32,
        );
        Self::PatchInt32(this, Self::GetProcedureSizeOffset(this), code_size as u32);
        // Terminate the .eh_frame.
        Self::WriteBytes(
            this,
            &raw const (*EhFrameWriter_Finish_kTerminator.p())[0],
            EhFrameConstants::kEhFrameTerminatorSize,
        );
        Self::WriteEhFrameHdr(this, code_size);
        (*this).writer_state_ = eh_frame_writer_internal_state::kFinalized;
    }
}

/// Terminate the .eh_frame.
pub static EhFrameWriter_Finish_kTerminator: rt::Const<[u8; EhFrameConstants::kEhFrameTerminatorSize as usize]> =
    rt::Const::new(rt::zeroed());

impl EhFrameWriter {
    /// Remember to call Finish() before GetEhFrame().
    ///
    /// The EhFrameWriter instance owns the buffer pointed by
    /// CodeDesc::unwinding_info, and must outlive any use of the CodeDesc.
    ///
    pub unsafe fn GetEhFrame(this: *mut Self, desc: *mut CodeDesc) {
        (*desc).unwinding_info_size = ZoneVector::<u8>::size(&raw const (*this).eh_frame_buffer_) as i32;
        (*desc).unwinding_info = ZoneVector::<u8>::data(&raw mut (*this).eh_frame_buffer_);
    }

    pub unsafe fn WriteULeb128(this: *mut Self, mut value: u32) {
        loop {
            let mut chunk = (value & 0x7F) as u8;
            value >>= 7;
            if value != 0 {
                chunk |= 0x80;
            }
            Self::WriteByte(this, chunk);
            if value == 0 {
                break;
            }
        }
    }

    pub unsafe fn WriteSLeb128(this: *mut Self, mut value: i32) {
        let mut done = false;
        loop {
            let mut chunk = (value & 0x7F) as u8;
            value >>= 7;
            done = (value == 0 && (chunk as i32 & EhFrameWriter_WriteSLeb128_kSignBitMask) == 0)
                || (value == -1 && (chunk as i32 & EhFrameWriter_WriteSLeb128_kSignBitMask) != 0);
            if !done {
                chunk |= 0x80;
            }
            Self::WriteByte(this, chunk);
            if done {
                break;
            }
        }
    }
}

pub const EhFrameWriter_WriteSLeb128_kSignBitMask: i32 = 0x40;

impl EhFrameIterator {
    pub unsafe fn GetNextULeb128(this: *mut Self) -> u32 {
        let mut size: i32 = 0;
        let result = Self::DecodeULeb128((*this).next_, &raw mut size);
        (*this).next_ = (*this).next_.offset(size as isize);
        result
    }

    pub unsafe fn GetNextSLeb128(this: *mut Self) -> i32 {
        let mut size: i32 = 0;
        let result = Self::DecodeSLeb128((*this).next_, &raw mut size);
        (*this).next_ = (*this).next_.offset(size as isize);
        result
    }

    pub unsafe fn DecodeULeb128(encoded: *const u8, encoded_size: *mut i32) -> u32 {
        let mut current = encoded;
        let mut result: u32 = 0;
        let mut shift: i32 = 0;
        loop {
            result |= ((*current & 0x7F) as i32).wrapping_shl(shift as u32) as u32;
            shift = shift.wrapping_add(7);
            let is_1 = *current >= 128;
            current = current.add(1);
            if !is_1 {
                break;
            }
        }
        *encoded_size = rt::ptr_diff(current, encoded) as i32;
        result
    }

    pub unsafe fn DecodeSLeb128(encoded: *const u8, encoded_size: *mut i32) -> i32 {
        let mut current = encoded;
        let mut result: i32 = 0;
        let mut shift: i32 = 0;
        let mut chunk: u8 = 0;
        loop {
            chunk = *current;
            current = current.add(1);
            result |= ((chunk & 0x7F) as i32).wrapping_shl(shift as u32);
            shift = shift.wrapping_add(7);
            if chunk < 128 {
                break;
            }
        }
        // Sign extend the result if the last chunk has the sign bit set.
        if (chunk & EhFrameIterator_DecodeSLeb128_kSignBitMask) != 0 {
            result |= (!0u64).wrapping_shl(shift as u32) as i32;
        }
        *encoded_size = rt::ptr_diff(current, encoded) as i32;
        result
    }
}

pub const EhFrameIterator_DecodeSLeb128_kSignBitMask: u8 = 0x40;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameConstants {
    pub _empty: u8,
}

pub type EhFrameConstants_DwarfOpcodes = u8;
pub mod eh_frame_constants_dwarf_opcodes {
    pub const kNop: u8 = 0;
    pub const kAdvanceLoc1: u8 = 2;
    pub const kAdvanceLoc2: u8 = 3;
    pub const kAdvanceLoc4: u8 = 4;
    pub const kRestoreExtended: u8 = 6;
    pub const kSameValue: u8 = 8;
    pub const kDefCfa: u8 = 0x0c;
    pub const kDefCfaRegister: u8 = 0x0d;
    pub const kDefCfaOffset: u8 = 0x0e;
    pub const kOffsetExtendedSf: u8 = 0x11;
}

pub type EhFrameConstants_DwarfEncodingSpecifiers = u8;
impl EhFrameConstants {
    pub const kUData4: EhFrameConstants_DwarfEncodingSpecifiers = 3;
    pub const kSData4: EhFrameConstants_DwarfEncodingSpecifiers = 0x0b;
    pub const kPcRel: EhFrameConstants_DwarfEncodingSpecifiers = 0x10;
    pub const kDataRel: EhFrameConstants_DwarfEncodingSpecifiers = 0x30;
    pub const kOmit: EhFrameConstants_DwarfEncodingSpecifiers = 0xff;

    pub const kLocationTag: i32 = 1;

    pub const kLocationMask: i32 = 0x3f;

    pub const kLocationMaskSize: i32 = 6;

    pub const kSavedRegisterTag: i32 = 2;

    pub const kSavedRegisterMask: i32 = 0x3f;

    pub const kSavedRegisterMaskSize: i32 = 6;

    pub const kFollowInitialRuleTag: i32 = 3;

    pub const kFollowInitialRuleMask: i32 = 0x3f;

    pub const kFollowInitialRuleMaskSize: i32 = 6;

    pub const kProcedureAddressOffsetInFde: i32 = 2 * kInt32Size;

    pub const kProcedureSizeOffsetInFde: i32 = 3 * kInt32Size;

    pub const kEhFrameTerminatorSize: i32 = 4;

    pub const kFdeVersionSize: i32 = 1;

    pub const kFdeEncodingSpecifiersSize: i32 = 3;

    pub const kEhFrameHdrVersion: i32 = 1;
}

pub static EhFrameConstants_kEhFrameHdrVersion_: rt::Const<i32> = rt::Const::new(EhFrameConstants::kEhFrameHdrVersion);

impl EhFrameConstants {
    pub const kEhFrameHdrSize: i32 = 20;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriter {
    pub cie_size_: i32,
    pub last_pc_offset_: i32,
    pub writer_state_: EhFrameWriter_InternalState,
    pub base_register_: Register,
    pub base_offset_: i32,
    pub eh_frame_buffer_: ZoneVector<u8>,
}

impl EhFrameWriter {
    #[inline]
    pub unsafe fn IncreaseBaseAddressOffset(this: *mut Self, base_delta: i32) {
        Self::SetBaseAddressOffset(this, (*this).base_offset_.wrapping_add(base_delta));
    }

    /// Register saved at location <base_address> + <offset>.
    /// The <offset> must be a multiple of EhFrameConstants::kDataAlignment.
    #[inline]
    pub unsafe fn RecordRegisterSavedToStack_Register(this: *mut Self, name: Register, offset: i32) {
        Self::RecordRegisterSavedToStack(this, Self::RegisterToDwarfCode(name), offset);
    }

    #[inline]
    pub unsafe fn base_register(this: *const Self) -> Register { (*this).base_register_ }

    #[inline]
    pub unsafe fn base_offset(this: *const Self) -> i32 { (*this).base_offset_ }
}

pub type EhFrameWriter_InternalState = i32;
pub mod eh_frame_writer_internal_state {
    pub const kUndefined: i32 = 0;
    pub const kInitialized: i32 = 1;
    pub const kFinalized: i32 = 2;
}

impl EhFrameWriter {
    pub const kInt32Placeholder: u32 = 0xdeadc0de;

    #[inline]
    pub unsafe fn WriteByte(this: *mut Self, value: u8) {
        ZoneVector::<u8>::internal_push_back_T_8c5cf(&raw mut (*this).eh_frame_buffer_, &raw const value);
    }

    #[inline]
    pub unsafe fn WriteOpcode(this: *mut Self, opcode: EhFrameConstants_DwarfOpcodes) { Self::WriteByte(this, opcode); }

    #[inline]
    pub unsafe fn WriteBytes(this: *mut Self, start: *const u8, size: i32) {
        ZoneVector::<u8>::internal_insert_T_T_T_332_303ed(
            &raw mut (*this).eh_frame_buffer_,
            ZoneVector::<u8>::end(&raw mut (*this).eh_frame_buffer_),
            start,
            start.offset(size as isize),
        );
    }

    #[inline]
    pub unsafe fn WriteInt16(this: *mut Self, mut value: u16) {
        Self::WriteBytes(this, &raw mut value as *const u8, size_of::<u16>() as i32);
    }

    #[inline]
    pub unsafe fn WriteInt32(this: *mut Self, mut value: u32) {
        Self::WriteBytes(this, &raw mut value as *const u8, size_of::<u32>() as i32);
    }

    #[inline]
    pub unsafe fn PatchInt32(this: *mut Self, base_offset: i32, value: u32) {
        base_WriteUnalignedValue_usize_T_53_e5471::<u32>(
            (ZoneVector::<u8>::data(&raw mut (*this).eh_frame_buffer_) as usize).wrapping_add(base_offset as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn GetProcedureAddressOffset(this: *const Self) -> i32 {
        Self::fde_offset(this).wrapping_add(EhFrameConstants::kProcedureAddressOffsetInFde)
    }

    #[inline]
    pub unsafe fn GetProcedureSizeOffset(this: *const Self) -> i32 {
        Self::fde_offset(this).wrapping_add(EhFrameConstants::kProcedureSizeOffsetInFde)
    }

    #[inline]
    pub unsafe fn eh_frame_offset(this: *const Self) -> i32 {
        ZoneVector::<u8>::size(&raw const (*this).eh_frame_buffer_) as i32
    }

    #[inline]
    pub unsafe fn fde_offset(this: *const Self) -> i32 { (*this).cie_size_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIterator {
    pub start_: *const u8,
    pub next_: *const u8,
    pub end_: *const u8,
}

impl EhFrameIterator {
    #[inline]
    pub unsafe fn new(start: *const u8, end: *const u8) -> Self { Self { start_: start, next_: start, end_: end } }

    #[inline]
    pub unsafe fn SkipCie(this: *mut Self) {
        (*this).next_ = (*this).next_.offset(
            base_ReadUnalignedValue_usize_28_77a81::<u32>((*this).next_ as usize).wrapping_add(kInt32Size as u32)
                as isize,
        );
    }

    #[inline]
    pub unsafe fn SkipToFdeDirectives(this: *mut Self) {
        Self::SkipCie(this);
        // Skip the FDE header.
        Self::Skip(this, Self::kDirectivesOffsetInFde);
    }

    #[inline]
    pub unsafe fn Skip(this: *mut Self, how_many: i32) { (*this).next_ = (*this).next_.offset(how_many as isize); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn GetNextUInt32(this: *mut Self) -> u32 { Self::GetNextValue::<u32>(this) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn GetNextUInt16(this: *mut Self) -> u16 { Self::GetNextValue::<u16>(this) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn GetNextByte(this: *mut Self) -> u8 { Self::GetNextValue::<u8>(this) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn GetNextOpcode(this: *mut Self) -> EhFrameConstants_DwarfOpcodes { Self::GetNextByte(this) }

    #[inline]
    pub unsafe fn Done(this: *const Self) -> bool { (*this).next_ == (*this).end_ }

    #[inline]
    pub unsafe fn GetCurrentOffset(this: *const Self) -> i32 { rt::ptr_diff((*this).next_, (*this).start_) as i32 }

    #[inline]
    pub unsafe fn GetBufferSize(this: *mut Self) -> i32 { rt::ptr_diff((*this).end_, (*this).start_) as i32 }

    pub const kDirectivesOffsetInFde: i32 = 4 * kInt32Size + 1;

    #[inline]
    pub unsafe fn GetNextValue<T: Copy>(this: *mut Self) -> T {
        let result = base_ReadUnalignedValue_usize_28_77a81::<T>((*this).next_ as usize);
        (*this).next_ = (*this).next_.add(size_of::<T>());
        result
    }
}
