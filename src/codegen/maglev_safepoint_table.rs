// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/maglev-safepoint-table.cc, src/codegen/maglev-safepoint-table.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::source_location::{__Cr_source_location___impl_value_358f3, source_location};
use crate::lib::string_view::basic_string_view;
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_i32_1_3, BitField_i32_4_3, BitField_i32_7_3, base_kShift_0b8df, base_kShift_148a0,
    base_kShift_185f4, base_kShift_41d33,
};
use crate::src::base::bits::CountLeadingZeros32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::Memory;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::safepoint_table_base::{
    SafepointEntryBase, SafepointTableBuilderBase, kSafepointTableStackSlotsOffset,
};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{kIntSize, kUInt32Size};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl MaglevSafepointTable {
    /// The isolate and pc arguments are used for figuring out whether pc
    /// belongs to the embedded or un-embedded code blob.
    pub unsafe fn ctor_Isolate_ptr_usize_Tagged_Code(
        this: *mut Self,
        isolate: *mut Isolate,
        pc: usize,
        code: internal_Tagged_c3d49<Code>,
    ) {
        Self::ctor(
            this,
            Code::InstructionStart(code.op_arrow(), isolate, pc),
            Code::safepoint_table_address(code.op_arrow()),
        );
    }

    pub unsafe fn ctor_Isolate_ptr_usize_Tagged_GcSafeCode(
        this: *mut Self,
        isolate: *mut Isolate,
        pc: usize,
        code: internal_Tagged_c3d49<GcSafeCode>,
    ) {
        Self::ctor(
            this,
            GcSafeCode::InstructionStart(code.op_arrow(), isolate, pc),
            GcSafeCode::safepoint_table_address(code.op_arrow()),
        );
    }

    pub unsafe fn ctor(this: *mut Self, instruction_start: usize, safepoint_table_address: usize) {
        (*this).instruction_start_ = instruction_start;
        (*this).safepoint_table_address_ = safepoint_table_address;
        (*this).stack_slots_ = *Memory::<u32>(safepoint_table_address.wrapping_add(Self::kStackSlotsOffset as usize));
        (*this).length_ = *Memory::<i32>(safepoint_table_address.wrapping_add(Self::kLengthOffset as usize));
        (*this).entry_configuration_ =
            *Memory::<u32>(safepoint_table_address.wrapping_add(Self::kEntryConfigurationOffset as usize));
        (*this).num_tagged_slots_ =
            *Memory::<u32>(safepoint_table_address.wrapping_add(Self::kNumTaggedSlotsOffset as usize));
    }

    pub unsafe fn find_return_pc(this: *mut Self, pc_offset: i32) -> i32 {
        let index = Self::BinarySearchPc(this, pc_offset);
        if index != -1 {
            return Self::GetEntryPc(this, index);
        }
        // Fall back to trampoline scan.
        let mut i: i32 = 0;
        while i < Self::length(this) {
            let entry = Self::GetEntry(this, i);
            if entry.base.trampoline_pc() == pc_offset {
                return entry.base.pc();
            }
            i = i.wrapping_add(1);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Returns the entry for the given pc.
    pub unsafe fn FindEntry(this: *const Self, pc: usize) -> MaglevSafepointEntry {
        let pc_offset = pc.wrapping_sub((*this).instruction_start_) as i32;
        // Trampoline PCs are larger than all entry PCs, so we can distinguish them
        // with a single comparison against the last entry.
        let is_trampoline = Self::has_deopt_data(this)
            && (*this).length_ > 0
            && pc_offset > Self::GetEntryPc(this, (*this).length_.wrapping_sub(1));
        if is_trampoline {
            // Linear scan over just the trampoline PC field (cheap — avoids decoding
            // full entries).  Trampolines are sorted, so we can break early.
            for i in 0..(*this).length_ {
                let trampoline = Self::GetEntryTrampolinePc(this, i);
                if trampoline == pc_offset {
                    return Self::GetEntry(this, i);
                }
                if trampoline > pc_offset {
                    break;
                }
            }
        } else {
            // Binary search for an exact pc match.  Entries are sorted by PC offset.
            let index = Self::BinarySearchPc(this, pc_offset);
            if index != -1 {
                return Self::GetEntry(this, index);
            }
        }
        // Return a default entry which has no deopt data and no pushed registers.
        // This allows us to elide emitting entries for trivial calls.
        let deopt_index = MaglevSafepointEntry::kNoDeoptIndex;
        let trampoline_pc = MaglevSafepointEntry::kNoTrampolinePC;
        let num_extra_spill_slots: u8 = 0;
        let tagged_register_indexes: i32 = 0;
        MaglevSafepointEntry::new_i32(
            pc_offset,
            deopt_index,
            (*this).num_tagged_slots_,
            num_extra_spill_slots,
            tagged_register_indexes as u32,
            trampoline_pc,
        )
    }

    pub unsafe fn FindEntry_Isolate_ptr(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<GcSafeCode>,
        pc: usize,
    ) -> MaglevSafepointEntry {
        rt::local!(table, Self);
        Self::ctor_Isolate_ptr_usize_Tagged_GcSafeCode(table, isolate, pc, code);
        Self::FindEntry(table, pc)
    }

    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(os, c"Safepoints (stack slots = ".as_ptr()),
                                        (*this).stack_slots_,
                                    ),
                                    c", entries = ".as_ptr(),
                                ),
                                (*this).length_,
                            ),
                            c", byte size = ".as_ptr(),
                        ),
                        Self::byte_size(this),
                    ),
                    c", tagged slots = ".as_ptr(),
                ),
                (*this).num_tagged_slots_,
            ),
            c")\n".as_ptr(),
        );
        for index in 0..(*this).length_ {
            let entry = Self::GetEntry(this, index);
            ostream::__Cr_op_shl_fn_912af(
                ostream::op_shl_i32(
                    ostream::__Cr_op_shl_fn_912af(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_void_ptr(
                                    os,
                                    (*this).instruction_start_.wrapping_add(entry.base.pc() as usize)
                                        as *const rt::c_void,
                                ),
                                c" ".as_ptr(),
                            ),
                            setw(6),
                        ),
                        Some(hex),
                    ),
                    entry.base.pc(),
                ),
                Some(dec),
            );
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"  num extra spill slots: ".as_ptr()),
                MaglevSafepointEntry::num_extra_spill_slots(&raw const entry) as i32,
            );
            if MaglevSafepointEntry::tagged_register_indexes(&raw const entry) != 0 {
                op_shl_char_traits_i8_i8_ptr(os, c"  registers: ".as_ptr());
                let register_bits = MaglevSafepointEntry::tagged_register_indexes(&raw const entry);
                let bits = 32u32.wrapping_sub(CountLeadingZeros32(register_bits)) as i32;
                let mut j = bits.wrapping_sub(1);
                while j >= 0 {
                    ostream::op_shl_u32(os, register_bits.wrapping_shr(j as u32) & 1);
                    j = j.wrapping_sub(1);
                }
            }
            if entry.base.has_deoptimization_index() {
                ostream::__Cr_op_shl_fn_912af(
                    ostream::op_shl_i32(
                        ostream::__Cr_op_shl_fn_912af(
                            op_shl_i8_char_traits_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_i32(
                                        op_shl_i8_char_traits_i8(
                                            op_shl_char_traits_i8_i8_ptr(os, c"  deopt ".as_ptr()),
                                            setw(6),
                                        ),
                                        entry.base.deoptimization_index(),
                                    ),
                                    c" trampoline: ".as_ptr(),
                                ),
                                setw(6),
                            ),
                            Some(hex),
                        ),
                        entry.base.trampoline_pc(),
                    ),
                    Some(dec),
                );
            }
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }
}

impl MaglevSafepointTableBuilder {
    /// Define a new safepoint for the current position in the body.
    pub unsafe fn DefineSafepoint(
        ret: *mut MaglevSafepointTableBuilder_Safepoint,
        this: *mut Self,
        assembler: *mut Assembler,
    ) {
        *ret = MaglevSafepointTableBuilder_Safepoint::new(
            AssemblerBase::pc_offset_for_safepoint(assembler as *const AssemblerBase),
            this,
        );
    }

    /// Find the Deoptimization Info with pc offset {pc} and update its
    /// trampoline field. Calling this function ensures that the safepoint
    /// table contains the trampoline PC {trampoline} that replaced the
    /// return PC {pc} on the stack.
    pub unsafe fn UpdateDeoptimizationInfo(
        this: *mut Self,
        pc: i32,
        trampoline: i32,
        start: i32,
        deopt_index: i32,
    ) -> i32 {
        let mut it = ZoneVector::<MaglevSafepointTableBuilder_EntryBuilder>::begin(&raw mut (*this).entries_)
            .offset(start as isize);
        let mut index = start;
        while (*it).pc != pc {
            it = it.add(1);
            index = index.wrapping_add(1);
        }
        (*it).trampoline = trampoline;
        (*it).deopt_index = deopt_index;
        index
    }

    pub unsafe fn Emit(this: *mut Self, assembler: *mut Assembler, stack_slots: i32) {
        // Make sure the safepoint table is properly aligned. Pad with nops.
        Assembler::Align(assembler, InstructionStream::kMetadataAlignment);
        AssemblerBase::RecordComment(
            assembler as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c";;; Maglev safepoint table.".as_ptr(),
                __size_: 27,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_358f3.p() }),
        );
        SafepointTableBuilderBase::set_safepoint_table_offset(
            this as *mut SafepointTableBuilderBase,
            AssemblerBase::pc_offset(assembler as *const AssemblerBase),
        );
        // Compute the required sizes of the fields.
        let mut used_register_indexes: i32 = 0;
        const { assert!(MaglevSafepointEntry::kNoTrampolinePC == -1) };
        let mut max_pc = MaglevSafepointEntry::kNoTrampolinePC;
        const { assert!(MaglevSafepointEntry::kNoDeoptIndex == -1) };
        let mut max_deopt_index = MaglevSafepointEntry::kNoDeoptIndex;
        for entry in rt::each(
            ZoneVector::<MaglevSafepointTableBuilder_EntryBuilder>::begin(&raw mut (*this).entries_),
            ZoneVector::<MaglevSafepointTableBuilder_EntryBuilder>::end(&raw mut (*this).entries_),
        ) {
            used_register_indexes |= (*entry).tagged_register_indexes as i32;
            max_pc = max_pc.max((*entry).pc.max((*entry).trampoline));
            max_deopt_index = max_deopt_index.max((*entry).deopt_index);
        }
        // Derive the bytes and bools for the entry configuration from the values.
        let value_to_bytes = MaglevSafepointTableBuilder_Emit_Lambda_194 { _empty: 0 };
        let has_deopt_data = max_deopt_index != -1;
        let register_indexes_size =
            MaglevSafepointTableBuilder_Emit_Lambda_194::call(&raw const value_to_bytes, used_register_indexes);
        // Add 1 so all values (including kNoDeoptIndex and kNoTrampolinePC) are
        // non-negative.
        const { assert!(MaglevSafepointEntry::kNoDeoptIndex == -1) };
        const { assert!(MaglevSafepointEntry::kNoTrampolinePC == -1) };
        let pc_size =
            MaglevSafepointTableBuilder_Emit_Lambda_194::call(&raw const value_to_bytes, max_pc.wrapping_add(1));
        let deopt_index_size = MaglevSafepointTableBuilder_Emit_Lambda_194::call(
            &raw const value_to_bytes,
            max_deopt_index.wrapping_add(1),
        );
        // Add a CHECK to ensure we never overflow the space in the bitfield, even for
        // huge functions which might not be covered by tests.
        rt::check!(
            BitField_i32_1_3::base_is_valid_i32_66427::<{ BitField_i32_1_3::base_kMax_2fada }>(register_indexes_size),
            V8_Fatal,
            c"MaglevSafepointTable::RegisterIndexesSizeField::is_valid( register_indexes_size)"
        );
        rt::check!(
            BitField_i32_4_3::base_is_valid_i32_66427::<{ BitField_i32_4_3::base_kMax_da456 }>(pc_size),
            V8_Fatal,
            c"MaglevSafepointTable::PcSizeField::is_valid(pc_size)"
        );
        rt::check!(
            BitField_i32_7_3::base_is_valid_i32_66427::<{ BitField_i32_7_3::base_kMax_2ff5a }>(deopt_index_size),
            V8_Fatal,
            c"MaglevSafepointTable::DeoptIndexSizeField::is_valid(deopt_index_size)"
        );
        let entry_configuration = BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(has_deopt_data)
            | BitField_i32_1_3::base_encode_i32_4bdc3::<{ BitField_i32_1_3::base_kMax_2fada }, { base_kShift_41d33 }>(
                register_indexes_size,
            )
            | BitField_i32_4_3::base_encode_i32_4bdc3::<{ BitField_i32_4_3::base_kMax_da456 }, { base_kShift_148a0 }>(
                pc_size,
            )
            | BitField_i32_7_3::base_encode_i32_4bdc3::<{ BitField_i32_7_3::base_kMax_2ff5a }, { base_kShift_0b8df }>(
                deopt_index_size,
            );
        // Emit the table header.
        const { assert!(MaglevSafepointTable::kStackSlotsOffset == 0 * kIntSize) };
        const { assert!(MaglevSafepointTable::kLengthOffset == 1 * kIntSize) };
        const { assert!(MaglevSafepointTable::kEntryConfigurationOffset == 2 * kIntSize) };
        const { assert!(MaglevSafepointTable::kNumTaggedSlotsOffset == 3 * kIntSize) };
        const { assert!(MaglevSafepointTable::kHeaderSize == 4 * kIntSize) };
        let length = ZoneVector::<MaglevSafepointTableBuilder_EntryBuilder>::size(&raw const (*this).entries_) as i32;
        Assembler::dd(assembler, stack_slots as u32);
        Assembler::dd(assembler, length as u32);
        Assembler::dd(assembler, entry_configuration);
        Assembler::dd(assembler, (*this).num_tagged_slots_);
        let emit_bytes = MaglevSafepointTableBuilder_Emit_Lambda_238 { assembler };
        // Emit entries, sorted by pc offsets.
        for entry in rt::each(
            ZoneVector::<MaglevSafepointTableBuilder_EntryBuilder>::begin(&raw mut (*this).entries_),
            ZoneVector::<MaglevSafepointTableBuilder_EntryBuilder>::end(&raw mut (*this).entries_),
        ) {
            MaglevSafepointTableBuilder_Emit_Lambda_238::call(&raw const emit_bytes, (*entry).pc, pc_size);
            if has_deopt_data {
                // Add 1 so all values (including kNoDeoptIndex and kNoTrampolinePC) are
                // non-negative.
                const { assert!(MaglevSafepointEntry::kNoDeoptIndex == -1) };
                const { assert!(MaglevSafepointEntry::kNoTrampolinePC == -1) };
                MaglevSafepointTableBuilder_Emit_Lambda_238::call(
                    &raw const emit_bytes,
                    (*entry).deopt_index.wrapping_add(1),
                    deopt_index_size,
                );
                MaglevSafepointTableBuilder_Emit_Lambda_238::call(
                    &raw const emit_bytes,
                    (*entry).trampoline.wrapping_add(1),
                    pc_size,
                );
            }
            Assembler::db(assembler, (*entry).num_extra_spill_slots);
            MaglevSafepointTableBuilder_Emit_Lambda_238::call(
                &raw const emit_bytes,
                (*entry).tagged_register_indexes as i32,
                register_indexes_size,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointTableBuilder_Emit_Lambda_194 {
    pub _empty: u8,
}

impl MaglevSafepointTableBuilder_Emit_Lambda_194 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: i32) -> i32 {
        if value == 0 {
            return 0;
        }
        if value <= 0xff {
            return 1;
        }
        if value <= 0xffff {
            return 2;
        }
        if value <= 0xffffff {
            return 3;
        }
        4
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointTableBuilder_Emit_Lambda_238 {
    pub assembler: *mut Assembler,
}

impl MaglevSafepointTableBuilder_Emit_Lambda_238 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut value: i32, mut bytes: i32) {
        while bytes > 0 {
            Assembler::db((*this).assembler, value as u8);
            bytes = bytes.wrapping_sub(1);
            value >>= 8;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointEntry {
    pub base: SafepointEntryBase,
    pub num_tagged_slots_: u32,
    pub num_extra_spill_slots_: u8,
    pub tagged_register_indexes_: u32,
}

impl MaglevSafepointEntry {
    pub const kNoDeoptIndex: i32 = -1;

    pub const kNoTrampolinePC: i32 = -1;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: SafepointEntryBase::new(),
            num_tagged_slots_: 0,
            num_extra_spill_slots_: 0,
            tagged_register_indexes_: 0,
        }
    }

    #[inline]
    pub unsafe fn new_i32(
        pc: i32,
        deopt_index: i32,
        num_tagged_slots: u32,
        num_extra_spill_slots: u8,
        tagged_register_indexes: u32,
        trampoline_pc: i32,
    ) -> Self {
        Self {
            base: SafepointEntryBase::new_i32(pc, deopt_index, trampoline_pc),
            num_tagged_slots_: num_tagged_slots,
            num_extra_spill_slots_: num_extra_spill_slots,
            tagged_register_indexes_: tagged_register_indexes,
        }
    }

    #[inline]
    pub unsafe fn num_tagged_slots(this: *const Self) -> u32 { (*this).num_tagged_slots_ }

    #[inline]
    pub unsafe fn num_extra_spill_slots(this: *const Self) -> u8 { (*this).num_extra_spill_slots_ }

    #[inline]
    pub unsafe fn tagged_register_indexes(this: *const Self) -> u32 { (*this).tagged_register_indexes_ }
}

/// A wrapper class for accessing the safepoint table embedded into the
/// InstructionStream object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointTable {
    pub instruction_start_: usize,
    /// Safepoint table layout.
    pub safepoint_table_address_: usize,
    pub stack_slots_: u32,
    pub length_: i32,
    pub entry_configuration_: u32,
    pub num_tagged_slots_: u32,
}
const _: () = assert!(MaglevSafepointTable::kStackSlotsOffset == kSafepointTableStackSlotsOffset);

impl MaglevSafepointTable {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }

    #[inline]
    pub unsafe fn byte_size(this: *const Self) -> i32 {
        Self::kHeaderSize.wrapping_add((*this).length_.wrapping_mul(Self::entry_size(this)))
    }

    /// Read only the PC offset from entry |index|, without decoding the rest.
    #[inline]
    pub unsafe fn GetEntryPc(this: *const Self, index: i32) -> i32 {
        let mut entry_ptr = (*this)
            .safepoint_table_address_
            .wrapping_add(Self::kHeaderSize as usize)
            .wrapping_add(index.wrapping_mul(Self::entry_size(this)) as usize);
        Self::read_bytes(&raw mut entry_ptr, Self::pc_size(this))
    }

    /// Read only the trampoline PC from entry |index|.  Requires has_deopt_data().
    #[inline]
    pub unsafe fn GetEntryTrampolinePc(this: *const Self, index: i32) -> i32 {
        let mut entry_ptr = (*this)
            .safepoint_table_address_
            .wrapping_add(Self::kHeaderSize as usize)
            .wrapping_add(index.wrapping_mul(Self::entry_size(this)) as usize)
            .wrapping_add(Self::pc_size(this) as usize)
            .wrapping_add(Self::deopt_index_size(this) as usize);
        let trampoline_pc = Self::read_bytes(&raw mut entry_ptr, Self::pc_size(this)).wrapping_sub(1);
        trampoline_pc
    }

    #[inline]
    pub unsafe fn GetEntry(this: *const Self, index: i32) -> MaglevSafepointEntry {
        let mut entry_ptr = (*this)
            .safepoint_table_address_
            .wrapping_add(Self::kHeaderSize as usize)
            .wrapping_add(index.wrapping_mul(Self::entry_size(this)) as usize);
        let pc = Self::read_bytes(&raw mut entry_ptr, Self::pc_size(this));
        let mut deopt_index = MaglevSafepointEntry::kNoDeoptIndex;
        let mut trampoline_pc = MaglevSafepointEntry::kNoTrampolinePC;
        if Self::has_deopt_data(this) {
            const { assert!(MaglevSafepointEntry::kNoDeoptIndex == -1) };
            const { assert!(MaglevSafepointEntry::kNoTrampolinePC == -1) };
            // `-1` to restore the original value, see also
            // MaglevSafepointTableBuilder::Emit.
            deopt_index = Self::read_bytes(&raw mut entry_ptr, Self::deopt_index_size(this)).wrapping_sub(1);
            trampoline_pc = Self::read_bytes(&raw mut entry_ptr, Self::pc_size(this)).wrapping_sub(1);
        }
        let num_extra_spill_slots = Self::read_byte(&raw mut entry_ptr);
        let tagged_register_indexes = Self::read_bytes(&raw mut entry_ptr, Self::register_indexes_size(this));
        MaglevSafepointEntry::new_i32(
            pc,
            deopt_index,
            (*this).num_tagged_slots_,
            num_extra_spill_slots,
            tagged_register_indexes as u32,
            trampoline_pc,
        )
    }
}

pub type MaglevSafepointTable_Enum = i32;
impl MaglevSafepointTable {
    pub const FIELD_LIST_StartOffset: MaglevSafepointTable_Enum = 0 - 1;
    pub const kStackSlotsOffset: MaglevSafepointTable_Enum = 0;
    pub const kStackSlotsOffsetEnd: MaglevSafepointTable_Enum =
        (Self::kStackSlotsOffset as usize + size_of::<u32>() - 1) as i32;
    pub const kLengthOffset: MaglevSafepointTable_Enum = Self::kStackSlotsOffsetEnd + 1;
    pub const kLengthOffsetEnd: MaglevSafepointTable_Enum =
        (Self::kLengthOffset as usize + kIntSize as usize - 1) as i32;
    pub const kEntryConfigurationOffset: MaglevSafepointTable_Enum = Self::kLengthOffsetEnd + 1;
    pub const kEntryConfigurationOffsetEnd: MaglevSafepointTable_Enum =
        (Self::kEntryConfigurationOffset as usize + kUInt32Size as usize - 1) as i32;
    pub const kNumTaggedSlotsOffset: MaglevSafepointTable_Enum = Self::kEntryConfigurationOffsetEnd + 1;
    pub const kNumTaggedSlotsOffsetEnd: MaglevSafepointTable_Enum =
        (Self::kNumTaggedSlotsOffset as usize + kUInt32Size as usize - 1) as i32;
    pub const kHeaderSize: MaglevSafepointTable_Enum = Self::kNumTaggedSlotsOffsetEnd + 1;
    pub const kHeaderSizeEnd: MaglevSafepointTable_Enum = (Self::kHeaderSize as usize + 0 - 1) as i32;

    #[inline]
    pub unsafe fn entry_size(this: *const Self) -> i32 {
        let deopt_data_size: i32 =
            if Self::has_deopt_data(this) { Self::pc_size(this).wrapping_add(Self::deopt_index_size(this)) } else { 0 };
        let num_pushed_registers_size: i32 = 1;
        Self::pc_size(this)
            .wrapping_add(deopt_data_size)
            .wrapping_add(num_pushed_registers_size)
            .wrapping_add(Self::register_indexes_size(this))
    }

    #[inline]
    pub unsafe fn has_deopt_data(this: *const Self) -> bool {
        BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>(
            (*this).entry_configuration_,
        )
    }

    #[inline]
    pub unsafe fn pc_size(this: *const Self) -> i32 {
        BitField_i32_4_3::base_decode_u32_94e85::<{ BitField_i32_4_3::base_kMask_f0c0c }, { base_kShift_148a0 }>(
            (*this).entry_configuration_,
        )
    }

    #[inline]
    pub unsafe fn deopt_index_size(this: *const Self) -> i32 {
        BitField_i32_7_3::base_decode_u32_94e85::<{ BitField_i32_7_3::base_kMask_b12ae }, { base_kShift_0b8df }>(
            (*this).entry_configuration_,
        )
    }

    #[inline]
    pub unsafe fn register_indexes_size(this: *const Self) -> i32 {
        BitField_i32_1_3::base_decode_u32_94e85::<{ BitField_i32_1_3::base_kMask_04301 }, { base_kShift_41d33 }>(
            (*this).entry_configuration_,
        )
    }

    #[inline]
    pub unsafe fn read_bytes(ptr: *mut usize, bytes: i32) -> i32 {
        let mut result: u32 = 0;
        for b in 0..bytes {
            result |= (Self::read_byte(ptr) as u32).wrapping_shl(8i32.wrapping_mul(b) as u32);
        }
        result as i32
    }

    #[inline]
    pub unsafe fn read_byte(ptr: *mut usize) -> u8 {
        let result = *(*ptr as *mut u8);
        *ptr = (*ptr).wrapping_add(1);
        result
    }

    /// Binary search for an exact pc offset match.  Returns the index of the
    /// matching entry, or -1 if not found.
    #[inline(always)]
    pub unsafe fn BinarySearchPc(this: *const Self, pc_offset: i32) -> i32 {
        let mut lo: i32 = 0;
        let mut hi = (*this).length_;
        while lo < hi {
            let mid = lo.wrapping_add(hi.wrapping_sub(lo) / 2);
            let mid_pc = Self::GetEntryPc(this, mid);
            if mid_pc < pc_offset {
                lo = mid.wrapping_add(1);
            } else if mid_pc > pc_offset {
                hi = mid;
            } else {
                return mid;
            }
        }
        -1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointTableBuilder {
    pub base: SafepointTableBuilderBase,
    pub num_tagged_slots_: u32,
    pub entries_: ZoneVector<MaglevSafepointTableBuilder_EntryBuilder>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointTableBuilder_EntryBuilder {
    pub pc: i32,
    pub deopt_index: i32,
    pub trampoline: i32,
    pub num_extra_spill_slots: u8,
    pub tagged_register_indexes: u32,
}

impl MaglevSafepointTableBuilder_EntryBuilder {
    #[inline]
    pub unsafe fn new(pc: i32) -> Self {
        Self {
            pc,
            deopt_index: MaglevSafepointEntry::kNoDeoptIndex,
            trampoline: MaglevSafepointEntry::kNoTrampolinePC,
            num_extra_spill_slots: 0,
            tagged_register_indexes: 0,
        }
    }
}

impl MaglevSafepointTableBuilder {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, num_tagged_slots: u32) -> Self {
        Self {
            base: SafepointTableBuilderBase::new(),
            num_tagged_slots_: num_tagged_slots,
            entries_: ZoneVector::<MaglevSafepointTableBuilder_EntryBuilder>::new(zone),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointTableBuilder_Safepoint {
    pub entry_: MaglevSafepointTableBuilder_EntryBuilder,
    pub table_: *mut MaglevSafepointTableBuilder,
}

impl rt::Destroy for MaglevSafepointTableBuilder_Safepoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevSafepointTableBuilder_Safepoint) {
        MaglevSafepointTableBuilder_Safepoint::dtor(this)
    }
}

impl MaglevSafepointTableBuilder_Safepoint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneVector::<MaglevSafepointTableBuilder_EntryBuilder>::internal_push_back_T_8c5cf(
            &raw mut (*(*this).table_).entries_,
            &raw const (*this).entry_,
        );
    }

    #[inline]
    pub unsafe fn DefineTaggedRegister(this: *mut Self, reg_code: i32) {
        (*this).entry_.tagged_register_indexes |= 1u32.wrapping_shl(reg_code as u32);
    }

    #[inline]
    pub unsafe fn SetNumExtraSpillSlots(this: *mut Self, num_slots: u8) {
        (*this).entry_.num_extra_spill_slots = num_slots;
    }

    #[inline]
    pub unsafe fn new(pc: i32, table: *mut MaglevSafepointTableBuilder) -> Self {
        Self { entry_: MaglevSafepointTableBuilder_EntryBuilder::new(pc), table_: table }
    }
}
