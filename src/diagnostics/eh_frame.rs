// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/eh-frame.cc, src/diagnostics/eh-frame.h

use crate::lib::ostream::ostream;
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::register_x64::{NO_REG, Register};
use crate::src::common::globals::{INT32_SIZE, MAX_UINT16, MAX_UINT8, SYSTEM_POINTER_SIZE};
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::diagnostics::x64::eh_frame_x64::{CODE_ALIGNMENT_FACTOR, DATA_ALIGNMENT_FACTOR};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameConstants {
    pub _empty: u8,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DwarfOpcodes {
    Nop = 0,
    AdvanceLoc1 = 2,
    AdvanceLoc2 = 3,
    AdvanceLoc4 = 4,
    RestoreExtended = 6,
    SameValue = 8,
    DefCfa = 0x0c,
    DefCfaRegister = 0x0d,
    DefCfaOffset = 0x0e,
    OffsetExtendedSf = 0x11,
}

pub type DwarfEncodingSpecifiers = u8;
impl EhFrameConstants {
    pub const U_DATA4: DwarfEncodingSpecifiers = 3;
    pub const S_DATA4: DwarfEncodingSpecifiers = 0x0b;
    pub const PC_REL: DwarfEncodingSpecifiers = 0x10;
    pub const DATA_REL: DwarfEncodingSpecifiers = 0x30;
    pub const OMIT: DwarfEncodingSpecifiers = 0xff;
}

impl DwarfOpcodes {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if !matches!(number, 0 | 2..=4 | 6 | 8 | 12..=14 | 17) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl EhFrameConstants {
    pub const LOCATION_TAG: i32 = 1;

    pub const LOCATION_MASK: i32 = 0x3f;

    pub const LOCATION_MASK_SIZE: i32 = 6;

    pub const SAVED_REGISTER_TAG: i32 = 2;

    pub const SAVED_REGISTER_MASK: i32 = 0x3f;

    pub const SAVED_REGISTER_MASK_SIZE: i32 = 6;

    pub const FOLLOW_INITIAL_RULE_TAG: i32 = 3;

    pub const FOLLOW_INITIAL_RULE_MASK: i32 = 0x3f;

    pub const FOLLOW_INITIAL_RULE_MASK_SIZE: i32 = 6;

    pub const PROCEDURE_ADDRESS_OFFSET_IN_FDE: i32 = 2 * INT32_SIZE;

    pub const PROCEDURE_SIZE_OFFSET_IN_FDE: i32 = 3 * INT32_SIZE;

    pub const EH_FRAME_TERMINATOR_SIZE: i32 = 4;

    pub const FDE_VERSION_SIZE: i32 = 1;

    pub const FDE_ENCODING_SPECIFIERS_SIZE: i32 = 3;

    pub const EH_FRAME_HDR_VERSION: i32 = 1;
}

pub static EH_FRAME_HDR_VERSION_STATIC: rt::Const<i32> = rt::Const::new(EhFrameConstants::EH_FRAME_HDR_VERSION);

impl EhFrameConstants {
    pub const EH_FRAME_HDR_SIZE: i32 = 20;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriter {
    pub cie_size: i32,
    pub last_pc_offset: i32,
    pub writer_state: InternalState,
    pub base_register: Register,
    pub base_offset: i32,
    pub eh_frame_buffer: ZoneVector<u8>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InternalState {
    Undefined,
    Initialized,
    Finalized,
}

impl EhFrameWriter {
    #[inline]
    pub unsafe fn increase_base_address_offset(this: *mut Self, base_delta: i32) {
        Self::set_base_address_offset(this, (*this).base_offset.wrapping_add(base_delta));
    }

    /// Register saved at location <base_address> + <offset>.
    /// The <offset> must be a multiple of EhFrameConstants::kDataAlignment.
    #[inline]
    pub unsafe fn record_register_saved_to_stack(this: *mut Self, name: Register, offset: i32) {
        Self::record_register_saved_to_stack_i32(this, Self::register_to_dwarf_code(name), offset);
    }

    #[inline]
    pub unsafe fn base_register(this: *const Self) -> Register { (*this).base_register }

    #[inline]
    pub unsafe fn base_offset(this: *const Self) -> i32 { (*this).base_offset }

    pub const INT32_PLACEHOLDER: u32 = 0xdeadc0de;

    #[inline]
    pub unsafe fn write_byte(this: *mut Self, value: u8) {
        ZoneVector::push_back_copy(&raw mut (*this).eh_frame_buffer, &raw const value);
    }

    #[inline]
    pub unsafe fn write_opcode(this: *mut Self, opcode: DwarfOpcodes) { Self::write_byte(this, opcode as u8); }

    #[inline]
    pub unsafe fn write_bytes(this: *mut Self, start: *const u8, size: i32) {
        ZoneVector::insert_2(
            &raw mut (*this).eh_frame_buffer,
            ZoneVector::end_mut(&raw mut (*this).eh_frame_buffer),
            start,
            start.offset(size as isize),
        );
    }

    #[inline]
    pub unsafe fn write_int16(this: *mut Self, mut value: u16) {
        Self::write_bytes(this, &raw mut value as *const u8, size_of::<u16>() as i32);
    }

    #[inline]
    pub unsafe fn write_int32(this: *mut Self, mut value: u32) {
        Self::write_bytes(this, &raw mut value as *const u8, size_of::<u32>() as i32);
    }

    #[inline]
    pub unsafe fn patch_int32(this: *mut Self, base_offset: i32, value: u32) {
        // DCHECK_EQ(base::ReadUnalignedValue<uint32_t>(reinterpret_cast<Address>(eh_frame_buffer.data()) +
        //     base_offset), INT32_PLACEHOLDER);
        rt::dcheck!(base_offset.wrapping_add(INT32_SIZE) < Self::eh_frame_offset(this));
        write_unaligned_value(
            (ZoneVector::data_mut(&raw mut (*this).eh_frame_buffer) as usize).wrapping_add(base_offset as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn get_procedure_address_offset(this: *const Self) -> i32 {
        Self::fde_offset(this).wrapping_add(EhFrameConstants::PROCEDURE_ADDRESS_OFFSET_IN_FDE)
    }

    #[inline]
    pub unsafe fn get_procedure_size_offset(this: *const Self) -> i32 {
        Self::fde_offset(this).wrapping_add(EhFrameConstants::PROCEDURE_SIZE_OFFSET_IN_FDE)
    }

    #[inline]
    pub unsafe fn eh_frame_offset(this: *const Self) -> i32 {
        ZoneVector::size(&raw const (*this).eh_frame_buffer) as i32
    }

    #[inline]
    pub unsafe fn fde_offset(this: *const Self) -> i32 { (*this).cie_size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIterator {
    pub start: *const u8,
    pub next: *const u8,
    pub end: *const u8,
}

impl EhFrameIterator {
    #[inline]
    // DCHECK_LE(start, end);
    pub unsafe fn new(start: *const u8, end: *const u8) -> Self { Self { start, next: start, end } }

    #[inline]
    pub unsafe fn skip_cie(this: *mut Self) {
        rt::dcheck!((*this).next == (*this).start);
        (*this).next = (*this)
            .next
            .offset(read_unaligned_value::<u32>((*this).next as usize).wrapping_add(INT32_SIZE as u32) as isize);
    }

    #[inline]
    pub unsafe fn skip_to_fde_directives(this: *mut Self) {
        Self::skip_cie(this);
        // Skip the FDE header.
        Self::skip(this, Self::DIRECTIVES_OFFSET_IN_FDE);
    }

    #[inline]
    pub unsafe fn skip(this: *mut Self, how_many: i32) {
        rt::dcheck!(how_many >= 0);
        (*this).next = (*this).next.offset(how_many as isize);
        rt::dcheck!((*this).next <= (*this).end);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_next_uint32(this: *mut Self) -> u32 { Self::get_next_value::<u32>(this) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_next_uint16(this: *mut Self) -> u16 { Self::get_next_value::<u16>(this) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_next_byte(this: *mut Self) -> u8 { Self::get_next_value::<u8>(this) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_next_opcode(this: *mut Self) -> DwarfOpcodes { DwarfOpcodes::from_raw(Self::get_next_byte(this)) }

    #[inline]
    // DCHECK_LE(next, end);
    pub unsafe fn done(this: *const Self) -> bool { (*this).next == (*this).end }

    #[inline]
    // DCHECK_GE(next, start);
    pub unsafe fn get_current_offset(this: *const Self) -> i32 { rt::ptr_diff((*this).next, (*this).start) as i32 }

    #[inline]
    pub unsafe fn get_buffer_size(this: *mut Self) -> i32 { rt::ptr_diff((*this).end, (*this).start) as i32 }

    pub const DIRECTIVES_OFFSET_IN_FDE: i32 = 4 * INT32_SIZE + 1;

    #[inline]
    pub unsafe fn get_next_value<T: Copy>(this: *mut Self) -> T {
        // DCHECK_LE(next + sizeof(result), end);
        let result = read_unaligned_value::<T>((*this).next as usize);
        (*this).next = (*this).next.add(size_of::<T>());
        result
    }
}

impl EhFrameWriter {
    /// The empty frame is a hack to trigger fp-based unwinding in Linux perf
    /// compiled with libunwind support when processing DWARF-based call graphs.
    ///
    /// It is effectively a valid eh_frame_hdr with an empty look up table.
    pub unsafe fn write_empty_eh_frame(stream: *mut ostream) {
        ostream::put(stream, EhFrameConstants::EH_FRAME_HDR_VERSION as i8);
        // .eh_frame pointer encoding specifier.
        ostream::put(stream, EhFrameConstants::S_DATA4 as i8 | EhFrameConstants::PC_REL as i8);
        // Lookup table size encoding.
        ostream::put(stream, EhFrameConstants::U_DATA4 as i8);
        // Lookup table entries encoding.
        ostream::put(stream, EhFrameConstants::S_DATA4 as i8 | EhFrameConstants::DATA_REL as i8);
        // Dummy pointers and 0 entries in the lookup table.
        let dummy_data: [i8; (EhFrameConstants::EH_FRAME_HDR_SIZE - 4) as usize] =
            [0; (EhFrameConstants::EH_FRAME_HDR_SIZE - 4) as usize];
        ostream::write(
            stream,
            &raw const dummy_data[0],
            size_of::<[i8; (EhFrameConstants::EH_FRAME_HDR_SIZE - 4) as usize]>() as isize,
        );
    }

    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).cie_size = 0;
        (*this).last_pc_offset = 0;
        (*this).writer_state = InternalState::Undefined;
        (*this).base_register = NO_REG;
        (*this).base_offset = 0;
        (*this).eh_frame_buffer = ZoneVector::new(zone);
    }

    /// Write the CIE and FDE header. Call it before any other method.
    pub unsafe fn initialize(this: *mut Self) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Undefined));
        ZoneVector::reserve(&raw mut (*this).eh_frame_buffer, 128);
        (*this).writer_state = InternalState::Initialized;
        Self::write_cie(this);
        Self::write_fde_header(this);
    }

    /// Write the common information entry, which includes encoding specifiers,
    /// alignment factors, the return address (pseudo) register code and the
    /// directives to construct the initial state of the unwinding table.
    pub unsafe fn write_cie(this: *mut Self) {
        // Placeholder for the size of the CIE.
        let size_offset = Self::eh_frame_offset(this);
        Self::write_int32(this, Self::INT32_PLACEHOLDER);
        // CIE identifier and version.
        let record_start_offset = Self::eh_frame_offset(this);
        Self::write_int32(this, CIE_IDENTIFIER as u32);
        Self::write_byte(this, CIE_VERSION as u8);
        // Augmentation data contents descriptor: LSDA and FDE encoding.
        Self::write_bytes(this, &raw const (*AUGMENTATION_STRING.p())[0], rt::len(AUGMENTATION_STRING.p()) as i32);
        // Alignment factors.
        Self::write_s_leb128(this, *CODE_ALIGNMENT_FACTOR.p());
        Self::write_s_leb128(this, *DATA_ALIGNMENT_FACTOR.p());
        Self::write_return_address_register_code(this);
        // Augmentation data.
        Self::write_u_leb128(this, AUGMENTATION_DATA_SIZE as u32);
        // No language-specific data area (LSDA).
        Self::write_byte(this, EhFrameConstants::OMIT);
        // FDE pointers encoding.
        Self::write_byte(this, EhFrameConstants::S_DATA4 | EhFrameConstants::PC_REL);
        // Write directives to build the initial state of the unwinding table.
        // DCHECK_EQ(eh_frame_offset() - size_offset, EhFrameConstants::kInitialStateOffsetInCie);
        Self::write_initial_state_in_cie(this);
        Self::write_padding_to_aligned_size(this, Self::eh_frame_offset(this).wrapping_sub(record_start_offset));
        let record_end_offset = Self::eh_frame_offset(this);
        let encoded_cie_size = record_end_offset.wrapping_sub(record_start_offset);
        (*this).cie_size = record_end_offset.wrapping_sub(size_offset);
        // Patch the size of the CIE now that we know it.
        Self::patch_int32(this, size_offset, encoded_cie_size as u32);
    }
}

pub const CIE_IDENTIFIER: i32 = 0;

pub const CIE_VERSION: i32 = 3;

pub const AUGMENTATION_DATA_SIZE: i32 = 2;

pub static AUGMENTATION_STRING: rt::Const<[u8; 4]> = rt::Const::new([b'z', b'L', b'R', 0]);

impl EhFrameWriter {
    /// Write the header of the function data entry, containing a pointer to the
    /// correspondent CIE and the position and size of the associated routine.
    pub unsafe fn write_fde_header(this: *mut Self) {
        rt::dcheck!((*this).cie_size != 0);
        // Placeholder for size of the FDE. Will be filled in finish().
        rt::dcheck!(Self::eh_frame_offset(this) == Self::fde_offset(this));
        Self::write_int32(this, Self::INT32_PLACEHOLDER);
        // Backwards offset to the CIE.
        Self::write_int32(this, (*this).cie_size.wrapping_add(INT32_SIZE) as u32);
        // Placeholder for pointer to procedure. Will be filled in finish().
        rt::dcheck!(Self::eh_frame_offset(this) == Self::get_procedure_address_offset(this));
        Self::write_int32(this, Self::INT32_PLACEHOLDER);
        // Placeholder for size of the procedure. Will be filled in finish().
        rt::dcheck!(Self::eh_frame_offset(this) == Self::get_procedure_size_offset(this));
        Self::write_int32(this, Self::INT32_PLACEHOLDER);
        // No augmentation data.
        Self::write_byte(this, 0);
    }

    /// Write the contents of the .eh_frame_hdr section, including encoding
    /// specifiers and the routine => FDE lookup table.
    pub unsafe fn write_eh_frame_hdr(this: *mut Self, code_size: i32) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Initialized));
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
        Self::write_byte(this, EhFrameConstants::EH_FRAME_HDR_VERSION as u8);
        // .eh_frame pointer encoding specifier.
        Self::write_byte(this, EhFrameConstants::S_DATA4 | EhFrameConstants::PC_REL);
        // Lookup table size encoding specifier.
        Self::write_byte(this, EhFrameConstants::U_DATA4);
        // Lookup table entries encoding specifier.
        Self::write_byte(this, EhFrameConstants::S_DATA4 | EhFrameConstants::DATA_REL);
        // Pointer to .eh_frame, relative to this offset (A -> D in the diagram).
        Self::write_int32(
            this,
            eh_frame_size
                .wrapping_add(EhFrameConstants::FDE_VERSION_SIZE)
                .wrapping_add(EhFrameConstants::FDE_ENCODING_SPECIFIERS_SIZE)
                .wrapping_neg() as u32,
        );
        // Number of entries in the LUT, one for the only routine.
        Self::write_int32(this, 1);
        // Pointer to the start of the routine, relative to the beginning of the
        // .eh_frame_hdr (B -> F in the diagram).
        Self::write_int32(this, round_up_value_i32(code_size, 8).wrapping_add(eh_frame_size).wrapping_neg() as u32);
        // Pointer to the start of the associated FDE, relative to the start of the
        // .eh_frame_hdr (B -> C  in the diagram).
        Self::write_int32(this, eh_frame_size.wrapping_sub((*this).cie_size).wrapping_neg() as u32);
        rt::dcheck!(Self::eh_frame_offset(this).wrapping_sub(eh_frame_size) == EhFrameConstants::EH_FRAME_HDR_SIZE);
    }

    /// Write nops until the size reaches a multiple of 8 bytes.
    pub unsafe fn write_padding_to_aligned_size(this: *mut Self, unpadded_size: i32) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Initialized));
        rt::dcheck!(unpadded_size >= 0);
        let padding_size = round_up_value_i32(unpadded_size, SYSTEM_POINTER_SIZE as isize).wrapping_sub(unpadded_size);
        let nop = DwarfOpcodes::Nop as u8;
        if WRITE_PADDING_TO_ALIGNED_SIZE_PADDING_GUARD.begin() {
            *WRITE_PADDING_TO_ALIGNED_SIZE_PADDING.start() = [nop, nop, nop, nop, nop, nop, nop, nop];
            WRITE_PADDING_TO_ALIGNED_SIZE_PADDING_GUARD.end();
        }
        rt::dcheck!(padding_size <= rt::len(WRITE_PADDING_TO_ALIGNED_SIZE_PADDING.p()) as i32);
        Self::write_bytes(this, &raw const (*WRITE_PADDING_TO_ALIGNED_SIZE_PADDING.p())[0], padding_size);
    }
}

pub static WRITE_PADDING_TO_ALIGNED_SIZE_PADDING: rt::Late<[u8; 8]> = rt::Late::zeroed();

pub static WRITE_PADDING_TO_ALIGNED_SIZE_PADDING_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl EhFrameWriter {
    pub unsafe fn advance_location(this: *mut Self, pc_offset: i32) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Initialized));
        rt::dcheck!(pc_offset >= (*this).last_pc_offset);
        let delta = pc_offset.wrapping_sub((*this).last_pc_offset) as u32;
        rt::dcheck!(rt::rem(delta, *CODE_ALIGNMENT_FACTOR.p() as u32) == 0);
        let factored_delta: u32 = rt::div(delta, *CODE_ALIGNMENT_FACTOR.p() as u32);
        if factored_delta <= EhFrameConstants::LOCATION_MASK as u32 {
            Self::write_byte(
                this,
                ((EhFrameConstants::LOCATION_TAG << EhFrameConstants::LOCATION_MASK_SIZE)
                    | (factored_delta as i32 & EhFrameConstants::LOCATION_MASK)) as u8,
            );
        } else if factored_delta <= MAX_UINT8 as u32 {
            Self::write_opcode(this, DwarfOpcodes::AdvanceLoc1);
            Self::write_byte(this, factored_delta as u8);
        } else if factored_delta <= MAX_UINT16 as u32 {
            Self::write_opcode(this, DwarfOpcodes::AdvanceLoc2);
            Self::write_int16(this, factored_delta as u16);
        } else {
            Self::write_opcode(this, DwarfOpcodes::AdvanceLoc4);
            Self::write_int32(this, factored_delta);
        }
        (*this).last_pc_offset = pc_offset;
    }

    pub unsafe fn set_base_address_offset(this: *mut Self, base_offset: i32) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Initialized));
        rt::dcheck!(base_offset >= 0);
        Self::write_opcode(this, DwarfOpcodes::DefCfaOffset);
        Self::write_u_leb128(this, base_offset as u32);
        (*this).base_offset = base_offset;
    }

    /// The <base_address> is the one to which all <offset>s in SaveRegisterToStack
    /// directives are relative. It is given by <base_register> + <base_offset>.
    ///
    /// The <base_offset> must be positive or 0.
    pub unsafe fn set_base_address_register(this: *mut Self, base_register: Register) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Initialized));
        let code = Self::register_to_dwarf_code(base_register);
        Self::write_opcode(this, DwarfOpcodes::DefCfaRegister);
        Self::write_u_leb128(this, code as u32);
        (*this).base_register = base_register;
    }

    pub unsafe fn set_base_address_register_and_offset(this: *mut Self, base_register: Register, base_offset: i32) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Initialized));
        rt::dcheck!(base_offset >= 0);
        let code = Self::register_to_dwarf_code(base_register);
        Self::write_opcode(this, DwarfOpcodes::DefCfa);
        Self::write_u_leb128(this, code as u32);
        Self::write_u_leb128(this, base_offset as u32);
        (*this).base_offset = base_offset;
        (*this).base_register = base_register;
    }

    /// Directly accepts a DWARF register code, needed for
    /// handling pseudo-registers on some platforms.
    pub unsafe fn record_register_saved_to_stack_i32(this: *mut Self, dwarf_register_code: i32, offset: i32) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Initialized));
        rt::dcheck!(rt::rem(offset, *DATA_ALIGNMENT_FACTOR.p()) == 0);
        let factored_offset: i32 = rt::div(offset, *DATA_ALIGNMENT_FACTOR.p());
        if factored_offset >= 0 {
            rt::dcheck!(dwarf_register_code <= EhFrameConstants::SAVED_REGISTER_MASK);
            Self::write_byte(
                this,
                ((EhFrameConstants::SAVED_REGISTER_TAG << EhFrameConstants::SAVED_REGISTER_MASK_SIZE)
                    | (dwarf_register_code & EhFrameConstants::SAVED_REGISTER_MASK)) as u8,
            );
            Self::write_u_leb128(this, factored_offset as u32);
        } else {
            Self::write_opcode(this, DwarfOpcodes::OffsetExtendedSf);
            Self::write_u_leb128(this, dwarf_register_code as u32);
            Self::write_s_leb128(this, factored_offset);
        }
    }

    /// The register has not been modified from the previous frame.
    pub unsafe fn record_register_not_modified(this: *mut Self, name: Register) {
        Self::record_register_not_modified_i32(this, Self::register_to_dwarf_code(name));
    }

    pub unsafe fn record_register_not_modified_i32(this: *mut Self, dwarf_register_code: i32) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Initialized));
        Self::write_opcode(this, DwarfOpcodes::SameValue);
        Self::write_u_leb128(this, dwarf_register_code as u32);
    }

    /// The register follows the rule defined in the CIE.
    pub unsafe fn record_register_follows_initial_rule(this: *mut Self, name: Register) {
        Self::record_register_follows_initial_rule_i32(this, Self::register_to_dwarf_code(name));
    }

    pub unsafe fn record_register_follows_initial_rule_i32(this: *mut Self, dwarf_register_code: i32) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Initialized));
        if dwarf_register_code <= EhFrameConstants::FOLLOW_INITIAL_RULE_MASK {
            Self::write_byte(
                this,
                ((EhFrameConstants::FOLLOW_INITIAL_RULE_TAG << EhFrameConstants::FOLLOW_INITIAL_RULE_MASK_SIZE)
                    | (dwarf_register_code & EhFrameConstants::FOLLOW_INITIAL_RULE_MASK)) as u8,
            );
        } else {
            Self::write_opcode(this, DwarfOpcodes::RestoreExtended);
            Self::write_u_leb128(this, dwarf_register_code as u32);
        }
    }

    pub unsafe fn finish(this: *mut Self, code_size: i32) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Initialized));
        rt::dcheck!(Self::eh_frame_offset(this) >= (*this).cie_size);
        rt::dcheck!(Self::eh_frame_offset(this) >= Self::fde_offset(this).wrapping_add(INT32_SIZE));
        Self::write_padding_to_aligned_size(
            this,
            Self::eh_frame_offset(this).wrapping_sub(Self::fde_offset(this)).wrapping_sub(INT32_SIZE),
        );
        // Write the size of the FDE now that we know it.
        // The encoded size does not include the size field itself.
        let encoded_fde_size =
            Self::eh_frame_offset(this).wrapping_sub(Self::fde_offset(this)).wrapping_sub(INT32_SIZE);
        Self::patch_int32(this, Self::fde_offset(this), encoded_fde_size as u32);
        // Write size and offset to procedure.
        Self::patch_int32(
            this,
            Self::get_procedure_address_offset(this),
            round_up_value_i32(code_size, 8).wrapping_add(Self::get_procedure_address_offset(this)).wrapping_neg()
                as u32,
        );
        Self::patch_int32(this, Self::get_procedure_size_offset(this), code_size as u32);
        // Terminate the .eh_frame.
        Self::write_bytes(this, &raw const (*FINISH_TERMINATOR.p())[0], EhFrameConstants::EH_FRAME_TERMINATOR_SIZE);
        Self::write_eh_frame_hdr(this, code_size);
        (*this).writer_state = InternalState::Finalized;
    }
}

/// Terminate the .eh_frame.
pub static FINISH_TERMINATOR: rt::Const<[u8; EhFrameConstants::EH_FRAME_TERMINATOR_SIZE as usize]> =
    rt::Const::new(rt::zeroed());

impl EhFrameWriter {
    /// Remember to call finish() before get_eh_frame().
    ///
    /// The EhFrameWriter instance owns the buffer pointed by
    /// CodeDesc::unwinding_info, and must outlive any use of the CodeDesc.
    pub unsafe fn get_eh_frame(this: *mut Self, desc: *mut CodeDesc) {
        rt::dcheck!(matches!((*this).writer_state, InternalState::Finalized));
        (*desc).unwinding_info_size = ZoneVector::size(&raw const (*this).eh_frame_buffer) as i32;
        (*desc).unwinding_info = ZoneVector::data_mut(&raw mut (*this).eh_frame_buffer);
    }

    pub unsafe fn write_u_leb128(this: *mut Self, mut value: u32) {
        loop {
            let mut chunk = (value & 0x7F) as u8;
            value >>= 7;
            if value != 0 {
                chunk |= 0x80;
            }
            Self::write_byte(this, chunk);
            if value == 0 {
                break;
            }
        }
    }

    pub unsafe fn write_s_leb128(this: *mut Self, mut value: i32) {
        let mut done = false;
        loop {
            let mut chunk = (value & 0x7F) as u8;
            value >>= 7;
            done = (value == 0 && (chunk as i32 & SIGN_BIT_MASK) == 0)
                || (value == -1 && (chunk as i32 & SIGN_BIT_MASK) != 0);
            if !done {
                chunk |= 0x80;
            }
            Self::write_byte(this, chunk);
            if done {
                break;
            }
        }
    }
}

pub const SIGN_BIT_MASK: i32 = 0x40;

impl EhFrameIterator {
    pub unsafe fn get_next_u_leb128(this: *mut Self) -> u32 {
        let mut size: i32 = 0;
        let result = Self::decode_u_leb128((*this).next, &raw mut size);
        rt::dcheck!((*this).next.offset(size as isize) <= (*this).end);
        (*this).next = (*this).next.offset(size as isize);
        result
    }

    pub unsafe fn get_next_s_leb128(this: *mut Self) -> i32 {
        let mut size: i32 = 0;
        let result = Self::decode_s_leb128((*this).next, &raw mut size);
        rt::dcheck!((*this).next.offset(size as isize) <= (*this).end);
        (*this).next = (*this).next.offset(size as isize);
        result
    }

    pub unsafe fn decode_u_leb128(encoded: *const u8, encoded_size: *mut i32) -> u32 {
        let mut current = encoded;
        let mut result: u32 = 0;
        let mut shift: i32 = 0;
        loop {
            rt::dcheck!(shift < 8 * size_of::<u32>() as i32);
            result |= ((*current & 0x7F) as i32).wrapping_shl(shift as u32) as u32;
            shift = shift.wrapping_add(7);
            let is = *current >= 128;
            current = current.add(1);
            if !is {
                break;
            }
        }
        rt::dcheck!(!encoded_size.is_null());
        *encoded_size = rt::ptr_diff(current, encoded) as i32;
        result
    }

    pub unsafe fn decode_s_leb128(encoded: *const u8, encoded_size: *mut i32) -> i32 {
        let mut current = encoded;
        let mut result: i32 = 0;
        let mut shift: i32 = 0;
        let mut chunk: u8 = 0;
        loop {
            chunk = *current;
            current = current.add(1);
            rt::dcheck!(shift < 8 * size_of::<i32>() as i32);
            result |= ((chunk & 0x7F) as i32).wrapping_shl(shift as u32);
            shift = shift.wrapping_add(7);
            if chunk < 128 {
                break;
            }
        }
        // Sign extend the result if the last chunk has the sign bit set.
        if (chunk & DECODE_S_LEB128_SIGN_BIT_MASK) != 0 {
            result |= (!0u64).wrapping_shl(shift as u32) as i32;
        }
        rt::dcheck!(!encoded_size.is_null());
        *encoded_size = rt::ptr_diff(current, encoded) as i32;
        result
    }
}

pub const DECODE_S_LEB128_SIGN_BIT_MASK: u8 = 0x40;
