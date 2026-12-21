// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-macro-assembler.cc, src/regexp/regexp-macro-assembler.h

use std::ptr;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{UnorderedMapFixedUInt16Array, eq};
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::hash_combine_with_3_args;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::vector::{Vector, array_vector};
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::MAX_UINT16;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::simulator::GeneratedCodeI32;
use crate::src::execution::stack_guard::InterruptLevel;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::{cast, sbx_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedUInt16Array};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData};
use crate::src::objects::objects::{CastTraitsIrRegExpData, Object};
use crate::src::objects::oddball_predicates::is_exception_hole_object;
use crate::src::objects::string::{ConsString, InternalizedString, SlicedString, String, StringShape, ThinString};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::regexp::regexp::RegExpCallOrigin;
use crate::src::regexp::regexp_ast::{CharacterRange, StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_macro_assembler_arch::UNALIGNED_READ_SUPPORTED;
use crate::src::regexp::regexp_stack::Stack;
use crate::src::regexp::special_case::{CaseFolding, CaseFoldingMode};
use crate::src::regexp::x64::regexp_macro_assembler_x64::RegExpMacroAssemblerX64;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneUnorderedMapFixedUInt16Array;
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::MAX_INT, src::common::globals::MAX_UINT32,
    src::objects::heap_object::is_external_string_heap_object, src::objects::heap_object::is_seq_string_heap_object,
};

pub const LEAD_SURROGATE_START: u32 = 0xd800;

pub const LEAD_SURROGATE_END: u32 = 0xdbff;

pub const TRAIL_SURROGATE_START: u32 = 0xdc00;

pub const TRAIL_SURROGATE_END: u32 = 0xdfff;

pub const NON_BMP_START: u32 = 0x10000;

pub const NON_BMP_END: u32 = 0x10ffff;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssembler {
    pub vptr: Ptr<rt::Table>,
    pub backtrack_limit: u32,
    pub can_fallback: bool,
    pub backtrack_stack_used: bool,
    pub reads_initial_character: bool,
    pub always_written_registers: i32,
    pub fail_label: Ptr<Label>,
    pub global_mode: RegExpMacroAssemblerGlobalMode,
    pub isolate: Ptr<Isolate>,
    pub zone: Ptr<Zone>,
    pub mode: RegExpMacroAssemblerMode,
}

/// Type of input string to generate code for.
pub type RegExpMacroAssemblerMode = u32;
impl RegExpMacroAssembler {
    pub const LATIN1: RegExpMacroAssemblerMode = 1;
    pub const UC16: RegExpMacroAssemblerMode = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskedCharacter {
    pub cp_offset: i32,
    pub value: u32,
    pub mask: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipUntilOneOfMasked3Args {
    pub bc0_cp_offset: i32,
    pub bc0_advance_by: i32,
    pub bc0_table: Handle_2<ByteArray>,
    pub bc0_nibble_table: Handle_2<ByteArray>,
    pub bc1_bounds_check_offset: i32,
    pub bc1_on_failure: Ptr<Label>,
    pub bc1_cp_offset: i32,
    pub bc2_characters: u32,
    pub bc2_mask: u32,
    pub bc3_by: i32,
    pub bc4_bounds_check_offset: i32,
    pub bc4_cp_offset: i32,
    pub bc5_characters: u32,
    pub bc5_mask: u32,
    pub bc5_on_equal: Ptr<Label>,
    pub bc6_characters: u32,
    pub bc6_mask: u32,
    pub bc6_on_equal: Ptr<Label>,
    pub bc7_characters: u32,
    pub bc7_mask: u32,
    pub fallthrough_jump_target: Ptr<Label>,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StackCheckFlag {
    NoStackLimitCheck = false as u8,
    CheckStackLimit = true as u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IrregexpImplementation {
    IA32Implementation,
    ARMImplementation,
    ARM64Implementation,
    MIPSImplementation,
    LOONG64Implementation,
    RISCVImplementation,
    RISCV32Implementation,
    S390Implementation,
    PPCImplementation,
    X64Implementation,
    BytecodeImplementation,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegExpMacroAssemblerGlobalMode {
    NOT_GLOBAL,
    GLOBAL_NO_ZERO_LENGTH_CHECK,
    GLOBAL,
    GLOBAL_UNICODE,
}

impl RegExpMacroAssembler {
    /// The implementation must be able to handle at least:
    pub const MAX_REGISTER_COUNT: i32 = 1 << 16;

    pub const MAX_REGISTER: i32 = Self::MAX_REGISTER_COUNT - 1;

    pub const MAX_CAPTURES: i32 = (Self::MAX_REGISTER - 1) / 2;

    /// Note the minimum value is chosen s.t. a negated valid offset is also a
    /// valid offset.
    pub const MAX_CP_OFFSET: i32 = (1 << 15) - 1;

    pub const MIN_CP_OFFSET: i32 = -Self::MAX_CP_OFFSET;

    pub const TABLE_SIZE_BITS: i32 = 7;

    pub const TABLE_SIZE: i32 = 1 << Self::TABLE_SIZE_BITS;

    pub const TABLE_MASK: i32 = Self::TABLE_SIZE - 1;

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn get_code(
        &self,
        re_data: DirectHandle<RegExpData>,
        flags: Flags<i32, i32, i32>,
    ) -> DirectHandle<HeapObject> {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).get_code)(
            self.p().raw(),
            rt::same_bytes(re_data),
            rt::same_bytes(flags),
        )
    }

    /// This function is called when code generation is aborted, so that
    /// the assembler could clean up internal data structures.
    #[inline]
    pub unsafe fn aborted_code_generation(&self) {}

    /// Signed cp change.
    #[inline(always)]
    pub unsafe fn advance_current_position(&self, by: i32) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).advance_current_position)(self.p().raw(), by)
    }

    /// r[reg] += by.
    #[inline(always)]
    pub unsafe fn advance_register(&self, reg: i32, by: i32) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).advance_register)(self.p().raw(), reg, by)
    }

    /// Continues execution from the position pushed on the top of the backtrack
    /// stack by an earlier push_backtrack(Label*).
    #[inline(always)]
    pub unsafe fn backtrack(&self) { ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).backtrack)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn bind(&self, label: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).bind)(self.p().raw(), label.raw())
    }

    /// Dispatch after looking the current character up in a 2-bits-per-entry
    /// map.  The destinations vector has up to 4 labels.
    #[inline(always)]
    pub unsafe fn check_character(&self, c: u32, on_equal: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_character)(self.p().raw(), c, on_equal.raw())
    }

    /// Bitwise and the current character with the given constant and then
    /// check for a match with c.
    #[inline(always)]
    pub unsafe fn check_character_after_and(&self, c: u32, and_with: u32, on_equal: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_character_after_and)(
            self.p().raw(),
            c,
            and_with,
            on_equal.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn check_character_gt(&self, limit: u16, on_greater: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_character_gt)(
            self.p().raw(),
            limit,
            on_greater.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn check_character_lt(&self, limit: u16, on_less: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_character_lt)(self.p().raw(), limit, on_less.raw())
    }

    #[inline(always)]
    pub unsafe fn check_fixed_length_loop(&self, on_tos_equals_current_position: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_fixed_length_loop)(
            self.p().raw(),
            on_tos_equals_current_position.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn check_at_start(&self, cp_offset: i32, on_at_start: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_at_start)(
            self.p().raw(),
            cp_offset,
            on_at_start.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn check_not_at_start(&self, cp_offset: i32, on_not_at_start: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_not_at_start)(
            self.p().raw(),
            cp_offset,
            on_not_at_start.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn check_not_back_reference(&self, start_reg: i32, read_backward: bool, on_no_match: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_not_back_reference)(
            self.p().raw(),
            start_reg,
            read_backward,
            on_no_match.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn check_not_back_reference_ignore_case(
        &self,
        start_reg: i32,
        read_backward: bool,
        unicode: bool,
        on_no_match: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_not_back_reference_ignore_case)(
            self.p().raw(),
            start_reg,
            read_backward,
            unicode,
            on_no_match.raw(),
        )
    }

    /// Check the current character for a match with a literal character.  If we
    /// fail to match then goto the on_failure label.  End of input always
    /// matches.  If the label is nullptr then we should pop a backtrack address
    /// off the stack and go to that.
    #[inline(always)]
    pub unsafe fn check_not_character(&self, c: u32, on_not_equal: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_not_character)(
            self.p().raw(),
            c,
            on_not_equal.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn check_not_character_after_and(&self, c: u32, and_with: u32, on_not_equal: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_not_character_after_and)(
            self.p().raw(),
            c,
            and_with,
            on_not_equal.raw(),
        )
    }

    /// Subtract a constant from the current character, then and with the given
    /// constant and then check for a match with c.
    #[inline(always)]
    pub unsafe fn check_not_character_after_minus_and(
        &self,
        c: u16,
        minus: u16,
        and_with: u16,
        on_not_equal: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_not_character_after_minus_and)(
            self.p().raw(),
            c,
            minus,
            and_with,
            on_not_equal.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn check_character_in_range(&self, from: u16, to: u16, on_in_range: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_character_in_range)(
            self.p().raw(),
            from,
            to,
            on_in_range.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn check_character_not_in_range(&self, from: u16, to: u16, on_not_in_range: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_character_not_in_range)(
            self.p().raw(),
            from,
            to,
            on_not_in_range.raw(),
        )
    }

    /// Returns true if the check was emitted, false otherwise.
    #[inline(always)]
    pub unsafe fn check_character_in_range_array(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        on_in_range: Ptr<Label>,
    ) -> bool {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_character_in_range_array)(
            self.p().raw(),
            ranges.raw(),
            on_in_range.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn check_character_not_in_range_array(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        on_not_in_range: Ptr<Label>,
    ) -> bool {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_character_not_in_range_array)(
            self.p().raw(),
            ranges.raw(),
            on_not_in_range.raw(),
        )
    }

    /// The current character (modulus the TABLE_SIZE) is looked up in the byte
    /// array, and if the found byte is non-zero, we jump to the on_bit_set label.
    #[inline(always)]
    pub unsafe fn check_bit_in_table(&self, table: Handle_2<ByteArray>, on_bit_set: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_bit_in_table)(
            self.p().raw(),
            rt::same_bytes(table),
            on_bit_set.raw(),
        )
    }

    /// Scan helpers. Each loads the character at |cp_offset| and advances the
    /// position by |advance_by| until its stop condition holds (a single char, one
    /// of two chars, a bit-table test, ...). Position on exit, which SIMD
    /// overrides must preserve:
    ///  - on_match:    stop condition held; position unadvanced, so the matching
    ///                 char is at |cp_offset| (not consumed).
    ///  - on_no_match: bounds check failed first; position left where the load at
    ///                 |cp_offset| went out of bounds, for the caller to step
    ///                 back.
    #[inline(always)]
    pub unsafe fn skip_until_bit_in_table(
        &self,
        cp_offset: i32,
        table: Handle_2<ByteArray>,
        nibble_table: Handle_2<ByteArray>,
        advance_by: i32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_bit_in_table)(
            self.p().raw(),
            cp_offset,
            rt::same_bytes(table),
            rt::same_bytes(nibble_table),
            advance_by,
            bounds_check_offset,
            on_match.raw(),
            on_no_match.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_bit_in_table_use_simd(&self, advance_by: i32) -> bool {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_bit_in_table_use_simd)(
            self.p().raw(),
            advance_by,
        )
    }

    #[inline]
    pub unsafe fn skip_until_bit_in_table_use_simd(&self, advance_by: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_and(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_char_and)(
            self.p().raw(),
            cp_offset,
            advance_by,
            character,
            mask,
            bounds_check_offset,
            on_match.raw(),
            on_no_match.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_and_use_simd(&self, advance_by: i32) -> bool {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_char_and_use_simd)(self.p().raw(), advance_by)
    }

    #[inline]
    pub unsafe fn skip_until_char_and_use_simd(&self, advance_by: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_and_simd(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_char_and_simd)(
            self.p().raw(),
            cp_offset,
            advance_by,
            character,
            mask,
            bounds_check_offset,
            on_match.raw(),
            on_no_match.raw(),
        )
    }

    #[inline]
    pub unsafe fn skip_until_char_and_simd(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_char)(
            self.p().raw(),
            cp_offset,
            advance_by,
            character,
            bounds_check_offset,
            on_match.raw(),
            on_no_match.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_use_simd(&self, advance_by: i32) -> bool {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_char_use_simd)(self.p().raw(), advance_by)
    }

    #[inline]
    pub unsafe fn skip_until_char_use_simd(&self, advance_by: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_simd(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_char_simd)(
            self.p().raw(),
            cp_offset,
            advance_by,
            character,
            bounds_check_offset,
            on_match.raw(),
            on_no_match.raw(),
        )
    }

    #[inline]
    pub unsafe fn skip_until_char_simd(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_or_char(
        &self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_char_or_char)(
            self.p().raw(),
            cp_offset,
            advance_by,
            char1,
            char2,
            bounds_check_offset,
            on_match.raw(),
            on_no_match.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_or_char_use_simd(&self, advance_by: i32) -> bool {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_char_or_char_use_simd)(
            self.p().raw(),
            advance_by,
        )
    }

    #[inline]
    pub unsafe fn skip_until_char_or_char_use_simd(&self, advance_by: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_or_char_simd(
        &self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_char_or_char_simd)(
            self.p().raw(),
            cp_offset,
            advance_by,
            char1,
            char2,
            bounds_check_offset,
            on_match.raw(),
            on_no_match.raw(),
        )
    }

    #[inline]
    pub unsafe fn skip_until_char_or_char_simd(
        &self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_gt_or_not_bit_in_table(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        table: Handle_2<ByteArray>,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_gt_or_not_bit_in_table)(
            self.p().raw(),
            cp_offset,
            advance_by,
            character,
            rt::same_bytes(table),
            bounds_check_offset,
            on_match.raw(),
            on_no_match.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_masked_pair_use_simd(&self) -> bool {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_masked_pair_use_simd)(self.p().raw())
    }

    /// Skips until the characters at both offsets have the given values under
    /// their masks. If the mask of |second| is 0, only |first| counts. Backtracks
    /// if |on_no_match| is null. There is only a version with vectors, so ask
    /// skip_until_masked_pair_use_simd first.
    #[inline]
    pub unsafe fn skip_until_masked_pair_use_simd(&self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_masked_pair(
        &self,
        first: Ptr<MaskedCharacter>,
        second: Ptr<MaskedCharacter>,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_masked_pair)(
            self.p().raw(),
            first.raw(),
            second.raw(),
            bounds_check_offset,
            on_match.raw(),
            on_no_match.raw(),
        )
    }

    #[inline]
    pub unsafe fn skip_until_masked_pair(
        &self,
        first: Ptr<MaskedCharacter>,
        second: Ptr<MaskedCharacter>,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_one_of_masked(
        &self,
        cp_offset: i32,
        advance_by: i32,
        both_chars: u32,
        both_mask: u32,
        max_offset: i32,
        chars1: u32,
        mask1: u32,
        chars2: u32,
        mask2: u32,
        on_match1: Ptr<Label>,
        on_match2: Ptr<Label>,
        on_failure: Ptr<Label>,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_one_of_masked)(
            self.p().raw(),
            cp_offset,
            advance_by,
            both_chars,
            both_mask,
            max_offset,
            chars1,
            mask1,
            chars2,
            mask2,
            on_match1.raw(),
            on_match2.raw(),
            on_failure.raw(),
        )
    }
}

impl SkipUntilOneOfMasked3Args {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bc0_cp_offset: 0,
            bc0_advance_by: 0,
            bc0_table: Handle_2::new(),
            bc0_nibble_table: Handle_2::new(),
            bc1_bounds_check_offset: 0,
            bc1_on_failure: Ptr::null(),
            bc1_cp_offset: 0,
            bc2_characters: 0,
            bc2_mask: 0,
            bc3_by: 0,
            bc4_bounds_check_offset: 0,
            bc4_cp_offset: 0,
            bc5_characters: 0,
            bc5_mask: 0,
            bc5_on_equal: Ptr::null(),
            bc6_characters: 0,
            bc6_mask: 0,
            bc6_on_equal: Ptr::null(),
            bc7_characters: 0,
            bc7_mask: 0,
            fallthrough_jump_target: Ptr::null(),
        }
    }
}

impl RegExpMacroAssembler {
    #[inline(always)]
    pub unsafe fn dyn_skip_until_one_of_masked3_use_simd(&self, args: Ptr<SkipUntilOneOfMasked3Args>) -> bool {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_one_of_masked3_use_simd)(
            self.p().raw(),
            args.raw(),
        )
    }

    #[inline]
    pub unsafe fn skip_until_one_of_masked3_use_simd(&self, args: Ptr<SkipUntilOneOfMasked3Args>) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_one_of_masked3(&self, args: Ptr<SkipUntilOneOfMasked3Args>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).skip_until_one_of_masked3)(self.p().raw(), args.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_can_table_switch_on_bits(&self) -> bool {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).can_table_switch_on_bits)(self.p().raw())
    }

    /// Dispatches on bits [shift, shift + log2(table_size)) of the current
    /// character: control continues at the code offset stored in the table at
    /// index (current_character >> shift) & (table_size - 1). table_size is a
    /// power of two. The caller later emits the table data in place via
    /// emit_table_switch_table, once every target label is bound. Only emitted
    /// when can_table_switch_on_bits() is true.
    #[inline]
    pub unsafe fn can_table_switch_on_bits(&self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_table_switch_on_bits(&self, shift: i32, table_size: i32, table: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).table_switch_on_bits)(
            self.p().raw(),
            shift,
            table_size,
            table.raw(),
        )
    }

    #[inline]
    pub unsafe fn table_switch_on_bits(&self, shift: i32, table_size: i32, table: Ptr<Label>) { unreachable!() }

    #[inline(always)]
    pub unsafe fn dyn_emit_table_switch_table(&self, table: Ptr<Label>, targets: Vector<Ptr<Label>>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).emit_table_switch_table)(
            self.p().raw(),
            table.raw(),
            targets,
        )
    }

    #[inline]
    pub unsafe fn emit_table_switch_table(&self, table: Ptr<Label>, targets: Vector<Ptr<Label>>) { unreachable!() }

    /// Checks whether the given offset from the current position is is in-bounds.
    /// May overwrite the current character.
    #[inline(always)]
    pub unsafe fn check_position(&self, cp_offset: i32, on_outside_input: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_position)(
            self.p().raw(),
            cp_offset,
            on_outside_input.raw(),
        )
    }

    /// Check whether a standard/default character class matches the current
    /// character.
    /// May clobber the current loaded character.
    #[inline(always)]
    pub unsafe fn check_special_class_ranges(&self, type_: StandardCharacterSet, on_no_match: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).check_special_class_ranges)(
            self.p().raw(),
            type_,
            on_no_match.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_bind_jump_target(&self, label: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).bind_jump_target)(self.p().raw(), label.raw())
    }

    /// Control-flow integrity:
    /// Define a jump target and bind a label.
    #[inline]
    pub unsafe fn bind_jump_target(&self, label: Ptr<Label>) { self.bind(label); }

    #[inline(always)]
    pub unsafe fn fail(&self) { ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).fail)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn go_to(&self, label: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).go_to)(self.p().raw(), label.raw())
    }

    /// Check whether a register is >= a given constant and go to a label if it
    /// is.  Backtracks instead if the label is nullptr.
    #[inline(always)]
    pub unsafe fn if_register_ge(&self, reg: i32, comparand: i32, if_ge: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).if_register_ge)(
            self.p().raw(),
            reg,
            comparand,
            if_ge.raw(),
        )
    }

    /// Check whether a register is < a given constant and go to a label if it is.
    /// Backtracks instead if the label is nullptr.
    #[inline(always)]
    pub unsafe fn if_register_lt(&self, reg: i32, comparand: i32, if_lt: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).if_register_lt)(
            self.p().raw(),
            reg,
            comparand,
            if_lt.raw(),
        )
    }

    /// Check whether a register is == to the current position and go to a
    /// label if it is.
    #[inline(always)]
    pub unsafe fn if_register_eq_pos(&self, reg: i32, if_eq: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).if_register_eq_pos)(self.p().raw(), reg, if_eq.raw())
    }

    /// Default value for bounds_check_limit.
    /// If set to this default sentinel, bounds_check_offset is computed based on
    /// `cp_offset` and `characters` using `calculate_bounds_check_offset()`.
    pub const DEFAULT_BOUNDS_CHECK_OFFSET: i32 = i32::MIN;

    #[inline(always)]
    pub unsafe fn load_current_character_impl(
        &self,
        cp_offset: i32,
        on_end_of_input: Ptr<Label>,
        check_bounds: bool,
        characters: i32,
        bounds_check_offset: i32,
    ) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).load_current_character_impl)(
            self.p().raw(),
            cp_offset,
            on_end_of_input.raw(),
            check_bounds,
            characters,
            bounds_check_offset,
        )
    }

    #[inline(always)]
    pub unsafe fn pop_current_position(&self) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).pop_current_position)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn pop_register(&self, register_index: i32) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).pop_register)(self.p().raw(), register_index)
    }

    /// Pushes the label on the backtrack stack, so that a following Backtrack
    /// will go to this label. Always checks the backtrack stack limit.
    #[inline(always)]
    pub unsafe fn push_backtrack(&self, label: Ptr<Label>) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).push_backtrack)(self.p().raw(), label.raw())
    }

    #[inline(always)]
    pub unsafe fn push_current_position(&self) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).push_current_position)(self.p().raw())
    }
}

impl StackCheckFlag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::CheckStackLimit as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl RegExpMacroAssembler {
    #[inline(always)]
    pub unsafe fn push_register(&self, register_index: i32, check_stack_limit: StackCheckFlag) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).push_register)(
            self.p().raw(),
            register_index,
            check_stack_limit as u8,
        )
    }

    #[inline(always)]
    pub unsafe fn read_current_position_from_register(&self, reg: i32) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).read_current_position_from_register)(self.p().raw(), reg)
    }

    #[inline(always)]
    pub unsafe fn read_stack_pointer_from_register(&self, reg: i32) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).read_stack_pointer_from_register)(self.p().raw(), reg)
    }

    #[inline(always)]
    pub unsafe fn set_current_position_from_end(&self, by: i32) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).set_current_position_from_end)(self.p().raw(), by)
    }

    #[inline(always)]
    pub unsafe fn set_register(&self, register_index: i32, to: i32) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).set_register)(self.p().raw(), register_index, to)
    }

    /// Return whether the matching (with a global regexp) will be restarted.
    #[inline(always)]
    pub unsafe fn succeed(&self) -> bool {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).succeed)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn write_current_position_to_register(&self, reg: i32, cp_offset: i32) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).write_current_position_to_register)(
            self.p().raw(),
            reg,
            cp_offset,
        )
    }

    #[inline(always)]
    pub unsafe fn clear_registers(&self, reg_from: i32, reg_to: i32) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).clear_registers)(self.p().raw(), reg_from, reg_to)
    }

    #[inline(always)]
    pub unsafe fn write_stack_pointer_to_register(&self, reg: i32) {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).write_stack_pointer_to_register)(self.p().raw(), reg)
    }

    #[inline(always)]
    pub unsafe fn masm(&self) -> Ptr<MacroAssembler> {
        Ptr::new(((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).masm)(self.p().raw()))
    }

    pub unsafe fn case_insensitive_compare_non_unicode_plain(p0: usize, p1: usize, p2: usize, p3: *mut Isolate) -> i32 {
        Self::case_insensitive_compare_non_unicode(p0, p1, p2, Ptr::new(p3))
    }

    pub unsafe fn case_insensitive_compare_unicode_plain(p0: usize, p1: usize, p2: usize, p3: *mut Isolate) -> i32 {
        Self::case_insensitive_compare_unicode(p0, p1, p2, Ptr::new(p3))
    }

    /// Controls after how many backtracks irregexp should abort execution.  If it
    /// can fall back to the experimental engine (see `set_can_fallback`), it will
    /// return the appropriate error code, otherwise it will return the number of
    /// matches found so far (perhaps none).
    #[inline]
    pub unsafe fn set_backtrack_limit(&self, backtrack_limit: u32) { self.m().backtrack_limit = backtrack_limit; }

    /// Set whether or not irregexp can fall back to the experimental engine on
    /// excessive backtracking.  The number of backtracks considered excessive can
    /// be controlled with set_backtrack_limit.
    #[inline]
    pub unsafe fn set_can_fallback(&self, val: bool) { self.m().can_fallback = val; }

    /// Whether any op touched the backtrack stack (a push, pop or stackpointer
    /// transfer) while emitting the body.  Set as the body emits and read back at
    /// get_code time; a pattern that never backtracks skips the backtrack stack
    /// setup and the fail label push below.
    #[inline]
    pub unsafe fn backtrack_stack_used(&self) -> bool { self.backtrack_stack_used }

    /// The fail label: the bottom-of-stack backtrack target that exhausting all
    /// real backtracks pops to fail the match.  Set once by the compiler; drivers
    /// other than the compiler (the bytecode-to-native code generator, tests)
    /// leave it unset and emit their own as part of the body.
    #[inline]
    pub unsafe fn set_fail_label(&self, label: Ptr<Label>) { self.m().fail_label = label; }

    #[inline(always)]
    pub unsafe fn dyn_prologue_pushes_fail_label(&self) -> bool {
        ((*self.p().cast::<Ptr<RegExpMacroAssemblerVtable>>()).prologue_pushes_fail_label)(self.p().raw())
    }

    /// Whether get_code pushes the fail label from the entry prologue instead of
    /// relying on the compiler's up-front push_backtrack.  Deferring lets the
    /// prologue observe the final backtrack_stack_used() and omit it for patterns
    /// that never backtrack.  Overridden by the assemblers implementing the
    /// elision (x64, arm64).
    #[inline]
    pub unsafe fn prologue_pushes_fail_label(&self) -> bool { false }

    /// Whether the code to come may read the current character before it loads
    /// one. GetCode provides the character before the start (or a newline) then.
    /// The compiler always loads characters itself.
    #[inline]
    pub unsafe fn set_reads_initial_character(&self, val: bool) { self.m().reads_initial_character = val; }

    /// Says that the registers up to {count} are never read before they are
    /// written, and always written before a match succeeds. get_code doesn't need
    /// to initialize them then. In code from the compiler this holds for the start
    /// and the end of the match.
    #[inline]
    pub unsafe fn set_always_written_registers(&self, count: i32) { self.m().always_written_registers = count; }
}

impl RegExpMacroAssemblerGlobalMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::GLOBAL_UNICODE as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl RegExpMacroAssembler {
    /// Set whether the regular expression has the global flag.  Exiting due to
    /// a failure in a global regexp may still mean success overall.
    #[inline]
    pub unsafe fn set_global_mode(&self, mode: RegExpMacroAssemblerGlobalMode) { self.m().global_mode = mode; }

    #[inline]
    pub unsafe fn global(&self) -> bool { !matches!(self.global_mode, RegExpMacroAssemblerGlobalMode::NOT_GLOBAL) }

    #[inline]
    pub unsafe fn global_with_zero_length_check(&self) -> bool {
        matches!(
            self.global_mode,
            RegExpMacroAssemblerGlobalMode::GLOBAL | RegExpMacroAssemblerGlobalMode::GLOBAL_UNICODE
        )
    }

    #[inline]
    pub unsafe fn global_unicode(&self) -> bool {
        matches!(self.global_mode, RegExpMacroAssemblerGlobalMode::GLOBAL_UNICODE)
    }

    #[inline]
    pub unsafe fn word_character_map_address() -> usize { WORD_CHARACTER_MAP.p()[0].p().raw() as usize }

    #[inline]
    pub unsafe fn word_character_map() -> Vector<u8> { array_vector::<_, 256>(WORD_CHARACTER_MAP.p()) }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    /// Byte size of chars in the string to match (decided by the Mode argument).
    #[inline]
    pub unsafe fn char_size(&self) -> i32 {
        const { assert!(Self::LATIN1 as i32 as usize == size_of::<u8>()) };
        const { assert!(Self::UC16 as i32 as usize == size_of::<u16>()) };
        self.mode() as i32
    }

    #[inline]
    pub unsafe fn char_mask(&self) -> u32 { if self.mode() == Self::LATIN1 { 0xff } else { 0xffff } }

    #[inline]
    pub unsafe fn backtrack_limit(&self) -> u32 { self.backtrack_limit }

    #[inline]
    pub unsafe fn can_fallback(&self) -> bool { self.can_fallback }

    #[inline]
    pub unsafe fn reads_initial_character(&self) -> bool { self.reads_initial_character }

    #[inline]
    pub unsafe fn always_written_registers(&self) -> i32 { self.always_written_registers }

    #[inline]
    pub unsafe fn set_backtrack_stack_used(&self) { self.m().backtrack_stack_used = true; }

    #[inline]
    pub unsafe fn fail_label(&self) -> Ptr<Label> { self.fail_label }

    /// Which mode to generate code for (LATIN1 or UC16).
    #[inline]
    pub unsafe fn mode(&self) -> RegExpMacroAssemblerMode { self.mode }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerVtable {
    pub destroy: unsafe fn(*mut RegExpMacroAssembler),
    pub delete: unsafe fn(*mut RegExpMacroAssembler),
    pub get_code: unsafe fn(*mut RegExpMacroAssembler, usize, u32) -> DirectHandle<HeapObject>,
    pub aborted_code_generation: unsafe fn(*mut RegExpMacroAssembler),
    pub advance_current_position: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub advance_register: unsafe fn(*mut RegExpMacroAssembler, i32, i32),
    pub backtrack: unsafe fn(*mut RegExpMacroAssembler),
    pub bind: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub check_character: unsafe fn(*mut RegExpMacroAssembler, u32, *mut Label),
    pub check_character_after_and: unsafe fn(*mut RegExpMacroAssembler, u32, u32, *mut Label),
    pub check_character_gt: unsafe fn(*mut RegExpMacroAssembler, u16, *mut Label),
    pub check_character_lt: unsafe fn(*mut RegExpMacroAssembler, u16, *mut Label),
    pub check_fixed_length_loop: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub check_at_start: unsafe fn(*mut RegExpMacroAssembler, i32, *mut Label),
    pub check_not_at_start: unsafe fn(*mut RegExpMacroAssembler, i32, *mut Label),
    pub check_not_back_reference: unsafe fn(*mut RegExpMacroAssembler, i32, bool, *mut Label),
    pub check_not_back_reference_ignore_case: unsafe fn(*mut RegExpMacroAssembler, i32, bool, bool, *mut Label),
    pub check_not_character: unsafe fn(*mut RegExpMacroAssembler, u32, *mut Label),
    pub check_not_character_after_and: unsafe fn(*mut RegExpMacroAssembler, u32, u32, *mut Label),
    pub check_not_character_after_minus_and: unsafe fn(*mut RegExpMacroAssembler, u16, u16, u16, *mut Label),
    pub check_character_in_range: unsafe fn(*mut RegExpMacroAssembler, u16, u16, *mut Label),
    pub check_character_not_in_range: unsafe fn(*mut RegExpMacroAssembler, u16, u16, *mut Label),
    pub check_character_in_range_array:
        unsafe fn(*mut RegExpMacroAssembler, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub check_character_not_in_range_array:
        unsafe fn(*mut RegExpMacroAssembler, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub check_bit_in_table: unsafe fn(*mut RegExpMacroAssembler, usize, *mut Label),
    pub skip_until_bit_in_table:
        unsafe fn(*mut RegExpMacroAssembler, i32, usize, usize, i32, i32, *mut Label, *mut Label),
    pub skip_until_bit_in_table_use_simd: unsafe fn(*mut RegExpMacroAssembler, i32) -> bool,
    pub skip_until_char_and: unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_and_use_simd: unsafe fn(*mut RegExpMacroAssembler, i32) -> bool,
    pub skip_until_char_and_simd: unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char: unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_use_simd: unsafe fn(*mut RegExpMacroAssembler, i32) -> bool,
    pub skip_until_char_simd: unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_or_char: unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_or_char_use_simd: unsafe fn(*mut RegExpMacroAssembler, i32) -> bool,
    pub skip_until_char_or_char_simd:
        unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_gt_or_not_bit_in_table:
        unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, usize, i32, *mut Label, *mut Label),
    pub skip_until_masked_pair_use_simd: unsafe fn(*mut RegExpMacroAssembler) -> bool,
    pub skip_until_masked_pair: unsafe fn(
        *mut RegExpMacroAssembler,
        *const MaskedCharacter,
        *const MaskedCharacter,
        i32,
        *mut Label,
        *mut Label,
    ),
    pub skip_until_one_of_masked: unsafe fn(
        *mut RegExpMacroAssembler,
        i32,
        i32,
        u32,
        u32,
        i32,
        u32,
        u32,
        u32,
        u32,
        *mut Label,
        *mut Label,
        *mut Label,
    ),
    pub skip_until_one_of_masked3_use_simd:
        unsafe fn(*mut RegExpMacroAssembler, *const SkipUntilOneOfMasked3Args) -> bool,
    pub skip_until_one_of_masked3: unsafe fn(*mut RegExpMacroAssembler, *const SkipUntilOneOfMasked3Args),
    pub can_table_switch_on_bits: unsafe fn(*mut RegExpMacroAssembler) -> bool,
    pub table_switch_on_bits: unsafe fn(*mut RegExpMacroAssembler, i32, i32, *mut Label),
    pub emit_table_switch_table: unsafe fn(*mut RegExpMacroAssembler, *mut Label, Vector<Ptr<Label>>),
    pub check_position: unsafe fn(*mut RegExpMacroAssembler, i32, *mut Label),
    pub check_special_class_ranges: unsafe fn(*mut RegExpMacroAssembler, StandardCharacterSet, *mut Label),
    pub bind_jump_target: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub fail: unsafe fn(*mut RegExpMacroAssembler),
    pub go_to: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub if_register_ge: unsafe fn(*mut RegExpMacroAssembler, i32, i32, *mut Label),
    pub if_register_lt: unsafe fn(*mut RegExpMacroAssembler, i32, i32, *mut Label),
    pub if_register_eq_pos: unsafe fn(*mut RegExpMacroAssembler, i32, *mut Label),
    pub load_current_character_impl: unsafe fn(*mut RegExpMacroAssembler, i32, *mut Label, bool, i32, i32),
    pub pop_current_position: unsafe fn(*mut RegExpMacroAssembler),
    pub pop_register: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub push_backtrack: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub push_current_position: unsafe fn(*mut RegExpMacroAssembler),
    pub push_register: unsafe fn(*mut RegExpMacroAssembler, i32, u8),
    pub read_current_position_from_register: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub read_stack_pointer_from_register: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub set_current_position_from_end: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub set_register: unsafe fn(*mut RegExpMacroAssembler, i32, i32),
    pub succeed: unsafe fn(*mut RegExpMacroAssembler) -> bool,
    pub write_current_position_to_register: unsafe fn(*mut RegExpMacroAssembler, i32, i32),
    pub clear_registers: unsafe fn(*mut RegExpMacroAssembler, i32, i32),
    pub write_stack_pointer_to_register: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub record_comment: unsafe fn(*mut RegExpMacroAssembler, string_view),
    pub masm: unsafe fn(*mut RegExpMacroAssembler) -> *mut MacroAssembler,
    pub implementation: unsafe fn(*mut RegExpMacroAssembler) -> u32,
    pub set_backtrack_limit: unsafe fn(*mut RegExpMacroAssembler, u32),
    pub set_can_fallback: unsafe fn(*mut RegExpMacroAssembler, bool),
    pub set_fail_label: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub prologue_pushes_fail_label: unsafe fn(*const RegExpMacroAssembler) -> bool,
    pub set_reads_initial_character: unsafe fn(*mut RegExpMacroAssembler, bool),
    pub set_always_written_registers: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub set_global_mode: unsafe fn(*mut RegExpMacroAssembler, u32),
}

pub static REGEXP_MACRO_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<RegExpMacroAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpMacroAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_code: |p0, p1, p2| rt::pure_virtual(),
            aborted_code_generation: |p0| unsafe { (*p0).aborted_code_generation() },
            advance_current_position: |p0, p1| rt::pure_virtual(),
            advance_register: |p0, p1, p2| rt::pure_virtual(),
            backtrack: |p0| rt::pure_virtual(),
            bind: |p0, p1| rt::pure_virtual(),
            check_character: |p0, p1, p2| rt::pure_virtual(),
            check_character_after_and: |p0, p1, p2, p3| rt::pure_virtual(),
            check_character_gt: |p0, p1, p2| rt::pure_virtual(),
            check_character_lt: |p0, p1, p2| rt::pure_virtual(),
            check_fixed_length_loop: |p0, p1| rt::pure_virtual(),
            check_at_start: |p0, p1, p2| rt::pure_virtual(),
            check_not_at_start: |p0, p1, p2| rt::pure_virtual(),
            check_not_back_reference: |p0, p1, p2, p3| rt::pure_virtual(),
            check_not_back_reference_ignore_case: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            check_not_character: |p0, p1, p2| rt::pure_virtual(),
            check_not_character_after_and: |p0, p1, p2, p3| rt::pure_virtual(),
            check_not_character_after_minus_and: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            check_character_in_range: |p0, p1, p2, p3| rt::pure_virtual(),
            check_character_not_in_range: |p0, p1, p2, p3| rt::pure_virtual(),
            check_character_in_range_array: |p0, p1, p2| rt::pure_virtual(),
            check_character_not_in_range_array: |p0, p1, p2| rt::pure_virtual(),
            check_bit_in_table: |p0, p1, p2| rt::pure_virtual(),
            skip_until_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| rt::pure_virtual(),
            skip_until_bit_in_table_use_simd: |p0, p1| unsafe { (*p0).skip_until_bit_in_table_use_simd(p1) },
            skip_until_char_and: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).skip_until_char_and(p1, p2, p3, p4, p5, Ptr::new(p6), Ptr::new(p7))
            },
            skip_until_char_and_use_simd: |p0, p1| unsafe { (*p0).skip_until_char_and_use_simd(p1) },
            skip_until_char_and_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).skip_until_char_and_simd(p1, p2, p3, p4, p5, Ptr::new(p6), Ptr::new(p7))
            },
            skip_until_char: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p0).skip_until_char(p1, p2, p3, p4, Ptr::new(p5), Ptr::new(p6))
            },
            skip_until_char_use_simd: |p0, p1| unsafe { (*p0).skip_until_char_use_simd(p1) },
            skip_until_char_simd: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p0).skip_until_char_simd(p1, p2, p3, p4, Ptr::new(p5), Ptr::new(p6))
            },
            skip_until_char_or_char: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).skip_until_char_or_char(p1, p2, p3, p4, p5, Ptr::new(p6), Ptr::new(p7))
            },
            skip_until_char_or_char_use_simd: |p0, p1| unsafe { (*p0).skip_until_char_or_char_use_simd(p1) },
            skip_until_char_or_char_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).skip_until_char_or_char_simd(p1, p2, p3, p4, p5, Ptr::new(p6), Ptr::new(p7))
            },
            skip_until_gt_or_not_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).skip_until_gt_or_not_bit_in_table(p1, p2, p3, rt::same_bytes(p4), p5, Ptr::new(p6), Ptr::new(p7))
            },
            skip_until_masked_pair_use_simd: |p0| unsafe { (*p0).skip_until_masked_pair_use_simd() },
            skip_until_masked_pair: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).skip_until_masked_pair(Ptr::new(p1), Ptr::new(p2), p3, Ptr::new(p4), Ptr::new(p5))
            },
            skip_until_one_of_masked: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12| unsafe {
                (*p0).skip_until_one_of_masked(
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                    p8,
                    p9,
                    Ptr::new(p10),
                    Ptr::new(p11),
                    Ptr::new(p12),
                )
            },
            skip_until_one_of_masked3_use_simd: |p0, p1| unsafe {
                (*p0).skip_until_one_of_masked3_use_simd(Ptr::new(p1))
            },
            skip_until_one_of_masked3: |p0, p1| unsafe { (*p0).skip_until_one_of_masked3(Ptr::new(p1)) },
            can_table_switch_on_bits: |p0| unsafe { (*p0).can_table_switch_on_bits() },
            table_switch_on_bits: |p0, p1, p2, p3| unsafe { (*p0).table_switch_on_bits(p1, p2, Ptr::new(p3)) },
            emit_table_switch_table: |p0, p1, p2| unsafe { (*p0).emit_table_switch_table(Ptr::new(p1), p2) },
            check_position: |p0, p1, p2| rt::pure_virtual(),
            check_special_class_ranges: |p0, p1, p2| rt::pure_virtual(),
            bind_jump_target: |p0, p1| unsafe { (*p0).bind_jump_target(Ptr::new(p1)) },
            fail: |p0| rt::pure_virtual(),
            go_to: |p0, p1| rt::pure_virtual(),
            if_register_ge: |p0, p1, p2, p3| rt::pure_virtual(),
            if_register_lt: |p0, p1, p2, p3| rt::pure_virtual(),
            if_register_eq_pos: |p0, p1, p2| rt::pure_virtual(),
            load_current_character_impl: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            pop_current_position: |p0| rt::pure_virtual(),
            pop_register: |p0, p1| rt::pure_virtual(),
            push_backtrack: |p0, p1| rt::pure_virtual(),
            push_current_position: |p0| rt::pure_virtual(),
            push_register: |p0, p1, p2| rt::pure_virtual(),
            read_current_position_from_register: |p0, p1| rt::pure_virtual(),
            read_stack_pointer_from_register: |p0, p1| rt::pure_virtual(),
            set_current_position_from_end: |p0, p1| rt::pure_virtual(),
            set_register: |p0, p1, p2| rt::pure_virtual(),
            succeed: |p0| rt::pure_virtual(),
            write_current_position_to_register: |p0, p1, p2| rt::pure_virtual(),
            clear_registers: |p0, p1, p2| rt::pure_virtual(),
            write_stack_pointer_to_register: |p0, p1| rt::pure_virtual(),
            record_comment: |p0, p1| rt::pure_virtual(),
            masm: |p0| rt::pure_virtual(),
            implementation: |p0| rt::pure_virtual(),
            set_backtrack_limit: |p0, p1| unsafe { (*p0).set_backtrack_limit(p1) },
            set_can_fallback: |p0, p1| unsafe { (*p0).set_can_fallback(p1) },
            set_fail_label: |p0, p1| unsafe { (*p0).set_fail_label(Ptr::new(p1)) },
            prologue_pushes_fail_label: |p0| unsafe { (*p0).prologue_pushes_fail_label() },
            set_reads_initial_character: |p0, p1| unsafe { (*p0).set_reads_initial_character(p1) },
            set_always_written_registers: |p0, p1| unsafe { (*p0).set_always_written_registers(p1) },
            set_global_mode: |p0, p1| unsafe { (*p0).set_global_mode(RegExpMacroAssemblerGlobalMode::from_raw(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeRegExpMacroAssembler {
    pub base: RegExpMacroAssembler,
    pub range_array_cache: ZoneUnorderedMapFixedUInt16Array,
}

rt::derives!(NativeRegExpMacroAssembler, base: RegExpMacroAssembler);

/// Result of calling generated native RegExp code.
/// RETRY: Something significant changed during execution, and the matching
///        should be retried from scratch.
/// EXCEPTION: Something failed during execution. If no exception has been
///            thrown, it's an internal out-of-memory, and the caller should
///            throw the exception.
/// FAILURE: Matching failed.
/// SUCCESS: Matching succeeded, and the output array has been filled with
///          capture positions.
/// FALLBACK_TO_EXPERIMENTAL: Execute the regexp on this subject using the
///                           experimental engine instead.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NativeRegExpMacroAssemblerResult {
    FAILURE,
    SUCCESS,
    EXCEPTION = -1,
    RETRY = -2,
    FALLBACK_TO_EXPERIMENTAL = -3,
}

impl NativeRegExpMacroAssemblerResult {
    pub const SMALLEST_REGEXP_RESULT: Self = Self::FALLBACK_TO_EXPERIMENTAL;
}

impl NativeRegExpMacroAssemblerResult {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::FALLBACK_TO_EXPERIMENTAL as i32 || number > Self::SUCCESS as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl NativeRegExpMacroAssembler {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, mode: RegExpMacroAssemblerMode) {
        RegExpMacroAssembler::construct(self, isolate, zone, mode);
        self.m().vptr = Ptr::new(rt::table!(NATIVE_REGEXP_MACRO_ASSEMBLER_VTABLE));
        self.range_array_cache.construct(zone, 0);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(NATIVE_REGEXP_MACRO_ASSEMBLER_VTABLE));
        self.range_array_cache.destroy();
        RegExpMacroAssembler::destroy(self);
    }

    pub unsafe fn grow_stack_plain(p0: *mut Isolate) -> usize { Self::grow_stack(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeRegExpMacroAssemblerVtable {
    pub destroy: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub delete: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub get_code: unsafe fn(*mut NativeRegExpMacroAssembler, usize, u32) -> DirectHandle<HeapObject>,
    pub aborted_code_generation: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub advance_current_position: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub advance_register: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32),
    pub backtrack: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub bind: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub check_character: unsafe fn(*mut NativeRegExpMacroAssembler, u32, *mut Label),
    pub check_character_after_and: unsafe fn(*mut NativeRegExpMacroAssembler, u32, u32, *mut Label),
    pub check_character_gt: unsafe fn(*mut NativeRegExpMacroAssembler, u16, *mut Label),
    pub check_character_lt: unsafe fn(*mut NativeRegExpMacroAssembler, u16, *mut Label),
    pub check_fixed_length_loop: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub check_at_start: unsafe fn(*mut NativeRegExpMacroAssembler, i32, *mut Label),
    pub check_not_at_start: unsafe fn(*mut NativeRegExpMacroAssembler, i32, *mut Label),
    pub check_not_back_reference: unsafe fn(*mut NativeRegExpMacroAssembler, i32, bool, *mut Label),
    pub check_not_back_reference_ignore_case: unsafe fn(*mut NativeRegExpMacroAssembler, i32, bool, bool, *mut Label),
    pub check_not_character: unsafe fn(*mut NativeRegExpMacroAssembler, u32, *mut Label),
    pub check_not_character_after_and: unsafe fn(*mut NativeRegExpMacroAssembler, u32, u32, *mut Label),
    pub check_not_character_after_minus_and: unsafe fn(*mut NativeRegExpMacroAssembler, u16, u16, u16, *mut Label),
    pub check_character_in_range: unsafe fn(*mut NativeRegExpMacroAssembler, u16, u16, *mut Label),
    pub check_character_not_in_range: unsafe fn(*mut NativeRegExpMacroAssembler, u16, u16, *mut Label),
    pub check_character_in_range_array:
        unsafe fn(*mut NativeRegExpMacroAssembler, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub check_character_not_in_range_array:
        unsafe fn(*mut NativeRegExpMacroAssembler, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub check_bit_in_table: unsafe fn(*mut NativeRegExpMacroAssembler, usize, *mut Label),
    pub skip_until_bit_in_table:
        unsafe fn(*mut NativeRegExpMacroAssembler, i32, usize, usize, i32, i32, *mut Label, *mut Label),
    pub skip_until_bit_in_table_use_simd: unsafe fn(*mut NativeRegExpMacroAssembler, i32) -> bool,
    pub skip_until_char_and:
        unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_and_use_simd: unsafe fn(*mut NativeRegExpMacroAssembler, i32) -> bool,
    pub skip_until_char_and_simd:
        unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_use_simd: unsafe fn(*mut NativeRegExpMacroAssembler, i32) -> bool,
    pub skip_until_char_simd: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_or_char:
        unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_or_char_use_simd: unsafe fn(*mut NativeRegExpMacroAssembler, i32) -> bool,
    pub skip_until_char_or_char_simd:
        unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_gt_or_not_bit_in_table:
        unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, usize, i32, *mut Label, *mut Label),
    pub skip_until_masked_pair_use_simd: unsafe fn(*mut NativeRegExpMacroAssembler) -> bool,
    pub skip_until_masked_pair: unsafe fn(
        *mut NativeRegExpMacroAssembler,
        *const MaskedCharacter,
        *const MaskedCharacter,
        i32,
        *mut Label,
        *mut Label,
    ),
    pub skip_until_one_of_masked: unsafe fn(
        *mut NativeRegExpMacroAssembler,
        i32,
        i32,
        u32,
        u32,
        i32,
        u32,
        u32,
        u32,
        u32,
        *mut Label,
        *mut Label,
        *mut Label,
    ),
    pub skip_until_one_of_masked3_use_simd:
        unsafe fn(*mut NativeRegExpMacroAssembler, *const SkipUntilOneOfMasked3Args) -> bool,
    pub skip_until_one_of_masked3: unsafe fn(*mut NativeRegExpMacroAssembler, *const SkipUntilOneOfMasked3Args),
    pub can_table_switch_on_bits: unsafe fn(*mut NativeRegExpMacroAssembler) -> bool,
    pub table_switch_on_bits: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, *mut Label),
    pub emit_table_switch_table: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label, Vector<Ptr<Label>>),
    pub check_position: unsafe fn(*mut NativeRegExpMacroAssembler, i32, *mut Label),
    pub check_special_class_ranges: unsafe fn(*mut NativeRegExpMacroAssembler, StandardCharacterSet, *mut Label),
    pub bind_jump_target: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub fail: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub go_to: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub if_register_ge: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, *mut Label),
    pub if_register_lt: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, *mut Label),
    pub if_register_eq_pos: unsafe fn(*mut NativeRegExpMacroAssembler, i32, *mut Label),
    pub load_current_character_impl: unsafe fn(*mut NativeRegExpMacroAssembler, i32, *mut Label, bool, i32, i32),
    pub pop_current_position: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub pop_register: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub push_backtrack: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub push_current_position: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub push_register: unsafe fn(*mut NativeRegExpMacroAssembler, i32, u8),
    pub read_current_position_from_register: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub read_stack_pointer_from_register: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub set_current_position_from_end: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub set_register: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32),
    pub succeed: unsafe fn(*mut NativeRegExpMacroAssembler) -> bool,
    pub write_current_position_to_register: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32),
    pub clear_registers: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32),
    pub write_stack_pointer_to_register: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub record_comment: unsafe fn(*mut NativeRegExpMacroAssembler, string_view),
    pub masm: unsafe fn(*mut NativeRegExpMacroAssembler) -> *mut MacroAssembler,
    pub implementation: unsafe fn(*mut NativeRegExpMacroAssembler) -> u32,
    pub set_backtrack_limit: unsafe fn(*mut NativeRegExpMacroAssembler, u32),
    pub set_can_fallback: unsafe fn(*mut NativeRegExpMacroAssembler, bool),
    pub set_fail_label: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub prologue_pushes_fail_label: unsafe fn(*const NativeRegExpMacroAssembler) -> bool,
    pub set_reads_initial_character: unsafe fn(*mut NativeRegExpMacroAssembler, bool),
    pub set_always_written_registers: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub set_global_mode: unsafe fn(*mut NativeRegExpMacroAssembler, u32),
    pub load_current_character_unchecked: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32),
}

pub static NATIVE_REGEXP_MACRO_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<NativeRegExpMacroAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NativeRegExpMacroAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_code: |p0, p1, p2| rt::pure_virtual(),
            aborted_code_generation: |p0| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).aborted_code_generation()
            },
            advance_current_position: |p0, p1| rt::pure_virtual(),
            advance_register: |p0, p1, p2| rt::pure_virtual(),
            backtrack: |p0| rt::pure_virtual(),
            bind: |p0, p1| rt::pure_virtual(),
            check_character: |p0, p1, p2| rt::pure_virtual(),
            check_character_after_and: |p0, p1, p2, p3| rt::pure_virtual(),
            check_character_gt: |p0, p1, p2| rt::pure_virtual(),
            check_character_lt: |p0, p1, p2| rt::pure_virtual(),
            check_fixed_length_loop: |p0, p1| rt::pure_virtual(),
            check_at_start: |p0, p1, p2| rt::pure_virtual(),
            check_not_at_start: |p0, p1, p2| rt::pure_virtual(),
            check_not_back_reference: |p0, p1, p2, p3| rt::pure_virtual(),
            check_not_back_reference_ignore_case: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            check_not_character: |p0, p1, p2| rt::pure_virtual(),
            check_not_character_after_and: |p0, p1, p2, p3| rt::pure_virtual(),
            check_not_character_after_minus_and: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            check_character_in_range: |p0, p1, p2, p3| rt::pure_virtual(),
            check_character_not_in_range: |p0, p1, p2, p3| rt::pure_virtual(),
            check_character_in_range_array: |p0, p1, p2| rt::pure_virtual(),
            check_character_not_in_range_array: |p0, p1, p2| rt::pure_virtual(),
            check_bit_in_table: |p0, p1, p2| rt::pure_virtual(),
            skip_until_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| rt::pure_virtual(),
            skip_until_bit_in_table_use_simd: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_bit_in_table_use_simd(p1)
            },
            skip_until_char_and: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_and(
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            skip_until_char_and_use_simd: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_and_use_simd(p1)
            },
            skip_until_char_and_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_and_simd(
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            skip_until_char: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char(p1, p2, p3, p4, Ptr::new(p5), Ptr::new(p6))
            },
            skip_until_char_use_simd: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_use_simd(p1)
            },
            skip_until_char_simd: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_simd(
                    p1,
                    p2,
                    p3,
                    p4,
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            skip_until_char_or_char: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_or_char(
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            skip_until_char_or_char_use_simd: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_or_char_use_simd(p1)
            },
            skip_until_char_or_char_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_or_char_simd(
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            skip_until_gt_or_not_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_gt_or_not_bit_in_table(
                    p1,
                    p2,
                    p3,
                    rt::same_bytes(p4),
                    p5,
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            skip_until_masked_pair_use_simd: |p0| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_masked_pair_use_simd()
            },
            skip_until_masked_pair: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_masked_pair(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    p3,
                    Ptr::new(p4),
                    Ptr::new(p5),
                )
            },
            skip_until_one_of_masked: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_one_of_masked(
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                    p8,
                    p9,
                    Ptr::new(p10),
                    Ptr::new(p11),
                    Ptr::new(p12),
                )
            },
            skip_until_one_of_masked3_use_simd: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_one_of_masked3_use_simd(Ptr::new(p1))
            },
            skip_until_one_of_masked3: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_one_of_masked3(Ptr::new(p1))
            },
            can_table_switch_on_bits: |p0| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).can_table_switch_on_bits()
            },
            table_switch_on_bits: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).table_switch_on_bits(p1, p2, Ptr::new(p3))
            },
            emit_table_switch_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).emit_table_switch_table(Ptr::new(p1), p2)
            },
            check_position: |p0, p1, p2| rt::pure_virtual(),
            check_special_class_ranges: |p0, p1, p2| rt::pure_virtual(),
            bind_jump_target: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).bind_jump_target(Ptr::new(p1))
            },
            fail: |p0| rt::pure_virtual(),
            go_to: |p0, p1| rt::pure_virtual(),
            if_register_ge: |p0, p1, p2, p3| rt::pure_virtual(),
            if_register_lt: |p0, p1, p2, p3| rt::pure_virtual(),
            if_register_eq_pos: |p0, p1, p2| rt::pure_virtual(),
            load_current_character_impl: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).load_current_character_impl(p1, Ptr::new(p2), p3, p4, p5)
            },
            pop_current_position: |p0| rt::pure_virtual(),
            pop_register: |p0, p1| rt::pure_virtual(),
            push_backtrack: |p0, p1| rt::pure_virtual(),
            push_current_position: |p0| rt::pure_virtual(),
            push_register: |p0, p1, p2| rt::pure_virtual(),
            read_current_position_from_register: |p0, p1| rt::pure_virtual(),
            read_stack_pointer_from_register: |p0, p1| rt::pure_virtual(),
            set_current_position_from_end: |p0, p1| rt::pure_virtual(),
            set_register: |p0, p1, p2| rt::pure_virtual(),
            succeed: |p0| rt::pure_virtual(),
            write_current_position_to_register: |p0, p1, p2| rt::pure_virtual(),
            clear_registers: |p0, p1, p2| rt::pure_virtual(),
            write_stack_pointer_to_register: |p0, p1| rt::pure_virtual(),
            record_comment: |p0, p1| rt::pure_virtual(),
            masm: |p0| rt::pure_virtual(),
            implementation: |p0| rt::pure_virtual(),
            set_backtrack_limit: |p0, p1| unsafe { Ptr::new(p0 as *mut RegExpMacroAssembler).set_backtrack_limit(p1) },
            set_can_fallback: |p0, p1| unsafe { Ptr::new(p0 as *mut RegExpMacroAssembler).set_can_fallback(p1) },
            set_fail_label: |p0, p1| unsafe { Ptr::new(p0 as *mut RegExpMacroAssembler).set_fail_label(Ptr::new(p1)) },
            prologue_pushes_fail_label: |p0| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).prologue_pushes_fail_label()
            },
            set_reads_initial_character: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).set_reads_initial_character(p1)
            },
            set_always_written_registers: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).set_always_written_registers(p1)
            },
            set_global_mode: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).set_global_mode(RegExpMacroAssemblerGlobalMode::from_raw(p1))
            },
            load_current_character_unchecked: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl RegExpMacroAssembler {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, mode: RegExpMacroAssemblerMode) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_MACRO_ASSEMBLER_VTABLE));
        self.m().backtrack_limit = JSRegExp::NO_BACKTRACK_LIMIT;
        self.m().can_fallback = false;
        self.m().backtrack_stack_used = false;
        self.m().reads_initial_character = true;
        self.m().always_written_registers = 0;
        self.m().fail_label = Ptr::null();
        self.m().global_mode = RegExpMacroAssemblerGlobalMode::NOT_GLOBAL;
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().mode = mode;
    }

    pub unsafe fn log_code(
        &self,
        isolate: Ptr<Isolate>,
        code: DirectHandle<Code>,
        re_data: DirectHandle<RegExpData>,
        flags: Flags<i32, i32, i32>,
    ) {
        isolate.logger().regexp_code_create_event(
            cast::<AbstractCode, Code, _, DirectHandle<AbstractCode>>(code),
            direct_handle_tagged::<String, _, Handle_2<String>>(re_data.escaped_source(), isolate),
            flags,
        );
    }

    pub unsafe fn has_backtrack_limit(&self) -> bool { self.backtrack_limit != JSRegExp::NO_BACKTRACK_LIMIT }

    /// The maximal number of pushes between stack checks. Users must supply
    /// CheckStackLimit flag to push operations (instead of NoStackLimitCheck)
    /// at least once for every stack_limit() pushes that are executed.
    pub unsafe fn stack_limit_slack_slot_count(&self) -> i32 { Stack::STACK_LIMIT_SLACK_SLOT_COUNT }

    pub unsafe fn can_read_unaligned(&self) -> bool {
        UNALIGNED_READ_SUPPORTED && V8_FLAGS.enable_regexp_unaligned_accesses.to_value()
    }

    /// Compare two-byte strings case insensitively.
    ///
    /// Called from generated code.
    pub unsafe fn case_insensitive_compare_non_unicode(
        byte_offset1: usize,
        byte_offset2: usize,
        byte_length: usize,
        isolate: Ptr<Isolate>,
    ) -> i32 {
        // This function is not allowed to cause a garbage collection.
        // A GC might move the calling generated code and invalidate the
        // return address on the stack.
        rt::dcheck!(0 == byte_length % 2);
        let length = byte_length / 2;
        let substring1 = Ptr::new(byte_offset1 as *mut u16);
        let substring2 = Ptr::new(byte_offset2 as *mut u16);
        for i in 0..length {
            let c1 = *substring1.add(i) as i32;
            let c2 = *substring2.add(i) as i32;
            if c1 == c2 {
                continue;
            }
            if CaseFolding::equivalence_key(c1, CaseFoldingMode::NonUnicode)
                != CaseFolding::equivalence_key(c2, CaseFoldingMode::NonUnicode)
            {
                return 0;
            }
        }
        1
    }

    pub unsafe fn case_insensitive_compare_unicode(
        byte_offset1: usize,
        byte_offset2: usize,
        byte_length: usize,
        isolate: Ptr<Isolate>,
    ) -> i32 {
        // This function is not allowed to cause a garbage collection.
        // A GC might move the calling generated code and invalidate the
        // return address on the stack.
        rt::dcheck!(0 == byte_length % 2);
        // Canonicalize (ECMA-262 22.2.2.9.2) applies the simple case folding of
        // each code point separately.
        let length = (byte_length >> 1) as i32;
        let str1 = Ptr::new(byte_offset1 as *mut u16);
        let str2 = Ptr::new(byte_offset2 as *mut u16);
        let mut i1: i32 = 0;
        let mut i2: i32 = 0;
        while i1 < length {
            let mut c1: i32 = 0;
            let mut c2: i32 = 0;
            c1 = *str1.offset(i1 as isize) as i32;
            i1 = i1.wrapping_add(1);
            if (c1 & -1024) == 0xd800 {
                let mut c2_2: u16 = 0;
                if i1 != length
                    && ({
                        c2_2 = *str1.offset(i1 as isize);
                        c2_2
                    } as u32
                        & 0xfffffc00)
                        == 0xdc00
                {
                    i1 = i1.wrapping_add(1);
                    c1 = (c1 << 10).wrapping_add(c2_2 as i32).wrapping_sub((0xd800 << 10) + 0xdc00 - 0x10000);
                }
            }
            c2 = *str2.offset(i2 as isize) as i32;
            i2 = i2.wrapping_add(1);
            if (c2 & -1024) == 0xd800 {
                let mut c2_2: u16 = 0;
                if i2 != length
                    && ({
                        c2_2 = *str2.offset(i2 as isize);
                        c2_2
                    } as u32
                        & 0xfffffc00)
                        == 0xdc00
                {
                    i2 = i2.wrapping_add(1);
                    c2 = (c2 << 10).wrapping_add(c2_2 as i32).wrapping_sub((0xd800 << 10) + 0xdc00 - 0x10000);
                }
            }
            if i1 != i2 {
                return 0;
            }
            if c1 == c2 {
                continue;
            }
            if CaseFolding::equivalence_key(c1, CaseFoldingMode::Unicode)
                != CaseFolding::equivalence_key(c2, CaseFoldingMode::Unicode)
            {
                return 0;
            }
        }
        1
    }
}

pub unsafe fn hash(ranges: Ptr<ZoneList<CharacterRange>>) -> u32 {
    let mut seed: usize = 0;
    let mut i: i32 = 0;
    while i < ranges.length() {
        let r = ranges.at(i);
        seed = hash_combine_with_3_args(seed, Ptr::to(&mut r.from()), Ptr::to(&mut r.to()));
        i += 1;
    }
    seed as u32
}

#[inline]
pub unsafe fn mask_end_of_range_marker(c: u32) -> u32 {
    // CharacterRanges may use 0x10ffff as the end-of-range marker irrespective
    // of whether the regexp is_unicode or not; translate the marker value here.
    rt::dcheck!(!(c > MAX_UINT16 as u32) || c == String::MAX_CODE_POINT);
    c & 0xffff
}

pub unsafe fn range_array_length_for(ranges: Ptr<ZoneList<CharacterRange>>) -> u32 {
    let int_ranges_length = ranges.length();
    rt::dcheck!(int_ranges_length > 0);
    let ranges_length = int_ranges_length as u32;
    if mask_end_of_range_marker(ranges.at(ranges_length.wrapping_sub(1) as i32).to()) == MAX_UINT16 as u32 {
        ranges_length.wrapping_mul(2).wrapping_sub(1)
    } else {
        ranges_length.wrapping_mul(2)
    }
}

pub unsafe fn equals(lhs: Ptr<ZoneList<CharacterRange>>, rhs: DirectHandle<FixedUInt16Array>) -> bool {
    let rhs_length = *Ptr::to(&mut rhs.length()).value_move();
    if rhs_length != range_array_length_for(lhs) {
        return false;
    }
    let lhs_length = lhs.length();
    rt::dcheck!(lhs_length >= 0);
    for i in 0..lhs_length as u32 {
        let r = lhs.at(i as i32);
        rt::dcheck!(i <= MAX_UINT32 / 2);
        if rhs.get(i.wrapping_mul(2)) as u32 != r.from() {
            return false;
        }
        if i.wrapping_mul(2).wrapping_add(1) == rhs_length {
            break;
        }
        rt::dcheck!(i <= (MAX_UINT32 - 1) / 2);
        if rhs.get(i.wrapping_mul(2).wrapping_add(1)) as u32 != r.to().wrapping_add(1) {
            return false;
        }
    }
    true
}

pub unsafe fn make_range_array(
    isolate: Ptr<Isolate>,
    ranges: Ptr<ZoneList<CharacterRange>>,
) -> Handle_2<FixedUInt16Array> {
    let ranges_length = ranges.length() as u32;
    rt::dcheck!(ranges_length <= MAX_INT as u32);
    let range_array_length = range_array_length_for(ranges);
    let range_array = FixedUInt16Array::make_u16(isolate, range_array_length);
    for i in 0..ranges_length {
        let r = ranges.at(i as i32);
        rt::dcheck!(r.from() <= MAX_UINT16 as u32);
        rt::dcheck!(i <= MAX_UINT32 / 2);
        range_array.set(i.wrapping_mul(2), r.from() as u16);
        let to = mask_end_of_range_marker(r.to());
        if i == ranges_length - 1 && to == MAX_UINT16 as u32 {
            rt::dcheck!(range_array_length == ranges_length.wrapping_mul(2).wrapping_sub(1));
            // Avoid overflow by leaving the last range open-ended.
            break;
        }
        rt::dcheck!(to < MAX_UINT16 as u32);
        rt::dcheck!(i <= (MAX_UINT32 - 1) / 2);
        range_array.set(i.wrapping_mul(2).wrapping_add(1), to.wrapping_add(1) as u16); // Exclusive.
    }
    range_array
}

impl NativeRegExpMacroAssembler {
    pub unsafe fn get_or_add_range_array(&self, ranges: Ptr<ZoneList<CharacterRange>>) -> Handle_2<ByteArray> {
        let hash = self::hash(ranges);
        let it = UnorderedMapFixedUInt16Array::find_mut_2(&self.range_array_cache, hash.p());
        if !eq(it, UnorderedMapFixedUInt16Array::end_mut(&self.range_array_cache)) {
            let mut range_array = it.second;
            if equals(ranges, DirectHandle::from_handle(range_array)) {
                return Handle_2::from_handle(range_array);
            }
        }
        let mut range_array = make_range_array(self.isolate(), ranges);
        UnorderedMapFixedUInt16Array::insert_or_assign::<Handle_2<FixedUInt16Array>>(
            &self.range_array_cache,
            hash.p(),
            range_array.p(),
        );
        Handle_2::from_handle(range_array)
    }
}

impl RegExpMacroAssembler {
    /// `raw_byte_array` is a ByteArray containing a set of character ranges,
    /// where ranges are encoded as uint16_t elements:
    ///
    ///  [from0, to0, from1, to1, ..., fromN, toN], or
    ///  [from0, to0, from1, to1, ..., fromN]  (open-ended last interval).
    ///
    /// fromN is inclusive, toN is exclusive. Returns zero if not in a range,
    /// non-zero otherwise.
    ///
    /// Called from generated code.
    pub unsafe fn is_character_in_range_array(current_char: u32, raw_byte_array: usize) -> u32 {
        // Use uint32_t to avoid complexity around bool return types (which may be
        // optimized to use only the least significant byte).
        let ranges =
            cast::<FixedUInt16Array, Object, _, Tagged<FixedUInt16Array>>(TaggedObject::with_usize(raw_byte_array));
        let ranges_len = *Ptr::to(&mut ranges.length()).value_move();
        rt::dcheck!(ranges_len >= 1);
        // Shortcut for fully out of range chars.
        if current_char < ranges.get(0) as u32 {
            return IS_CHARACTER_IN_RANGE_ARRAY_FALSE;
        }
        if current_char >= ranges.get(ranges_len.wrapping_sub(1)) as u32 {
            // The last range may be open-ended.
            return if ranges_len % 2 == 0 {
                IS_CHARACTER_IN_RANGE_ARRAY_FALSE
            } else {
                IS_CHARACTER_IN_RANGE_ARRAY_TRUE
            };
        }
        // Binary search for the matching range. `ranges` is encoded as
        // [from0, to0, from1, to1, ..., fromN, toN], or
        // [from0, to0, from1, to1, ..., fromN] (open-ended last interval).
        rt::dcheck!(ranges_len <= MAX_INT as u32);
        let mut mid: i32 = 0;
        let mut lower: i32 = 0;
        let mut upper = ranges_len as i32;
        loop {
            mid = lower.wrapping_add(upper.wrapping_sub(lower) / 2);
            let elem = ranges.get(mid as u32);
            if current_char < elem as u32 {
                upper = mid;
            } else if current_char > elem as u32 {
                lower = mid.wrapping_add(1);
            } else {
                rt::dcheck!(current_char == elem as u32);
                break;
            }
            if lower >= upper {
                break;
            }
        }
        let current_char_ge_last_elem = current_char >= ranges.get(mid as u32) as u32;
        let current_range_start_index: i32 = if current_char_ge_last_elem { mid } else { mid.wrapping_sub(1) };
        // Ranges start at even indices and end at odd indices.
        if current_range_start_index % 2 == 0 {
            IS_CHARACTER_IN_RANGE_ARRAY_TRUE
        } else {
            IS_CHARACTER_IN_RANGE_ARRAY_FALSE
        }
    }
}

/// Use uint32_t to avoid complexity around bool return types (which may be
/// optimized to use only the least significant byte).
pub const IS_CHARACTER_IN_RANGE_ARRAY_TRUE: u32 = 1;

pub const IS_CHARACTER_IN_RANGE_ARRAY_FALSE: u32 = 0;

impl RegExpMacroAssembler {
    /// Check that we are not in the middle of a surrogate pair.
    pub unsafe fn check_not_in_surrogate_pair(&self, cp_offset: i32, on_failure: Ptr<Label>) {
        let mut ok = Label::new();
        // Check that current character is not a trail surrogate.
        self.load_current_character(cp_offset, ok.p(), true, 1, Self::DEFAULT_BOUNDS_CHECK_OFFSET);
        self.check_character_not_in_range(TRAIL_SURROGATE_START as u16, TRAIL_SURROGATE_END as u16, ok.p());
        // Check that previous character is not a lead surrogate.
        self.load_current_character(cp_offset.wrapping_sub(1), ok.p(), true, 1, Self::DEFAULT_BOUNDS_CHECK_OFFSET);
        self.check_character_in_range(LEAD_SURROGATE_START as u16, LEAD_SURROGATE_END as u16, on_failure);
        self.bind(ok.p());
    }

    /// Step forward by 1 character/code point in the unanchored search loop.
    pub unsafe fn unanchored_advance(&self, unicode: bool, on_failure: Ptr<Label>) {
        if unicode && self.mode() == Self::UC16 {
            // 2-byte Unicode mode: Step forward by 1 code point dynamically.
            let mut is_lead_surrogate = Label::new();
            let mut advance_1_char = Label::new();
            let mut advance_2_chars = Label::new();
            let mut done = Label::new();
            self.load_current_character(0, on_failure, true, 1, Self::DEFAULT_BOUNDS_CHECK_OFFSET);
            // Check if lead surrogate [0xD800, 0xDBFF]
            self.check_character_in_range(
                LEAD_SURROGATE_START as u16,
                LEAD_SURROGATE_END as u16,
                is_lead_surrogate.p(),
            );
            // BMP character (non-lead-surrogate)
            self.advance_current_position(1);
            self.go_to(done.p());
            self.bind(is_lead_surrogate.p());
            self.load_current_character(1, advance_1_char.p(), true, 1, Self::DEFAULT_BOUNDS_CHECK_OFFSET);
            // Check if trail surrogate [0xDC00, 0xDFFF]
            self.check_character_in_range(
                TRAIL_SURROGATE_START as u16,
                TRAIL_SURROGATE_END as u16,
                advance_2_chars.p(),
            );
            self.bind(advance_1_char.p());
            self.advance_current_position(1);
            self.go_to(done.p());
            self.bind(advance_2_chars.p());
            self.advance_current_position(2);
            self.bind(done.p());
        } else {
            // Non-Unicode or 1-byte: Step forward by 1 code unit without loading
            // character.
            self.check_position(0, on_failure);
            self.advance_current_position(1);
        }
    }

    pub unsafe fn calculate_bounds_check_offset(&self, cp_offset: i32, characters: i32) -> i32 {
        if cp_offset >= 0 { cp_offset.wrapping_add(characters).wrapping_sub(1) } else { cp_offset }
    }

    pub unsafe fn load_current_character(
        &self,
        cp_offset: i32,
        on_end_of_input: Ptr<Label>,
        check_bounds: bool,
        characters: i32,
        mut bounds_check_offset: i32,
    ) {
        rt::dcheck!(
            !(bounds_check_offset < 0)
                || (bounds_check_offset == Self::DEFAULT_BOUNDS_CHECK_OFFSET || bounds_check_offset == cp_offset)
        );
        if bounds_check_offset == Self::DEFAULT_BOUNDS_CHECK_OFFSET {
            bounds_check_offset = self.calculate_bounds_check_offset(cp_offset, characters);
        }
        self.load_current_character_impl(cp_offset, on_end_of_input, check_bounds, characters, bounds_check_offset);
    }
}

impl NativeRegExpMacroAssembler {
    pub unsafe fn load_current_character_impl(
        &self,
        cp_offset: i32,
        on_end_of_input: Ptr<Label>,
        check_bounds: bool,
        characters: i32,
        bounds_check_offset: i32,
    ) {
        check!(
            is_in_range(cp_offset, RegExpMacroAssembler::MIN_CP_OFFSET, RegExpMacroAssembler::MAX_CP_OFFSET),
            c"base::IsInRange(cp_offset, kMinCPOffset, kMaxCPOffset)"
        );
        if check_bounds {
            rt::dcheck!(cp_offset <= bounds_check_offset);
            self.p().cast::<RegExpMacroAssemblerX64>().check_position(bounds_check_offset, on_end_of_input);
        }
        self.p().cast::<RegExpMacroAssemblerX64>().load_current_character_unchecked(cp_offset, characters);
    }
}

impl RegExpMacroAssembler {
    pub unsafe fn skip_until_char_and(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        let emit_scalar_check = move || {
            self.load_current_character(cp_offset, on_no_match, true, 1, bounds_check_offset);
            self.check_character_after_and(character, mask, on_match);
            self.advance_current_position(advance_by);
        };
        if self.dyn_skip_until_char_and_use_simd(advance_by) {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            emit_scalar_check();
            self.dyn_skip_until_char_and_simd(
                cp_offset,
                advance_by,
                character,
                mask,
                bounds_check_offset,
                on_match,
                on_no_match,
            );
        }
        let mut loop_ = Label::new();
        self.bind(loop_.p());
        emit_scalar_check();
        self.go_to(loop_.p());
    }

    pub unsafe fn skip_until_char(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        let emit_scalar_check = move || {
            self.load_current_character(cp_offset, on_no_match, true, 1, bounds_check_offset);
            self.check_character(character, on_match);
            self.advance_current_position(advance_by);
        };
        if self.dyn_skip_until_char_use_simd(advance_by) {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            emit_scalar_check();
            self.dyn_skip_until_char_simd(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match);
        }
        // Fallback scalar loop
        let mut loop_ = Label::new();
        self.bind(loop_.p());
        emit_scalar_check();
        self.go_to(loop_.p());
    }

    pub unsafe fn skip_until_char_or_char(
        &self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        let emit_scalar_check = move || {
            self.load_current_character(cp_offset, on_no_match, true, 1, bounds_check_offset);
            self.check_character(char1, on_match);
            self.check_character(char2, on_match);
            self.advance_current_position(advance_by);
        };
        if self.dyn_skip_until_char_or_char_use_simd(advance_by) {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            emit_scalar_check();
            self.dyn_skip_until_char_or_char_simd(
                cp_offset,
                advance_by,
                char1,
                char2,
                bounds_check_offset,
                on_match,
                on_no_match,
            );
        }
        let mut loop_ = Label::new();
        self.bind(loop_.p());
        emit_scalar_check();
        self.go_to(loop_.p());
    }

    pub unsafe fn skip_until_gt_or_not_bit_in_table(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        table: Handle_2<ByteArray>,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        // DCHECK(base::IsInRange(character, std::numeric_limits<base::uc16>::min(),
        //     std::numeric_limits<base::uc16>::max()));
        let mut loop_ = Label::new();
        let mut advance_and_continue = Label::new();
        self.bind(loop_.p());
        self.load_current_character(cp_offset, on_no_match, true, 1, bounds_check_offset);
        self.check_character_gt(character as u16, on_match);
        self.check_bit_in_table(table, advance_and_continue.p());
        self.go_to(on_match);
        self.bind(advance_and_continue.p());
        self.advance_current_position(advance_by);
        self.go_to(loop_.p());
    }

    pub unsafe fn skip_until_one_of_masked(
        &self,
        cp_offset: i32,
        advance_by: i32,
        both_chars: u32,
        both_mask: u32,
        max_offset: i32,
        chars1: u32,
        mask1: u32,
        chars2: u32,
        mask2: u32,
        on_match1: Ptr<Label>,
        on_match2: Ptr<Label>,
        on_failure: Ptr<Label>,
    ) {
        let mut loop_ = Label::new();
        let mut found = Label::new();
        self.bind(loop_.p());
        self.check_position(max_offset, on_failure);
        self.load_current_character(cp_offset, on_failure, false, 4, Self::DEFAULT_BOUNDS_CHECK_OFFSET);
        self.check_character_after_and(both_chars, both_mask, found.p());
        self.advance_current_position(advance_by);
        self.go_to(loop_.p());
        self.bind(found.p());
        self.check_character_after_and(chars1, mask1, on_match1);
        self.check_character_after_and(chars2, mask2, on_match2);
        self.advance_current_position(advance_by);
        self.go_to(loop_.p());
    }

    /// Check whether a special character class has custom support for more
    /// optimized code.
    pub unsafe fn can_optimize_special_class_ranges(&self, character_set: StandardCharacterSet) -> bool {
        if character_set == standard_character_set::NOT_WHITESPACE {
            // The emitted code for generic character classes is good enough.
            return false;
        }
        if character_set == standard_character_set::WHITESPACE && self.mode() != Self::LATIN1 {
            // TODO(pthier): Support \s for 2-byte inputs.
            return false;
        }
        true
    }

    pub unsafe fn skip_until_one_of_masked3(&self, args: Ptr<SkipUntilOneOfMasked3Args>) {
        // The base implementation for architectures that don't implement simd
        // optimizations.
        //
        // See the definition of the SkipUntilOneOfMasked3 peephole bytecode
        // for more context. The initial bytecode sequence is:
        //
        // sequence offset name
        // bc0   0  skip_until_bit_in_table
        // bc1  24  Load4CurrentChars
        // bc2  30  AndCheck4Chars
        // bc3  40  AdvanceCpAndGoto
        // bc4  48  Load4CurrentChars
        // bc5  54  AndCheck4Chars
        // bc6  64  AndCheck4Chars
        // bc7  74  AndCheckNot4Chars

        let mut bc0_skip_until_bit_in_table = Label::new();
        let mut bc1_load_4_current_chars = Label::new();
        let mut bc3_advance_cp_and_goto = Label::new();
        let mut bc4_load_4_current_chars = Label::new();
        self.bind(bc0_skip_until_bit_in_table.p());
        self.skip_until_bit_in_table(
            args.bc0_cp_offset,
            args.bc0_table,
            args.bc0_nibble_table,
            args.bc0_advance_by,
            args.bc0_cp_offset,
            bc1_load_4_current_chars.p(),
            bc1_load_4_current_chars.p(),
        );
        self.bind(bc1_load_4_current_chars.p());
        self.load_current_character(args.bc1_cp_offset, args.bc1_on_failure, true, 4, args.bc1_bounds_check_offset);
        self.check_character_after_and(args.bc2_characters, args.bc2_mask, bc4_load_4_current_chars.p());
        self.bind(bc3_advance_cp_and_goto.p());
        self.advance_current_position(args.bc3_by);
        self.go_to(bc0_skip_until_bit_in_table.p());
        self.bind(bc4_load_4_current_chars.p());
        self.load_current_character(
            args.bc4_cp_offset,
            bc3_advance_cp_and_goto.p(),
            true,
            4,
            args.bc4_bounds_check_offset,
        );
        self.check_character_after_and(args.bc5_characters, args.bc5_mask, args.bc5_on_equal);
        self.check_character_after_and(args.bc6_characters, args.bc6_mask, args.bc6_on_equal);
        self.check_not_character_after_and(args.bc7_characters, args.bc7_mask, bc3_advance_cp_and_goto.p());
        self.go_to(args.fallthrough_jump_target);
    }
}

impl NativeRegExpMacroAssembler {
    /// Called from generated code.
    /// This method may only be called after an interrupt.
    pub unsafe fn check_stack_guard_state(
        isolate: Ptr<Isolate>,
        start_index: i32,
        call_origin: RegExpCallOrigin,
        return_address: Ptr<usize>,
        re_code: Tagged<InstructionStream>,
        subject: Ptr<usize>,
        input_start: Ptr<Ptr<u8>>,
        input_end: Ptr<Ptr<u8>>,
        gap: usize,
    ) -> i32 {
        let no_gc = DisallowGarbageCollection::new();
        let old_pc = PointerAuthentication::authenticate_pc(return_address, 0);
        // DCHECK_LE(re_code->instruction_start(), old_pc);
        // DCHECK_LE(old_pc, re_code->code(ACQUIRE_LOAD)->instruction_end());
        let check = StackLimitCheck::new(isolate);
        let js_has_overflowed = check.js_has_overflowed(gap);
        if matches!(call_origin, RegExpCallOrigin::FromJs) {
            // Direct calls from JavaScript can be interrupted in two ways:
            // 1. A real stack overflow, in which case we let the caller throw the
            //    exception.
            // 2. The stack guard was used to interrupt execution for another purpose,
            //    forcing the call through the runtime system.

            // Bug(v8:9540) Investigate why this method is called from JS although no
            // stackoverflow or interrupt is pending on ARM64. We return 0 in this case
            // to continue execution normally.
            if js_has_overflowed {
                return NativeRegExpMacroAssemblerResult::EXCEPTION as i32;
            } else if check.interrupt_requested(InterruptLevel::AnyEffect) {
                return NativeRegExpMacroAssemblerResult::RETRY as i32;
            } else {
                return 0;
            }
        }
        rt::dcheck!(matches!(call_origin, RegExpCallOrigin::FromRuntime));
        // Prepare for possible GC.
        let _handles = rt::scoped(HandleScope::new(isolate));
        let code_handle = <DirectHandle<InstructionStream>>::with_object(re_code, isolate);
        let subject_handle = <DirectHandle<String>>::with_object(
            cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(*subject)),
            isolate,
        );
        let is_one_byte = String::is_one_byte_representation_underneath(subject_handle.deref());
        let mut return_value: i32 = 0;
        if js_has_overflowed {
            isolate.stack_overflow();
            return_value = NativeRegExpMacroAssemblerResult::EXCEPTION as i32;
        } else if check.interrupt_requested(InterruptLevel::AnyEffect) {
            let result = isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
            if is_exception_hole_object(result) {
                return_value = NativeRegExpMacroAssemblerResult::EXCEPTION as i32;
            }
        }
        // We are not using operator == here because it does a slow DCHECK
        // check_object_comparison_allowed() which might crash when trying to access
        // the page header of the stale pointer.
        if !code_handle.deref().base.base.safe_equals(re_code.base.base) {
            // Return address no longer valid
            // Overwrite the return address on the stack.
            let delta = HeapObject::address(&code_handle).wrapping_sub(re_code.base.address()) as isize;
            let new_pc = old_pc.wrapping_add(delta as usize);
            // TODO(v8:10026): avoid replacing a signed pointer.
            PointerAuthentication::replace_pc(return_address, new_pc, 0);
        }
        // If we continue, we need to update the subject string addresses.
        if return_value == 0 {
            // String encoding might have changed.
            if String::is_one_byte_representation_underneath(subject_handle.deref()) != is_one_byte {
                // If we changed between an LATIN1 and an UC16 string, the specialized
                // code cannot be used, and we need to restart regexp matching from
                // scratch (including, potentially, compiling a new version of the code).
                return_value = NativeRegExpMacroAssemblerResult::RETRY as i32;
            } else {
                *subject.m() = subject_handle.ptr();
                let byte_length: isize = rt::ptr_diff(*input_end, *input_start);
                *input_start.m() = subject_handle.address_of_character_at(start_index as u32, no_gc.p());
                *input_end.m() = (*input_start).offset(byte_length);
            }
        }
        return_value
    }

    /// Returns a {Result} sentinel, or the number of successful matches.
    pub unsafe fn match_(
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String>,
        is_one_byte: bool,
        offsets_vector: Ptr<i32>,
        offsets_vector_length: i32,
        previous_index: i32,
        isolate: Ptr<Isolate>,
    ) -> i32 {
        // DCHECK(subject->is_flat());
        rt::dcheck!(0 <= previous_index);
        // DCHECK_LE(previous_index, subject->length());
        // No allocations before calling the regexp, but we can't use
        // DisallowGarbageCollection, since regexps might be preempted, and another
        // thread might do allocation anyway.

        let mut subject_ptr = subject.deref();
        // Character offsets into string.
        let start_offset = previous_index;
        let char_length = (subject_ptr.length() as i32).wrapping_sub(start_offset);
        let mut slice_offset: i32 = 0;
        // The string has been flattened, so if it is a cons string it contains the
        // full string in the first part.
        if StringShape::new(subject_ptr).is_cons() {
            // DCHECK_EQ(0, Cast<ConsString>(subject_ptr)->second()->length());
            subject_ptr = cast::<ConsString, String, _, Tagged<ConsString>>(subject_ptr).first();
        } else if StringShape::new(subject_ptr).is_sliced() {
            let slice = cast::<SlicedString, String, _, Tagged<SlicedString>>(subject_ptr);
            subject_ptr = slice.parent();
            slice_offset = (*slice.arrow()).offset();
        }
        if StringShape::new(subject_ptr).is_thin() {
            subject_ptr.assign::<InternalizedString, _>(
                cast::<ThinString, String, _, Tagged<ThinString>>(subject_ptr).actual(),
            );
        }
        rt::dcheck!(is_external_string_heap_object(subject_ptr.base) || is_seq_string_heap_object(subject_ptr.base));
        // String is now either Sequential or External
        let char_size_shift: i32 = if is_one_byte { 0 } else { 1 };
        let no_gc = DisallowGarbageCollection::new();
        let input_start =
            subject_ptr.address_of_character_at(start_offset.wrapping_add(slice_offset) as u32, no_gc.p());
        let byte_length = char_length << char_size_shift;
        let input_end = input_start.offset(byte_length as isize);
        let res = Self::execute(
            subject.deref(),
            start_offset,
            input_start,
            input_end,
            is_one_byte,
            offsets_vector,
            offsets_vector_length,
            isolate,
            regexp_data.deref(),
        );
        res
    }

    pub unsafe fn execute_for_testing(
        input: Tagged<String>,
        start_offset: i32,
        input_start: Ptr<u8>,
        input_end: Ptr<u8>,
        output: Ptr<i32>,
        output_size: i32,
        isolate: Ptr<Isolate>,
        regexp: Tagged<JSRegExp>,
    ) -> i32 {
        let data = regexp.data(IsolateForSandbox::from_isolate(isolate));
        let is_one_byte = String::is_one_byte_representation_underneath(input);
        Self::execute(
            input,
            start_offset,
            input_start,
            input_end,
            is_one_byte,
            output,
            output_size,
            isolate,
            sbx_cast::<_, _, CastTraitsIrRegExpData>(data),
        )
    }

    /// Returns a {Result} sentinel, or the number of successful matches.
    pub unsafe fn execute(
        input: Tagged<String>,
        start_offset: i32,
        input_start: Ptr<u8>,
        input_end: Ptr<u8>,
        is_one_byte: bool,
        output: Ptr<i32>,
        output_size: i32,
        isolate: Ptr<Isolate>,
        regexp_data: Tagged<IrRegExpData>,
    ) -> i32 {
        let code = regexp_data.code(IsolateForSandbox::from_isolate(isolate), is_one_byte);
        // Ensure code is in sync with subject strings 1-byte/2-byte.
        // Code should always be RegExp JIT code (no trampoline).
        let _cmp = matches!(code.kind(), CodeKind::REGEXP);
        rt::check!(_cmp, v8_fatal, c"code->kind() == CodeKind::REGEXP");
        let call_origin = RegExpCallOrigin::FromRuntime;
        let fn_ = GeneratedCodeI32::from_code(isolate, code);
        let result = fn_.call_sandboxed_i32_usize(
            input.base.base.ptr(),
            start_offset,
            input_start,
            input_end,
            output,
            output_size,
            call_origin as i32,
            isolate,
            regexp_data.base.base.ptr(),
        );
        rt::dcheck!(result >= NativeRegExpMacroAssemblerResult::SMALLEST_REGEXP_RESULT as i32);
        if result == NativeRegExpMacroAssemblerResult::EXCEPTION as i32 && !isolate.has_exception() {
            // We detected a stack overflow (on the backtrack stack) in RegExp code,
            // but haven't created the exception yet. Additionally, we allow heap
            // allocation because even though it invalidates {input_start} and
            // {input_end}, we are about to return anyway.
            isolate.stack_overflow();
        }
        result
    }
}

/// clang-format off
pub static WORD_CHARACTER_MAP: rt::Const<[u8; 256]> = rt::Const::new([
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0xFF, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
]);

impl NativeRegExpMacroAssembler {
    // clang-format on

    /// Called from RegExp if the backtrack stack limit is hit. Tries to expand
    /// the stack. Returns the new stack-pointer if successful, or returns 0 if
    /// unable to grow the stack.
    /// This function must not trigger a garbage collection.
    ///
    /// Called from generated code.
    pub unsafe fn grow_stack(isolate: Ptr<Isolate>) -> usize {
        let regexp_stack = isolate.regexp_stack();
        let old_size = regexp_stack.memory_size();
        let new_stack_base = regexp_stack.ensure_capacity(old_size.wrapping_mul(2));
        if new_stack_base == NULL_ADDRESS {
            return NULL_ADDRESS;
        }
        regexp_stack.stack_pointer()
    }
}
