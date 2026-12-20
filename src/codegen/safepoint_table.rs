// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/safepoint-table.cc, src/codegen/safepoint-table.h

use std::ptr;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::deque::{DequeRecyclingZoneAllocator, __deque_iterator, eq};
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::memory::{NewWithIsolateAndState, UniquePtrArray_2};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_525_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::lib::utility::swap_mut;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_30, BIT_FIELD_SHIFT_31, BitField};
use crate::src::base::bits::{count_leading_zeros32, count_trailing_zeros};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::memory::{memory, write_unaligned_value};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::safepoint_table_base::{
    SAFEPOINT_TABLE_STACK_SLOTS_OFFSET, SafepointEntryBase, SafepointTableBuilderBase,
};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{BITS_PER_BYTE, INT_SIZE, MAX_UINT32, SYSTEM_POINTER_SIZE, UINT32_SIZE};
use crate::src::copies::base::bits::count_leading_zeros_usize;
use crate::src::copies::lib::algorithm::fill_u8;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::Tagged;
use crate::src::utils::bit_vector::{BitVector, BitVectorReverseIterator, GrowableBitVector, IteratorBase};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneDeque;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointEntry {
    pub base: SafepointEntryBase,
    pub tagged_register_indexes: u32,
    pub tagged_slots: UniqueArray<u8>,
}

impl SafepointEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: SafepointEntryBase::new(), tagged_register_indexes: 0, tagged_slots: UniqueArray::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::release_data(this);
        UniqueArray::destroy(&raw mut (*this).tagged_slots);
    }

    #[inline]
    // DCHECK(is_initialized());
    pub unsafe fn tagged_register_indexes(this: *const Self) -> u32 { (*this).tagged_register_indexes }

    #[inline]
    // DCHECK(is_initialized());
    // DCHECK_NOT_NULL(tagged_slots.data());
    pub unsafe fn tagged_slots(this: *const Self) -> ConstVector<u8> {
        ConstVector::from_span_2(<UniqueArray<u8>>::as_span_u8(&raw const (*this).tagged_slots))
    }

    /// For clearing cache entries.
    #[inline]
    pub unsafe fn release_data(this: *mut Self) {
        &mut rt::scoped(UniqueArray::release_data(&raw mut (*this).tagged_slots)).0
            as *mut UniquePtrArray_2<[u8; 0], *mut u8>;
    }

    #[inline]
    pub unsafe fn copy_from(this: *mut Self, src: *const Self) {
        *(this as *mut SafepointEntryBase) = (*src).base;
        (*this).tagged_register_indexes = (*src).tagged_register_indexes;
        &mut rt::scoped(UniqueArray::release_data(&raw mut (*this).tagged_slots)).0
            as *mut UniquePtrArray_2<[u8; 0], *mut u8>;
        {
            rt::temp!(t, UniqueArray<u8>);
            unique_copy_of(t.p(), Self::tagged_slots(src));
            UniqueArray::assign(&raw mut (*this).tagged_slots, t.live());
        }
    }

    #[inline]
    pub unsafe fn reset_tagged_slots(this: *mut Self, num_tagged_slots: u32) {
        let num_bytes =
            (num_tagged_slots.wrapping_add(BITS_PER_BYTE as u32).wrapping_sub(1) / BITS_PER_BYTE as u32) as usize;
        if <UniqueArray<u8>>::size_u8(&raw const (*this).tagged_slots) == 0 {
            {
                rt::temp!(t, UniqueArray<u8>);
                <UniqueArray<u8>>::make(t.p(), num_bytes);
                UniqueArray::assign(&raw mut (*this).tagged_slots, t.live());
            }
        } else {
            fill_u8(
                <UniqueArray<u8>>::begin_u8(&raw const (*this).tagged_slots),
                <UniqueArray<u8>>::end(&raw const (*this).tagged_slots),
                &0,
            );
        }
        (*this).tagged_register_indexes = 0;
    }
}

/// A wrapper class for accessing the safepoint table embedded into the
/// InstructionStream object.
/// This is a "one-shot" object: any of its UpperCamelCase methods consume it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTable {
    pub instruction_start: usize,
    /// Safepoint table layout.
    pub safepoint_table_address: *const u8,
    pub stack_slots: u32,
    /// Includes header.
    pub byte_length: u32,
    pub has_tagged_registers: bool,
    pub has_deopt_data: bool,
    /// Iteration support.
    pub ptr: *const u8,
    pub end: *const u8,
    pub entry: SafepointEntry,
    /// Potentially different from the corresponding fields in {entry}, because
    /// they're optional. In these standalone fields we store the last existing
    /// value.
    pub last_deopt_index: i32,
    pub last_trampoline: i32,
    /// Iteration terminates when the next pc would be too large, so we pre-fetch
    /// that.
    pub next_pc: i32,
}
const _: () = assert!(SafepointTable::STACK_SLOTS_OFFSET == SAFEPOINT_TABLE_STACK_SLOTS_OFFSET);

impl SafepointTable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SafepointEntry::destroy(&raw mut (*this).entry); }
}

pub type SafepointTableEnum = i32;
impl SafepointTable {
    pub const FIELD_LIST_START_OFFSET: SafepointTableEnum = 0 - 1;
    pub const STACK_SLOTS_OFFSET: SafepointTableEnum = 0;
    pub const STACK_SLOTS_OFFSET_END: SafepointTableEnum =
        Self::STACK_SLOTS_OFFSET.wrapping_add(size_of::<u32>() as i32).wrapping_sub(1);
    pub const CONFIG_OFFSET: SafepointTableEnum = Self::STACK_SLOTS_OFFSET_END + 1;
    pub const CONFIG_OFFSET_END: SafepointTableEnum = Self::CONFIG_OFFSET.wrapping_add(UINT32_SIZE).wrapping_sub(1);
    pub const HEADER_SIZE: SafepointTableEnum = Self::CONFIG_OFFSET_END + 1;
    pub const HEADER_SIZE_END: SafepointTableEnum = Self::HEADER_SIZE.wrapping_add(0).wrapping_sub(1);

    #[inline]
    pub unsafe fn stack_slots(this: *const Self) -> i32 { (*this).stack_slots as i32 }

    #[inline]
    pub unsafe fn for_test(ret: *mut Self, instruction_start: usize, safepoint_table_address: usize) {
        Self::construct_with_instruction_start(ret, instruction_start, safepoint_table_address);
    }

    #[inline]
    pub unsafe fn has_more(this: *const Self) -> bool { (*this).ptr < (*this).end }
}

impl rt::Destroy for SafepointTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafepointTable) { SafepointTable::destroy(this) }
}

// The SafepointTableBuilder is optimized for low memory consumption (both
// in the Zone during compilation and in the final Code object), so it
// streams entries into a compressed temporary format, and then compresses them
// even further when emitting the final encoded representation.
// The design builds on the assumption that stack slots close to the SP tend
// to change, whereas stack slots close to the FP tend to maintain their
// taggedness. This is particularly true for Liftoff, which due to its
// non-optimizing approach also has a particular tendency to create large
// stack frames.
//
// Callers start by calling {define_safepoint()}, and in the returned
// {Safepoint} instance they build up a full bit vector, where set bits
// indicate tagged stack slots. We store this vector in two rotating
// {EntryBuilder} instances.
// Example:
//     index=0: 0001001 ← highest index
//              ↑     ↑
//              fp    sp
// The {~Safepoint} destructor compares the bit vector to the previous
// safepoint's vector (in the other {EntryBuilder} instance), determines
// their identical prefix, makes a copy of the differing tail, and commits
// that to the {SafepointTableBuilder}'s list of {entries} as a
// {CompressedEntry}.
// Example: Assume the following complete vectors, where we start with an
//          implicit all-zero vector:
//     implicit start: 0000000
//     first/previous: 0001001
//     second/current: 0001010
// We would then store the following two entries:
//     {common prefix: 3 bits, stored tail: 1001}
//     {common prefix: 5 bits, stored tail: 10}
// We don't need to care whether the last trailing zero is stored or not; the
// current implementation would store it because {GrowableBitVector} never
// shrinks.
//
// Callers may then call {update_deoptimization_info()} as needed to complete
// the information stored in each {CompressedEntry}.
//
// Finally, the actual safepoint table is created by calling {Emit()}.
// This needs to reverse the order of bits, so index=0 is the "sp" start
// of the vector, and the highest index is the "fp" end of it. For decoding
// convenience, we also round up the size of the stored prefix to the nearest
// byte.
//
// The layout of a full safepoint table is as follows, where "uleb" denotes
// an LEB-encoded uint32. We store most things as deltas to the previous value
// to keep the encoded LEBs small.
//  - uint32 stack_slot_count: described stack size of each entry
//  - uint32 bit field: (byte_length: size in bytes, has_tagged_registers: bool,
//                       has_deopt_data: bool)
//  - sequence of entries:
//     - uleb pc_delta: distance from last entry's pc
//     - if the table has deopt data:
//       - if this entry has a deopt index:
//         - uleb deopt_index_delta: distance from last deopt index, >0.
//         - uleb trampoline_delta: distance from last trampoline pc
//       - else:
//         - zero
//     - if the table has tagged registers:
//       - uleb register_indexes
//     - encoded stack map delta (see below)
// The entry sequence's deltas assume an implicit all-zero entry as a starting
// point; similarly the sequence of stack maps assumes an all-zero vector to
// which the first entry applies its changed prefix.
//
// The stack map delta can be encoded in one of two forms, which can be
// distinguished by their first byte:
// xyyyyyy0 -> "full encoding": the first byte is an LEB-encoded Smi storing
//             the number of bytes that follow as a byte vector. (Corollary:
//             if the first byte is all-zero, that means "no changes".)
//             In the notation here, "x" is the LEB bit indicating whether
//             another byte is coming, and "y" are payload bits.
// xyyyyy11 -> optional first part of "compact encoding": an LEB-encoded
//             number of bits to skip before the second part is applied.
// xyyyyy01 -> non-optional second part of "compact encoding": an LEB-encoded
//             arbitrary-length patch to apply.
//             Due to the two tag bits, both parts of the compact encoding
//             have 5 payload bits in the first byte, and 7 payload bits in
//             every following byte.
// Both the full and the compact encoding store a "patch" as an xor mask:
// it indicates the bits that have changed, so applying it means xor'ing it
// onto the previous stack map. The primary motivation for this is that it
// supports compact storage and fast application of any partially-used last
// byte: if it only sets two bits, then it only flips two bits, and we don't
// need to worry about explicitly preserving any other bits.
// The "compact encoding" is expected to support the vast majority of cases
// that occur in real-world code with fewer bytes than the "full encoding".
// It is the encoder's job to choose wisely.
//
// Since each table entry is encoded as a delta from the previous entry, we
// offer no indexed/random access to entries, only forward iteration.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableBuilder {
    pub base: SafepointTableBuilderBase,
    pub scratch_entry1: SafepointTableBuilderEntryBuilder,
    pub scratch_entry2: SafepointTableBuilderEntryBuilder,
    pub current_entry: *mut SafepointTableBuilderEntryBuilder,
    pub previous_entry: *mut SafepointTableBuilderEntryBuilder,
    pub entries: ZoneDeque<CompressedEntry>,
    pub has_deopt_data: bool,
    pub has_tagged_registers: bool,
    pub zone: *mut Zone,
}

impl SafepointTableBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneDeque::destroy::<16, 16>(&raw mut (*this).entries); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableBuilderEntryBuilder {
    pub pc: i32,
    pub register_indexes: u32,
    pub stack_indexes: GrowableBitVector,
}

impl SafepointTableBuilderEntryBuilder {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { GrowableBitVector::construct(&raw mut (*this).stack_indexes); }

    #[inline]
    pub unsafe fn reset(this: *mut Self, new_pc: i32) {
        (*this).pc = new_pc;
        GrowableBitVector::clear(&raw mut (*this).stack_indexes);
        (*this).register_indexes = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedEntry {
    pub pc: i32,
    pub deopt_index: i32,
    pub trampoline: i32,
    pub register_indexes: u32,
    pub common_bits: u32,
    pub stack_indexes_tail: *mut BitVector,
}

impl CompressedEntry {
    #[inline]
    pub unsafe fn new(pc: i32, register_indexes: u32, common_bits: u32, stack_indexes_tail: *mut BitVector) -> Self {
        Self {
            pc,
            deopt_index: SafepointEntryBase::NO_DEOPT_INDEX,
            trampoline: SafepointEntryBase::NO_TRAMPOLINE_PC,
            register_indexes,
            common_bits,
            stack_indexes_tail,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableBuilderSafepoint {
    pub entry: *mut SafepointTableBuilderEntryBuilder,
    pub table: *mut SafepointTableBuilder,
}

impl SafepointTableBuilderSafepoint {
    #[inline]
    pub unsafe fn define_tagged_stack_slot(this: *mut Self, index: i32) {
        // Note it is only valid to specify stack slots here that are *not* in
        // the fixed part of the frame (e.g. argc, target, context, stored rbp,
        // return address). Frame iteration handles the fixed part of the frame
        // with custom code, see Turbofan::iterate.
        GrowableBitVector::add(&raw mut (*(*this).entry).stack_indexes, index, (*(*this).table).zone);
    }

    #[inline]
    pub unsafe fn define_tagged_stack_slots(this: *mut Self, indexes: *const GrowableBitVector) {
        GrowableBitVector::add_growable_bit_vector(
            &raw mut (*(*this).entry).stack_indexes,
            indexes,
            (*(*this).table).zone,
        );
    }

    #[inline]
    pub unsafe fn define_tagged_register(this: *mut Self, reg_code: i32) {
        rt::dcheck!((reg_code as i128) < (BITS_PER_BYTE as usize * size_of::<u32>()) as i128);
        (*(*this).entry).register_indexes |= 1u32.wrapping_shl(reg_code as u32);
        (*(*this).table).has_tagged_registers = true;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SafepointTableBuilder::commit((*this).table, this); }

    #[inline]
    pub unsafe fn new(entry: *mut SafepointTableBuilderEntryBuilder, table: *mut SafepointTableBuilder) -> Self {
        Self { entry, table }
    }
}

impl rt::Destroy for SafepointTableBuilderSafepoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafepointTableBuilderSafepoint) { SafepointTableBuilderSafepoint::destroy(this) }
}

impl SafepointTableBuilder {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        *(this as *mut SafepointTableBuilderBase) = SafepointTableBuilderBase::new();
        SafepointTableBuilderEntryBuilder::construct(&raw mut (*this).scratch_entry1);
        SafepointTableBuilderEntryBuilder::construct(&raw mut (*this).scratch_entry2);
        (*this).current_entry = &raw mut (*this).scratch_entry1;
        (*this).previous_entry = &raw mut (*this).scratch_entry2;
        (*this).entries = ZoneDeque::new(zone);
        (*this).has_deopt_data = false;
        (*this).has_tagged_registers = false;
        (*this).zone = zone;
    }
}

impl rt::Destroy for SafepointTableBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafepointTableBuilder) { SafepointTableBuilder::destroy(this) }
}

rt::forward!(CompressedEntry as NewWithIsolateAndState<i32, u32, u32, *mut BitVector>: new(pc: i32, register_indexes: u32, common_bits: u32, stack_indexes_tail: *mut BitVector) -> Self = Self::new);

/// Chosen for convenience.
/// PCs start at 1 to make deduplicated early entries count as initialized.
/// Deopt indices start at -1 because a delta of 0 has special meaning (namely
/// "this entry has no deopt index"), and a real index of 0 should be encodable
/// (with delta=1).
pub const IMPLICIT_START_PC: i32 = 1;

pub const IMPLICIT_START_DEOPT_INDEX: i32 = -1;

pub const IMPLICIT_START_TRAMPOLINE: i32 = 0;

impl SafepointTable {
    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate, pc: usize, code: Tagged<Code>) {
        Self::construct_with_instruction_start(
            this,
            Code::instruction_start_with_isolate(code.arrow(), isolate, pc),
            Code::safepoint_table_address(code.arrow()),
        );
        // DCHECK(code->is_turbofanned());
    }

    pub unsafe fn construct_with_isolate_gc_safe_code(
        this: *mut Self,
        isolate: *mut Isolate,
        pc: usize,
        code: Tagged<GcSafeCode>,
    ) {
        Self::construct_with_instruction_start(
            this,
            GcSafeCode::instruction_start_with_isolate(code.arrow(), isolate, pc),
            GcSafeCode::safepoint_table_address(code.arrow()),
        );
        // DCHECK(code->is_turbofanned());
    }

    pub unsafe fn construct(this: *mut Self, code: *const WasmCode) {
        Self::construct_with_instruction_start(
            this,
            WasmCode::instruction_start(code),
            WasmCode::instruction_start(code).wrapping_add(WasmCode::safepoint_table_offset(code) as usize),
        );
    }

    pub unsafe fn construct_with_instruction_start(
        this: *mut Self,
        instruction_start: usize,
        safepoint_table_address: usize,
    ) {
        (*this).instruction_start = instruction_start;
        (*this).safepoint_table_address = safepoint_table_address as *const u8;
        (*this).stack_slots = *memory::<u32>(safepoint_table_address + Self::STACK_SLOTS_OFFSET as usize);
        (*this).byte_length =
            BitField::<u32, 0, 30, u32>::decode::<{ BitField::<u32, 0, 30, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
                *memory::<u32>(safepoint_table_address.wrapping_add(Self::CONFIG_OFFSET as usize)),
            );
        (*this).has_tagged_registers = <BitField<bool, 30, 1>>::decode::<{ <BitField<bool, 30, 1>>::MASK_BOOL }>(
            *memory::<u32>(safepoint_table_address.wrapping_add(Self::CONFIG_OFFSET as usize)),
        );
        (*this).has_deopt_data =
            <BitField<bool, 31, 1>>::decode::<{ <BitField<bool, 31, 1>>::MASK_BOOL }>(*memory::<u32>(
                safepoint_table_address.wrapping_add(Self::CONFIG_OFFSET as usize),
            ));
        (*this).end = (*this).safepoint_table_address.offset((*this).byte_length as isize);
        (*this).entry = SafepointEntry::new();
        Self::reset_iteration(this);
    }
}

/// TODO(jkummerow): Consider a faster encoding scheme.
#[inline(always)]
pub unsafe fn emit_uleb(assembler: *mut Assembler, mut value: u32) {
    while value >= 0x80 {
        Assembler::db(assembler, ((value & 0x7f) | 0x80) as u8);
        value >>= 7;
    }
    Assembler::db(assembler, value as u8);
}

#[inline(always)]
pub unsafe fn read_uleb(ptr: *mut *const u8) -> u32 {
    let v = *ptr;
    *ptr = v.add(1);
    let mut byte = *v;
    if (byte & 0x80) == 0 {
        return byte as u32;
    }
    let mut result = (byte & 0x7F) as u32;
    let mut shift: i32 = 7;
    loop {
        let v_2 = *ptr;
        *ptr = v_2.add(1);
        byte = *v_2;
        result |= ((byte & 0x7F) as i32).wrapping_shl(shift as u32) as u32;
        shift = shift.wrapping_add(7);
        if (byte & 0x80) == 0 {
            break;
        }
    }
    result
}

/// Fewer than 7 skipped bits are more efficient to store in the xor mask.
/// Consequence: we can slightly extend the range of a single skip byte by
/// subtracting this value from the encoded value.
pub const MIN_SKIP_BITS: i32 = 7;

pub unsafe fn encode_safepoint_entry(
    stack_slot_count: i32,
    common_prefix: u32,
    patch: *const BitVector,
    assembler: *mut Assembler,
) {
    if patch.is_null() {
        Assembler::db(assembler, 0);
        return;
    }
    rt::dcheck!((common_prefix as i128) < stack_slot_count as i128);
    rt::dcheck!(BitVector::length(patch) != 0);
    // The extra -1 ensures that the highest index is mapped to 0.
    let flip = move |index: i32| stack_slot_count.wrapping_sub(1).wrapping_sub(index);
    let tail_bits = (stack_slot_count as u32).wrapping_sub(common_prefix);
    let tail_bytes = tail_bits.wrapping_add(BITS_PER_BYTE as u32).wrapping_sub(1) / BITS_PER_BYTE as u32;
    let mut skipped_bits = tail_bits.wrapping_sub(BitVector::length(patch) as u32);
    // Estimate the sizes of both encoding possibilities. These are
    // approximations because we assume that all counts fit into one LEB byte.
    // If they don't, then the overall size will be so large that the estimate
    // being off by one doesn't really change the picture.
    let byte_for_length: i32 = 1;
    let approx_bytes_full_encoding = byte_for_length.wrapping_add(tail_bytes as i32);
    let mut bytes_for_skip: i32 = 0;
    let mut leb_payload_bits = BitVector::length(patch);
    if skipped_bits >= MIN_SKIP_BITS as u32 {
        bytes_for_skip = 1;
    } else {
        leb_payload_bits = leb_payload_bits.wrapping_add(skipped_bits as i32);
    }
    let approx_bytes_compact_encoding = bytes_for_skip.wrapping_add(leb_payload_bits.wrapping_add(6) / 7);
    let mut it = BitVector::rbegin(patch);
    let end = BitVector::rend(patch);
    // Full encoding.
    if approx_bytes_full_encoding < approx_bytes_compact_encoding {
        emit_uleb(assembler, tail_bytes << 1);
        let mut end_of_current = BITS_PER_BYTE;
        let mut current: u8 = 0;
        while !IteratorBase::eq(&raw const it.base, &raw const end.base) {
            rt::dcheck!(
                (common_prefix.wrapping_add(IteratorBase::deref(&raw const it.base) as u32) as i128)
                    < stack_slot_count as i128
            );
            rt::dcheck!((IteratorBase::deref(&raw const it.base) as i128) < tail_bits as i128);
            let bit: i32 = flip((common_prefix as i32).wrapping_add(IteratorBase::deref(&raw const it.base)));
            while bit >= end_of_current {
                Assembler::db(assembler, current);
                current = 0;
                end_of_current = end_of_current.wrapping_add(BITS_PER_BYTE);
            }
            current |= 1i32.wrapping_shl((bit % BITS_PER_BYTE) as u32) as u8;
            BitVectorReverseIterator::inc(&raw mut it);
        }
        Assembler::db(assembler, current);
        // DCHECK_EQ(tail_bytes, assembler->pc_offset() - debug_pos_before_stackmap);
        return;
    }
    // Compact encoding.
    if skipped_bits >= MIN_SKIP_BITS as u32 {
        let encoded_skipped_bits = skipped_bits - MIN_SKIP_BITS as u32;
        rt::dcheck!(encoded_skipped_bits == (encoded_skipped_bits << 2) >> 2);
        emit_uleb(assembler, (encoded_skipped_bits << 2) | 3);
    } else {
        skipped_bits = 0;
    }
    let mut current: u8 = 1;
    // tag size
    let mut start_of_current = skipped_bits.wrapping_sub(2) as i32;
    let mut end_of_current = start_of_current.wrapping_add(7);
    while !IteratorBase::eq(&raw const it.base, &raw const end.base) {
        let bit: i32 = flip((common_prefix as i32).wrapping_add(IteratorBase::deref(&raw const it.base)));
        rt::dcheck!(bit < stack_slot_count);
        rt::dcheck!(bit >= start_of_current);
        while bit >= end_of_current {
            Assembler::db(assembler, 0x80 | current);
            current = 0;
            start_of_current = end_of_current;
            end_of_current = start_of_current.wrapping_add(7);
        }
        current |= 1i32.wrapping_shl(bit.wrapping_sub(start_of_current) as u32) as u8;
        BitVectorReverseIterator::inc(&raw mut it);
    }
    Assembler::db(assembler, current);
}

/// Updates {ptr} as it consumes input.
pub unsafe fn decode_safepoint_entry_no_update_tagged_slots(ptr: *mut *const u8, tagged_slots: *mut UniqueArray<u8>) {
    let first_byte = **ptr;
    if first_byte == 0 {
        *ptr = (*ptr).add(1);
        return;
    }
    // Just skip the right number of bytes if actual decoding is not requested.
    if (first_byte & 1) == 0 {
        let num_bytes = read_uleb(ptr) >> 1;
        *ptr = (*ptr).offset(num_bytes as isize);
        return;
    }
    if (first_byte & 3) == 3 {
        read_uleb(ptr); // skip_bits
    }
    let v = *ptr;
    *ptr = v.add(1);
    let mut byte = *v;
    while (byte & 0x80) != 0 {
        let v_2 = *ptr;
        *ptr = v_2.add(1);
        byte = *v_2;
    }
}

pub unsafe fn decode_safepoint_entry_update_tagged_slots(ptr: *mut *const u8, tagged_slots: *mut UniqueArray<u8>) {
    let first_byte = **ptr;
    if first_byte == 0 {
        *ptr = (*ptr).add(1);
        return;
    }
    let mut cursor = UniqueArray::data(tagged_slots);
    // Just skip the right number of bytes if actual decoding is not requested.
    // Full encoding.
    if (first_byte & 1) == 0 {
        let mut num_bytes = read_uleb(ptr) >> 1;
        while num_bytes > SYSTEM_POINTER_SIZE as u32 {
            let mut current: usize = (cursor as *const usize).read_unaligned();
            let mut patch: usize = (*ptr as *const usize).read_unaligned();
            current ^= patch;
            (cursor as *mut usize).write_unaligned(current);
            cursor = cursor.offset(SYSTEM_POINTER_SIZE as isize);
            *ptr = (*ptr).offset(SYSTEM_POINTER_SIZE as isize);
            num_bytes -= SYSTEM_POINTER_SIZE as u32;
        }
        while num_bytes > 0 {
            let v = *ptr;
            *ptr = v.add(1);
            *{
                let v_2 = cursor;
                cursor = v_2.add(1);
                v_2
            } ^= *v;
            num_bytes -= 1;
        }
        return;
    }
    // Compact encoding.
    let mut skip_bits: u32 = 0;
    if (first_byte & 3) == 3 {
        skip_bits = (read_uleb(ptr) >> 2) + MIN_SKIP_BITS as u32;
        if skip_bits >= BITS_PER_BYTE as u32 {
            cursor = cursor.offset((skip_bits / BITS_PER_BYTE as u32) as isize);
            skip_bits %= BITS_PER_BYTE as u32;
        }
    }
    // The first byte is special: it has the tag, so only 5 bits of payload.
    let v = *ptr;
    *ptr = v.add(1);
    let mut patch_byte = *v;
    let mut patch = ((patch_byte as i32 >> 2) & 0x1F).wrapping_shl(skip_bits) as u32;
    let mut bits_in_patch = 5u32.wrapping_add(skip_bits) as i32;
    loop {
        // If we have accumulated enough bits in {patch}, apply them.
        if bits_in_patch >= BITS_PER_BYTE {
            *{
                let v_2 = cursor;
                cursor = v_2.add(1);
                v_2
            } ^= patch as u8;
            patch >>= BITS_PER_BYTE;
            bits_in_patch -= BITS_PER_BYTE;
        }
        // If there are no more bytes to decode, apply any remaining patch bits
        // and terminate the loop...
        if (patch_byte & 0x80) == 0 {
            // Checking for {patch != 0} is important: while xor-applying an all-zero
            // byte would be a no-op, it could be an out-of-bounds no-op.
            if patch != 0 {
                *cursor ^= patch as u8;
            }
            break;
        }
        // ...otherwise read the next byte.
        let v_2 = *ptr;
        *ptr = v_2.add(1);
        patch_byte = *v_2;
        patch |= ((patch_byte & 0x7F) as i32).wrapping_shl(bits_in_patch as u32) as u32;
        bits_in_patch = bits_in_patch.wrapping_add(7);
    }
}

rt::forward!(*mut *const u8 as DecodeSafepointEntry<false>: decode_safepoint_entry(ptr: Self, tagged_slots: *mut UniqueArray<u8>) = decode_safepoint_entry_no_update_tagged_slots);
rt::forward!(*mut *const u8 as DecodeSafepointEntry<true>: decode_safepoint_entry(ptr: Self, tagged_slots: *mut UniqueArray<u8>) = decode_safepoint_entry_update_tagged_slots);

impl SafepointTable {
    /// Iteration methods.
    pub unsafe fn reset_iteration(this: *mut Self) {
        (*this).ptr = (*this).safepoint_table_address.offset(Self::HEADER_SIZE as isize);
        SafepointEntry::reset_tagged_slots(&raw mut (*this).entry, (*this).stack_slots);
        (*this).entry.base.pc = IMPLICIT_START_PC;
        (*this).entry.base.deopt_index = SafepointEntryBase::NO_DEOPT_INDEX;
        (*this).entry.base.trampoline_pc = SafepointEntryBase::NO_TRAMPOLINE_PC;
        (*this).last_deopt_index = IMPLICIT_START_DEOPT_INDEX;
        (*this).last_trampoline = IMPLICIT_START_TRAMPOLINE;
        (*this).next_pc = if Self::has_more(this) {
            (IMPLICIT_START_PC as u32).wrapping_add(read_uleb(&raw mut (*this).ptr))
        } else {
            MAX_UINT32
        } as i32;
    }
}

pub trait DecodeSafepointEntry<const UPDATE_TAGGED_SLOTS: bool>: Sized {
    unsafe fn decode_safepoint_entry(ptr: *mut *const u8, tagged_slots: *mut UniqueArray<u8>);
}

impl SafepointTable {
    pub unsafe fn advance<const UPDATE_TAGGED_SLOTS: bool>(this: *mut Self)
    where
        *mut *const u8: DecodeSafepointEntry<UPDATE_TAGGED_SLOTS>,
    {
        // DCHECK(has_more());
        (*this).entry.base.pc = (*this).next_pc;
        if (*this).has_deopt_data {
            let deopt_index_delta = read_uleb(&raw mut (*this).ptr);
            if deopt_index_delta == 0 {
                (*this).entry.base.deopt_index = SafepointEntryBase::NO_DEOPT_INDEX;
                (*this).entry.base.trampoline_pc = SafepointEntryBase::NO_TRAMPOLINE_PC;
            } else {
                (*this).last_deopt_index = (*this).last_deopt_index.wrapping_add(deopt_index_delta as i32);
                let trampoline_delta = read_uleb(&raw mut (*this).ptr);
                (*this).last_trampoline = (*this).last_trampoline.wrapping_add(trampoline_delta as i32);
                (*this).entry.base.deopt_index = (*this).last_deopt_index;
                (*this).entry.base.trampoline_pc = (*this).last_trampoline;
            }
        }
        if (*this).has_tagged_registers {
            (*this).entry.tagged_register_indexes = read_uleb(&raw mut (*this).ptr);
        }
        <*mut *const u8 as DecodeSafepointEntry<UPDATE_TAGGED_SLOTS>>::decode_safepoint_entry(
            &raw mut (*this).ptr,
            &raw mut (*this).entry.tagged_slots,
        );
        (*this).next_pc = if Self::has_more(this) {
            ((*this).next_pc as u32).wrapping_add(read_uleb(&raw mut (*this).ptr))
        } else {
            MAX_UINT32
        } as i32;
    }

    pub unsafe fn find_entry_impl<const UPDATE_TAGGED_SLOTS: bool>(this: *mut Self, pc: usize)
    where
        *mut *const u8: DecodeSafepointEntry<UPDATE_TAGGED_SLOTS>,
    {
        // Special case: if all entries were identical to the implicit default
        // (except for their pc), they won't be stored, so we have no bytes to
        // decode. We'll take this early exit when {reset_iteration()} found
        // {!has_more()} even before decoding the first pc; we use an alternative
        // phrasing here to protect against API misuse: if some future caller calls
        // {FindEntry()} multiple times on the same {SafepointTable}, the DCHECK
        // below will tell them that they're holding it wrong, whereas if we had
        // "if (!has_more()) return" here, that would silently give wrong results.
        if (*this).ptr == (*this).safepoint_table_address.offset(Self::HEADER_SIZE as isize) {
            return;
        }
        // We could support multiple searches, but currently we have no reason to.
        // DCHECK(has_more());
        let pc_offset = pc.wrapping_sub((*this).instruction_start) as i32;
        // This iteration is a bit tricky because:
        // (1) we can only step forward
        // (2) each step is relatively costly
        // (3) trampoline PCs are interleaved with regular PCs
        // (4) we can only return the current entry, which might already be too far.
        // For regular pc hits, we address this by decoding {next_pc} as part of
        // the previous step. For trampoline hits, we have to restart from the
        // beginning to get back to the entry we need to return.
        // Consider the following example:
        //   pc = 10
        //   pc = 12, trampoline = 20
        //   pc = 14
        //   pc = 16, trampoline = 22
        //   pc = 18
        // When we enter this function, {next_pc == 10}.
        // If we're looking for:
        //   - 8: we should return immediately.
        //   - 10: we should return when entry.pc == 10.
        //   - 11: we should return when next_pc == 12. Can be folded with case "10"
        //         into one condition: return when next_pc > entry.pc.
        //   - 19: we should return when we reach the end, because we haven't found
        //         any trampoline candidates.
        //   - 20: we should return when trampoline == 20.
        //   - 21: when we reach "trampoline == 22", we realize that we're too far,
        //         so we must restart and iterate until "trampoline == 20".
        //   - 25: when we reach the end, we realize that we're too far, so we must
        //         restart and iterate until "trampoline == 22".

        let mut trampoline_candidate: i32 = 0;
        while (*this).next_pc <= pc_offset && Self::has_more(this) {
            Self::advance::<UPDATE_TAGGED_SLOTS>(this);
            let trampoline_pc = (*this).entry.base.trampoline_pc();
            if trampoline_pc != SafepointEntryBase::NO_TRAMPOLINE_PC {
                // In the "20" example, return now.
                if pc_offset == trampoline_pc {
                    return;
                }
                // In the "21" example, remember "trampoline == 20".
                if pc_offset >= trampoline_pc {
                    trampoline_candidate = (*this).entry.base.trampoline_pc;
                }
                // In the "21" example, stop searching at "trampoline == 22".
                if trampoline_candidate != 0 && trampoline_pc > pc_offset {
                    break;
                }
            }
        }
        // The "8", "10", "11", "19" examples return here.
        if trampoline_candidate == 0 {
            return;
        }
        // The "21" and "25" examples must restart the iteration in order to go back
        // to the correct entry.
        Self::reset_iteration(this);
        while (*this).entry.base.trampoline_pc() != trampoline_candidate {
            Self::advance::<UPDATE_TAGGED_SLOTS>(this);
        }
    }

    pub unsafe fn find_return_pc(this: *mut Self, pc_offset: i32) -> i32 {
        while Self::has_more(this) {
            Self::advance::<false>(this);
            if (*this).entry.base.trampoline_pc() == pc_offset || (*this).entry.base.pc() == pc_offset {
                return (*this).entry.base.pc();
            }
        }
        unreachable!()
    }

    pub unsafe fn find_entry(this: *mut Self, pc: usize) -> *mut SafepointEntry {
        Self::find_entry_impl::<true>(this, pc);
        check!((*this).entry.base.is_initialized(), c"entry_.is_initialized()");
        &raw mut (*this).entry
    }

    /// Same, but doesn't populate the result's {tagged_slots()} to save time.
    pub unsafe fn find_entry_no_stack_slots(this: *mut Self, pc: usize) -> *mut SafepointEntry {
        Self::find_entry_impl::<false>(this, pc);
        check!((*this).entry.base.is_initialized(), c"entry_.is_initialized()");
        &raw mut (*this).entry
    }

    pub unsafe fn print(this: *mut Self, os: *mut ostream) {
        print_str(
            ostream::shl_u32(
                print_str(
                    ostream::shl_u32(print_str(os, c"Safepoints (stack slots = ".as_ptr()), (*this).stack_slots),
                    c", byte size = ".as_ptr(),
                ),
                (*this).byte_length,
            ),
            c")\n".as_ptr(),
        );
        if !Self::has_more(this) {
            print_str(os, c"All bits in all entries are zero, no data was stored.\n".as_ptr());
            return;
        }
        while Self::has_more(this) {
            Self::advance::<true>(this);
            ostream::shl_2(
                ostream::shl_i32(
                    ostream::shl_2(
                        print___iom_t6(
                            print_str(
                                ostream::shl_void(
                                    os,
                                    (*this).instruction_start.wrapping_add((*this).entry.base.pc() as usize)
                                        as *const rt::c_void,
                                ),
                                c" ".as_ptr(),
                            ),
                            setw(6),
                        ),
                        Some(hex),
                    ),
                    (*this).entry.base.pc(),
                ),
                Some(dec),
            );
            if !SafepointEntry::tagged_slots(&raw const (*this).entry).empty() {
                print_str(os, c"  slots (sp->fp): ".as_ptr());
                let mut i: u32 = 0;
                let range = SafepointEntry::tagged_slots(&raw const (*this).entry);
                for bits in rt::values(range.begin(), range.end()) {
                    let mut bit: i32 = 0;
                    while bit < BITS_PER_BYTE && i < (*this).stack_slots {
                        ostream::shl_i32(os, (bits as i32).wrapping_shr(bit as u32) & 1);
                        bit += 1;
                        i += 1;
                    }
                }
                // The tagged slots bitfield ends at the min stack slot (rounded up to the
                // nearest byte) -- we might have some slots left over in the stack frame
                // before the fp, so print zeros for those.
                while i < (*this).stack_slots {
                    ostream::shl_i32(os, 0);
                    i += 1;
                }
            }
            if SafepointEntry::tagged_register_indexes(&raw const (*this).entry) != 0 {
                print_str(os, c"  registers: ".as_ptr());
                let register_bits = SafepointEntry::tagged_register_indexes(&raw const (*this).entry);
                let bits = 32u32.wrapping_sub(count_leading_zeros32(register_bits)) as i32;
                let mut j = bits.wrapping_sub(1);
                while j >= 0 {
                    ostream::shl_u32(os, register_bits.wrapping_shr(j as u32) & 1);
                    j -= 1;
                }
            }
            if (*this).entry.base.has_deoptimization_index() {
                ostream::shl_2(
                    ostream::shl_i32(
                        ostream::shl_2(
                            print___iom_t6(
                                print_str(
                                    ostream::shl_i32(
                                        print___iom_t6(print_str(os, c"  deopt ".as_ptr()), setw(6)),
                                        (*this).entry.base.deoptimization_index(),
                                    ),
                                    c" trampoline: ".as_ptr(),
                                ),
                                setw(6),
                            ),
                            Some(hex),
                        ),
                        (*this).entry.base.trampoline_pc(),
                    ),
                    Some(dec),
                );
            }
            print_str(os, c"\n".as_ptr());
        }
    }
}

impl SafepointTableBuilder {
    /// Define a new safepoint for the current position in the body. The
    /// `pc_offset` parameter allows to define a different offset than the current
    /// pc_offset.
    pub unsafe fn define_safepoint(
        ret: *mut SafepointTableBuilderSafepoint,
        this: *mut Self,
        assembler: *mut Assembler,
        mut pc_offset: i32,
    ) {
        pc_offset = if pc_offset != 0 {
            pc_offset
        } else {
            AssemblerBase::pc_offset_for_safepoint(assembler as *const AssemblerBase)
        };
        swap_mut(&raw mut (*this).current_entry, &raw mut (*this).previous_entry);
        SafepointTableBuilderEntryBuilder::reset((*this).current_entry, pc_offset);
        *ret = SafepointTableBuilderSafepoint::new((*this).current_entry, this);
    }

    pub unsafe fn commit(this: *mut Self, safepoint: *mut SafepointTableBuilderSafepoint) {
        let mut common_bits: u32 = 0;
        let mut stack_indexes = compare_and_create_xor_patch(
            (*this).zone,
            &raw const (*(*this).current_entry).stack_indexes,
            &raw const (*(*this).previous_entry).stack_indexes,
            &raw mut common_bits,
        );
        // There's no differing suffix if all bits were identical.
        rt::dcheck!(!stack_indexes.is_null() || common_bits == MAX_UINT32);
        DequeRecyclingZoneAllocator::<CompressedEntry>::emplace_back(
            &raw mut (*this).entries.base,
            &raw mut (*(*this).current_entry).pc,
            &raw mut (*(*this).current_entry).register_indexes,
            &raw mut common_bits,
            &raw mut stack_indexes,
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
        rt::dcheck!(SafepointEntryBase::NO_TRAMPOLINE_PC != trampoline);
        rt::dcheck!(SafepointEntryBase::NO_DEOPT_INDEX != deopt_index);
        (*this).has_deopt_data = true;
        let mut it =
            DequeRecyclingZoneAllocator::begin_mut::<16>(&raw mut (*this).entries.base).add::<16>(start as isize);
        // DCHECK(std::any_of(it, entries.end(), [pc](auto& entry) { return entry.pc == pc; }));
        let mut index = start;
        while (*it.arrow()).pc != pc {
            __deque_iterator::<CompressedEntry, *mut CompressedEntry, *mut *mut CompressedEntry>::inc::<16>(
                &raw mut it,
            );
            index = index.wrapping_add(1);
        }
        (*it.arrow()).trampoline = trampoline;
        (*it.arrow()).deopt_index = deopt_index;
        index
    }

    /// Emit the safepoint table after the body.
    pub unsafe fn emit(this: *mut Self, assembler: *mut Assembler, stack_slot_count: i32) {
        // Make sure the safepoint table is properly aligned. Pad with nops.
        Assembler::align(assembler, InstructionStream::METADATA_ALIGNMENT);
        AssemblerBase::record_comment(
            assembler as *mut AssemblerBase,
            string_view::of(c";;; Safepoint table."),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_525_VALUE.p() }),
        );
        let start_offset = AssemblerBase::pc_offset(assembler as *const AssemblerBase);
        SafepointTableBuilderBase::set_safepoint_table_offset(this as *mut SafepointTableBuilderBase, start_offset);
        // Emit the table header.
        const { assert!(SafepointTable::STACK_SLOTS_OFFSET == 0 * INT_SIZE) };
        const { assert!(SafepointTable::CONFIG_OFFSET == 1 * INT_SIZE) };
        const { assert!(SafepointTable::HEADER_SIZE == 2 * INT_SIZE) };
        Assembler::dd(assembler, stack_slot_count as u32);
        let config_offset = AssemblerBase::pc_offset(assembler as *const AssemblerBase);
        Assembler::dd(assembler, 0); // For "config", will be patched later.
        // Emit entries, sorted by pc offsets.
        let mut implicit_start = CompressedEntry::new(IMPLICIT_START_PC, 0, 0, ptr::null_mut());
        let previous = &raw mut implicit_start;
        // These may be different from the respective {previous.foo} field because
        // they are optional fields. Here we store the last value that was present.
        let mut last_deopt_index = IMPLICIT_START_DEOPT_INDEX;
        let mut last_trampoline = IMPLICIT_START_TRAMPOLINE;
        let mut begin = DequeRecyclingZoneAllocator::begin_mut::<16>(&raw mut (*this).entries.base);
        let end = DequeRecyclingZoneAllocator::end_mut::<16>(&raw mut (*this).entries.base);
        while !eq(begin, end) {
            'next: {
                let entry = begin.deref() as *const CompressedEntry;
                // Entries are ordered by PC.
                rt::dcheck!((*entry).pc > (*previous).pc);
                // Skip identical (except for PC) entries. Note: this could end up
                // skipping all entries, if they're all identical to {implicit_start}!
                // The {SafepointTable} decoder can handle that.
                if (*entry).deopt_index == (*previous).deopt_index
                    && (*entry).register_indexes == (*previous).register_indexes
                    && (*entry).stack_indexes_tail.is_null()
                {
                    rt::dcheck!((*entry).trampoline == (*previous).trampoline);
                    break 'next;
                }
                emit_uleb(assembler, (*entry).pc.wrapping_sub((*previous).pc) as u32);
                if (*this).has_deopt_data {
                    if (*entry).trampoline == SafepointEntryBase::NO_TRAMPOLINE_PC {
                        // An entry either has trampoline and deopt index, or none of the two.
                        rt::dcheck!((*entry).deopt_index == SafepointEntryBase::NO_DEOPT_INDEX);
                        Assembler::db(assembler, 0);
                    } else {
                        rt::dcheck!((*entry).deopt_index != SafepointEntryBase::NO_DEOPT_INDEX);
                        // Deopt indices and trampoline PCs are increasing.
                        rt::dcheck!((*entry).deopt_index > (*previous).deopt_index);
                        rt::dcheck!((*entry).trampoline > (*previous).trampoline);
                        // Trampoline PCs are larger than regular PCs.
                        // DCHECK_GT(entry.trampoline, entries.back().pc);
                        emit_uleb(assembler, (*entry).deopt_index.wrapping_sub(last_deopt_index) as u32);
                        last_deopt_index = (*entry).deopt_index;
                        emit_uleb(assembler, (*entry).trampoline.wrapping_sub(last_trampoline) as u32);
                        last_trampoline = (*entry).trampoline;
                    }
                    // DCHECK_EQ(SafepointEntry::NO_DEOPT_INDEX, entry.deopt_index);
                    // DCHECK_EQ(SafepointEntry::NO_TRAMPOLINE_PC, entry.trampoline);
                }
                if (*this).has_tagged_registers {
                    emit_uleb(assembler, (*entry).register_indexes);
                }
                // Emit bitmaps of tagged stack slots. Note the slot list is reversed in the
                // encoding.
                encode_safepoint_entry(stack_slot_count, (*entry).common_bits, (*entry).stack_indexes_tail, assembler);
                *previous = *entry;
            }
            __deque_iterator::<CompressedEntry, *mut CompressedEntry, *mut *mut CompressedEntry>::inc::<16>(
                &raw mut begin,
            );
        }
        let byte_length = AssemblerBase::pc_offset(assembler as *const AssemblerBase).wrapping_sub(start_offset) as u32;
        let config = BitField::<u32, 0, 30, u32>::encode::<{ BitField::<u32, 0, 30, u32>::MAX }, { BIT_FIELD_SHIFT_0 }>(
            byte_length,
        ) | <BitField<bool, 30, 1>>::encode::<{ BIT_FIELD_SHIFT_30 }>((*this).has_tagged_registers)
            | <BitField<bool, 31, 1>>::encode::<{ BIT_FIELD_SHIFT_31 }>((*this).has_deopt_data);
        write_unaligned_value(
            AssemblerBase::buffer_start(assembler as *const AssemblerBase).offset(config_offset as isize) as usize,
            config,
        );
    }
}

/// Contract: Xoring the result of this function onto {a}, starting at
/// {common_prefix_bits}, yields a vector with the same bits set as {b}.
/// We consider the vectors to be sets, i.e. they have no upper bound, instead
/// they are assumed to continue with 0-bits to infinity.
/// This implies that both {a} and {b} may be empty ({length() == 0}), which
/// is treated the same as an arbitrary-length vector full of 0-bits.
/// Example:
///   other:  110010100 (used_length() == 7, length() doesn't matter)
///   this:   110000000 (used_length() == 2, length() doesn't matter)
///   result:     101   (length() == 3), common_prefix_bits=4
/// For identical sets we return {nullptr} and, as an approximation of
/// "infinity", {common_prefix_bits} = kMaxUInt32.
/// For non-nullptr results, {common_prefix_bits} is a meaningful value, and
/// the {length()} of the result indicates the range containing all differing
/// bits, starting at that position.
pub unsafe fn compare_and_create_xor_patch(
    zone: *mut Zone,
    v1: *const GrowableBitVector,
    v2: *const GrowableBitVector,
    common_prefix_bits: *mut u32,
) -> *mut BitVector {
    // This function is prepared to work on overallocated GrowableBitVectors,
    // so rather than relying on {length()} we compute the actual length (i.e.
    // position of the last bit).
    let a = &raw const (*v1).bits;
    let b = &raw const (*v2).bits;
    let data_bits = BitVector::DATA_BITS;
    let data_bit_shift = BitVector::DATA_BIT_SHIFT;
    let a_length = BitVector::used_length(a);
    let b_length = BitVector::used_length(b);
    let a_word_length = a_length.wrapping_add(data_bits).wrapping_sub(1) >> data_bit_shift;
    let b_word_length = b_length.wrapping_add(data_bits).wrapping_sub(1) >> data_bit_shift;
    let max_common_bits = a_length.min(b_length);
    let max_common_words = max_common_bits.wrapping_add(data_bits).wrapping_sub(1) >> data_bit_shift;
    let mut different_word: i32 = 0;
    while different_word < max_common_words
        && *(*a).data_begin.offset(different_word as isize) == *(*b).data_begin.offset(different_word as isize)
    {
        different_word += 1;
    }
    // We may have found a difference already. Otherwise, if we reached the
    // end of one of the vectors, see if the other has any non-zero bits.
    if different_word == max_common_words {
        while different_word < b_word_length && *(*b).data_begin.offset(different_word as isize) == 0 {
            different_word += 1;
        }
        while different_word < a_word_length && *(*a).data_begin.offset(different_word as isize) == 0 {
            different_word += 1;
        }
    }
    // If the overlapping part was identical and only zeros followed in the
    // longer vector, they count as identical.
    if different_word >= b_word_length && different_word >= a_word_length {
        *common_prefix_bits = MAX_UINT32;
        return ptr::null_mut();
    }
    // Otherwise we must have found a word that differs.
    let mut a_word: usize =
        if different_word < a_word_length { *(*a).data_begin.offset(different_word as isize) } else { 0 };
    let mut b_word: usize =
        if different_word < b_word_length { *(*b).data_begin.offset(different_word as isize) } else { 0 };
    rt::dcheck!(a_word != b_word);
    let mut diff = a_word ^ b_word;
    let different_bit = count_trailing_zeros(diff) as i32;
    *common_prefix_bits = different_word.wrapping_mul(data_bits).wrapping_add(different_bit) as u32;
    // Find the last difference.
    // If the vectors have different lengths, then the end of the longer one
    // is the last difference. Otherwise, skip any identical tails.
    let result_end: i32 = if a_length != b_length {
        a_length.max(b_length)
    } else {
        let highest_bit = a_length.wrapping_sub(1);
        let mut result_end_word = highest_bit >> data_bit_shift;
        while *(*a).data_begin.offset(result_end_word as isize) == *(*b).data_begin.offset(result_end_word as isize) {
            result_end_word = result_end_word.wrapping_sub(1);
        }
        a_word = *(*a).data_begin.offset(result_end_word as isize);
        b_word = *(*b).data_begin.offset(result_end_word as isize);
        rt::dcheck!(a_word != b_word);
        diff = a_word ^ b_word;
        let identical_tail = count_leading_zeros_usize(diff) as i32;
        // DCHECK_GE(result_end, *common_prefix_bits);
        result_end_word.wrapping_add(1).wrapping_mul(data_bits).wrapping_sub(identical_tail)
    };
    // Allocate and populate the result.
    let suffix_length = result_end.wrapping_sub(*common_prefix_bits as i32);
    rt::dcheck!(suffix_length != 0);
    let result = Zone::make_bit_vector(zone, suffix_length, zone);
    let result_words = BitVector::data_length(result);
    if different_bit == 0 {
        for i in 0..result_words {
            let read_i = different_word.wrapping_add(i);
            a_word = if read_i < a_word_length { *(*a).data_begin.offset(read_i as isize) } else { 0 };
            b_word = if read_i < b_word_length { *(*b).data_begin.offset(read_i as isize) } else { 0 };
            *(*result).data_begin.offset(i as isize) = a_word ^ b_word;
        }
    } else {
        a_word = if different_word < a_word_length { *(*a).data_begin.offset(different_word as isize) } else { 0 };
        b_word = if different_word < b_word_length { *(*b).data_begin.offset(different_word as isize) } else { 0 };
        let mut carry = (a_word ^ b_word).wrapping_shr(different_bit as u32);
        let left_shift = data_bits.wrapping_sub(different_bit);
        for i in 0..result_words {
            let read_i = different_word.wrapping_add(i).wrapping_add(1);
            a_word = if read_i < a_word_length { *(*a).data_begin.offset(read_i as isize) } else { 0 };
            b_word = if read_i < b_word_length { *(*b).data_begin.offset(read_i as isize) } else { 0 };
            let word = a_word ^ b_word;
            *(*result).data_begin.offset(i as isize) = carry | word.wrapping_shl(left_shift as u32);
            carry = word.wrapping_shr(different_bit as u32);
        }
    }
    result
}
