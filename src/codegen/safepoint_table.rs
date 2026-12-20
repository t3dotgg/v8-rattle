// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/safepoint-table.cc, src/codegen/safepoint-table.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::fill::fill_u8_ptr_i32;
use crate::lib::__memory::unique_ptr::unique_ptr_u8_array;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::deque::{__Cr_deque_ed089, __Cr_op_eq_T_T_4611b, __deque_iterator_CompressedEntry_701e};
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::source_location::{__Cr_source_location___impl_value_e91f5, source_location};
use crate::lib::string_view::basic_string_view;
use crate::src::base::bit_field::{
    BitField_bool_30_1, BitField_bool_31_1, BitField_u32_0_30, base_kShift_185f4, base_kShift_b0fcb, base_kShift_ef6c2,
};
use crate::src::base::bits::{CountLeadingZeros32, CountTrailingZeros_usize_64};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::{Memory, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::base::unique_array::{UniqueArray, base_UniqueCopyOf_T_189_36b79};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::safepoint_table_base::{
    SafepointEntryBase, SafepointTableBuilderBase, kSafepointTableStackSlotsOffset,
};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{kBitsPerByte, kIntSize, kMaxUInt32, kSystemPointerSize, kUInt32Size};
use crate::src::copies::base::bits::CountLeadingZeros_usize_64;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::utils::bit_vector::{BitVector, BitVector_IteratorBase, BitVector_ReverseIterator, GrowableBitVector};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneDeque;

/// Chosen for convenience.
/// PCs start at 1 to make deduplicated early entries count as initialized.
/// Deopt indices start at -1 because a delta of 0 has special meaning (namely
/// "this entry has no deopt index"), and a real index of 0 should be encodable
/// (with delta=1).
pub const kImplicitStartPC: i32 = 1;

pub const kImplicitStartDeoptIndex: i32 = -1;

pub const kImplicitStartTrampoline: i32 = 0;

impl SafepointTable {
    pub unsafe fn ctor_Isolate_ptr_usize_Tagged_Code(
        this: *mut Self,
        isolate: *mut Isolate,
        pc: usize,
        code: internal_Tagged_c3d49<Code>,
    ) {
        Self::ctor_usize(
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
        Self::ctor_usize(
            this,
            GcSafeCode::InstructionStart(code.op_arrow(), isolate, pc),
            GcSafeCode::safepoint_table_address(code.op_arrow()),
        );
    }

    pub unsafe fn ctor(this: *mut Self, code: *const WasmCode) {
        Self::ctor_usize(
            this,
            WasmCode::instruction_start(code),
            WasmCode::instruction_start(code).wrapping_add(WasmCode::safepoint_table_offset(code) as usize),
        );
    }

    pub unsafe fn ctor_usize(this: *mut Self, instruction_start: usize, safepoint_table_address: usize) {
        (*this).instruction_start_ = instruction_start;
        (*this).safepoint_table_address_ = safepoint_table_address as *const u8;
        (*this).stack_slots_ = *Memory::<u32>(safepoint_table_address.wrapping_add(Self::kStackSlotsOffset as usize));
        (*this).byte_length_ =
            BitField_u32_0_30::base_decode_u32_f0a0f::<{ BitField_u32_0_30::base_kMask_7d606 }, { base_kShift_185f4 }>(
                *Memory::<u32>(safepoint_table_address.wrapping_add(Self::kConfigOffset as usize)),
            );
        (*this).has_tagged_registers_ =
            BitField_bool_30_1::base_decode_u32_37bc9::<{ BitField_bool_30_1::base_kMask_4f662 }>(*Memory::<u32>(
                safepoint_table_address.wrapping_add(Self::kConfigOffset as usize),
            ));
        (*this).has_deopt_data_ = BitField_bool_31_1::base_decode_u32_37bc9::<{ BitField_bool_31_1::base_kMask_689f1 }>(
            *Memory::<u32>(safepoint_table_address.wrapping_add(Self::kConfigOffset as usize)),
        );
        (*this).end_ = (*this).safepoint_table_address_.offset((*this).byte_length_ as isize);
        (*this).entry_ = SafepointEntry::new();
        Self::ResetIteration(this);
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
    let v_1 = *ptr;
    *ptr = v_1.add(1);
    let mut byte = *v_1;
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
pub const kMinSkipBits: i32 = 7;

pub unsafe fn EncodeSafepointEntry(
    stack_slot_count: i32,
    common_prefix: u32,
    patch: *const BitVector,
    assembler: *mut Assembler,
) {
    if patch.is_null() {
        Assembler::db(assembler, 0);
        return;
    }
    // The extra -1 ensures that the highest index is mapped to 0.
    let flip = EncodeSafepointEntry_Lambda { stack_slot_count };
    let tail_bits = (stack_slot_count as u32).wrapping_sub(common_prefix);
    let tail_bytes = tail_bits.wrapping_add(kBitsPerByte as u32).wrapping_sub(1) / kBitsPerByte as u32;
    let mut skipped_bits = tail_bits.wrapping_sub(BitVector::length(patch) as u32);
    // Estimate the sizes of both encoding possibilities. These are
    // approximations because we assume that all counts fit into one LEB byte.
    // If they don't, then the overall size will be so large that the estimate
    // being off by one doesn't really change the picture.
    let byte_for_length: i32 = 1;
    let approx_bytes_full_encoding = byte_for_length.wrapping_add(tail_bytes as i32);
    let mut bytes_for_skip: i32 = 0;
    let mut leb_payload_bits = BitVector::length(patch);
    if skipped_bits >= kMinSkipBits as u32 {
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
        let mut end_of_current = kBitsPerByte;
        let mut current: u8 = 0;
        while !BitVector_IteratorBase::op_eq(&raw const it.base, &raw const end.base) {
            let bit = EncodeSafepointEntry_Lambda::call(
                &raw const flip,
                (common_prefix as i32).wrapping_add(BitVector_IteratorBase::op_deref(&raw const it.base)),
            );
            while bit >= end_of_current {
                Assembler::db(assembler, current);
                current = 0;
                end_of_current = end_of_current.wrapping_add(kBitsPerByte);
            }
            current |= 1i32.wrapping_shl((bit % kBitsPerByte) as u32) as u8;
            BitVector_ReverseIterator::op_inc(&raw mut it);
        }
        Assembler::db(assembler, current);
        return;
    }
    // Compact encoding.
    if skipped_bits >= kMinSkipBits as u32 {
        let encoded_skipped_bits = skipped_bits.wrapping_sub(kMinSkipBits as u32);
        emit_uleb(assembler, (encoded_skipped_bits << 2) | 3);
    } else {
        skipped_bits = 0;
    }
    let mut current: u8 = 1;
    // tag size
    let mut start_of_current = skipped_bits.wrapping_sub(2) as i32;
    let mut end_of_current = start_of_current.wrapping_add(7);
    while !BitVector_IteratorBase::op_eq(&raw const it.base, &raw const end.base) {
        let bit = EncodeSafepointEntry_Lambda::call(
            &raw const flip,
            (common_prefix as i32).wrapping_add(BitVector_IteratorBase::op_deref(&raw const it.base)),
        );
        while bit >= end_of_current {
            Assembler::db(assembler, 0x80 | current);
            current = 0;
            start_of_current = end_of_current;
            end_of_current = start_of_current.wrapping_add(7);
        }
        current |= 1i32.wrapping_shl(bit.wrapping_sub(start_of_current) as u32) as u8;
        BitVector_ReverseIterator::op_inc(&raw mut it);
    }
    Assembler::db(assembler, current);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeSafepointEntry_Lambda {
    pub stack_slot_count: i32,
}

impl EncodeSafepointEntry_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: i32) -> i32 {
        (*this).stack_slot_count.wrapping_sub(1).wrapping_sub(index)
    }
}

/// Updates {ptr} as it consumes input.
pub unsafe fn DecodeSafepointEntry_0(ptr: *mut *const u8, tagged_slots: *mut UniqueArray<u8>) {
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
    let v_1 = *ptr;
    *ptr = v_1.add(1);
    let mut byte = *v_1;
    while (byte & 0x80) != 0 {
        let v_2 = *ptr;
        *ptr = v_2.add(1);
        byte = *v_2;
    }
}

pub unsafe fn DecodeSafepointEntry_1(ptr: *mut *const u8, tagged_slots: *mut UniqueArray<u8>) {
    let first_byte = **ptr;
    if first_byte == 0 {
        *ptr = (*ptr).add(1);
        return;
    }
    let mut cursor = <UniqueArray<u8>>::data(tagged_slots);
    // Just skip the right number of bytes if actual decoding is not requested.
    // Full encoding.
    if (first_byte & 1) == 0 {
        let mut num_bytes = read_uleb(ptr) >> 1;
        while num_bytes > kSystemPointerSize as u32 {
            let mut current: usize = (cursor as *const usize).read_unaligned();
            let mut patch: usize = (*ptr as *const usize).read_unaligned();
            current ^= patch;
            (cursor as *mut usize).write_unaligned(current);
            cursor = cursor.offset(kSystemPointerSize as isize);
            *ptr = (*ptr).offset(kSystemPointerSize as isize);
            num_bytes = num_bytes.wrapping_sub(kSystemPointerSize as u32);
        }
        while num_bytes > 0 {
            let v_1 = *ptr;
            *ptr = v_1.add(1);
            *{
                let v_2 = cursor;
                cursor = v_2.add(1);
                v_2
            } ^= *v_1;
            num_bytes = num_bytes.wrapping_sub(1);
        }
        return;
    }
    // Compact encoding.
    let mut skip_bits: u32 = 0;
    if (first_byte & 3) == 3 {
        skip_bits = (read_uleb(ptr) >> 2).wrapping_add(kMinSkipBits as u32);
        if skip_bits >= kBitsPerByte as u32 {
            cursor = cursor.offset((skip_bits / kBitsPerByte as u32) as isize);
            skip_bits = skip_bits % kBitsPerByte as u32;
        }
    }
    // The first byte is special: it has the tag, so only 5 bits of payload.
    let v_3 = *ptr;
    *ptr = v_3.add(1);
    let mut patch_byte = *v_3;
    let mut patch = ((patch_byte as i32 >> 2) & 0x1F).wrapping_shl(skip_bits) as u32;
    let mut bits_in_patch = 5u32.wrapping_add(skip_bits) as i32;
    loop {
        // If we have accumulated enough bits in {patch}, apply them.
        if bits_in_patch >= kBitsPerByte {
            *{
                let v_4 = cursor;
                cursor = v_4.add(1);
                v_4
            } ^= patch as u8;
            patch = patch.wrapping_shr(kBitsPerByte as u32);
            bits_in_patch = bits_in_patch.wrapping_sub(kBitsPerByte);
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
        let v_5 = *ptr;
        *ptr = v_5.add(1);
        patch_byte = *v_5;
        patch |= ((patch_byte & 0x7F) as i32).wrapping_shl(bits_in_patch as u32) as u32;
        bits_in_patch = bits_in_patch.wrapping_add(7);
    }
}

impl SafepointTable {
    /// Iteration methods.
    pub unsafe fn ResetIteration(this: *mut Self) {
        (*this).ptr_ = (*this).safepoint_table_address_.offset(Self::kHeaderSize as isize);
        SafepointEntry::ResetTaggedSlots(&raw mut (*this).entry_, (*this).stack_slots_);
        (*this).entry_.base.pc_ = kImplicitStartPC;
        (*this).entry_.base.deopt_index_ = SafepointEntryBase::kNoDeoptIndex;
        (*this).entry_.base.trampoline_pc_ = SafepointEntryBase::kNoTrampolinePC;
        (*this).last_deopt_index_ = kImplicitStartDeoptIndex;
        (*this).last_trampoline_ = kImplicitStartTrampoline;
        (*this).next_pc_ = if Self::has_more(this) {
            (kImplicitStartPC as u32).wrapping_add(read_uleb(&raw mut (*this).ptr_))
        } else {
            kMaxUInt32
        } as i32;
    }

    pub unsafe fn Advance_0(this: *mut Self) {
        (*this).entry_.base.pc_ = (*this).next_pc_;
        if (*this).has_deopt_data_ {
            let deopt_index_delta = read_uleb(&raw mut (*this).ptr_);
            if deopt_index_delta == 0 {
                (*this).entry_.base.deopt_index_ = SafepointEntryBase::kNoDeoptIndex;
                (*this).entry_.base.trampoline_pc_ = SafepointEntryBase::kNoTrampolinePC;
            } else {
                (*this).last_deopt_index_ = (*this).last_deopt_index_.wrapping_add(deopt_index_delta as i32);
                let trampoline_delta = read_uleb(&raw mut (*this).ptr_);
                (*this).last_trampoline_ = (*this).last_trampoline_.wrapping_add(trampoline_delta as i32);
                (*this).entry_.base.deopt_index_ = (*this).last_deopt_index_;
                (*this).entry_.base.trampoline_pc_ = (*this).last_trampoline_;
            }
        }
        if (*this).has_tagged_registers_ {
            (*this).entry_.tagged_register_indexes_ = read_uleb(&raw mut (*this).ptr_);
        }
        DecodeSafepointEntry_0(&raw mut (*this).ptr_, &raw mut (*this).entry_.tagged_slots_);
        (*this).next_pc_ = if Self::has_more(this) {
            ((*this).next_pc_ as u32).wrapping_add(read_uleb(&raw mut (*this).ptr_))
        } else {
            kMaxUInt32
        } as i32;
    }

    pub unsafe fn Advance_1(this: *mut Self) {
        (*this).entry_.base.pc_ = (*this).next_pc_;
        if (*this).has_deopt_data_ {
            let deopt_index_delta = read_uleb(&raw mut (*this).ptr_);
            if deopt_index_delta == 0 {
                (*this).entry_.base.deopt_index_ = SafepointEntryBase::kNoDeoptIndex;
                (*this).entry_.base.trampoline_pc_ = SafepointEntryBase::kNoTrampolinePC;
            } else {
                (*this).last_deopt_index_ = (*this).last_deopt_index_.wrapping_add(deopt_index_delta as i32);
                let trampoline_delta = read_uleb(&raw mut (*this).ptr_);
                (*this).last_trampoline_ = (*this).last_trampoline_.wrapping_add(trampoline_delta as i32);
                (*this).entry_.base.deopt_index_ = (*this).last_deopt_index_;
                (*this).entry_.base.trampoline_pc_ = (*this).last_trampoline_;
            }
        }
        if (*this).has_tagged_registers_ {
            (*this).entry_.tagged_register_indexes_ = read_uleb(&raw mut (*this).ptr_);
        }
        DecodeSafepointEntry_1(&raw mut (*this).ptr_, &raw mut (*this).entry_.tagged_slots_);
        (*this).next_pc_ = if Self::has_more(this) {
            ((*this).next_pc_ as u32).wrapping_add(read_uleb(&raw mut (*this).ptr_))
        } else {
            kMaxUInt32
        } as i32;
    }

    pub unsafe fn FindReturnPC(this: *mut Self, pc_offset: i32) -> i32 {
        while Self::has_more(this) {
            Self::Advance_0(this);
            if (*this).entry_.base.trampoline_pc() == pc_offset || (*this).entry_.base.pc() == pc_offset {
                return (*this).entry_.base.pc();
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn FindEntryImpl_0(this: *mut Self, pc: usize) {
        // Special case: if all entries were identical to the implicit default
        // (except for their pc), they won't be stored, so we have no bytes to
        // decode. We'll take this early exit when {ResetIteration()} found
        // {!has_more()} even before decoding the first pc; we use an alternative
        // phrasing here to protect against API misuse: if some future caller calls
        // {FindEntry()} multiple times on the same {SafepointTable}, the DCHECK
        // below will tell them that they're holding it wrong, whereas if we had
        // "if (!has_more()) return" here, that would silently give wrong results.
        if (*this).ptr_ == (*this).safepoint_table_address_.offset(Self::kHeaderSize as isize) {
            return;
        }
        // We could support multiple searches, but currently we have no reason to.
        let pc_offset = pc.wrapping_sub((*this).instruction_start_) as i32;
        // This iteration is a bit tricky because:
        // (1) we can only step forward
        // (2) each step is relatively costly
        // (3) trampoline PCs are interleaved with regular PCs
        // (4) we can only return the current entry, which might already be too far.
        // For regular pc hits, we address this by decoding {next_pc_} as part of
        // the previous step. For trampoline hits, we have to restart from the
        // beginning to get back to the entry we need to return.
        // Consider the following example:
        //   pc = 10
        //   pc = 12, trampoline = 20
        //   pc = 14
        //   pc = 16, trampoline = 22
        //   pc = 18
        // When we enter this function, {next_pc_ == 10}.
        // If we're looking for:
        //   - 8: we should return immediately.
        //   - 10: we should return when entry_.pc_ == 10.
        //   - 11: we should return when next_pc_ == 12. Can be folded with case "10"
        //         into one condition: return when next_pc_ > entry_.pc_.
        //   - 19: we should return when we reach the end, because we haven't found
        //         any trampoline candidates.
        //   - 20: we should return when trampoline == 20.
        //   - 21: when we reach "trampoline == 22", we realize that we're too far,
        //         so we must restart and iterate until "trampoline == 20".
        //   - 25: when we reach the end, we realize that we're too far, so we must
        //         restart and iterate until "trampoline == 22".

        let mut trampoline_candidate: i32 = 0;
        while (*this).next_pc_ <= pc_offset && Self::has_more(this) {
            Self::Advance_0(this);
            let trampoline_pc = (*this).entry_.base.trampoline_pc();
            if trampoline_pc != SafepointEntryBase::kNoTrampolinePC {
                // In the "20" example, return now.
                if pc_offset == trampoline_pc {
                    return;
                }
                // In the "21" example, remember "trampoline == 20".
                if pc_offset >= trampoline_pc {
                    trampoline_candidate = (*this).entry_.base.trampoline_pc_;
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
        Self::ResetIteration(this);
        while (*this).entry_.base.trampoline_pc() != trampoline_candidate {
            Self::Advance_0(this);
        }
    }

    pub unsafe fn FindEntryImpl_1(this: *mut Self, pc: usize) {
        // Special case: if all entries were identical to the implicit default
        // (except for their pc), they won't be stored, so we have no bytes to
        // decode. We'll take this early exit when {ResetIteration()} found
        // {!has_more()} even before decoding the first pc; we use an alternative
        // phrasing here to protect against API misuse: if some future caller calls
        // {FindEntry()} multiple times on the same {SafepointTable}, the DCHECK
        // below will tell them that they're holding it wrong, whereas if we had
        // "if (!has_more()) return" here, that would silently give wrong results.
        if (*this).ptr_ == (*this).safepoint_table_address_.offset(Self::kHeaderSize as isize) {
            return;
        }
        // We could support multiple searches, but currently we have no reason to.
        let pc_offset = pc.wrapping_sub((*this).instruction_start_) as i32;
        // This iteration is a bit tricky because:
        // (1) we can only step forward
        // (2) each step is relatively costly
        // (3) trampoline PCs are interleaved with regular PCs
        // (4) we can only return the current entry, which might already be too far.
        // For regular pc hits, we address this by decoding {next_pc_} as part of
        // the previous step. For trampoline hits, we have to restart from the
        // beginning to get back to the entry we need to return.
        // Consider the following example:
        //   pc = 10
        //   pc = 12, trampoline = 20
        //   pc = 14
        //   pc = 16, trampoline = 22
        //   pc = 18
        // When we enter this function, {next_pc_ == 10}.
        // If we're looking for:
        //   - 8: we should return immediately.
        //   - 10: we should return when entry_.pc_ == 10.
        //   - 11: we should return when next_pc_ == 12. Can be folded with case "10"
        //         into one condition: return when next_pc_ > entry_.pc_.
        //   - 19: we should return when we reach the end, because we haven't found
        //         any trampoline candidates.
        //   - 20: we should return when trampoline == 20.
        //   - 21: when we reach "trampoline == 22", we realize that we're too far,
        //         so we must restart and iterate until "trampoline == 20".
        //   - 25: when we reach the end, we realize that we're too far, so we must
        //         restart and iterate until "trampoline == 22".

        let mut trampoline_candidate: i32 = 0;
        while (*this).next_pc_ <= pc_offset && Self::has_more(this) {
            Self::Advance_1(this);
            let trampoline_pc = (*this).entry_.base.trampoline_pc();
            if trampoline_pc != SafepointEntryBase::kNoTrampolinePC {
                // In the "20" example, return now.
                if pc_offset == trampoline_pc {
                    return;
                }
                // In the "21" example, remember "trampoline == 20".
                if pc_offset >= trampoline_pc {
                    trampoline_candidate = (*this).entry_.base.trampoline_pc_;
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
        Self::ResetIteration(this);
        while (*this).entry_.base.trampoline_pc() != trampoline_candidate {
            Self::Advance_1(this);
        }
    }

    pub unsafe fn FindEntry(this: *mut Self, pc: usize) -> *mut SafepointEntry {
        Self::FindEntryImpl_1(this, pc);
        rt::check!((*this).entry_.base.is_initialized(), V8_Fatal, c"entry_.is_initialized()");
        &raw mut (*this).entry_
    }

    /// Same, but doesn't populate the result's {tagged_slots()} to save time.
    pub unsafe fn FindEntry_NoStackSlots(this: *mut Self, pc: usize) -> *mut SafepointEntry {
        Self::FindEntryImpl_0(this, pc);
        rt::check!((*this).entry_.base.is_initialized(), V8_Fatal, c"entry_.is_initialized()");
        &raw mut (*this).entry_
    }

    pub unsafe fn Print(this: *mut Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(os, c"Safepoints (stack slots = ".as_ptr()),
                        (*this).stack_slots_,
                    ),
                    c", byte size = ".as_ptr(),
                ),
                (*this).byte_length_,
            ),
            c")\n".as_ptr(),
        );
        if !Self::has_more(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"All bits in all entries are zero, no data was stored.\n".as_ptr());
            return;
        }
        while Self::has_more(this) {
            Self::Advance_1(this);
            ostream::__Cr_op_shl_fn_912af(
                ostream::op_shl_i32(
                    ostream::__Cr_op_shl_fn_912af(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_void_ptr(
                                    os,
                                    (*this).instruction_start_.wrapping_add((*this).entry_.base.pc() as usize)
                                        as *const rt::c_void,
                                ),
                                c" ".as_ptr(),
                            ),
                            setw(6),
                        ),
                        Some(hex),
                    ),
                    (*this).entry_.base.pc(),
                ),
                Some(dec),
            );
            if !SafepointEntry::tagged_slots(&raw const (*this).entry_).empty() {
                op_shl_char_traits_i8_i8_ptr(os, c"  slots (sp->fp): ".as_ptr());
                let mut i: u32 = 0;
                let range_1 = SafepointEntry::tagged_slots(&raw const (*this).entry_);
                for bits in rt::values(range_1.begin(), range_1.end()) {
                    let mut bit: i32 = 0;
                    while bit < kBitsPerByte && i < (*this).stack_slots_ {
                        ostream::op_shl_i32(os, (bits as i32).wrapping_shr(bit as u32) & 1);
                        bit = bit.wrapping_add(1);
                        i = i.wrapping_add(1);
                    }
                }
                // The tagged slots bitfield ends at the min stack slot (rounded up to the
                // nearest byte) -- we might have some slots left over in the stack frame
                // before the fp, so print zeros for those.
                while i < (*this).stack_slots_ {
                    ostream::op_shl_i32(os, 0);
                    i = i.wrapping_add(1);
                }
            }
            if SafepointEntry::tagged_register_indexes(&raw const (*this).entry_) != 0 {
                op_shl_char_traits_i8_i8_ptr(os, c"  registers: ".as_ptr());
                let register_bits = SafepointEntry::tagged_register_indexes(&raw const (*this).entry_);
                let bits = 32u32.wrapping_sub(CountLeadingZeros32(register_bits)) as i32;
                let mut j = bits.wrapping_sub(1);
                while j >= 0 {
                    ostream::op_shl_u32(os, register_bits.wrapping_shr(j as u32) & 1);
                    j = j.wrapping_sub(1);
                }
            }
            if (*this).entry_.base.has_deoptimization_index() {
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
                                        (*this).entry_.base.deoptimization_index(),
                                    ),
                                    c" trampoline: ".as_ptr(),
                                ),
                                setw(6),
                            ),
                            Some(hex),
                        ),
                        (*this).entry_.base.trampoline_pc(),
                    ),
                    Some(dec),
                );
            }
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }
}

impl SafepointTableBuilder {
    /// Define a new safepoint for the current position in the body. The
    /// `pc_offset` parameter allows to define a different offset than the current
    /// pc_offset.
    pub unsafe fn DefineSafepoint(
        ret: *mut SafepointTableBuilder_Safepoint,
        this: *mut Self,
        assembler: *mut Assembler,
        mut pc_offset: i32,
    ) {
        pc_offset = if pc_offset != 0 {
            pc_offset
        } else {
            AssemblerBase::pc_offset_for_safepoint(assembler as *const AssemblerBase)
        };
        __Cr_swap_T_T_41_4e003::<*mut SafepointTableBuilder_EntryBuilder>(
            &raw mut (*this).current_entry_,
            &raw mut (*this).previous_entry_,
        );
        SafepointTableBuilder_EntryBuilder::Reset((*this).current_entry_, pc_offset);
        *ret = SafepointTableBuilder_Safepoint::new((*this).current_entry_, this);
    }

    pub unsafe fn Commit(this: *mut Self, safepoint: *mut SafepointTableBuilder_Safepoint) {
        let mut common_bits: u32 = 0;
        let mut stack_indexes = CompareAndCreateXorPatch(
            (*this).zone_,
            &raw const (*(*this).current_entry_).stack_indexes,
            &raw const (*(*this).previous_entry_).stack_indexes,
            &raw mut common_bits,
        );
        // There's no differing suffix if all bits were identical.
        __Cr_deque_ed089::<SafepointTableBuilder_CompressedEntry>::emplace_back_i32_ref_u32_ref_2b67(
            &raw mut (*this).entries_.base,
            &raw mut (*(*this).current_entry_).pc,
            &raw mut (*(*this).current_entry_).register_indexes,
            &raw mut common_bits,
            &raw mut stack_indexes,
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
        (*this).has_deopt_data_ = true;
        let mut it =
            __Cr_deque_ed089::<SafepointTableBuilder_CompressedEntry>::begin::<16>(&raw mut (*this).entries_.base)
                .op_add::<16>(start as isize);
        let mut index = start;
        while (*it.op_arrow()).pc != pc {
            __deque_iterator_CompressedEntry_701e::__Cr_op_inc_f0405::<16>(&raw mut it);
            index = index.wrapping_add(1);
        }
        (*it.op_arrow()).trampoline = trampoline;
        (*it.op_arrow()).deopt_index = deopt_index;
        index
    }

    /// Emit the safepoint table after the body.
    pub unsafe fn Emit(this: *mut Self, assembler: *mut Assembler, stack_slot_count: i32) {
        // Make sure the safepoint table is properly aligned. Pad with nops.
        Assembler::Align(assembler, InstructionStream::kMetadataAlignment);
        AssemblerBase::RecordComment(
            assembler as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c";;; Safepoint table.".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e91f5.p() }),
        );
        let start_offset = AssemblerBase::pc_offset(assembler as *const AssemblerBase);
        SafepointTableBuilderBase::set_safepoint_table_offset(this as *mut SafepointTableBuilderBase, start_offset);
        // Emit the table header.
        const { assert!(SafepointTable::kStackSlotsOffset == 0 * kIntSize) };
        const { assert!(SafepointTable::kConfigOffset == 1 * kIntSize) };
        const { assert!(SafepointTable::kHeaderSize == 2 * kIntSize) };
        Assembler::dd(assembler, stack_slot_count as u32);
        let config_offset = AssemblerBase::pc_offset(assembler as *const AssemblerBase);
        Assembler::dd(assembler, 0); // For "config", will be patched later.
        // Emit entries, sorted by pc offsets.
        let mut implicit_start =
            SafepointTableBuilder_CompressedEntry::new(kImplicitStartPC, 0, 0, std::ptr::null_mut::<BitVector>());
        let previous = &raw mut implicit_start;
        // These may be different from the respective {previous.foo} field because
        // they are optional fields. Here we store the last value that was present.
        let mut last_deopt_index = kImplicitStartDeoptIndex;
        let mut last_trampoline = kImplicitStartTrampoline;
        let mut begin_1 =
            __Cr_deque_ed089::<SafepointTableBuilder_CompressedEntry>::begin::<16>(&raw mut (*this).entries_.base);
        let end_1 =
            __Cr_deque_ed089::<SafepointTableBuilder_CompressedEntry>::end::<16>(&raw mut (*this).entries_.base);
        while !__Cr_op_eq_T_T_4611b::<SafepointTableBuilder_CompressedEntry>(begin_1, end_1) {
            'next: {
                let entry = begin_1.op_deref() as *const SafepointTableBuilder_CompressedEntry;
                // Entries are ordered by PC.
                // Skip identical (except for PC) entries. Note: this could end up
                // skipping all entries, if they're all identical to {implicit_start}!
                // The {SafepointTable} decoder can handle that.
                if (*entry).deopt_index == (*previous).deopt_index
                    && (*entry).register_indexes == (*previous).register_indexes
                    && (*entry).stack_indexes_tail.is_null()
                {
                    break 'next;
                }
                emit_uleb(assembler, (*entry).pc.wrapping_sub((*previous).pc) as u32);
                if (*this).has_deopt_data_ {
                    if (*entry).trampoline == SafepointEntryBase::kNoTrampolinePC {
                        // An entry either has trampoline and deopt index, or none of the two.
                        Assembler::db(assembler, 0);
                    } else {
                        // Deopt indices and trampoline PCs are increasing.
                        // Trampoline PCs are larger than regular PCs.
                        emit_uleb(assembler, (*entry).deopt_index.wrapping_sub(last_deopt_index) as u32);
                        last_deopt_index = (*entry).deopt_index;
                        emit_uleb(assembler, (*entry).trampoline.wrapping_sub(last_trampoline) as u32);
                        last_trampoline = (*entry).trampoline;
                    }
                }
                if (*this).has_tagged_registers_ {
                    emit_uleb(assembler, (*entry).register_indexes);
                }
                // Emit bitmaps of tagged stack slots. Note the slot list is reversed in the
                // encoding.
                EncodeSafepointEntry(stack_slot_count, (*entry).common_bits, (*entry).stack_indexes_tail, assembler);
                *previous = *entry;
            }
            __deque_iterator_CompressedEntry_701e::__Cr_op_inc_f0405::<16>(&raw mut begin_1);
        }
        let byte_length = AssemblerBase::pc_offset(assembler as *const AssemblerBase).wrapping_sub(start_offset) as u32;
        let config =
            BitField_u32_0_30::base_encode_u32_83011::<{ BitField_u32_0_30::base_kMax_bec4f }, { base_kShift_185f4 }>(
                byte_length,
            ) | BitField_bool_30_1::base_encode_bool_2f93b::<{ base_kShift_ef6c2 }>((*this).has_tagged_registers_)
                | BitField_bool_31_1::base_encode_bool_2f93b::<{ base_kShift_b0fcb }>((*this).has_deopt_data_);
        base_WriteUnalignedValue_usize_T_53_e5471::<u32>(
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
///   other:  110010100 (UsedLength() == 7, length() doesn't matter)
///   this:   110000000 (UsedLength() == 2, length() doesn't matter)
///   result:     101   (length() == 3), common_prefix_bits=4
/// For identical sets we return {nullptr} and, as an approximation of
/// "infinity", {common_prefix_bits} = kMaxUInt32.
/// For non-nullptr results, {common_prefix_bits} is a meaningful value, and
/// the {length()} of the result indicates the range containing all differing
/// bits, starting at that position.
pub unsafe fn CompareAndCreateXorPatch(
    zone: *mut Zone,
    v1: *const GrowableBitVector,
    v2: *const GrowableBitVector,
    common_prefix_bits: *mut u32,
) -> *mut BitVector {
    // This function is prepared to work on overallocated GrowableBitVectors,
    // so rather than relying on {length()} we compute the actual length (i.e.
    // position of the last bit).
    let a = &raw const (*v1).bits_;
    let b = &raw const (*v2).bits_;
    let kDataBits = BitVector::kDataBits;
    let kDataBitShift = BitVector::kDataBitShift;
    let a_length = BitVector::UsedLength(a);
    let b_length = BitVector::UsedLength(b);
    let a_word_length = a_length.wrapping_add(kDataBits).wrapping_sub(1).wrapping_shr(kDataBitShift as u32);
    let b_word_length = b_length.wrapping_add(kDataBits).wrapping_sub(1).wrapping_shr(kDataBitShift as u32);
    let max_common_bits = a_length.min(b_length);
    let max_common_words = max_common_bits.wrapping_add(kDataBits).wrapping_sub(1).wrapping_shr(kDataBitShift as u32);
    let mut different_word: i32 = 0;
    while different_word < max_common_words
        && *(*a).data_begin_.offset(different_word as isize) == *(*b).data_begin_.offset(different_word as isize)
    {
        different_word = different_word.wrapping_add(1);
    }
    // We may have found a difference already. Otherwise, if we reached the
    // end of one of the vectors, see if the other has any non-zero bits.
    if different_word == max_common_words {
        while different_word < b_word_length && *(*b).data_begin_.offset(different_word as isize) == 0 {
            different_word = different_word.wrapping_add(1);
        }
        while different_word < a_word_length && *(*a).data_begin_.offset(different_word as isize) == 0 {
            different_word = different_word.wrapping_add(1);
        }
    }
    // If the overlapping part was identical and only zeros followed in the
    // longer vector, they count as identical.
    if different_word >= b_word_length && different_word >= a_word_length {
        *common_prefix_bits = kMaxUInt32;
        return std::ptr::null_mut::<BitVector>();
    }
    // Otherwise we must have found a word that differs.
    let mut a_word: usize =
        if different_word < a_word_length { *(*a).data_begin_.offset(different_word as isize) } else { 0 };
    let mut b_word: usize =
        if different_word < b_word_length { *(*b).data_begin_.offset(different_word as isize) } else { 0 };
    let mut diff = a_word ^ b_word;
    let different_bit = CountTrailingZeros_usize_64(diff) as i32;
    *common_prefix_bits = different_word.wrapping_mul(kDataBits).wrapping_add(different_bit) as u32;
    // Find the last difference.
    // If the vectors have different lengths, then the end of the longer one
    // is the last difference. Otherwise, skip any identical tails.
    let result_end: i32 = if a_length != b_length {
        a_length.max(b_length)
    } else {
        let highest_bit = a_length.wrapping_sub(1);
        let mut result_end_word = highest_bit.wrapping_shr(kDataBitShift as u32);
        while *(*a).data_begin_.offset(result_end_word as isize) == *(*b).data_begin_.offset(result_end_word as isize) {
            result_end_word = result_end_word.wrapping_sub(1);
        }
        a_word = *(*a).data_begin_.offset(result_end_word as isize);
        b_word = *(*b).data_begin_.offset(result_end_word as isize);
        diff = a_word ^ b_word;
        let identical_tail = CountLeadingZeros_usize_64(diff) as i32;
        result_end_word.wrapping_add(1).wrapping_mul(kDataBits).wrapping_sub(identical_tail)
    };
    // Allocate and populate the result.
    let suffix_length = result_end.wrapping_sub(*common_prefix_bits as i32);
    let result = Zone::New_BitVector(zone, suffix_length, zone);
    let result_words = BitVector::data_length(result);
    if different_bit == 0 {
        for i in 0..result_words {
            let read_i = different_word.wrapping_add(i);
            a_word = if read_i < a_word_length { *(*a).data_begin_.offset(read_i as isize) } else { 0 };
            b_word = if read_i < b_word_length { *(*b).data_begin_.offset(read_i as isize) } else { 0 };
            *(*result).data_begin_.offset(i as isize) = a_word ^ b_word;
        }
    } else {
        a_word = if different_word < a_word_length { *(*a).data_begin_.offset(different_word as isize) } else { 0 };
        b_word = if different_word < b_word_length { *(*b).data_begin_.offset(different_word as isize) } else { 0 };
        let mut carry = (a_word ^ b_word).wrapping_shr(different_bit as u32);
        let left_shift = kDataBits.wrapping_sub(different_bit);
        for i in 0..result_words {
            let read_i = different_word.wrapping_add(i).wrapping_add(1);
            a_word = if read_i < a_word_length { *(*a).data_begin_.offset(read_i as isize) } else { 0 };
            b_word = if read_i < b_word_length { *(*b).data_begin_.offset(read_i as isize) } else { 0 };
            let word = a_word ^ b_word;
            *(*result).data_begin_.offset(i as isize) = carry | word.wrapping_shl(left_shift as u32);
            carry = word.wrapping_shr(different_bit as u32);
        }
    }
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointEntry {
    pub base: SafepointEntryBase,
    pub tagged_register_indexes_: u32,
    pub tagged_slots_: UniqueArray<u8>,
}

impl SafepointEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: SafepointEntryBase::new(),
            tagged_register_indexes_: 0,
            tagged_slots_: <UniqueArray<u8>>::base_new_491a7(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::ReleaseData(this);
        <UniqueArray<u8>>::base_dtor_4cf7b(&raw mut (*this).tagged_slots_);
    }

    #[inline]
    pub unsafe fn tagged_register_indexes(this: *const Self) -> u32 { (*this).tagged_register_indexes_ }

    #[inline]
    pub unsafe fn tagged_slots(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::base_new_T_59_166bb(<UniqueArray<u8>>::base_as_span_const_05b4d(
            &raw const (*this).tagged_slots_,
        ))
    }

    /// For clearing cache entries.
    #[inline]
    pub unsafe fn ReleaseData(this: *mut Self) {
        &mut rt::scoped(<UniqueArray<u8>>::base_ReleaseData_a075d(&raw mut (*this).tagged_slots_)).0
            as *mut unique_ptr_u8_array;
    }

    #[inline]
    pub unsafe fn CopyFrom(this: *mut Self, src: *const Self) {
        *(this as *mut SafepointEntryBase) = (*src).base;
        (*this).tagged_register_indexes_ = (*src).tagged_register_indexes_;
        &mut rt::scoped(<UniqueArray<u8>>::base_ReleaseData_a075d(&raw mut (*this).tagged_slots_)).0
            as *mut unique_ptr_u8_array;
        {
            rt::temp!(t_1, UniqueArray<u8>);
            base_UniqueCopyOf_T_189_36b79::<u8>(t_1.p(), Self::tagged_slots(src));
            <UniqueArray<u8>>::base_op_assign_T_85_a9415(&raw mut (*this).tagged_slots_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ResetTaggedSlots(this: *mut Self, num_tagged_slots: u32) {
        let num_bytes =
            (num_tagged_slots.wrapping_add(kBitsPerByte as u32).wrapping_sub(1) / kBitsPerByte as u32) as usize;
        if <UniqueArray<u8>>::size(&raw const (*this).tagged_slots_) == 0 {
            {
                rt::temp!(t_1, UniqueArray<u8>);
                <UniqueArray<u8>>::base_New_usize_ecb4d(t_1.p(), num_bytes);
                <UniqueArray<u8>>::base_op_assign_T_85_a9415(&raw mut (*this).tagged_slots_, t_1.live());
            }
        } else {
            fill_u8_ptr_i32(
                <UniqueArray<u8>>::begin(&raw const (*this).tagged_slots_),
                <UniqueArray<u8>>::base_end_const_b725b(&raw const (*this).tagged_slots_),
                &0,
            );
        }
        (*this).tagged_register_indexes_ = 0;
    }
}

/// A wrapper class for accessing the safepoint table embedded into the
/// InstructionStream object.
/// This is a "one-shot" object: any of its UpperCamelCase methods consume it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTable {
    pub instruction_start_: usize,
    /// Safepoint table layout.
    pub safepoint_table_address_: *const u8,
    pub stack_slots_: u32,
    /// Includes header.
    pub byte_length_: u32,
    pub has_tagged_registers_: bool,
    pub has_deopt_data_: bool,
    /// Iteration support.
    pub ptr_: *const u8,
    pub end_: *const u8,
    pub entry_: SafepointEntry,
    /// Potentially different from the corresponding fields in {entry_}, because
    /// they're optional. In these standalone fields we store the last existing
    /// value.
    pub last_deopt_index_: i32,
    pub last_trampoline_: i32,
    /// Iteration terminates when the next pc would be too large, so we pre-fetch
    /// that.
    pub next_pc_: i32,
}
const _: () = assert!(SafepointTable::kStackSlotsOffset == kSafepointTableStackSlotsOffset);

impl rt::Destroy for SafepointTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafepointTable) { SafepointTable::dtor(this) }
}

impl SafepointTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SafepointEntry::dtor(&raw mut (*this).entry_); }

    #[inline]
    pub unsafe fn stack_slots(this: *const Self) -> i32 { (*this).stack_slots_ as i32 }

    #[inline]
    pub unsafe fn ForTest(ret: *mut Self, instruction_start: usize, safepoint_table_address: usize) {
        Self::ctor_usize(ret, instruction_start, safepoint_table_address);
    }
}

pub type SafepointTable_Enum = i32;
impl SafepointTable {
    pub const FIELD_LIST_StartOffset: SafepointTable_Enum = 0 - 1;
    pub const kStackSlotsOffset: SafepointTable_Enum = 0;
    pub const kStackSlotsOffsetEnd: SafepointTable_Enum =
        (Self::kStackSlotsOffset as usize + size_of::<u32>() - 1) as i32;
    pub const kConfigOffset: SafepointTable_Enum = Self::kStackSlotsOffsetEnd + 1;
    pub const kConfigOffsetEnd: SafepointTable_Enum = (Self::kConfigOffset as usize + kUInt32Size as usize - 1) as i32;
    pub const kHeaderSize: SafepointTable_Enum = Self::kConfigOffsetEnd + 1;
    pub const kHeaderSizeEnd: SafepointTable_Enum = (Self::kHeaderSize as usize + 0 - 1) as i32;

    #[inline]
    pub unsafe fn has_more(this: *const Self) -> bool { (*this).ptr_ < (*this).end_ }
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
// Callers start by calling {DefineSafepoint()}, and in the returned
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
// that to the {SafepointTableBuilder}'s list of {entries_} as a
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
// Callers may then call {UpdateDeoptimizationInfo()} as needed to complete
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
    pub scratch_entry1_: SafepointTableBuilder_EntryBuilder,
    pub scratch_entry2_: SafepointTableBuilder_EntryBuilder,
    pub current_entry_: *mut SafepointTableBuilder_EntryBuilder,
    pub previous_entry_: *mut SafepointTableBuilder_EntryBuilder,
    pub entries_: ZoneDeque<SafepointTableBuilder_CompressedEntry>,
    pub has_deopt_data_: bool,
    pub has_tagged_registers_: bool,
    pub zone_: *mut Zone,
}

impl rt::Destroy for SafepointTableBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafepointTableBuilder) { SafepointTableBuilder::dtor(this) }
}

impl SafepointTableBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneDeque::<SafepointTableBuilder_CompressedEntry>::dtor::<16, 16>(&raw mut (*this).entries_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableBuilder_EntryBuilder {
    pub pc: i32,
    pub register_indexes: u32,
    pub stack_indexes: GrowableBitVector,
}

impl SafepointTableBuilder_EntryBuilder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { GrowableBitVector::ctor(&raw mut (*this).stack_indexes); }

    #[inline]
    pub unsafe fn Reset(this: *mut Self, new_pc: i32) {
        (*this).pc = new_pc;
        GrowableBitVector::Clear(&raw mut (*this).stack_indexes);
        (*this).register_indexes = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableBuilder_CompressedEntry {
    pub pc: i32,
    pub deopt_index: i32,
    pub trampoline: i32,
    pub register_indexes: u32,
    pub common_bits: u32,
    pub stack_indexes_tail: *mut BitVector,
}

impl SafepointTableBuilder_CompressedEntry {
    #[inline]
    pub unsafe fn new(pc: i32, register_indexes: u32, common_bits: u32, stack_indexes_tail: *mut BitVector) -> Self {
        Self {
            pc,
            deopt_index: SafepointEntryBase::kNoDeoptIndex,
            trampoline: SafepointEntryBase::kNoTrampolinePC,
            register_indexes,
            common_bits,
            stack_indexes_tail,
        }
    }
}

impl SafepointTableBuilder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        *(this as *mut SafepointTableBuilderBase) = SafepointTableBuilderBase::new();
        SafepointTableBuilder_EntryBuilder::ctor(&raw mut (*this).scratch_entry1_);
        SafepointTableBuilder_EntryBuilder::ctor(&raw mut (*this).scratch_entry2_);
        (*this).current_entry_ = &raw mut (*this).scratch_entry1_;
        (*this).previous_entry_ = &raw mut (*this).scratch_entry2_;
        (*this).entries_ = ZoneDeque::<SafepointTableBuilder_CompressedEntry>::new_Zone_ptr(zone);
        (*this).has_deopt_data_ = false;
        (*this).has_tagged_registers_ = false;
        (*this).zone_ = zone;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableBuilder_Safepoint {
    pub entry_: *mut SafepointTableBuilder_EntryBuilder,
    pub table_: *mut SafepointTableBuilder,
}

impl rt::Destroy for SafepointTableBuilder_Safepoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafepointTableBuilder_Safepoint) { SafepointTableBuilder_Safepoint::dtor(this) }
}

impl SafepointTableBuilder_Safepoint {
    #[inline]
    pub unsafe fn DefineTaggedStackSlot(this: *mut Self, index: i32) {
        // Note it is only valid to specify stack slots here that are *not* in
        // the fixed part of the frame (e.g. argc, target, context, stored rbp,
        // return address). Frame iteration handles the fixed part of the frame
        // with custom code, see Turbofan::Iterate.
        GrowableBitVector::Add(&raw mut (*(*this).entry_).stack_indexes, index, (*(*this).table_).zone_);
    }

    #[inline]
    pub unsafe fn DefineTaggedStackSlots(this: *mut Self, indexes: *const GrowableBitVector) {
        GrowableBitVector::Add_GrowableBitVector_ref(
            &raw mut (*(*this).entry_).stack_indexes,
            indexes,
            (*(*this).table_).zone_,
        );
    }

    #[inline]
    pub unsafe fn DefineTaggedRegister(this: *mut Self, reg_code: i32) {
        (*(*this).entry_).register_indexes |= 1u32.wrapping_shl(reg_code as u32);
        (*(*this).table_).has_tagged_registers_ = true;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SafepointTableBuilder::Commit((*this).table_, this); }

    #[inline]
    pub unsafe fn new(entry: *mut SafepointTableBuilder_EntryBuilder, table: *mut SafepointTableBuilder) -> Self {
        Self { entry_: entry, table_: table }
    }
}
