// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-macro-assembler.cc, src/regexp/regexp-macro-assembler.h

use std::ptr;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::memory::Delete;
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{UnorderedMapFixedUInt16Array, eq};
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::hash_combine_with_3_args;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{ConstVector, array_vector_const};
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::MAX_UINT16;
use crate::src::copies::base::logging::cmp_eq_impl_code_kind;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::simulator::GeneratedCodeI32;
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::logging::code_events::Logger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::{cast, sbx_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array_base::FixedArrayBase;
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
    pub vptr: *const rt::Table,
    pub backtrack_limit: u32,
    pub can_fallback: bool,
    pub backtrack_stack_used: bool,
    pub fail_label: *mut Label,
    pub global_mode: RegExpMacroAssemblerGlobalMode,
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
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
pub struct SkipUntilOneOfMasked3Args {
    pub bc0_cp_offset: i32,
    pub bc0_advance_by: i32,
    pub bc0_table: Handle<ByteArray>,
    pub bc0_nibble_table: Handle<ByteArray>,
    pub bc1_bounds_check_offset: i32,
    pub bc1_on_failure: *mut Label,
    pub bc1_cp_offset: i32,
    pub bc2_characters: u32,
    pub bc2_mask: u32,
    pub bc3_by: i32,
    pub bc4_bounds_check_offset: i32,
    pub bc4_cp_offset: i32,
    pub bc5_characters: u32,
    pub bc5_mask: u32,
    pub bc5_on_equal: *mut Label,
    pub bc6_characters: u32,
    pub bc6_mask: u32,
    pub bc6_on_equal: *mut Label,
    pub bc7_characters: u32,
    pub bc7_mask: u32,
    pub fallthrough_jump_target: *mut Label,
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
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RegExpMacroAssemblerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn get_code(
        this: *mut Self,
        re_data: DirectHandle<RegExpData>,
        flags: Flags<i32, i32, i32>,
    ) -> DirectHandle<HeapObject> {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).get_code)(
            this,
            rt::same_bytes(re_data),
            rt::same_bytes(flags),
        )
    }

    /// This function is called when code generation is aborted, so that
    /// the assembler could clean up internal data structures.
    #[inline]
    pub unsafe fn aborted_code_generation(this: *mut Self) {}

    /// Signed cp change.
    #[inline(always)]
    pub unsafe fn advance_current_position(this: *mut Self, by: i32) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(this, by)
    }

    /// r[reg] += by.
    #[inline(always)]
    pub unsafe fn advance_register(this: *mut Self, reg: i32, by: i32) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).advance_register)(this, reg, by)
    }

    /// Continues execution from the position pushed on the top of the backtrack
    /// stack by an earlier push_backtrack(Label*).
    #[inline(always)]
    pub unsafe fn backtrack(this: *mut Self) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).backtrack)(this)
    }

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, label: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).bind)(this, label)
    }

    /// Dispatch after looking the current character up in a 2-bits-per-entry
    /// map.  The destinations vector has up to 4 labels.
    #[inline(always)]
    pub unsafe fn check_character(this: *mut Self, c: u32, on_equal: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_character)(this, c, on_equal)
    }

    /// Bitwise and the current character with the given constant and then
    /// check for a match with c.
    #[inline(always)]
    pub unsafe fn check_character_after_and(this: *mut Self, c: u32, and_with: u32, on_equal: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_character_after_and)(this, c, and_with, on_equal)
    }

    #[inline(always)]
    pub unsafe fn check_character_gt(this: *mut Self, limit: u16, on_greater: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_character_gt)(this, limit, on_greater)
    }

    #[inline(always)]
    pub unsafe fn check_character_lt(this: *mut Self, limit: u16, on_less: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_character_lt)(this, limit, on_less)
    }

    #[inline(always)]
    pub unsafe fn check_fixed_length_loop(this: *mut Self, on_tos_equals_current_position: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_fixed_length_loop)(
            this,
            on_tos_equals_current_position,
        )
    }

    #[inline(always)]
    pub unsafe fn check_at_start(this: *mut Self, cp_offset: i32, on_at_start: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_at_start)(this, cp_offset, on_at_start)
    }

    #[inline(always)]
    pub unsafe fn check_not_at_start(this: *mut Self, cp_offset: i32, on_not_at_start: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_not_at_start)(this, cp_offset, on_not_at_start)
    }

    #[inline(always)]
    pub unsafe fn check_not_back_reference(
        this: *mut Self,
        start_reg: i32,
        read_backward: bool,
        on_no_match: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_not_back_reference)(
            this,
            start_reg,
            read_backward,
            on_no_match,
        )
    }

    #[inline(always)]
    pub unsafe fn check_not_back_reference_ignore_case(
        this: *mut Self,
        start_reg: i32,
        read_backward: bool,
        unicode: bool,
        on_no_match: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_not_back_reference_ignore_case)(
            this,
            start_reg,
            read_backward,
            unicode,
            on_no_match,
        )
    }

    /// Check the current character for a match with a literal character.  If we
    /// fail to match then goto the on_failure label.  End of input always
    /// matches.  If the label is nullptr then we should pop a backtrack address
    /// off the stack and go to that.
    #[inline(always)]
    pub unsafe fn check_not_character(this: *mut Self, c: u32, on_not_equal: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_not_character)(this, c, on_not_equal)
    }

    #[inline(always)]
    pub unsafe fn check_not_character_after_and(this: *mut Self, c: u32, and_with: u32, on_not_equal: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_and)(
            this,
            c,
            and_with,
            on_not_equal,
        )
    }

    /// Subtract a constant from the current character, then and with the given
    /// constant and then check for a match with c.
    #[inline(always)]
    pub unsafe fn check_not_character_after_minus_and(
        this: *mut Self,
        c: u16,
        minus: u16,
        and_with: u16,
        on_not_equal: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_minus_and)(
            this,
            c,
            minus,
            and_with,
            on_not_equal,
        )
    }

    #[inline(always)]
    pub unsafe fn check_character_in_range(this: *mut Self, from: u16, to: u16, on_in_range: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_character_in_range)(this, from, to, on_in_range)
    }

    #[inline(always)]
    pub unsafe fn check_character_not_in_range(this: *mut Self, from: u16, to: u16, on_not_in_range: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_character_not_in_range)(
            this,
            from,
            to,
            on_not_in_range,
        )
    }

    /// Returns true if the check was emitted, false otherwise.
    #[inline(always)]
    pub unsafe fn check_character_in_range_array(
        this: *mut Self,
        ranges: *const ZoneList<CharacterRange>,
        on_in_range: *mut Label,
    ) -> bool {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_character_in_range_array)(
            this,
            ranges,
            on_in_range,
        )
    }

    #[inline(always)]
    pub unsafe fn check_character_not_in_range_array(
        this: *mut Self,
        ranges: *const ZoneList<CharacterRange>,
        on_not_in_range: *mut Label,
    ) -> bool {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_character_not_in_range_array)(
            this,
            ranges,
            on_not_in_range,
        )
    }

    /// The current character (modulus the TABLE_SIZE) is looked up in the byte
    /// array, and if the found byte is non-zero, we jump to the on_bit_set label.
    #[inline(always)]
    pub unsafe fn check_bit_in_table(this: *mut Self, table: Handle<ByteArray>, on_bit_set: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_bit_in_table)(
            this,
            rt::same_bytes(table),
            on_bit_set,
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
        this: *mut Self,
        cp_offset: i32,
        table: Handle<ByteArray>,
        nibble_table: Handle<ByteArray>,
        advance_by: i32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_bit_in_table)(
            this,
            cp_offset,
            rt::same_bytes(table),
            rt::same_bytes(nibble_table),
            advance_by,
            bounds_check_offset,
            on_match,
            on_no_match,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_bit_in_table_use_simd(this: *mut Self, advance_by: i32) -> bool {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_bit_in_table_use_simd)(this, advance_by)
    }

    #[inline]
    pub unsafe fn skip_until_bit_in_table_use_simd(this: *mut Self, advance_by: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_and(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_char_and)(
            this,
            cp_offset,
            advance_by,
            character,
            mask,
            bounds_check_offset,
            on_match,
            on_no_match,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_and_use_simd(this: *mut Self, advance_by: i32) -> bool {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_char_and_use_simd)(this, advance_by)
    }

    #[inline]
    pub unsafe fn skip_until_char_and_use_simd(this: *mut Self, advance_by: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_and_simd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_char_and_simd)(
            this,
            cp_offset,
            advance_by,
            character,
            mask,
            bounds_check_offset,
            on_match,
            on_no_match,
        )
    }

    #[inline]
    pub unsafe fn skip_until_char_and_simd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_char)(
            this,
            cp_offset,
            advance_by,
            character,
            bounds_check_offset,
            on_match,
            on_no_match,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_use_simd(this: *mut Self, advance_by: i32) -> bool {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_char_use_simd)(this, advance_by)
    }

    #[inline]
    pub unsafe fn skip_until_char_use_simd(this: *mut Self, advance_by: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_simd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_char_simd)(
            this,
            cp_offset,
            advance_by,
            character,
            bounds_check_offset,
            on_match,
            on_no_match,
        )
    }

    #[inline]
    pub unsafe fn skip_until_char_simd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_or_char(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_char_or_char)(
            this,
            cp_offset,
            advance_by,
            char1,
            char2,
            bounds_check_offset,
            on_match,
            on_no_match,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_or_char_use_simd(this: *mut Self, advance_by: i32) -> bool {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_char_or_char_use_simd)(this, advance_by)
    }

    #[inline]
    pub unsafe fn skip_until_char_or_char_use_simd(this: *mut Self, advance_by: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_char_or_char_simd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_char_or_char_simd)(
            this,
            cp_offset,
            advance_by,
            char1,
            char2,
            bounds_check_offset,
            on_match,
            on_no_match,
        )
    }

    #[inline]
    pub unsafe fn skip_until_char_or_char_simd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_gt_or_not_bit_in_table(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        table: Handle<ByteArray>,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_gt_or_not_bit_in_table)(
            this,
            cp_offset,
            advance_by,
            character,
            rt::same_bytes(table),
            bounds_check_offset,
            on_match,
            on_no_match,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_one_of_masked(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        both_chars: u32,
        both_mask: u32,
        max_offset: i32,
        chars1: u32,
        mask1: u32,
        chars2: u32,
        mask2: u32,
        on_match1: *mut Label,
        on_match2: *mut Label,
        on_failure: *mut Label,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_one_of_masked)(
            this, cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1,
            on_match2, on_failure,
        )
    }
}

impl SkipUntilOneOfMasked3Args {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bc0_cp_offset: 0,
            bc0_advance_by: 0,
            bc0_table: Handle::new(),
            bc0_nibble_table: Handle::new(),
            bc1_bounds_check_offset: 0,
            bc1_on_failure: ptr::null_mut(),
            bc1_cp_offset: 0,
            bc2_characters: 0,
            bc2_mask: 0,
            bc3_by: 0,
            bc4_bounds_check_offset: 0,
            bc4_cp_offset: 0,
            bc5_characters: 0,
            bc5_mask: 0,
            bc5_on_equal: ptr::null_mut(),
            bc6_characters: 0,
            bc6_mask: 0,
            bc6_on_equal: ptr::null_mut(),
            bc7_characters: 0,
            bc7_mask: 0,
            fallthrough_jump_target: ptr::null_mut(),
        }
    }
}

impl RegExpMacroAssembler {
    #[inline(always)]
    pub unsafe fn dyn_skip_until_one_of_masked3_use_simd(
        this: *mut Self,
        args: *const SkipUntilOneOfMasked3Args,
    ) -> bool {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_one_of_masked3_use_simd)(this, args)
    }

    #[inline]
    pub unsafe fn skip_until_one_of_masked3_use_simd(this: *mut Self, args: *const SkipUntilOneOfMasked3Args) -> bool {
        false
    }

    #[inline(always)]
    pub unsafe fn dyn_skip_until_one_of_masked3(this: *mut Self, args: *const SkipUntilOneOfMasked3Args) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).skip_until_one_of_masked3)(this, args)
    }

    #[inline(always)]
    pub unsafe fn dyn_can_table_switch_on_bits(this: *mut Self) -> bool {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).can_table_switch_on_bits)(this)
    }

    /// Dispatches on bits [shift, shift + log2(table_size)) of the current
    /// character: control continues at the code offset stored in the table at
    /// index (current_character >> shift) & (table_size - 1). table_size is a
    /// power of two. The caller later emits the table data in place via
    /// emit_table_switch_table, once every target label is bound. Only emitted
    /// when can_table_switch_on_bits() is true.
    #[inline]
    pub unsafe fn can_table_switch_on_bits(this: *mut Self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_table_switch_on_bits(this: *mut Self, shift: i32, table_size: i32, table: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).table_switch_on_bits)(this, shift, table_size, table)
    }

    #[inline]
    pub unsafe fn table_switch_on_bits(this: *mut Self, shift: i32, table_size: i32, table: *mut Label) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dyn_emit_table_switch_table(this: *mut Self, table: *mut Label, targets: ConstVector<*mut Label>) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).emit_table_switch_table)(this, table, targets)
    }

    #[inline]
    pub unsafe fn emit_table_switch_table(this: *mut Self, table: *mut Label, targets: ConstVector<*mut Label>) {
        unreachable!()
    }

    /// Checks whether the given offset from the current position is is in-bounds.
    /// May overwrite the current character.
    #[inline(always)]
    pub unsafe fn check_position(this: *mut Self, cp_offset: i32, on_outside_input: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_position)(this, cp_offset, on_outside_input)
    }

    /// Check whether a standard/default character class matches the current
    /// character.
    /// May clobber the current loaded character.
    #[inline(always)]
    pub unsafe fn check_special_class_ranges(this: *mut Self, type_: StandardCharacterSet, on_no_match: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).check_special_class_ranges)(this, type_, on_no_match)
    }

    #[inline(always)]
    pub unsafe fn dyn_bind_jump_target(this: *mut Self, label: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).bind_jump_target)(this, label)
    }

    /// Control-flow integrity:
    /// Define a jump target and bind a label.
    #[inline]
    pub unsafe fn bind_jump_target(this: *mut Self, label: *mut Label) { Self::bind(this, label); }

    #[inline(always)]
    pub unsafe fn fail(this: *mut Self) { ((**(this as *const *const RegExpMacroAssemblerVtable)).fail)(this) }

    #[inline(always)]
    pub unsafe fn go_to(this: *mut Self, label: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).go_to)(this, label)
    }

    /// Check whether a register is >= a given constant and go to a label if it
    /// is.  Backtracks instead if the label is nullptr.
    #[inline(always)]
    pub unsafe fn if_register_ge(this: *mut Self, reg: i32, comparand: i32, if_ge: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).if_register_ge)(this, reg, comparand, if_ge)
    }

    /// Check whether a register is < a given constant and go to a label if it is.
    /// Backtracks instead if the label is nullptr.
    #[inline(always)]
    pub unsafe fn if_register_lt(this: *mut Self, reg: i32, comparand: i32, if_lt: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).if_register_lt)(this, reg, comparand, if_lt)
    }

    /// Check whether a register is == to the current position and go to a
    /// label if it is.
    #[inline(always)]
    pub unsafe fn if_register_eq_pos(this: *mut Self, reg: i32, if_eq: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).if_register_eq_pos)(this, reg, if_eq)
    }

    /// Default value for bounds_check_limit.
    /// If set to this default sentinel, bounds_check_offset is computed based on
    /// `cp_offset` and `characters` using `calculate_bounds_check_offset()`.
    pub const DEFAULT_BOUNDS_CHECK_OFFSET: i32 = i32::MIN;

    #[inline(always)]
    pub unsafe fn load_current_character_impl(
        this: *mut Self,
        cp_offset: i32,
        on_end_of_input: *mut Label,
        check_bounds: bool,
        characters: i32,
        bounds_check_offset: i32,
    ) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).load_current_character_impl)(
            this,
            cp_offset,
            on_end_of_input,
            check_bounds,
            characters,
            bounds_check_offset,
        )
    }

    #[inline(always)]
    pub unsafe fn pop_current_position(this: *mut Self) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).pop_current_position)(this)
    }

    #[inline(always)]
    pub unsafe fn pop_register(this: *mut Self, register_index: i32) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).pop_register)(this, register_index)
    }

    /// Pushes the label on the backtrack stack, so that a following Backtrack
    /// will go to this label. Always checks the backtrack stack limit.
    #[inline(always)]
    pub unsafe fn push_backtrack(this: *mut Self, label: *mut Label) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).push_backtrack)(this, label)
    }

    #[inline(always)]
    pub unsafe fn push_current_position(this: *mut Self) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).push_current_position)(this)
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
    pub unsafe fn push_register(this: *mut Self, register_index: i32, check_stack_limit: StackCheckFlag) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).push_register)(
            this,
            register_index,
            check_stack_limit as u8,
        )
    }

    #[inline(always)]
    pub unsafe fn read_current_position_from_register(this: *mut Self, reg: i32) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).read_current_position_from_register)(this, reg)
    }

    #[inline(always)]
    pub unsafe fn read_stack_pointer_from_register(this: *mut Self, reg: i32) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).read_stack_pointer_from_register)(this, reg)
    }

    #[inline(always)]
    pub unsafe fn set_current_position_from_end(this: *mut Self, by: i32) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).set_current_position_from_end)(this, by)
    }

    #[inline(always)]
    pub unsafe fn set_register(this: *mut Self, register_index: i32, to: i32) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).set_register)(this, register_index, to)
    }

    /// Return whether the matching (with a global regexp) will be restarted.
    #[inline(always)]
    pub unsafe fn succeed(this: *mut Self) -> bool {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).succeed)(this)
    }

    #[inline(always)]
    pub unsafe fn write_current_position_to_register(this: *mut Self, reg: i32, cp_offset: i32) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).write_current_position_to_register)(
            this, reg, cp_offset,
        )
    }

    #[inline(always)]
    pub unsafe fn clear_registers(this: *mut Self, reg_from: i32, reg_to: i32) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).clear_registers)(this, reg_from, reg_to)
    }

    #[inline(always)]
    pub unsafe fn write_stack_pointer_to_register(this: *mut Self, reg: i32) {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).write_stack_pointer_to_register)(this, reg)
    }

    #[inline(always)]
    pub unsafe fn masm(this: *mut Self) -> *mut MacroAssembler {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).masm)(this)
    }

    /// Controls after how many backtracks irregexp should abort execution.  If it
    /// can fall back to the experimental engine (see `set_can_fallback`), it will
    /// return the appropriate error code, otherwise it will return the number of
    /// matches found so far (perhaps none).
    #[inline]
    pub unsafe fn set_backtrack_limit(this: *mut Self, backtrack_limit: u32) {
        (*this).backtrack_limit = backtrack_limit;
    }

    /// Set whether or not irregexp can fall back to the experimental engine on
    /// excessive backtracking.  The number of backtracks considered excessive can
    /// be controlled with set_backtrack_limit.
    #[inline]
    pub unsafe fn set_can_fallback(this: *mut Self, val: bool) { (*this).can_fallback = val; }

    /// Whether any op touched the backtrack stack (a push, pop or stackpointer
    /// transfer) while emitting the body.  Set as the body emits and read back at
    /// get_code time; a pattern that never backtracks skips the backtrack stack
    /// setup and the fail label push below.
    #[inline]
    pub unsafe fn backtrack_stack_used(this: *const Self) -> bool { (*this).backtrack_stack_used }

    /// The fail label: the bottom-of-stack backtrack target that exhausting all
    /// real backtracks pops to fail the match.  Set once by the compiler; drivers
    /// other than the compiler (the bytecode-to-native code generator, tests)
    /// leave it unset and emit their own as part of the body.
    #[inline]
    pub unsafe fn set_fail_label(this: *mut Self, label: *mut Label) { (*this).fail_label = label; }

    #[inline(always)]
    pub unsafe fn dyn_prologue_pushes_fail_label(this: *const Self) -> bool {
        ((**(this as *const *const RegExpMacroAssemblerVtable)).prologue_pushes_fail_label)(this)
    }

    /// Whether get_code pushes the fail label from the entry prologue instead of
    /// relying on the compiler's up-front push_backtrack.  Deferring lets the
    /// prologue observe the final backtrack_stack_used() and omit it for patterns
    /// that never backtrack.  Overridden by the assemblers implementing the
    /// elision (x64, arm64).
    #[inline]
    pub unsafe fn prologue_pushes_fail_label(this: *const Self) -> bool { false }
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
    pub unsafe fn set_global_mode(this: *mut Self, mode: RegExpMacroAssemblerGlobalMode) { (*this).global_mode = mode; }

    #[inline]
    pub unsafe fn global(this: *const Self) -> bool {
        !matches!((*this).global_mode, RegExpMacroAssemblerGlobalMode::NOT_GLOBAL)
    }

    #[inline]
    pub unsafe fn global_with_zero_length_check(this: *const Self) -> bool {
        matches!(
            (*this).global_mode,
            RegExpMacroAssemblerGlobalMode::GLOBAL | RegExpMacroAssemblerGlobalMode::GLOBAL_UNICODE
        )
    }

    #[inline]
    pub unsafe fn global_unicode(this: *const Self) -> bool {
        matches!((*this).global_mode, RegExpMacroAssemblerGlobalMode::GLOBAL_UNICODE)
    }

    #[inline]
    pub unsafe fn word_character_map_address() -> usize { &raw const (*WORD_CHARACTER_MAP.p())[0] as usize }

    #[inline]
    pub unsafe fn word_character_map() -> ConstVector<u8> { array_vector_const::<_, 256>(WORD_CHARACTER_MAP.p()) }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    /// Byte size of chars in the string to match (decided by the Mode argument).
    #[inline]
    pub unsafe fn char_size(this: *const Self) -> i32 {
        const { assert!(Self::LATIN1 as i32 as usize == size_of::<u8>()) };
        const { assert!(Self::UC16 as i32 as usize == size_of::<u16>()) };
        Self::mode(this) as i32
    }

    #[inline]
    pub unsafe fn char_mask(this: *const Self) -> u32 { if Self::mode(this) == Self::LATIN1 { 0xff } else { 0xffff } }

    #[inline]
    pub unsafe fn backtrack_limit(this: *const Self) -> u32 { (*this).backtrack_limit }

    #[inline]
    pub unsafe fn can_fallback(this: *const Self) -> bool { (*this).can_fallback }

    #[inline]
    pub unsafe fn set_backtrack_stack_used(this: *mut Self) { (*this).backtrack_stack_used = true; }

    #[inline]
    pub unsafe fn fail_label(this: *const Self) -> *mut Label { (*this).fail_label }

    /// Which mode to generate code for (LATIN1 or UC16).
    #[inline]
    pub unsafe fn mode(this: *const Self) -> RegExpMacroAssemblerMode { (*this).mode }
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
    pub emit_table_switch_table: unsafe fn(*mut RegExpMacroAssembler, *mut Label, ConstVector<*mut Label>),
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
    pub set_global_mode: unsafe fn(*mut RegExpMacroAssembler, u32),
}

pub static REGEXP_MACRO_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<RegExpMacroAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpMacroAssemblerVtable {
            destroy: RegExpMacroAssembler::destroy,
            delete: |p0| unsafe {
                RegExpMacroAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_code: |p0, p1, p2| rt::pure_virtual(),
            aborted_code_generation: RegExpMacroAssembler::aborted_code_generation,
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
            skip_until_bit_in_table_use_simd: RegExpMacroAssembler::skip_until_bit_in_table_use_simd,
            skip_until_char_and: RegExpMacroAssembler::skip_until_char_and,
            skip_until_char_and_use_simd: RegExpMacroAssembler::skip_until_char_and_use_simd,
            skip_until_char_and_simd: RegExpMacroAssembler::skip_until_char_and_simd,
            skip_until_char: RegExpMacroAssembler::skip_until_char,
            skip_until_char_use_simd: RegExpMacroAssembler::skip_until_char_use_simd,
            skip_until_char_simd: RegExpMacroAssembler::skip_until_char_simd,
            skip_until_char_or_char: RegExpMacroAssembler::skip_until_char_or_char,
            skip_until_char_or_char_use_simd: RegExpMacroAssembler::skip_until_char_or_char_use_simd,
            skip_until_char_or_char_simd: RegExpMacroAssembler::skip_until_char_or_char_simd,
            skip_until_gt_or_not_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::skip_until_gt_or_not_bit_in_table(p0, p1, p2, p3, rt::same_bytes(p4), p5, p6, p7)
            },
            skip_until_one_of_masked: RegExpMacroAssembler::skip_until_one_of_masked,
            skip_until_one_of_masked3_use_simd: RegExpMacroAssembler::skip_until_one_of_masked3_use_simd,
            skip_until_one_of_masked3: RegExpMacroAssembler::skip_until_one_of_masked3,
            can_table_switch_on_bits: RegExpMacroAssembler::can_table_switch_on_bits,
            table_switch_on_bits: RegExpMacroAssembler::table_switch_on_bits,
            emit_table_switch_table: RegExpMacroAssembler::emit_table_switch_table,
            check_position: |p0, p1, p2| rt::pure_virtual(),
            check_special_class_ranges: |p0, p1, p2| rt::pure_virtual(),
            bind_jump_target: RegExpMacroAssembler::bind_jump_target,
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
            set_backtrack_limit: RegExpMacroAssembler::set_backtrack_limit,
            set_can_fallback: RegExpMacroAssembler::set_can_fallback,
            set_fail_label: RegExpMacroAssembler::set_fail_label,
            prologue_pushes_fail_label: RegExpMacroAssembler::prologue_pushes_fail_label,
            set_global_mode: |p0, p1| unsafe {
                RegExpMacroAssembler::set_global_mode(p0, RegExpMacroAssemblerGlobalMode::from_raw(p1))
            },
        },
    },));

rt::forward!(RegExpMacroAssembler as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeRegExpMacroAssembler {
    pub base: RegExpMacroAssembler,
    pub range_array_cache: ZoneUnorderedMapFixedUInt16Array,
}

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
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, mode: RegExpMacroAssemblerMode) {
        RegExpMacroAssembler::construct(this as *mut RegExpMacroAssembler, isolate, zone, mode);
        (*this).base.vptr = rt::table!(NATIVE_REGEXP_MACRO_ASSEMBLER_VTABLE);
        ZoneUnorderedMapFixedUInt16Array::construct(&raw mut (*this).range_array_cache, zone, 0);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(NATIVE_REGEXP_MACRO_ASSEMBLER_VTABLE);
        ZoneUnorderedMapFixedUInt16Array::destroy(&raw mut (*this).range_array_cache);
        RegExpMacroAssembler::destroy(this as *mut RegExpMacroAssembler);
    }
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
    pub emit_table_switch_table: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label, ConstVector<*mut Label>),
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
    pub set_global_mode: unsafe fn(*mut NativeRegExpMacroAssembler, u32),
    pub load_current_character_unchecked: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32),
}

pub static NATIVE_REGEXP_MACRO_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<NativeRegExpMacroAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NativeRegExpMacroAssemblerVtable {
            destroy: NativeRegExpMacroAssembler::destroy,
            delete: |p0| unsafe {
                NativeRegExpMacroAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_code: |p0, p1, p2| rt::pure_virtual(),
            aborted_code_generation: |p0| unsafe {
                RegExpMacroAssembler::aborted_code_generation(p0 as *mut RegExpMacroAssembler)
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
                RegExpMacroAssembler::skip_until_bit_in_table_use_simd(p0 as *mut RegExpMacroAssembler, p1)
            },
            skip_until_char_and: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::skip_until_char_and(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6, p7)
            },
            skip_until_char_and_use_simd: |p0, p1| unsafe {
                RegExpMacroAssembler::skip_until_char_and_use_simd(p0 as *mut RegExpMacroAssembler, p1)
            },
            skip_until_char_and_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::skip_until_char_and_simd(
                    p0 as *mut RegExpMacroAssembler,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                )
            },
            skip_until_char: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                RegExpMacroAssembler::skip_until_char(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6)
            },
            skip_until_char_use_simd: |p0, p1| unsafe {
                RegExpMacroAssembler::skip_until_char_use_simd(p0 as *mut RegExpMacroAssembler, p1)
            },
            skip_until_char_simd: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                RegExpMacroAssembler::skip_until_char_simd(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6)
            },
            skip_until_char_or_char: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::skip_until_char_or_char(
                    p0 as *mut RegExpMacroAssembler,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                )
            },
            skip_until_char_or_char_use_simd: |p0, p1| unsafe {
                RegExpMacroAssembler::skip_until_char_or_char_use_simd(p0 as *mut RegExpMacroAssembler, p1)
            },
            skip_until_char_or_char_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::skip_until_char_or_char_simd(
                    p0 as *mut RegExpMacroAssembler,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                )
            },
            skip_until_gt_or_not_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::skip_until_gt_or_not_bit_in_table(
                    p0 as *mut RegExpMacroAssembler,
                    p1,
                    p2,
                    p3,
                    rt::same_bytes(p4),
                    p5,
                    p6,
                    p7,
                )
            },
            skip_until_one_of_masked: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12| unsafe {
                RegExpMacroAssembler::skip_until_one_of_masked(
                    p0 as *mut RegExpMacroAssembler,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                    p8,
                    p9,
                    p10,
                    p11,
                    p12,
                )
            },
            skip_until_one_of_masked3_use_simd: |p0, p1| unsafe {
                RegExpMacroAssembler::skip_until_one_of_masked3_use_simd(p0 as *mut RegExpMacroAssembler, p1)
            },
            skip_until_one_of_masked3: |p0, p1| unsafe {
                RegExpMacroAssembler::skip_until_one_of_masked3(p0 as *mut RegExpMacroAssembler, p1)
            },
            can_table_switch_on_bits: |p0| unsafe {
                RegExpMacroAssembler::can_table_switch_on_bits(p0 as *mut RegExpMacroAssembler)
            },
            table_switch_on_bits: |p0, p1, p2, p3| unsafe {
                RegExpMacroAssembler::table_switch_on_bits(p0 as *mut RegExpMacroAssembler, p1, p2, p3)
            },
            emit_table_switch_table: |p0, p1, p2| unsafe {
                RegExpMacroAssembler::emit_table_switch_table(p0 as *mut RegExpMacroAssembler, p1, p2)
            },
            check_position: |p0, p1, p2| rt::pure_virtual(),
            check_special_class_ranges: |p0, p1, p2| rt::pure_virtual(),
            bind_jump_target: |p0, p1| unsafe {
                RegExpMacroAssembler::bind_jump_target(p0 as *mut RegExpMacroAssembler, p1)
            },
            fail: |p0| rt::pure_virtual(),
            go_to: |p0, p1| rt::pure_virtual(),
            if_register_ge: |p0, p1, p2, p3| rt::pure_virtual(),
            if_register_lt: |p0, p1, p2, p3| rt::pure_virtual(),
            if_register_eq_pos: |p0, p1, p2| rt::pure_virtual(),
            load_current_character_impl: NativeRegExpMacroAssembler::load_current_character_impl,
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
            set_backtrack_limit: |p0, p1| unsafe {
                RegExpMacroAssembler::set_backtrack_limit(p0 as *mut RegExpMacroAssembler, p1)
            },
            set_can_fallback: |p0, p1| unsafe {
                RegExpMacroAssembler::set_can_fallback(p0 as *mut RegExpMacroAssembler, p1)
            },
            set_fail_label: |p0, p1| unsafe {
                RegExpMacroAssembler::set_fail_label(p0 as *mut RegExpMacroAssembler, p1)
            },
            prologue_pushes_fail_label: |p0| unsafe {
                RegExpMacroAssembler::prologue_pushes_fail_label(p0 as *const RegExpMacroAssembler)
            },
            set_global_mode: |p0, p1| unsafe {
                RegExpMacroAssembler::set_global_mode(
                    p0 as *mut RegExpMacroAssembler,
                    RegExpMacroAssemblerGlobalMode::from_raw(p1),
                )
            },
            load_current_character_unchecked: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl RegExpMacroAssembler {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, mode: RegExpMacroAssemblerMode) {
        (*this).vptr = rt::table!(REGEXP_MACRO_ASSEMBLER_VTABLE);
        (*this).backtrack_limit = JSRegExp::NO_BACKTRACK_LIMIT;
        (*this).can_fallback = false;
        (*this).backtrack_stack_used = false;
        (*this).fail_label = ptr::null_mut();
        (*this).global_mode = RegExpMacroAssemblerGlobalMode::NOT_GLOBAL;
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).mode = mode;
    }

    pub unsafe fn log_code(
        this: *mut Self,
        isolate: *mut Isolate,
        code: DirectHandle<Code>,
        re_data: DirectHandle<RegExpData>,
        flags: Flags<i32, i32, i32>,
    ) {
        Logger::regexp_code_create_event(
            Isolate::logger(isolate),
            cast::<AbstractCode, Code, _, DirectHandle<AbstractCode>>(code),
            direct_handle_tagged::<String, Tagged<String>>(
                RegExpData::escaped_source(re_data.arrow().arrow().arrow()),
                isolate,
            ),
            flags,
        );
    }

    pub unsafe fn has_backtrack_limit(this: *const Self) -> bool {
        (*this).backtrack_limit != JSRegExp::NO_BACKTRACK_LIMIT
    }

    /// The maximal number of pushes between stack checks. Users must supply
    /// CheckStackLimit flag to push operations (instead of NoStackLimitCheck)
    /// at least once for every stack_limit() pushes that are executed.
    pub unsafe fn stack_limit_slack_slot_count(this: *const Self) -> i32 { Stack::STACK_LIMIT_SLACK_SLOT_COUNT }

    pub unsafe fn can_read_unaligned(this: *const Self) -> bool {
        UNALIGNED_READ_SUPPORTED && V8_FLAGS.enable_regexp_unaligned_accesses.to_value()
    }

    /// Compare two-byte strings case insensitively.
    ///
    /// Called from generated code.
    pub unsafe fn case_insensitive_compare_non_unicode(
        byte_offset1: usize,
        byte_offset2: usize,
        byte_length: usize,
        isolate: *mut Isolate,
    ) -> i32 {
        // This function is not allowed to cause a garbage collection.
        // A GC might move the calling generated code and invalidate the
        // return address on the stack.
        rt::dcheck!(0 == byte_length % 2);
        let length = byte_length / 2;
        let substring1 = byte_offset1 as *mut u16;
        let substring2 = byte_offset2 as *mut u16;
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
        isolate: *mut Isolate,
    ) -> i32 {
        // This function is not allowed to cause a garbage collection.
        // A GC might move the calling generated code and invalidate the
        // return address on the stack.
        rt::dcheck!(0 == byte_length % 2);
        // Canonicalize (ECMA-262 22.2.2.9.2) applies the simple case folding of
        // each code point separately.
        let length = (byte_length >> 1) as i32;
        let str1 = byte_offset1 as *const u16;
        let str2 = byte_offset2 as *const u16;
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

pub unsafe fn hash(ranges: *const ZoneList<CharacterRange>) -> u32 {
    let mut seed: usize = 0;
    let mut i: i32 = 0;
    while i < ZoneList::length(ranges) {
        let r = ZoneList::at(ranges, i) as *const CharacterRange;
        seed = hash_combine_with_3_args::<usize, u32, u32>(seed, &(*r).from(), &(*r).to());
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

pub unsafe fn range_array_length_for(ranges: *const ZoneList<CharacterRange>) -> u32 {
    let int_ranges_length = ZoneList::length(ranges);
    rt::dcheck!(int_ranges_length > 0);
    let ranges_length = int_ranges_length as u32;
    if mask_end_of_range_marker((*ZoneList::at(ranges, ranges_length.wrapping_sub(1) as i32)).to()) == MAX_UINT16 as u32
    {
        ranges_length.wrapping_mul(2).wrapping_sub(1)
    } else {
        ranges_length.wrapping_mul(2)
    }
}

pub unsafe fn equals(lhs: *const ZoneList<CharacterRange>, rhs: DirectHandle<FixedUInt16Array>) -> bool {
    let rhs_length =
        *SafeHeapObjectSize::value_move(&mut FixedUInt16Array::length::<FixedArrayBase>(rhs.arrow().arrow().arrow()));
    if rhs_length != range_array_length_for(lhs) {
        return false;
    }
    let lhs_length = ZoneList::length(lhs);
    rt::dcheck!(lhs_length >= 0);
    for i in 0..lhs_length as u32 {
        let r = ZoneList::at(lhs, i as i32) as *const CharacterRange;
        rt::dcheck!(i <= MAX_UINT32 / 2);
        if FixedUInt16Array::get(rhs.arrow().arrow().arrow(), i.wrapping_mul(2)) as u32 != (*r).from() {
            return false;
        }
        if i.wrapping_mul(2).wrapping_add(1) == rhs_length {
            break;
        }
        rt::dcheck!(i <= (MAX_UINT32 - 1) / 2);
        if FixedUInt16Array::get(rhs.arrow().arrow().arrow(), i.wrapping_mul(2).wrapping_add(1)) as u32
            != (*r).to().wrapping_add(1)
        {
            return false;
        }
    }
    true
}

pub unsafe fn make_range_array(
    isolate: *mut Isolate,
    ranges: *const ZoneList<CharacterRange>,
) -> Handle<FixedUInt16Array> {
    let ranges_length = ZoneList::length(ranges) as u32;
    rt::dcheck!(ranges_length <= MAX_INT as u32);
    let range_array_length = range_array_length_for(ranges);
    let range_array = FixedUInt16Array::make_u16(isolate, range_array_length);
    for i in 0..ranges_length {
        let r = ZoneList::at(ranges, i as i32) as *const CharacterRange;
        rt::dcheck!((*r).from() <= MAX_UINT16 as u32);
        rt::dcheck!(i <= MAX_UINT32 / 2);
        FixedUInt16Array::set(range_array.arrow().arrow(), i.wrapping_mul(2), (*r).from() as u16);
        let to = mask_end_of_range_marker((*r).to());
        if i == ranges_length - 1 && to == MAX_UINT16 as u32 {
            rt::dcheck!(range_array_length == ranges_length.wrapping_mul(2).wrapping_sub(1));
            // Avoid overflow by leaving the last range open-ended.
            break;
        }
        rt::dcheck!(to < MAX_UINT16 as u32);
        rt::dcheck!(i <= (MAX_UINT32 - 1) / 2);
        FixedUInt16Array::set(
            range_array.arrow().arrow(),
            i.wrapping_mul(2).wrapping_add(1),
            to.wrapping_add(1) as u16,
        ); // Exclusive.
    }
    range_array
}

impl NativeRegExpMacroAssembler {
    pub unsafe fn get_or_add_range_array(
        this: *mut Self,
        ranges: *const ZoneList<CharacterRange>,
    ) -> Handle<ByteArray> {
        let hash = self::hash(ranges);
        let it = UnorderedMapFixedUInt16Array::find_mut_2(&raw mut (*this).range_array_cache.base, &raw const hash);
        if !eq(it, UnorderedMapFixedUInt16Array::end_mut(&raw mut (*this).range_array_cache.base)) {
            let mut range_array = (*it.arrow()).second;
            if equals(ranges, DirectHandle::from_handle(range_array)) {
                return Handle::from_handle(range_array);
            }
        }
        let mut range_array =
            make_range_array(RegExpMacroAssembler::isolate(this as *const RegExpMacroAssembler), ranges);
        UnorderedMapFixedUInt16Array::insert_or_assign::<Handle<FixedUInt16Array>>(
            &raw mut (*this).range_array_cache.base,
            &raw const hash,
            &raw mut range_array,
        );
        Handle::from_handle(range_array)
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
        let ranges_len =
            *SafeHeapObjectSize::value_move(&mut FixedUInt16Array::length::<FixedArrayBase>(ranges.arrow()));
        rt::dcheck!(ranges_len >= 1);
        // Shortcut for fully out of range chars.
        if current_char < FixedUInt16Array::get(ranges.arrow(), 0) as u32 {
            return IS_CHARACTER_IN_RANGE_ARRAY_FALSE;
        }
        if current_char >= FixedUInt16Array::get(ranges.arrow(), ranges_len.wrapping_sub(1)) as u32 {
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
            let elem = FixedUInt16Array::get(ranges.arrow(), mid as u32);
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
        let current_char_ge_last_elem = current_char >= FixedUInt16Array::get(ranges.arrow(), mid as u32) as u32;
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
    pub unsafe fn check_not_in_surrogate_pair(this: *mut Self, cp_offset: i32, on_failure: *mut Label) {
        let mut ok = Label::new();
        // Check that current character is not a trail surrogate.
        Self::load_current_character(this, cp_offset, &raw mut ok, true, 1, Self::DEFAULT_BOUNDS_CHECK_OFFSET);
        Self::check_character_not_in_range(this, TRAIL_SURROGATE_START as u16, TRAIL_SURROGATE_END as u16, &raw mut ok);
        // Check that previous character is not a lead surrogate.
        Self::load_current_character(
            this,
            cp_offset.wrapping_sub(1),
            &raw mut ok,
            true,
            1,
            Self::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        Self::check_character_in_range(this, LEAD_SURROGATE_START as u16, LEAD_SURROGATE_END as u16, on_failure);
        Self::bind(this, &raw mut ok);
    }

    /// Step forward by 1 character/code point in the unanchored search loop.
    pub unsafe fn unanchored_advance(this: *mut Self, unicode: bool, on_failure: *mut Label) {
        if unicode && Self::mode(this) == Self::UC16 {
            // 2-byte Unicode mode: Step forward by 1 code point dynamically.
            let mut is_lead_surrogate = Label::new();
            let mut advance_1_char = Label::new();
            let mut advance_2_chars = Label::new();
            let mut done = Label::new();
            Self::load_current_character(this, 0, on_failure, true, 1, Self::DEFAULT_BOUNDS_CHECK_OFFSET);
            // Check if lead surrogate [0xD800, 0xDBFF]
            Self::check_character_in_range(
                this,
                LEAD_SURROGATE_START as u16,
                LEAD_SURROGATE_END as u16,
                &raw mut is_lead_surrogate,
            );
            // BMP character (non-lead-surrogate)
            Self::advance_current_position(this, 1);
            Self::go_to(this, &raw mut done);
            Self::bind(this, &raw mut is_lead_surrogate);
            Self::load_current_character(this, 1, &raw mut advance_1_char, true, 1, Self::DEFAULT_BOUNDS_CHECK_OFFSET);
            // Check if trail surrogate [0xDC00, 0xDFFF]
            Self::check_character_in_range(
                this,
                TRAIL_SURROGATE_START as u16,
                TRAIL_SURROGATE_END as u16,
                &raw mut advance_2_chars,
            );
            Self::bind(this, &raw mut advance_1_char);
            Self::advance_current_position(this, 1);
            Self::go_to(this, &raw mut done);
            Self::bind(this, &raw mut advance_2_chars);
            Self::advance_current_position(this, 2);
            Self::bind(this, &raw mut done);
        } else {
            // Non-Unicode or 1-byte: Step forward by 1 code unit without loading
            // character.
            Self::check_position(this, 0, on_failure);
            Self::advance_current_position(this, 1);
        }
    }

    pub unsafe fn calculate_bounds_check_offset(this: *mut Self, cp_offset: i32, characters: i32) -> i32 {
        if cp_offset >= 0 { cp_offset.wrapping_add(characters).wrapping_sub(1) } else { cp_offset }
    }

    pub unsafe fn load_current_character(
        this: *mut Self,
        cp_offset: i32,
        on_end_of_input: *mut Label,
        check_bounds: bool,
        characters: i32,
        mut bounds_check_offset: i32,
    ) {
        rt::dcheck!(
            !(bounds_check_offset < 0)
                || (bounds_check_offset == Self::DEFAULT_BOUNDS_CHECK_OFFSET || bounds_check_offset == cp_offset)
        );
        if bounds_check_offset == Self::DEFAULT_BOUNDS_CHECK_OFFSET {
            bounds_check_offset = Self::calculate_bounds_check_offset(this, cp_offset, characters);
        }
        Self::load_current_character_impl(
            this,
            cp_offset,
            on_end_of_input,
            check_bounds,
            characters,
            bounds_check_offset,
        );
    }
}

impl NativeRegExpMacroAssembler {
    pub unsafe fn load_current_character_impl(
        this: *mut Self,
        cp_offset: i32,
        on_end_of_input: *mut Label,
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
            RegExpMacroAssemblerX64::check_position(
                this as *mut RegExpMacroAssemblerX64,
                bounds_check_offset,
                on_end_of_input,
            );
        }
        RegExpMacroAssemblerX64::load_current_character_unchecked(
            this as *mut RegExpMacroAssemblerX64,
            cp_offset,
            characters,
        );
    }
}

impl RegExpMacroAssembler {
    pub unsafe fn skip_until_char_and(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        let emit_scalar_check = move || {
            Self::load_current_character(this, cp_offset, on_no_match, true, 1, bounds_check_offset);
            Self::check_character_after_and(this, character, mask, on_match);
            Self::advance_current_position(this, advance_by);
        };
        if Self::dyn_skip_until_char_and_use_simd(this, advance_by) {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            emit_scalar_check();
            Self::dyn_skip_until_char_and_simd(
                this,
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
        Self::bind(this, &raw mut loop_);
        emit_scalar_check();
        Self::go_to(this, &raw mut loop_);
    }

    pub unsafe fn skip_until_char(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        let emit_scalar_check = move || {
            Self::load_current_character(this, cp_offset, on_no_match, true, 1, bounds_check_offset);
            Self::check_character(this, character, on_match);
            Self::advance_current_position(this, advance_by);
        };
        if Self::dyn_skip_until_char_use_simd(this, advance_by) {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            emit_scalar_check();
            Self::dyn_skip_until_char_simd(
                this,
                cp_offset,
                advance_by,
                character,
                bounds_check_offset,
                on_match,
                on_no_match,
            );
        }
        // Fallback scalar loop
        let mut loop_ = Label::new();
        Self::bind(this, &raw mut loop_);
        emit_scalar_check();
        Self::go_to(this, &raw mut loop_);
    }

    pub unsafe fn skip_until_char_or_char(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        let emit_scalar_check = move || {
            Self::load_current_character(this, cp_offset, on_no_match, true, 1, bounds_check_offset);
            Self::check_character(this, char1, on_match);
            Self::check_character(this, char2, on_match);
            Self::advance_current_position(this, advance_by);
        };
        if Self::dyn_skip_until_char_or_char_use_simd(this, advance_by) {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            emit_scalar_check();
            Self::dyn_skip_until_char_or_char_simd(
                this,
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
        Self::bind(this, &raw mut loop_);
        emit_scalar_check();
        Self::go_to(this, &raw mut loop_);
    }

    pub unsafe fn skip_until_gt_or_not_bit_in_table(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        table: Handle<ByteArray>,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        // DCHECK(base::IsInRange(character, std::numeric_limits<base::uc16>::min(),
        //     std::numeric_limits<base::uc16>::max()));
        let mut loop_ = Label::new();
        let mut advance_and_continue = Label::new();
        Self::bind(this, &raw mut loop_);
        Self::load_current_character(this, cp_offset, on_no_match, true, 1, bounds_check_offset);
        Self::check_character_gt(this, character as u16, on_match);
        Self::check_bit_in_table(this, table, &raw mut advance_and_continue);
        Self::go_to(this, on_match);
        Self::bind(this, &raw mut advance_and_continue);
        Self::advance_current_position(this, advance_by);
        Self::go_to(this, &raw mut loop_);
    }

    pub unsafe fn skip_until_one_of_masked(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        both_chars: u32,
        both_mask: u32,
        max_offset: i32,
        chars1: u32,
        mask1: u32,
        chars2: u32,
        mask2: u32,
        on_match1: *mut Label,
        on_match2: *mut Label,
        on_failure: *mut Label,
    ) {
        let mut loop_ = Label::new();
        let mut found = Label::new();
        Self::bind(this, &raw mut loop_);
        Self::check_position(this, max_offset, on_failure);
        Self::load_current_character(this, cp_offset, on_failure, false, 4, Self::DEFAULT_BOUNDS_CHECK_OFFSET);
        Self::check_character_after_and(this, both_chars, both_mask, &raw mut found);
        Self::advance_current_position(this, advance_by);
        Self::go_to(this, &raw mut loop_);
        Self::bind(this, &raw mut found);
        Self::check_character_after_and(this, chars1, mask1, on_match1);
        Self::check_character_after_and(this, chars2, mask2, on_match2);
        Self::advance_current_position(this, advance_by);
        Self::go_to(this, &raw mut loop_);
    }

    /// Check whether a special character class has custom support for more
    /// optimized code.
    pub unsafe fn can_optimize_special_class_ranges(this: *const Self, character_set: StandardCharacterSet) -> bool {
        if character_set == standard_character_set::NOT_WHITESPACE {
            // The emitted code for generic character classes is good enough.
            return false;
        }
        if character_set == standard_character_set::WHITESPACE && Self::mode(this) != Self::LATIN1 {
            // TODO(pthier): Support \s for 2-byte inputs.
            return false;
        }
        true
    }

    pub unsafe fn skip_until_one_of_masked3(this: *mut Self, args: *const SkipUntilOneOfMasked3Args) {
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
        Self::bind(this, &raw mut bc0_skip_until_bit_in_table);
        Self::skip_until_bit_in_table(
            this,
            (*args).bc0_cp_offset,
            (*args).bc0_table,
            (*args).bc0_nibble_table,
            (*args).bc0_advance_by,
            (*args).bc0_cp_offset,
            &raw mut bc1_load_4_current_chars,
            &raw mut bc1_load_4_current_chars,
        );
        Self::bind(this, &raw mut bc1_load_4_current_chars);
        Self::load_current_character(
            this,
            (*args).bc1_cp_offset,
            (*args).bc1_on_failure,
            true,
            4,
            (*args).bc1_bounds_check_offset,
        );
        Self::check_character_after_and(
            this,
            (*args).bc2_characters,
            (*args).bc2_mask,
            &raw mut bc4_load_4_current_chars,
        );
        Self::bind(this, &raw mut bc3_advance_cp_and_goto);
        Self::advance_current_position(this, (*args).bc3_by);
        Self::go_to(this, &raw mut bc0_skip_until_bit_in_table);
        Self::bind(this, &raw mut bc4_load_4_current_chars);
        Self::load_current_character(
            this,
            (*args).bc4_cp_offset,
            &raw mut bc3_advance_cp_and_goto,
            true,
            4,
            (*args).bc4_bounds_check_offset,
        );
        Self::check_character_after_and(this, (*args).bc5_characters, (*args).bc5_mask, (*args).bc5_on_equal);
        Self::check_character_after_and(this, (*args).bc6_characters, (*args).bc6_mask, (*args).bc6_on_equal);
        Self::check_not_character_after_and(
            this,
            (*args).bc7_characters,
            (*args).bc7_mask,
            &raw mut bc3_advance_cp_and_goto,
        );
        Self::go_to(this, (*args).fallthrough_jump_target);
    }
}

impl NativeRegExpMacroAssembler {
    /// Called from generated code.
    /// This method may only be called after an interrupt.
    pub unsafe fn check_stack_guard_state(
        isolate: *mut Isolate,
        start_index: i32,
        call_origin: RegExpCallOrigin,
        return_address: *mut usize,
        re_code: Tagged<InstructionStream>,
        subject: *mut usize,
        input_start: *mut *const u8,
        input_end: *mut *const u8,
        gap: usize,
    ) -> i32 {
        let no_gc = DisallowGarbageCollection::new();
        let old_pc = PointerAuthentication::authenticate_pc(return_address, 0);
        // DCHECK_LE(re_code->instruction_start(), old_pc);
        // DCHECK_LE(old_pc, re_code->code(ACQUIRE_LOAD)->instruction_end());
        let mut check = StackLimitCheck::new(isolate);
        let js_has_overflowed = StackLimitCheck::js_has_overflowed(&raw const check, gap);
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
            } else if StackLimitCheck::interrupt_requested(&raw mut check, InterruptLevel::AnyEffect) {
                return NativeRegExpMacroAssemblerResult::RETRY as i32;
            } else {
                return 0;
            }
        }
        rt::dcheck!(matches!(call_origin, RegExpCallOrigin::FromRuntime));
        // Prepare for possible GC.
        let _handles = rt::scoped(HandleScope::new(isolate));
        let code_handle = DirectHandle::with_object(re_code, isolate);
        let subject_handle = DirectHandle::with_object(
            cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(*subject)),
            isolate,
        );
        let is_one_byte = String::is_one_byte_representation_underneath(subject_handle.deref());
        let mut return_value: i32 = 0;
        if js_has_overflowed {
            Isolate::stack_overflow(isolate);
            return_value = NativeRegExpMacroAssemblerResult::EXCEPTION as i32;
        } else if StackLimitCheck::interrupt_requested(&raw mut check, InterruptLevel::AnyEffect) {
            let result = StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect);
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
            let delta = HeapObject::address(code_handle.arrow().arrow().arrow() as *const HeapObject)
                .wrapping_sub(re_code.base.address()) as isize;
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
                *subject = HeapObject::ptr(subject_handle.arrow().arrow().arrow() as *const HeapObject);
                let byte_length: isize = rt::ptr_diff(*input_end, *input_start);
                *input_start = String::address_of_character_at(
                    subject_handle.arrow().arrow().arrow(),
                    start_index as u32,
                    &raw const no_gc,
                );
                *input_end = (*input_start).offset(byte_length);
            }
        }
        return_value
    }

    /// Returns a {Result} sentinel, or the number of successful matches.
    pub unsafe fn match_(
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String>,
        is_one_byte: bool,
        offsets_vector: *mut i32,
        offsets_vector_length: i32,
        previous_index: i32,
        isolate: *mut Isolate,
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
        let char_length = (String::length(subject_ptr.arrow()) as i32).wrapping_sub(start_offset);
        let mut slice_offset: i32 = 0;
        // The string has been flattened, so if it is a cons string it contains the
        // full string in the first part.
        if StringShape::new(subject_ptr).is_cons() {
            // DCHECK_EQ(0, Cast<ConsString>(subject_ptr)->second()->length());
            subject_ptr = ConsString::first(cast::<ConsString, String, _, Tagged<ConsString>>(subject_ptr).arrow());
        } else if StringShape::new(subject_ptr).is_sliced() {
            let slice = cast::<SlicedString, String, _, Tagged<SlicedString>>(subject_ptr);
            subject_ptr = SlicedString::parent(slice.arrow());
            slice_offset = SlicedString::offset(slice.arrow());
        }
        if StringShape::new(subject_ptr).is_thin() {
            Tagged::assign::<InternalizedString, _>(
                &raw mut subject_ptr,
                ThinString::actual(cast::<ThinString, String, _, Tagged<ThinString>>(subject_ptr).arrow()),
            );
        }
        rt::dcheck!(is_external_string_heap_object(subject_ptr.base) || is_seq_string_heap_object(subject_ptr.base));
        // String is now either Sequential or External
        let char_size_shift: i32 = if is_one_byte { 0 } else { 1 };
        let no_gc = DisallowGarbageCollection::new();
        let input_start = String::address_of_character_at(
            subject_ptr.arrow(),
            start_offset.wrapping_add(slice_offset) as u32,
            &raw const no_gc,
        );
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
        input_start: *const u8,
        input_end: *const u8,
        output: *mut i32,
        output_size: i32,
        isolate: *mut Isolate,
        regexp: Tagged<JSRegExp>,
    ) -> i32 {
        let data = JSRegExp::data(regexp.arrow(), IsolateForSandbox::new(isolate));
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
        input_start: *const u8,
        input_end: *const u8,
        is_one_byte: bool,
        output: *mut i32,
        output_size: i32,
        isolate: *mut Isolate,
        regexp_data: Tagged<IrRegExpData>,
    ) -> i32 {
        let code = IrRegExpData::code(regexp_data.arrow(), IsolateForSandbox::new(isolate), is_one_byte);
        // Ensure code is in sync with subject strings 1-byte/2-byte.
        // Code should always be RegExp JIT code (no trampoline).
        let _cmp = cmp_eq_impl_code_kind(Code::kind(code.arrow()), CodeKind::REGEXP);
        rt::check!(_cmp, v8_fatal, c"code->kind() == CodeKind::REGEXP");
        let call_origin = RegExpCallOrigin::FromRuntime;
        let mut fn_ = GeneratedCodeI32::from_code(isolate, code);
        let result = GeneratedCodeI32::call_sandboxed_i32(
            &raw mut fn_,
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
        if result == NativeRegExpMacroAssemblerResult::EXCEPTION as i32 && !Isolate::has_exception(isolate) {
            // We detected a stack overflow (on the backtrack stack) in RegExp code,
            // but haven't created the exception yet. Additionally, we allow heap
            // allocation because even though it invalidates {input_start} and
            // {input_end}, we are about to return anyway.
            Isolate::stack_overflow(isolate);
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
    pub unsafe fn grow_stack(isolate: *mut Isolate) -> usize {
        let regexp_stack = Isolate::regexp_stack(isolate);
        let old_size = Stack::memory_size(regexp_stack);
        let new_stack_base = Stack::ensure_capacity(regexp_stack, old_size.wrapping_mul(2));
        if new_stack_base == NULL_ADDRESS {
            return NULL_ADDRESS;
        }
        Stack::stack_pointer(regexp_stack)
    }
}
