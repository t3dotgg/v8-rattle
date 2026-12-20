// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-regexp.cc

use crate::include::v8_internal::{KB, WrappedIterator_79cf};
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i32_array;
use crate::lib::__optional::comparison::__Cr_op_eq_T_T_206_2ee73;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::array::array_DirectHandle_Object_2;
use crate::lib::string::memchr_void_ptr_i32_usize_a01e3;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::flags::{base_op_and_T_T_26ac5, base_op_and_T_T_4be21};
use crate::src::base::logging::{CmpLEImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::small_vector::{SmallVector_ReplacementPart_8, base_kInlineSize_ff5f3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{
    OneByteVector, VectorOf_DirectHandleVector_Object_ref, base_VectorOf_T_256_3829b, base_VectorOf_T_256_72a91,
    base_Vector_02473, base_Vector_d161b,
};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, ShouldThrow, allocation_type, kIntSize, kMaxInt, kMaxUInt32, kThrowOnError, store_origin,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::{CmpGEImpl_u32_i32, CmpLTImpl_i32_u32};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSmallVector_JSAny_8, DirectHandleSmallVector_Object_8, DirectHandleSmallVector_String__8,
    DirectHandleVector, Handle, HandleScope, direct_handle_Smi, indirect_handle_Isolate_ptr,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, array_storage_allocation_mode};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::numbers::conversions::{NumberToInt32, NumberToUint32, PositiveNumberToUint32};
use crate::src::objects::casting::{
    SbxCast_AtomRegExpData_6e95, SbxCast_IrRegExpData_3298, SbxCast_RegExpData_TrustedObject_Handle,
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_TrustedCast_T_SourceLocation_390_5e17d,
    internal_TrustedCast_T_SourceLocation_390_77a4d, internal_TrustedCast_T_SourceLocation_390_8b37f,
};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::{PACKED_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND};
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_bb52, TrustedFixedArray, kDefaultMode,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::heap_object::{HeapObject, IsFixedArray, IsJSArray, IsJSRegExp_Tagged_HeapObject};
use crate::src::objects::hole::ExceptionHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpResultIndices, RegExpData, RegExpDataWrapper, op_or,
    reg_exp_data_type,
};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{IsCallable, Object, SKIP_WRITE_BARRIER, enforce_define_semantics};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{IsExceptionHole_Tagged_HeapObject, IsNull, IsUndefined};
use crate::src::objects::property_details::NONE;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    InternalizedString, SeqOneByteString, SeqString, SeqTwoByteString, String_, String__FlatContent, String__Match,
    String__Match_CaptureState,
};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Union_ExceptionHole_String_, internal_Tagged_351e1,
    internal_Tagged_c3d49,
};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{JSAny, Union_ExceptionHole_Null_FixedArray, internal_Union_e13b5};
use crate::src::regexp::regexp::{GlobalExecRunner, RegExp, ResultsCache, ResultsCache_MatchGlobalAtom};
use crate::src::regexp::regexp_utils::Utils;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_builder::{FixedArrayBuilder, IncrementalStringBuilder, ReplacementStringBuilder};
use crate::src::strings::string_search::StringSearch;
use crate::src::utils::utils::PrintF;
use crate::third_party::highway::src::hwy::ops::generic_ops::{
    Eq_Vec128_u16_8, Eq_Vec128_u8_16, ReduceSum_Simd_u16_8_0, ReduceSum_Simd_u32_4_0, Sub_Vec128_u16_8,
    Sub_Vec128_u8_16, SumsOf2_Vec128_u16_8, SumsOf2_Vec128_u8_16,
};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    AllFalse_Simd_u16_8_0, AllFalse_Simd_u8_16_0, FindKnownLastTrue_Simd_u16_8_0, FindKnownLastTrue_Simd_u8_16_0,
    FirstN_Simd_u16_8_0_Mask128_u16_8, FirstN_Simd_u8_16_0_Mask128_u8_16, LoadU, Mask128, Set_Simd_u16_8_0,
    Set_Simd_u8_16_0, VecFromMask_T, Zero,
};

/// Returns -1 for failure.
pub unsafe fn GetArgcForReplaceCallable(num_captures: u32, has_named_captures: bool) -> u32 {
    let kAdditionalArgsWithoutNamedCaptures: u32 = 2;
    let kAdditionalArgsWithNamedCaptures: u32 = 3;
    if num_captures > Code::kMaxArguments as u32 {
        return u32::MAX;
    }
    let argc: u32 = if has_named_captures {
        num_captures.wrapping_add(kAdditionalArgsWithNamedCaptures)
    } else {
        num_captures.wrapping_add(kAdditionalArgsWithoutNamedCaptures)
    };
    if argc > Code::kMaxArguments as u32 { u32::MAX } else { argc }
}

/// Looks up the capture of the given name. Returns the (1-based) numbered
/// capture index or -1 on failure.
/// The lookup starts at index |index_in_out|. On success |index_in_out| is set
/// to the index after the entry was found (i.e. the start index to continue the
/// search in the presence of duplicate group names).
pub unsafe fn local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_e6d08(
    name_matches: MatchInfoBackedMatch_GetNamedCapture_Lambda,
    capture_name_map: internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject>,
    index_in_out: *mut i32,
) -> i32 {
    let index_in_val = *index_in_out;
    // TODO(jgruber): Sort capture_name_map and do binary search via
    // internalized strings.

    let mut maybe_capture_index: i32 = -1;
    let named_capture_count = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
        &mut TrustedFixedArrayBase::ulength(capture_name_map.op_arrow() as *const TrustedFixedArrayBase),
    ) >> 1;
    for j in index_in_val as u32..named_capture_count {
        // The format of {capture_name_map} is documented at
        // JSRegExp::kIrregexpCaptureNameMapIndex.
        let name_ix = j.wrapping_mul(2);
        let index_ix = j.wrapping_mul(2).wrapping_add(1);
        let capture_name = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            TaggedArrayBase_bb52::internal_get_u32_const_83419(
                capture_name_map.op_arrow() as *const TaggedArrayBase_bb52,
                name_ix,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if !MatchInfoBackedMatch_GetNamedCapture_Lambda::call(&raw const name_matches, capture_name) {
            continue;
        }
        maybe_capture_index = Smi::ToInt(TaggedArrayBase_bb52::internal_get_u32_const_83419(
            capture_name_map.op_arrow() as *const TaggedArrayBase_bb52,
            index_ix,
        ));
        *index_in_out = j.wrapping_add(1) as i32;
        break;
    }
    maybe_capture_index
}

pub unsafe fn local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_fb2ed(
    name_matches: CompiledReplacement_ParseReplacementPattern_Lambda<u16>,
    capture_name_map: internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject>,
    index_in_out: *mut i32,
) -> i32 {
    let index_in_val = *index_in_out;
    // TODO(jgruber): Sort capture_name_map and do binary search via
    // internalized strings.

    let mut maybe_capture_index: i32 = -1;
    let named_capture_count = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
        &mut TrustedFixedArrayBase::ulength(capture_name_map.op_arrow() as *const TrustedFixedArrayBase),
    ) >> 1;
    for j in index_in_val as u32..named_capture_count {
        // The format of {capture_name_map} is documented at
        // JSRegExp::kIrregexpCaptureNameMapIndex.
        let name_ix = j.wrapping_mul(2);
        let index_ix = j.wrapping_mul(2).wrapping_add(1);
        let capture_name = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            TaggedArrayBase_bb52::internal_get_u32_const_83419(
                capture_name_map.op_arrow() as *const TaggedArrayBase_bb52,
                name_ix,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if !CompiledReplacement_ParseReplacementPattern_Lambda::<u16>::internal_call_Tagged_String__const_69d15(
            &raw const name_matches,
            capture_name,
        ) {
            continue;
        }
        maybe_capture_index = Smi::ToInt(TaggedArrayBase_bb52::internal_get_u32_const_83419(
            capture_name_map.op_arrow() as *const TaggedArrayBase_bb52,
            index_ix,
        ));
        *index_in_out = j.wrapping_add(1) as i32;
        break;
    }
    maybe_capture_index
}

pub unsafe fn local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_c8729(
    name_matches: CompiledReplacement_ParseReplacementPattern_Lambda<u8>,
    capture_name_map: internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject>,
    index_in_out: *mut i32,
) -> i32 {
    let index_in_val = *index_in_out;
    // TODO(jgruber): Sort capture_name_map and do binary search via
    // internalized strings.

    let mut maybe_capture_index: i32 = -1;
    let named_capture_count = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
        &mut TrustedFixedArrayBase::ulength(capture_name_map.op_arrow() as *const TrustedFixedArrayBase),
    ) >> 1;
    for j in index_in_val as u32..named_capture_count {
        // The format of {capture_name_map} is documented at
        // JSRegExp::kIrregexpCaptureNameMapIndex.
        let name_ix = j.wrapping_mul(2);
        let index_ix = j.wrapping_mul(2).wrapping_add(1);
        let capture_name = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            TaggedArrayBase_bb52::internal_get_u32_const_83419(
                capture_name_map.op_arrow() as *const TaggedArrayBase_bb52,
                name_ix,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if !CompiledReplacement_ParseReplacementPattern_Lambda::<u8>::internal_call_Tagged_String__const_535bd(
            &raw const name_matches,
            capture_name,
        ) {
            continue;
        }
        maybe_capture_index = Smi::ToInt(TaggedArrayBase_bb52::internal_get_u32_const_83419(
            capture_name_map.op_arrow() as *const TaggedArrayBase_bb52,
            index_ix,
        ));
        *index_in_out = j.wrapping_add(1) as i32;
        break;
    }
    maybe_capture_index
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompiledReplacement {
    pub parts_: SmallVector_ReplacementPart_8,
    pub replacement_substrings_: DirectHandleSmallVector_String__8,
}

impl rt::Destroy for CompiledReplacement {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompiledReplacement) { CompiledReplacement::dtor(this) }
}

impl CompiledReplacement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DirectHandleSmallVector_String__8::dtor(&raw mut (*this).replacement_substrings_);
        SmallVector_ReplacementPart_8::base_dtor_3888b(&raw mut (*this).parts_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        SmallVector_ReplacementPart_8::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).parts_);
        DirectHandleSmallVector_String__8::ctor::<Isolate, { base_kInlineSize_ff5f3 }>(
            &raw mut (*this).replacement_substrings_,
            isolate,
        );
    }

    /// Number of distinct parts of the replacement pattern.
    #[inline]
    pub unsafe fn parts(this: *mut Self) -> u32 {
        SmallVector_ReplacementPart_8::size(&raw const (*this).parts_) as u32
    }
}

pub type CompiledReplacement_PartType = u32;
impl CompiledReplacement {
    pub const SUBJECT_PREFIX: CompiledReplacement_PartType = 1;
    pub const SUBJECT_SUFFIX: CompiledReplacement_PartType = 2;
    pub const SUBJECT_CAPTURE: CompiledReplacement_PartType = 3;
    pub const REPLACEMENT_SUBSTRING: CompiledReplacement_PartType = 4;
    pub const REPLACEMENT_STRING: CompiledReplacement_PartType = 5;
    pub const EMPTY_REPLACEMENT: CompiledReplacement_PartType = 6;
    pub const NUMBER_OF_PART_TYPES: CompiledReplacement_PartType = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompiledReplacement_ReplacementPart {
    /// Either a value of PartType or a non-positive number that is
    /// the negation of an index into the replacement string.
    pub tag: i32,
    /// The data value's interpretation depends on the value of tag:
    /// tag == SUBJECT_PREFIX ||
    /// tag == SUBJECT_SUFFIX:  data is unused.
    /// tag == SUBJECT_CAPTURE: data is the number of the capture.
    /// tag == REPLACEMENT_SUBSTRING ||
    /// tag == REPLACEMENT_STRING:    data is index into array of substrings
    ///                               of the replacement string.
    /// tag == EMPTY_REPLACEMENT: data is unused.
    /// tag <= 0: Temporary representation of the substring of the replacement
    ///           string ranging over -tag .. data.
    ///           Is replaced by REPLACEMENT_{SUB,}STRING when we create the
    ///           substring objects.
    pub data: i32,
}

impl CompiledReplacement_ReplacementPart {
    #[inline]
    pub unsafe fn SubjectMatch() -> Self { Self::new(CompiledReplacement::SUBJECT_CAPTURE as i32, 0) }

    #[inline]
    pub unsafe fn SubjectCapture(capture_index: i32) -> Self {
        Self::new(CompiledReplacement::SUBJECT_CAPTURE as i32, capture_index)
    }

    #[inline]
    pub unsafe fn SubjectPrefix() -> Self { Self::new(CompiledReplacement::SUBJECT_PREFIX as i32, 0) }

    #[inline]
    pub unsafe fn SubjectSuffix(subject_length: i32) -> Self {
        Self::new(CompiledReplacement::SUBJECT_SUFFIX as i32, subject_length)
    }

    #[inline]
    pub unsafe fn EmptyReplacement() -> Self { Self::new(CompiledReplacement::EMPTY_REPLACEMENT as i32, 0) }

    #[inline]
    pub unsafe fn ReplacementSubString(from: i32, to: i32) -> Self { Self::new(from.wrapping_neg(), to) }

    /// If tag <= 0 then it is the negation of a start index of a substring of
    /// the replacement pattern, otherwise it's a value from PartType.
    #[inline]
    pub unsafe fn new(tag: i32, data: i32) -> Self {
        // Must be non-positive or a PartType value.
        Self { tag, data }
    }
}

impl CompiledReplacement {
    #[inline]
    pub unsafe fn ParseReplacementPattern_const_u8(
        this: *mut Self,
        characters: base_Vector_d161b<u8>,
        capture_name_map: internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject>,
        capture_count: i32,
        subject_length: i32,
    ) -> bool {
        // Equivalent to String::GetSubstitution, except that this method converts
        // the replacement string into an internal representation that avoids
        // repeated parsing when used repeatedly.
        let length = characters.length();
        let mut last: i32 = 0;
        let mut i: i32 = 0;
        'outer: while i < length {
            'next: {
                let c = *characters.op_index(i as usize);
                if c == b'$' {
                    let mut next_index = i.wrapping_add(1);
                    if next_index == length {
                        // No next character!
                        break 'outer;
                    }
                    let c2 = *characters.op_index(next_index as usize);
                    match c2 {
                        b'$' => {
                            if i > last {
                                // There is a substring before. Include the first "$".
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                                    &raw mut (*this).parts_,
                                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, next_index),
                                );
                                last = next_index.wrapping_add(1); // Continue after the second "$".
                            } else {
                                // Let the next substring start with the second "$".
                                last = next_index;
                            }
                            i = next_index;
                        }
                        b'`' => {
                            if i > last {
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                                    &raw mut (*this).parts_,
                                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i),
                                );
                            }
                            SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                                &raw mut (*this).parts_,
                                &mut CompiledReplacement_ReplacementPart::SubjectPrefix(),
                            );
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        b'\'' => {
                            if i > last {
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                                    &raw mut (*this).parts_,
                                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i),
                                );
                            }
                            SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                                &raw mut (*this).parts_,
                                &mut CompiledReplacement_ReplacementPart::SubjectSuffix(subject_length),
                            );
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        b'&' => {
                            if i > last {
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                                    &raw mut (*this).parts_,
                                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i),
                                );
                            }
                            SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                                &raw mut (*this).parts_,
                                &mut CompiledReplacement_ReplacementPart::SubjectMatch(),
                            );
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        b'0' | b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' => {
                            let mut capture_ref = (c2 as i32).wrapping_sub(b'0' as i32);
                            if capture_ref > capture_count {
                                i = next_index;
                                break 'next;
                            }
                            let second_digit_index = next_index.wrapping_add(1);
                            if second_digit_index < length {
                                // Peek ahead to see if we have two digits.
                                let c3 = *characters.op_index(second_digit_index as usize);
                                if b'0' <= c3 && c3 <= b'9' {
                                    // Double digits.
                                    let double_digit_ref =
                                        capture_ref.wrapping_mul(10).wrapping_add(c3 as i32).wrapping_sub(b'0' as i32);
                                    if double_digit_ref <= capture_count {
                                        next_index = second_digit_index;
                                        capture_ref = double_digit_ref;
                                    }
                                }
                            }
                            if capture_ref > 0 {
                                if i > last {
                                    SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                                        &raw mut (*this).parts_,
                                        &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i),
                                    );
                                }
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                                    &raw mut (*this).parts_,
                                    &mut CompiledReplacement_ReplacementPart::SubjectCapture(capture_ref),
                                );
                                last = next_index.wrapping_add(1);
                            }
                            i = next_index;
                        }
                        b'<' => 'switch: {
                            if capture_name_map.base.is_null() {
                                i = next_index;
                                break 'switch;
                            }
                            // Scan until the next '>', and let the enclosed substring be the
                            // groupName.

                            let name_start_index = next_index.wrapping_add(1);
                            let mut closing_bracket_index: i32 = -1;
                            for j in name_start_index..length {
                                if *characters.op_index(j as usize) == b'>' {
                                    closing_bracket_index = j;
                                    break;
                                }
                            }
                            // If no closing bracket is found, '$<' is treated as a string
                            // literal.
                            if closing_bracket_index == -1 {
                                i = next_index;
                                break 'switch;
                            }
                            if i > last {
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                                    &raw mut (*this).parts_,
                                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i),
                                );
                            }
                            let requested_name =
                                characters.SubVector(name_start_index as usize, closing_bracket_index as usize);
                            // If capture is undefined or does not exist, replace the text
                            // through the following '>' with the empty string.
                            // Otherwise, replace the text through the following '>' with
                            // ? ToString(capture).
                            // For duplicated capture group names we don't know which of them
                            // matches at this point in time, so we create a separate
                            // replacement for each possible match. When applying the
                            // replacement unmatched groups will be skipped.

                            let mut capture_index: i32 = 0;
                            let mut capture_name_map_index: i32 = 0;
                            while capture_index != -1 {
                                capture_index = local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_c8729(CompiledReplacement_ParseReplacementPattern_Lambda::<u8> { requested_name }, capture_name_map, &raw mut capture_name_map_index);
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                                    &raw mut (*this).parts_,
                                    &mut if capture_index == -1 {
                                        CompiledReplacement_ReplacementPart::EmptyReplacement()
                                    } else {
                                        CompiledReplacement_ReplacementPart::SubjectCapture(capture_index)
                                    },
                                );
                            }
                            last = closing_bracket_index.wrapping_add(1);
                            i = closing_bracket_index;
                        }
                        _ => {
                            i = next_index;
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        if length > last {
            if last == 0 {
                // Replacement is simple.  Do not use Apply to do the replacement.
                return true;
            } else {
                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                    &raw mut (*this).parts_,
                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, length),
                );
            }
        }
        false
    }

    #[inline]
    pub unsafe fn ParseReplacementPattern_const_u16(
        this: *mut Self,
        characters: base_Vector_d161b<u16>,
        capture_name_map: internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject>,
        capture_count: i32,
        subject_length: i32,
    ) -> bool {
        // Equivalent to String::GetSubstitution, except that this method converts
        // the replacement string into an internal representation that avoids
        // repeated parsing when used repeatedly.
        let length = characters.length();
        let mut last: i32 = 0;
        let mut i: i32 = 0;
        'outer: while i < length {
            'next: {
                let c = *characters.op_index(i as usize);
                if c == b'$' as u16 {
                    let mut next_index = i.wrapping_add(1);
                    if next_index == length {
                        // No next character!
                        break 'outer;
                    }
                    let c2 = *characters.op_index(next_index as usize);
                    match c2 {
                        36 /* '$' */ => {
                            if i > last {
                                // There is a substring before. Include the first "$".
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, next_index));
                                last = next_index.wrapping_add(1);  // Continue after the second "$".
                            } else {
                                // Let the next substring start with the second "$".
                                last = next_index;
                            }
                            i = next_index;
                        }
                        96 /* '`' */ => {
                            if i > last {
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i));
                            }
                            SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::SubjectPrefix());
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        39 /* '\'' */ => {
                            if i > last {
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i));
                            }
                            SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::SubjectSuffix(subject_length));
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        38 /* '&' */ => {
                            if i > last {
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i));
                            }
                            SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::SubjectMatch());
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ => {
                            let mut capture_ref = (c2 as i32).wrapping_sub(b'0' as i32);
                            if capture_ref > capture_count {
                                i = next_index;
                                break 'next;
                            }
                            let second_digit_index = next_index.wrapping_add(1);
                            if second_digit_index < length {
                                // Peek ahead to see if we have two digits.
                                let c3 = *characters.op_index(second_digit_index as usize);
                                if b'0' as u16 <= c3 && c3 <= b'9' as u16 {
                                    // Double digits.
                                    let double_digit_ref = capture_ref.wrapping_mul(10).wrapping_add(c3 as i32).wrapping_sub(b'0' as i32);
                                    if double_digit_ref <= capture_count {
                                        next_index = second_digit_index;
                                        capture_ref = double_digit_ref;
                                    }
                                }
                            }
                            if capture_ref > 0 {
                                if i > last {
                                    SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i));
                                }
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::SubjectCapture(capture_ref));
                                last = next_index.wrapping_add(1);
                            }
                            i = next_index;
                        }
                        60 /* '<' */ => 'switch: {
                            if capture_name_map.base.is_null() {
                                i = next_index;
                                break 'switch;
                            }
                            // Scan until the next '>', and let the enclosed substring be the
                            // groupName.

                            let name_start_index = next_index.wrapping_add(1);
                            let mut closing_bracket_index: i32 = -1;
                            for j in name_start_index..length {
                                if *characters.op_index(j as usize) == b'>' as u16 {
                                    closing_bracket_index = j;
                                    break;
                                }
                            }
                            // If no closing bracket is found, '$<' is treated as a string
                            // literal.
                            if closing_bracket_index == -1 {
                                i = next_index;
                                break 'switch;
                            }
                            if i > last {
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i));
                            }
                            let requested_name = characters.SubVector(name_start_index as usize, closing_bracket_index as usize);
                            // If capture is undefined or does not exist, replace the text
                            // through the following '>' with the empty string.
                            // Otherwise, replace the text through the following '>' with
                            // ? ToString(capture).
                            // For duplicated capture group names we don't know which of them
                            // matches at this point in time, so we create a separate
                            // replacement for each possible match. When applying the
                            // replacement unmatched groups will be skipped.

                            let mut capture_index: i32 = 0;
                            let mut capture_name_map_index: i32 = 0;
                            while capture_index != -1 {
                                capture_index = local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_fb2ed(CompiledReplacement_ParseReplacementPattern_Lambda::<u16> { requested_name }, capture_name_map, &raw mut capture_name_map_index);
                                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(&raw mut (*this).parts_, &mut if capture_index == -1 { CompiledReplacement_ReplacementPart::EmptyReplacement() } else { CompiledReplacement_ReplacementPart::SubjectCapture(capture_index) });
                            }
                            last = closing_bracket_index.wrapping_add(1);
                            i = closing_bracket_index;
                        }
                        _ => {
                            i = next_index;
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        if length > last {
            if last == 0 {
                // Replacement is simple.  Do not use Apply to do the replacement.
                return true;
            } else {
                SmallVector_ReplacementPart_8::base_emplace_back_T_219_b70d1(
                    &raw mut (*this).parts_,
                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, length),
                );
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompiledReplacement_ParseReplacementPattern_Lambda<Char> {
    pub requested_name: base_Vector_d161b<Char>,
}

impl CompiledReplacement_ParseReplacementPattern_Lambda<u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_String__const_535bd(
        this: *const Self,
        capture_name: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        String_::IsEqualTo_0_u8(capture_name.op_arrow(), (*this).requested_name)
    }
}

impl CompiledReplacement_ParseReplacementPattern_Lambda<u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_String__const_69d15(
        this: *const Self,
        capture_name: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        String_::IsEqualTo_0_u16(capture_name.op_arrow(), (*this).requested_name)
    }
}

impl CompiledReplacement {
    /// Return whether the replacement is simple.
    pub unsafe fn Compile(
        this: *mut Self,
        isolate: *mut Isolate,
        regexp: DirectHandle<JSRegExp>,
        regexp_data: DirectHandle<RegExpData>,
        mut replacement: DirectHandle<String_>,
        capture_count: i32,
        subject_length: i32,
    ) -> bool {
        {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let mut content = rt::room!(String__FlatContent);
            String_::GetFlatContent(
                &raw mut content,
                replacement.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw const no_gc,
            );
            let mut capture_name_map = internal_Tagged_c3d49::<TrustedFixedArray, Tagged_HeapObject>::new();
            if capture_count > 0 {
                // capture_count > 0 implies IrRegExpData. Since capture_count is in
                // trusted space, this is not a SBXCHECK.
                let re_data = internal_TrustedCast_T_SourceLocation_390_8b37f::<RegExpData, IrRegExpData>(
                    regexp_data.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                );
                if IrRegExpData::has_capture_name_map(re_data.op_arrow()) {
                    capture_name_map = IrRegExpData::capture_name_map(re_data.op_arrow());
                }
            }
            let simple: bool = if String__FlatContent::IsOneByte(&raw const content) {
                Self::ParseReplacementPattern_const_u8(
                    this,
                    String__FlatContent::ToOneByteVector(&raw const content),
                    capture_name_map,
                    capture_count,
                    subject_length,
                )
            } else {
                Self::ParseReplacementPattern_const_u16(
                    this,
                    String__FlatContent::ToUC16Vector(&raw const content),
                    capture_name_map,
                    capture_count,
                    subject_length,
                )
            };
            if simple {
                return true;
            }
        }
        // Find substrings of replacement string and create them as String objects.
        DirectHandleSmallVector_String__8::reserve(
            &raw mut (*this).replacement_substrings_,
            Self::parts(this) as usize,
        );
        let mut substring_index: i32 = 0;
        for part in rt::each(
            SmallVector_ReplacementPart_8::begin(&raw mut (*this).parts_),
            SmallVector_ReplacementPart_8::end(&raw mut (*this).parts_),
        ) {
            let tag = (*part).tag;
            if tag <= 0 {
                // A replacement string slice.
                let from = tag.wrapping_neg();
                let to = (*part).data;
                DirectHandleSmallVector_String__8::emplace_back(
                    &raw mut (*this).replacement_substrings_,
                    &mut Factory::NewSubString_String__DirectHandle(
                        Isolate::factory(isolate),
                        replacement,
                        from as u32,
                        to as u32,
                    ),
                );
                (*part).tag = Self::REPLACEMENT_SUBSTRING as i32;
                (*part).data = substring_index;
                substring_index = substring_index.wrapping_add(1);
            } else if tag == Self::REPLACEMENT_STRING as i32 {
                DirectHandleSmallVector_String__8::emplace_back(
                    &raw mut (*this).replacement_substrings_,
                    &raw mut replacement,
                );
                (*part).data = substring_index;
                substring_index = substring_index.wrapping_add(1);
            }
        }
        false
    }

    /// Use Apply only if Compile returned false.
    pub unsafe fn Apply(
        this: *mut Self,
        builder: *mut ReplacementStringBuilder,
        match_from: i32,
        match_to: i32,
        match_: *mut i32,
    ) {
        for part in rt::each(
            SmallVector_ReplacementPart_8::begin(&raw mut (*this).parts_),
            SmallVector_ReplacementPart_8::end(&raw mut (*this).parts_),
        ) {
            match (*part).tag as CompiledReplacement_PartType {
                Self::SUBJECT_PREFIX => {
                    if match_from > 0 {
                        ReplacementStringBuilder::AddSubjectSlice(builder, 0, match_from);
                    }
                }
                Self::SUBJECT_SUFFIX => {
                    let subject_length = (*part).data;
                    if match_to < subject_length {
                        ReplacementStringBuilder::AddSubjectSlice(builder, match_to, subject_length);
                    }
                }
                Self::SUBJECT_CAPTURE => {
                    let capture = (*part).data;
                    let from = *match_.offset(capture.wrapping_mul(2) as isize);
                    let to = *match_.offset(capture.wrapping_mul(2).wrapping_add(1) as isize);
                    if from >= 0 && to > from {
                        ReplacementStringBuilder::AddSubjectSlice(builder, from, to);
                    }
                }
                Self::REPLACEMENT_SUBSTRING | Self::REPLACEMENT_STRING => {
                    ReplacementStringBuilder::AddString(
                        builder,
                        *DirectHandleSmallVector_String__8::op_index(
                            &raw mut (*this).replacement_substrings_,
                            (*part).data as usize,
                        ),
                    );
                }
                Self::EMPTY_REPLACEMENT => {}
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
    }
}

pub unsafe fn FindOneByteStringIndices(
    subject: base_Vector_d161b<u8>,
    pattern: u8,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    // Collect indices of pattern in subject using memchr.
    // Stop after finding at most limit values.
    let subject_start = subject.begin();
    let subject_end = subject_start.offset(subject.length() as isize);
    let mut pos = subject_start.offset(start_index as isize);
    while limit > 0 {
        pos = memchr_void_ptr_i32_usize_a01e3(
            pos as *const rt::c_void,
            pattern as i32,
            rt::ptr_diff(subject_end, pos) as usize,
        ) as *const u8;
        if pos.is_null() {
            return;
        }
        vector_i32::__Cr_push_back_T_780bf(indices, rt::ptr_diff(pos, subject_start) as i32);
        pos = pos.add(1);
        limit = limit.wrapping_sub(1);
    }
}

pub unsafe fn FindTwoByteStringIndices(
    subject: base_Vector_d161b<u16>,
    pattern: u16,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    let subject_start = subject.begin();
    let subject_end = subject_start.offset(subject.length() as isize);
    let mut pos = subject_start.offset(start_index as isize);
    while pos < subject_end && limit > 0 {
        if *pos == pattern {
            vector_i32::__Cr_push_back_T_780bf(indices, rt::ptr_diff(pos, subject_start) as i32);
            limit = limit.wrapping_sub(1);
        }
        pos = pos.add(1);
    }
}

pub unsafe fn FindStringIndices_u8_u8(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u8>,
    pattern: base_Vector_d161b<u8>,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    // Collect indices of pattern in subject.
    // Stop after finding at most limit values.
    let pattern_length = pattern.length();
    let mut index = start_index;
    let mut search = StringSearch::<u8, u8>::internal_new_Isolate_ptr_Vector_const_u8_65b61(isolate, pattern);
    while limit > 0 {
        index = StringSearch::<u8, u8>::Search(&raw mut search, subject, index);
        if index < 0 {
            return;
        }
        vector_i32::__Cr_push_back_T_7444b(indices, index);
        index = index.wrapping_add(pattern_length);
        limit = limit.wrapping_sub(1);
    }
}

pub unsafe fn FindStringIndices_u8_u16(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u8>,
    pattern: base_Vector_d161b<u16>,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    // Collect indices of pattern in subject.
    // Stop after finding at most limit values.
    let pattern_length = pattern.length();
    let mut index = start_index;
    let mut search = StringSearch::<u16, u8>::internal_new_Isolate_ptr_Vector_const_u16_12b32(isolate, pattern);
    while limit > 0 {
        index = StringSearch::<u16, u8>::Search(&raw mut search, subject, index);
        if index < 0 {
            return;
        }
        vector_i32::__Cr_push_back_T_7444b(indices, index);
        index = index.wrapping_add(pattern_length);
        limit = limit.wrapping_sub(1);
    }
}

pub unsafe fn FindStringIndices_u16_u8(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u16>,
    pattern: base_Vector_d161b<u8>,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    // Collect indices of pattern in subject.
    // Stop after finding at most limit values.
    let pattern_length = pattern.length();
    let mut index = start_index;
    let mut search = StringSearch::<u8, u16>::internal_new_Isolate_ptr_Vector_const_u8_6f7ab(isolate, pattern);
    while limit > 0 {
        index = StringSearch::<u8, u16>::Search(&raw mut search, subject, index);
        if index < 0 {
            return;
        }
        vector_i32::__Cr_push_back_T_7444b(indices, index);
        index = index.wrapping_add(pattern_length);
        limit = limit.wrapping_sub(1);
    }
}

pub unsafe fn FindStringIndices_u16_u16(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u16>,
    pattern: base_Vector_d161b<u16>,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    // Collect indices of pattern in subject.
    // Stop after finding at most limit values.
    let pattern_length = pattern.length();
    let mut index = start_index;
    let mut search = StringSearch::<u16, u16>::internal_new_Isolate_ptr_Vector_const_u16_054a8(isolate, pattern);
    while limit > 0 {
        index = StringSearch::<u16, u16>::Search(&raw mut search, subject, index);
        if index < 0 {
            return;
        }
        vector_i32::__Cr_push_back_T_7444b(indices, index);
        index = index.wrapping_add(pattern_length);
        limit = limit.wrapping_sub(1);
    }
}

pub unsafe fn FindStringIndicesDispatch(
    isolate: *mut Isolate,
    subject: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pattern: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    indices: *mut vector_i32,
    mut limit: u32,
    first_index: i32,
) {
    let mut start_index: i32 = 0;
    if first_index >= 0 {
        vector_i32::__Cr_push_back_T_7444b(indices, first_index);
        limit = limit.wrapping_sub(1);
        if limit == 0 {
            return;
        }
        start_index = first_index.wrapping_add(String_::length(pattern.op_arrow()) as i32);
    }
    {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut subject_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut subject_content, subject.op_arrow(), &raw const no_gc);
        let mut pattern_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut pattern_content, pattern.op_arrow(), &raw const no_gc);
        if String__FlatContent::IsOneByte(&raw const subject_content) {
            let subject_vector = String__FlatContent::ToOneByteVector(&raw const subject_content);
            if String__FlatContent::IsOneByte(&raw const pattern_content) {
                let pattern_vector = String__FlatContent::ToOneByteVector(&raw const pattern_content);
                if pattern_vector.length() == 1 {
                    FindOneByteStringIndices(subject_vector, *pattern_vector.op_index(0), indices, limit, start_index);
                } else {
                    FindStringIndices_u8_u8(isolate, subject_vector, pattern_vector, indices, limit, start_index);
                }
            } else {
                FindStringIndices_u8_u16(
                    isolate,
                    subject_vector,
                    String__FlatContent::ToUC16Vector(&raw const pattern_content),
                    indices,
                    limit,
                    start_index,
                );
            }
        } else {
            let subject_vector = String__FlatContent::ToUC16Vector(&raw const subject_content);
            if String__FlatContent::IsOneByte(&raw const pattern_content) {
                let pattern_vector = String__FlatContent::ToOneByteVector(&raw const pattern_content);
                if pattern_vector.length() == 1 {
                    FindTwoByteStringIndices(
                        subject_vector,
                        *pattern_vector.op_index(0) as u16,
                        indices,
                        limit,
                        start_index,
                    );
                } else {
                    FindStringIndices_u16_u8(isolate, subject_vector, pattern_vector, indices, limit, start_index);
                }
            } else {
                let pattern_vector = String__FlatContent::ToUC16Vector(&raw const pattern_content);
                if pattern_vector.length() == 1 {
                    FindTwoByteStringIndices(subject_vector, *pattern_vector.op_index(0), indices, limit, start_index);
                } else {
                    FindStringIndices_u16_u16(isolate, subject_vector, pattern_vector, indices, limit, start_index);
                }
            }
        }
    }
}

pub unsafe fn GetRewoundRegexpIndicesList(isolate: *mut Isolate) -> *mut vector_i32 {
    let list = Isolate::regexp_indices(isolate);
    vector_i32::__Cr_clear_b473f(list);
    list
}

pub unsafe fn TruncateRegexpIndicesList(isolate: *mut Isolate) {
    // Same size as smallest zone segment, preserving behavior from the
    // runtime zone.
    // TODO(jgruber): Consider removing the reusable regexp_indices list and
    // simply allocating a new list each time. It feels like we're needlessly
    // optimizing an edge case.
    let indices = Isolate::regexp_indices(isolate);
    if vector_i32::capacity(indices) > TruncateRegexpIndicesList_kMaxRegexpIndicesListCapacity as usize {
        // Throw away backing storage.
        vector_i32::__Cr_clear_b473f(indices);
        vector_i32::shrink_to_fit(indices);
    }
}

/// Same size as smallest zone segment, preserving behavior from the
/// runtime zone.
/// TODO(jgruber): Consider removing the reusable regexp_indices list and
/// simply allocating a new list each time. It feels like we're needlessly
/// optimizing an edge case.
pub const TruncateRegexpIndicesList_kMaxRegexpIndicesListCapacity: i32 = 8 * KB / kIntSize;

pub unsafe fn StringReplaceGlobalAtomRegExpWithString_SeqOneByteString(
    isolate: *mut Isolate,
    subject: DirectHandle<String_>,
    pattern_regexp: DirectHandle<JSRegExp>,
    replacement: DirectHandle<String_>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
    regexp_data: DirectHandle<AtomRegExpData>,
) -> Tagged_Union_ExceptionHole_String_ {
    let indices = GetRewoundRegexpIndicesList(isolate);
    let pattern = AtomRegExpData::pattern(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let subject_len = String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    let pattern_len = String_::length(pattern.op_arrow()) as i32;
    let replacement_len = String_::length(replacement.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    FindStringIndicesDispatch(isolate, subject.internal_op_deref_const_6bcd5(), pattern, indices, 0xFFFFFFFF, -1);
    if vector_i32::empty(indices) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_418ab::<String_>(
            subject.internal_op_deref_const_6bcd5(),
        );
    }
    // Detect integer overflow.
    let result_len_64 = (replacement_len as isize)
        .wrapping_sub(pattern_len as isize)
        .wrapping_mul(vector_i32::size(indices) as isize)
        .wrapping_add(subject_len as isize);
    let result_len: i32 = if result_len_64 > String_::kMaxLength as isize { kMaxInt } else { result_len_64 as i32 };
    if result_len == 0 {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<InternalizedString>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
        );
    }
    let mut subject_pos: i32 = 0;
    let mut result_pos: i32 = 0;
    let maybe_res: MaybeDirectHandle<SeqString> = if SeqOneByteString::kHasOneByteEncoding {
        MaybeDirectHandle::<SeqString>::internal_new_T_271_572d7::<SeqOneByteString>(
            FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                result_len as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        )
    } else {
        MaybeDirectHandle::<SeqString>::internal_new_T_271_572d7::<SeqTwoByteString>(
            FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                result_len as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        )
    };
    let mut untyped_res = DirectHandle::<SeqString>::new();
    let isolate_2 = isolate;
    if !maybe_res.internal_To_T_const_289_0bbc7(&raw mut untyped_res) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception(),
        );
    }
    let result = internal_Cast_T_SourceLocation_520_cef79::<SeqString, SeqOneByteString>(
        untyped_res,
        SourceLocation::CurrentIfDebug(),
    );
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    for index in rt::values(vector_i32::begin(indices).__i_, vector_i32::end(indices).__i_) {
        // Copy non-matched subject content.
        if subject_pos < index {
            String_::WriteToFlat_u8(
                subject.internal_op_deref_const_6bcd5(),
                SeqOneByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                    .offset(result_pos as isize),
                subject_pos as u32,
                index.wrapping_sub(subject_pos) as u32,
            );
            result_pos = result_pos.wrapping_add(index.wrapping_sub(subject_pos));
        }
        // Replace match.
        if replacement_len > 0 {
            String_::WriteToFlat_u8(
                replacement.internal_op_deref_const_6bcd5(),
                SeqOneByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                    .offset(result_pos as isize),
                0,
                replacement_len as u32,
            );
            result_pos = result_pos.wrapping_add(replacement_len);
        }
        subject_pos = index.wrapping_add(pattern_len);
    }
    // Add remaining subject content at the end.
    if subject_pos < subject_len {
        String_::WriteToFlat_u8(
            subject.internal_op_deref_const_6bcd5(),
            SeqOneByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                .offset(result_pos as isize),
            subject_pos as u32,
            subject_len.wrapping_sub(subject_pos) as u32,
        );
    }
    let mut match_indices: [i32; 2] =
        [*vector_i32::back(indices), (*vector_i32::back(indices)).wrapping_add(pattern_len)];
    RegExp::SetLastMatchInfo(isolate, last_match_info, subject, 0, &raw mut match_indices as *mut i32);
    TruncateRegexpIndicesList(isolate);
    Tagged_Union_ExceptionHole_String_::internal_new_T_674_418ab::<SeqOneByteString>(
        result.internal_op_deref_const_6bcd5(),
    )
}

pub unsafe fn StringReplaceGlobalAtomRegExpWithString_SeqTwoByteString(
    isolate: *mut Isolate,
    subject: DirectHandle<String_>,
    pattern_regexp: DirectHandle<JSRegExp>,
    replacement: DirectHandle<String_>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
    regexp_data: DirectHandle<AtomRegExpData>,
) -> Tagged_Union_ExceptionHole_String_ {
    let indices = GetRewoundRegexpIndicesList(isolate);
    let pattern = AtomRegExpData::pattern(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let subject_len = String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    let pattern_len = String_::length(pattern.op_arrow()) as i32;
    let replacement_len = String_::length(replacement.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    FindStringIndicesDispatch(isolate, subject.internal_op_deref_const_6bcd5(), pattern, indices, 0xFFFFFFFF, -1);
    if vector_i32::empty(indices) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_418ab::<String_>(
            subject.internal_op_deref_const_6bcd5(),
        );
    }
    // Detect integer overflow.
    let result_len_64 = (replacement_len as isize)
        .wrapping_sub(pattern_len as isize)
        .wrapping_mul(vector_i32::size(indices) as isize)
        .wrapping_add(subject_len as isize);
    let result_len: i32 = if result_len_64 > String_::kMaxLength as isize { kMaxInt } else { result_len_64 as i32 };
    if result_len == 0 {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<InternalizedString>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
        );
    }
    let mut subject_pos: i32 = 0;
    let mut result_pos: i32 = 0;
    let maybe_res: MaybeDirectHandle<SeqString> = if SeqTwoByteString::kHasOneByteEncoding {
        MaybeDirectHandle::<SeqString>::internal_new_T_271_572d7::<SeqOneByteString>(
            FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                result_len as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        )
    } else {
        MaybeDirectHandle::<SeqString>::internal_new_T_271_572d7::<SeqTwoByteString>(
            FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                result_len as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        )
    };
    let mut untyped_res = DirectHandle::<SeqString>::new();
    let isolate_2 = isolate;
    if !maybe_res.internal_To_T_const_289_0bbc7(&raw mut untyped_res) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception(),
        );
    }
    let result = internal_Cast_T_SourceLocation_520_cef79::<SeqString, SeqTwoByteString>(
        untyped_res,
        SourceLocation::CurrentIfDebug(),
    );
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    for index in rt::values(vector_i32::begin(indices).__i_, vector_i32::end(indices).__i_) {
        // Copy non-matched subject content.
        if subject_pos < index {
            String_::WriteToFlat_u16(
                subject.internal_op_deref_const_6bcd5(),
                SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                    .offset(result_pos as isize),
                subject_pos as u32,
                index.wrapping_sub(subject_pos) as u32,
            );
            result_pos = result_pos.wrapping_add(index.wrapping_sub(subject_pos));
        }
        // Replace match.
        if replacement_len > 0 {
            String_::WriteToFlat_u16(
                replacement.internal_op_deref_const_6bcd5(),
                SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                    .offset(result_pos as isize),
                0,
                replacement_len as u32,
            );
            result_pos = result_pos.wrapping_add(replacement_len);
        }
        subject_pos = index.wrapping_add(pattern_len);
    }
    // Add remaining subject content at the end.
    if subject_pos < subject_len {
        String_::WriteToFlat_u16(
            subject.internal_op_deref_const_6bcd5(),
            SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                .offset(result_pos as isize),
            subject_pos as u32,
            subject_len.wrapping_sub(subject_pos) as u32,
        );
    }
    let mut match_indices: [i32; 2] =
        [*vector_i32::back(indices), (*vector_i32::back(indices)).wrapping_add(pattern_len)];
    RegExp::SetLastMatchInfo(isolate, last_match_info, subject, 0, &raw mut match_indices as *mut i32);
    TruncateRegexpIndicesList(isolate);
    Tagged_Union_ExceptionHole_String_::internal_new_T_674_418ab::<SeqTwoByteString>(
        result.internal_op_deref_const_6bcd5(),
    )
}

pub unsafe fn StringReplaceGlobalRegExpWithString(
    isolate: *mut Isolate,
    subject: DirectHandle<String_>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    replacement: DirectHandle<String_>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
) -> Tagged_Union_ExceptionHole_String_ {
    let capture_count = RegExpData::capture_count(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let subject_length = String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    // Ensure the RegExp is compiled so we can access the capture-name map.
    if !RegExp::EnsureFullyCompiled(isolate, regexp_data, subject) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    rt::local!(compiled_replacement, CompiledReplacement);
    CompiledReplacement::ctor(compiled_replacement, isolate);
    let _compiled_replacement = rt::guard(compiled_replacement);
    let simple_replace = CompiledReplacement::Compile(
        compiled_replacement,
        isolate,
        regexp,
        regexp_data,
        replacement,
        capture_count,
        subject_length,
    );
    // Shortcut for simple non-regexp global replacements.
    if RegExpData::type_tag(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        == reg_exp_data_type::ATOM
        && simple_replace
    {
        if String_::IsOneByteRepresentation(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && String_::IsOneByteRepresentation(replacement.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            return StringReplaceGlobalAtomRegExpWithString_SeqOneByteString(
                isolate,
                subject,
                regexp,
                replacement,
                last_match_info,
                internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, AtomRegExpData>(
                    regexp_data,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else {
            return StringReplaceGlobalAtomRegExpWithString_SeqTwoByteString(
                isolate,
                subject,
                regexp,
                replacement,
                last_match_info,
                internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, AtomRegExpData>(
                    regexp_data,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
    }
    rt::local!(runner, GlobalExecRunner);
    GlobalExecRunner::ctor(
        runner,
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<RegExpData>(
            regexp_data.internal_op_deref_const_6bcd5(),
            isolate,
        ),
        subject,
        isolate,
    );
    let _runner = rt::guard(runner);
    if GlobalExecRunner::HasException(runner) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    let mut current_match = GlobalExecRunner::FetchNext(runner);
    if current_match.is_null() {
        if GlobalExecRunner::HasException(runner) {
            return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
            );
        }
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_418ab::<String_>(
            subject.internal_op_deref_const_6bcd5(),
        );
    }
    // Guessing the number of parts that the final result string is built
    // from. Global regexps can match any number of times, so we guess
    // conservatively.
    let expected_parts =
        CompiledReplacement::parts(compiled_replacement).wrapping_add(1).wrapping_mul(4).wrapping_add(1);
    // TODO(v8:12843): improve the situation where the expected_parts exceeds
    // the maximum size of the backing store.
    rt::local!(builder, ReplacementStringBuilder);
    ReplacementStringBuilder::ctor(builder, Isolate::heap(isolate), subject, expected_parts);
    let mut prev: i32 = 0;
    loop {
        let start = *current_match.add(0);
        let end = *current_match.add(1);
        if prev < start {
            ReplacementStringBuilder::AddSubjectSlice(builder, prev, start);
        }
        if simple_replace {
            ReplacementStringBuilder::AddString(builder, replacement);
        } else {
            CompiledReplacement::Apply(compiled_replacement, builder, start, end, current_match);
        }
        prev = end;
        current_match = GlobalExecRunner::FetchNext(runner);
        if current_match.is_null() {
            break;
        }
    }
    if GlobalExecRunner::HasException(runner) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    if prev < subject_length {
        ReplacementStringBuilder::AddSubjectSlice(builder, prev, subject_length);
    }
    RegExp::SetLastMatchInfo(
        isolate,
        last_match_info,
        subject,
        capture_count,
        GlobalExecRunner::LastSuccessfulMatch(runner),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !ReplacementStringBuilder::ToString(builder).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception(),
        );
    }
    Tagged_Union_ExceptionHole_String_::internal_new_T_674_418ab::<String_>(result.internal_op_deref_const_6bcd5())
}

pub unsafe fn StringReplaceGlobalRegExpWithEmptyString_SeqOneByteString(
    isolate: *mut Isolate,
    subject: DirectHandle<String_>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
) -> Tagged_Union_ExceptionHole_String_ {
    // Shortcut for simple non-regexp global replacements.
    if RegExpData::type_tag(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        == reg_exp_data_type::ATOM
    {
        let empty_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        if String_::IsOneByteRepresentation(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return StringReplaceGlobalAtomRegExpWithString_SeqOneByteString(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, AtomRegExpData>(
                    regexp_data,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else {
            return StringReplaceGlobalAtomRegExpWithString_SeqTwoByteString(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, AtomRegExpData>(
                    regexp_data,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
    }
    rt::local!(runner, GlobalExecRunner);
    GlobalExecRunner::ctor(
        runner,
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<RegExpData>(
            regexp_data.internal_op_deref_const_6bcd5(),
            isolate,
        ),
        subject,
        isolate,
    );
    let _runner = rt::guard(runner);
    if GlobalExecRunner::HasException(runner) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    let mut current_match = GlobalExecRunner::FetchNext(runner);
    if current_match.is_null() {
        if GlobalExecRunner::HasException(runner) {
            return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
            );
        }
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_418ab::<String_>(
            subject.internal_op_deref_const_6bcd5(),
        );
    }
    let mut start = *current_match.add(0);
    let mut end = *current_match.add(1);
    let capture_count = RegExpData::capture_count(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let subject_length = String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    let new_length = subject_length.wrapping_sub(end.wrapping_sub(start));
    if new_length == 0 {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<InternalizedString>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
        );
    }
    let answer: DirectHandle<SeqOneByteString> = if SeqOneByteString::kHasOneByteEncoding {
        DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            SeqOneByteString,
            SeqOneByteString,
        >(
            FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                new_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ))
    } else {
        DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            SeqTwoByteString,
            SeqOneByteString,
        >(
            FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                new_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ))
    };
    let mut prev: i32 = 0;
    let mut position: i32 = 0;
    loop {
        start = *current_match.add(0);
        end = *current_match.add(1);
        if prev < start {
            // Add substring subject[prev;start] to answer string.
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            String_::WriteToFlat_u8(
                subject.internal_op_deref_const_6bcd5(),
                SeqOneByteString::GetChars(answer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                    .offset(position as isize),
                prev as u32,
                start.wrapping_sub(prev) as u32,
            );
            position = position.wrapping_add(start.wrapping_sub(prev));
        }
        prev = end;
        current_match = GlobalExecRunner::FetchNext(runner);
        if current_match.is_null() {
            break;
        }
    }
    if GlobalExecRunner::HasException(runner) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    RegExp::SetLastMatchInfo(
        isolate,
        last_match_info,
        subject,
        capture_count,
        GlobalExecRunner::LastSuccessfulMatch(runner),
    );
    if prev < subject_length {
        // Add substring subject[prev;length] to answer string.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        String_::WriteToFlat_u8(
            subject.internal_op_deref_const_6bcd5(),
            SeqOneByteString::GetChars(answer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                .offset(position as isize),
            prev as u32,
            subject_length.wrapping_sub(prev) as u32,
        );
        position = position.wrapping_add(subject_length.wrapping_sub(prev));
    }
    Tagged_Union_ExceptionHole_String_::internal_new_T_674_418ab::<String_>(
        SeqString::Truncate(
            isolate,
            Handle::<SeqString>::new_T_172::<SeqOneByteString>(indirect_handle_Isolate_ptr::<SeqOneByteString>(
                answer, isolate,
            )),
            position as u32,
        )
        .internal_op_deref_const_a21ff(),
    )
}

pub unsafe fn StringReplaceGlobalRegExpWithEmptyString_SeqTwoByteString(
    isolate: *mut Isolate,
    subject: DirectHandle<String_>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
) -> Tagged_Union_ExceptionHole_String_ {
    // Shortcut for simple non-regexp global replacements.
    if RegExpData::type_tag(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        == reg_exp_data_type::ATOM
    {
        let empty_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        if String_::IsOneByteRepresentation(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return StringReplaceGlobalAtomRegExpWithString_SeqOneByteString(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, AtomRegExpData>(
                    regexp_data,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else {
            return StringReplaceGlobalAtomRegExpWithString_SeqTwoByteString(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, AtomRegExpData>(
                    regexp_data,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
    }
    rt::local!(runner, GlobalExecRunner);
    GlobalExecRunner::ctor(
        runner,
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<RegExpData>(
            regexp_data.internal_op_deref_const_6bcd5(),
            isolate,
        ),
        subject,
        isolate,
    );
    let _runner = rt::guard(runner);
    if GlobalExecRunner::HasException(runner) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    let mut current_match = GlobalExecRunner::FetchNext(runner);
    if current_match.is_null() {
        if GlobalExecRunner::HasException(runner) {
            return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
            );
        }
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_418ab::<String_>(
            subject.internal_op_deref_const_6bcd5(),
        );
    }
    let mut start = *current_match.add(0);
    let mut end = *current_match.add(1);
    let capture_count = RegExpData::capture_count(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let subject_length = String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    let new_length = subject_length.wrapping_sub(end.wrapping_sub(start));
    if new_length == 0 {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<InternalizedString>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
        );
    }
    let answer: DirectHandle<SeqTwoByteString> = if SeqTwoByteString::kHasOneByteEncoding {
        DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            SeqOneByteString,
            SeqTwoByteString,
        >(
            FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                new_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ))
    } else {
        DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            SeqTwoByteString,
            SeqTwoByteString,
        >(
            FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                new_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ))
    };
    let mut prev: i32 = 0;
    let mut position: i32 = 0;
    loop {
        start = *current_match.add(0);
        end = *current_match.add(1);
        if prev < start {
            // Add substring subject[prev;start] to answer string.
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            String_::WriteToFlat_u16(
                subject.internal_op_deref_const_6bcd5(),
                SeqTwoByteString::GetChars(answer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                    .offset(position as isize),
                prev as u32,
                start.wrapping_sub(prev) as u32,
            );
            position = position.wrapping_add(start.wrapping_sub(prev));
        }
        prev = end;
        current_match = GlobalExecRunner::FetchNext(runner);
        if current_match.is_null() {
            break;
        }
    }
    if GlobalExecRunner::HasException(runner) {
        return Tagged_Union_ExceptionHole_String_::internal_new_T_674_75701::<ExceptionHole>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    RegExp::SetLastMatchInfo(
        isolate,
        last_match_info,
        subject,
        capture_count,
        GlobalExecRunner::LastSuccessfulMatch(runner),
    );
    if prev < subject_length {
        // Add substring subject[prev;length] to answer string.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        String_::WriteToFlat_u16(
            subject.internal_op_deref_const_6bcd5(),
            SeqTwoByteString::GetChars(answer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                .offset(position as isize),
            prev as u32,
            subject_length.wrapping_sub(prev) as u32,
        );
        position = position.wrapping_add(subject_length.wrapping_sub(prev));
    }
    Tagged_Union_ExceptionHole_String_::internal_new_T_674_418ab::<String_>(
        SeqString::Truncate(
            isolate,
            Handle::<SeqString>::new_T_172::<SeqTwoByteString>(indirect_handle_Isolate_ptr::<SeqTwoByteString>(
                answer, isolate,
            )),
            position as u32,
        )
        .internal_op_deref_const_a21ff(),
    )
}

pub unsafe fn Runtime_StringSplit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringSplit(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringSplit(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let mut pattern = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let limit = NumberToUint32(args.op_index(2));
    let first_index = NumberToInt32(args.op_index(3));
    let _cmp = CmpLTImpl_i32_u32(0, limit);
    rt::check!(_cmp, V8_Fatal, c"0 < limit");
    let subject_length = String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    let pattern_length = String_::length(pattern.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    let _cmp = CmpLTImpl_i32_i32(0, pattern_length);
    rt::check!(_cmp, V8_Fatal, c"0 < pattern_length");
    if limit == 0xFFFFFFFF {
        let mut last_match_cache_unused = internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::new();
        let cached_answer = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            ResultsCache::Lookup(
                Isolate::heap(isolate),
                subject.internal_op_deref_const_6bcd5(),
                Tagged_Object::new_TaggedImpl_1_usize(pattern.internal_op_deref_const_6bcd5().base.base),
                &raw mut last_match_cache_unused,
                ResultsCache::STRING_SPLIT_SUBSTRINGS,
            ),
            isolate,
        );
        if cached_answer.internal_op_deref_const_1a7e3().base.op_ne::<1>(Smi::zero().base) {
            // The cache FixedArray is a COW-array and can therefore be reused.
            let result = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(internal_Cast_T_SourceLocation_520_cef79::<
                    Object,
                    FixedArray,
                >(
                    cached_answer,
                    SourceLocation::CurrentIfDebug(),
                )),
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
            return Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base);
        }
    }
    // The limit can be very large (0xFFFFFFFFu), but since the pattern
    // isn't empty, we can never create more parts than ~half the length
    // of the subject.

    subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
    pattern = String_::Flatten_String__DirectHandle(isolate, pattern, allocation_type::kYoung);
    let indices = GetRewoundRegexpIndicesList(isolate);
    FindStringIndicesDispatch(
        isolate,
        subject.internal_op_deref_const_6bcd5(),
        pattern.internal_op_deref_const_6bcd5(),
        indices,
        limit,
        first_index,
    );
    if (vector_i32::size(indices) as u32) < limit {
        vector_i32::__Cr_push_back_T_7444b(indices, subject_length);
    }
    // The list indices now contains the end of each part to create.

    // Create JSArray of substrings separated by separator.
    let part_count = vector_i32::size(indices) as i32;
    let result = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray_ElementsKind(
        Isolate::factory(isolate),
        PACKED_ELEMENTS,
        part_count as u32,
        part_count as u32,
        array_storage_allocation_mode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
        allocation_type::kYoung,
    ));
    let elements = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
            JSObject::elements(result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if part_count == 1 && *vector_i32::__Cr_at_usize_ca7ed(indices, 0) == subject_length {
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            elements.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(subject.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
    } else {
        let mut part_start: i32 = 0;
        let for_with_handle_isolate = isolate;
        let mut i: i32 = 0;
        let mut should_exit = i >= part_count;
        let mut for_with_handle_limit = i.wrapping_add(1024);
        while !should_exit && {
            should_exit = true;
            true
        } {
            {
                let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
                while i < part_count
                    && (i < for_with_handle_limit || {
                        should_exit = false;
                        false
                    })
                {
                    let part_end = *vector_i32::__Cr_at_usize_ca7ed(indices, i as usize);
                    let substring = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewProperSubString(
                        Isolate::factory(isolate),
                        subject,
                        part_start as u32,
                        part_end as u32,
                    ));
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        i as u32,
                        Tagged_Object::new_TaggedImpl_1_usize(substring.internal_op_deref_const_6bcd5().base.base),
                        kDefaultMode,
                    );
                    part_start = part_end.wrapping_add(pattern_length);
                    i = i.wrapping_add(1);
                }
            }
            for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
        }
    }
    if limit == 0xFFFFFFFF {
        if JSObject::HasObjectElements(result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject)
        {
            ResultsCache::Enter(
                isolate,
                subject,
                DirectHandle::<Object>::new_T_669::<String_>(pattern),
                elements,
                DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                ResultsCache::STRING_SPLIT_SUBSTRINGS,
            );
        }
    }
    TruncateRegexpIndicesList(isolate);
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn RegExpExec(
    isolate: *mut Isolate,
    regexp_data: DirectHandle<RegExpData>,
    subject: DirectHandle<String_>,
    index: i32,
    result_offsets_vector: *mut i32,
    result_offsets_vector_length: u32,
) -> __Cr_optional_15d95<i32> {
    // Due to the way the JS calls are constructed this must be less than the
    // length of a string, i.e. it is always a Smi.  We check anyway for security.
    let _cmp = CmpLEImpl_i32_i32(0, index);
    rt::check!(_cmp, V8_Fatal, c"0 <= index");
    let _cmp = CmpGEImpl_u32_i32(String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()), index);
    rt::check!(_cmp, V8_Fatal, c"subject->length() >= index");
    StatsCounter::Increment(Counters::regexp_entry_runtime(Isolate::counters(isolate)), 1);
    RegExp::Exec(isolate, regexp_data, subject, index, result_offsets_vector, result_offsets_vector_length)
}

pub unsafe fn ExperimentalOneshotExec(
    isolate: *mut Isolate,
    regexp_data: DirectHandle<RegExpData>,
    subject: DirectHandle<String_>,
    index: i32,
    result_offsets_vector: *mut i32,
    result_offsets_vector_length: u32,
) -> __Cr_optional_15d95<i32> {
    let _cmp = CmpGEImpl_u32_i32(
        result_offsets_vector_length,
        JSRegExp::RegistersForCaptureCount(RegExpData::capture_count(
            regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_offsets_vector_length >= JSRegExp::RegistersForCaptureCount(regexp_data->capture_count())"
    );
    // Due to the way the JS calls are constructed this must be less than the
    // length of a string, i.e. it is always a Smi.  We check anyway for security.
    let _cmp = CmpLEImpl_i32_i32(0, index);
    rt::check!(_cmp, V8_Fatal, c"0 <= index");
    let _cmp = CmpGEImpl_u32_i32(String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()), index);
    rt::check!(_cmp, V8_Fatal, c"subject->length() >= index");
    StatsCounter::Increment(Counters::regexp_entry_runtime(Isolate::counters(isolate)), 1);
    RegExp::ExperimentalOneshotExec(
        isolate,
        regexp_data,
        subject,
        index,
        result_offsets_vector,
        result_offsets_vector_length,
    )
}

pub unsafe fn Runtime_RegExpExec(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RegExpExec(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpExec(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp_data = DirectHandle::<RegExpData>::internal_new_T_674_f08ef(SbxCast_RegExpData_TrustedObject_Handle(
        internal_TrustedCast_T_SourceLocation_390_77a4d::<Object, TrustedObject>(
            args.at::<Object>(0),
            SourceLocation::CurrentIfDebug(),
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    let subject = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let mut index: i32 = 0;
    rt::check!(Object::ToInt32(args.op_index(2), &raw mut index), V8_Fatal, c"Object::ToInt32(args[2], &index)");
    let mut result_offsets_vector_length: u32 = 0;
    rt::check!(
        Object::ToUint32(args.op_index(3), &raw mut result_offsets_vector_length),
        V8_Fatal,
        c"Object::ToUint32(args[3], &result_offsets_vector_length)"
    );
    // This untagged arg must be passed as an implicit arg.
    let result_offsets_vector = IsolateData::regexp_exec_vector_argument(Isolate::isolate_data(isolate)) as *mut i32;
    let mut result =
        RegExpExec(isolate, regexp_data, subject, index, result_offsets_vector, result_offsets_vector_length);
    if !result.__Cr_to_bool_const_b2e93() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(*__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut result)).base,
    )
}

pub unsafe fn Runtime_RegExpGrowRegExpMatchInfo(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RegExpGrowRegExpMatchInfo(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpGrowRegExpMatchInfo(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let match_info = DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(args.at::<RegExpMatchInfo>(0));
    let mut register_count: i32 = 0;
    rt::check!(
        Object::ToInt32(args.op_index(1), &raw mut register_count),
        V8_Fatal,
        c"Object::ToInt32(args[1], &register_count)"
    );
    // We never pass anything besides the global last_match_info.
    let result =
        RegExpMatchInfo::ReserveCaptures(isolate, match_info, JSRegExp::CaptureCountForRegisters(register_count));
    if result.internal_op_deref_const_6bcd5().base.base.op_ne::<1>(match_info.internal_op_deref_const_6bcd5().base.base)
    {
        Context::set_regexp_last_match_info(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            result.internal_op_deref_const_6bcd5(),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_RegExpExperimentalOneshotExec(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RegExpExperimentalOneshotExec(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpExperimentalOneshotExec(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp_data = DirectHandle::<RegExpData>::internal_new_T_674_f08ef(SbxCast_RegExpData_TrustedObject_Handle(
        internal_TrustedCast_T_SourceLocation_390_77a4d::<Object, TrustedObject>(
            args.at::<Object>(0),
            SourceLocation::CurrentIfDebug(),
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    let subject = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let mut index: i32 = 0;
    rt::check!(Object::ToInt32(args.op_index(2), &raw mut index), V8_Fatal, c"Object::ToInt32(args[2], &index)");
    let mut result_offsets_vector_length: u32 = 0;
    rt::check!(
        Object::ToUint32(args.op_index(3), &raw mut result_offsets_vector_length),
        V8_Fatal,
        c"Object::ToUint32(args[3], &result_offsets_vector_length)"
    );
    // This untagged arg must be passed as an implicit arg.
    let result_offsets_vector = IsolateData::regexp_exec_vector_argument(Isolate::isolate_data(isolate)) as *mut i32;
    let mut result = ExperimentalOneshotExec(
        isolate,
        regexp_data,
        subject,
        index,
        result_offsets_vector,
        result_offsets_vector_length,
    );
    if !result.__Cr_to_bool_const_b2e93() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(*__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut result)).base,
    )
}

pub unsafe fn Runtime_RegExpBuildIndices(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RegExpBuildIndices(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpBuildIndices(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp = DirectHandle::<JSRegExp>::internal_new_T_674_f08ef(args.at::<JSRegExp>(0));
    let match_info = DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(args.at::<RegExpMatchInfo>(1));
    Tagged_Object::new_TaggedImpl_1_usize(
        JSRegExpResultIndices::BuildIndices(
            isolate,
            match_info,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<RegExpData>(
                JSRegExp::data(
                    regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ),
                isolate,
            ),
        )
        .internal_op_deref_const_6bcd5()
        .base
        .base,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchInfoBackedMatch_vtable {
    pub GetMatch: unsafe fn(*mut MatchInfoBackedMatch) -> DirectHandle<String_>,
    pub GetPrefix: unsafe fn(*mut MatchInfoBackedMatch) -> DirectHandle<String_>,
    pub GetSuffix: unsafe fn(*mut MatchInfoBackedMatch) -> DirectHandle<String_>,
    pub CaptureCount: unsafe fn(*mut MatchInfoBackedMatch) -> i32,
    pub HasNamedCaptures: unsafe fn(*mut MatchInfoBackedMatch) -> bool,
    pub GetCapture: unsafe fn(*mut MatchInfoBackedMatch, i32, *mut bool) -> MaybeDirectHandle<String_>,
    pub GetNamedCapture:
        unsafe fn(*mut MatchInfoBackedMatch, usize, *mut String__Match_CaptureState) -> MaybeDirectHandle<String_>,
    pub destroy: unsafe fn(*mut MatchInfoBackedMatch),
    pub delete: unsafe fn(*mut MatchInfoBackedMatch),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchInfoBackedMatch {
    pub base: String__Match,
    pub isolate_: *mut Isolate,
    pub subject_: DirectHandle<String_>,
    pub match_info_: DirectHandle<RegExpMatchInfo>,
    pub has_named_captures_: bool,
    pub capture_name_map_: DirectHandle<TrustedFixedArray>,
}

pub static MatchInfoBackedMatch_VTABLE: rt::Const<(rt::VTable<MatchInfoBackedMatch_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatchInfoBackedMatch_vtable {
            GetMatch: MatchInfoBackedMatch::GetMatch,
            GetPrefix: MatchInfoBackedMatch::GetPrefix,
            GetSuffix: MatchInfoBackedMatch::GetSuffix,
            CaptureCount: MatchInfoBackedMatch::CaptureCount,
            HasNamedCaptures: MatchInfoBackedMatch::HasNamedCaptures,
            GetCapture: MatchInfoBackedMatch::GetCapture,
            GetNamedCapture: |p0, p1, p2| unsafe { MatchInfoBackedMatch::GetNamedCapture(p0, rt::same_bytes(p1), p2) },
            destroy: MatchInfoBackedMatch::dtor,
            delete: |p0| unsafe {
                MatchInfoBackedMatch::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl MatchInfoBackedMatch {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String__Match::dtor(this as *mut String__Match); }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        regexp: DirectHandle<JSRegExp>,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String_>,
        match_info: DirectHandle<RegExpMatchInfo>,
    ) -> Self {
        let mut this = Self {
            base: String__Match::new(),
            isolate_: isolate,
            subject_: DirectHandle::<String_>::new(),
            match_info_: match_info,
            has_named_captures_: false,
            capture_name_map_: DirectHandle::<TrustedFixedArray>::new(),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const MatchInfoBackedMatch_VTABLE.0.0.slots as *const rt::Table;
        this.subject_ = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
        if RegExpData::TypeSupportsCaptures(RegExpData::type_tag(
            regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) {
            let re_data = internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                regexp_data,
                SourceLocation::CurrentIfDebug(),
            );
            this.has_named_captures_ =
                IrRegExpData::has_capture_name_map(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            if this.has_named_captures_ {
                this.capture_name_map_ = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<TrustedFixedArray>(
                    IrRegExpData::capture_name_map(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                );
            }
        } else {
            this.has_named_captures_ = false;
        }
        this
    }

    #[inline]
    pub unsafe fn GetMatch(this: *mut Self) -> DirectHandle<String_> {
        DirectHandle::<String_>::internal_new_T_674_f08ef(Utils::GenericCaptureGetter(
            (*this).isolate_,
            (*this).match_info_,
            0,
            std::ptr::null_mut::<bool>(),
        ))
    }

    #[inline]
    pub unsafe fn GetPrefix(this: *mut Self) -> DirectHandle<String_> {
        let match_start =
            RegExpMatchInfo::capture((*this).match_info_.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        Factory::NewSubString_String__DirectHandle(
            Isolate::factory((*this).isolate_),
            (*this).subject_,
            0,
            match_start as u32,
        )
    }

    #[inline]
    pub unsafe fn GetSuffix(this: *mut Self) -> DirectHandle<String_> {
        let match_end =
            RegExpMatchInfo::capture((*this).match_info_.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 1);
        Factory::NewSubString_String__DirectHandle(
            Isolate::factory((*this).isolate_),
            (*this).subject_,
            match_end as u32,
            String_::length((*this).subject_.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        )
    }

    #[inline]
    pub unsafe fn HasNamedCaptures(this: *mut Self) -> bool { (*this).has_named_captures_ }

    #[inline]
    pub unsafe fn CaptureCount(this: *mut Self) -> i32 {
        RegExpMatchInfo::number_of_capture_registers(
            (*this).match_info_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) / 2
    }

    #[inline]
    pub unsafe fn GetCapture(this: *mut Self, i: i32, capture_exists: *mut bool) -> MaybeDirectHandle<String_> {
        let capture_obj = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Utils::GenericCaptureGetter(
            (*this).isolate_,
            (*this).match_info_,
            i,
            capture_exists,
        ));
        if *capture_exists {
            Object::ToString_Object_DirectHandle((*this).isolate_, capture_obj)
        } else {
            MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            )
        }
    }

    #[inline]
    pub unsafe fn GetNamedCapture(
        this: *mut Self,
        name: DirectHandle<String_>,
        state: *mut String__Match_CaptureState,
    ) -> MaybeDirectHandle<String_> {
        let mut capture_index: i32 = 0;
        let mut capture_name_map_index: i32 = 0;
        loop {
            capture_index =
                local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_e6d08(
                    MatchInfoBackedMatch_GetNamedCapture_Lambda { name },
                    (*this).capture_name_map_.internal_op_deref_const_6bcd5(),
                    &raw mut capture_name_map_index,
                );
            if capture_index == -1 {
                *state = String__Match::UNMATCHED;
                return MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
                    FactoryBase::<Factory>::internal_empty_string_2ea47(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                    ),
                );
            }
            if Utils::IsMatchedCapture((*this).match_info_.internal_op_deref_const_6bcd5(), capture_index) {
                let mut capture_value = DirectHandle::<String_>::new();
                if !Object::ToString::<String_>(
                    (*this).isolate_,
                    Utils::GenericCaptureGetter(
                        (*this).isolate_,
                        (*this).match_info_,
                        capture_index,
                        std::ptr::null_mut::<bool>(),
                    ),
                )
                .internal_To_T_const_85_50569(&raw mut capture_value)
                {
                    return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
                }
                *state = String__Match::MATCHED;
                return MaybeDirectHandle::<String_>::new_T_259::<String_>(capture_value);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchInfoBackedMatch_GetNamedCapture_Lambda {
    pub name: DirectHandle<String_>,
}

impl MatchInfoBackedMatch_GetNamedCapture_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, capture_name: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> bool {
        String_::Equals(capture_name.op_arrow(), (*this).name.internal_op_deref_const_6bcd5())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorBackedMatch_vtable {
    pub GetMatch: unsafe fn(*mut VectorBackedMatch) -> DirectHandle<String_>,
    pub GetPrefix: unsafe fn(*mut VectorBackedMatch) -> DirectHandle<String_>,
    pub GetSuffix: unsafe fn(*mut VectorBackedMatch) -> DirectHandle<String_>,
    pub CaptureCount: unsafe fn(*mut VectorBackedMatch) -> i32,
    pub HasNamedCaptures: unsafe fn(*mut VectorBackedMatch) -> bool,
    pub GetCapture: unsafe fn(*mut VectorBackedMatch, i32, *mut bool) -> MaybeDirectHandle<String_>,
    pub GetNamedCapture:
        unsafe fn(*mut VectorBackedMatch, usize, *mut String__Match_CaptureState) -> MaybeDirectHandle<String_>,
    pub destroy: unsafe fn(*mut VectorBackedMatch),
    pub delete: unsafe fn(*mut VectorBackedMatch),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorBackedMatch {
    pub base: String__Match,
    pub isolate_: *mut Isolate,
    pub subject_: DirectHandle<String_>,
    pub match_: DirectHandle<String_>,
    pub match_position_: u32,
    pub captures_: base_Vector_02473<DirectHandle<Object>>,
    pub has_named_captures_: bool,
    pub groups_obj_: DirectHandle<JSReceiver>,
}

pub static VectorBackedMatch_VTABLE: rt::Const<(rt::VTable<VectorBackedMatch_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VectorBackedMatch_vtable {
            GetMatch: VectorBackedMatch::GetMatch,
            GetPrefix: VectorBackedMatch::GetPrefix,
            GetSuffix: VectorBackedMatch::GetSuffix,
            CaptureCount: VectorBackedMatch::CaptureCount,
            HasNamedCaptures: VectorBackedMatch::HasNamedCaptures,
            GetCapture: VectorBackedMatch::GetCapture,
            GetNamedCapture: |p0, p1, p2| unsafe { VectorBackedMatch::GetNamedCapture(p0, rt::same_bytes(p1), p2) },
            destroy: VectorBackedMatch::dtor,
            delete: |p0| unsafe {
                VectorBackedMatch::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl VectorBackedMatch {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String__Match::dtor(this as *mut String__Match); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        subject: DirectHandle<String_>,
        match_: DirectHandle<String_>,
        match_position: u32,
        captures: base_Vector_02473<DirectHandle<Object>>,
        groups_obj: DirectHandle<Object>,
    ) {
        *(this as *mut String__Match) = String__Match::new();
        *(this as *mut *const rt::Table) = &raw const VectorBackedMatch_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).subject_ = DirectHandle::<String_>::new();
        (*this).match_ = match_;
        (*this).match_position_ = match_position;
        (*this).captures_ = captures;
        (*this).groups_obj_ = DirectHandle::<JSReceiver>::new();
        (*this).subject_ = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
        (*this).has_named_captures_ = !IsUndefined(groups_obj.internal_op_deref_const_1a7e3());
        if (*this).has_named_captures_ {
            (*this).groups_obj_ = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                groups_obj,
                SourceLocation::CurrentIfDebug(),
            );
        }
    }

    #[inline]
    pub unsafe fn GetMatch(this: *mut Self) -> DirectHandle<String_> { (*this).match_ }

    #[inline]
    pub unsafe fn GetPrefix(this: *mut Self) -> DirectHandle<String_> {
        // match_position_ and match_ are user-controlled, hence we manually clamp
        // the index here.
        let end = String_::length((*this).subject_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .min((*this).match_position_);
        Factory::NewSubString_String__DirectHandle(Isolate::factory((*this).isolate_), (*this).subject_, 0, end)
    }

    #[inline]
    pub unsafe fn GetSuffix(this: *mut Self) -> DirectHandle<String_> {
        // match_position_ and match_ are user-controlled, hence we manually clamp
        // the index here.
        let start = String_::length((*this).subject_.op_arrow().internal_op_arrow_const_e867b().op_arrow()).min(
            (*this)
                .match_position_
                .wrapping_add(String_::length((*this).match_.op_arrow().internal_op_arrow_const_e867b().op_arrow())),
        );
        Factory::NewSubString_String__DirectHandle(
            Isolate::factory((*this).isolate_),
            (*this).subject_,
            start,
            String_::length((*this).subject_.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        )
    }

    #[inline]
    pub unsafe fn HasNamedCaptures(this: *mut Self) -> bool { (*this).has_named_captures_ }

    #[inline]
    pub unsafe fn CaptureCount(this: *mut Self) -> i32 { (*this).captures_.length() }

    #[inline]
    pub unsafe fn GetCapture(this: *mut Self, i: i32, capture_exists: *mut bool) -> MaybeDirectHandle<String_> {
        let capture_obj = *(*this).captures_.op_index(i as usize);
        if IsUndefined(capture_obj.internal_op_deref_const_1a7e3()) {
            *capture_exists = false;
            return MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            );
        }
        *capture_exists = true;
        Object::ToString_Object_DirectHandle((*this).isolate_, capture_obj)
    }

    #[inline]
    pub unsafe fn GetNamedCapture(
        this: *mut Self,
        name: DirectHandle<String_>,
        state: *mut String__Match_CaptureState,
    ) -> MaybeDirectHandle<String_> {
        // Strings representing integer indices are not valid identifiers (and
        // therefore not valid capture names).
        let mut unused: usize = 0;
        if String_::AsIntegerIndex(name.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw mut unused) {
            *state = String__Match::UNMATCHED;
            return MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            );
        }
        let mut capture_obj = DirectHandle::<Object>::new();
        if !Object::GetProperty_Isolate_ptr(
            (*this).isolate_,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>((*this).groups_obj_),
            DirectHandle::<Name>::new_T_669::<String_>(name),
        )
        .internal_To_T_const_85_50569(&raw mut capture_obj)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        if IsUndefined(capture_obj.internal_op_deref_const_1a7e3()) {
            *state = String__Match::UNMATCHED;
            MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            )
        } else {
            *state = String__Match::MATCHED;
            Object::ToString_Object_DirectHandle((*this).isolate_, capture_obj)
        }
    }
}

/// Create the groups object (see also the RegExp result creation in
/// RegExpBuiltinsAssembler::ConstructNewResultFromMatchInfo).
/// TODO(42203211): We cannot simply pass a std::function here, as the closure
/// may contain direct handles and they cannot be stored off-stack.
pub unsafe fn local_ConstructNamedCaptureGroupsObject_Lambda_void_Isolate_ptr_DirectHandle_TrustedFixedArray_Lamb_506fb(
    isolate: *mut Isolate,
    capture_map: DirectHandle<TrustedFixedArray>,
    f_get_capture: *const SearchRegExpMultiple_1_Lambda,
) -> DirectHandle<JSObject> {
    let groups = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(
        Isolate::factory(isolate),
    ));
    let named_capture_count =
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            capture_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
        )) >> 1;
    for i in 0..named_capture_count {
        let name_ix = i.wrapping_mul(2);
        let index_ix = i.wrapping_mul(2).wrapping_add(1);
        let capture_name = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                TaggedArrayBase_bb52::internal_get_u32_const_83419(
                    capture_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
                    name_ix,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let capture_ix = Smi::ToInt(TaggedArrayBase_bb52::internal_get_u32_const_83419(
            capture_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
            index_ix,
        ));
        let capture_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            SearchRegExpMultiple_1_Lambda::call(f_get_capture, capture_ix),
            isolate,
        );
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(groups),
            DirectHandle::<Name>::new_T_669::<String_>(capture_name),
            DirectHandle::<JSAny>::new_T_669::<JSObject>(groups),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        if LookupIterator::IsFound(it) {
            if !IsUndefined(capture_value.internal_op_deref_const_1a7e3()) {
                rt::check!(
                    Maybe::<bool>::v8_ToChecked_const_dd023(&Object::SetDataProperty(it, capture_value)),
                    V8_Fatal,
                    c"Object::SetDataProperty(&it, capture_value).ToChecked()"
                );
            }
        } else {
            rt::check!(Object::AddDataProperty(it, capture_value, NONE, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError), store_origin::kNamed, enforce_define_semantics::kSet).v8_IsJust_const_90e4f(), V8_Fatal, c"Object::AddDataProperty(&it, capture_value, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
        }
    }
    groups
}

pub unsafe fn local_ConstructNamedCaptureGroupsObject_Lambda_void_Isolate_ptr_DirectHandle_TrustedFixedArray_Lamb_15f8b(
    isolate: *mut Isolate,
    capture_map: DirectHandle<TrustedFixedArray>,
    f_get_capture: *const __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction_Lambda,
) -> DirectHandle<JSObject> {
    let groups = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(
        Isolate::factory(isolate),
    ));
    let named_capture_count =
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            capture_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
        )) >> 1;
    for i in 0..named_capture_count {
        let name_ix = i.wrapping_mul(2);
        let index_ix = i.wrapping_mul(2).wrapping_add(1);
        let capture_name = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                TaggedArrayBase_bb52::internal_get_u32_const_83419(
                    capture_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
                    name_ix,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let capture_ix = Smi::ToInt(TaggedArrayBase_bb52::internal_get_u32_const_83419(
            capture_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
            index_ix,
        ));
        let capture_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction_Lambda::call(f_get_capture, capture_ix),
            isolate,
        );
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(groups),
            DirectHandle::<Name>::new_T_669::<String_>(capture_name),
            DirectHandle::<JSAny>::new_T_669::<JSObject>(groups),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        if LookupIterator::IsFound(it) {
            if !IsUndefined(capture_value.internal_op_deref_const_1a7e3()) {
                rt::check!(
                    Maybe::<bool>::v8_ToChecked_const_dd023(&Object::SetDataProperty(it, capture_value)),
                    V8_Fatal,
                    c"Object::SetDataProperty(&it, capture_value).ToChecked()"
                );
            }
        } else {
            rt::check!(Object::AddDataProperty(it, capture_value, NONE, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError), store_origin::kNamed, enforce_define_semantics::kSet).v8_IsJust_const_90e4f(), V8_Fatal, c"Object::AddDataProperty(&it, capture_value, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
        }
    }
    groups
}

/// Returns a copy of {matches} that shares nothing mutable with it: the array
/// itself, and with named captures also the per-match argument arrays and the
/// groups objects they hold.
///
/// Callers must use this on both sides of the results cache: a replace callback
/// can retain and mutate the groups object it is given, and the cache stores
/// entries by reference. Copying on entry keeps the cached arrays unreachable
/// from any callback, which is what lets the exit side be a plain clone.
pub unsafe fn CopyMatches(
    isolate: *mut Isolate,
    matches: DirectHandle<FixedArray>,
    has_named_captures: bool,
    capture_count: i32,
) -> DirectHandle<FixedArray> {
    let copy = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Factory::CopyFixedArrayWithMap(
        Isolate::factory(isolate),
        matches,
        DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_fixed_array_map_3c2a8(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        allocation_type::kYoung,
    ));
    if !has_named_captures {
        return copy;
    }
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        copy.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    for i in 0..length {
        // Subject slices are encoded as smis; only matches carry captures.
        if !IsJSArray(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            copy.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i,
        )) {
            continue;
        }
        let elements = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                JSObject::elements(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSArray>(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            copy.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow() as *const JSObject,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let new_elements = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Factory::CopyFixedArrayWithMap(
            Isolate::factory(isolate),
            elements,
            DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_fixed_array_map_3c2a8(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            allocation_type::kYoung,
        ));
        // The groups object is appended last, after match, captures, index and
        // subject. GetArgcForReplaceCallable counts the match itself as a capture.
        let groups_index = (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            new_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        )))
        .wrapping_sub(1);
        let groups = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    new_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    groups_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let groups_copy = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::CopyJSObject(
            Isolate::factory(isolate),
            groups,
        ));
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            new_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            groups_index,
            Tagged_Object::new_TaggedImpl_1_usize(groups_copy.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        let new_match = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(new_elements),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            copy.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i,
            Tagged_Object::new_TaggedImpl_1_usize(new_match.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
    }
    copy
}

/// Returns whether the argument arrays in the cached {matches} were created in
/// {native_context}.
pub unsafe fn CachedMatchesBelongTo(
    matches: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    native_context: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
) -> bool {
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        matches.op_arrow() as *const FixedArrayBase,
    ));
    for i in 0..length {
        let match_ = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            matches.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i,
        );
        if !IsJSArray(match_) {
            continue;
        }
        return __Cr_op_eq_T_T_206_2ee73::<NativeContext>(
            &JSReceiver::GetCreationContext(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSArray>(
                    match_,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const JSReceiver,
            ),
            &raw const native_context,
        );
    }
    // Entries are only created when there is at least one match.
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Only called from Runtime_RegExpExecMultiple so it doesn't need to maintain
/// separate last match info.  See comment on that function.
pub unsafe fn SearchRegExpMultiple_0(
    isolate: *mut Isolate,
    subject: DirectHandle<String_>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    last_match_array: DirectHandle<RegExpMatchInfo>,
) -> internal_Tagged_351e1<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject> {
    // Force tier up to native code for global replaces. The global replace is
    // implemented differently for native code and bytecode execution, where the
    // native code expects an array to store all the matches, and the bytecode
    // matches one at a time, so it's easier to tier-up to native code from the
    // start.
    if (*v8_flags.p()).regexp_tier_up.to_bool()
        && RegExpData::type_tag(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == reg_exp_data_type::IRREGEXP
    {
        IrRegExpData::MarkTierUpForNextExec(
            internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                regexp_data,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
        );
        if FlagValues::trace_regexp_tier_up.to_bool() {
            PrintF(
                c"Forcing tier-up of JSRegExp object %p in SearchRegExpMultiple\n".as_ptr(),
                rt::va!(HeapObject::ptr(
                    regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                ) as *mut rt::c_void),
            );
        }
    }
    let capture_count = RegExpData::capture_count(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let subject_length = String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    // has_capture can only be true for IrRegExp.
    let re_data = DirectHandle::<IrRegExpData>::new();
    let has_named_captures = false;
    if subject_length > SearchRegExpMultiple_kMinLengthToCache {
        let mut last_match_cache = internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::new();
        let cached_answer = ResultsCache::Lookup(
            Isolate::heap(isolate),
            subject.internal_op_deref_const_6bcd5(),
            Tagged_Object::new_TaggedImpl_1_usize(
                RegExpData::wrapper(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
            ),
            &raw mut last_match_cache,
            ResultsCache::REGEXP_MULTIPLE_INDICES,
        );
        if IsFixedArray(cached_answer) {
            let cached_answer_array = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                cached_answer,
                SourceLocation::CurrentIfDebug(),
            );
            // An entry from another native context is a miss.
            {
                let capture_registers = JSRegExp::RegistersForCaptureCount(capture_count);
                let mut last_match = unique_ptr_i32_array::new_445(rt::operator_new(rt::array_size::<i32>(
                    capture_registers as usize,
                    0,
                )) as *mut i32);
                let _last_match = rt::guard(&raw mut last_match);
                let raw_last_match = last_match.get();
                for i in 0..capture_registers {
                    *raw_last_match.offset(i as isize) =
                        Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            last_match_cache.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            i as u32,
                        ));
                }
                let cached_fixed_array =
                    DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(cached_answer_array, isolate);
                // The cache FixedArray is a COW-array and we need to return a copy.
                let copied_fixed_array = CopyMatches(isolate, cached_fixed_array, has_named_captures, capture_count);
                RegExp::SetLastMatchInfo(isolate, last_match_array, subject, capture_count, raw_last_match);
                return internal_Tagged_351e1::<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject>::internal_new_T_674_418ab::<FixedArray>(copied_fixed_array.internal_op_deref_const_6bcd5());
            }
        }
    }
    rt::local!(runner, GlobalExecRunner);
    GlobalExecRunner::ctor(
        runner,
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<RegExpData>(
            regexp_data.internal_op_deref_const_6bcd5(),
            isolate,
        ),
        subject,
        isolate,
    );
    let _runner = rt::guard(runner);
    if GlobalExecRunner::HasException(runner) {
        return internal_Tagged_351e1::<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject>::internal_new_T_674_75701::<ExceptionHole>(ReadOnlyRoots::new_Isolate_ptr(isolate).exception());
    }
    let mut builder = FixedArrayBuilder::Lazy(isolate);
    // Position to search from.
    let mut match_start: i32 = -1;
    let mut match_end: i32 = 0;
    let mut first = true;
    // Two smis before and after the match, for very long strings.
    let mut capture_map = DirectHandle::<TrustedFixedArray>::new();
    if has_named_captures {
        capture_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<TrustedFixedArray>(
            IrRegExpData::capture_name_map(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
    }
    loop {
        let current_match = GlobalExecRunner::FetchNext(runner);
        if current_match.is_null() {
            break;
        }
        match_start = *current_match.add(0);
        FixedArrayBuilder::EnsureCapacity(
            &raw mut builder,
            isolate,
            SearchRegExpMultiple_kMaxBuilderEntriesPerRegExpMatch,
        );
        if match_end < match_start {
            ReplacementStringBuilder::AddSubjectSlice_FixedArrayBuilder_ptr(&raw mut builder, match_end, match_start);
        }
        match_end = *current_match.add(1);
        {
            // Avoid accumulating new handles inside loop.
            let _temp_scope = rt::scoped(HandleScope::new(isolate));
            let match_: DirectHandle<String_>;
            if !first {
                match_ = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewProperSubString(
                    Isolate::factory(isolate),
                    subject,
                    match_start as u32,
                    match_end as u32,
                ));
            } else {
                match_ = Factory::NewSubString_String__DirectHandle(
                    Isolate::factory(isolate),
                    subject,
                    match_start as u32,
                    match_end as u32,
                );
                first = false;
            }
            FixedArrayBuilder::Add_Tagged_Object(
                &raw mut builder,
                Tagged_Object::new_TaggedImpl_1_usize(match_.internal_op_deref_const_6bcd5().base.base),
            );
        }
    }
    if GlobalExecRunner::HasException(runner) {
        return internal_Tagged_351e1::<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject>::internal_new_T_674_75701::<ExceptionHole>(ReadOnlyRoots::new_Isolate_ptr(isolate).exception());
    }
    if match_start >= 0 {
        // Finished matching, with at least one match.
        if match_end < subject_length {
            ReplacementStringBuilder::AddSubjectSlice_FixedArrayBuilder_ptr(
                &raw mut builder,
                match_end,
                subject_length,
            );
        }
        RegExp::SetLastMatchInfo(
            isolate,
            last_match_array,
            subject,
            capture_count,
            GlobalExecRunner::LastSuccessfulMatch(runner),
        );
        if subject_length > SearchRegExpMultiple_kMinLengthToCache {
            // Store the last successful match into the array for caching.
            let capture_registers = JSRegExp::RegistersForCaptureCount(capture_count);
            let mut last_match_cache = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    capture_registers as u32,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            let mut last_match = GlobalExecRunner::LastSuccessfulMatch(runner);
            for i in 0..capture_registers {
                TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    last_match_cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Smi::FromInt(*last_match.offset(i as isize)),
                );
            }
            let result_fixed_array = FixedArray::RightTrimOrEmpty_DirectHandle(
                isolate,
                FixedArrayBuilder::array(&raw mut builder),
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBuilder::length(
                    &raw mut builder,
                )),
            );
            // Cache the result and copy the FixedArray into a COW array. The copy
            // must be deep, or the entry would share its groups objects with the
            // array returned below.
            let copied_fixed_array = CopyMatches(isolate, result_fixed_array, has_named_captures, capture_count);
            ResultsCache::Enter(
                isolate,
                subject,
                DirectHandle::<Object>::new_T_669::<RegExpDataWrapper>(
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<RegExpDataWrapper>(
                        RegExpData::wrapper(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    ),
                ),
                copied_fixed_array,
                last_match_cache,
                ResultsCache::REGEXP_MULTIPLE_INDICES,
            );
        }
        internal_Tagged_351e1::<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject>::internal_new_T_674_418ab::<
            FixedArray,
        >(FixedArrayBuilder::array(&raw mut builder).internal_op_deref_const_6bcd5())
    } else {
        // No matches at all.
        internal_Tagged_351e1::<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject>::internal_new_T_674_75701::<Null>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value(),
        )
    }
}

pub unsafe fn SearchRegExpMultiple_1(
    isolate: *mut Isolate,
    subject: DirectHandle<String_>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    last_match_array: DirectHandle<RegExpMatchInfo>,
) -> internal_Tagged_351e1<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject> {
    // Force tier up to native code for global replaces. The global replace is
    // implemented differently for native code and bytecode execution, where the
    // native code expects an array to store all the matches, and the bytecode
    // matches one at a time, so it's easier to tier-up to native code from the
    // start.
    if (*v8_flags.p()).regexp_tier_up.to_bool()
        && RegExpData::type_tag(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == reg_exp_data_type::IRREGEXP
    {
        IrRegExpData::MarkTierUpForNextExec(
            internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                regexp_data,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
        );
        if FlagValues::trace_regexp_tier_up.to_bool() {
            PrintF(
                c"Forcing tier-up of JSRegExp object %p in SearchRegExpMultiple\n".as_ptr(),
                rt::va!(HeapObject::ptr(
                    regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                ) as *mut rt::c_void),
            );
        }
    }
    let capture_count = RegExpData::capture_count(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let subject_length = String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    // has_capture can only be true for IrRegExp.
    let re_data = internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
        regexp_data,
        SourceLocation::CurrentIfDebug(),
    );
    let has_named_captures =
        IrRegExpData::has_capture_name_map(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if subject_length > SearchRegExpMultiple_kMinLengthToCache {
        let mut last_match_cache = internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::new();
        let cached_answer = ResultsCache::Lookup(
            Isolate::heap(isolate),
            subject.internal_op_deref_const_6bcd5(),
            Tagged_Object::new_TaggedImpl_1_usize(
                RegExpData::wrapper(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
            ),
            &raw mut last_match_cache,
            ResultsCache::REGEXP_MULTIPLE_INDICES,
        );
        if IsFixedArray(cached_answer) {
            let cached_answer_array = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                cached_answer,
                SourceLocation::CurrentIfDebug(),
            );
            // An entry from another native context is a miss.
            if CachedMatchesBelongTo(cached_answer_array, Isolate::raw_native_context(isolate)) {
                let capture_registers = JSRegExp::RegistersForCaptureCount(capture_count);
                let mut last_match = unique_ptr_i32_array::new_445(rt::operator_new(rt::array_size::<i32>(
                    capture_registers as usize,
                    0,
                )) as *mut i32);
                let _last_match = rt::guard(&raw mut last_match);
                let raw_last_match = last_match.get();
                for i in 0..capture_registers {
                    *raw_last_match.offset(i as isize) =
                        Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            last_match_cache.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            i as u32,
                        ));
                }
                let cached_fixed_array =
                    DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(cached_answer_array, isolate);
                // The cache FixedArray is a COW-array and we need to return a copy.
                let copied_fixed_array = CopyMatches(isolate, cached_fixed_array, has_named_captures, capture_count);
                RegExp::SetLastMatchInfo(isolate, last_match_array, subject, capture_count, raw_last_match);
                return internal_Tagged_351e1::<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject>::internal_new_T_674_418ab::<FixedArray>(copied_fixed_array.internal_op_deref_const_6bcd5());
            }
        }
    }
    rt::local!(runner, GlobalExecRunner);
    GlobalExecRunner::ctor(
        runner,
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<RegExpData>(
            regexp_data.internal_op_deref_const_6bcd5(),
            isolate,
        ),
        subject,
        isolate,
    );
    let _runner = rt::guard(runner);
    if GlobalExecRunner::HasException(runner) {
        return internal_Tagged_351e1::<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject>::internal_new_T_674_75701::<ExceptionHole>(ReadOnlyRoots::new_Isolate_ptr(isolate).exception());
    }
    let mut builder = FixedArrayBuilder::Lazy(isolate);
    // Position to search from.
    let mut match_start: i32 = -1;
    let mut match_end: i32 = 0;
    let mut first = true;
    // Two smis before and after the match, for very long strings.
    let mut capture_map = DirectHandle::<TrustedFixedArray>::new();
    if has_named_captures {
        capture_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<TrustedFixedArray>(
            IrRegExpData::capture_name_map(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
    }
    loop {
        let current_match = GlobalExecRunner::FetchNext(runner);
        if current_match.is_null() {
            break;
        }
        match_start = *current_match.add(0);
        FixedArrayBuilder::EnsureCapacity(
            &raw mut builder,
            isolate,
            SearchRegExpMultiple_kMaxBuilderEntriesPerRegExpMatch,
        );
        if match_end < match_start {
            ReplacementStringBuilder::AddSubjectSlice_FixedArrayBuilder_ptr(&raw mut builder, match_end, match_start);
        }
        match_end = *current_match.add(1);
        {
            // Avoid accumulating new handles inside loop.
            let _temp_scope = rt::scoped(HandleScope::new(isolate));
            let match_: DirectHandle<String_>;
            if !first {
                match_ = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewProperSubString(
                    Isolate::factory(isolate),
                    subject,
                    match_start as u32,
                    match_end as u32,
                ));
            } else {
                match_ = Factory::NewSubString_String__DirectHandle(
                    Isolate::factory(isolate),
                    subject,
                    match_start as u32,
                    match_end as u32,
                );
                first = false;
            }
            // Arguments array to replace function is match, captures, index and
            // subject. If the RegExp contains named captures, they are also passed
            // as the last argument. GetArgcForReplaceCallable counts the match
            // itself as a capture, and cannot overflow here because kMaxCaptures
            // is well below Code::kMaxArguments.
            let argc = GetArgcForReplaceCallable(capture_count.wrapping_add(1) as u32, has_named_captures);
            let elements = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    argc,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            let mut cursor: i32 = 0;
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                cursor as u32,
                Tagged_Object::new_TaggedImpl_1_usize(match_.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            cursor = cursor.wrapping_add(1);
            let mut i: i32 = 1;
            while i <= capture_count {
                let start = *current_match.offset(i.wrapping_mul(2) as isize);
                if start >= 0 {
                    let end = *current_match.offset(i.wrapping_mul(2).wrapping_add(1) as isize);
                    let substring = Factory::NewSubString_String__DirectHandle(
                        Isolate::factory(isolate),
                        subject,
                        start as u32,
                        end as u32,
                    );
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        cursor as u32,
                        Tagged_Object::new_TaggedImpl_1_usize(substring.internal_op_deref_const_6bcd5().base.base),
                        kDefaultMode,
                    );
                    cursor = cursor.wrapping_add(1);
                } else {
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        cursor as u32,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                        ),
                        kDefaultMode,
                    );
                    cursor = cursor.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                cursor as u32,
                Smi::FromInt(match_start),
            );
            cursor = cursor.wrapping_add(1);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                cursor as u32,
                Tagged_Object::new_TaggedImpl_1_usize(subject.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            cursor = cursor.wrapping_add(1);
            if has_named_captures {
                let groups = local_ConstructNamedCaptureGroupsObject_Lambda_void_Isolate_ptr_DirectHandle_TrustedFixedArray_Lamb_506fb(isolate, capture_map, &SearchRegExpMultiple_1_Lambda { elements });
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    cursor as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(groups.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
                cursor = cursor.wrapping_add(1);
            }
            FixedArrayBuilder::Add_Tagged_Object(
                &raw mut builder,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewJSArrayWithElements(
                        Isolate::factory(isolate),
                        DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(elements),
                        TERMINAL_FAST_ELEMENTS_KIND,
                        allocation_type::kYoung,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
            );
        }
    }
    if GlobalExecRunner::HasException(runner) {
        return internal_Tagged_351e1::<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject>::internal_new_T_674_75701::<ExceptionHole>(ReadOnlyRoots::new_Isolate_ptr(isolate).exception());
    }
    if match_start >= 0 {
        // Finished matching, with at least one match.
        if match_end < subject_length {
            ReplacementStringBuilder::AddSubjectSlice_FixedArrayBuilder_ptr(
                &raw mut builder,
                match_end,
                subject_length,
            );
        }
        RegExp::SetLastMatchInfo(
            isolate,
            last_match_array,
            subject,
            capture_count,
            GlobalExecRunner::LastSuccessfulMatch(runner),
        );
        if subject_length > SearchRegExpMultiple_kMinLengthToCache {
            // Store the last successful match into the array for caching.
            let capture_registers = JSRegExp::RegistersForCaptureCount(capture_count);
            let mut last_match_cache = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    capture_registers as u32,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            let mut last_match = GlobalExecRunner::LastSuccessfulMatch(runner);
            for i in 0..capture_registers {
                TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    last_match_cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Smi::FromInt(*last_match.offset(i as isize)),
                );
            }
            let result_fixed_array = FixedArray::RightTrimOrEmpty_DirectHandle(
                isolate,
                FixedArrayBuilder::array(&raw mut builder),
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBuilder::length(
                    &raw mut builder,
                )),
            );
            // Cache the result and copy the FixedArray into a COW array. The copy
            // must be deep, or the entry would share its groups objects with the
            // array returned below.
            let copied_fixed_array = CopyMatches(isolate, result_fixed_array, has_named_captures, capture_count);
            ResultsCache::Enter(
                isolate,
                subject,
                DirectHandle::<Object>::new_T_669::<RegExpDataWrapper>(
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<RegExpDataWrapper>(
                        RegExpData::wrapper(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    ),
                ),
                copied_fixed_array,
                last_match_cache,
                ResultsCache::REGEXP_MULTIPLE_INDICES,
            );
        }
        internal_Tagged_351e1::<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject>::internal_new_T_674_418ab::<
            FixedArray,
        >(FixedArrayBuilder::array(&raw mut builder).internal_op_deref_const_6bcd5())
    } else {
        // No matches at all.
        internal_Tagged_351e1::<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject>::internal_new_T_674_75701::<Null>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value(),
        )
    }
}

pub const SearchRegExpMultiple_kMinLengthToCache: i32 = 0x1000;

/// Two smis before and after the match, for very long strings.
pub const SearchRegExpMultiple_kMaxBuilderEntriesPerRegExpMatch: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchRegExpMultiple_1_Lambda {
    pub elements: DirectHandle<FixedArray>,
}

impl SearchRegExpMultiple_1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ix: i32) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            (*this).elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase_FixedArray_Object,
            ix as u32,
        )
    }
}

/// Legacy implementation of RegExp.prototype[Symbol.replace] which
/// doesn't properly call the underlying exec method.
pub unsafe fn RegExpReplace(
    isolate: *mut Isolate,
    regexp: DirectHandle<JSRegExp>,
    string: DirectHandle<String_>,
    mut replace: DirectHandle<String_>,
) -> MaybeDirectHandle<String_> {
    // Functional fast-paths are dispatched directly by replace builtin.
    let factory = Isolate::factory(isolate);
    let flags = JSRegExp::flags(regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow()).to_u32() as i32;
    let global = (flags as u32 & JSRegExp::kGlobal) != 0;
    let sticky = (flags as u32 & JSRegExp::kSticky) != 0;
    replace = String_::Flatten_String__DirectHandle(isolate, replace, allocation_type::kYoung);
    let last_match_info =
        DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate));
    let data = DirectHandle::<RegExpData>::internal_new_T_Isolate_ptr_439a9(
        JSRegExp::data(
            regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ),
        isolate,
    );
    if !global {
        // Non-global regexp search, string replace.

        let mut last_index: u32 = 0;
        if sticky {
            let mut last_index_obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                JSRegExp::last_index(regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            if !Object::ToLength(isolate, last_index_obj).internal_To_T_const_85_50569(&raw mut last_index_obj) {
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            last_index = PositiveNumberToUint32(last_index_obj.internal_op_deref_const_1a7e3());
        }
        let mut match_indices_obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base),
            isolate,
        );
        // A lastIndex exceeding the string length always returns null (signalling
        // failure) in RegExpBuiltinExec, thus we can skip the call.
        if last_index <= String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            if !RegExp::Exec_Single(isolate, regexp, string, last_index as i32, last_match_info)
                .internal_To_T_const_289_0bbc7(&raw mut match_indices_obj)
            {
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
        }
        if IsNull(match_indices_obj.internal_op_deref_const_1a7e3()) {
            if sticky {
                JSRegExp::set_last_index(
                    regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                    SKIP_WRITE_BARRIER,
                );
            }
            return MaybeDirectHandle::<String_>::new_T_259::<String_>(string);
        }
        let match_indices = internal_Cast_T_SourceLocation_520_cef79::<Object, RegExpMatchInfo>(
            match_indices_obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_index =
            RegExpMatchInfo::capture(match_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        let end_index =
            RegExpMatchInfo::capture(match_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 1);
        if sticky {
            JSRegExp::set_last_index(
                regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(end_index).base),
                SKIP_WRITE_BARRIER,
            );
        }
        rt::local!(builder, IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(builder, isolate);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            Factory::NewSubString_String__DirectHandle(factory, string, 0, start_index as u32),
        );
        if String_::length(replace.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > 0 {
            let mut m = MatchInfoBackedMatch::new(isolate, regexp, data, string, match_indices);
            let mut replacement = DirectHandle::<String_>::new();
            if !String_::GetSubstitution(isolate, &raw mut m as *mut String__Match, replace, 0)
                .internal_To_T_const_289_0bbc7(&raw mut replacement)
            {
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, replacement);
        }
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            Factory::NewSubString_String__DirectHandle(
                factory,
                string,
                end_index as u32,
                String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            ),
        );
        IncrementalStringBuilder::Finish(builder, kThrowOnError)
    } else {
        // Global regexp search, string replace.
        if Utils::SetLastIndex(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSRegExp>(regexp), 0).IsEmpty() {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // Force tier up to native code for global replaces. The global replace is
        // implemented differently for native code and bytecode execution, where the
        // native code expects an array to store all the matches, and the bytecode
        // matches one at a time, so it's easier to tier-up to native code from the
        // start.
        if (*v8_flags.p()).regexp_tier_up.to_bool()
            && RegExpData::type_tag(data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == reg_exp_data_type::IRREGEXP
        {
            IrRegExpData::MarkTierUpForNextExec(
                internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                    data,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            );
            if FlagValues::trace_regexp_tier_up.to_bool() {
                PrintF(
                    c"Forcing tier-up of JSRegExp object %p in RegExpReplace\n".as_ptr(),
                    rt::va!(HeapObject::ptr(
                        regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                    ) as *mut rt::c_void),
                );
            }
        }
        if String_::length(replace.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
            if String_::IsOneByteRepresentation(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                let result = StringReplaceGlobalRegExpWithEmptyString_SeqOneByteString(
                    isolate,
                    string,
                    regexp,
                    data,
                    last_match_info,
                );
                return MaybeDirectHandle::<String_>::new_T_259::<String_>(
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<ExceptionHole, String_>, String_>(
                            result,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    ),
                );
            } else {
                let result = StringReplaceGlobalRegExpWithEmptyString_SeqTwoByteString(
                    isolate,
                    string,
                    regexp,
                    data,
                    last_match_info,
                );
                return MaybeDirectHandle::<String_>::new_T_259::<String_>(
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<ExceptionHole, String_>, String_>(
                            result,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    ),
                );
            }
        }
        let result = StringReplaceGlobalRegExpWithString(isolate, string, regexp, data, replace, last_match_info);
        if IsExceptionHole_Tagged_HeapObject(result.base) {
            MaybeDirectHandle::<String_>::new()
        } else {
            MaybeDirectHandle::<String_>::new_T_259::<String_>(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                    internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<ExceptionHole, String_>, String_>(
                        result,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            )
        }
    }
}

/// This is only called for StringReplaceGlobalRegExpWithFunction.
pub unsafe fn Runtime_RegExpExecMultiple(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // This is only called for StringReplaceGlobalRegExpWithFunction.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RegExpExecMultiple(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpExecMultiple(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handles = rt::scoped(HandleScope::new(isolate));
    let regexp = DirectHandle::<JSRegExp>::internal_new_T_674_f08ef(args.at::<JSRegExp>(0));
    let mut subject = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let last_match_info = DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(args.at::<RegExpMatchInfo>(2));
    let regexp_data = DirectHandle::<RegExpData>::internal_new_T_Isolate_ptr_439a9(
        JSRegExp::data(
            regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ),
        isolate,
    );
    subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
    rt::check!(
        !base_op_and_T_T_26ac5(
            JSRegExp::flags(regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            JSRegExp::kGlobal
        )
        .base_op_lnot_const_bdfd3(),
        V8_Fatal,
        c"regexp->flags() & JSRegExp::kGlobal"
    );
    let result: internal_Tagged_351e1<Union_ExceptionHole_Null_FixedArray, Tagged_HeapObject> =
        if RegExpData::capture_count(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
            SearchRegExpMultiple_0(isolate, subject, regexp, regexp_data, last_match_info)
        } else {
            SearchRegExpMultiple_1(isolate, subject, regexp, regexp_data, last_match_info)
        };
    Tagged_Object::new_TaggedImpl_1_usize(result.base.base)
}

pub unsafe fn Runtime_StringReplaceNonGlobalRegExpWithFunction(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let subject = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let regexp = DirectHandle::<JSRegExp>::internal_new_T_674_f08ef(args.at::<JSRegExp>(1));
    let replace_obj = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(2));
    let factory = Isolate::factory(isolate);
    let last_match_info =
        DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate));
    let data = DirectHandle::<RegExpData>::internal_new_T_Isolate_ptr_439a9(
        JSRegExp::data(
            regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ),
        isolate,
    );
    let flags = JSRegExp::flags(regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow()).to_u32() as i32;
    // TODO(jgruber): This should be an easy port to CSA with massive payback.

    let sticky = (flags as u32 & JSRegExp::kSticky) != 0;
    let mut last_index: u32 = 0;
    if sticky {
        let mut last_index_obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            JSRegExp::last_index(regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let isolate_2 = isolate;
        if !Object::ToLength(isolate, last_index_obj).internal_To_T_const_85_50569(&raw mut last_index_obj) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        last_index = PositiveNumberToUint32(last_index_obj.internal_op_deref_const_1a7e3());
    }
    let mut match_indices_obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base),
        isolate,
    );
    // A lastIndex exceeding the string length always returns null (signalling
    // failure) in RegExpBuiltinExec, thus we can skip the call.
    if last_index <= String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        let isolate_3 = isolate;
        if !RegExp::Exec_Single(isolate, regexp, subject, last_index as i32, last_match_info)
            .internal_To_T_const_289_0bbc7(&raw mut match_indices_obj)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
    }
    if IsNull(match_indices_obj.internal_op_deref_const_1a7e3()) {
        if sticky {
            JSRegExp::set_last_index(
                regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                SKIP_WRITE_BARRIER,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(subject.internal_op_deref_const_6bcd5().base.base);
    }
    let match_indices = internal_Cast_T_SourceLocation_520_cef79::<Object, RegExpMatchInfo>(
        match_indices_obj,
        SourceLocation::CurrentIfDebug(),
    );
    let index = RegExpMatchInfo::capture(match_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
    let end_of_match = RegExpMatchInfo::capture(match_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 1);
    if sticky {
        JSRegExp::set_last_index(
            regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(end_of_match).base),
            SKIP_WRITE_BARRIER,
        );
    }
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString_DirectHandle_String_(
        builder,
        Factory::NewSubString_String__DirectHandle(factory, subject, 0, index as u32),
    );
    // Compute the parameter list consisting of the match, captures, index,
    // and subject for the replace function invocation. If the RegExp contains
    // named captures, they are also passed as the last argument.

    // The number of captures plus one for the match.
    let m = RegExpMatchInfo::number_of_capture_registers(
        match_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    ) / 2;
    let mut has_named_captures = false;
    let mut capture_map = DirectHandle::<TrustedFixedArray>::new();
    if m > 1 {
        let re_data = SbxCast_IrRegExpData_3298(data, SourceLocation::CurrentIfDebug());
        if IrRegExpData::has_capture_name_map(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            has_named_captures = true;
            capture_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<TrustedFixedArray>(
                IrRegExpData::capture_name_map(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
        }
    }
    let argc = GetArgcForReplaceCallable(m as u32, has_named_captures);
    if argc == u32::MAX {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate_4), message_template::kTooManyArguments)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::local!(arguments, DirectHandleVector<Object>);
    DirectHandleVector::<Object>::ctor_Isolate_ptr(arguments, isolate, argc as usize);
    let _arguments = rt::guard(arguments);
    let mut cursor: i32 = 0;
    for j in 0..m {
        let mut ok = false;
        let capture = DirectHandle::<String_>::internal_new_T_674_f08ef(Utils::GenericCaptureGetter(
            isolate,
            match_indices,
            j,
            &raw mut ok,
        ));
        if ok {
            *DirectHandleVector::<Object>::op_index(arguments, cursor as usize) =
                DirectHandle::<Object>::new_T_669::<String_>(capture);
            cursor = cursor.wrapping_add(1);
        } else {
            *DirectHandleVector::<Object>::op_index(arguments, cursor as usize) =
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                );
            cursor = cursor.wrapping_add(1);
        }
    }
    *DirectHandleVector::<Object>::op_index(arguments, cursor as usize) =
        DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(index), isolate));
    cursor = cursor.wrapping_add(1);
    *DirectHandleVector::<Object>::op_index(arguments, cursor as usize) =
        DirectHandle::<Object>::new_T_669::<String_>(subject);
    cursor = cursor.wrapping_add(1);
    if has_named_captures {
        *DirectHandleVector::<Object>::op_index(arguments, cursor as usize) = DirectHandle::<Object>::new_T_669::<
            JSObject,
        >(
            local_ConstructNamedCaptureGroupsObject_Lambda_void_Isolate_ptr_DirectHandle_TrustedFixedArray_Lamb_15f8b(
                isolate,
                capture_map,
                &__RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction_Lambda { arguments },
            ),
        );
        cursor = cursor.wrapping_add(1);
    }
    let mut replacement_obj = DirectHandle::<Object>::new();
    let isolate_5 = isolate;
    if !Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSReceiver>(replace_obj),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
        ),
        VectorOf_DirectHandleVector_Object_ref(arguments).to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    )
    .internal_To_T_const_85_50569(&raw mut replacement_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    let mut replacement = DirectHandle::<String_>::new();
    let isolate_6 = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, replacement_obj)
        .internal_To_T_const_289_0bbc7(&raw mut replacement)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
        );
    }
    IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, replacement);
    IncrementalStringBuilder::AppendString_DirectHandle_String_(
        builder,
        Factory::NewSubString_String__DirectHandle(
            factory,
            subject,
            end_of_match as u32,
            String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        ),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_7 = isolate;
    if !IncrementalStringBuilder::Finish(builder, kThrowOnError).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction_Lambda {
    pub arguments: *mut DirectHandleVector<Object>,
}

impl __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ix: i32) -> Tagged_Object {
        (*DirectHandleVector::<Object>::op_index((*this).arguments, ix as usize)).internal_op_deref_const_1a7e3()
    }
}

pub unsafe fn ToUint32(
    isolate: *mut Isolate,
    object: DirectHandle<Object>,
    out: *mut u32,
) -> MaybeDirectHandle<Object> {
    if IsUndefined(object.internal_op_deref_const_1a7e3()) {
        *out = kMaxUInt32;
        return MaybeDirectHandle::<Object>::new_T_259::<Object>(object);
    }
    let mut number = DirectHandle::<Object>::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, object).internal_To_T_const_289_76f8d::<Object>(&raw mut number) {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    *out = NumberToUint32(number.internal_op_deref_const_1a7e3());
    MaybeDirectHandle::<Object>::new_T_259::<Object>(object)
}

pub unsafe fn NewJSArrayWithElements(
    isolate: *mut Isolate,
    elems: DirectHandle<FixedArray>,
    num_elems: i32,
) -> DirectHandle<JSArray> {
    DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArrayWithElements(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(FixedArray::RightTrimOrEmpty_DirectHandle(
            isolate,
            elems,
            num_elems as u32,
        )),
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ))
}

/// Slow path for:
/// https://tc39.es/ecma262/#sec-regexp.prototype-@@split
/// RegExp.prototype [ @@split ] ( string, limit )
pub unsafe fn Runtime_RegExpSplit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Slow path for:
    // https://tc39.es/ecma262/#sec-regexp.prototype-@@split
    // RegExp.prototype [ @@split ] ( string, limit )
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RegExpSplit(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpSplit(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let recv = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let string = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let limit_obj = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let factory = Isolate::factory(isolate);
    let regexp_fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::regexp_function(isolate));
    let mut ctor = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Object::SpeciesConstructor(isolate, recv, regexp_fun).internal_To_T_const_289_0bbc7(&raw mut ctor) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    if !ctor.is_identical_to_711::<JSFunction>(regexp_fun) {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpCustomSpecies);
    }
    let mut flags_obj = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        recv,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_flags_string_815e3(factory as *mut FactoryBase<Factory>),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut flags_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut flags = DirectHandle::<String_>::new();
    let isolate_4 = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, flags_obj).internal_To_T_const_289_0bbc7(&raw mut flags) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    let u_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
            factory as *mut FactoryBase<Factory>,
            b'u' as u16,
        ),
    );
    let v_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
            factory as *mut FactoryBase<Factory>,
            b'v' as u16,
        ),
    );
    let unicode = String_::IndexOf(isolate, flags, u_str, 0) >= 0 || String_::IndexOf(isolate, flags, v_str, 0) >= 0;
    let y_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
            factory as *mut FactoryBase<Factory>,
            b'y' as u16,
        ),
    );
    let sticky = String_::IndexOf(isolate, flags, y_str, 0) >= 0;
    let mut new_flags = flags;
    if !sticky {
        let isolate_5 = isolate;
        if !FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(factory as *mut FactoryBase<Factory>, flags, y_str, allocation_type::kYoung).internal_To_T_const_289_0bbc7(&raw mut new_flags) {
            return Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base);
        }
    }
    let mut ctor_args = array_DirectHandle_Object_2 {
        __elems_: [
            DirectHandle::<Object>::new_T_669::<JSReceiver>(recv),
            DirectHandle::<Object>::new_T_669::<String_>(new_flags),
        ],
    };
    let mut splitter_obj = DirectHandle::<Object>::new();
    let isolate_6 = isolate;
    if !Execution::New(
        isolate,
        ctor,
        base_VectorOf_T_256_72a91::<2>(&raw mut ctor_args).to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    )
    .internal_To_T_const_289_76f8d::<Object>(&raw mut splitter_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
        );
    }
    let splitter =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(splitter_obj, SourceLocation::CurrentIfDebug());
    if IsJSRegExp_Tagged_HeapObject(splitter.internal_op_deref_const_6bcd5().base) {
        let splitter_flags = JSRegExp::flags(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSRegExp>(
                splitter.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        let splitter_sticky = base_op_and_T_T_26ac5(splitter_flags, JSRegExp::kSticky).to_u32() != 0;
        let splitter_unicode =
            base_op_and_T_T_4be21(splitter_flags, op_or(JSRegExp::kUnicode, JSRegExp::kUnicodeSets)).to_u32() != 0;
        if !splitter_sticky || splitter_unicode != unicode {
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpMatcherFlagsMismatch);
        }
    } else {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpMatcherFlagsMismatch);
    }
    let mut limit: u32 = 0;
    let isolate_7 = isolate;
    if ToUint32(isolate, limit_obj, &raw mut limit).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
        );
    }
    let length = String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if limit == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewJSArray(factory, 0, TERMINAL_FAST_ELEMENTS_KIND, allocation_type::kYoung)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        );
    }
    if length == 0 {
        let mut result = DirectHandle::<Object>::new();
        let isolate_8 = isolate;
        if !Utils::RegExpExec(
            isolate,
            splitter,
            string,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
            ),
        )
        .internal_To_T_const_289_76f8d::<Object>(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_8).exception().base.base.base,
            );
        }
        if !IsNull(result.internal_op_deref_const_1a7e3()) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewJSArray(factory, 0, TERMINAL_FAST_ELEMENTS_KIND, allocation_type::kYoung)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            );
        }
        let mut elems = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            elems.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(string.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        return Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewJSArrayWithElements(
                factory,
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(elems),
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        );
    }
    let mut elems = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
            factory as *mut FactoryBase<Factory>,
            __RT_impl_Runtime_RegExpSplit_kInitialArraySize as u32,
            allocation_type::kYoung,
        ),
    );
    let mut num_elems: u32 = 0;
    let mut string_index: u32 = 0;
    let mut prev_string_index: u32 = 0;
    while string_index < length {
        let isolate_9 = isolate;
        if Utils::SetLastIndex(isolate, splitter, string_index as usize).IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_9).exception().base.base.base,
            );
        }
        let mut result = DirectHandle::<JSAny>::new();
        let isolate_10 = isolate;
        if !Utils::RegExpExec(
            isolate,
            splitter,
            string,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
            ),
        )
        .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_10).exception().base.base.base,
            );
        }
        if IsNull(result.internal_op_deref_const_8c205().base) {
            string_index =
                Utils::AdvanceStringIndex(string.internal_op_deref_const_6bcd5(), string_index as usize, unicode)
                    as u32;
            continue;
        }
        let mut last_index_obj = DirectHandle::<Object>::new();
        let isolate_11 = isolate;
        if !Utils::GetLastIndex(isolate, splitter).internal_To_T_const_289_0bbc7(&raw mut last_index_obj) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_11).exception().base.base.base,
            );
        }
        let isolate_12 = isolate;
        if !Object::ToLength(isolate, last_index_obj).internal_To_T_const_85_50569(&raw mut last_index_obj) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_12).exception().base.base.base,
            );
        }
        let end = PositiveNumberToUint32(last_index_obj.internal_op_deref_const_1a7e3()).min(length);
        if end == prev_string_index {
            string_index =
                Utils::AdvanceStringIndex(string.internal_op_deref_const_6bcd5(), string_index as usize, unicode)
                    as u32;
            continue;
        }
        let substr = Factory::NewSubString_String__DirectHandle(factory, string, prev_string_index, string_index);
        elems = FixedArray::SetAndGrow_DirectHandle_DirectHandle_Object(
            isolate,
            elems,
            num_elems,
            DirectHandle::<Object>::new_T_669::<String_>(substr),
        );
        num_elems = num_elems.wrapping_add(1);
        if num_elems == limit {
            return Tagged_Object::new_TaggedImpl_1_usize(
                NewJSArrayWithElements(isolate, elems, num_elems as i32).internal_op_deref_const_6bcd5().base.base,
            );
        }
        prev_string_index = end;
        let mut num_captures_obj = DirectHandle::<Object>::new();
        let isolate_13 = isolate;
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            result,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_To_T_const_85_50569(&raw mut num_captures_obj)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_13).exception().base.base.base,
            );
        }
        let isolate_14 = isolate;
        if !Object::ToLength(isolate, num_captures_obj).internal_To_T_const_85_50569(&raw mut num_captures_obj) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_14).exception().base.base.base,
            );
        }
        let num_captures = PositiveNumberToUint32(num_captures_obj.internal_op_deref_const_1a7e3());
        for i in 1..num_captures {
            let mut capture = DirectHandle::<Object>::new();
            let isolate_15 = isolate;
            if !Object::GetElement(isolate, result, i).internal_To_T_const_85_50569(&raw mut capture) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_15).exception().base.base.base,
                );
            }
            elems = FixedArray::SetAndGrow_DirectHandle_DirectHandle_Object(isolate, elems, num_elems, capture);
            num_elems = num_elems.wrapping_add(1);
            if num_elems == limit {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    NewJSArrayWithElements(isolate, elems, num_elems as i32).internal_op_deref_const_6bcd5().base.base,
                );
            }
        }
        string_index = prev_string_index;
    }
    let substr = Factory::NewSubString_String__DirectHandle(factory, string, prev_string_index, length);
    elems = FixedArray::SetAndGrow_DirectHandle_DirectHandle_Object(
        isolate,
        elems,
        num_elems,
        DirectHandle::<Object>::new_T_669::<String_>(substr),
    );
    num_elems = num_elems.wrapping_add(1);
    Tagged_Object::new_TaggedImpl_1_usize(
        NewJSArrayWithElements(isolate, elems, num_elems as i32).internal_op_deref_const_6bcd5().base.base,
    )
}

pub const __RT_impl_Runtime_RegExpSplit_kInitialArraySize: i32 = 8;

#[inline]
pub unsafe fn IsContainFlagImpl_u8(
    isolate: *mut Isolate,
    flags: base_Vector_d161b<u8>,
    target: *const i8,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> bool {
    let mut search =
        StringSearch::<u8, u8>::internal_new_Isolate_ptr_Vector_const_u8_65b61(isolate, OneByteVector(target));
    StringSearch::<u8, u8>::Search(&raw mut search, flags, 0) >= 0
}

#[inline]
pub unsafe fn IsContainFlagImpl_u16(
    isolate: *mut Isolate,
    flags: base_Vector_d161b<u16>,
    target: *const i8,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> bool {
    let mut search =
        StringSearch::<u8, u16>::internal_new_Isolate_ptr_Vector_const_u8_6f7ab(isolate, OneByteVector(target));
    StringSearch::<u8, u16>::Search(&raw mut search, flags, 0) >= 0
}

#[inline]
pub unsafe fn IsContainFlag(
    isolate: *mut Isolate,
    flags: *mut String__FlatContent,
    target: *const i8,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> bool {
    if String__FlatContent::IsOneByte(flags) {
        IsContainFlagImpl_u8(isolate, String__FlatContent::ToOneByteVector(flags), target, no_gc)
    } else {
        IsContainFlagImpl_u16(isolate, String__FlatContent::ToUC16Vector(flags), target, no_gc)
    }
}

/// Slow path for:
/// https://tc39.es/ecma262/#sec-regexp.prototype-@@replace
/// RegExp.prototype [ @@replace ] ( string, replaceValue )
pub unsafe fn Runtime_RegExpReplaceRT(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Slow path for:
    // https://tc39.es/ecma262/#sec-regexp.prototype-@@replace
    // RegExp.prototype [ @@replace ] ( string, replaceValue )
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RegExpReplaceRT(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpReplaceRT(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let recv = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let mut string = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let replace_obj = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let factory = Isolate::factory(isolate);
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let functional_replace = IsCallable(replace_obj.internal_op_deref_const_1a7e3());
    let mut replace = DirectHandle::<String_>::new();
    if !functional_replace {
        let isolate_2 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, replace_obj).internal_To_T_const_289_0bbc7(&raw mut replace) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
    }
    // Fast-path for unmodified JSRegExps (and non-functional replace).
    if Utils::IsUnmodifiedRegExp(isolate, DirectHandle::<Object>::new_T_669::<JSReceiver>(recv)) {
        // We should never get here with functional replace because unmodified
        // regexp and functional replace should be fully handled in CSA code.
        rt::check!(!functional_replace, V8_Fatal, c"!functional_replace");
        let mut result = DirectHandle::<Object>::new();
        let isolate_3 = isolate;
        if !RegExpReplace(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSRegExp>(recv, SourceLocation::CurrentIfDebug()),
            string,
            replace,
        )
        .internal_To_T_const_289_76f8d::<Object>(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        return result.internal_op_deref_const_1a7e3();
    }
    let length = String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let mut fullUnicode = false;
    let mut flags_obj = DirectHandle::<Object>::new();
    let mut flag_str = DirectHandle::<String_>::new();
    let isolate_4 = isolate;
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        recv,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_flags_string_815e3(factory as *mut FactoryBase<Factory>),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut flags_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    // 7. Let flags be ? ToString(? Get(rx, "flags")).
    // 8. If flags contains "g", let global be true. Otherwise, let global be
    // false.
    let isolate_5 = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, flags_obj).internal_To_T_const_289_0bbc7(&raw mut flag_str) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    flag_str = String_::Flatten_String__DirectHandle(isolate, flag_str, allocation_type::kYoung);
    let global: bool;
    {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut flat_flag = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut flat_flag,
            flag_str.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        global = IsContainFlag(isolate, &raw mut flat_flag, c"g".as_ptr(), no_gc);
        if global {
            // b. If flags contains "u" or flags contains "v", let fullUnicode be
            // true. Otherwise, let fullUnicode be false.
            fullUnicode = IsContainFlag(isolate, &raw mut flat_flag, c"u".as_ptr(), no_gc)
                || IsContainFlag(isolate, &raw mut flat_flag, c"v".as_ptr(), no_gc);
        }
    }
    if global {
        let isolate_6 = isolate;
        if Utils::SetLastIndex(isolate, recv, 0).IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
            );
        }
    }
    rt::local!(results, DirectHandleSmallVector_JSAny_8);
    DirectHandleSmallVector_JSAny_8::ctor::<Isolate, { base_kInlineSize_ff5f3 }>(results, isolate);
    let _results = rt::guard(results);
    loop {
        let mut result = DirectHandle::<JSAny>::new();
        {
            let mut inner_scope = HandleScope::new(isolate);
            let _inner_scope = rt::guard(&raw mut inner_scope);
            let isolate_7 = isolate;
            if !Utils::RegExpExec(
                isolate,
                recv,
                string,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                ),
            )
            .internal_To_T_const_289_0bbc7(&raw mut result)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
                );
            }
            result = HandleScope::CloseAndEscape_JSAny_DirectHandle(&raw mut inner_scope, result);
        }
        if IsNull(result.internal_op_deref_const_8c205().base) {
            break;
        }
        DirectHandleSmallVector_JSAny_8::emplace_back(results, &raw mut result);
        if !global {
            break;
        }
        {
            let _inner_scope_2 = rt::scoped(HandleScope::new(isolate));
            let mut match_obj = DirectHandle::<Object>::new();
            let isolate_8 = isolate;
            if !Object::GetElement(isolate, result, 0).internal_To_T_const_85_50569(&raw mut match_obj) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_8).exception().base.base.base,
                );
            }
            let mut match_ = DirectHandle::<String_>::new();
            let isolate_9 = isolate;
            if !Object::ToString_Object_DirectHandle(isolate, match_obj).internal_To_T_const_289_0bbc7(&raw mut match_)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_9).exception().base.base.base,
                );
            }
            if String_::length(match_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
                let isolate_10 = isolate;
                if Utils::SetAdvancedStringIndex(isolate, recv, string, fullUnicode).IsEmpty() {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_10).exception().base.base.base,
                    );
                }
            }
        }
    }
    // TODO(jgruber): Look into ReplacementStringBuilder instead.
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    let mut next_source_position: u32 = 0;
    let mut begin_1 = DirectHandleSmallVector_JSAny_8::begin(results);
    let end_1 = DirectHandleSmallVector_JSAny_8::end(results);
    while !begin_1.internal_op_eq_T_const_1692_47631(&raw const end_1) {
        {
            let mut result = begin_1.internal_op_deref_const_421d1() as *const DirectHandle<JSAny>;
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let mut captures_length_obj = DirectHandle::<Object>::new();
            let isolate_11 = isolate;
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                *result,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_length_string_e82f3(factory as *mut FactoryBase<Factory>),
                ),
            )
            .internal_To_T_const_85_50569(&raw mut captures_length_obj)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_11).exception().base.base.base,
                );
            }
            let isolate_12 = isolate;
            if !Object::ToLength(isolate, captures_length_obj)
                .internal_To_T_const_85_50569(&raw mut captures_length_obj)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_12).exception().base.base.base,
                );
            }
            let captures_length = PositiveNumberToUint32(captures_length_obj.internal_op_deref_const_1a7e3());
            let mut match_obj = DirectHandle::<Object>::new();
            let isolate_13 = isolate;
            if !Object::GetElement(isolate, *result, 0).internal_To_T_const_85_50569(&raw mut match_obj) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_13).exception().base.base.base,
                );
            }
            let mut match_ = DirectHandle::<String_>::new();
            let isolate_14 = isolate;
            if !Object::ToString_Object_DirectHandle(isolate, match_obj).internal_To_T_const_289_0bbc7(&raw mut match_)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_14).exception().base.base.base,
                );
            }
            let match_length = String_::length(match_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
            let mut position_obj = DirectHandle::<Object>::new();
            let isolate_15 = isolate;
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                *result,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_index_string_841b6(factory as *mut FactoryBase<Factory>),
                ),
            )
            .internal_To_T_const_85_50569(&raw mut position_obj)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_15).exception().base.base.base,
                );
            }
            let isolate_16 = isolate;
            if !Object::ToInteger_Object_DirectHandle(isolate, position_obj)
                .internal_To_T_const_289_76f8d::<Object>(&raw mut position_obj)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_16).exception().base.base.base,
                );
            }
            let position = PositiveNumberToUint32(position_obj.internal_op_deref_const_1a7e3()).min(length);
            // Do not reserve capacity since captures_length is user-controlled.
            rt::local!(captures, DirectHandleSmallVector_Object_8);
            DirectHandleSmallVector_Object_8::ctor::<Isolate, { base_kInlineSize_ff5f3 }>(captures, isolate);
            let _captures = rt::guard(captures);
            DirectHandleSmallVector_Object_8::emplace_back_DirectHandle_String__ref(captures, &raw mut match_);
            for n in 1..captures_length {
                let mut capture = DirectHandle::<Object>::new();
                let isolate_17 = isolate;
                if !Object::GetElement(isolate, *result, n).internal_To_T_const_85_50569(&raw mut capture) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_17).exception().base.base.base,
                    );
                }
                if !IsUndefined(capture.internal_op_deref_const_1a7e3()) {
                    let isolate_18 = isolate;
                    if !Object::ToString_Object_DirectHandle(isolate, capture)
                        .internal_To_T_const_289_76f8d::<Object>(&raw mut capture)
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate_18).exception().base.base.base,
                        );
                    }
                }
                DirectHandleSmallVector_Object_8::emplace_back(captures, &raw mut capture);
            }
            let mut groups_obj = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
            let isolate_19 = isolate;
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                *result,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_groups_string_a853d(factory as *mut FactoryBase<Factory>),
                ),
            )
            .internal_To_T_const_85_50569(&raw mut groups_obj)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_19).exception().base.base.base,
                );
            }
            let has_named_captures = !IsUndefined(groups_obj.internal_op_deref_const_1a7e3());
            let mut replacement = DirectHandle::<String_>::new();
            if functional_replace {
                // The first argument is always match string itself. So min argc value
                // should be 1.
                let argc = GetArgcForReplaceCallable(
                    DirectHandleSmallVector_Object_8::size(captures) as u32,
                    has_named_captures,
                );
                if argc == u32::MAX {
                    let isolate_20 = isolate;
                    return Isolate::Throw(
                        isolate_20,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewRangeError(Isolate::factory(isolate_20), message_template::kTooManyArguments)
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                }
                rt::local!(call_args, DirectHandleVector<Object>);
                DirectHandleVector::<Object>::ctor_Isolate_ptr(call_args, isolate, argc as usize);
                let _call_args = rt::guard(call_args);
                let mut cursor: i32 = 0;
                let mut j: u32 = 0;
                while (j as usize) < DirectHandleSmallVector_Object_8::size(captures) {
                    *DirectHandleVector::<Object>::op_index(call_args, cursor as usize) =
                        *DirectHandleSmallVector_Object_8::op_index(captures, j as usize);
                    cursor = cursor.wrapping_add(1);
                    j = j.wrapping_add(1);
                }
                *DirectHandleVector::<Object>::op_index(call_args, cursor as usize) =
                    DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(position as i32), isolate));
                cursor = cursor.wrapping_add(1);
                *DirectHandleVector::<Object>::op_index(call_args, cursor as usize) =
                    DirectHandle::<Object>::new_T_669::<String_>(string);
                cursor = cursor.wrapping_add(1);
                if has_named_captures {
                    *DirectHandleVector::<Object>::op_index(call_args, cursor as usize) = groups_obj;
                    cursor = cursor.wrapping_add(1);
                }
                let mut replacement_obj = DirectHandle::<Object>::new();
                let isolate_21 = isolate;
                if !Execution::Call(
                    isolate,
                    replace_obj,
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                    ),
                    VectorOf_DirectHandleVector_Object_ref(call_args)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                )
                .internal_To_T_const_85_50569(&raw mut replacement_obj)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_21).exception().base.base.base,
                    );
                }
                let isolate_22 = isolate;
                if !Object::ToString_Object_DirectHandle(isolate, replacement_obj)
                    .internal_To_T_const_289_0bbc7(&raw mut replacement)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_22).exception().base.base.base,
                    );
                }
            } else {
                if !IsUndefined(groups_obj.internal_op_deref_const_1a7e3()) {
                    let isolate_23 = isolate;
                    if !Object::ToObject_Object_DirectHandle(isolate, groups_obj, std::ptr::null::<i8>())
                        .internal_To_T_const_289_76f8d::<Object>(&raw mut groups_obj)
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate_23).exception().base.base.base,
                        );
                    }
                }
                rt::local!(m, VectorBackedMatch);
                VectorBackedMatch::ctor(
                    m,
                    isolate,
                    string,
                    match_,
                    position,
                    base_VectorOf_T_256_3829b::<Object, 8, 64>(captures),
                    groups_obj,
                );
                let isolate_24 = isolate;
                if !String_::GetSubstitution(isolate, m as *mut String__Match, replace, 0)
                    .internal_To_T_const_289_0bbc7(&raw mut replacement)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_24).exception().base.base.base,
                    );
                }
            }
            if position >= next_source_position {
                IncrementalStringBuilder::AppendString_DirectHandle_String_(
                    builder,
                    Factory::NewSubString_String__DirectHandle(factory, string, next_source_position, position),
                );
                IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, replacement);
                next_source_position = position.wrapping_add(match_length as u32);
            }
        }
        WrappedIterator_79cf::internal_op_inc_2ec0d(&raw mut begin_1);
    }
    if next_source_position < length {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            Factory::NewSubString_String__DirectHandle(factory, string, next_source_position, length),
        );
    }
    let mut result_2 = DirectHandle::<String_>::new();
    let isolate_25 = isolate;
    if !IncrementalStringBuilder::Finish(builder, kThrowOnError).internal_To_T_const_289_0bbc7(&raw mut result_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_25).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result_2.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_RegExpInitializeAndCompile(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RegExpInitializeAndCompile(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpInitializeAndCompile(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(pwong): To follow the spec more closely and simplify calling code,
    // this could handle the canonicalization of pattern and flags. See
    // https://tc39.es/ecma262/#sec-regexpinitialize
    let regexp = DirectHandle::<JSRegExp>::internal_new_T_674_f08ef(args.at::<JSRegExp>(0));
    let source = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let flags = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(2));
    let isolate_2 = isolate;
    if JSRegExp::Initialize(isolate, regexp, source, flags).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(regexp.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_RegExpStringFromFlags(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RegExpStringFromFlags(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpStringFromFlags(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSRegExp>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let flags = JSRegExp::StringFromFlags(isolate, JSRegExp::flags(regexp.op_arrow()));
    Tagged_Object::new_TaggedImpl_1_usize(flags.internal_op_deref_const_6bcd5().base.base)
}

#[inline]
pub unsafe fn RegExpMatchGlobalAtom_OneCharPattern_u8_u8(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u8>,
    pattern: u8,
    start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    // We can utilize SIMD to check multiple characters at once.
    // Since the pattern is a single char, we create a mask setting each lane in
    // the vector to the pattern char.
    // Since reductions from a vector to a general purpose register (i.e.
    // ReduceSum in this algorithm) are expensive, we keep a count for each lane
    // in a vector until the count could potentially overflow and only reduce to
    // a general purpose register then. I.e. if SChar is uint8_t, we have a
    // 16xuint8_t vector to count matches, which we reduce to an int every 255
    // blocks.
    let tag = rt::room!(Simd<u8, 16>);
    // We need a wider tag to avoid overflows on lanes when summing up submatches.
    let sum_tag = rt::room!(Simd<u16, 8>);
    // Subtle: the valid variants are {SChar,PChar} in:
    // {uint8_t,uint8_t}, {uc16,uc16}, {uc16,uint8_t}. In the latter case,
    // we cast the uint8_t pattern to uc16 for the comparison.
    let mask = Set_Simd_u8_16_0(tag, pattern);
    let mut matches: i32 = 0;
    let mut submatches = Zero::<u8, 16>(tag);
    let mut last_match_block: *const u8 = std::ptr::null::<u8>();
    let mut last_match_vec = rt::room!(Mask128<u8, 16>);
    let mut block = subject.data().offset(start_index as isize);
    let end = subject.data().offset(subject.length() as isize);
    // ReduceSum is expensive, so we gather matches into a vector. max_count is
    // the maximum number of matches we can count in the vector before it
    // overflows.
    let max_count = u8::MAX as i32;
    while RegExpMatchGlobalAtom_OneCharPattern_u8_u8_stride.wrapping_mul(max_count as usize)
        <= rt::ptr_diff(end, block) as usize
    {
        let mut i: i32 = 0;
        while i < max_count {
            let input = LoadU::<u8, 16>(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = Eq_Vec128_u8_16(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = Sub_Vec128_u8_16(submatches, VecFromMask_T::<u8, 16>(tag, match_));
            if !AllFalse_Simd_u8_16_0(tag, match_) {
                last_match_block = block;
                last_match_vec = match_;
            }
            i = i.wrapping_add(1);
            block = block.add(RegExpMatchGlobalAtom_OneCharPattern_u8_u8_stride);
        }
        // SumsOf2 promotes the sum of 2 consecutive lanes into a wider lane.
        let promoted_submatches = SumsOf2_Vec128_u8_16(submatches);
        // Wider lane sums can be reduces without overflows.
        matches = matches.wrapping_add(ReduceSum_Simd_u16_8_0(sum_tag, promoted_submatches) as i32);
        submatches = Zero::<u8, 16>(tag);
    }
    // For blocks shorter than stride * max_count, lanes in submatches can't
    // overflow.
    while RegExpMatchGlobalAtom_OneCharPattern_u8_u8_stride <= rt::ptr_diff(end, block) as usize {
        let input = LoadU::<u8, 16>(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = Eq_Vec128_u8_16(input, mask);
        submatches = Sub_Vec128_u8_16(submatches, VecFromMask_T::<u8, 16>(tag, match_));
        if !AllFalse_Simd_u8_16_0(tag, match_) {
            last_match_block = block;
            last_match_vec = match_;
        }
        block = block.add(RegExpMatchGlobalAtom_OneCharPattern_u8_u8_stride);
    }
    let promoted_submatches = SumsOf2_Vec128_u8_16(submatches);
    matches = matches.wrapping_add(ReduceSum_Simd_u16_8_0(sum_tag, promoted_submatches) as i32);
    // Handle remaining chars.
    // last_match_block already contains the last match position, so use a special
    // vector with lane 0 set to extract the last_match_index later.
    let scalar_last_match_vec = FirstN_Simd_u8_16_0_Mask128_u8_16(tag, 1);
    while block < end {
        'next: {
            let c = *block;
            if c != pattern {
                break 'next;
            }
            matches = matches.wrapping_add(1);
            last_match_block = block;
            last_match_vec = scalar_last_match_vec;
        }
        block = block.add(1);
    }
    // Store results.
    *number_of_matches = (*number_of_matches).wrapping_add(matches as u32);
    if !last_match_block.is_null() {
        *last_match_index =
            rt::ptr_diff(last_match_block.add(FindKnownLastTrue_Simd_u8_16_0(tag, last_match_vec)), subject.data())
                as i32;
    }
}

#[inline]
pub unsafe fn RegExpMatchGlobalAtom_OneCharPattern_u16_u8(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u16>,
    pattern: u8,
    start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    // We can utilize SIMD to check multiple characters at once.
    // Since the pattern is a single char, we create a mask setting each lane in
    // the vector to the pattern char.
    // Since reductions from a vector to a general purpose register (i.e.
    // ReduceSum in this algorithm) are expensive, we keep a count for each lane
    // in a vector until the count could potentially overflow and only reduce to
    // a general purpose register then. I.e. if SChar is uint8_t, we have a
    // 16xuint8_t vector to count matches, which we reduce to an int every 255
    // blocks.
    let tag = rt::room!(Simd<u16, 8>);
    // We need a wider tag to avoid overflows on lanes when summing up submatches.
    let sum_tag = rt::room!(Simd<u32, 4>);
    // Subtle: the valid variants are {SChar,PChar} in:
    // {uint8_t,uint8_t}, {uc16,uc16}, {uc16,uint8_t}. In the latter case,
    // we cast the uint8_t pattern to uc16 for the comparison.
    let mask = Set_Simd_u16_8_0(tag, pattern as u16);
    let mut matches: i32 = 0;
    let mut submatches = Zero::<u16, 8>(tag);
    let mut last_match_block: *const u16 = std::ptr::null::<u16>();
    let mut last_match_vec = rt::room!(Mask128<u16, 8>);
    let mut block = subject.data().offset(start_index as isize);
    let end = subject.data().offset(subject.length() as isize);
    // ReduceSum is expensive, so we gather matches into a vector. max_count is
    // the maximum number of matches we can count in the vector before it
    // overflows.
    let max_count = u16::MAX as i32;
    while RegExpMatchGlobalAtom_OneCharPattern_stride.wrapping_mul(max_count as usize)
        <= rt::ptr_diff(end, block) as usize
    {
        let mut i: i32 = 0;
        while i < max_count {
            let input = LoadU::<u16, 8>(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = Eq_Vec128_u16_8(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = Sub_Vec128_u16_8(submatches, VecFromMask_T::<u16, 8>(tag, match_));
            if !AllFalse_Simd_u16_8_0(tag, match_) {
                last_match_block = block;
                last_match_vec = match_;
            }
            i = i.wrapping_add(1);
            block = block.add(RegExpMatchGlobalAtom_OneCharPattern_stride);
        }
        // SumsOf2 promotes the sum of 2 consecutive lanes into a wider lane.
        let promoted_submatches = SumsOf2_Vec128_u16_8(submatches);
        // Wider lane sums can be reduces without overflows.
        matches = matches.wrapping_add(ReduceSum_Simd_u32_4_0(sum_tag, promoted_submatches) as i32);
        submatches = Zero::<u16, 8>(tag);
    }
    // For blocks shorter than stride * max_count, lanes in submatches can't
    // overflow.
    while RegExpMatchGlobalAtom_OneCharPattern_stride <= rt::ptr_diff(end, block) as usize {
        let input = LoadU::<u16, 8>(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = Eq_Vec128_u16_8(input, mask);
        submatches = Sub_Vec128_u16_8(submatches, VecFromMask_T::<u16, 8>(tag, match_));
        if !AllFalse_Simd_u16_8_0(tag, match_) {
            last_match_block = block;
            last_match_vec = match_;
        }
        block = block.add(RegExpMatchGlobalAtom_OneCharPattern_stride);
    }
    let promoted_submatches = SumsOf2_Vec128_u16_8(submatches);
    matches = matches.wrapping_add(ReduceSum_Simd_u32_4_0(sum_tag, promoted_submatches) as i32);
    // Handle remaining chars.
    // last_match_block already contains the last match position, so use a special
    // vector with lane 0 set to extract the last_match_index later.
    let scalar_last_match_vec = FirstN_Simd_u16_8_0_Mask128_u16_8(tag, 1);
    while block < end {
        'next: {
            let c = *block;
            if c as i32 != pattern as i32 {
                break 'next;
            }
            matches = matches.wrapping_add(1);
            last_match_block = block;
            last_match_vec = scalar_last_match_vec;
        }
        block = block.add(1);
    }
    // Store results.
    *number_of_matches = (*number_of_matches).wrapping_add(matches as u32);
    if !last_match_block.is_null() {
        *last_match_index =
            rt::ptr_diff(last_match_block.add(FindKnownLastTrue_Simd_u16_8_0(tag, last_match_vec)), subject.data())
                as i32;
    }
}

#[inline]
pub unsafe fn RegExpMatchGlobalAtom_OneCharPattern_u16_u16(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u16>,
    pattern: u16,
    start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    // We can utilize SIMD to check multiple characters at once.
    // Since the pattern is a single char, we create a mask setting each lane in
    // the vector to the pattern char.
    // Since reductions from a vector to a general purpose register (i.e.
    // ReduceSum in this algorithm) are expensive, we keep a count for each lane
    // in a vector until the count could potentially overflow and only reduce to
    // a general purpose register then. I.e. if SChar is uint8_t, we have a
    // 16xuint8_t vector to count matches, which we reduce to an int every 255
    // blocks.
    let tag = rt::room!(Simd<u16, 8>);
    // We need a wider tag to avoid overflows on lanes when summing up submatches.
    let sum_tag = rt::room!(Simd<u32, 4>);
    // Subtle: the valid variants are {SChar,PChar} in:
    // {uint8_t,uint8_t}, {uc16,uc16}, {uc16,uint8_t}. In the latter case,
    // we cast the uint8_t pattern to uc16 for the comparison.
    let mask = Set_Simd_u16_8_0(tag, pattern);
    let mut matches: i32 = 0;
    let mut submatches = Zero::<u16, 8>(tag);
    let mut last_match_block: *const u16 = std::ptr::null::<u16>();
    let mut last_match_vec = rt::room!(Mask128<u16, 8>);
    let mut block = subject.data().offset(start_index as isize);
    let end = subject.data().offset(subject.length() as isize);
    // ReduceSum is expensive, so we gather matches into a vector. max_count is
    // the maximum number of matches we can count in the vector before it
    // overflows.
    let max_count = u16::MAX as i32;
    while RegExpMatchGlobalAtom_OneCharPattern_stride.wrapping_mul(max_count as usize)
        <= rt::ptr_diff(end, block) as usize
    {
        let mut i: i32 = 0;
        while i < max_count {
            let input = LoadU::<u16, 8>(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = Eq_Vec128_u16_8(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = Sub_Vec128_u16_8(submatches, VecFromMask_T::<u16, 8>(tag, match_));
            if !AllFalse_Simd_u16_8_0(tag, match_) {
                last_match_block = block;
                last_match_vec = match_;
            }
            i = i.wrapping_add(1);
            block = block.add(RegExpMatchGlobalAtom_OneCharPattern_stride);
        }
        // SumsOf2 promotes the sum of 2 consecutive lanes into a wider lane.
        let promoted_submatches = SumsOf2_Vec128_u16_8(submatches);
        // Wider lane sums can be reduces without overflows.
        matches = matches.wrapping_add(ReduceSum_Simd_u32_4_0(sum_tag, promoted_submatches) as i32);
        submatches = Zero::<u16, 8>(tag);
    }
    // For blocks shorter than stride * max_count, lanes in submatches can't
    // overflow.
    while RegExpMatchGlobalAtom_OneCharPattern_stride <= rt::ptr_diff(end, block) as usize {
        let input = LoadU::<u16, 8>(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = Eq_Vec128_u16_8(input, mask);
        submatches = Sub_Vec128_u16_8(submatches, VecFromMask_T::<u16, 8>(tag, match_));
        if !AllFalse_Simd_u16_8_0(tag, match_) {
            last_match_block = block;
            last_match_vec = match_;
        }
        block = block.add(RegExpMatchGlobalAtom_OneCharPattern_stride);
    }
    let promoted_submatches = SumsOf2_Vec128_u16_8(submatches);
    matches = matches.wrapping_add(ReduceSum_Simd_u32_4_0(sum_tag, promoted_submatches) as i32);
    // Handle remaining chars.
    // last_match_block already contains the last match position, so use a special
    // vector with lane 0 set to extract the last_match_index later.
    let scalar_last_match_vec = FirstN_Simd_u16_8_0_Mask128_u16_8(tag, 1);
    while block < end {
        'next: {
            let c = *block;
            if c != pattern {
                break 'next;
            }
            matches = matches.wrapping_add(1);
            last_match_block = block;
            last_match_vec = scalar_last_match_vec;
        }
        block = block.add(1);
    }
    // Store results.
    *number_of_matches = (*number_of_matches).wrapping_add(matches as u32);
    if !last_match_block.is_null() {
        *last_match_index =
            rt::ptr_diff(last_match_block.add(FindKnownLastTrue_Simd_u16_8_0(tag, last_match_vec)), subject.data())
                as i32;
    }
}

pub const RegExpMatchGlobalAtom_OneCharPattern_u8_u8_stride: usize = 16;

pub const RegExpMatchGlobalAtom_OneCharPattern_stride: usize = 8;

#[inline]
pub unsafe fn AdvanceStringIndex_u8(subject: base_Vector_d161b<u8>, index: i32, is_unicode: bool) -> i32 {
    // Taken from regexp::Utils::AdvanceStringIndex:

    let subject_length = subject.length();
    if is_unicode && index < subject_length {
        let first = *subject.op_index(index as usize) as u16;
        if first >= 0xD800 && first <= 0xDBFF && index.wrapping_add(1) < subject_length {
            let second = *subject.op_index(index.wrapping_add(1) as usize) as u16;
            if second >= 0xDC00 && second <= 0xDFFF {
                return index.wrapping_add(2);
            }
        }
    }
    index.wrapping_add(1)
}

#[inline]
pub unsafe fn AdvanceStringIndex_u16(subject: base_Vector_d161b<u16>, index: i32, is_unicode: bool) -> i32 {
    // Taken from regexp::Utils::AdvanceStringIndex:

    let subject_length = subject.length();
    if is_unicode && index < subject_length {
        let first = *subject.op_index(index as usize);
        if first >= 0xD800 && first <= 0xDBFF && index.wrapping_add(1) < subject_length {
            let second = *subject.op_index(index.wrapping_add(1) as usize);
            if second >= 0xDC00 && second <= 0xDFFF {
                return index.wrapping_add(2);
            }
        }
    }
    index.wrapping_add(1)
}

#[inline]
pub unsafe fn RegExpMatchGlobalAtom_Generic_u8_u8(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u8>,
    pattern: base_Vector_d161b<u8>,
    is_unicode: bool,
    mut start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    let pattern_length = pattern.length();
    let mut search = StringSearch::<u8, u8>::internal_new_Isolate_ptr_Vector_const_u8_65b61(isolate, pattern);
    let mut found_at_index: i32 = 0;
    loop {
        found_at_index = StringSearch::<u8, u8>::Search(&raw mut search, subject, start_index);
        if found_at_index == -1 {
            return;
        }
        *number_of_matches = (*number_of_matches).wrapping_add(1);
        *last_match_index = found_at_index;
        start_index = if pattern_length > 0 {
            found_at_index.wrapping_add(pattern_length)
        } else {
            AdvanceStringIndex_u8(subject, start_index, is_unicode)
        };
    }
}

#[inline]
pub unsafe fn RegExpMatchGlobalAtom_Generic_u8_u16(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u8>,
    pattern: base_Vector_d161b<u16>,
    is_unicode: bool,
    mut start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    let pattern_length = pattern.length();
    let mut search = StringSearch::<u16, u8>::internal_new_Isolate_ptr_Vector_const_u16_12b32(isolate, pattern);
    let mut found_at_index: i32 = 0;
    loop {
        found_at_index = StringSearch::<u16, u8>::Search(&raw mut search, subject, start_index);
        if found_at_index == -1 {
            return;
        }
        *number_of_matches = (*number_of_matches).wrapping_add(1);
        *last_match_index = found_at_index;
        start_index = if pattern_length > 0 {
            found_at_index.wrapping_add(pattern_length)
        } else {
            AdvanceStringIndex_u8(subject, start_index, is_unicode)
        };
    }
}

#[inline]
pub unsafe fn RegExpMatchGlobalAtom_Generic_u16_u8(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u16>,
    pattern: base_Vector_d161b<u8>,
    is_unicode: bool,
    mut start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    let pattern_length = pattern.length();
    let mut search = StringSearch::<u8, u16>::internal_new_Isolate_ptr_Vector_const_u8_6f7ab(isolate, pattern);
    let mut found_at_index: i32 = 0;
    loop {
        found_at_index = StringSearch::<u8, u16>::Search(&raw mut search, subject, start_index);
        if found_at_index == -1 {
            return;
        }
        *number_of_matches = (*number_of_matches).wrapping_add(1);
        *last_match_index = found_at_index;
        start_index = if pattern_length > 0 {
            found_at_index.wrapping_add(pattern_length)
        } else {
            AdvanceStringIndex_u16(subject, start_index, is_unicode)
        };
    }
}

#[inline]
pub unsafe fn RegExpMatchGlobalAtom_Generic_u16_u16(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u16>,
    pattern: base_Vector_d161b<u16>,
    is_unicode: bool,
    mut start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    let pattern_length = pattern.length();
    let mut search = StringSearch::<u16, u16>::internal_new_Isolate_ptr_Vector_const_u16_054a8(isolate, pattern);
    let mut found_at_index: i32 = 0;
    loop {
        found_at_index = StringSearch::<u16, u16>::Search(&raw mut search, subject, start_index);
        if found_at_index == -1 {
            return;
        }
        *number_of_matches = (*number_of_matches).wrapping_add(1);
        *last_match_index = found_at_index;
        start_index = if pattern_length > 0 {
            found_at_index.wrapping_add(pattern_length)
        } else {
            AdvanceStringIndex_u16(subject, start_index, is_unicode)
        };
    }
}

#[inline]
pub unsafe fn RegExpMatchGlobalAtom_Dispatch(
    isolate: *mut Isolate,
    subject: *const String__FlatContent,
    pattern: *const String__FlatContent,
    is_unicode: bool,
    start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    if String__FlatContent::IsOneByte(pattern) {
        let pv = String__FlatContent::ToOneByteVector(pattern);
        if String__FlatContent::IsOneByte(subject) {
            let sv = String__FlatContent::ToOneByteVector(subject);
            if String__FlatContent::length(pattern) == 1 {
                RegExpMatchGlobalAtom_OneCharPattern_u8_u8(
                    isolate,
                    sv,
                    *pv.op_index(0),
                    start_index,
                    number_of_matches,
                    last_match_index,
                    no_gc,
                );
            } else {
                RegExpMatchGlobalAtom_Generic_u8_u8(
                    isolate,
                    sv,
                    pv,
                    is_unicode,
                    start_index,
                    number_of_matches,
                    last_match_index,
                    no_gc,
                );
            }
        } else {
            let sv = String__FlatContent::ToUC16Vector(subject);
            if String__FlatContent::length(pattern) == 1 {
                RegExpMatchGlobalAtom_OneCharPattern_u16_u8(
                    isolate,
                    sv,
                    *pv.op_index(0),
                    start_index,
                    number_of_matches,
                    last_match_index,
                    no_gc,
                );
            } else {
                RegExpMatchGlobalAtom_Generic_u16_u8(
                    isolate,
                    sv,
                    pv,
                    is_unicode,
                    start_index,
                    number_of_matches,
                    last_match_index,
                    no_gc,
                );
            }
        }
    } else {
        let pv = String__FlatContent::ToUC16Vector(pattern);
        if String__FlatContent::IsOneByte(subject) {
            let sv = String__FlatContent::ToOneByteVector(subject);
            RegExpMatchGlobalAtom_Generic_u8_u16(
                isolate,
                sv,
                pv,
                is_unicode,
                start_index,
                number_of_matches,
                last_match_index,
                no_gc,
            );
        } else {
            let sv = String__FlatContent::ToUC16Vector(subject);
            if String__FlatContent::length(pattern) == 1 {
                RegExpMatchGlobalAtom_OneCharPattern_u16_u16(
                    isolate,
                    sv,
                    *pv.op_index(0),
                    start_index,
                    number_of_matches,
                    last_match_index,
                    no_gc,
                );
            } else {
                RegExpMatchGlobalAtom_Generic_u16_u16(
                    isolate,
                    sv,
                    pv,
                    is_unicode,
                    start_index,
                    number_of_matches,
                    last_match_index,
                    no_gc,
                );
            }
        }
    }
}

pub unsafe fn Runtime_RegExpMatchGlobalAtom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_RegExpMatchGlobalAtom(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpMatchGlobalAtom(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp_handle = DirectHandle::<JSRegExp>::internal_new_T_674_f08ef(args.at::<JSRegExp>(0));
    let subject_handle = DirectHandle::<String_>::internal_new_T_674_f08ef(String_::Flatten_String__Handle(
        isolate,
        args.at::<String_>(1),
        allocation_type::kYoung,
    ));
    let data_handle = DirectHandle::<AtomRegExpData>::internal_new_T_674_f08ef(SbxCast_AtomRegExpData_6e95(
        internal_TrustedCast_T_SourceLocation_390_77a4d::<Object, TrustedObject>(
            args.at::<Object>(2),
            SourceLocation::CurrentIfDebug(),
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    // Initialized below.
    let mut number_of_matches: u32 = 0;
    let mut last_match_index: i32 = -1;
    let pattern_handle: DirectHandle<String_>;
    let pattern_length: i32;
    {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let regexp = regexp_handle.internal_op_deref_const_6bcd5();
        let subject = subject_handle.internal_op_deref_const_6bcd5();
        let pattern = AtomRegExpData::pattern(data_handle.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        pattern_handle = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(pattern, isolate);
        pattern_length = String_::length(pattern.op_arrow()) as i32;
        // Reset lastIndex (the final state after this call is always 0).
        JSRegExp::set_last_index(
            regexp.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            SKIP_WRITE_BARRIER,
        );
        // Caching.
        let mut start_index: i32 = 0; // Start matching at the beginning.
        if ResultsCache_MatchGlobalAtom::TryGet(
            isolate,
            subject,
            pattern,
            &raw mut number_of_matches,
            &raw mut last_match_index,
        ) {
            start_index = last_match_index.wrapping_add(pattern_length);
        }
        let is_unicode = base_op_and_T_T_26ac5(JSRegExp::flags(regexp.op_arrow()), JSRegExp::kUnicode).to_u32() != 0;
        let mut subject_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut subject_content, subject.op_arrow(), &raw const no_gc);
        let mut pattern_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut pattern_content, pattern.op_arrow(), &raw const no_gc);
        RegExpMatchGlobalAtom_Dispatch(
            isolate,
            &raw const subject_content,
            &raw const pattern_content,
            is_unicode,
            start_index,
            &raw mut number_of_matches,
            &raw mut last_match_index,
            no_gc,
        );
        if last_match_index == -1 {
            // Not matched.
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
            );
        }
        // Successfully matched at least once:
        // Caching.
        ResultsCache_MatchGlobalAtom::TryInsert(isolate, subject, pattern, number_of_matches, last_match_index);
    }
    // Update the LastMatchInfo.
    let mut match_indices: [i32; 2] = [last_match_index, last_match_index.wrapping_add(pattern_length)];
    let last_match_info =
        DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate));
    RegExp::SetLastMatchInfo(
        isolate,
        last_match_info,
        subject_handle,
        __RT_impl_Runtime_RegExpMatchGlobalAtom_kNumberOfCaptures,
        &raw mut match_indices as *mut i32,
    );
    // Create the result array.
    let elems = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        number_of_matches,
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    let dst_slot = TaggedArrayBase_FixedArray_Object::internal_RawFieldOfFirstElement_const_04709(
        elems.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
    );
    MemsetTagged_T::<CompressedObjectSlot>(
        dst_slot.base,
        Tagged_MaybeObject::internal_new_T_674_e6ea9::<String_>(pattern_handle.internal_op_deref_const_6bcd5()),
        number_of_matches as usize,
    );
    if !HeapLayout::InReadOnlySpace(pattern_handle.internal_op_deref_const_6bcd5().base) {
        WriteBarrier::ForRange_CompressedObjectSlot(
            Isolate::heap(isolate),
            elems.internal_op_deref_const_a21ff().base,
            dst_slot,
            dst_slot.base.internal_op_add_u32_const_c2153(number_of_matches),
        );
    }
    let result = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArrayWithElements_u32(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(elems),
        TERMINAL_FAST_ELEMENTS_KIND,
        number_of_matches,
        allocation_type::kYoung,
    ));
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

/// Update the LastMatchInfo.
/// ATOM.
pub const __RT_impl_Runtime_RegExpMatchGlobalAtom_kNumberOfCaptures: i32 = 0;
