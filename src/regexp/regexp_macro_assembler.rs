// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-macro-assembler.cc, src/regexp/regexp-macro-assembler.h

use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_u32_cdc7};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bounds::base_IsInRange_T_T_T_20_45e13;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_ArrayVector_T_243_66e3b, base_Vector_d161b};
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::kMaxUInt16;
use crate::src::copies::base::hashing::hash_combine_usize_u32_u32;
use crate::src::copies::base::logging::CmpEQImpl_CodeKind_CodeKind;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::simulator::GeneratedCode_i32_usize_i32_e601;
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_FixedUInt16Array, Handle, HandleScope, Handle_FixedUInt16Array,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::logging::code_events::Logger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::{
    SbxCast, internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedIntegerArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData};
use crate::src::objects::oddball_predicates::IsExceptionHole;
use crate::src::objects::string::{ConsString, InternalizedString, SlicedString, StringShape, String_, ThinString};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::regexp::regexp::{RegExp, RegExp_CallOrigin};
use crate::src::regexp::regexp_ast::{CharacterRange, StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_macro_assembler_arch::kUnalignedReadSupported;
use crate::src::regexp::regexp_stack::Stack;
use crate::src::regexp::special_case::{CaseFolding, case_folding_mode};
use crate::src::regexp::x64::regexp_macro_assembler_x64::RegExpMacroAssemblerX64;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneUnorderedMap_u32_Handle_FixedUInt16Array;
use crate::src::zone::zone_list::ZoneList;

impl RegExpMacroAssembler {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, mode: RegExpMacroAssembler_Mode) {
        (*this).vptr = &raw const RegExpMacroAssembler_VTABLE.0.0.slots as *const rt::Table;
        (*this).backtrack_limit_ = JSRegExp::kNoBacktrackLimit;
        (*this).can_fallback_ = false;
        (*this).backtrack_stack_used_ = false;
        (*this).fail_label_ = std::ptr::null_mut::<Label>();
        (*this).global_mode_ = Self::NOT_GLOBAL;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).mode_ = mode;
    }

    pub unsafe fn LogCode(
        this: *mut Self,
        isolate: *mut Isolate,
        code: DirectHandle<Code>,
        re_data: DirectHandle<RegExpData>,
        flags: Flags<i32>,
    ) {
        Logger::RegExpCodeCreateEvent(
            Isolate::logger(isolate),
            internal_Cast_T_SourceLocation_520_cef79::<Code, AbstractCode>(code, SourceLocation::CurrentIfDebug()),
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                RegExpData::escaped_source(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ),
            flags,
        );
    }

    pub unsafe fn has_backtrack_limit(this: *const Self) -> bool {
        (*this).backtrack_limit_ != JSRegExp::kNoBacktrackLimit
    }

    /// The maximal number of pushes between stack checks. Users must supply
    /// kCheckStackLimit flag to push operations (instead of kNoStackLimitCheck)
    /// at least once for every stack_limit() pushes that are executed.
    pub unsafe fn stack_limit_slack_slot_count(this: *const Self) -> i32 { Stack::kStackLimitSlackSlotCount }

    pub unsafe fn CanReadUnaligned(this: *const Self) -> bool {
        kUnalignedReadSupported && (*v8_flags.p()).enable_regexp_unaligned_accesses.to_bool()
    }

    /// Compare two-byte strings case insensitively.
    ///
    /// Called from generated code.
    pub unsafe fn CaseInsensitiveCompareNonUnicode(
        byte_offset1: usize,
        byte_offset2: usize,
        byte_length: usize,
        isolate: *mut Isolate,
    ) -> i32 {
        // This function is not allowed to cause a garbage collection.
        // A GC might move the calling generated code and invalidate the
        // return address on the stack.
        let length = byte_length / 2;
        let substring1 = byte_offset1 as *mut u16;
        let substring2 = byte_offset2 as *mut u16;
        for i in 0..length {
            let c1 = *substring1.add(i) as i32;
            let c2 = *substring2.add(i) as i32;
            if c1 == c2 {
                continue;
            }
            if CaseFolding::EquivalenceKey(c1, case_folding_mode::kNonUnicode)
                != CaseFolding::EquivalenceKey(c2, case_folding_mode::kNonUnicode)
            {
                return 0;
            }
        }
        1
    }

    pub unsafe fn CaseInsensitiveCompareUnicode(
        byte_offset1: usize,
        byte_offset2: usize,
        byte_length: usize,
        isolate: *mut Isolate,
    ) -> i32 {
        // This function is not allowed to cause a garbage collection.
        // A GC might move the calling generated code and invalidate the
        // return address on the stack.
        // Canonicalize (ECMA-262 22.2.2.9.2) applies the simple case folding of
        // each code point separately.
        let length = (byte_length >> 1) as i32;
        let str1 = byte_offset1 as *const u16;
        let str2 = byte_offset2 as *const u16;
        let mut i1: i32 = 0;
        let mut i2: i32 = 0;
        while i1 < length {
            let mut c1 = *str1.offset(i1 as isize) as i32;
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
            let mut c2 = *str2.offset(i2 as isize) as i32;
            i2 = i2.wrapping_add(1);
            if (c2 & -1024) == 0xd800 {
                let mut c2_3: u16 = 0;
                if i2 != length
                    && ({
                        c2_3 = *str2.offset(i2 as isize);
                        c2_3
                    } as u32
                        & 0xfffffc00)
                        == 0xdc00
                {
                    i2 = i2.wrapping_add(1);
                    c2 = (c2 << 10).wrapping_add(c2_3 as i32).wrapping_sub((0xd800 << 10) + 0xdc00 - 0x10000);
                }
            }
            if i1 != i2 {
                return 0;
            }
            if c1 == c2 {
                continue;
            }
            if CaseFolding::EquivalenceKey(c1, case_folding_mode::kUnicode)
                != CaseFolding::EquivalenceKey(c2, case_folding_mode::kUnicode)
            {
                return 0;
            }
        }
        1
    }
}

pub unsafe fn Hash(ranges: *const ZoneList<CharacterRange>) -> u32 {
    let mut seed: usize = 0;
    let mut i: i32 = 0;
    while i < ZoneList::<CharacterRange>::length(ranges) {
        let r = ZoneList::<CharacterRange>::at(ranges, i) as *const CharacterRange;
        seed = hash_combine_usize_u32_u32(seed, &(*r).from(), &(*r).to());
        i = i.wrapping_add(1);
    }
    seed as u32
}

#[inline]
pub unsafe fn MaskEndOfRangeMarker(c: u32) -> u32 {
    // CharacterRanges may use 0x10ffff as the end-of-range marker irrespective
    // of whether the regexp IsUnicode or not; translate the marker value here.
    c & 0xffff
}

pub unsafe fn RangeArrayLengthFor(ranges: *const ZoneList<CharacterRange>) -> u32 {
    let int_ranges_length = ZoneList::<CharacterRange>::length(ranges);
    let ranges_length = int_ranges_length as u32;
    if MaskEndOfRangeMarker((*ZoneList::<CharacterRange>::at(ranges, ranges_length.wrapping_sub(1) as i32)).to())
        == kMaxUInt16 as u32
    {
        ranges_length.wrapping_mul(2).wrapping_sub(1)
    } else {
        ranges_length.wrapping_mul(2)
    }
}

pub unsafe fn Equals(lhs: *const ZoneList<CharacterRange>, rhs: DirectHandle_FixedUInt16Array) -> bool {
    let rhs_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedIntegerArrayBase::<
        u16,
        ByteArray,
    >::internal_length_const_2ac3f(
        rhs.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    ));
    if rhs_length != RangeArrayLengthFor(lhs) {
        return false;
    }
    let lhs_length = ZoneList::<CharacterRange>::length(lhs);
    for i in 0..lhs_length as u32 {
        let r = ZoneList::<CharacterRange>::at(lhs, i as i32) as *const CharacterRange;
        if FixedIntegerArrayBase::<u16, ByteArray>::internal_get_u32_const_3915d(
            rhs.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            i.wrapping_mul(2),
        ) as u32
            != (*r).from()
        {
            return false;
        }
        if i.wrapping_mul(2).wrapping_add(1) == rhs_length {
            break;
        }
        if FixedIntegerArrayBase::<u16, ByteArray>::internal_get_u32_const_3915d(
            rhs.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            i.wrapping_mul(2).wrapping_add(1),
        ) as u32
            != (*r).to().wrapping_add(1)
        {
            return false;
        }
    }
    true
}

pub unsafe fn MakeRangeArray(
    isolate: *mut Isolate,
    ranges: *const ZoneList<CharacterRange>,
) -> Handle_FixedUInt16Array {
    let ranges_length = ZoneList::<CharacterRange>::length(ranges) as u32;
    let range_array_length = RangeArrayLengthFor(ranges);
    let range_array = FixedIntegerArrayBase::<u16, ByteArray>::internal_New_Isolate_Isolate_ptr_u32_330_ea940(
        isolate,
        range_array_length,
    );
    for i in 0..ranges_length {
        let r = ZoneList::<CharacterRange>::at(ranges, i as i32) as *const CharacterRange;
        FixedIntegerArrayBase::<u16, ByteArray>::set(
            range_array.internal_op_arrow_const_e867b().op_arrow(),
            i.wrapping_mul(2),
            (*r).from() as u16,
        );
        let to = MaskEndOfRangeMarker((*r).to());
        if i == ranges_length.wrapping_sub(1) && to == kMaxUInt16 as u32 {
            // Avoid overflow by leaving the last range open-ended.
            break;
        }
        FixedIntegerArrayBase::<u16, ByteArray>::set(
            range_array.internal_op_arrow_const_e867b().op_arrow(),
            i.wrapping_mul(2).wrapping_add(1),
            to.wrapping_add(1) as u16,
        ); // Exclusive.
    }
    range_array
}

impl NativeRegExpMacroAssembler {
    pub unsafe fn GetOrAddRangeArray(this: *mut Self, ranges: *const ZoneList<CharacterRange>) -> Handle<ByteArray> {
        let hash = Hash(ranges);
        let it =
            unordered_map_u32_cdc7::__Cr_find_u32_ref_ded03(&raw mut (*this).range_array_cache_.base, &raw const hash);
        if !__Cr_op_eq_T_T_95895::<u32, Handle_FixedUInt16Array>(
            it,
            unordered_map_u32_cdc7::end(&raw mut (*this).range_array_cache_.base),
        ) {
            let mut range_array = (*it.op_arrow()).second;
            if Equals(ranges, DirectHandle_FixedUInt16Array::internal_new_T_674_f08ef(range_array)) {
                return Handle::<ByteArray>::new_T_172::<FixedIntegerArrayBase<u16, ByteArray>>(range_array);
            }
        }
        let mut range_array =
            MakeRangeArray(RegExpMacroAssembler::isolate(this as *const RegExpMacroAssembler), ranges);
        unordered_map_u32_cdc7::insert_or_assign_Handle_FixedUInt16Array_ref(
            &raw mut (*this).range_array_cache_.base,
            &raw const hash,
            &raw mut range_array,
        );
        Handle::<ByteArray>::new_T_172::<FixedIntegerArrayBase<u16, ByteArray>>(range_array)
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
    pub unsafe fn IsCharacterInRangeArray(current_char: u32, raw_byte_array: usize) -> u32 {
        // Use uint32_t to avoid complexity around bool return types (which may be
        // optimized to use only the least significant byte).
        let ranges = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedIntegerArrayBase<u16, ByteArray>>(
            Tagged_Object::new_usize(raw_byte_array),
            SourceLocation::CurrentIfDebug(),
        );
        let ranges_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                &mut FixedIntegerArrayBase::<u16, ByteArray>::internal_length_const_2ac3f(ranges.op_arrow()),
            );
        // Shortcut for fully out of range chars.
        if current_char
            < FixedIntegerArrayBase::<u16, ByteArray>::internal_get_u32_const_3915d(ranges.op_arrow(), 0) as u32
        {
            return RegExpMacroAssembler_IsCharacterInRangeArray_kFalse;
        }
        if current_char
            >= FixedIntegerArrayBase::<u16, ByteArray>::internal_get_u32_const_3915d(
                ranges.op_arrow(),
                ranges_len.wrapping_sub(1),
            ) as u32
        {
            // The last range may be open-ended.
            return if ranges_len % 2 == 0 {
                RegExpMacroAssembler_IsCharacterInRangeArray_kFalse
            } else {
                RegExpMacroAssembler_IsCharacterInRangeArray_kTrue
            };
        }
        // Binary search for the matching range. `ranges` is encoded as
        // [from0, to0, from1, to1, ..., fromN, toN], or
        // [from0, to0, from1, to1, ..., fromN] (open-ended last interval).
        let mut mid: i32 = 0;
        let mut lower: i32 = 0;
        let mut upper = ranges_len as i32;
        loop {
            mid = lower.wrapping_add(upper.wrapping_sub(lower) / 2);
            let elem =
                FixedIntegerArrayBase::<u16, ByteArray>::internal_get_u32_const_3915d(ranges.op_arrow(), mid as u32);
            if current_char < elem as u32 {
                upper = mid;
            } else if current_char > elem as u32 {
                lower = mid.wrapping_add(1);
            } else {
                break;
            }
            if lower >= upper {
                break;
            }
        }
        let current_char_ge_last_elem = current_char
            >= FixedIntegerArrayBase::<u16, ByteArray>::internal_get_u32_const_3915d(ranges.op_arrow(), mid as u32)
                as u32;
        let current_range_start_index: i32 = if current_char_ge_last_elem { mid } else { mid.wrapping_sub(1) };
        // Ranges start at even indices and end at odd indices.
        if current_range_start_index % 2 == 0 {
            RegExpMacroAssembler_IsCharacterInRangeArray_kTrue
        } else {
            RegExpMacroAssembler_IsCharacterInRangeArray_kFalse
        }
    }
}

/// Use uint32_t to avoid complexity around bool return types (which may be
/// optimized to use only the least significant byte).
pub const RegExpMacroAssembler_IsCharacterInRangeArray_kTrue: u32 = 1;

pub const RegExpMacroAssembler_IsCharacterInRangeArray_kFalse: u32 = 0;

impl RegExpMacroAssembler {
    /// Check that we are not in the middle of a surrogate pair.
    pub unsafe fn CheckNotInSurrogatePair(this: *mut Self, cp_offset: i32, on_failure: *mut Label) {
        let mut ok = Label::new();
        // Check that current character is not a trail surrogate.
        Self::LoadCurrentCharacter(this, cp_offset, &raw mut ok, true, 1, Self::kDefaultBoundsCheckOffset);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckCharacterNotInRange)(
            this,
            kTrailSurrogateStart as u16,
            kTrailSurrogateEnd as u16,
            &raw mut ok,
        );
        // Check that previous character is not a lead surrogate.
        Self::LoadCurrentCharacter(
            this,
            cp_offset.wrapping_sub(1),
            &raw mut ok,
            true,
            1,
            Self::kDefaultBoundsCheckOffset,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckCharacterInRange)(
            this,
            kLeadSurrogateStart as u16,
            kLeadSurrogateEnd as u16,
            on_failure,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut ok);
    }

    /// Step forward by 1 character/code point in the unanchored search loop.
    pub unsafe fn UnanchoredAdvance(this: *mut Self, unicode: bool, on_failure: *mut Label) {
        if unicode && Self::mode(this) == Self::UC16 {
            // 2-byte Unicode mode: Step forward by 1 code point dynamically.
            let mut is_lead_surrogate = Label::new();
            let mut advance_1_char = Label::new();
            let mut advance_2_chars = Label::new();
            let mut done = Label::new();
            Self::LoadCurrentCharacter(this, 0, on_failure, true, 1, Self::kDefaultBoundsCheckOffset);
            // Check if lead surrogate [0xD800, 0xDBFF]
            ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckCharacterInRange)(
                this,
                kLeadSurrogateStart as u16,
                kLeadSurrogateEnd as u16,
                &raw mut is_lead_surrogate,
            );
            // BMP character (non-lead-surrogate)
            ((**(this as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(this, 1);
            ((**(this as *const *const RegExpMacroAssembler_vtable)).GoTo)(this, &raw mut done);
            ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut is_lead_surrogate);
            Self::LoadCurrentCharacter(this, 1, &raw mut advance_1_char, true, 1, Self::kDefaultBoundsCheckOffset);
            // Check if trail surrogate [0xDC00, 0xDFFF]
            ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckCharacterInRange)(
                this,
                kTrailSurrogateStart as u16,
                kTrailSurrogateEnd as u16,
                &raw mut advance_2_chars,
            );
            ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut advance_1_char);
            ((**(this as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(this, 1);
            ((**(this as *const *const RegExpMacroAssembler_vtable)).GoTo)(this, &raw mut done);
            ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut advance_2_chars);
            ((**(this as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(this, 2);
            ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut done);
        } else {
            // Non-Unicode or 1-byte: Step forward by 1 code unit without loading
            // character.
            ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckPosition)(this, 0, on_failure);
            ((**(this as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(this, 1);
        }
    }

    pub unsafe fn CalculateBoundsCheckOffset(this: *mut Self, cp_offset: i32, characters: i32) -> i32 {
        if cp_offset >= 0 { cp_offset.wrapping_add(characters).wrapping_sub(1) } else { cp_offset }
    }

    pub unsafe fn LoadCurrentCharacter(
        this: *mut Self,
        cp_offset: i32,
        on_end_of_input: *mut Label,
        check_bounds: bool,
        characters: i32,
        mut bounds_check_offset: i32,
    ) {
        if bounds_check_offset == Self::kDefaultBoundsCheckOffset {
            bounds_check_offset = Self::CalculateBoundsCheckOffset(this, cp_offset, characters);
        }
        ((**(this as *const *const RegExpMacroAssembler_vtable)).LoadCurrentCharacterImpl)(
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
    pub unsafe fn LoadCurrentCharacterImpl(
        this: *mut Self,
        cp_offset: i32,
        on_end_of_input: *mut Label,
        check_bounds: bool,
        characters: i32,
        bounds_check_offset: i32,
    ) {
        rt::check!(
            base_IsInRange_T_T_T_20_45e13(
                cp_offset,
                RegExpMacroAssembler::kMinCPOffset,
                RegExpMacroAssembler::kMaxCPOffset
            ),
            V8_Fatal,
            c"base::IsInRange(cp_offset, kMinCPOffset, kMaxCPOffset)"
        );
        if check_bounds {
            RegExpMacroAssemblerX64::CheckPosition(
                this as *mut RegExpMacroAssemblerX64,
                bounds_check_offset,
                on_end_of_input,
            );
        }
        RegExpMacroAssemblerX64::LoadCurrentCharacterUnchecked(
            this as *mut RegExpMacroAssemblerX64,
            cp_offset,
            characters,
        );
    }
}

impl RegExpMacroAssembler {
    pub unsafe fn SkipUntilCharAnd(
        this: *mut Self,
        mut cp_offset: i32,
        mut advance_by: i32,
        mut character: u32,
        mut mask: u32,
        mut bounds_check_offset: i32,
        mut on_match: *mut Label,
        mut on_no_match: *mut Label,
    ) {
        let emit_scalar_check = RegExpMacroAssembler_SkipUntilCharAnd_Lambda {
            this_: this,
            cp_offset: &raw mut cp_offset,
            on_no_match: &raw mut on_no_match,
            bounds_check_offset: &raw mut bounds_check_offset,
            character: &raw mut character,
            mask: &raw mut mask,
            on_match: &raw mut on_match,
            advance_by: &raw mut advance_by,
        };
        if ((**(this as *const *const RegExpMacroAssembler_vtable)).SkipUntilCharAndUseSimd)(this, advance_by) {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            RegExpMacroAssembler_SkipUntilCharAnd_Lambda::call(&raw const emit_scalar_check);
            ((**(this as *const *const RegExpMacroAssembler_vtable)).SkipUntilCharAndSimd)(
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
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut loop_);
        RegExpMacroAssembler_SkipUntilCharAnd_Lambda::call(&raw const emit_scalar_check);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).GoTo)(this, &raw mut loop_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssembler_SkipUntilCharAnd_Lambda {
    pub this_: *mut RegExpMacroAssembler,
    pub cp_offset: *mut i32,
    pub on_no_match: *mut *mut Label,
    pub bounds_check_offset: *mut i32,
    pub character: *mut u32,
    pub mask: *mut u32,
    pub on_match: *mut *mut Label,
    pub advance_by: *mut i32,
}

impl RegExpMacroAssembler_SkipUntilCharAnd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        RegExpMacroAssembler::LoadCurrentCharacter(
            (*this).this_,
            *(*this).cp_offset,
            *(*this).on_no_match,
            true,
            1,
            *(*this).bounds_check_offset,
        );
        ((**((*this).this_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
            (*this).this_,
            *(*this).character,
            *(*this).mask,
            *(*this).on_match,
        );
        ((**((*this).this_ as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(
            (*this).this_,
            *(*this).advance_by,
        );
    }
}

impl RegExpMacroAssembler {
    pub unsafe fn SkipUntilChar(
        this: *mut Self,
        mut cp_offset: i32,
        mut advance_by: i32,
        mut character: u32,
        mut bounds_check_offset: i32,
        mut on_match: *mut Label,
        mut on_no_match: *mut Label,
    ) {
        let emit_scalar_check = RegExpMacroAssembler_SkipUntilChar_Lambda {
            this_: this,
            cp_offset: &raw mut cp_offset,
            on_no_match: &raw mut on_no_match,
            bounds_check_offset: &raw mut bounds_check_offset,
            character: &raw mut character,
            on_match: &raw mut on_match,
            advance_by: &raw mut advance_by,
        };
        if ((**(this as *const *const RegExpMacroAssembler_vtable)).SkipUntilCharUseSimd)(this, advance_by) {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            RegExpMacroAssembler_SkipUntilChar_Lambda::call(&raw const emit_scalar_check);
            ((**(this as *const *const RegExpMacroAssembler_vtable)).SkipUntilCharSimd)(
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
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut loop_);
        RegExpMacroAssembler_SkipUntilChar_Lambda::call(&raw const emit_scalar_check);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).GoTo)(this, &raw mut loop_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssembler_SkipUntilChar_Lambda {
    pub this_: *mut RegExpMacroAssembler,
    pub cp_offset: *mut i32,
    pub on_no_match: *mut *mut Label,
    pub bounds_check_offset: *mut i32,
    pub character: *mut u32,
    pub on_match: *mut *mut Label,
    pub advance_by: *mut i32,
}

impl RegExpMacroAssembler_SkipUntilChar_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        RegExpMacroAssembler::LoadCurrentCharacter(
            (*this).this_,
            *(*this).cp_offset,
            *(*this).on_no_match,
            true,
            1,
            *(*this).bounds_check_offset,
        );
        ((**((*this).this_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
            (*this).this_,
            *(*this).character,
            *(*this).on_match,
        );
        ((**((*this).this_ as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(
            (*this).this_,
            *(*this).advance_by,
        );
    }
}

impl RegExpMacroAssembler {
    pub unsafe fn SkipUntilCharOrChar(
        this: *mut Self,
        mut cp_offset: i32,
        mut advance_by: i32,
        mut char1: u32,
        mut char2: u32,
        mut bounds_check_offset: i32,
        mut on_match: *mut Label,
        mut on_no_match: *mut Label,
    ) {
        let emit_scalar_check = RegExpMacroAssembler_SkipUntilCharOrChar_Lambda {
            this_: this,
            cp_offset: &raw mut cp_offset,
            on_no_match: &raw mut on_no_match,
            bounds_check_offset: &raw mut bounds_check_offset,
            char1: &raw mut char1,
            on_match: &raw mut on_match,
            char2: &raw mut char2,
            advance_by: &raw mut advance_by,
        };
        if ((**(this as *const *const RegExpMacroAssembler_vtable)).SkipUntilCharOrCharUseSimd)(this, advance_by) {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            RegExpMacroAssembler_SkipUntilCharOrChar_Lambda::call(&raw const emit_scalar_check);
            ((**(this as *const *const RegExpMacroAssembler_vtable)).SkipUntilCharOrCharSimd)(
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
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut loop_);
        RegExpMacroAssembler_SkipUntilCharOrChar_Lambda::call(&raw const emit_scalar_check);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).GoTo)(this, &raw mut loop_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssembler_SkipUntilCharOrChar_Lambda {
    pub this_: *mut RegExpMacroAssembler,
    pub cp_offset: *mut i32,
    pub on_no_match: *mut *mut Label,
    pub bounds_check_offset: *mut i32,
    pub char1: *mut u32,
    pub on_match: *mut *mut Label,
    pub char2: *mut u32,
    pub advance_by: *mut i32,
}

impl RegExpMacroAssembler_SkipUntilCharOrChar_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        RegExpMacroAssembler::LoadCurrentCharacter(
            (*this).this_,
            *(*this).cp_offset,
            *(*this).on_no_match,
            true,
            1,
            *(*this).bounds_check_offset,
        );
        ((**((*this).this_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
            (*this).this_,
            *(*this).char1,
            *(*this).on_match,
        );
        ((**((*this).this_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
            (*this).this_,
            *(*this).char2,
            *(*this).on_match,
        );
        ((**((*this).this_ as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(
            (*this).this_,
            *(*this).advance_by,
        );
    }
}

impl RegExpMacroAssembler {
    pub unsafe fn SkipUntilGtOrNotBitInTable(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        table: Handle<ByteArray>,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        let mut loop_ = Label::new();
        let mut advance_and_continue = Label::new();
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut loop_);
        Self::LoadCurrentCharacter(this, cp_offset, on_no_match, true, 1, bounds_check_offset);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckCharacterGT)(this, character as u16, on_match);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckBitInTable)(
            this,
            rt::same_bytes(table),
            &raw mut advance_and_continue,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).GoTo)(this, on_match);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut advance_and_continue);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(this, advance_by);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).GoTo)(this, &raw mut loop_);
    }

    pub unsafe fn SkipUntilOneOfMasked(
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
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut loop_);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckPosition)(this, max_offset, on_failure);
        Self::LoadCurrentCharacter(this, cp_offset, on_failure, false, 4, Self::kDefaultBoundsCheckOffset);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
            this,
            both_chars,
            both_mask,
            &raw mut found,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(this, advance_by);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).GoTo)(this, &raw mut loop_);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut found);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
            this, chars1, mask1, on_match1,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
            this, chars2, mask2, on_match2,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(this, advance_by);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).GoTo)(this, &raw mut loop_);
    }

    /// Check whether a special character class has custom support for more
    /// optimized code.
    pub unsafe fn CanOptimizeSpecialClassRanges(this: *const Self, character_set: StandardCharacterSet) -> bool {
        if character_set == standard_character_set::kNotWhitespace {
            // The emitted code for generic character classes is good enough.
            return false;
        }
        if character_set == standard_character_set::kWhitespace && Self::mode(this) != Self::LATIN1 {
            // TODO(pthier): Support \s for 2-byte inputs.
            return false;
        }
        true
    }

    pub unsafe fn SkipUntilOneOfMasked3(this: *mut Self, args: *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args) {
        // The base implementation for architectures that don't implement simd
        // optimizations.
        //
        // See the definition of the kSkipUntilOneOfMasked3 peephole bytecode
        // for more context. The initial bytecode sequence is:
        //
        // sequence offset name
        // bc0   0  SkipUntilBitInTable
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
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut bc0_skip_until_bit_in_table);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).SkipUntilBitInTable)(
            this,
            (*args).bc0_cp_offset,
            rt::same_bytes((*args).bc0_table),
            rt::same_bytes((*args).bc0_nibble_table),
            (*args).bc0_advance_by,
            (*args).bc0_cp_offset,
            &raw mut bc1_load_4_current_chars,
            &raw mut bc1_load_4_current_chars,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut bc1_load_4_current_chars);
        Self::LoadCurrentCharacter(
            this,
            (*args).bc1_cp_offset,
            (*args).bc1_on_failure,
            true,
            4,
            (*args).bc1_bounds_check_offset,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
            this,
            (*args).bc2_characters,
            (*args).bc2_mask,
            &raw mut bc4_load_4_current_chars,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut bc3_advance_cp_and_goto);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(this, (*args).bc3_by);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).GoTo)(this, &raw mut bc0_skip_until_bit_in_table);
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, &raw mut bc4_load_4_current_chars);
        Self::LoadCurrentCharacter(
            this,
            (*args).bc4_cp_offset,
            &raw mut bc3_advance_cp_and_goto,
            true,
            4,
            (*args).bc4_bounds_check_offset,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
            this,
            (*args).bc5_characters,
            (*args).bc5_mask,
            (*args).bc5_on_equal,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
            this,
            (*args).bc6_characters,
            (*args).bc6_mask,
            (*args).bc6_on_equal,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacterAfterAnd)(
            this,
            (*args).bc7_characters,
            (*args).bc7_mask,
            &raw mut bc3_advance_cp_and_goto,
        );
        ((**(this as *const *const RegExpMacroAssembler_vtable)).GoTo)(this, (*args).fallthrough_jump_target);
    }
}

impl NativeRegExpMacroAssembler {
    /// Called from generated code.
    /// This method may only be called after an interrupt.
    /// static
    pub unsafe fn CheckStackGuardState(
        isolate: *mut Isolate,
        start_index: i32,
        call_origin: RegExp_CallOrigin,
        return_address: *mut usize,
        re_code: internal_Tagged_c3d49<InstructionStream>,
        subject: *mut usize,
        input_start: *mut *const u8,
        input_end: *mut *const u8,
        gap: usize,
    ) -> i32 {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let old_pc = PointerAuthentication::AuthenticatePC(return_address, 0);
        let mut check = StackLimitCheck::new(isolate);
        let js_has_overflowed = StackLimitCheck::JsHasOverflowed(&raw const check, gap);
        if call_origin == RegExp::kFromJs {
            // Direct calls from JavaScript can be interrupted in two ways:
            // 1. A real stack overflow, in which case we let the caller throw the
            //    exception.
            // 2. The stack guard was used to interrupt execution for another purpose,
            //    forcing the call through the runtime system.

            // Bug(v8:9540) Investigate why this method is called from JS although no
            // stackoverflow or interrupt is pending on ARM64. We return 0 in this case
            // to continue execution normally.
            if js_has_overflowed {
                return Self::EXCEPTION;
            } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
                return Self::RETRY;
            } else {
                return 0;
            }
        }
        // Prepare for possible GC.
        let _handles = rt::scoped(HandleScope::new(isolate));
        let code_handle = DirectHandle::<InstructionStream>::internal_new_T_Isolate_ptr_439a9(re_code, isolate);
        let subject_handle = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                Tagged_Object::new_usize(*subject),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let is_one_byte = String_::IsOneByteRepresentationUnderneath(subject_handle.internal_op_deref_const_6bcd5());
        let mut return_value: i32 = 0;
        if js_has_overflowed {
            Isolate::StackOverflow(isolate);
            return_value = Self::EXCEPTION;
        } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
            let result =
                StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
            if IsExceptionHole(result) {
                return_value = Self::EXCEPTION;
            }
        }
        // We are not using operator == here because it does a slow DCHECK
        // CheckObjectComparisonAllowed() which might crash when trying to access
        // the page header of the stale pointer.
        if !code_handle.internal_op_deref_const_6bcd5().base.base.SafeEquals_1(re_code.base.base) {
            // Return address no longer valid
            // Overwrite the return address on the stack.
            let delta = HeapObject::address(
                code_handle.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
            )
            .wrapping_sub(re_code.base.address()) as isize;
            let new_pc = old_pc.wrapping_add(delta as usize);
            // TODO(v8:10026): avoid replacing a signed pointer.
            PointerAuthentication::ReplacePC(return_address, new_pc, 0, -1);
        }
        // If we continue, we need to update the subject string addresses.
        if return_value == 0 {
            // String encoding might have changed.
            if String_::IsOneByteRepresentationUnderneath(subject_handle.internal_op_deref_const_6bcd5()) != is_one_byte
            {
                // If we changed between an LATIN1 and an UC16 string, the specialized
                // code cannot be used, and we need to restart regexp matching from
                // scratch (including, potentially, compiling a new version of the code).
                return_value = Self::RETRY;
            } else {
                *subject = HeapObject::ptr(
                    subject_handle.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                );
                let byte_length: isize = rt::ptr_diff(*input_end, *input_start);
                *input_start = String_::AddressOfCharacterAt(
                    subject_handle.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    start_index as u32,
                    &raw const no_gc,
                );
                *input_end = (*input_start).offset(byte_length);
            }
        }
        return_value
    }

    /// Returns a {Result} sentinel, or the number of successful matches.
    pub unsafe fn Match(
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String_>,
        is_one_byte: bool,
        offsets_vector: *mut i32,
        offsets_vector_length: i32,
        previous_index: i32,
        isolate: *mut Isolate,
    ) -> i32 {
        // No allocations before calling the regexp, but we can't use
        // DisallowGarbageCollection, since regexps might be preempted, and another
        // thread might do allocation anyway.

        let mut subject_ptr = subject.internal_op_deref_const_6bcd5();
        // Character offsets into string.
        let start_offset = previous_index;
        let char_length = (String_::length(subject_ptr.op_arrow()) as i32).wrapping_sub(start_offset);
        let mut slice_offset: i32 = 0;
        // The string has been flattened, so if it is a cons string it contains the
        // full string in the first part.
        if StringShape::new_Tagged_String_(subject_ptr).IsCons() {
            subject_ptr = ConsString::first(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                    subject_ptr,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        } else if StringShape::new_Tagged_String_(subject_ptr).IsSliced() {
            let slice = internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                subject_ptr,
                SourceLocation::CurrentIfDebug(),
            );
            subject_ptr = SlicedString::parent(slice.op_arrow());
            slice_offset = SlicedString::offset(slice.op_arrow());
        }
        if StringShape::new_Tagged_String_(subject_ptr).IsThin() {
            <internal_Tagged_c3d49<String_>>::internal_op_assign_T_758_80109::<InternalizedString>(
                &raw mut subject_ptr,
                ThinString::actual(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, ThinString>(
                        subject_ptr,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
            );
        }
        // String is now either Sequential or External
        let char_size_shift: i32 = if is_one_byte { 0 } else { 1 };
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let input_start = String_::AddressOfCharacterAt(
            subject_ptr.op_arrow(),
            start_offset.wrapping_add(slice_offset) as u32,
            &raw const no_gc,
        );
        let byte_length = char_length.wrapping_shl(char_size_shift as u32);
        let input_end = input_start.offset(byte_length as isize);
        let res = Self::Execute(
            subject.internal_op_deref_const_6bcd5(),
            start_offset,
            input_start,
            input_end,
            is_one_byte,
            offsets_vector,
            offsets_vector_length,
            isolate,
            regexp_data.internal_op_deref_const_6bcd5(),
        );
        res
    }

    pub unsafe fn ExecuteForTesting(
        input: internal_Tagged_c3d49<String_>,
        start_offset: i32,
        input_start: *const u8,
        input_end: *const u8,
        output: *mut i32,
        output_size: i32,
        isolate: *mut Isolate,
        regexp: internal_Tagged_c3d49<JSRegExp>,
    ) -> i32 {
        let data = JSRegExp::data(regexp.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
        let is_one_byte = String_::IsOneByteRepresentationUnderneath(input);
        Self::Execute(
            input,
            start_offset,
            input_start,
            input_end,
            is_one_byte,
            output,
            output_size,
            isolate,
            SbxCast::<RegExpData>(data, SourceLocation::CurrentIfDebug()),
        )
    }

    /// Returns a {Result} sentinel, or the number of successful matches.
    pub unsafe fn Execute(
        input: internal_Tagged_c3d49<String_>,
        start_offset: i32,
        input_start: *const u8,
        input_end: *const u8,
        is_one_byte: bool,
        output: *mut i32,
        output_size: i32,
        isolate: *mut Isolate,
        regexp_data: internal_Tagged_c3d49<IrRegExpData>,
    ) -> i32 {
        let code = IrRegExpData::code(regexp_data.op_arrow(), IsolateForSandbox::new_Isolate(isolate), is_one_byte);
        // Ensure code is in sync with subject strings 1-byte/2-byte.
        // Code should always be RegExp JIT code (no trampoline).
        let _cmp = CmpEQImpl_CodeKind_CodeKind(Code::kind(code.op_arrow()), code_kind::REGEXP);
        rt::check!(_cmp, V8_Fatal, c"code->kind() == CodeKind::REGEXP");
        let call_origin = RegExp::kFromRuntime;
        let mut fn_ = GeneratedCode_i32_usize_i32_e601::FromCode(isolate, code);
        let result = GeneratedCode_i32_usize_i32_e601::CallSandboxed(
            &raw mut fn_,
            input.base.base.ptr(),
            start_offset,
            input_start,
            input_end,
            output,
            output_size,
            call_origin,
            isolate,
            regexp_data.base.base.ptr(),
        );
        if result == Self::EXCEPTION && !Isolate::has_exception(isolate) {
            // We detected a stack overflow (on the backtrack stack) in RegExp code,
            // but haven't created the exception yet. Additionally, we allow heap
            // allocation because even though it invalidates {input_start} and
            // {input_end}, we are about to return anyway.
            Isolate::StackOverflow(isolate);
        }
        result
    }
}

/// clang-format off
pub static RegExpMacroAssembler_word_character_map_: rt::Const<[u8; 256]> = rt::Const::new([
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
    pub unsafe fn GrowStack(isolate: *mut Isolate) -> usize {
        let regexp_stack = Isolate::regexp_stack(isolate);
        let old_size = Stack::memory_size(regexp_stack);
        let new_stack_base = Stack::EnsureCapacity(regexp_stack, old_size.wrapping_mul(2));
        if new_stack_base == kNullAddress {
            return kNullAddress;
        }
        Stack::stack_pointer(regexp_stack)
    }
}

pub const kLeadSurrogateStart: u32 = 0xd800;

pub const kLeadSurrogateEnd: u32 = 0xdbff;

pub const kTrailSurrogateStart: u32 = 0xdc00;

pub const kTrailSurrogateEnd: u32 = 0xdfff;

pub const kNonBmpStart: u32 = 0x10000;

pub const kNonBmpEnd: u32 = 0x10ffff;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssembler_vtable {
    pub destroy: unsafe fn(*mut RegExpMacroAssembler),
    pub delete: unsafe fn(*mut RegExpMacroAssembler),
    pub GetCode: unsafe fn(*mut RegExpMacroAssembler, usize, u32) -> DirectHandle<HeapObject>,
    pub AbortedCodeGeneration: unsafe fn(*mut RegExpMacroAssembler),
    pub AdvanceCurrentPosition: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub AdvanceRegister: unsafe fn(*mut RegExpMacroAssembler, i32, i32),
    pub Backtrack: unsafe fn(*mut RegExpMacroAssembler),
    pub Bind: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub CheckCharacter: unsafe fn(*mut RegExpMacroAssembler, u32, *mut Label),
    pub CheckCharacterAfterAnd: unsafe fn(*mut RegExpMacroAssembler, u32, u32, *mut Label),
    pub CheckCharacterGT: unsafe fn(*mut RegExpMacroAssembler, u16, *mut Label),
    pub CheckCharacterLT: unsafe fn(*mut RegExpMacroAssembler, u16, *mut Label),
    pub CheckFixedLengthLoop: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub CheckAtStart: unsafe fn(*mut RegExpMacroAssembler, i32, *mut Label),
    pub CheckNotAtStart: unsafe fn(*mut RegExpMacroAssembler, i32, *mut Label),
    pub CheckNotBackReference: unsafe fn(*mut RegExpMacroAssembler, i32, bool, *mut Label),
    pub CheckNotBackReferenceIgnoreCase: unsafe fn(*mut RegExpMacroAssembler, i32, bool, bool, *mut Label),
    pub CheckNotCharacter: unsafe fn(*mut RegExpMacroAssembler, u32, *mut Label),
    pub CheckNotCharacterAfterAnd: unsafe fn(*mut RegExpMacroAssembler, u32, u32, *mut Label),
    pub CheckNotCharacterAfterMinusAnd: unsafe fn(*mut RegExpMacroAssembler, u16, u16, u16, *mut Label),
    pub CheckCharacterInRange: unsafe fn(*mut RegExpMacroAssembler, u16, u16, *mut Label),
    pub CheckCharacterNotInRange: unsafe fn(*mut RegExpMacroAssembler, u16, u16, *mut Label),
    pub CheckCharacterInRangeArray:
        unsafe fn(*mut RegExpMacroAssembler, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub CheckCharacterNotInRangeArray:
        unsafe fn(*mut RegExpMacroAssembler, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub CheckBitInTable: unsafe fn(*mut RegExpMacroAssembler, usize, *mut Label),
    pub SkipUntilBitInTable: unsafe fn(*mut RegExpMacroAssembler, i32, usize, usize, i32, i32, *mut Label, *mut Label),
    pub SkipUntilBitInTableUseSimd: unsafe fn(*mut RegExpMacroAssembler, i32) -> bool,
    pub SkipUntilCharAnd: unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharAndUseSimd: unsafe fn(*mut RegExpMacroAssembler, i32) -> bool,
    pub SkipUntilCharAndSimd: unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilChar: unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharUseSimd: unsafe fn(*mut RegExpMacroAssembler, i32) -> bool,
    pub SkipUntilCharSimd: unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharOrChar: unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharOrCharUseSimd: unsafe fn(*mut RegExpMacroAssembler, i32) -> bool,
    pub SkipUntilCharOrCharSimd: unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilGtOrNotBitInTable:
        unsafe fn(*mut RegExpMacroAssembler, i32, i32, u32, usize, i32, *mut Label, *mut Label),
    pub SkipUntilOneOfMasked: unsafe fn(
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
    pub SkipUntilOneOfMasked3UseSimd:
        unsafe fn(*mut RegExpMacroAssembler, *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args) -> bool,
    pub SkipUntilOneOfMasked3:
        unsafe fn(*mut RegExpMacroAssembler, *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args),
    pub CanTableSwitchOnBits: unsafe fn(*mut RegExpMacroAssembler) -> bool,
    pub TableSwitchOnBits: unsafe fn(*mut RegExpMacroAssembler, i32, i32, *mut Label),
    pub EmitTableSwitchTable: unsafe fn(*mut RegExpMacroAssembler, *mut Label, base_Vector_d161b<*mut Label>),
    pub CheckPosition: unsafe fn(*mut RegExpMacroAssembler, i32, *mut Label),
    pub CheckSpecialClassRanges: unsafe fn(*mut RegExpMacroAssembler, StandardCharacterSet, *mut Label),
    pub BindJumpTarget: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub Fail: unsafe fn(*mut RegExpMacroAssembler),
    pub GoTo: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub IfRegisterGE: unsafe fn(*mut RegExpMacroAssembler, i32, i32, *mut Label),
    pub IfRegisterLT: unsafe fn(*mut RegExpMacroAssembler, i32, i32, *mut Label),
    pub IfRegisterEqPos: unsafe fn(*mut RegExpMacroAssembler, i32, *mut Label),
    pub LoadCurrentCharacterImpl: unsafe fn(*mut RegExpMacroAssembler, i32, *mut Label, bool, i32, i32),
    pub PopCurrentPosition: unsafe fn(*mut RegExpMacroAssembler),
    pub PopRegister: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub PushBacktrack: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub PushCurrentPosition: unsafe fn(*mut RegExpMacroAssembler),
    pub PushRegister: unsafe fn(*mut RegExpMacroAssembler, i32, RegExpMacroAssembler_StackCheckFlag),
    pub ReadCurrentPositionFromRegister: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub ReadStackPointerFromRegister: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub SetCurrentPositionFromEnd: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub SetRegister: unsafe fn(*mut RegExpMacroAssembler, i32, i32),
    pub Succeed: unsafe fn(*mut RegExpMacroAssembler) -> bool,
    pub WriteCurrentPositionToRegister: unsafe fn(*mut RegExpMacroAssembler, i32, i32),
    pub ClearRegisters: unsafe fn(*mut RegExpMacroAssembler, i32, i32),
    pub WriteStackPointerToRegister: unsafe fn(*mut RegExpMacroAssembler, i32),
    pub RecordComment: unsafe fn(*mut RegExpMacroAssembler, basic_string_view<i8, char_traits_i8>),
    pub masm: unsafe fn(*mut RegExpMacroAssembler) -> *mut MacroAssembler,
    pub Implementation: unsafe fn(*mut RegExpMacroAssembler) -> RegExpMacroAssembler_IrregexpImplementation,
    pub set_backtrack_limit: unsafe fn(*mut RegExpMacroAssembler, u32),
    pub set_can_fallback: unsafe fn(*mut RegExpMacroAssembler, bool),
    pub set_fail_label: unsafe fn(*mut RegExpMacroAssembler, *mut Label),
    pub prologue_pushes_fail_label: unsafe fn(*const RegExpMacroAssembler) -> bool,
    pub set_global_mode: unsafe fn(*mut RegExpMacroAssembler, RegExpMacroAssembler_GlobalMode),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssembler {
    pub vptr: *const rt::Table,
    pub backtrack_limit_: u32,
    pub can_fallback_: bool,
    pub backtrack_stack_used_: bool,
    pub fail_label_: *mut Label,
    pub global_mode_: RegExpMacroAssembler_GlobalMode,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub mode_: RegExpMacroAssembler_Mode,
}

pub static RegExpMacroAssembler_VTABLE: rt::Const<(rt::VTable<RegExpMacroAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpMacroAssembler_vtable {
            destroy: RegExpMacroAssembler::dtor,
            delete: |p0| unsafe {
                RegExpMacroAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCode: |p0, p1, p2| rt::pure_virtual(),
            AbortedCodeGeneration: RegExpMacroAssembler::AbortedCodeGeneration,
            AdvanceCurrentPosition: |p0, p1| rt::pure_virtual(),
            AdvanceRegister: |p0, p1, p2| rt::pure_virtual(),
            Backtrack: |p0| rt::pure_virtual(),
            Bind: |p0, p1| rt::pure_virtual(),
            CheckCharacter: |p0, p1, p2| rt::pure_virtual(),
            CheckCharacterAfterAnd: |p0, p1, p2, p3| rt::pure_virtual(),
            CheckCharacterGT: |p0, p1, p2| rt::pure_virtual(),
            CheckCharacterLT: |p0, p1, p2| rt::pure_virtual(),
            CheckFixedLengthLoop: |p0, p1| rt::pure_virtual(),
            CheckAtStart: |p0, p1, p2| rt::pure_virtual(),
            CheckNotAtStart: |p0, p1, p2| rt::pure_virtual(),
            CheckNotBackReference: |p0, p1, p2, p3| rt::pure_virtual(),
            CheckNotBackReferenceIgnoreCase: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            CheckNotCharacter: |p0, p1, p2| rt::pure_virtual(),
            CheckNotCharacterAfterAnd: |p0, p1, p2, p3| rt::pure_virtual(),
            CheckNotCharacterAfterMinusAnd: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            CheckCharacterInRange: |p0, p1, p2, p3| rt::pure_virtual(),
            CheckCharacterNotInRange: |p0, p1, p2, p3| rt::pure_virtual(),
            CheckCharacterInRangeArray: |p0, p1, p2| rt::pure_virtual(),
            CheckCharacterNotInRangeArray: |p0, p1, p2| rt::pure_virtual(),
            CheckBitInTable: |p0, p1, p2| rt::pure_virtual(),
            SkipUntilBitInTable: |p0, p1, p2, p3, p4, p5, p6, p7| rt::pure_virtual(),
            SkipUntilBitInTableUseSimd: RegExpMacroAssembler::SkipUntilBitInTableUseSimd,
            SkipUntilCharAnd: RegExpMacroAssembler::SkipUntilCharAnd,
            SkipUntilCharAndUseSimd: RegExpMacroAssembler::SkipUntilCharAndUseSimd,
            SkipUntilCharAndSimd: RegExpMacroAssembler::SkipUntilCharAndSimd,
            SkipUntilChar: RegExpMacroAssembler::SkipUntilChar,
            SkipUntilCharUseSimd: RegExpMacroAssembler::SkipUntilCharUseSimd,
            SkipUntilCharSimd: RegExpMacroAssembler::SkipUntilCharSimd,
            SkipUntilCharOrChar: RegExpMacroAssembler::SkipUntilCharOrChar,
            SkipUntilCharOrCharUseSimd: RegExpMacroAssembler::SkipUntilCharOrCharUseSimd,
            SkipUntilCharOrCharSimd: RegExpMacroAssembler::SkipUntilCharOrCharSimd,
            SkipUntilGtOrNotBitInTable: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::SkipUntilGtOrNotBitInTable(p0, p1, p2, p3, rt::same_bytes(p4), p5, p6, p7)
            },
            SkipUntilOneOfMasked: RegExpMacroAssembler::SkipUntilOneOfMasked,
            SkipUntilOneOfMasked3UseSimd: RegExpMacroAssembler::SkipUntilOneOfMasked3UseSimd,
            SkipUntilOneOfMasked3: RegExpMacroAssembler::SkipUntilOneOfMasked3,
            CanTableSwitchOnBits: RegExpMacroAssembler::CanTableSwitchOnBits,
            TableSwitchOnBits: RegExpMacroAssembler::TableSwitchOnBits,
            EmitTableSwitchTable: RegExpMacroAssembler::EmitTableSwitchTable,
            CheckPosition: |p0, p1, p2| rt::pure_virtual(),
            CheckSpecialClassRanges: |p0, p1, p2| rt::pure_virtual(),
            BindJumpTarget: RegExpMacroAssembler::BindJumpTarget,
            Fail: |p0| rt::pure_virtual(),
            GoTo: |p0, p1| rt::pure_virtual(),
            IfRegisterGE: |p0, p1, p2, p3| rt::pure_virtual(),
            IfRegisterLT: |p0, p1, p2, p3| rt::pure_virtual(),
            IfRegisterEqPos: |p0, p1, p2| rt::pure_virtual(),
            LoadCurrentCharacterImpl: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            PopCurrentPosition: |p0| rt::pure_virtual(),
            PopRegister: |p0, p1| rt::pure_virtual(),
            PushBacktrack: |p0, p1| rt::pure_virtual(),
            PushCurrentPosition: |p0| rt::pure_virtual(),
            PushRegister: |p0, p1, p2| rt::pure_virtual(),
            ReadCurrentPositionFromRegister: |p0, p1| rt::pure_virtual(),
            ReadStackPointerFromRegister: |p0, p1| rt::pure_virtual(),
            SetCurrentPositionFromEnd: |p0, p1| rt::pure_virtual(),
            SetRegister: |p0, p1, p2| rt::pure_virtual(),
            Succeed: |p0| rt::pure_virtual(),
            WriteCurrentPositionToRegister: |p0, p1, p2| rt::pure_virtual(),
            ClearRegisters: |p0, p1, p2| rt::pure_virtual(),
            WriteStackPointerToRegister: |p0, p1| rt::pure_virtual(),
            RecordComment: |p0, p1| rt::pure_virtual(),
            masm: |p0| rt::pure_virtual(),
            Implementation: |p0| rt::pure_virtual(),
            set_backtrack_limit: RegExpMacroAssembler::set_backtrack_limit,
            set_can_fallback: RegExpMacroAssembler::set_can_fallback,
            set_fail_label: RegExpMacroAssembler::set_fail_label,
            prologue_pushes_fail_label: RegExpMacroAssembler::prologue_pushes_fail_label,
            set_global_mode: RegExpMacroAssembler::set_global_mode,
        },
    },));

impl RegExpMacroAssembler {
    /// The implementation must be able to handle at least:
    pub const kMaxRegisterCount: i32 = 1 << 16;

    pub const kMaxRegister: i32 = Self::kMaxRegisterCount - 1;

    pub const kMaxCaptures: i32 = (Self::kMaxRegister - 1) / 2;

    /// Note the minimum value is chosen s.t. a negated valid offset is also a
    /// valid offset.
    pub const kMaxCPOffset: i32 = (1 << 15) - 1;

    pub const kMinCPOffset: i32 = -Self::kMaxCPOffset;

    pub const kTableSizeBits: i32 = 7;

    pub const kTableSize: i32 = 1 << Self::kTableSizeBits;

    pub const kTableMask: i32 = Self::kTableSize - 1;
}

/// Type of input string to generate code for.
pub type RegExpMacroAssembler_Mode = u32;
impl RegExpMacroAssembler {
    pub const LATIN1: RegExpMacroAssembler_Mode = 1;
    pub const UC16: RegExpMacroAssembler_Mode = 2;

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// This function is called when code generation is aborted, so that
    /// the assembler could clean up internal data structures.
    #[inline]
    pub unsafe fn AbortedCodeGeneration(this: *mut Self) {}

    #[inline]
    pub unsafe fn SkipUntilBitInTableUseSimd(this: *mut Self, advance_by: i32) -> bool { false }

    #[inline]
    pub unsafe fn SkipUntilCharAndUseSimd(this: *mut Self, advance_by: i32) -> bool { false }

    #[inline]
    pub unsafe fn SkipUntilCharAndSimd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn SkipUntilCharUseSimd(this: *mut Self, advance_by: i32) -> bool { false }

    #[inline]
    pub unsafe fn SkipUntilCharSimd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn SkipUntilCharOrCharUseSimd(this: *mut Self, advance_by: i32) -> bool { false }

    #[inline]
    pub unsafe fn SkipUntilCharOrCharSimd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssembler_SkipUntilOneOfMasked3Args {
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

impl RegExpMacroAssembler_SkipUntilOneOfMasked3Args {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bc0_cp_offset: 0,
            bc0_advance_by: 0,
            bc0_table: Handle::<ByteArray>::new(),
            bc0_nibble_table: Handle::<ByteArray>::new(),
            bc1_bounds_check_offset: 0,
            bc1_on_failure: std::ptr::null_mut::<Label>(),
            bc1_cp_offset: 0,
            bc2_characters: 0,
            bc2_mask: 0,
            bc3_by: 0,
            bc4_bounds_check_offset: 0,
            bc4_cp_offset: 0,
            bc5_characters: 0,
            bc5_mask: 0,
            bc5_on_equal: std::ptr::null_mut::<Label>(),
            bc6_characters: 0,
            bc6_mask: 0,
            bc6_on_equal: std::ptr::null_mut::<Label>(),
            bc7_characters: 0,
            bc7_mask: 0,
            fallthrough_jump_target: std::ptr::null_mut::<Label>(),
        }
    }
}

impl RegExpMacroAssembler {
    #[inline]
    pub unsafe fn SkipUntilOneOfMasked3UseSimd(
        this: *mut Self,
        args: *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args,
    ) -> bool {
        false
    }

    /// Dispatches on bits [shift, shift + log2(table_size)) of the current
    /// character: control continues at the code offset stored in the table at
    /// index (current_character >> shift) & (table_size - 1). table_size is a
    /// power of two. The caller later emits the table data in place via
    /// EmitTableSwitchTable, once every target label is bound. Only emitted
    /// when CanTableSwitchOnBits() is true.
    #[inline]
    pub unsafe fn CanTableSwitchOnBits(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn TableSwitchOnBits(this: *mut Self, shift: i32, table_size: i32, table: *mut Label) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn EmitTableSwitchTable(this: *mut Self, table: *mut Label, targets: base_Vector_d161b<*mut Label>) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Control-flow integrity:
    /// Define a jump target and bind a label.
    #[inline]
    pub unsafe fn BindJumpTarget(this: *mut Self, label: *mut Label) {
        ((**(this as *const *const RegExpMacroAssembler_vtable)).Bind)(this, label);
    }

    /// Default value for bounds_check_limit.
    /// If set to this default sentinel, bounds_check_offset is computed based on
    /// `cp_offset` and `characters` using `CalculateBoundsCheckOffset()`.
    pub const kDefaultBoundsCheckOffset: i32 = i32::MIN;
}

pub type RegExpMacroAssembler_StackCheckFlag = u8;
pub mod reg_exp_macro_assembler_stack_check_flag {
    pub const kNoStackLimitCheck: u8 = false as u8;
    pub const kCheckStackLimit: u8 = true as u8;
}

pub type RegExpMacroAssembler_IrregexpImplementation = u32;
impl RegExpMacroAssembler {
    pub const kIA32Implementation: RegExpMacroAssembler_IrregexpImplementation = 0;
    pub const kARMImplementation: RegExpMacroAssembler_IrregexpImplementation = 1;
    pub const kARM64Implementation: RegExpMacroAssembler_IrregexpImplementation = 2;
    pub const kMIPSImplementation: RegExpMacroAssembler_IrregexpImplementation = 3;
    pub const kLOONG64Implementation: RegExpMacroAssembler_IrregexpImplementation = 4;
    pub const kRISCVImplementation: RegExpMacroAssembler_IrregexpImplementation = 5;
    pub const kRISCV32Implementation: RegExpMacroAssembler_IrregexpImplementation = 6;
    pub const kS390Implementation: RegExpMacroAssembler_IrregexpImplementation = 7;
    pub const kPPCImplementation: RegExpMacroAssembler_IrregexpImplementation = 8;
    pub const kX64Implementation: RegExpMacroAssembler_IrregexpImplementation = 9;
    pub const kBytecodeImplementation: RegExpMacroAssembler_IrregexpImplementation = 10;

    /// Controls after how many backtracks irregexp should abort execution.  If it
    /// can fall back to the experimental engine (see `set_can_fallback`), it will
    /// return the appropriate error code, otherwise it will return the number of
    /// matches found so far (perhaps none).
    #[inline]
    pub unsafe fn set_backtrack_limit(this: *mut Self, backtrack_limit: u32) {
        (*this).backtrack_limit_ = backtrack_limit;
    }

    /// Set whether or not irregexp can fall back to the experimental engine on
    /// excessive backtracking.  The number of backtracks considered excessive can
    /// be controlled with set_backtrack_limit.
    #[inline]
    pub unsafe fn set_can_fallback(this: *mut Self, val: bool) { (*this).can_fallback_ = val; }

    /// Whether any op touched the backtrack stack (a push, pop or stackpointer
    /// transfer) while emitting the body.  Set as the body emits and read back at
    /// GetCode time; a pattern that never backtracks skips the backtrack stack
    /// setup and the fail label push below.
    #[inline]
    pub unsafe fn backtrack_stack_used(this: *const Self) -> bool { (*this).backtrack_stack_used_ }

    /// The fail label: the bottom-of-stack backtrack target that exhausting all
    /// real backtracks pops to fail the match.  Set once by the compiler; drivers
    /// other than the compiler (the bytecode-to-native code generator, tests)
    /// leave it unset and emit their own as part of the body.
    #[inline]
    pub unsafe fn set_fail_label(this: *mut Self, label: *mut Label) { (*this).fail_label_ = label; }

    /// Whether GetCode pushes the fail label from the entry prologue instead of
    /// relying on the compiler's up-front PushBacktrack.  Deferring lets the
    /// prologue observe the final backtrack_stack_used() and omit it for patterns
    /// that never backtrack.  Overridden by the assemblers implementing the
    /// elision (x64, arm64).
    #[inline]
    pub unsafe fn prologue_pushes_fail_label(this: *const Self) -> bool { false }
}

pub type RegExpMacroAssembler_GlobalMode = u32;
impl RegExpMacroAssembler {
    pub const NOT_GLOBAL: RegExpMacroAssembler_GlobalMode = 0;
    pub const GLOBAL_NO_ZERO_LENGTH_CHECK: RegExpMacroAssembler_GlobalMode = 1;
    pub const GLOBAL: RegExpMacroAssembler_GlobalMode = 2;
    pub const GLOBAL_UNICODE: RegExpMacroAssembler_GlobalMode = 3;

    /// Set whether the regular expression has the global flag.  Exiting due to
    /// a failure in a global regexp may still mean success overall.
    #[inline]
    pub unsafe fn set_global_mode(this: *mut Self, mode: RegExpMacroAssembler_GlobalMode) {
        (*this).global_mode_ = mode;
    }

    #[inline]
    pub unsafe fn global(this: *const Self) -> bool { (*this).global_mode_ != Self::NOT_GLOBAL }

    #[inline]
    pub unsafe fn global_with_zero_length_check(this: *const Self) -> bool {
        (*this).global_mode_ == Self::GLOBAL || (*this).global_mode_ == Self::GLOBAL_UNICODE
    }

    #[inline]
    pub unsafe fn global_unicode(this: *const Self) -> bool { (*this).global_mode_ == Self::GLOBAL_UNICODE }

    #[inline]
    pub unsafe fn word_character_map_address() -> usize {
        &raw const (*RegExpMacroAssembler_word_character_map_.p())[0] as usize
    }

    #[inline]
    pub unsafe fn word_character_map() -> base_Vector_d161b<u8> {
        base_ArrayVector_T_243_66e3b::<u8, 256>(RegExpMacroAssembler_word_character_map_.p())
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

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
    pub unsafe fn backtrack_limit(this: *const Self) -> u32 { (*this).backtrack_limit_ }

    #[inline]
    pub unsafe fn can_fallback(this: *const Self) -> bool { (*this).can_fallback_ }

    #[inline]
    pub unsafe fn set_backtrack_stack_used(this: *mut Self) { (*this).backtrack_stack_used_ = true; }

    #[inline]
    pub unsafe fn fail_label(this: *const Self) -> *mut Label { (*this).fail_label_ }

    /// Which mode to generate code for (LATIN1 or UC16).
    #[inline]
    pub unsafe fn mode(this: *const Self) -> RegExpMacroAssembler_Mode { (*this).mode_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeRegExpMacroAssembler {
    pub base: RegExpMacroAssembler,
    pub range_array_cache_: ZoneUnorderedMap_u32_Handle_FixedUInt16Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeRegExpMacroAssembler_vtable {
    pub destroy: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub delete: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub GetCode: unsafe fn(*mut NativeRegExpMacroAssembler, usize, u32) -> DirectHandle<HeapObject>,
    pub AbortedCodeGeneration: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub AdvanceCurrentPosition: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub AdvanceRegister: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32),
    pub Backtrack: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub Bind: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub CheckCharacter: unsafe fn(*mut NativeRegExpMacroAssembler, u32, *mut Label),
    pub CheckCharacterAfterAnd: unsafe fn(*mut NativeRegExpMacroAssembler, u32, u32, *mut Label),
    pub CheckCharacterGT: unsafe fn(*mut NativeRegExpMacroAssembler, u16, *mut Label),
    pub CheckCharacterLT: unsafe fn(*mut NativeRegExpMacroAssembler, u16, *mut Label),
    pub CheckFixedLengthLoop: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub CheckAtStart: unsafe fn(*mut NativeRegExpMacroAssembler, i32, *mut Label),
    pub CheckNotAtStart: unsafe fn(*mut NativeRegExpMacroAssembler, i32, *mut Label),
    pub CheckNotBackReference: unsafe fn(*mut NativeRegExpMacroAssembler, i32, bool, *mut Label),
    pub CheckNotBackReferenceIgnoreCase: unsafe fn(*mut NativeRegExpMacroAssembler, i32, bool, bool, *mut Label),
    pub CheckNotCharacter: unsafe fn(*mut NativeRegExpMacroAssembler, u32, *mut Label),
    pub CheckNotCharacterAfterAnd: unsafe fn(*mut NativeRegExpMacroAssembler, u32, u32, *mut Label),
    pub CheckNotCharacterAfterMinusAnd: unsafe fn(*mut NativeRegExpMacroAssembler, u16, u16, u16, *mut Label),
    pub CheckCharacterInRange: unsafe fn(*mut NativeRegExpMacroAssembler, u16, u16, *mut Label),
    pub CheckCharacterNotInRange: unsafe fn(*mut NativeRegExpMacroAssembler, u16, u16, *mut Label),
    pub CheckCharacterInRangeArray:
        unsafe fn(*mut NativeRegExpMacroAssembler, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub CheckCharacterNotInRangeArray:
        unsafe fn(*mut NativeRegExpMacroAssembler, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub CheckBitInTable: unsafe fn(*mut NativeRegExpMacroAssembler, usize, *mut Label),
    pub SkipUntilBitInTable:
        unsafe fn(*mut NativeRegExpMacroAssembler, i32, usize, usize, i32, i32, *mut Label, *mut Label),
    pub SkipUntilBitInTableUseSimd: unsafe fn(*mut NativeRegExpMacroAssembler, i32) -> bool,
    pub SkipUntilCharAnd: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharAndUseSimd: unsafe fn(*mut NativeRegExpMacroAssembler, i32) -> bool,
    pub SkipUntilCharAndSimd:
        unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilChar: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharUseSimd: unsafe fn(*mut NativeRegExpMacroAssembler, i32) -> bool,
    pub SkipUntilCharSimd: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharOrChar:
        unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharOrCharUseSimd: unsafe fn(*mut NativeRegExpMacroAssembler, i32) -> bool,
    pub SkipUntilCharOrCharSimd:
        unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilGtOrNotBitInTable:
        unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, u32, usize, i32, *mut Label, *mut Label),
    pub SkipUntilOneOfMasked: unsafe fn(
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
    pub SkipUntilOneOfMasked3UseSimd:
        unsafe fn(*mut NativeRegExpMacroAssembler, *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args) -> bool,
    pub SkipUntilOneOfMasked3:
        unsafe fn(*mut NativeRegExpMacroAssembler, *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args),
    pub CanTableSwitchOnBits: unsafe fn(*mut NativeRegExpMacroAssembler) -> bool,
    pub TableSwitchOnBits: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, *mut Label),
    pub EmitTableSwitchTable: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label, base_Vector_d161b<*mut Label>),
    pub CheckPosition: unsafe fn(*mut NativeRegExpMacroAssembler, i32, *mut Label),
    pub CheckSpecialClassRanges: unsafe fn(*mut NativeRegExpMacroAssembler, StandardCharacterSet, *mut Label),
    pub BindJumpTarget: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub Fail: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub GoTo: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub IfRegisterGE: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, *mut Label),
    pub IfRegisterLT: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32, *mut Label),
    pub IfRegisterEqPos: unsafe fn(*mut NativeRegExpMacroAssembler, i32, *mut Label),
    pub LoadCurrentCharacterImpl: unsafe fn(*mut NativeRegExpMacroAssembler, i32, *mut Label, bool, i32, i32),
    pub PopCurrentPosition: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub PopRegister: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub PushBacktrack: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub PushCurrentPosition: unsafe fn(*mut NativeRegExpMacroAssembler),
    pub PushRegister: unsafe fn(*mut NativeRegExpMacroAssembler, i32, RegExpMacroAssembler_StackCheckFlag),
    pub ReadCurrentPositionFromRegister: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub ReadStackPointerFromRegister: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub SetCurrentPositionFromEnd: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub SetRegister: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32),
    pub Succeed: unsafe fn(*mut NativeRegExpMacroAssembler) -> bool,
    pub WriteCurrentPositionToRegister: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32),
    pub ClearRegisters: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32),
    pub WriteStackPointerToRegister: unsafe fn(*mut NativeRegExpMacroAssembler, i32),
    pub RecordComment: unsafe fn(*mut NativeRegExpMacroAssembler, basic_string_view<i8, char_traits_i8>),
    pub masm: unsafe fn(*mut NativeRegExpMacroAssembler) -> *mut MacroAssembler,
    pub Implementation: unsafe fn(*mut NativeRegExpMacroAssembler) -> RegExpMacroAssembler_IrregexpImplementation,
    pub set_backtrack_limit: unsafe fn(*mut NativeRegExpMacroAssembler, u32),
    pub set_can_fallback: unsafe fn(*mut NativeRegExpMacroAssembler, bool),
    pub set_fail_label: unsafe fn(*mut NativeRegExpMacroAssembler, *mut Label),
    pub prologue_pushes_fail_label: unsafe fn(*const NativeRegExpMacroAssembler) -> bool,
    pub set_global_mode: unsafe fn(*mut NativeRegExpMacroAssembler, RegExpMacroAssembler_GlobalMode),
    pub LoadCurrentCharacterUnchecked: unsafe fn(*mut NativeRegExpMacroAssembler, i32, i32),
}

pub static NativeRegExpMacroAssembler_VTABLE: rt::Const<(rt::VTable<NativeRegExpMacroAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NativeRegExpMacroAssembler_vtable {
            destroy: NativeRegExpMacroAssembler::dtor,
            delete: |p0| unsafe {
                NativeRegExpMacroAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCode: |p0, p1, p2| rt::pure_virtual(),
            AbortedCodeGeneration: |p0| unsafe {
                RegExpMacroAssembler::AbortedCodeGeneration(p0 as *mut RegExpMacroAssembler)
            },
            AdvanceCurrentPosition: |p0, p1| rt::pure_virtual(),
            AdvanceRegister: |p0, p1, p2| rt::pure_virtual(),
            Backtrack: |p0| rt::pure_virtual(),
            Bind: |p0, p1| rt::pure_virtual(),
            CheckCharacter: |p0, p1, p2| rt::pure_virtual(),
            CheckCharacterAfterAnd: |p0, p1, p2, p3| rt::pure_virtual(),
            CheckCharacterGT: |p0, p1, p2| rt::pure_virtual(),
            CheckCharacterLT: |p0, p1, p2| rt::pure_virtual(),
            CheckFixedLengthLoop: |p0, p1| rt::pure_virtual(),
            CheckAtStart: |p0, p1, p2| rt::pure_virtual(),
            CheckNotAtStart: |p0, p1, p2| rt::pure_virtual(),
            CheckNotBackReference: |p0, p1, p2, p3| rt::pure_virtual(),
            CheckNotBackReferenceIgnoreCase: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            CheckNotCharacter: |p0, p1, p2| rt::pure_virtual(),
            CheckNotCharacterAfterAnd: |p0, p1, p2, p3| rt::pure_virtual(),
            CheckNotCharacterAfterMinusAnd: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            CheckCharacterInRange: |p0, p1, p2, p3| rt::pure_virtual(),
            CheckCharacterNotInRange: |p0, p1, p2, p3| rt::pure_virtual(),
            CheckCharacterInRangeArray: |p0, p1, p2| rt::pure_virtual(),
            CheckCharacterNotInRangeArray: |p0, p1, p2| rt::pure_virtual(),
            CheckBitInTable: |p0, p1, p2| rt::pure_virtual(),
            SkipUntilBitInTable: |p0, p1, p2, p3, p4, p5, p6, p7| rt::pure_virtual(),
            SkipUntilBitInTableUseSimd: |p0, p1| unsafe {
                RegExpMacroAssembler::SkipUntilBitInTableUseSimd(p0 as *mut RegExpMacroAssembler, p1)
            },
            SkipUntilCharAnd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::SkipUntilCharAnd(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6, p7)
            },
            SkipUntilCharAndUseSimd: |p0, p1| unsafe {
                RegExpMacroAssembler::SkipUntilCharAndUseSimd(p0 as *mut RegExpMacroAssembler, p1)
            },
            SkipUntilCharAndSimd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::SkipUntilCharAndSimd(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6, p7)
            },
            SkipUntilChar: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                RegExpMacroAssembler::SkipUntilChar(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6)
            },
            SkipUntilCharUseSimd: |p0, p1| unsafe {
                RegExpMacroAssembler::SkipUntilCharUseSimd(p0 as *mut RegExpMacroAssembler, p1)
            },
            SkipUntilCharSimd: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                RegExpMacroAssembler::SkipUntilCharSimd(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6)
            },
            SkipUntilCharOrChar: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::SkipUntilCharOrChar(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6, p7)
            },
            SkipUntilCharOrCharUseSimd: |p0, p1| unsafe {
                RegExpMacroAssembler::SkipUntilCharOrCharUseSimd(p0 as *mut RegExpMacroAssembler, p1)
            },
            SkipUntilCharOrCharSimd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::SkipUntilCharOrCharSimd(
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
            SkipUntilGtOrNotBitInTable: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::SkipUntilGtOrNotBitInTable(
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
            SkipUntilOneOfMasked: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12| unsafe {
                RegExpMacroAssembler::SkipUntilOneOfMasked(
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
            SkipUntilOneOfMasked3UseSimd: |p0, p1| unsafe {
                RegExpMacroAssembler::SkipUntilOneOfMasked3UseSimd(p0 as *mut RegExpMacroAssembler, p1)
            },
            SkipUntilOneOfMasked3: |p0, p1| unsafe {
                RegExpMacroAssembler::SkipUntilOneOfMasked3(p0 as *mut RegExpMacroAssembler, p1)
            },
            CanTableSwitchOnBits: |p0| unsafe {
                RegExpMacroAssembler::CanTableSwitchOnBits(p0 as *mut RegExpMacroAssembler)
            },
            TableSwitchOnBits: |p0, p1, p2, p3| unsafe {
                RegExpMacroAssembler::TableSwitchOnBits(p0 as *mut RegExpMacroAssembler, p1, p2, p3)
            },
            EmitTableSwitchTable: |p0, p1, p2| unsafe {
                RegExpMacroAssembler::EmitTableSwitchTable(p0 as *mut RegExpMacroAssembler, p1, p2)
            },
            CheckPosition: |p0, p1, p2| rt::pure_virtual(),
            CheckSpecialClassRanges: |p0, p1, p2| rt::pure_virtual(),
            BindJumpTarget: |p0, p1| unsafe {
                RegExpMacroAssembler::BindJumpTarget(p0 as *mut RegExpMacroAssembler, p1)
            },
            Fail: |p0| rt::pure_virtual(),
            GoTo: |p0, p1| rt::pure_virtual(),
            IfRegisterGE: |p0, p1, p2, p3| rt::pure_virtual(),
            IfRegisterLT: |p0, p1, p2, p3| rt::pure_virtual(),
            IfRegisterEqPos: |p0, p1, p2| rt::pure_virtual(),
            LoadCurrentCharacterImpl: NativeRegExpMacroAssembler::LoadCurrentCharacterImpl,
            PopCurrentPosition: |p0| rt::pure_virtual(),
            PopRegister: |p0, p1| rt::pure_virtual(),
            PushBacktrack: |p0, p1| rt::pure_virtual(),
            PushCurrentPosition: |p0| rt::pure_virtual(),
            PushRegister: |p0, p1, p2| rt::pure_virtual(),
            ReadCurrentPositionFromRegister: |p0, p1| rt::pure_virtual(),
            ReadStackPointerFromRegister: |p0, p1| rt::pure_virtual(),
            SetCurrentPositionFromEnd: |p0, p1| rt::pure_virtual(),
            SetRegister: |p0, p1, p2| rt::pure_virtual(),
            Succeed: |p0| rt::pure_virtual(),
            WriteCurrentPositionToRegister: |p0, p1, p2| rt::pure_virtual(),
            ClearRegisters: |p0, p1, p2| rt::pure_virtual(),
            WriteStackPointerToRegister: |p0, p1| rt::pure_virtual(),
            RecordComment: |p0, p1| rt::pure_virtual(),
            masm: |p0| rt::pure_virtual(),
            Implementation: |p0| rt::pure_virtual(),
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
                RegExpMacroAssembler::set_global_mode(p0 as *mut RegExpMacroAssembler, p1)
            },
            LoadCurrentCharacterUnchecked: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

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
pub type NativeRegExpMacroAssembler_Result_ = i32;
impl NativeRegExpMacroAssembler {
    pub const FAILURE: NativeRegExpMacroAssembler_Result_ = RegExp::kInternalRegExpFailure;
    pub const SUCCESS: NativeRegExpMacroAssembler_Result_ = RegExp::kInternalRegExpSuccess;
    pub const EXCEPTION: NativeRegExpMacroAssembler_Result_ = RegExp::kInternalRegExpException;
    pub const RETRY: NativeRegExpMacroAssembler_Result_ = RegExp::kInternalRegExpRetry;
    pub const FALLBACK_TO_EXPERIMENTAL: NativeRegExpMacroAssembler_Result_ =
        RegExp::kInternalRegExpFallbackToExperimental;
    pub const SMALLEST_REGEXP_RESULT: NativeRegExpMacroAssembler_Result_ = RegExp::kInternalRegExpSmallestResult;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, mode: RegExpMacroAssembler_Mode) {
        RegExpMacroAssembler::ctor(this as *mut RegExpMacroAssembler, isolate, zone, mode);
        (*this).base.vptr = &raw const NativeRegExpMacroAssembler_VTABLE.0.0.slots as *const rt::Table;
        ZoneUnorderedMap_u32_Handle_FixedUInt16Array::ctor_Zone_ptr(&raw mut (*this).range_array_cache_, zone, 0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const NativeRegExpMacroAssembler_VTABLE.0.0.slots as *const rt::Table;
        ZoneUnorderedMap_u32_Handle_FixedUInt16Array::internal_dtor_01029(&raw mut (*this).range_array_cache_);
        RegExpMacroAssembler::dtor(this as *mut RegExpMacroAssembler);
    }
}
