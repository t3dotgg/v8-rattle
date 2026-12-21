// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/maglev-safepoint-table.cc, src/codegen/maglev-safepoint-table.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_5_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_7, BitField};
use crate::src::base::bits::count_leading_zeros32;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::memory::memory;
use crate::src::codegen::reloc_info::RelocInfoMode;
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
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::BITS_PER_BYTE};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSafepointEntry {
    pub base: SafepointEntryBase,
    pub num_tagged_slots: u32,
    pub num_extra_spill_slots: u8,
    pub tagged_register_indexes: u32,
}

rt::derives!(MaglevSafepointEntry, base: SafepointEntryBase);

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
    // DCHECK(is_initialized());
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
    pub unsafe fn num_tagged_slots(&self) -> u32 { self.num_tagged_slots }

    #[inline]
    pub unsafe fn num_extra_spill_slots(&self) -> u8 { self.num_extra_spill_slots }

    #[inline]
    pub unsafe fn tagged_register_indexes(&self) -> u32 { self.tagged_register_indexes }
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
    pub unsafe fn length(&self) -> i32 { self.length }

    #[inline]
    pub unsafe fn byte_size(&self) -> i32 {
        Self::HEADER_SIZE.wrapping_add(self.length.wrapping_mul(self.entry_size()))
    }

    /// Read only the PC offset from entry |index|, without decoding the rest.
    #[inline]
    pub unsafe fn get_entry_pc(&self, index: i32) -> i32 {
        rt::dcheck!(self.length > index);
        let mut entry_ptr = self
            .safepoint_table_address
            .wrapping_add(Self::HEADER_SIZE as usize)
            .wrapping_add(index.wrapping_mul(self.entry_size()) as usize);
        Self::read_bytes(entry_ptr.p(), self.pc_size())
    }

    /// Read only the trampoline PC from entry |index|.  Requires has_deopt_data().
    #[inline]
    pub unsafe fn get_entry_trampoline_pc(&self, index: i32) -> i32 {
        rt::dcheck!(self.has_deopt_data());
        rt::dcheck!(self.length > index);
        let mut entry_ptr = self
            .safepoint_table_address
            .wrapping_add(Self::HEADER_SIZE as usize)
            .wrapping_add(index.wrapping_mul(self.entry_size()) as usize)
            .wrapping_add(self.pc_size() as usize)
            .wrapping_add(self.deopt_index_size() as usize);
        let trampoline_pc = Self::read_bytes(entry_ptr.p(), self.pc_size()).wrapping_sub(1);
        rt::dcheck!(trampoline_pc >= 0 || trampoline_pc == MaglevSafepointEntry::NO_TRAMPOLINE_PC);
        trampoline_pc
    }

    #[inline]
    pub unsafe fn get_entry(&self, index: i32) -> MaglevSafepointEntry {
        rt::dcheck!(self.length > index);
        let mut entry_ptr = self
            .safepoint_table_address
            .wrapping_add(Self::HEADER_SIZE as usize)
            .wrapping_add(index.wrapping_mul(self.entry_size()) as usize);
        let pc = Self::read_bytes(entry_ptr.p(), self.pc_size());
        let mut deopt_index = MaglevSafepointEntry::NO_DEOPT_INDEX;
        let mut trampoline_pc = MaglevSafepointEntry::NO_TRAMPOLINE_PC;
        if self.has_deopt_data() {
            const { assert!(MaglevSafepointEntry::NO_DEOPT_INDEX == -1) };
            const { assert!(MaglevSafepointEntry::NO_TRAMPOLINE_PC == -1) };
            // `-1` to restore the original value, see also
            // MaglevSafepointTableBuilder::Emit.
            deopt_index = Self::read_bytes(entry_ptr.p(), self.deopt_index_size()).wrapping_sub(1);
            trampoline_pc = Self::read_bytes(entry_ptr.p(), self.pc_size()).wrapping_sub(1);
            rt::dcheck!(deopt_index >= 0 || deopt_index == MaglevSafepointEntry::NO_DEOPT_INDEX);
            rt::dcheck!(trampoline_pc >= 0 || trampoline_pc == MaglevSafepointEntry::NO_TRAMPOLINE_PC);
        }
        let num_extra_spill_slots = Self::read_byte(entry_ptr.p());
        let tagged_register_indexes = Self::read_bytes(entry_ptr.p(), self.register_indexes_size());
        MaglevSafepointEntry::with_pc(
            pc,
            deopt_index,
            self.num_tagged_slots,
            num_extra_spill_slots,
            tagged_register_indexes as u32,
            trampoline_pc,
        )
    }

    #[inline]
    pub unsafe fn entry_size(&self) -> i32 {
        let deopt_data_size: i32 =
            if self.has_deopt_data() { self.pc_size().wrapping_add(self.deopt_index_size()) } else { 0 };
        let num_pushed_registers_size: i32 = 1;
        self.pc_size()
            .wrapping_add(deopt_data_size)
            .wrapping_add(num_pushed_registers_size)
            .wrapping_add(self.register_indexes_size())
    }

    #[inline]
    pub unsafe fn has_deopt_data(&self) -> bool {
        <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(self.entry_configuration)
    }

    #[inline]
    pub unsafe fn pc_size(&self) -> i32 {
        <BitField<i32, 4, 3>>::decode::<{ <BitField<i32, 4, 3>>::MASK_I32 }, { BIT_FIELD_SHIFT_4 }>(
            self.entry_configuration,
        )
    }

    #[inline]
    pub unsafe fn deopt_index_size(&self) -> i32 {
        <BitField<i32, 7, 3>>::decode::<{ <BitField<i32, 7, 3>>::MASK_I32 }, { BIT_FIELD_SHIFT_7 }>(
            self.entry_configuration,
        )
    }

    #[inline]
    pub unsafe fn register_indexes_size(&self) -> i32 {
        <BitField<i32, 1, 3>>::decode::<{ <BitField<i32, 1, 3>>::MASK_I32 }, { BIT_FIELD_SHIFT_1 }>(
            self.entry_configuration,
        )
    }

    #[inline]
    pub unsafe fn read_bytes(ptr: Ptr<usize>, bytes: i32) -> i32 {
        let mut result: u32 = 0;
        for b in 0..bytes {
            result |= (Self::read_byte(ptr) as u32).wrapping_shl(8i32.wrapping_mul(b) as u32);
        }
        result as i32
    }

    #[inline]
    pub unsafe fn read_byte(ptr: Ptr<usize>) -> u8 {
        let result = *Ptr::new(*ptr as *mut u8);
        *ptr.m() = (*ptr).wrapping_add(1);
        result
    }

    /// Binary search for an exact pc offset match.  Returns the index of the
    /// matching entry, or -1 if not found.
    #[inline(always)]
    pub unsafe fn binary_search_pc(&self, pc_offset: i32) -> i32 {
        let mut lo: i32 = 0;
        let mut hi = self.length;
        while lo < hi {
            let mid = lo.wrapping_add(hi.wrapping_sub(lo) / 2);
            let mid_pc = self.get_entry_pc(mid);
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

rt::derives!(MaglevSafepointTableBuilder, base: SafepointTableBuilderBase);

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
    pub table: Ptr<MaglevSafepointTableBuilder>,
}

impl MaglevSafepointTableBuilderSafepoint {
    #[inline]
    pub unsafe fn destroy(&self) { self.table.entries.push_back_copy(self.entry.p()); }

    #[inline]
    pub unsafe fn define_tagged_register(&self, reg_code: i32) {
        rt::dcheck!((reg_code as i128) < (BITS_PER_BYTE as usize * size_of::<u32>()) as i128);
        self.m().entry.tagged_register_indexes |= 1u32.wrapping_shl(reg_code as u32);
    }

    #[inline]
    pub unsafe fn set_num_extra_spill_slots(&self, num_slots: u8) { self.m().entry.num_extra_spill_slots = num_slots; }

    #[inline]
    pub unsafe fn new(pc: i32, table: Ptr<MaglevSafepointTableBuilder>) -> Self {
        Self { entry: MaglevSafepointTableBuilderEntryBuilder::new(pc), table }
    }
}

impl rt::Destroy for MaglevSafepointTableBuilderSafepoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevSafepointTableBuilderSafepoint) {
        MaglevSafepointTableBuilderSafepoint::destroy(&*this)
    }
}

impl MaglevSafepointTableBuilder {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, num_tagged_slots: u32) -> Self {
        Self { base: SafepointTableBuilderBase::new(), num_tagged_slots, entries: ZoneVector::new(zone) }
    }
}

impl MaglevSafepointTable {
    /// The isolate and pc arguments are used for figuring out whether pc
    /// belongs to the embedded or un-embedded code blob.
    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>, pc: usize, code: Tagged<Code>) {
        self.construct(code.instruction_start_with_isolate(isolate, pc), code.safepoint_table_address());
        // DCHECK(code->is_maglevved());
    }

    pub unsafe fn construct_with_isolate_gc_safe_code(
        &self,
        isolate: Ptr<Isolate>,
        pc: usize,
        code: Tagged<GcSafeCode>,
    ) {
        self.construct(code.instruction_start_with_isolate(isolate, pc), code.safepoint_table_address());
        // DCHECK(code->is_maglevved());
    }

    pub unsafe fn construct(&self, instruction_start: usize, safepoint_table_address: usize) {
        self.m().instruction_start = instruction_start;
        self.m().safepoint_table_address = safepoint_table_address;
        self.m().stack_slots = *memory::<u32>(safepoint_table_address + Self::STACK_SLOTS_OFFSET as usize);
        self.m().length = *memory::<i32>(safepoint_table_address.wrapping_add(Self::LENGTH_OFFSET as usize));
        self.m().entry_configuration =
            *memory::<u32>(safepoint_table_address.wrapping_add(Self::ENTRY_CONFIGURATION_OFFSET as usize));
        self.m().num_tagged_slots =
            *memory::<u32>(safepoint_table_address.wrapping_add(Self::NUM_TAGGED_SLOTS_OFFSET as usize));
    }

    pub unsafe fn find_return_pc(&self, pc_offset: i32) -> i32 {
        let index = self.binary_search_pc(pc_offset);
        if index != -1 {
            return self.get_entry_pc(index);
        }
        // Fall back to trampoline scan.
        let mut i: i32 = 0;
        while i < self.length() {
            let entry = self.get_entry(i);
            if entry.trampoline_pc() == pc_offset {
                return entry.pc();
            }
            i += 1;
        }
        unreachable!()
    }

    /// Returns the entry for the given pc.
    pub unsafe fn find_entry(&self, pc: usize) -> MaglevSafepointEntry {
        let pc_offset = pc.wrapping_sub(self.instruction_start) as i32;
        // Trampoline PCs are larger than all entry PCs, so we can distinguish them
        // with a single comparison against the last entry.
        let is_trampoline =
            self.has_deopt_data() && self.length > 0 && pc_offset > self.get_entry_pc(self.length.wrapping_sub(1));
        if is_trampoline {
            // Linear scan over just the trampoline PC field (cheap — avoids decoding
            // full entries).  Trampolines are sorted, so we can break early.
            for i in 0..self.length {
                let trampoline = self.get_entry_trampoline_pc(i);
                if trampoline == pc_offset {
                    return self.get_entry(i);
                }
                if trampoline > pc_offset {
                    break;
                }
            }
        } else {
            // Binary search for an exact pc match.  Entries are sorted by PC offset.
            let index = self.binary_search_pc(pc_offset);
            if index != -1 {
                return self.get_entry(index);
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
            self.num_tagged_slots,
            num_extra_spill_slots,
            tagged_register_indexes as u32,
            trampoline_pc,
        )
    }

    pub unsafe fn find_entry_isolate(
        isolate: Ptr<Isolate>,
        code: Tagged<GcSafeCode>,
        pc: usize,
    ) -> MaglevSafepointEntry {
        rt::local!(table = Self::construct_with_isolate_gc_safe_code(isolate, pc, code));
        table.find_entry(pc)
    }

    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(os, c"Safepoints (stack slots = ".p()).shl_u32(self.stack_slots),
                        c", entries = ".p(),
                    )
                    .shl_i32(self.length),
                    c", byte size = ".p(),
                )
                .shl_i32(self.byte_size()),
                c", tagged slots = ".p(),
            )
            .shl_u32(self.num_tagged_slots),
            c")\n".p(),
        );
        for index in 0..self.length {
            let entry = self.get_entry(index);
            print___iom_t6(
                print_str(
                    os.shl_void(Ptr::new(self.instruction_start.wrapping_add(entry.pc() as usize) as *mut rt::c_void)),
                    c" ".p(),
                ),
                setw(6),
            )
            .shl_2(Some(hex_plain))
            .shl_i32(entry.pc())
            .shl_2(Some(dec_plain));
            print_str(os, c"  num extra spill slots: ".p()).shl_i32(entry.num_extra_spill_slots() as i32);
            if entry.tagged_register_indexes() != 0 {
                print_str(os, c"  registers: ".p());
                let register_bits = entry.tagged_register_indexes();
                let bits = 32u32.wrapping_sub(count_leading_zeros32(register_bits)) as i32;
                let mut j = bits.wrapping_sub(1);
                while j >= 0 {
                    os.shl_u32(register_bits.wrapping_shr(j as u32) & 1);
                    j -= 1;
                }
            }
            if entry.has_deoptimization_index() {
                print___iom_t6(
                    print_str(
                        print___iom_t6(print_str(os, c"  deopt ".p()), setw(6)).shl_i32(entry.deoptimization_index()),
                        c" trampoline: ".p(),
                    ),
                    setw(6),
                )
                .shl_2(Some(hex_plain))
                .shl_i32(entry.trampoline_pc())
                .shl_2(Some(dec_plain));
            }
            print_str(os, c"\n".p());
        }
    }
}

impl MaglevSafepointTableBuilder {
    /// Define a new safepoint for the current position in the body.
    pub unsafe fn define_safepoint(&self, ret: Ptr<MaglevSafepointTableBuilderSafepoint>, assembler: Ptr<Assembler>) {
        *ret.m() = MaglevSafepointTableBuilderSafepoint::new(assembler.pc_offset_for_safepoint(), self.p());
    }

    /// Find the Deoptimization Info with pc offset {pc} and update its
    /// trampoline field. Calling this function ensures that the safepoint
    /// table contains the trampoline PC {trampoline} that replaced the
    /// return PC {pc} on the stack.
    pub unsafe fn update_deoptimization_info(&self, pc: i32, trampoline: i32, start: i32, deopt_index: i32) -> i32 {
        rt::dcheck!(MaglevSafepointEntry::NO_TRAMPOLINE_PC != trampoline);
        rt::dcheck!(MaglevSafepointEntry::NO_DEOPT_INDEX != deopt_index);
        let mut it = self.entries.begin_mut().offset(start as isize);
        // DCHECK(std::any_of(it, entries.end(), [pc](auto& entry) { return entry.pc == pc; }));
        let mut index = start;
        while it.pc != pc {
            it = it.add(1);
            index = index.wrapping_add(1);
        }
        it.m().trampoline = trampoline;
        it.m().deopt_index = deopt_index;
        index
    }

    pub unsafe fn emit(&self, assembler: Ptr<Assembler>, stack_slots: i32) {
        // Make sure the safepoint table is properly aligned. Pad with nops.
        assembler.align(InstructionStream::METADATA_ALIGNMENT);
        assembler.record_comment(
            string_view::of(c";;; Maglev safepoint table."),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_5_VALUE.p() }),
        );
        self.set_safepoint_table_offset(assembler.pc_offset());
        // Compute the required sizes of the fields.
        let mut used_register_indexes: i32 = 0;
        const { assert!(MaglevSafepointEntry::NO_TRAMPOLINE_PC == -1) };
        let mut max_pc = MaglevSafepointEntry::NO_TRAMPOLINE_PC;
        const { assert!(MaglevSafepointEntry::NO_DEOPT_INDEX == -1) };
        let mut max_deopt_index = MaglevSafepointEntry::NO_DEOPT_INDEX;
        for entry in rt::each(self.entries.begin_mut(), self.entries.end_mut()) {
            used_register_indexes |= entry.tagged_register_indexes as i32;
            max_pc = max_pc.max(entry.pc.max(entry.trampoline));
            max_deopt_index = max_deopt_index.max(entry.deopt_index);
        }
        // Derive the bytes and bools for the entry configuration from the values.
        let value_to_bytes = |value: i32| -> i32 {
            rt::dcheck!(0 <= value);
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
        };
        let has_deopt_data = max_deopt_index != -1;
        let register_indexes_size: i32 = value_to_bytes(used_register_indexes);
        // Add 1 so all values (including NO_DEOPT_INDEX and NO_TRAMPOLINE_PC) are
        // non-negative.
        const { assert!(MaglevSafepointEntry::NO_DEOPT_INDEX == -1) };
        const { assert!(MaglevSafepointEntry::NO_TRAMPOLINE_PC == -1) };
        let pc_size: i32 = value_to_bytes(max_pc.wrapping_add(1));
        let deopt_index_size: i32 = value_to_bytes(max_deopt_index.wrapping_add(1));
        // Add a CHECK to ensure we never overflow the space in the bitfield, even for
        // huge functions which might not be covered by tests.
        check!(
            <BitField<i32, 1, 3>>::is_valid::<{ <BitField<i32, 1, 3>>::MAX }>(register_indexes_size),
            c"MaglevSafepointTable::RegisterIndexesSizeField::is_valid( register_indexes_size)"
        );
        check!(
            <BitField<i32, 4, 3>>::is_valid::<{ <BitField<i32, 4, 3>>::MAX }>(pc_size),
            c"MaglevSafepointTable::PcSizeField::is_valid(pc_size)"
        );
        check!(
            <BitField<i32, 7, 3>>::is_valid::<{ <BitField<i32, 7, 3>>::MAX }>(deopt_index_size),
            c"MaglevSafepointTable::DeoptIndexSizeField::is_valid(deopt_index_size)"
        );
        let entry_configuration = <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(has_deopt_data)
            | <BitField<i32, 1, 3>>::encode::<{ <BitField<i32, 1, 3>>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                register_indexes_size,
            )
            | <BitField<i32, 4, 3>>::encode::<{ <BitField<i32, 4, 3>>::MAX }, { BIT_FIELD_SHIFT_4 }>(pc_size)
            | <BitField<i32, 7, 3>>::encode::<{ <BitField<i32, 7, 3>>::MAX }, { BIT_FIELD_SHIFT_7 }>(deopt_index_size);
        // Emit the table header.
        const { assert!(MaglevSafepointTable::STACK_SLOTS_OFFSET == 0 * INT_SIZE) };
        const { assert!(MaglevSafepointTable::LENGTH_OFFSET == 1 * INT_SIZE) };
        const { assert!(MaglevSafepointTable::ENTRY_CONFIGURATION_OFFSET == 2 * INT_SIZE) };
        const { assert!(MaglevSafepointTable::NUM_TAGGED_SLOTS_OFFSET == 3 * INT_SIZE) };
        const { assert!(MaglevSafepointTable::HEADER_SIZE == 4 * INT_SIZE) };
        let length = self.entries.size() as i32;
        assembler.dd(stack_slots as u32, RelocInfoMode::NO_INFO);
        assembler.dd(length as u32, RelocInfoMode::NO_INFO);
        assembler.dd(entry_configuration, RelocInfoMode::NO_INFO);
        assembler.dd(self.num_tagged_slots, RelocInfoMode::NO_INFO);
        let emit_bytes = move |mut value: i32, mut bytes: i32| {
            rt::dcheck!(0 <= value);
            while bytes > 0 {
                assembler.db(value as u8);
                bytes -= 1;
                value >>= 8;
            }
            rt::dcheck!(0 == value);
        };
        // Emit entries, sorted by pc offsets.
        for entry in rt::each(self.entries.begin_mut(), self.entries.end_mut()) {
            emit_bytes(entry.pc, pc_size);
            if has_deopt_data {
                // Add 1 so all values (including NO_DEOPT_INDEX and NO_TRAMPOLINE_PC) are
                // non-negative.
                const { assert!(MaglevSafepointEntry::NO_DEOPT_INDEX == -1) };
                const { assert!(MaglevSafepointEntry::NO_TRAMPOLINE_PC == -1) };
                emit_bytes(entry.deopt_index.wrapping_add(1), deopt_index_size);
                emit_bytes(entry.trampoline.wrapping_add(1), pc_size);
            }
            assembler.db(entry.num_extra_spill_slots);
            emit_bytes(entry.tagged_register_indexes as i32, register_indexes_size);
        }
    }
}
