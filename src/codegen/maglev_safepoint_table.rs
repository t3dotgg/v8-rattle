// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/maglev-safepoint-table.cc, src/codegen/maglev-safepoint-table.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_771_VALUE, source_location};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_7, BitFieldBool0U32, BitFieldI32_1_3,
    BitFieldI32_4_3, BitFieldI32_7,
};
use crate::src::base::bits::count_leading_zeros32;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::memory::memory;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::safepoint_table_base::{
    SAFEPOINT_TABLE_STACK_SLOTS_OFFSET, SafepointEntryBase, SafepointTableBuilderBase,
};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{INT_SIZE, UINT32_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::Tagged;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointEntry {
    pub base: SafepointEntryBase,
    pub num_tagged_slots: u32,
    pub num_extra_spill_slots: u8,
    pub tagged_register_indexes: u32,
}

impl MaglevSafepointEntry {
    pub const NO_DEOPT_INDEX: i32 = -1;

    pub const NO_TRAMPOLINE_PC: i32 = -1;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: SafepointEntryBase::new(),
            num_tagged_slots: 0,
            num_extra_spill_slots: 0,
            tagged_register_indexes: 0,
        }
    }

    #[inline]
    pub unsafe fn with_pc(
        pc: i32,
        deopt_index: i32,
        num_tagged_slots: u32,
        num_extra_spill_slots: u8,
        tagged_register_indexes: u32,
        trampoline_pc: i32,
    ) -> Self {
        Self {
            base: SafepointEntryBase::with_pc(pc, deopt_index, trampoline_pc),
            num_tagged_slots,
            num_extra_spill_slots,
            tagged_register_indexes,
        }
    }

    #[inline]
    pub unsafe fn num_tagged_slots(this: *const Self) -> u32 { (*this).num_tagged_slots }

    #[inline]
    pub unsafe fn num_extra_spill_slots(this: *const Self) -> u8 { (*this).num_extra_spill_slots }

    #[inline]
    pub unsafe fn tagged_register_indexes(this: *const Self) -> u32 { (*this).tagged_register_indexes }
}

/// A wrapper class for accessing the safepoint table embedded into the
/// InstructionStream object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointTable {
    pub instruction_start: usize,
    /// Safepoint table layout.
    pub safepoint_table_address: usize,
    pub stack_slots: u32,
    pub length: i32,
    pub entry_configuration: u32,
    pub num_tagged_slots: u32,
}
const _: () = assert!(MaglevSafepointTable::STACK_SLOTS_OFFSET == SAFEPOINT_TABLE_STACK_SLOTS_OFFSET);

pub type MaglevSafepointTableEnum = i32;
impl MaglevSafepointTable {
    pub const FIELD_LIST_START_OFFSET: MaglevSafepointTableEnum = 0 - 1;
    pub const STACK_SLOTS_OFFSET: MaglevSafepointTableEnum = 0;
    pub const STACK_SLOTS_OFFSET_END: MaglevSafepointTableEnum =
        Self::STACK_SLOTS_OFFSET.wrapping_add(size_of::<u32>() as i32).wrapping_sub(1);
    pub const LENGTH_OFFSET: MaglevSafepointTableEnum = Self::STACK_SLOTS_OFFSET_END + 1;
    pub const LENGTH_OFFSET_END: MaglevSafepointTableEnum = Self::LENGTH_OFFSET.wrapping_add(INT_SIZE).wrapping_sub(1);
    pub const ENTRY_CONFIGURATION_OFFSET: MaglevSafepointTableEnum = Self::LENGTH_OFFSET_END + 1;
    pub const ENTRY_CONFIGURATION_OFFSET_END: MaglevSafepointTableEnum =
        Self::ENTRY_CONFIGURATION_OFFSET.wrapping_add(UINT32_SIZE).wrapping_sub(1);
    pub const NUM_TAGGED_SLOTS_OFFSET: MaglevSafepointTableEnum = Self::ENTRY_CONFIGURATION_OFFSET_END + 1;
    pub const NUM_TAGGED_SLOTS_OFFSET_END: MaglevSafepointTableEnum =
        Self::NUM_TAGGED_SLOTS_OFFSET.wrapping_add(UINT32_SIZE).wrapping_sub(1);
    pub const HEADER_SIZE: MaglevSafepointTableEnum = Self::NUM_TAGGED_SLOTS_OFFSET_END + 1;
    pub const HEADER_SIZE_END: MaglevSafepointTableEnum = Self::HEADER_SIZE.wrapping_add(0).wrapping_sub(1);

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length }

    #[inline]
    pub unsafe fn byte_size(this: *const Self) -> i32 {
        Self::HEADER_SIZE.wrapping_add((*this).length.wrapping_mul(Self::entry_size(this)))
    }

    /// Read only the PC offset from entry |index|, without decoding the rest.
    #[inline]
    pub unsafe fn get_entry_pc(this: *const Self, index: i32) -> i32 {
        let mut entry_ptr = (*this)
            .safepoint_table_address
            .wrapping_add(Self::HEADER_SIZE as usize)
            .wrapping_add(index.wrapping_mul(Self::entry_size(this)) as usize);
        Self::read_bytes(&raw mut entry_ptr, Self::pc_size(this))
    }

    /// Read only the trampoline PC from entry |index|.  Requires has_deopt_data().
    #[inline]
    pub unsafe fn get_entry_trampoline_pc(this: *const Self, index: i32) -> i32 {
        let mut entry_ptr = (*this)
            .safepoint_table_address
            .wrapping_add(Self::HEADER_SIZE as usize)
            .wrapping_add(index.wrapping_mul(Self::entry_size(this)) as usize)
            .wrapping_add(Self::pc_size(this) as usize)
            .wrapping_add(Self::deopt_index_size(this) as usize);
        let trampoline_pc = Self::read_bytes(&raw mut entry_ptr, Self::pc_size(this)).wrapping_sub(1);
        trampoline_pc
    }

    #[inline]
    pub unsafe fn get_entry(this: *const Self, index: i32) -> MaglevSafepointEntry {
        let mut entry_ptr = (*this)
            .safepoint_table_address
            .wrapping_add(Self::HEADER_SIZE as usize)
            .wrapping_add(index.wrapping_mul(Self::entry_size(this)) as usize);
        let pc = Self::read_bytes(&raw mut entry_ptr, Self::pc_size(this));
        let mut deopt_index = MaglevSafepointEntry::NO_DEOPT_INDEX;
        let mut trampoline_pc = MaglevSafepointEntry::NO_TRAMPOLINE_PC;
        if Self::has_deopt_data(this) {
            const { assert!(MaglevSafepointEntry::NO_DEOPT_INDEX == -1) };
            const { assert!(MaglevSafepointEntry::NO_TRAMPOLINE_PC == -1) };
            // `-1` to restore the original value, see also
            // MaglevSafepointTableBuilder::Emit.
            deopt_index = Self::read_bytes(&raw mut entry_ptr, Self::deopt_index_size(this)).wrapping_sub(1);
            trampoline_pc = Self::read_bytes(&raw mut entry_ptr, Self::pc_size(this)).wrapping_sub(1);
        }
        let num_extra_spill_slots = Self::read_byte(&raw mut entry_ptr);
        let tagged_register_indexes = Self::read_bytes(&raw mut entry_ptr, Self::register_indexes_size(this));
        MaglevSafepointEntry::with_pc(
            pc,
            deopt_index,
            (*this).num_tagged_slots,
            num_extra_spill_slots,
            tagged_register_indexes as u32,
            trampoline_pc,
        )
    }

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
        BitFieldBool0U32::decode::<{ BitFieldBool0U32::MASK_BOOL }>((*this).entry_configuration)
    }

    #[inline]
    pub unsafe fn pc_size(this: *const Self) -> i32 {
        BitFieldI32_4_3::decode_u32::<{ BitFieldI32_4_3::MASK_I32 }, { BIT_FIELD_SHIFT_4 }>((*this).entry_configuration)
    }

    #[inline]
    pub unsafe fn deopt_index_size(this: *const Self) -> i32 {
        BitFieldI32_7::decode_u32::<{ BitFieldI32_7::MASK_I32 }, { BIT_FIELD_SHIFT_7 }>((*this).entry_configuration)
    }

    #[inline]
    pub unsafe fn register_indexes_size(this: *const Self) -> i32 {
        BitFieldI32_1_3::decode_u32::<{ BitFieldI32_1_3::MASK_I32 }, { BIT_FIELD_SHIFT_1 }>((*this).entry_configuration)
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
    pub unsafe fn binary_search_pc(this: *const Self, pc_offset: i32) -> i32 {
        let mut lo: i32 = 0;
        let mut hi = (*this).length;
        while lo < hi {
            let mid = lo.wrapping_add(hi.wrapping_sub(lo) / 2);
            let mid_pc = Self::get_entry_pc(this, mid);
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
    pub num_tagged_slots: u32,
    pub entries: ZoneVector<MaglevSafepointTableBuilderEntryBuilder>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointTableBuilderEntryBuilder {
    pub pc: i32,
    pub deopt_index: i32,
    pub trampoline: i32,
    pub num_extra_spill_slots: u8,
    pub tagged_register_indexes: u32,
}

impl MaglevSafepointTableBuilderEntryBuilder {
    #[inline]
    pub unsafe fn new(pc: i32) -> Self {
        Self {
            pc,
            deopt_index: MaglevSafepointEntry::NO_DEOPT_INDEX,
            trampoline: MaglevSafepointEntry::NO_TRAMPOLINE_PC,
            num_extra_spill_slots: 0,
            tagged_register_indexes: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointTableBuilderSafepoint {
    pub entry: MaglevSafepointTableBuilderEntryBuilder,
    pub table: *mut MaglevSafepointTableBuilder,
}

impl MaglevSafepointTableBuilderSafepoint {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneVector::<MaglevSafepointTableBuilderEntryBuilder>::push_back(
            &raw mut (*(*this).table).entries,
            &raw const (*this).entry,
        );
    }

    #[inline]
    pub unsafe fn define_tagged_register(this: *mut Self, reg_code: i32) {
        (*this).entry.tagged_register_indexes |= 1u32.wrapping_shl(reg_code as u32);
    }

    #[inline]
    pub unsafe fn set_num_extra_spill_slots(this: *mut Self, num_slots: u8) {
        (*this).entry.num_extra_spill_slots = num_slots;
    }

    #[inline]
    pub unsafe fn new(pc: i32, table: *mut MaglevSafepointTableBuilder) -> Self {
        Self { entry: MaglevSafepointTableBuilderEntryBuilder::new(pc), table }
    }
}

impl rt::Destroy for MaglevSafepointTableBuilderSafepoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevSafepointTableBuilderSafepoint) {
        MaglevSafepointTableBuilderSafepoint::destroy(this)
    }
}

impl MaglevSafepointTableBuilder {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, num_tagged_slots: u32) -> Self {
        Self {
            base: SafepointTableBuilderBase::new(),
            num_tagged_slots,
            entries: ZoneVector::<MaglevSafepointTableBuilderEntryBuilder>::new(zone),
        }
    }
}

impl MaglevSafepointTable {
    /// The isolate and pc arguments are used for figuring out whether pc
    /// belongs to the embedded or un-embedded code blob.
    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate, pc: usize, code: Tagged<Code>) {
        Self::construct(
            this,
            Code::instruction_start_with_isolate(code.arrow(), isolate, pc),
            Code::safepoint_table_address(code.arrow()),
        );
    }

    pub unsafe fn construct_with_isolate_gc_safe_code(
        this: *mut Self,
        isolate: *mut Isolate,
        pc: usize,
        code: Tagged<GcSafeCode>,
    ) {
        Self::construct(
            this,
            GcSafeCode::instruction_start_with_isolate(code.arrow(), isolate, pc),
            GcSafeCode::safepoint_table_address(code.arrow()),
        );
    }

    pub unsafe fn construct(this: *mut Self, instruction_start: usize, safepoint_table_address: usize) {
        (*this).instruction_start = instruction_start;
        (*this).safepoint_table_address = safepoint_table_address;
        (*this).stack_slots = *memory::<u32>(safepoint_table_address + Self::STACK_SLOTS_OFFSET as usize);
        (*this).length = *memory::<i32>(safepoint_table_address.wrapping_add(Self::LENGTH_OFFSET as usize));
        (*this).entry_configuration =
            *memory::<u32>(safepoint_table_address.wrapping_add(Self::ENTRY_CONFIGURATION_OFFSET as usize));
        (*this).num_tagged_slots =
            *memory::<u32>(safepoint_table_address.wrapping_add(Self::NUM_TAGGED_SLOTS_OFFSET as usize));
    }

    pub unsafe fn find_return_pc(this: *mut Self, pc_offset: i32) -> i32 {
        let index = Self::binary_search_pc(this, pc_offset);
        if index != -1 {
            return Self::get_entry_pc(this, index);
        }
        // Fall back to trampoline scan.
        let mut i: i32 = 0;
        while i < Self::length(this) {
            let entry = Self::get_entry(this, i);
            if entry.base.trampoline_pc() == pc_offset {
                return entry.base.pc();
            }
            i += 1;
        }
        unreachable!()
    }

    /// Returns the entry for the given pc.
    pub unsafe fn find_entry(this: *const Self, pc: usize) -> MaglevSafepointEntry {
        let pc_offset = pc.wrapping_sub((*this).instruction_start) as i32;
        // Trampoline PCs are larger than all entry PCs, so we can distinguish them
        // with a single comparison against the last entry.
        let is_trampoline = Self::has_deopt_data(this)
            && (*this).length > 0
            && pc_offset > Self::get_entry_pc(this, (*this).length.wrapping_sub(1));
        if is_trampoline {
            // Linear scan over just the trampoline PC field (cheap — avoids decoding
            // full entries).  Trampolines are sorted, so we can break early.
            for i in 0..(*this).length {
                let trampoline = Self::get_entry_trampoline_pc(this, i);
                if trampoline == pc_offset {
                    return Self::get_entry(this, i);
                }
                if trampoline > pc_offset {
                    break;
                }
            }
        } else {
            // Binary search for an exact pc match.  Entries are sorted by PC offset.
            let index = Self::binary_search_pc(this, pc_offset);
            if index != -1 {
                return Self::get_entry(this, index);
            }
        }
        // Return a default entry which has no deopt data and no pushed registers.
        // This allows us to elide emitting entries for trivial calls.
        let deopt_index = MaglevSafepointEntry::NO_DEOPT_INDEX;
        let trampoline_pc = MaglevSafepointEntry::NO_TRAMPOLINE_PC;
        let num_extra_spill_slots: u8 = 0;
        let tagged_register_indexes: i32 = 0;
        MaglevSafepointEntry::with_pc(
            pc_offset,
            deopt_index,
            (*this).num_tagged_slots,
            num_extra_spill_slots,
            tagged_register_indexes as u32,
            trampoline_pc,
        )
    }

    pub unsafe fn find_entry_isolate(
        isolate: *mut Isolate,
        code: Tagged<GcSafeCode>,
        pc: usize,
    ) -> MaglevSafepointEntry {
        rt::local!(table = Self::construct_with_isolate_gc_safe_code(isolate, pc, code));
        Self::find_entry(table, pc)
    }

    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        print_str(
            basic_ostream::shl_u32(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    basic_ostream::shl_u32(
                                        print_str(os, c"Safepoints (stack slots = ".as_ptr()),
                                        (*this).stack_slots,
                                    ),
                                    c", entries = ".as_ptr(),
                                ),
                                (*this).length,
                            ),
                            c", byte size = ".as_ptr(),
                        ),
                        Self::byte_size(this),
                    ),
                    c", tagged slots = ".as_ptr(),
                ),
                (*this).num_tagged_slots,
            ),
            c")\n".as_ptr(),
        );
        for index in 0..(*this).length {
            let entry = Self::get_entry(this, index);
            basic_ostream::shl_2(
                basic_ostream::shl_i32(
                    basic_ostream::shl_2(
                        print___iom_t6(
                            print_str(
                                basic_ostream::shl_void(
                                    os,
                                    (*this).instruction_start.wrapping_add(entry.base.pc() as usize)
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
            basic_ostream::shl_i32(
                print_str(os, c"  num extra spill slots: ".as_ptr()),
                MaglevSafepointEntry::num_extra_spill_slots(&raw const entry) as i32,
            );
            if MaglevSafepointEntry::tagged_register_indexes(&raw const entry) != 0 {
                print_str(os, c"  registers: ".as_ptr());
                let register_bits = MaglevSafepointEntry::tagged_register_indexes(&raw const entry);
                let bits = 32u32.wrapping_sub(count_leading_zeros32(register_bits)) as i32;
                let mut j = bits.wrapping_sub(1);
                while j >= 0 {
                    basic_ostream::shl_u32(os, register_bits.wrapping_shr(j as u32) & 1);
                    j -= 1;
                }
            }
            if entry.base.has_deoptimization_index() {
                basic_ostream::shl_2(
                    basic_ostream::shl_i32(
                        basic_ostream::shl_2(
                            print___iom_t6(
                                print_str(
                                    basic_ostream::shl_i32(
                                        print___iom_t6(print_str(os, c"  deopt ".as_ptr()), setw(6)),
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
            print_str(os, c"\n".as_ptr());
        }
    }
}

impl MaglevSafepointTableBuilder {
    /// Define a new safepoint for the current position in the body.
    pub unsafe fn define_safepoint(
        ret: *mut MaglevSafepointTableBuilderSafepoint,
        this: *mut Self,
        assembler: *mut Assembler,
    ) {
        *ret = MaglevSafepointTableBuilderSafepoint::new(
            AssemblerBase::pc_offset_for_safepoint(assembler as *const AssemblerBase),
            this,
        );
    }

    /// Find the Deoptimization Info with pc offset {pc} and update its
    /// trampoline field. Calling this function ensures that the safepoint
    /// table contains the trampoline PC {trampoline} that replaced the
    /// return PC {pc} on the stack.
    pub unsafe fn update_deoptimization_info(
        this: *mut Self,
        pc: i32,
        trampoline: i32,
        start: i32,
        deopt_index: i32,
    ) -> i32 {
        let mut it = ZoneVector::<MaglevSafepointTableBuilderEntryBuilder>::begin(&raw mut (*this).entries)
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

    pub unsafe fn emit(this: *mut Self, assembler: *mut Assembler, stack_slots: i32) {
        // Make sure the safepoint table is properly aligned. Pad with nops.
        Assembler::align(assembler, InstructionStream::METADATA_ALIGNMENT);
        AssemblerBase::record_comment(
            assembler as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c";;; Maglev safepoint table.".as_ptr(),
                __size: 27,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_771_VALUE.p() }),
        );
        SafepointTableBuilderBase::set_safepoint_table_offset(
            this as *mut SafepointTableBuilderBase,
            AssemblerBase::pc_offset(assembler as *const AssemblerBase),
        );
        // Compute the required sizes of the fields.
        let mut used_register_indexes: i32 = 0;
        const { assert!(MaglevSafepointEntry::NO_TRAMPOLINE_PC == -1) };
        let mut max_pc = MaglevSafepointEntry::NO_TRAMPOLINE_PC;
        const { assert!(MaglevSafepointEntry::NO_DEOPT_INDEX == -1) };
        let mut max_deopt_index = MaglevSafepointEntry::NO_DEOPT_INDEX;
        for entry in rt::each(
            ZoneVector::<MaglevSafepointTableBuilderEntryBuilder>::begin(&raw mut (*this).entries),
            ZoneVector::<MaglevSafepointTableBuilderEntryBuilder>::end(&raw mut (*this).entries),
        ) {
            used_register_indexes |= (*entry).tagged_register_indexes as i32;
            max_pc = max_pc.max((*entry).pc.max((*entry).trampoline));
            max_deopt_index = max_deopt_index.max((*entry).deopt_index);
        }
        // Derive the bytes and bools for the entry configuration from the values.
        let value_to_bytes = MaglevSafepointTableBuilderEmitClosure { _empty: 0 };
        let has_deopt_data = max_deopt_index != -1;
        let register_indexes_size =
            MaglevSafepointTableBuilderEmitClosure::call(&raw const value_to_bytes, used_register_indexes);
        // Add 1 so all values (including NO_DEOPT_INDEX and NO_TRAMPOLINE_PC) are
        // non-negative.
        const { assert!(MaglevSafepointEntry::NO_DEOPT_INDEX == -1) };
        const { assert!(MaglevSafepointEntry::NO_TRAMPOLINE_PC == -1) };
        let pc_size = MaglevSafepointTableBuilderEmitClosure::call(&raw const value_to_bytes, max_pc.wrapping_add(1));
        let deopt_index_size =
            MaglevSafepointTableBuilderEmitClosure::call(&raw const value_to_bytes, max_deopt_index.wrapping_add(1));
        // Add a CHECK to ensure we never overflow the space in the bitfield, even for
        // huge functions which might not be covered by tests.
        check!(
            BitFieldI32_1_3::is_valid_i32::<{ BitFieldI32_1_3::MAX }>(register_indexes_size),
            c"MaglevSafepointTable::RegisterIndexesSizeField::is_valid( register_indexes_size)"
        );
        check!(
            BitFieldI32_4_3::is_valid_i32::<{ BitFieldI32_4_3::MAX }>(pc_size),
            c"MaglevSafepointTable::PcSizeField::is_valid(pc_size)"
        );
        check!(
            BitFieldI32_7::is_valid_i32::<{ BitFieldI32_7::MAX }>(deopt_index_size),
            c"MaglevSafepointTable::DeoptIndexSizeField::is_valid(deopt_index_size)"
        );
        let entry_configuration = BitFieldBool0U32::encode_bool::<{ BIT_FIELD_SHIFT_0 }>(has_deopt_data)
            | BitFieldI32_1_3::encode_i32::<{ BitFieldI32_1_3::MAX }, { BIT_FIELD_SHIFT_1 }>(register_indexes_size)
            | BitFieldI32_4_3::encode_i32::<{ BitFieldI32_4_3::MAX }, { BIT_FIELD_SHIFT_4 }>(pc_size)
            | BitFieldI32_7::encode_i32::<{ BitFieldI32_7::MAX }, { BIT_FIELD_SHIFT_7 }>(deopt_index_size);
        // Emit the table header.
        const { assert!(MaglevSafepointTable::STACK_SLOTS_OFFSET == 0 * INT_SIZE) };
        const { assert!(MaglevSafepointTable::LENGTH_OFFSET == 1 * INT_SIZE) };
        const { assert!(MaglevSafepointTable::ENTRY_CONFIGURATION_OFFSET == 2 * INT_SIZE) };
        const { assert!(MaglevSafepointTable::NUM_TAGGED_SLOTS_OFFSET == 3 * INT_SIZE) };
        const { assert!(MaglevSafepointTable::HEADER_SIZE == 4 * INT_SIZE) };
        let length = ZoneVector::<MaglevSafepointTableBuilderEntryBuilder>::size(&raw const (*this).entries) as i32;
        Assembler::dd(assembler, stack_slots as u32);
        Assembler::dd(assembler, length as u32);
        Assembler::dd(assembler, entry_configuration);
        Assembler::dd(assembler, (*this).num_tagged_slots);
        let emit_bytes = MaglevSafepointTableBuilderEmitClosure_2 { assembler };
        // Emit entries, sorted by pc offsets.
        for entry in rt::each(
            ZoneVector::<MaglevSafepointTableBuilderEntryBuilder>::begin(&raw mut (*this).entries),
            ZoneVector::<MaglevSafepointTableBuilderEntryBuilder>::end(&raw mut (*this).entries),
        ) {
            MaglevSafepointTableBuilderEmitClosure_2::call(&raw const emit_bytes, (*entry).pc, pc_size);
            if has_deopt_data {
                // Add 1 so all values (including NO_DEOPT_INDEX and NO_TRAMPOLINE_PC) are
                // non-negative.
                const { assert!(MaglevSafepointEntry::NO_DEOPT_INDEX == -1) };
                const { assert!(MaglevSafepointEntry::NO_TRAMPOLINE_PC == -1) };
                MaglevSafepointTableBuilderEmitClosure_2::call(
                    &raw const emit_bytes,
                    (*entry).deopt_index.wrapping_add(1),
                    deopt_index_size,
                );
                MaglevSafepointTableBuilderEmitClosure_2::call(
                    &raw const emit_bytes,
                    (*entry).trampoline.wrapping_add(1),
                    pc_size,
                );
            }
            Assembler::db(assembler, (*entry).num_extra_spill_slots);
            MaglevSafepointTableBuilderEmitClosure_2::call(
                &raw const emit_bytes,
                (*entry).tagged_register_indexes as i32,
                register_indexes_size,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointTableBuilderEmitClosure {
    pub _empty: u8,
}

impl MaglevSafepointTableBuilderEmitClosure {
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
pub struct MaglevSafepointTableBuilderEmitClosure_2 {
    pub assembler: *mut Assembler,
}

impl MaglevSafepointTableBuilderEmitClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut value: i32, mut bytes: i32) {
        while bytes > 0 {
            Assembler::db((*this).assembler, value as u8);
            bytes -= 1;
            value >>= 8;
        }
    }
}
