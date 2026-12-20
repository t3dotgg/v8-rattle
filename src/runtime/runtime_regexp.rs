// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-regexp.cc

use crate::include::v8_internal::{KB, WrappedIteratorJSAny};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just_move};
use crate::lib::array::ArrayObjectDirectHandle2;
use crate::lib::memory::UniquePtrI32ArrayI32;
use crate::lib::optional::{eq_x_v_tagged, optional};
use crate::lib::string::memchr_2;
use crate::lib::vector::VectorI32Allocator;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::flags::{bitand_3, bitand_4};
use crate::src::base::logging::{check, check_le_2, check_lt, unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, one_byte_vector, vector_of, vector_of_array_ref_2};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{
    AllocationHint, AllocationType, ArgumentsType, INT_SIZE, MAX_INT, MAX_UINT32, ShouldThrow, StoreOrigin,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::MainCage;
use crate::src::copies::base::logging::{cmp_ge_impl_u32_i32, cmp_lt_impl_i32_u32};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_3, assign_return_on_exception_4, return_result_or_failure_2,
};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSmallVector, DirectHandleVector, Handle, HandleScope, direct_handle_tagged,
    indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{ArrayStorageAllocationMode, Factory};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::numbers::conversions::{number_to_int32, number_to_uint32, positive_number_to_uint32};
use crate::src::objects::string;
use crate::src::objects::casting::{cast, sbx_cast_direct_handle, sbx_cast_trusted_object, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, FixedArray, TaggedArrayBase, TaggedArrayBaseTrustedFixedArray, TrustedFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::heap_object::{HeapObject, is_fixed_array, is_js_array, is_js_regexp_heap_object};
use crate::src::objects::hole::ExceptionHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpFlag, JSRegExpResultIndices, RegExpData, RegExpDataType,
    RegExpDataWrapper, bitor,
};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    CastTraitsAtomRegExpData, CastTraitsIrRegExpData, CastTraitsRegExpData, EnforceDefineSemantics, Object,
    WriteBarrierMode, is_callable,
};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::{is_exception_hole_tagged, is_null_object, is_undefined_object};
use crate::src::objects::property_details::NONE;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    CaptureState, EqualityType, FlatContent, GetChars, InternalizedString, SeqOneByteString, SeqString,
    SeqTwoByteString, String, StringMatch, StringWriteToFlatClosure,
};
use crate::src::objects::tagged::{
    Tagged, TaggedExceptionHoleUnion, TaggedMaybeObject, TaggedObject, TaggedSmi, TaggedUnion,
};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{Union, UnionHeapNumberBigInt, UnionNullExceptionHole};
use crate::src::regexp::regexp::{GlobalExecRunner, RegExp, ResultsCache, ResultsCacheMatchGlobalAtom, ResultsCacheType};
use crate::src::regexp::regexp_utils::Utils;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_builder::{FixedArrayBuilder, IncrementalStringBuilder, ReplacementStringBuilder};
use crate::src::strings::string_search::{New, StringSearch};
use crate::src::utils::memcopy::CopyChars;
use crate::src::utils::utils::{CompareCharsEqual, print_f};
use crate::third_party::highway::src::hwy::ops::generic_ops::{eq, reduce_sum, sub, sums_of2};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    Mask128, all_false, find_known_last_true, first_n_u16, first_n_u8, load_u, set_u16, set_u8, vec_from_mask_simd,
    zero,
};

/// Returns -1 for failure.
pub unsafe fn get_argc_for_replace_callable(num_captures: u32, has_named_captures: bool) -> u32 {
    let additional_args_without_named_captures: u32 = 2;
    let additional_args_with_named_captures: u32 = 3;
    if num_captures > Code::MAX_ARGUMENTS as u32 {
        return u32::MAX;
    }
    let argc: u32 = if has_named_captures {
        num_captures + additional_args_with_named_captures
    } else {
        num_captures + additional_args_without_named_captures
    };
    if argc > Code::MAX_ARGUMENTS as u32 { u32::MAX } else { argc }
}

/// Looks up the capture of the given name. Returns the (1-based) numbered
/// capture index or -1 on failure.
/// The lookup starts at index |index_in_out|. On success |index_in_out| is set
/// to the index after the entry was found (i.e. the start index to continue the
/// search in the presence of duplicate group names).
pub unsafe fn lookup_named_capture<Matcher: Copy>(
    name_matches: Matcher,
    capture_name_map: Tagged<TrustedFixedArray>,
    index_in_out: *mut i32,
) -> i32
where
    Matcher: Call,
{
    let index_in_val = *index_in_out;
    // TODO(jgruber): Sort capture_name_map and do binary search via
    // internalized strings.

    let mut maybe_capture_index: i32 = -1;
    let named_capture_count = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
        capture_name_map.arrow() as *const TrustedFixedArrayBase,
    )) >> 1;
    for j in index_in_val as u32..named_capture_count {
        // The format of {capture_name_map} is documented at
        // JSRegExp::kIrregexpCaptureNameMapIndex.
        let name_ix = j * 2;
        let index_ix = j * 2 + 1;
        let capture_name = cast::<TaggedObject, Tagged<String>, String, Object>(TaggedArrayBaseTrustedFixedArray::get(
            capture_name_map.arrow() as *const TaggedArrayBaseTrustedFixedArray,
            name_ix,
        ));
        if !<Matcher as Call>::call(&raw const name_matches, capture_name) {
            continue;
        }
        maybe_capture_index = Smi::to_int(TaggedArrayBaseTrustedFixedArray::get(
            capture_name_map.arrow() as *const TaggedArrayBaseTrustedFixedArray,
            index_ix,
        ));
        *index_in_out = (j + 1) as i32;
        break;
    }
    maybe_capture_index
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompiledReplacement {
    pub parts: SmallVector<ReplacementPart, 8>,
    pub replacement_substrings: DirectHandleSmallVector<String, 8>,
}

impl CompiledReplacement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DirectHandleSmallVector::<String, 8>::destroy(&raw mut (*this).replacement_substrings);
        <SmallVector<ReplacementPart, 8>>::destroy(&raw mut (*this).parts);
    }
}

pub type CompiledReplacementPartType = u32;
impl CompiledReplacement {
    pub const SUBJECT_PREFIX: CompiledReplacementPartType = 1;
    pub const SUBJECT_SUFFIX: CompiledReplacementPartType = 2;
    pub const SUBJECT_CAPTURE: CompiledReplacementPartType = 3;
    pub const REPLACEMENT_SUBSTRING: CompiledReplacementPartType = 4;
    pub const REPLACEMENT_STRING: CompiledReplacementPartType = 5;
    pub const EMPTY_REPLACEMENT: CompiledReplacementPartType = 6;
    pub const NUMBER_OF_PART_TYPES: CompiledReplacementPartType = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplacementPart {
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

impl ReplacementPart {
    #[inline]
    pub unsafe fn subject_match() -> Self { Self::new(CompiledReplacement::SUBJECT_CAPTURE as i32, 0) }

    #[inline]
    pub unsafe fn subject_capture(capture_index: i32) -> Self {
        Self::new(CompiledReplacement::SUBJECT_CAPTURE as i32, capture_index)
    }

    #[inline]
    pub unsafe fn subject_prefix() -> Self { Self::new(CompiledReplacement::SUBJECT_PREFIX as i32, 0) }

    #[inline]
    pub unsafe fn subject_suffix(subject_length: i32) -> Self {
        Self::new(CompiledReplacement::SUBJECT_SUFFIX as i32, subject_length)
    }

    #[inline]
    pub unsafe fn empty_replacement() -> Self { Self::new(CompiledReplacement::EMPTY_REPLACEMENT as i32, 0) }

    #[inline]
    pub unsafe fn replacement_sub_string(from: i32, to: i32) -> Self { Self::new(from.wrapping_neg(), to) }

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
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        <SmallVector<ReplacementPart, 8>>::construct_3(&raw mut (*this).parts);
        DirectHandleSmallVector::<String, 8>::construct::<Isolate>(&raw mut (*this).replacement_substrings, isolate);
    }

    /// Number of distinct parts of the replacement pattern.
    #[inline]
    pub unsafe fn parts(this: *mut Self) -> u32 {
        <SmallVector<ReplacementPart, 8>>::size(&raw const (*this).parts) as u32
    }

    #[inline]
    pub unsafe fn parse_replacement_pattern_u8(
        this: *mut Self,
        characters: ConstVector<u8>,
        capture_name_map: Tagged<TrustedFixedArray>,
        capture_count: i32,
        subject_length: i32,
    ) -> bool {
        // Equivalent to String::get_substitution, except that this method converts
        // the replacement string into an internal representation that avoids
        // repeated parsing when used repeatedly.
        let length = characters.length();
        let mut last: i32 = 0;
        let mut i: i32 = 0;
        'outer: while i < length {
            'next: {
                let c = *characters.index(i as usize);
                if c == b'$' {
                    let mut next_index = i.wrapping_add(1);
                    if next_index == length {
                        // No next character!
                        break 'outer;
                    }
                    let c2 = *characters.index(next_index as usize);
                    match c2 {
                        b'$' => {
                            if i > last {
                                // There is a substring before. Include the first "$".
                                <SmallVector<ReplacementPart, 8>>::emplace_back(
                                    &raw mut (*this).parts,
                                    &mut ReplacementPart::replacement_sub_string(last, next_index),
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
                                <SmallVector<ReplacementPart, 8>>::emplace_back(
                                    &raw mut (*this).parts,
                                    &mut ReplacementPart::replacement_sub_string(last, i),
                                );
                            }
                            <SmallVector<ReplacementPart, 8>>::emplace_back(
                                &raw mut (*this).parts,
                                &mut ReplacementPart::subject_prefix(),
                            );
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        b'\'' => {
                            if i > last {
                                <SmallVector<ReplacementPart, 8>>::emplace_back(
                                    &raw mut (*this).parts,
                                    &mut ReplacementPart::replacement_sub_string(last, i),
                                );
                            }
                            <SmallVector<ReplacementPart, 8>>::emplace_back(
                                &raw mut (*this).parts,
                                &mut ReplacementPart::subject_suffix(subject_length),
                            );
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        b'&' => {
                            if i > last {
                                <SmallVector<ReplacementPart, 8>>::emplace_back(
                                    &raw mut (*this).parts,
                                    &mut ReplacementPart::replacement_sub_string(last, i),
                                );
                            }
                            <SmallVector<ReplacementPart, 8>>::emplace_back(
                                &raw mut (*this).parts,
                                &mut ReplacementPart::subject_match(),
                            );
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        b'0' | b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' => {
                            let mut capture_ref = c2 as i32 - b'0' as i32;
                            if capture_ref > capture_count {
                                i = next_index;
                                break 'next;
                            }
                            let second_digit_index = next_index.wrapping_add(1);
                            if second_digit_index < length {
                                // Peek ahead to see if we have two digits.
                                let c3 = *characters.index(second_digit_index as usize);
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
                                    <SmallVector<ReplacementPart, 8>>::emplace_back(
                                        &raw mut (*this).parts,
                                        &mut ReplacementPart::replacement_sub_string(last, i),
                                    );
                                }
                                <SmallVector<ReplacementPart, 8>>::emplace_back(
                                    &raw mut (*this).parts,
                                    &mut ReplacementPart::subject_capture(capture_ref),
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
                                if *characters.index(j as usize) == b'>' {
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
                                <SmallVector<ReplacementPart, 8>>::emplace_back(
                                    &raw mut (*this).parts,
                                    &mut ReplacementPart::replacement_sub_string(last, i),
                                );
                            }
                            let requested_name =
                                characters.sub_vector(name_start_index as usize, closing_bracket_index as usize);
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
                                capture_index = lookup_named_capture::<ParseReplacementPatternClosure<u8>>(
                                    ParseReplacementPatternClosure::<u8> { requested_name },
                                    capture_name_map,
                                    &raw mut capture_name_map_index,
                                );
                                <SmallVector<ReplacementPart, 8>>::emplace_back(
                                    &raw mut (*this).parts,
                                    &mut if capture_index == -1 {
                                        ReplacementPart::empty_replacement()
                                    } else {
                                        ReplacementPart::subject_capture(capture_index)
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
                <SmallVector<ReplacementPart, 8>>::emplace_back(
                    &raw mut (*this).parts,
                    &mut ReplacementPart::replacement_sub_string(last, length),
                );
            }
        }
        false
    }

    #[inline]
    pub unsafe fn parse_replacement_pattern_u16(
        this: *mut Self,
        characters: ConstVector<u16>,
        capture_name_map: Tagged<TrustedFixedArray>,
        capture_count: i32,
        subject_length: i32,
    ) -> bool {
        // Equivalent to String::get_substitution, except that this method converts
        // the replacement string into an internal representation that avoids
        // repeated parsing when used repeatedly.
        let length = characters.length();
        let mut last: i32 = 0;
        let mut i: i32 = 0;
        'outer: while i < length {
            'next: {
                let c = *characters.index(i as usize);
                if c == b'$' as u16 {
                    let mut next_index = i.wrapping_add(1);
                    if next_index == length {
                        // No next character!
                        break 'outer;
                    }
                    let c2 = *characters.index(next_index as usize);
                    match c2 {
                        36 /* '$' */ => {
                            if i > last {
                                // There is a substring before. Include the first "$".
                                <SmallVector<ReplacementPart, 8>>::emplace_back(&raw mut (*this).parts, &mut ReplacementPart::replacement_sub_string(last, next_index));
                                last = next_index.wrapping_add(1);  // Continue after the second "$".
                            } else {
                                // Let the next substring start with the second "$".
                                last = next_index;
                            }
                            i = next_index;
                        }
                        96 /* '`' */ => {
                            if i > last {
                                <SmallVector<ReplacementPart, 8>>::emplace_back(&raw mut (*this).parts, &mut ReplacementPart::replacement_sub_string(last, i));
                            }
                            <SmallVector<ReplacementPart, 8>>::emplace_back(&raw mut (*this).parts, &mut ReplacementPart::subject_prefix());
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        39 /* '\'' */ => {
                            if i > last {
                                <SmallVector<ReplacementPart, 8>>::emplace_back(&raw mut (*this).parts, &mut ReplacementPart::replacement_sub_string(last, i));
                            }
                            <SmallVector<ReplacementPart, 8>>::emplace_back(&raw mut (*this).parts, &mut ReplacementPart::subject_suffix(subject_length));
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        38 /* '&' */ => {
                            if i > last {
                                <SmallVector<ReplacementPart, 8>>::emplace_back(&raw mut (*this).parts, &mut ReplacementPart::replacement_sub_string(last, i));
                            }
                            <SmallVector<ReplacementPart, 8>>::emplace_back(&raw mut (*this).parts, &mut ReplacementPart::subject_match());
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ => {
                            let mut capture_ref = c2 as i32 - b'0' as i32;
                            if capture_ref > capture_count {
                                i = next_index;
                                break 'next;
                            }
                            let second_digit_index = next_index.wrapping_add(1);
                            if second_digit_index < length {
                                // Peek ahead to see if we have two digits.
                                let c3 = *characters.index(second_digit_index as usize);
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
                                    <SmallVector<ReplacementPart, 8>>::emplace_back(&raw mut (*this).parts, &mut ReplacementPart::replacement_sub_string(last, i));
                                }
                                <SmallVector<ReplacementPart, 8>>::emplace_back(&raw mut (*this).parts, &mut ReplacementPart::subject_capture(capture_ref));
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
                                if *characters.index(j as usize) == b'>' as u16 {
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
                                <SmallVector<ReplacementPart, 8>>::emplace_back(&raw mut (*this).parts, &mut ReplacementPart::replacement_sub_string(last, i));
                            }
                            let requested_name = characters.sub_vector(name_start_index as usize, closing_bracket_index as usize);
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
                                capture_index = lookup_named_capture::<ParseReplacementPatternClosure<u16>>(ParseReplacementPatternClosure::<u16> { requested_name }, capture_name_map, &raw mut capture_name_map_index);
                                <SmallVector<ReplacementPart, 8>>::emplace_back(&raw mut (*this).parts, &mut if capture_index == -1 { ReplacementPart::empty_replacement() } else { ReplacementPart::subject_capture(capture_index) });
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
                <SmallVector<ReplacementPart, 8>>::emplace_back(
                    &raw mut (*this).parts,
                    &mut ReplacementPart::replacement_sub_string(last, length),
                );
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseReplacementPatternClosure<Char> {
    pub requested_name: ConstVector<Char>,
}

impl<Char: Copy> ParseReplacementPatternClosure<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, capture_name: Tagged<String>) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        String::is_equal_to::<Char, { EqualityType::WholeString as i32 }>(capture_name.arrow(), (*this).requested_name)
    }
}

impl rt::Destroy for CompiledReplacement {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompiledReplacement) { CompiledReplacement::destroy(this) }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, capture_name: Tagged<String>) -> bool;
}

impl<Char: Copy> Call for ParseReplacementPatternClosure<Char>
where
    *const u8: CompareCharsEqual<Char>,
    *const u16: CompareCharsEqual<Char>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, capture_name: Tagged<String>) -> bool {
        ParseReplacementPatternClosure::<Char>::call(this, capture_name)
    }
}

impl CompiledReplacement {
    /// Return whether the replacement is simple.
    pub unsafe fn compile(
        this: *mut Self,
        isolate: *mut Isolate,
        regexp: DirectHandle<JSRegExp>,
        regexp_data: DirectHandle<RegExpData>,
        mut replacement: DirectHandle<String>,
        capture_count: i32,
        subject_length: i32,
    ) -> bool {
        {
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let mut content = rt::room!(FlatContent);
            String::get_flat_content(&raw mut content, replacement.arrow().arrow().arrow(), &raw const no_gc);
            let mut capture_name_map = <Tagged<TrustedFixedArray>>::new();
            if capture_count > 0 {
                // capture_count > 0 implies IrRegExpData. Since capture_count is in
                // trusted space, this is not a SBXCHECK.
                let re_data = trusted_cast::<Tagged<RegExpData>, Tagged<IrRegExpData>, IrRegExpData, RegExpData>(
                    regexp_data.deref(),
                );
                if IrRegExpData::has_capture_name_map(re_data.arrow()) {
                    capture_name_map = IrRegExpData::capture_name_map(re_data.arrow());
                }
            }
            let simple: bool = if FlatContent::is_one_byte(&raw const content) {
                Self::parse_replacement_pattern_u8(
                    this,
                    FlatContent::to_one_byte_vector(&raw const content),
                    capture_name_map,
                    capture_count,
                    subject_length,
                )
            } else {
                Self::parse_replacement_pattern_u16(
                    this,
                    FlatContent::to_uc16_vector(&raw const content),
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
        DirectHandleSmallVector::<String, 8>::reserve(
            &raw mut (*this).replacement_substrings,
            Self::parts(this) as usize,
        );
        let mut substring_index: i32 = 0;
        for part in rt::each(
            <SmallVector<ReplacementPart, 8>>::begin(&raw mut (*this).parts),
            <SmallVector<ReplacementPart, 8>>::end(&raw mut (*this).parts),
        ) {
            let tag = (*part).tag;
            if tag <= 0 {
                // A replacement string slice.
                let from = tag.wrapping_neg();
                let to = (*part).data;
                DirectHandleSmallVector::<String, 8>::emplace_back::<DirectHandle<String>>(
                    &raw mut (*this).replacement_substrings,
                    &mut Factory::new_sub_string_direct_handle(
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
                DirectHandleSmallVector::<String, 8>::emplace_back::<*mut DirectHandle<String>>(
                    &raw mut (*this).replacement_substrings,
                    &raw mut replacement,
                );
                (*part).data = substring_index;
                substring_index = substring_index.wrapping_add(1);
            }
        }
        false
    }

    /// Use Apply only if Compile returned false.
    pub unsafe fn apply(
        this: *mut Self,
        builder: *mut ReplacementStringBuilder,
        match_from: i32,
        match_to: i32,
        match_: *mut i32,
    ) {
        for part in rt::each(
            <SmallVector<ReplacementPart, 8>>::begin(&raw mut (*this).parts),
            <SmallVector<ReplacementPart, 8>>::end(&raw mut (*this).parts),
        ) {
            match (*part).tag as CompiledReplacementPartType {
                Self::SUBJECT_PREFIX => {
                    if match_from > 0 {
                        ReplacementStringBuilder::add_subject_slice(builder, 0, match_from);
                    }
                }
                Self::SUBJECT_SUFFIX => {
                    let subject_length = (*part).data;
                    if match_to < subject_length {
                        ReplacementStringBuilder::add_subject_slice(builder, match_to, subject_length);
                    }
                }
                Self::SUBJECT_CAPTURE => {
                    let capture = (*part).data;
                    let from = *match_.offset(capture.wrapping_mul(2) as isize);
                    let to = *match_.offset(capture.wrapping_mul(2).wrapping_add(1) as isize);
                    if from >= 0 && to > from {
                        ReplacementStringBuilder::add_subject_slice(builder, from, to);
                    }
                }
                Self::REPLACEMENT_SUBSTRING | Self::REPLACEMENT_STRING => {
                    ReplacementStringBuilder::add_string(
                        builder,
                        *DirectHandleSmallVector::<String, 8>::index(
                            &raw mut (*this).replacement_substrings,
                            (*part).data as usize,
                        ),
                    );
                }
                Self::EMPTY_REPLACEMENT => {}
                _ => {
                    unreachable!();
                }
            }
        }
    }
}

pub unsafe fn find_one_byte_string_indices(
    subject: ConstVector<u8>,
    pattern: u8,
    indices: *mut VectorI32Allocator,
    mut limit: u32,
    start_index: i32,
) {
    // Collect indices of pattern in subject using memchr.
    // Stop after finding at most limit values.
    let subject_start = subject.begin();
    let subject_end = subject_start.offset(subject.length() as isize);
    let mut pos = subject_start.offset(start_index as isize);
    while limit > 0 {
        pos = memchr_2(pos as *const rt::c_void, pattern as i32, rt::ptr_diff(subject_end, pos) as usize) as *const u8;
        if pos.is_null() {
            return;
        }
        VectorI32Allocator::push_back_move_move(indices, rt::ptr_diff(pos, subject_start) as i32);
        pos = pos.add(1);
        limit -= 1;
    }
}

pub unsafe fn find_two_byte_string_indices(
    subject: ConstVector<u16>,
    pattern: u16,
    indices: *mut VectorI32Allocator,
    mut limit: u32,
    start_index: i32,
) {
    let subject_start = subject.begin();
    let subject_end = subject_start.offset(subject.length() as isize);
    let mut pos = subject_start.offset(start_index as isize);
    while pos < subject_end && limit > 0 {
        if *pos == pattern {
            VectorI32Allocator::push_back_move_move(indices, rt::ptr_diff(pos, subject_start) as i32);
            limit -= 1;
        }
        pos = pos.add(1);
    }
}

pub unsafe fn find_string_indices<SubjectChar: Copy, PatternChar: Copy>(
    isolate: *mut Isolate,
    subject: ConstVector<SubjectChar>,
    pattern: ConstVector<PatternChar>,
    indices: *mut VectorI32Allocator,
    mut limit: u32,
    start_index: i32,
) where
    StringSearch<PatternChar, SubjectChar>: New<PatternChar>,
{
    // Collect indices of pattern in subject.
    // Stop after finding at most limit values.
    let pattern_length = pattern.length();
    let mut index = start_index;
    let mut search = <StringSearch<PatternChar, SubjectChar> as New<PatternChar>>::new(isolate, pattern);
    while limit > 0 {
        index = StringSearch::<PatternChar, SubjectChar>::search(&raw mut search, subject, index);
        if index < 0 {
            return;
        }
        VectorI32Allocator::push_back(indices, index);
        index = index.wrapping_add(pattern_length);
        limit -= 1;
    }
}

pub unsafe fn find_string_indices_dispatch(
    isolate: *mut Isolate,
    subject: Tagged<String>,
    pattern: Tagged<String>,
    indices: *mut VectorI32Allocator,
    mut limit: u32,
    first_index: i32,
) {
    let mut start_index: i32 = 0;
    if first_index >= 0 {
        VectorI32Allocator::push_back(indices, first_index);
        limit = limit.wrapping_sub(1);
        if limit == 0 {
            return;
        }
        start_index = first_index.wrapping_add(String::length(pattern.arrow()) as i32);
    }
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut subject_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut subject_content, subject.arrow(), &raw const no_gc);
        let mut pattern_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut pattern_content, pattern.arrow(), &raw const no_gc);
        if FlatContent::is_one_byte(&raw const subject_content) {
            let subject_vector = FlatContent::to_one_byte_vector(&raw const subject_content);
            if FlatContent::is_one_byte(&raw const pattern_content) {
                let pattern_vector = FlatContent::to_one_byte_vector(&raw const pattern_content);
                if pattern_vector.length() == 1 {
                    find_one_byte_string_indices(subject_vector, *pattern_vector.index(0), indices, limit, start_index);
                } else {
                    find_string_indices::<u8, u8>(isolate, subject_vector, pattern_vector, indices, limit, start_index);
                }
            } else {
                find_string_indices::<u8, u16>(
                    isolate,
                    subject_vector,
                    FlatContent::to_uc16_vector(&raw const pattern_content),
                    indices,
                    limit,
                    start_index,
                );
            }
        } else {
            let subject_vector = FlatContent::to_uc16_vector(&raw const subject_content);
            if FlatContent::is_one_byte(&raw const pattern_content) {
                let pattern_vector = FlatContent::to_one_byte_vector(&raw const pattern_content);
                if pattern_vector.length() == 1 {
                    find_two_byte_string_indices(
                        subject_vector,
                        *pattern_vector.index(0) as u16,
                        indices,
                        limit,
                        start_index,
                    );
                } else {
                    find_string_indices::<u16, u8>(
                        isolate,
                        subject_vector,
                        pattern_vector,
                        indices,
                        limit,
                        start_index,
                    );
                }
            } else {
                let pattern_vector = FlatContent::to_uc16_vector(&raw const pattern_content);
                if pattern_vector.length() == 1 {
                    find_two_byte_string_indices(subject_vector, *pattern_vector.index(0), indices, limit, start_index);
                } else {
                    find_string_indices::<u16, u16>(
                        isolate,
                        subject_vector,
                        pattern_vector,
                        indices,
                        limit,
                        start_index,
                    );
                }
            }
        }
    }
}

pub unsafe fn get_rewound_regexp_indices_list(isolate: *mut Isolate) -> *mut VectorI32Allocator {
    let list = Isolate::regexp_indices(isolate);
    VectorI32Allocator::clear(list);
    list
}

pub unsafe fn truncate_regexp_indices_list(isolate: *mut Isolate) {
    // Same size as smallest zone segment, preserving behavior from the
    // runtime zone.
    // TODO(jgruber): Consider removing the reusable regexp_indices list and
    // simply allocating a new list each time. It feels like we're needlessly
    // optimizing an edge case.
    let indices = Isolate::regexp_indices(isolate);
    if VectorI32Allocator::capacity(indices) > MAX_REGEXP_INDICES_LIST_CAPACITY as usize {
        // Throw away backing storage.
        VectorI32Allocator::clear(indices);
        VectorI32Allocator::shrink_to_fit(indices);
    }
}

/// Same size as smallest zone segment, preserving behavior from the
/// runtime zone.
/// TODO(jgruber): Consider removing the reusable regexp_indices list and
/// simply allocating a new list each time. It feels like we're needlessly
/// optimizing an edge case.
pub const MAX_REGEXP_INDICES_LIST_CAPACITY: i32 = 8 * KB / INT_SIZE;

pub unsafe fn string_replace_global_atom_regexp_with_string<const N: bool, ResultSeqString: Copy, T: Copy>(
    isolate: *mut Isolate,
    subject: DirectHandle<String>,
    pattern_regexp: DirectHandle<JSRegExp>,
    replacement: DirectHandle<String>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
    regexp_data: DirectHandle<AtomRegExpData>,
) -> TaggedExceptionHoleUnion
where
    *mut T: CopyChars<u8> + CopyChars<u16>,
    StringWriteToFlatClosure<T>: string::Call,
    ResultSeqString: GetChars<T>,
{
    let indices = get_rewound_regexp_indices_list(isolate);
    let pattern = AtomRegExpData::pattern(regexp_data.arrow().arrow().arrow());
    let subject_len = String::length(subject.arrow().arrow().arrow()) as i32;
    let pattern_len = String::length(pattern.arrow()) as i32;
    let replacement_len = String::length(replacement.arrow().arrow().arrow()) as i32;
    find_string_indices_dispatch(isolate, subject.deref(), pattern, indices, 0xFFFFFFFF, -1);
    if VectorI32Allocator::empty(indices) {
        return TaggedExceptionHoleUnion::from_tagged::<String>(subject.deref());
    }
    // Detect integer overflow.
    let result_len_64 = (replacement_len as isize - pattern_len as isize)
        .wrapping_mul(VectorI32Allocator::size(indices) as isize)
        .wrapping_add(subject_len as isize);
    let result_len: i32 = if result_len_64 > String::MAX_LENGTH as isize { MAX_INT } else { result_len_64 as i32 };
    if result_len == 0 {
        return TaggedExceptionHoleUnion::from_tagged_read_only::<InternalizedString>(
            ReadOnlyRoots::from_isolate(isolate).empty_string(),
        );
    }
    let mut subject_pos: i32 = 0;
    let mut result_pos: i32 = 0;
    let maybe_res: MaybeDirectHandle<SeqString> = if N {
        MaybeDirectHandle::<SeqString>::from_maybe_handle_2::<SeqOneByteString>(
            FactoryBase::<Factory>::new_raw_one_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                result_len as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        )
    } else {
        MaybeDirectHandle::<SeqString>::from_maybe_handle_2::<SeqTwoByteString>(
            FactoryBase::<Factory>::new_raw_two_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                result_len as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        )
    };
    let mut untyped_res = DirectHandle::<SeqString>::new();
    if !maybe_res.to(&raw mut untyped_res) {
        return TaggedExceptionHoleUnion::from_tagged_read_only::<ExceptionHole>(
            ReadOnlyRoots::from_isolate(isolate).exception(),
        );
    }
    let result =
        cast::<DirectHandle<SeqString>, DirectHandle<ResultSeqString>, ResultSeqString, SeqString>(untyped_res);
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    for index in rt::values(VectorI32Allocator::begin(indices).__i, VectorI32Allocator::end(indices).__i) {
        // Copy non-matched subject content.
        if subject_pos < index {
            String::write_to_flat::<T>(
                subject.deref(),
                <ResultSeqString as GetChars<T>>::get_chars(result.arrow().arrow().arrow(), no_gc)
                    .offset(result_pos as isize),
                subject_pos as u32,
                index.wrapping_sub(subject_pos) as u32,
            );
            result_pos = result_pos.wrapping_add(index.wrapping_sub(subject_pos));
        }
        // Replace match.
        if replacement_len > 0 {
            String::write_to_flat::<T>(
                replacement.deref(),
                <ResultSeqString as GetChars<T>>::get_chars(result.arrow().arrow().arrow(), no_gc)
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
        String::write_to_flat::<T>(
            subject.deref(),
            <ResultSeqString as GetChars<T>>::get_chars(result.arrow().arrow().arrow(), no_gc)
                .offset(result_pos as isize),
            subject_pos as u32,
            subject_len.wrapping_sub(subject_pos) as u32,
        );
    }
    let mut match_indices: [i32; 2] =
        [*VectorI32Allocator::back(indices), (*VectorI32Allocator::back(indices)).wrapping_add(pattern_len)];
    RegExp::set_last_match_info(isolate, last_match_info, subject, 0, &raw mut match_indices as *mut i32);
    truncate_regexp_indices_list(isolate);
    TaggedExceptionHoleUnion::from_tagged::<ResultSeqString>(result.deref())
}

pub unsafe fn string_replace_global_regexp_with_string(
    isolate: *mut Isolate,
    subject: DirectHandle<String>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    replacement: DirectHandle<String>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
) -> TaggedExceptionHoleUnion {
    let capture_count = RegExpData::capture_count(regexp_data.arrow().arrow().arrow());
    let subject_length = String::length(subject.arrow().arrow().arrow()) as i32;
    // Ensure the RegExp is compiled so we can access the capture-name map.
    if !RegExp::ensure_fully_compiled(isolate, regexp_data, subject) {
        return TaggedExceptionHoleUnion::from_tagged_read_only::<ExceptionHole>(
            ReadOnlyRoots::from_isolate(isolate).exception(),
        );
    }
    rt::object!(compiled_replacement = CompiledReplacement::construct(isolate));
    let simple_replace = CompiledReplacement::compile(
        compiled_replacement,
        isolate,
        regexp,
        regexp_data,
        replacement,
        capture_count,
        subject_length,
    );
    // Shortcut for simple non-regexp global replacements.
    if matches!(RegExpData::type_tag(regexp_data.arrow().arrow().arrow()), RegExpDataType::ATOM) && simple_replace {
        if String::is_one_byte_representation(subject.arrow().arrow().arrow())
            && String::is_one_byte_representation(replacement.arrow().arrow().arrow())
        {
            return string_replace_global_atom_regexp_with_string::<
                { SeqOneByteString::HAS_ONE_BYTE_ENCODING },
                SeqOneByteString,
                u8,
            >(
                isolate,
                subject,
                regexp,
                replacement,
                last_match_info,
                trusted_cast::<DirectHandle<RegExpData>, DirectHandle<AtomRegExpData>, AtomRegExpData, RegExpData>(
                    regexp_data,
                ),
            );
        } else {
            return string_replace_global_atom_regexp_with_string::<
                { SeqTwoByteString::HAS_ONE_BYTE_ENCODING },
                SeqTwoByteString,
                u16,
            >(
                isolate,
                subject,
                regexp,
                replacement,
                last_match_info,
                trusted_cast::<DirectHandle<RegExpData>, DirectHandle<AtomRegExpData>, AtomRegExpData, RegExpData>(
                    regexp_data,
                ),
            );
        }
    }
    rt::object!(
        runner = GlobalExecRunner::construct(
            direct_handle_tagged::<Tagged<RegExpData>, RegExpData>(regexp_data.deref(), isolate),
            subject,
            isolate
        )
    );
    if GlobalExecRunner::has_exception(runner) {
        return TaggedExceptionHoleUnion::from_tagged_read_only::<ExceptionHole>(
            ReadOnlyRoots::from_isolate(isolate).exception(),
        );
    }
    let mut current_match = GlobalExecRunner::fetch_next(runner);
    if current_match.is_null() {
        if GlobalExecRunner::has_exception(runner) {
            return TaggedExceptionHoleUnion::from_tagged_read_only::<ExceptionHole>(
                ReadOnlyRoots::from_isolate(isolate).exception(),
            );
        }
        return TaggedExceptionHoleUnion::from_tagged::<String>(subject.deref());
    }
    // Guessing the number of parts that the final result string is built
    // from. Global regexps can match any number of times, so we guess
    // conservatively.
    let expected_parts =
        CompiledReplacement::parts(compiled_replacement).wrapping_add(1).wrapping_mul(4).wrapping_add(1);
    // TODO(v8:12843): improve the situation where the expected_parts exceeds
    // the maximum size of the backing store.
    rt::local!(builder = ReplacementStringBuilder::construct(Isolate::heap(isolate), subject, expected_parts));
    let mut prev: i32 = 0;
    loop {
        let start = *current_match.add(0);
        let end = *current_match.add(1);
        if prev < start {
            ReplacementStringBuilder::add_subject_slice(builder, prev, start);
        }
        if simple_replace {
            ReplacementStringBuilder::add_string(builder, replacement);
        } else {
            CompiledReplacement::apply(compiled_replacement, builder, start, end, current_match);
        }
        prev = end;
        current_match = GlobalExecRunner::fetch_next(runner);
        if current_match.is_null() {
            break;
        }
    }
    if GlobalExecRunner::has_exception(runner) {
        return TaggedExceptionHoleUnion::from_tagged_read_only::<ExceptionHole>(
            ReadOnlyRoots::from_isolate(isolate).exception(),
        );
    }
    if prev < subject_length {
        ReplacementStringBuilder::add_subject_slice(builder, prev, subject_length);
    }
    RegExp::set_last_match_info(
        isolate,
        last_match_info,
        subject,
        capture_count,
        GlobalExecRunner::last_successful_match(runner),
    );
    let mut result = DirectHandle::<String>::new();
    if !ReplacementStringBuilder::to_string(builder).to(&raw mut result) {
        return TaggedExceptionHoleUnion::from_tagged_read_only::<ExceptionHole>(
            ReadOnlyRoots::from_isolate(isolate).exception(),
        );
    }
    return TaggedExceptionHoleUnion::from_tagged::<String>(result.deref());
}

pub unsafe fn string_replace_global_regexp_with_empty_string<ResultSeqString: Copy, const N: bool, T: Copy>(
    isolate: *mut Isolate,
    subject: DirectHandle<String>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
) -> TaggedExceptionHoleUnion
where
    *mut T: CopyChars<u8> + CopyChars<u16>,
    StringWriteToFlatClosure<T>: string::Call,
    ResultSeqString: GetChars<T>,
{
    // Shortcut for simple non-regexp global replacements.
    if matches!(RegExpData::type_tag(regexp_data.arrow().arrow().arrow()), RegExpDataType::ATOM) {
        let empty_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        if String::is_one_byte_representation(subject.arrow().arrow().arrow()) {
            return string_replace_global_atom_regexp_with_string::<
                { SeqOneByteString::HAS_ONE_BYTE_ENCODING },
                SeqOneByteString,
                u8,
            >(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                trusted_cast::<DirectHandle<RegExpData>, DirectHandle<AtomRegExpData>, AtomRegExpData, RegExpData>(
                    regexp_data,
                ),
            );
        } else {
            return string_replace_global_atom_regexp_with_string::<
                { SeqTwoByteString::HAS_ONE_BYTE_ENCODING },
                SeqTwoByteString,
                u16,
            >(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                trusted_cast::<DirectHandle<RegExpData>, DirectHandle<AtomRegExpData>, AtomRegExpData, RegExpData>(
                    regexp_data,
                ),
            );
        }
    }
    rt::object!(
        runner = GlobalExecRunner::construct(
            direct_handle_tagged::<Tagged<RegExpData>, RegExpData>(regexp_data.deref(), isolate),
            subject,
            isolate
        )
    );
    if GlobalExecRunner::has_exception(runner) {
        return TaggedExceptionHoleUnion::from_tagged_read_only::<ExceptionHole>(
            ReadOnlyRoots::from_isolate(isolate).exception(),
        );
    }
    let mut current_match = GlobalExecRunner::fetch_next(runner);
    if current_match.is_null() {
        if GlobalExecRunner::has_exception(runner) {
            return TaggedExceptionHoleUnion::from_tagged_read_only::<ExceptionHole>(
                ReadOnlyRoots::from_isolate(isolate).exception(),
            );
        }
        return TaggedExceptionHoleUnion::from_tagged::<String>(subject.deref());
    }
    let mut start = *current_match.add(0);
    let mut end = *current_match.add(1);
    let capture_count = RegExpData::capture_count(regexp_data.arrow().arrow().arrow());
    let subject_length = String::length(subject.arrow().arrow().arrow()) as i32;
    let new_length = subject_length.wrapping_sub(end.wrapping_sub(start));
    if new_length == 0 {
        return TaggedExceptionHoleUnion::from_tagged_read_only::<InternalizedString>(
            ReadOnlyRoots::from_isolate(isolate).empty_string(),
        );
    }
    let answer: DirectHandle<ResultSeqString> = if N {
        DirectHandle::<ResultSeqString>::from_handle(cast::<
            Handle<SeqOneByteString>,
            Handle<ResultSeqString>,
            ResultSeqString,
            SeqOneByteString,
        >(
            FactoryBase::<Factory>::new_raw_one_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                new_length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked(),
        ))
    } else {
        DirectHandle::<ResultSeqString>::from_handle(cast::<
            Handle<SeqTwoByteString>,
            Handle<ResultSeqString>,
            ResultSeqString,
            SeqTwoByteString,
        >(
            FactoryBase::<Factory>::new_raw_two_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                new_length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked(),
        ))
    };
    let mut prev: i32 = 0;
    let mut position: i32 = 0;
    loop {
        start = *current_match.add(0);
        end = *current_match.add(1);
        if prev < start {
            // Add substring subject[prev;start] to answer string.
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            String::write_to_flat::<T>(
                subject.deref(),
                <ResultSeqString as GetChars<T>>::get_chars(answer.arrow().arrow().arrow(), no_gc)
                    .offset(position as isize),
                prev as u32,
                start.wrapping_sub(prev) as u32,
            );
            position = position.wrapping_add(start.wrapping_sub(prev));
        }
        prev = end;
        current_match = GlobalExecRunner::fetch_next(runner);
        if current_match.is_null() {
            break;
        }
    }
    if GlobalExecRunner::has_exception(runner) {
        return TaggedExceptionHoleUnion::from_tagged_read_only::<ExceptionHole>(
            ReadOnlyRoots::from_isolate(isolate).exception(),
        );
    }
    RegExp::set_last_match_info(
        isolate,
        last_match_info,
        subject,
        capture_count,
        GlobalExecRunner::last_successful_match(runner),
    );
    if prev < subject_length {
        // Add substring subject[prev;length] to answer string.
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        String::write_to_flat::<T>(
            subject.deref(),
            <ResultSeqString as GetChars<T>>::get_chars(answer.arrow().arrow().arrow(), no_gc)
                .offset(position as isize),
            prev as u32,
            subject_length.wrapping_sub(prev) as u32,
        );
        position = position.wrapping_add(subject_length.wrapping_sub(prev));
    }
    TaggedExceptionHoleUnion::from_tagged::<String>(
        SeqString::truncate(
            isolate,
            Handle::<SeqString>::from_handle::<ResultSeqString>(indirect_handle_with_isolate::<ResultSeqString>(
                answer, isolate,
            )),
            position as u32,
        )
        .deref(),
    )
}

pub unsafe fn runtime_string_split(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_split_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_split_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let mut pattern = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let limit = number_to_uint32(args.index(2));
    let first_index = number_to_int32(args.index(3));
    let _cmp = cmp_lt_impl_i32_u32(0, limit);
    rt::check!(_cmp, v8_fatal, c"0 < limit");
    let subject_length = String::length(subject.arrow().arrow().arrow()) as i32;
    let pattern_length = String::length(pattern.arrow().arrow().arrow()) as i32;
    check_lt!(0, pattern_length, c"0 < pattern_length");
    if limit == 0xFFFFFFFF {
        let mut last_match_cache_unused = <Tagged<FixedArray>>::new();
        let cached_answer = DirectHandle::<Object>::with_object_object(
            ResultsCache::lookup(
                Isolate::heap(isolate),
                subject.deref(),
                TaggedObject::from_tagged_impl(pattern.deref().base.base),
                &raw mut last_match_cache_unused,
                ResultsCacheType::STRING_SPLIT_SUBSTRINGS,
            ),
            isolate,
        );
        if cached_answer.deref_object().base.ne(Smi::zero().base) {
            // The cache FixedArray is a COW-array and can therefore be reused.
            let result = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_with_elements(
                Isolate::factory(isolate),
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(cast::<
                    DirectHandle<Object>,
                    DirectHandle<FixedArray>,
                    FixedArray,
                    Object,
                >(cached_answer)),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            return TaggedObject::from_tagged_impl(result.deref().base.base);
        }
    }
    // The limit can be very large (0xFFFFFFFFu), but since the pattern
    // isn't empty, we can never create more parts than ~half the length
    // of the subject.

    subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
    pattern = String::flatten_isolate_string_direct_handle(isolate, pattern, AllocationType::Young);
    let indices = get_rewound_regexp_indices_list(isolate);
    find_string_indices_dispatch(isolate, subject.deref(), pattern.deref(), indices, limit, first_index);
    if (VectorI32Allocator::size(indices) as u32) < limit {
        VectorI32Allocator::push_back(indices, subject_length);
    }
    // The list indices now contains the end of each part to create.

    // Create JSArray of substrings separated by separator.
    let part_count = VectorI32Allocator::size(indices) as i32;
    let result = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_elements_kind(
        Isolate::factory(isolate),
        ElementsKind::PACKED_ELEMENTS,
        part_count as u32,
        part_count as u32,
        ArrayStorageAllocationMode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
        AllocationType::Young,
    ));
    let elements = DirectHandle::<FixedArray>::with_object(
        cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
            result.arrow().arrow().arrow() as *const JSObject,
        )),
        isolate,
    );
    if part_count == 1 && *VectorI32Allocator::at(indices, 0) == subject_length {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            TaggedObject::from_tagged_impl(subject.deref().base.base),
            DEFAULT_MODE,
        );
    } else {
        let mut part_start: i32 = 0;
        let mut i: i32 = 0;
        let mut should_exit = !(i < part_count);
        let mut for_with_handle_limit = i.wrapping_add(1024);
        while !should_exit && {
            should_exit = true;
            true
        } {
            {
                let _loop_scope = rt::scoped(HandleScope::new(isolate));
                while i < part_count
                    && (i < for_with_handle_limit || {
                        should_exit = false;
                        false
                    })
                {
                    let part_end = *VectorI32Allocator::at(indices, i as usize);
                    let substring = DirectHandle::<String>::from_handle(Factory::new_proper_sub_string(
                        Isolate::factory(isolate),
                        subject,
                        part_start as u32,
                        part_end as u32,
                    ));
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i as u32,
                        TaggedObject::from_tagged_impl(substring.deref().base.base),
                        DEFAULT_MODE,
                    );
                    part_start = part_end.wrapping_add(pattern_length);
                    i += 1;
                }
            }
            for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
        }
    }
    if limit == 0xFFFFFFFF {
        if JSObject::has_object_elements(result.arrow().arrow().arrow() as *const JSObject) {
            ResultsCache::enter(
                isolate,
                subject,
                DirectHandle::<Object>::from_direct_handle(pattern),
                elements,
                DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase<Factory>)),
                ResultsCacheType::STRING_SPLIT_SUBSTRINGS,
            );
        }
    }
    truncate_regexp_indices_list(isolate);
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn regexp_exec(
    isolate: *mut Isolate,
    regexp_data: DirectHandle<RegExpData>,
    subject: DirectHandle<String>,
    index: i32,
    result_offsets_vector: *mut i32,
    result_offsets_vector_length: u32,
) -> optional<i32> {
    // Due to the way the JS calls are constructed this must be less than the
    // length of a string, i.e. it is always a Smi.  We check anyway for security.
    check_le_2!(0, index, c"0 <= index");
    let _cmp = cmp_ge_impl_u32_i32(String::length(subject.arrow().arrow().arrow()), index);
    rt::check!(_cmp, v8_fatal, c"subject->length() >= index");
    StatsCounter::increment(Counters::regexp_entry_runtime(Isolate::counters(isolate)), 1);
    RegExp::exec_(isolate, regexp_data, subject, index, result_offsets_vector, result_offsets_vector_length)
}

pub unsafe fn experimental_oneshot_exec(
    isolate: *mut Isolate,
    regexp_data: DirectHandle<RegExpData>,
    subject: DirectHandle<String>,
    index: i32,
    result_offsets_vector: *mut i32,
    result_offsets_vector_length: u32,
) -> optional<i32> {
    let _cmp = cmp_ge_impl_u32_i32(
        result_offsets_vector_length,
        JSRegExp::registers_for_capture_count(RegExpData::capture_count(regexp_data.arrow().arrow().arrow())),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"result_offsets_vector_length >= JSRegExp::RegistersForCaptureCount(regexp_data->capture_count())"
    );
    // Due to the way the JS calls are constructed this must be less than the
    // length of a string, i.e. it is always a Smi.  We check anyway for security.
    check_le_2!(0, index, c"0 <= index");
    let _cmp = cmp_ge_impl_u32_i32(String::length(subject.arrow().arrow().arrow()), index);
    rt::check!(_cmp, v8_fatal, c"subject->length() >= index");
    StatsCounter::increment(Counters::regexp_entry_runtime(Isolate::counters(isolate)), 1);
    RegExp::experimental_oneshot_exec(
        isolate,
        regexp_data,
        subject,
        index,
        result_offsets_vector,
        result_offsets_vector_length,
    )
}

pub unsafe fn runtime_regexp_exec(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_regexp_exec_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_exec_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp_data =
        DirectHandle::<RegExpData>::from_handle(sbx_cast_trusted_object::<RegExpData, CastTraitsRegExpData>(
            trusted_cast::<Handle<Object>, Handle<TrustedObject>, TrustedObject, Object>(args.at::<Object>(0)),
        ));
    let subject = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let mut index: i32 = 0;
    check!(Object::to_int32_object(args.index(2), &raw mut index), c"Object::ToInt32(args[2], &index)");
    let mut result_offsets_vector_length: u32 = 0;
    check!(
        Object::to_uint32(args.index(3), &raw mut result_offsets_vector_length),
        c"Object::ToUint32(args[3], &result_offsets_vector_length)"
    );
    // This untagged arg must be passed as an implicit arg.
    let result_offsets_vector =
        IsolateData::regexp_exec_vector_argument(Isolate::isolate_data_mut(isolate)) as *mut i32;
    let mut result =
        regexp_exec(isolate, regexp_data, subject, index, result_offsets_vector, result_offsets_vector_length);
    if !result.to_bool() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(Smi::from_int(*optional::<i32>::value_mut(&raw mut result)).base)
}

pub unsafe fn runtime_regexp_grow_regexp_match_info(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_regexp_grow_regexp_match_info_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_grow_regexp_match_info_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let match_info = DirectHandle::<RegExpMatchInfo>::from_handle(args.at::<RegExpMatchInfo>(0));
    let mut register_count: i32 = 0;
    check!(
        Object::to_int32_object(args.index(1), &raw mut register_count),
        c"Object::ToInt32(args[1], &register_count)"
    );
    // We never pass anything besides the global last_match_info.
    let result =
        RegExpMatchInfo::reserve_captures(isolate, match_info, JSRegExp::capture_count_for_registers(register_count));
    if result.deref().base.base.ne(match_info.deref().base.base) {
        Context::set_regexp_last_match_info(
            Isolate::native_context(isolate).arrow().arrow() as *mut Context,
            result.deref(),
        );
    }
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_regexp_experimental_oneshot_exec(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_regexp_experimental_oneshot_exec_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_experimental_oneshot_exec_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp_data =
        DirectHandle::<RegExpData>::from_handle(sbx_cast_trusted_object::<RegExpData, CastTraitsRegExpData>(
            trusted_cast::<Handle<Object>, Handle<TrustedObject>, TrustedObject, Object>(args.at::<Object>(0)),
        ));
    let subject = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let mut index: i32 = 0;
    check!(Object::to_int32_object(args.index(2), &raw mut index), c"Object::ToInt32(args[2], &index)");
    let mut result_offsets_vector_length: u32 = 0;
    check!(
        Object::to_uint32(args.index(3), &raw mut result_offsets_vector_length),
        c"Object::ToUint32(args[3], &result_offsets_vector_length)"
    );
    // This untagged arg must be passed as an implicit arg.
    let result_offsets_vector =
        IsolateData::regexp_exec_vector_argument(Isolate::isolate_data_mut(isolate)) as *mut i32;
    let mut result = experimental_oneshot_exec(
        isolate,
        regexp_data,
        subject,
        index,
        result_offsets_vector,
        result_offsets_vector_length,
    );
    if !result.to_bool() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(Smi::from_int(*optional::<i32>::value_mut(&raw mut result)).base)
}

pub unsafe fn runtime_regexp_build_indices(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_regexp_build_indices_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_build_indices_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp = DirectHandle::<JSRegExp>::from_handle(args.at::<JSRegExp>(0));
    let match_info = DirectHandle::<RegExpMatchInfo>::from_handle(args.at::<RegExpMatchInfo>(1));
    TaggedObject::from_tagged_impl(
        JSRegExpResultIndices::build_indices(
            isolate,
            match_info,
            direct_handle_tagged::<Tagged<RegExpData>, RegExpData>(
                JSRegExp::data(regexp.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
                isolate,
            ),
        )
        .deref()
        .base
        .base,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchInfoBackedMatch {
    pub base: StringMatch,
    pub isolate: *mut Isolate,
    pub subject: DirectHandle<String>,
    pub match_info: DirectHandle<RegExpMatchInfo>,
    pub has_named_captures: bool,
    pub capture_name_map: DirectHandle<TrustedFixedArray>,
}

impl MatchInfoBackedMatch {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringMatch::destroy(this as *mut StringMatch); }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        regexp: DirectHandle<JSRegExp>,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String>,
        match_info: DirectHandle<RegExpMatchInfo>,
    ) -> Self {
        let mut this = Self {
            base: StringMatch::new(),
            isolate,
            subject: DirectHandle::<String>::new(),
            match_info,
            has_named_captures: false,
            capture_name_map: DirectHandle::<TrustedFixedArray>::new(),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const MATCH_INFO_BACKED_MATCH_VTABLE.0.0.slots as *const rt::Table;
        this.subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
        if RegExpData::type_supports_captures(RegExpData::type_tag(regexp_data.arrow().arrow().arrow())) {
            let re_data = trusted_cast::<DirectHandle<RegExpData>, DirectHandle<IrRegExpData>, IrRegExpData, RegExpData>(
                regexp_data,
            );
            this.has_named_captures = IrRegExpData::has_capture_name_map(re_data.arrow().arrow().arrow());
            if this.has_named_captures {
                this.capture_name_map = direct_handle_tagged::<Tagged<TrustedFixedArray>, TrustedFixedArray>(
                    IrRegExpData::capture_name_map(re_data.arrow().arrow().arrow()),
                    isolate,
                );
            }
        } else {
            this.has_named_captures = false;
        }
        this
    }

    #[inline]
    pub unsafe fn get_match(this: *mut Self) -> DirectHandle<String> {
        DirectHandle::<String>::from_handle(Utils::generic_capture_getter(
            (*this).isolate,
            (*this).match_info,
            0,
            std::ptr::null_mut::<bool>(),
        ))
    }

    #[inline]
    pub unsafe fn get_prefix(this: *mut Self) -> DirectHandle<String> {
        let match_start = RegExpMatchInfo::capture((*this).match_info.arrow().arrow().arrow(), 0);
        Factory::new_sub_string_direct_handle(Isolate::factory((*this).isolate), (*this).subject, 0, match_start as u32)
    }

    #[inline]
    pub unsafe fn get_suffix(this: *mut Self) -> DirectHandle<String> {
        let match_end = RegExpMatchInfo::capture((*this).match_info.arrow().arrow().arrow(), 1);
        Factory::new_sub_string_direct_handle(
            Isolate::factory((*this).isolate),
            (*this).subject,
            match_end as u32,
            String::length((*this).subject.arrow().arrow().arrow()),
        )
    }

    #[inline]
    pub unsafe fn has_named_captures(this: *mut Self) -> bool { (*this).has_named_captures }

    #[inline]
    pub unsafe fn capture_count(this: *mut Self) -> i32 {
        RegExpMatchInfo::number_of_capture_registers((*this).match_info.arrow().arrow().arrow()) / 2
    }

    #[inline]
    pub unsafe fn get_capture(this: *mut Self, i: i32, capture_exists: *mut bool) -> MaybeDirectHandle<String> {
        let capture_obj = DirectHandle::<Object>::from_handle_string(Utils::generic_capture_getter(
            (*this).isolate,
            (*this).match_info,
            i,
            capture_exists,
        ));
        if *capture_exists {
            Object::to_string_object_direct_handle((*this).isolate, capture_obj)
        } else {
            MaybeDirectHandle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ))
        }
    }

    #[inline]
    pub unsafe fn get_named_capture(
        this: *mut Self,
        name: DirectHandle<String>,
        state: *mut CaptureState,
    ) -> MaybeDirectHandle<String> {
        let mut capture_index: i32 = 0;
        let mut capture_name_map_index: i32 = 0;
        loop {
            capture_index = lookup_named_capture::<GetNamedCaptureClosure>(
                GetNamedCaptureClosure { name },
                (*this).capture_name_map.deref(),
                &raw mut capture_name_map_index,
            );
            if capture_index == -1 {
                *state = CaptureState::UNMATCHED;
                return MaybeDirectHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                ));
            }
            if Utils::is_matched_capture((*this).match_info.deref(), capture_index) {
                let mut capture_value = DirectHandle::<String>::new();
                if !Object::to_string::<String>(
                    (*this).isolate,
                    Utils::generic_capture_getter(
                        (*this).isolate,
                        (*this).match_info,
                        capture_index,
                        std::ptr::null_mut::<bool>(),
                    ),
                )
                .to_direct_handle(&raw mut capture_value)
                {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                *state = CaptureState::MATCHED;
                return MaybeDirectHandle::from_direct_handle(capture_value);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNamedCaptureClosure {
    pub name: DirectHandle<String>,
}

impl GetNamedCaptureClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, capture_name: Tagged<String>) -> bool {
        String::equals(capture_name.arrow(), (*this).name.deref())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchInfoBackedMatchVtable {
    pub get_match: unsafe fn(*mut MatchInfoBackedMatch) -> DirectHandle<String>,
    pub get_prefix: unsafe fn(*mut MatchInfoBackedMatch) -> DirectHandle<String>,
    pub get_suffix: unsafe fn(*mut MatchInfoBackedMatch) -> DirectHandle<String>,
    pub capture_count: unsafe fn(*mut MatchInfoBackedMatch) -> i32,
    pub has_named_captures: unsafe fn(*mut MatchInfoBackedMatch) -> bool,
    pub get_capture: unsafe fn(*mut MatchInfoBackedMatch, i32, *mut bool) -> MaybeDirectHandle<String>,
    pub get_named_capture: unsafe fn(*mut MatchInfoBackedMatch, usize, *mut CaptureState) -> MaybeDirectHandle<String>,
    pub destroy: unsafe fn(*mut MatchInfoBackedMatch),
    pub delete: unsafe fn(*mut MatchInfoBackedMatch),
}

pub static MATCH_INFO_BACKED_MATCH_VTABLE: rt::Const<(rt::VTable<MatchInfoBackedMatchVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatchInfoBackedMatchVtable {
            get_match: MatchInfoBackedMatch::get_match,
            get_prefix: MatchInfoBackedMatch::get_prefix,
            get_suffix: MatchInfoBackedMatch::get_suffix,
            capture_count: MatchInfoBackedMatch::capture_count,
            has_named_captures: MatchInfoBackedMatch::has_named_captures,
            get_capture: MatchInfoBackedMatch::get_capture,
            get_named_capture: |p0, p1, p2| unsafe {
                MatchInfoBackedMatch::get_named_capture(p0, rt::same_bytes(p1), p2)
            },
            destroy: MatchInfoBackedMatch::destroy,
            delete: |p0| unsafe {
                MatchInfoBackedMatch::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Call for GetNamedCaptureClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, capture_name: Tagged<String>) -> bool {
        GetNamedCaptureClosure::call(this, capture_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorBackedMatch {
    pub base: StringMatch,
    pub isolate: *mut Isolate,
    pub subject: DirectHandle<String>,
    pub match_: DirectHandle<String>,
    pub match_position: u32,
    pub captures: Vector<DirectHandle<Object>>,
    pub has_named_captures: bool,
    pub groups_obj: DirectHandle<JSReceiver>,
}

impl VectorBackedMatch {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringMatch::destroy(this as *mut StringMatch); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        subject: DirectHandle<String>,
        match_: DirectHandle<String>,
        match_position: u32,
        captures: Vector<DirectHandle<Object>>,
        groups_obj: DirectHandle<Object>,
    ) {
        *(this as *mut StringMatch) = StringMatch::new();
        *(this as *mut *const rt::Table) = &raw const VECTOR_BACKED_MATCH_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).subject = DirectHandle::<String>::new();
        (*this).match_ = match_;
        (*this).match_position = match_position;
        (*this).captures = captures;
        (*this).groups_obj = DirectHandle::<JSReceiver>::new();
        (*this).subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
        (*this).has_named_captures = !is_undefined_object(groups_obj.deref_object());
        if (*this).has_named_captures {
            (*this).groups_obj = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(groups_obj);
        }
    }

    #[inline]
    pub unsafe fn get_match(this: *mut Self) -> DirectHandle<String> { (*this).match_ }

    #[inline]
    pub unsafe fn get_prefix(this: *mut Self) -> DirectHandle<String> {
        // match_position and match_ are user-controlled, hence we manually clamp
        // the index here.
        let end = String::length((*this).subject.arrow().arrow().arrow()).min((*this).match_position);
        Factory::new_sub_string_direct_handle(Isolate::factory((*this).isolate), (*this).subject, 0, end)
    }

    #[inline]
    pub unsafe fn get_suffix(this: *mut Self) -> DirectHandle<String> {
        // match_position and match_ are user-controlled, hence we manually clamp
        // the index here.
        let start = String::length((*this).subject.arrow().arrow().arrow())
            .min((*this).match_position.wrapping_add(String::length((*this).match_.arrow().arrow().arrow())));
        Factory::new_sub_string_direct_handle(
            Isolate::factory((*this).isolate),
            (*this).subject,
            start,
            String::length((*this).subject.arrow().arrow().arrow()),
        )
    }

    #[inline]
    pub unsafe fn has_named_captures(this: *mut Self) -> bool { (*this).has_named_captures }

    #[inline]
    pub unsafe fn capture_count(this: *mut Self) -> i32 { (*this).captures.length() }

    #[inline]
    pub unsafe fn get_capture(this: *mut Self, i: i32, capture_exists: *mut bool) -> MaybeDirectHandle<String> {
        let capture_obj = *(*this).captures.index(i as usize);
        if is_undefined_object(capture_obj.deref_object()) {
            *capture_exists = false;
            return MaybeDirectHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
        }
        *capture_exists = true;
        Object::to_string_object_direct_handle((*this).isolate, capture_obj)
    }

    #[inline]
    pub unsafe fn get_named_capture(
        this: *mut Self,
        name: DirectHandle<String>,
        state: *mut CaptureState,
    ) -> MaybeDirectHandle<String> {
        // Strings representing integer indices are not valid identifiers (and
        // therefore not valid capture names).
        let mut unused: usize = 0;
        if String::as_integer_index(name.arrow().arrow().arrow(), &raw mut unused) {
            *state = CaptureState::UNMATCHED;
            return MaybeDirectHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let mut capture_obj = DirectHandle::<Object>::new();
        if !Object::get_property_isolate(
            (*this).isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver((*this).groups_obj),
            DirectHandle::<Name>::from_direct_handle(name),
        )
        .to_direct_handle(&raw mut capture_obj)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_undefined_object(capture_obj.deref_object()) {
            *state = CaptureState::UNMATCHED;
            MaybeDirectHandle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ))
        } else {
            *state = CaptureState::MATCHED;
            Object::to_string_object_direct_handle((*this).isolate, capture_obj)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorBackedMatchVtable {
    pub get_match: unsafe fn(*mut VectorBackedMatch) -> DirectHandle<String>,
    pub get_prefix: unsafe fn(*mut VectorBackedMatch) -> DirectHandle<String>,
    pub get_suffix: unsafe fn(*mut VectorBackedMatch) -> DirectHandle<String>,
    pub capture_count: unsafe fn(*mut VectorBackedMatch) -> i32,
    pub has_named_captures: unsafe fn(*mut VectorBackedMatch) -> bool,
    pub get_capture: unsafe fn(*mut VectorBackedMatch, i32, *mut bool) -> MaybeDirectHandle<String>,
    pub get_named_capture: unsafe fn(*mut VectorBackedMatch, usize, *mut CaptureState) -> MaybeDirectHandle<String>,
    pub destroy: unsafe fn(*mut VectorBackedMatch),
    pub delete: unsafe fn(*mut VectorBackedMatch),
}

pub static VECTOR_BACKED_MATCH_VTABLE: rt::Const<(rt::VTable<VectorBackedMatchVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VectorBackedMatchVtable {
            get_match: VectorBackedMatch::get_match,
            get_prefix: VectorBackedMatch::get_prefix,
            get_suffix: VectorBackedMatch::get_suffix,
            capture_count: VectorBackedMatch::capture_count,
            has_named_captures: VectorBackedMatch::has_named_captures,
            get_capture: VectorBackedMatch::get_capture,
            get_named_capture: |p0, p1, p2| unsafe { VectorBackedMatch::get_named_capture(p0, rt::same_bytes(p1), p2) },
            destroy: VectorBackedMatch::destroy,
            delete: |p0| unsafe {
                VectorBackedMatch::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

/// Create the groups object (see also the RegExp result creation in
/// RegExpBuiltinsAssembler::construct_new_result_from_match_info).
/// TODO(42203211): We cannot simply pass a std::function here, as the closure
/// may contain direct handles and they cannot be stored off-stack.
pub unsafe fn construct_named_capture_groups_object<FunctionType: Copy>(
    isolate: *mut Isolate,
    capture_map: DirectHandle<TrustedFixedArray>,
    f_get_capture: *const FunctionType,
) -> DirectHandle<JSObject>
where
    FunctionType: Call_2,
{
    let groups =
        DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(Isolate::factory(isolate)));
    let named_capture_count = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
        capture_map.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
    )) >> 1;
    for i in 0..named_capture_count {
        let name_ix = i * 2;
        let index_ix = i * 2 + 1;
        let capture_name = DirectHandle::<String>::with_object(
            cast::<TaggedObject, Tagged<String>, String, Object>(TaggedArrayBaseTrustedFixedArray::get(
                capture_map.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                name_ix,
            )),
            isolate,
        );
        let capture_ix = Smi::to_int(TaggedArrayBaseTrustedFixedArray::get(
            capture_map.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
            index_ix,
        ));
        let capture_value = DirectHandle::<Object>::with_object_object(
            <FunctionType as Call_2>::call(f_get_capture, capture_ix),
            isolate,
        );
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(groups),
                DirectHandle::<Name>::from_direct_handle(capture_name),
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(groups),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        if LookupIterator::is_found(it) {
            if !is_undefined_object(capture_value.deref_object()) {
                check!(
                    Maybe::<bool>::to_checked(&Object::set_data_property(it, capture_value)),
                    c"Object::SetDataProperty(&it, capture_value).ToChecked()"
                );
            }
        } else {
            check!(Object::add_data_property(it, capture_value, NONE, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError), StoreOrigin::Named, EnforceDefineSemantics::Set).is_just(), c"Object::AddDataProperty(&it, capture_value, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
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
pub unsafe fn copy_matches(
    isolate: *mut Isolate,
    matches: DirectHandle<FixedArray>,
    has_named_captures: bool,
    capture_count: i32,
) -> DirectHandle<FixedArray> {
    let copy = DirectHandle::<FixedArray>::from_handle(Factory::copy_fixed_array_with_map(
        Isolate::factory(isolate),
        matches,
        DirectHandle::<Map>::from_handle(FactoryBase::<Factory>::fixed_array_map(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        AllocationType::Young,
    ));
    if !has_named_captures {
        return copy;
    }
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        copy.arrow().arrow().arrow() as *const FixedArrayBase,
    ));
    for i in 0..length {
        // Subject slices are encoded as smis; only matches carry captures.
        if !is_js_array(<TaggedArrayBase<FixedArray, Object>>::get(
            copy.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i,
        )) {
            continue;
        }
        let elements = DirectHandle::<FixedArray>::with_object(
            cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
                cast::<TaggedObject, Tagged<JSArray>, JSArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    copy.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ))
                .arrow() as *const JSObject,
            )),
            isolate,
        );
        let new_elements = DirectHandle::<FixedArray>::from_handle(Factory::copy_fixed_array_with_map(
            Isolate::factory(isolate),
            elements,
            DirectHandle::<Map>::from_handle(FactoryBase::<Factory>::fixed_array_map(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            AllocationType::Young,
        ));
        // The groups object is appended last, after match, captures, index and
        // subject. get_argc_for_replace_callable counts the match itself as a capture.
        let groups_index = (*StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            new_elements.arrow().arrow().arrow() as *const FixedArrayBase,
        )))
        .wrapping_sub(1);
        let groups = DirectHandle::<JSObject>::with_object(
            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                new_elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                groups_index,
            )),
            isolate,
        );
        let groups_copy =
            DirectHandle::<JSObject>::from_handle(Factory::copy_js_object(Isolate::factory(isolate), groups));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            new_elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            groups_index,
            TaggedObject::from_tagged_impl(groups_copy.deref().base.base),
            DEFAULT_MODE,
        );
        let new_match = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(new_elements),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            copy.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            TaggedObject::from_tagged_impl(new_match.deref().base.base),
            DEFAULT_MODE,
        );
    }
    copy
}

/// Returns whether the argument arrays in the cached {matches} were created in
/// {native_context}.
pub unsafe fn cached_matches_belong_to(matches: Tagged<FixedArray>, native_context: Tagged<NativeContext>) -> bool {
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        matches.arrow() as *const FixedArrayBase
    ));
    for i in 0..length {
        let match_ = <TaggedArrayBase<FixedArray, Object>>::get(
            matches.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i,
        );
        if !is_js_array(match_) {
            continue;
        }
        return eq_x_v_tagged::<NativeContext>(
            &JSReceiver::get_creation_context(
                cast::<TaggedObject, Tagged<JSArray>, JSArray, Object>(match_).arrow() as *const JSReceiver
            ),
            &raw const native_context,
        );
    }
    // Entries are only created when there is at least one match.
    unreachable!()
}

/// Only called from runtime_regexp_exec_multiple so it doesn't need to maintain
/// separate last match info.  See comment on that function.
pub unsafe fn search_regexp_multiple_no_has_capture(
    isolate: *mut Isolate,
    subject: DirectHandle<String>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    last_match_array: DirectHandle<RegExpMatchInfo>,
) -> TaggedUnion<UnionNullExceptionHole> {
    // Force tier up to native code for global replaces. The global replace is
    // implemented differently for native code and bytecode execution, where the
    // native code expects an array to store all the matches, and the bytecode
    // matches one at a time, so it's easier to tier-up to native code from the
    // start.
    if (*V8_FLAGS.p()).regexp_tier_up.to_bool()
        && matches!(RegExpData::type_tag(regexp_data.arrow().arrow().arrow()), RegExpDataType::IRREGEXP)
    {
        IrRegExpData::mark_tier_up_for_next_exec(
            trusted_cast::<DirectHandle<RegExpData>, DirectHandle<IrRegExpData>, IrRegExpData, RegExpData>(regexp_data)
                .arrow()
                .arrow()
                .arrow(),
        );
        if FlagValues::TRACE_REGEXP_TIER_UP.to_bool() {
            print_f(
                c"Forcing tier-up of JSRegExp object %p in SearchRegExpMultiple\n".as_ptr(),
                rt::va!(HeapObject::ptr(regexp.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void),
            );
        }
    }
    let capture_count = RegExpData::capture_count(regexp_data.arrow().arrow().arrow());
    let subject_length = String::length(subject.arrow().arrow().arrow()) as i32;
    // has_capture can only be true for IrRegExp.
    let re_data = DirectHandle::<IrRegExpData>::new();
    let has_named_captures = false;
    if subject_length > MIN_LENGTH_TO_CACHE {
        let mut last_match_cache = <Tagged<FixedArray>>::new();
        let cached_answer = ResultsCache::lookup(
            Isolate::heap(isolate),
            subject.deref(),
            TaggedObject::from_tagged_impl(RegExpData::wrapper(regexp_data.arrow().arrow().arrow()).base.base),
            &raw mut last_match_cache,
            ResultsCacheType::REGEXP_MULTIPLE_INDICES,
        );
        if is_fixed_array(cached_answer) {
            let cached_answer_array = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(cached_answer);
            // An entry from another native context is a miss.
            {
                let capture_registers = JSRegExp::registers_for_capture_count(capture_count);
                rt::scoped!(
                    UniquePtrI32ArrayI32,
                    last_match = UniquePtrI32ArrayI32::with_ptr(rt::operator_new(rt::array_size::<i32>(
                        capture_registers as usize,
                        0
                    )) as *mut i32)
                );
                let raw_last_match = last_match.get();
                for i in 0..capture_registers {
                    *raw_last_match.offset(i as isize) = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                        last_match_cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i as u32,
                    ));
                }
                let cached_fixed_array = DirectHandle::<FixedArray>::with_object(cached_answer_array, isolate);
                // The cache FixedArray is a COW-array and we need to return a copy.
                let copied_fixed_array = copy_matches(isolate, cached_fixed_array, has_named_captures, capture_count);
                RegExp::set_last_match_info(isolate, last_match_array, subject, capture_count, raw_last_match);
                return <TaggedUnion<UnionNullExceptionHole>>::from_tagged::<FixedArray>(copied_fixed_array.deref());
            }
        }
    }
    rt::object!(
        runner = GlobalExecRunner::construct(
            direct_handle_tagged::<Tagged<RegExpData>, RegExpData>(regexp_data.deref(), isolate),
            subject,
            isolate
        )
    );
    if GlobalExecRunner::has_exception(runner) {
        return <TaggedUnion<UnionNullExceptionHole>>::from_tagged_read_only::<ExceptionHole>(
            ReadOnlyRoots::from_isolate(isolate).exception(),
        );
    }
    let mut builder = FixedArrayBuilder::lazy(isolate);
    // Position to search from.
    let mut match_start: i32 = -1;
    let mut match_end: i32 = 0;
    let mut first = true;
    // Two smis before and after the match, for very long strings.
    let mut capture_map = DirectHandle::<TrustedFixedArray>::new();
    if has_named_captures {
        capture_map = direct_handle_tagged::<Tagged<TrustedFixedArray>, TrustedFixedArray>(
            IrRegExpData::capture_name_map(re_data.arrow().arrow().arrow()),
            isolate,
        );
    }
    loop {
        let current_match = GlobalExecRunner::fetch_next(runner);
        if current_match.is_null() {
            break;
        }
        match_start = *current_match.add(0);
        FixedArrayBuilder::ensure_capacity(&raw mut builder, isolate, MAX_BUILDER_ENTRIES_PER_REGEXP_MATCH);
        if match_end < match_start {
            ReplacementStringBuilder::add_subject_slice_fixed_array_builder(&raw mut builder, match_end, match_start);
        }
        match_end = *current_match.add(1);
        {
            // Avoid accumulating new handles inside loop.
            let _temp_scope = rt::scoped(HandleScope::new(isolate));
            let match_: DirectHandle<String>;
            if !first {
                match_ = DirectHandle::<String>::from_handle(Factory::new_proper_sub_string(
                    Isolate::factory(isolate),
                    subject,
                    match_start as u32,
                    match_end as u32,
                ));
            } else {
                match_ = Factory::new_sub_string_direct_handle(
                    Isolate::factory(isolate),
                    subject,
                    match_start as u32,
                    match_end as u32,
                );
                first = false;
            }
            FixedArrayBuilder::add(&raw mut builder, TaggedObject::from_tagged_impl(match_.deref().base.base));
        }
    }
    if GlobalExecRunner::has_exception(runner) {
        return <TaggedUnion<UnionNullExceptionHole>>::from_tagged_read_only::<ExceptionHole>(
            ReadOnlyRoots::from_isolate(isolate).exception(),
        );
    }
    if match_start >= 0 {
        // Finished matching, with at least one match.
        if match_end < subject_length {
            ReplacementStringBuilder::add_subject_slice_fixed_array_builder(
                &raw mut builder,
                match_end,
                subject_length,
            );
        }
        RegExp::set_last_match_info(
            isolate,
            last_match_array,
            subject,
            capture_count,
            GlobalExecRunner::last_successful_match(runner),
        );
        if subject_length > MIN_LENGTH_TO_CACHE {
            // Store the last successful match into the array for caching.
            let capture_registers = JSRegExp::registers_for_capture_count(capture_count);
            let mut last_match_cache =
                DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    capture_registers as u32,
                    AllocationType::Young,
                    AllocationHint::new(),
                ));
            let mut last_match = GlobalExecRunner::last_successful_match(runner);
            for i in 0..capture_registers {
                <TaggedArrayBase<FixedArray, Object>>::set(
                    last_match_cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    Smi::from_int(*last_match.offset(i as isize)),
                );
            }
            let result_fixed_array = FixedArray::right_trim_or_empty_direct_handle(
                isolate,
                FixedArrayBuilder::array(&raw mut builder),
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBuilder::length(&raw mut builder)),
            );
            // Cache the result and copy the FixedArray into a COW array. The copy
            // must be deep, or the entry would share its groups objects with the
            // array returned below.
            let copied_fixed_array = copy_matches(isolate, result_fixed_array, has_named_captures, capture_count);
            ResultsCache::enter(
                isolate,
                subject,
                DirectHandle::<Object>::from_direct_handle_regexp_data_wrapper(direct_handle_tagged::<
                    Tagged<RegExpDataWrapper>,
                    RegExpDataWrapper,
                >(
                    RegExpData::wrapper(regexp_data.arrow().arrow().arrow()),
                    isolate,
                )),
                copied_fixed_array,
                last_match_cache,
                ResultsCacheType::REGEXP_MULTIPLE_INDICES,
            );
        }
        <TaggedUnion<UnionNullExceptionHole>>::from_tagged::<FixedArray>(
            FixedArrayBuilder::array(&raw mut builder).deref(),
        )
    } else {
        // No matches at all.
        <TaggedUnion<UnionNullExceptionHole>>::from_tagged_read_only::<Null>(
            ReadOnlyRoots::from_isolate(isolate).null_value(),
        )
    }
}

pub unsafe fn search_regexp_multiple_has_capture(
    isolate: *mut Isolate,
    subject: DirectHandle<String>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    last_match_array: DirectHandle<RegExpMatchInfo>,
) -> TaggedUnion<UnionNullExceptionHole> {
    // Force tier up to native code for global replaces. The global replace is
    // implemented differently for native code and bytecode execution, where the
    // native code expects an array to store all the matches, and the bytecode
    // matches one at a time, so it's easier to tier-up to native code from the
    // start.
    if (*V8_FLAGS.p()).regexp_tier_up.to_bool()
        && matches!(RegExpData::type_tag(regexp_data.arrow().arrow().arrow()), RegExpDataType::IRREGEXP)
    {
        IrRegExpData::mark_tier_up_for_next_exec(
            trusted_cast::<DirectHandle<RegExpData>, DirectHandle<IrRegExpData>, IrRegExpData, RegExpData>(regexp_data)
                .arrow()
                .arrow()
                .arrow(),
        );
        if FlagValues::TRACE_REGEXP_TIER_UP.to_bool() {
            print_f(
                c"Forcing tier-up of JSRegExp object %p in SearchRegExpMultiple\n".as_ptr(),
                rt::va!(HeapObject::ptr(regexp.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void),
            );
        }
    }
    let capture_count = RegExpData::capture_count(regexp_data.arrow().arrow().arrow());
    let subject_length = String::length(subject.arrow().arrow().arrow()) as i32;
    // has_capture can only be true for IrRegExp.
    let re_data =
        trusted_cast::<DirectHandle<RegExpData>, DirectHandle<IrRegExpData>, IrRegExpData, RegExpData>(regexp_data);
    let has_named_captures = IrRegExpData::has_capture_name_map(re_data.arrow().arrow().arrow());
    if subject_length > MIN_LENGTH_TO_CACHE {
        let mut last_match_cache = <Tagged<FixedArray>>::new();
        let cached_answer = ResultsCache::lookup(
            Isolate::heap(isolate),
            subject.deref(),
            TaggedObject::from_tagged_impl(RegExpData::wrapper(regexp_data.arrow().arrow().arrow()).base.base),
            &raw mut last_match_cache,
            ResultsCacheType::REGEXP_MULTIPLE_INDICES,
        );
        if is_fixed_array(cached_answer) {
            let cached_answer_array = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(cached_answer);
            // An entry from another native context is a miss.
            if cached_matches_belong_to(cached_answer_array, Isolate::raw_native_context(isolate)) {
                let capture_registers = JSRegExp::registers_for_capture_count(capture_count);
                rt::scoped!(
                    UniquePtrI32ArrayI32,
                    last_match = UniquePtrI32ArrayI32::with_ptr(rt::operator_new(rt::array_size::<i32>(
                        capture_registers as usize,
                        0
                    )) as *mut i32)
                );
                let raw_last_match = last_match.get();
                for i in 0..capture_registers {
                    *raw_last_match.offset(i as isize) = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                        last_match_cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i as u32,
                    ));
                }
                let cached_fixed_array = DirectHandle::<FixedArray>::with_object(cached_answer_array, isolate);
                // The cache FixedArray is a COW-array and we need to return a copy.
                let copied_fixed_array = copy_matches(isolate, cached_fixed_array, has_named_captures, capture_count);
                RegExp::set_last_match_info(isolate, last_match_array, subject, capture_count, raw_last_match);
                return <TaggedUnion<UnionNullExceptionHole>>::from_tagged::<FixedArray>(copied_fixed_array.deref());
            }
        }
    }
    rt::object!(
        runner = GlobalExecRunner::construct(
            direct_handle_tagged::<Tagged<RegExpData>, RegExpData>(regexp_data.deref(), isolate),
            subject,
            isolate
        )
    );
    if GlobalExecRunner::has_exception(runner) {
        return <TaggedUnion<UnionNullExceptionHole>>::from_tagged_read_only::<ExceptionHole>(
            ReadOnlyRoots::from_isolate(isolate).exception(),
        );
    }
    let mut builder = FixedArrayBuilder::lazy(isolate);
    // Position to search from.
    let mut match_start: i32 = -1;
    let mut match_end: i32 = 0;
    let mut first = true;
    // Two smis before and after the match, for very long strings.
    let mut capture_map = DirectHandle::<TrustedFixedArray>::new();
    if has_named_captures {
        capture_map = direct_handle_tagged::<Tagged<TrustedFixedArray>, TrustedFixedArray>(
            IrRegExpData::capture_name_map(re_data.arrow().arrow().arrow()),
            isolate,
        );
    }
    loop {
        let current_match = GlobalExecRunner::fetch_next(runner);
        if current_match.is_null() {
            break;
        }
        match_start = *current_match.add(0);
        FixedArrayBuilder::ensure_capacity(&raw mut builder, isolate, MAX_BUILDER_ENTRIES_PER_REGEXP_MATCH);
        if match_end < match_start {
            ReplacementStringBuilder::add_subject_slice_fixed_array_builder(&raw mut builder, match_end, match_start);
        }
        match_end = *current_match.add(1);
        {
            // Avoid accumulating new handles inside loop.
            let _temp_scope = rt::scoped(HandleScope::new(isolate));
            let match_: DirectHandle<String>;
            if !first {
                match_ = DirectHandle::<String>::from_handle(Factory::new_proper_sub_string(
                    Isolate::factory(isolate),
                    subject,
                    match_start as u32,
                    match_end as u32,
                ));
            } else {
                match_ = Factory::new_sub_string_direct_handle(
                    Isolate::factory(isolate),
                    subject,
                    match_start as u32,
                    match_end as u32,
                );
                first = false;
            }
            // Arguments array to replace function is match, captures, index and
            // subject. If the RegExp contains named captures, they are also passed
            // as the last argument. get_argc_for_replace_callable counts the match
            // itself as a capture, and cannot overflow here because MAX_CAPTURES
            // is well below Code::MAX_ARGUMENTS.
            let argc = get_argc_for_replace_callable(capture_count.wrapping_add(1) as u32, has_named_captures);
            let elements = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                argc,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let mut cursor: i32 = 0;
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                cursor as u32,
                TaggedObject::from_tagged_impl(match_.deref().base.base),
                DEFAULT_MODE,
            );
            cursor = cursor.wrapping_add(1);
            let mut i: i32 = 1;
            while i <= capture_count {
                let start = *current_match.offset(i.wrapping_mul(2) as isize);
                if start >= 0 {
                    let end = *current_match.offset(i.wrapping_mul(2).wrapping_add(1) as isize);
                    let substring = Factory::new_sub_string_direct_handle(
                        Isolate::factory(isolate),
                        subject,
                        start as u32,
                        end as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        cursor as u32,
                        TaggedObject::from_tagged_impl(substring.deref().base.base),
                        DEFAULT_MODE,
                    );
                    cursor = cursor.wrapping_add(1);
                } else {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        cursor as u32,
                        TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                        ),
                        DEFAULT_MODE,
                    );
                    cursor = cursor.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            <TaggedArrayBase<FixedArray, Object>>::set(
                elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                cursor as u32,
                Smi::from_int(match_start),
            );
            cursor = cursor.wrapping_add(1);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                cursor as u32,
                TaggedObject::from_tagged_impl(subject.deref().base.base),
                DEFAULT_MODE,
            );
            cursor = cursor.wrapping_add(1);
            if has_named_captures {
                let groups = construct_named_capture_groups_object::<SearchRegExpMultipleClosure>(
                    isolate,
                    capture_map,
                    &SearchRegExpMultipleClosure { elements },
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    cursor as u32,
                    TaggedObject::from_tagged_impl(groups.deref().base.base),
                    DEFAULT_MODE,
                );
                cursor = cursor.wrapping_add(1);
            }
            FixedArrayBuilder::add(
                &raw mut builder,
                TaggedObject::from_tagged_impl(
                    Factory::new_js_array_with_elements(
                        Isolate::factory(isolate),
                        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(elements),
                        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                        AllocationType::Young,
                    )
                    .deref()
                    .base
                    .base,
                ),
            );
        }
    }
    if GlobalExecRunner::has_exception(runner) {
        return <TaggedUnion<UnionNullExceptionHole>>::from_tagged_read_only::<ExceptionHole>(
            ReadOnlyRoots::from_isolate(isolate).exception(),
        );
    }
    if match_start >= 0 {
        // Finished matching, with at least one match.
        if match_end < subject_length {
            ReplacementStringBuilder::add_subject_slice_fixed_array_builder(
                &raw mut builder,
                match_end,
                subject_length,
            );
        }
        RegExp::set_last_match_info(
            isolate,
            last_match_array,
            subject,
            capture_count,
            GlobalExecRunner::last_successful_match(runner),
        );
        if subject_length > MIN_LENGTH_TO_CACHE {
            // Store the last successful match into the array for caching.
            let capture_registers = JSRegExp::registers_for_capture_count(capture_count);
            let mut last_match_cache =
                DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    capture_registers as u32,
                    AllocationType::Young,
                    AllocationHint::new(),
                ));
            let mut last_match = GlobalExecRunner::last_successful_match(runner);
            for i in 0..capture_registers {
                <TaggedArrayBase<FixedArray, Object>>::set(
                    last_match_cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    Smi::from_int(*last_match.offset(i as isize)),
                );
            }
            let result_fixed_array = FixedArray::right_trim_or_empty_direct_handle(
                isolate,
                FixedArrayBuilder::array(&raw mut builder),
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBuilder::length(&raw mut builder)),
            );
            // Cache the result and copy the FixedArray into a COW array. The copy
            // must be deep, or the entry would share its groups objects with the
            // array returned below.
            let copied_fixed_array = copy_matches(isolate, result_fixed_array, has_named_captures, capture_count);
            ResultsCache::enter(
                isolate,
                subject,
                DirectHandle::<Object>::from_direct_handle_regexp_data_wrapper(direct_handle_tagged::<
                    Tagged<RegExpDataWrapper>,
                    RegExpDataWrapper,
                >(
                    RegExpData::wrapper(regexp_data.arrow().arrow().arrow()),
                    isolate,
                )),
                copied_fixed_array,
                last_match_cache,
                ResultsCacheType::REGEXP_MULTIPLE_INDICES,
            );
        }
        <TaggedUnion<UnionNullExceptionHole>>::from_tagged::<FixedArray>(
            FixedArrayBuilder::array(&raw mut builder).deref(),
        )
    } else {
        // No matches at all.
        <TaggedUnion<UnionNullExceptionHole>>::from_tagged_read_only::<Null>(
            ReadOnlyRoots::from_isolate(isolate).null_value(),
        )
    }
}

pub const MIN_LENGTH_TO_CACHE: i32 = 0x1000;

/// Two smis before and after the match, for very long strings.
pub const MAX_BUILDER_ENTRIES_PER_REGEXP_MATCH: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchRegExpMultipleClosure {
    pub elements: DirectHandle<FixedArray>,
}

impl SearchRegExpMultipleClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ix: i32) -> TaggedObject {
        <TaggedArrayBase<FixedArray, Object>>::get(
            (*this).elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            ix as u32,
        )
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, ix: i32) -> TaggedObject;
}

impl Call_2 for SearchRegExpMultipleClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, ix: i32) -> TaggedObject { SearchRegExpMultipleClosure::call(this, ix) }
}

/// Legacy implementation of RegExp.prototype[Symbol.replace] which
/// doesn't properly call the underlying exec method.
pub unsafe fn regexp_replace(
    isolate: *mut Isolate,
    regexp: DirectHandle<JSRegExp>,
    string: DirectHandle<String>,
    mut replace: DirectHandle<String>,
) -> MaybeDirectHandle<String> {
    // Functional fast-paths are dispatched directly by replace builtin.
    let factory = Isolate::factory(isolate);
    let flags = JSRegExp::flags(regexp.arrow().arrow().arrow()).to_u32() as i32;
    let global = (flags & JSRegExpFlag::Global as i32) != 0;
    let sticky = (flags & JSRegExpFlag::Sticky as i32) != 0;
    replace = String::flatten_isolate_string_direct_handle(isolate, replace, AllocationType::Young);
    let last_match_info = DirectHandle::<RegExpMatchInfo>::from_handle(Isolate::regexp_last_match_info(isolate));
    let data = DirectHandle::<RegExpData>::with_object(
        JSRegExp::data(regexp.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
        isolate,
    );
    if !global {
        // Non-global regexp search, string replace.

        let mut last_index: u32 = 0;
        if sticky {
            let mut last_index_obj = DirectHandle::<Object>::with_object_object(
                JSRegExp::last_index(regexp.arrow().arrow().arrow()),
                isolate,
            );
            if !Object::to_length(isolate, last_index_obj).to_direct_handle(&raw mut last_index_obj) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            last_index = positive_number_to_uint32(last_index_obj.deref_object());
        }
        let mut match_indices_obj = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base),
            isolate,
        );
        // A lastIndex exceeding the string length always returns null (signalling
        // failure) in RegExpBuiltinExec, thus we can skip the call.
        if last_index <= String::length(string.arrow().arrow().arrow()) {
            assign_return_on_exception_4!(
                &raw mut match_indices_obj,
                RegExp::exec_single(isolate, regexp, string, last_index as i32, last_match_info)
            );
        }
        if is_null_object(match_indices_obj.deref_object()) {
            if sticky {
                JSRegExp::set_last_index(
                    regexp.arrow().arrow().arrow(),
                    TaggedObject::from_tagged_impl(Smi::zero().base),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            return MaybeDirectHandle::from_direct_handle(string);
        }
        let match_indices =
            cast::<DirectHandle<Object>, DirectHandle<RegExpMatchInfo>, RegExpMatchInfo, Object>(match_indices_obj);
        let start_index = RegExpMatchInfo::capture(match_indices.arrow().arrow().arrow(), 0);
        let end_index = RegExpMatchInfo::capture(match_indices.arrow().arrow().arrow(), 1);
        if sticky {
            JSRegExp::set_last_index(
                regexp.arrow().arrow().arrow(),
                TaggedObject::from_tagged_impl(Smi::from_int(end_index).base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        IncrementalStringBuilder::append_string_string(
            builder,
            Factory::new_sub_string_direct_handle(factory, string, 0, start_index as u32),
        );
        if String::length(replace.arrow().arrow().arrow()) > 0 {
            let mut m = MatchInfoBackedMatch::new(isolate, regexp, data, string, match_indices);
            let mut replacement = DirectHandle::<String>::new();
            assign_return_on_exception_4!(
                &raw mut replacement,
                String::get_substitution(isolate, &raw mut m as *mut StringMatch, replace, 0)
            );
            IncrementalStringBuilder::append_string_string(builder, replacement);
        }
        IncrementalStringBuilder::append_string_string(
            builder,
            Factory::new_sub_string_direct_handle(
                factory,
                string,
                end_index as u32,
                String::length(string.arrow().arrow().arrow()),
            ),
        );
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError)
    } else {
        // Global regexp search, string replace.
        if Utils::set_last_index(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_regexp(regexp), 0)
            .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Force tier up to native code for global replaces. The global replace is
        // implemented differently for native code and bytecode execution, where the
        // native code expects an array to store all the matches, and the bytecode
        // matches one at a time, so it's easier to tier-up to native code from the
        // start.
        if (*V8_FLAGS.p()).regexp_tier_up.to_bool()
            && matches!(RegExpData::type_tag(data.arrow().arrow().arrow()), RegExpDataType::IRREGEXP)
        {
            IrRegExpData::mark_tier_up_for_next_exec(
                trusted_cast::<DirectHandle<RegExpData>, DirectHandle<IrRegExpData>, IrRegExpData, RegExpData>(data)
                    .arrow()
                    .arrow()
                    .arrow(),
            );
            if FlagValues::TRACE_REGEXP_TIER_UP.to_bool() {
                print_f(
                    c"Forcing tier-up of JSRegExp object %p in RegExpReplace\n".as_ptr(),
                    rt::va!(HeapObject::ptr(regexp.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void),
                );
            }
        }
        if String::length(replace.arrow().arrow().arrow()) == 0 {
            if String::is_one_byte_representation(string.arrow().arrow().arrow()) {
                let result = string_replace_global_regexp_with_empty_string::<
                    SeqOneByteString,
                    { SeqOneByteString::HAS_ONE_BYTE_ENCODING },
                    u8,
                >(isolate, string, regexp, data, last_match_info);
                return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<String>, String>(
                    cast::<TaggedExceptionHoleUnion, Tagged<String>, String, Union<ExceptionHole, String>>(result),
                    isolate,
                ));
            } else {
                let result = string_replace_global_regexp_with_empty_string::<
                    SeqTwoByteString,
                    { SeqTwoByteString::HAS_ONE_BYTE_ENCODING },
                    u16,
                >(isolate, string, regexp, data, last_match_info);
                return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<String>, String>(
                    cast::<TaggedExceptionHoleUnion, Tagged<String>, String, Union<ExceptionHole, String>>(result),
                    isolate,
                ));
            }
        }
        let result = string_replace_global_regexp_with_string(isolate, string, regexp, data, replace, last_match_info);
        if is_exception_hole_tagged(result.base) {
            MaybeDirectHandle::<String>::new()
        } else {
            MaybeDirectHandle::<String>::from_direct_handle(direct_handle_tagged::<Tagged<String>, String>(
                cast::<TaggedExceptionHoleUnion, Tagged<String>, String, Union<ExceptionHole, String>>(result),
                isolate,
            ))
        }
    }
}

/// This is only called for StringReplaceGlobalRegExpWithFunction.
pub unsafe fn runtime_regexp_exec_multiple(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // This is only called for StringReplaceGlobalRegExpWithFunction.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_regexp_exec_multiple_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_exec_multiple_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handles = rt::scoped(HandleScope::new(isolate));
    let regexp = DirectHandle::<JSRegExp>::from_handle(args.at::<JSRegExp>(0));
    let mut subject = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let last_match_info = DirectHandle::<RegExpMatchInfo>::from_handle(args.at::<RegExpMatchInfo>(2));
    let regexp_data = DirectHandle::<RegExpData>::with_object(
        JSRegExp::data(regexp.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
        isolate,
    );
    subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
    rt::check!(
        !bitand_4::<JSRegExpFlag, u32>(JSRegExp::flags(regexp.arrow().arrow().arrow()), JSRegExpFlag::Global).not_3(),
        v8_fatal,
        c"regexp->flags() & JSRegExp::kGlobal"
    );
    let result: TaggedUnion<UnionNullExceptionHole> =
        if RegExpData::capture_count(regexp_data.arrow().arrow().arrow()) == 0 {
            search_regexp_multiple_no_has_capture(isolate, subject, regexp, regexp_data, last_match_info)
        } else {
            search_regexp_multiple_has_capture(isolate, subject, regexp, regexp_data, last_match_info)
        };
    TaggedObject::from_tagged_impl(result.base.base)
}

pub unsafe fn runtime_string_replace_non_global_regexp_with_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_replace_non_global_regexp_with_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_replace_non_global_regexp_with_function_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let subject = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let regexp = DirectHandle::<JSRegExp>::from_handle(args.at::<JSRegExp>(1));
    let replace_obj = DirectHandle::<JSReceiver>::from_handle(args.at::<JSReceiver>(2));
    let factory = Isolate::factory(isolate);
    let last_match_info = DirectHandle::<RegExpMatchInfo>::from_handle(Isolate::regexp_last_match_info(isolate));
    let data = DirectHandle::<RegExpData>::with_object(
        JSRegExp::data(regexp.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
        isolate,
    );
    let flags = JSRegExp::flags(regexp.arrow().arrow().arrow()).to_u32() as i32;
    // TODO(jgruber): This should be an easy port to CSA with massive payback.

    let sticky = (flags & JSRegExpFlag::Sticky as i32) != 0;
    let mut last_index: u32 = 0;
    if sticky {
        let mut last_index_obj =
            DirectHandle::<Object>::with_object_object(JSRegExp::last_index(regexp.arrow().arrow().arrow()), isolate);
        assign_return_failure_on_exception_2!(
            &raw mut last_index_obj,
            Object::to_length(isolate, last_index_obj),
            isolate
        );
        last_index = positive_number_to_uint32(last_index_obj.deref_object());
    }
    let mut match_indices_obj = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base),
        isolate,
    );
    // A lastIndex exceeding the string length always returns null (signalling
    // failure) in RegExpBuiltinExec, thus we can skip the call.
    if last_index <= String::length(subject.arrow().arrow().arrow()) {
        assign_return_failure_on_exception!(
            &raw mut match_indices_obj,
            RegExp::exec_single(isolate, regexp, subject, last_index as i32, last_match_info),
            isolate
        );
    }
    if is_null_object(match_indices_obj.deref_object()) {
        if sticky {
            JSRegExp::set_last_index(
                regexp.arrow().arrow().arrow(),
                TaggedObject::from_tagged_impl(Smi::zero().base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        return TaggedObject::from_tagged_impl(subject.deref().base.base);
    }
    let match_indices =
        cast::<DirectHandle<Object>, DirectHandle<RegExpMatchInfo>, RegExpMatchInfo, Object>(match_indices_obj);
    let index = RegExpMatchInfo::capture(match_indices.arrow().arrow().arrow(), 0);
    let end_of_match = RegExpMatchInfo::capture(match_indices.arrow().arrow().arrow(), 1);
    if sticky {
        JSRegExp::set_last_index(
            regexp.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(Smi::from_int(end_of_match).base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string_string(
        builder,
        Factory::new_sub_string_direct_handle(factory, subject, 0, index as u32),
    );
    // Compute the parameter list consisting of the match, captures, index,
    // and subject for the replace function invocation. If the RegExp contains
    // named captures, they are also passed as the last argument.

    // The number of captures plus one for the match.
    let m = RegExpMatchInfo::number_of_capture_registers(match_indices.arrow().arrow().arrow()) / 2;
    let mut has_named_captures = false;
    let mut capture_map = DirectHandle::<TrustedFixedArray>::new();
    if m > 1 {
        let re_data = sbx_cast_direct_handle::<RegExpData, IrRegExpData, CastTraitsIrRegExpData>(data);
        if IrRegExpData::has_capture_name_map(re_data.arrow().arrow().arrow()) {
            has_named_captures = true;
            capture_map = direct_handle_tagged::<Tagged<TrustedFixedArray>, TrustedFixedArray>(
                IrRegExpData::capture_name_map(re_data.arrow().arrow().arrow()),
                isolate,
            );
        }
    }
    let argc = get_argc_for_replace_callable(m as u32, has_named_captures);
    if argc == u32::MAX {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::TooManyArguments)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::object!(arguments = DirectHandleVector::<Object>::construct(isolate, argc as usize));
    let mut cursor: i32 = 0;
    for j in 0..m {
        let mut ok = false;
        let capture =
            DirectHandle::<String>::from_handle(Utils::generic_capture_getter(isolate, match_indices, j, &raw mut ok));
        if ok {
            *DirectHandleVector::<Object>::index(arguments, cursor as usize) =
                DirectHandle::<Object>::from_direct_handle(capture);
            cursor = cursor.wrapping_add(1);
        } else {
            *DirectHandleVector::<Object>::index(arguments, cursor as usize) =
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    factory as *mut FactoryBase<Factory>,
                ));
            cursor = cursor.wrapping_add(1);
        }
    }
    *DirectHandleVector::<Object>::index(arguments, cursor as usize) = DirectHandle::<Object>::from_direct_handle_smi(
        direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(index), isolate),
    );
    cursor = cursor.wrapping_add(1);
    *DirectHandleVector::<Object>::index(arguments, cursor as usize) =
        DirectHandle::<Object>::from_direct_handle(subject);
    cursor = cursor.wrapping_add(1);
    if has_named_captures {
        *DirectHandleVector::<Object>::index(arguments, cursor as usize) =
            DirectHandle::<Object>::from_direct_handle_js_object(construct_named_capture_groups_object::<
                RuntimeStringReplaceNonGlobalRegExpWithFunctionImplClosure,
            >(
                isolate,
                capture_map,
                &RuntimeStringReplaceNonGlobalRegExpWithFunctionImplClosure { arguments },
            ));
        cursor = cursor.wrapping_add(1);
    }
    let mut replacement_obj = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_2!(
        &raw mut replacement_obj,
        Execution::call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_receiver(replace_obj),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                factory as *mut FactoryBase<Factory>
            )),
            vector_of::<DirectHandleVector<Object>, DirectHandle<Object>>(arguments).to_object_direct_handle_vector()
        ),
        isolate
    );
    let mut replacement = DirectHandle::<String>::new();
    assign_return_failure_on_exception!(
        &raw mut replacement,
        Object::to_string_object_direct_handle(isolate, replacement_obj),
        isolate
    );
    IncrementalStringBuilder::append_string_string(builder, replacement);
    IncrementalStringBuilder::append_string_string(
        builder,
        Factory::new_sub_string_direct_handle(
            factory,
            subject,
            end_of_match as u32,
            String::length(subject.arrow().arrow().arrow()),
        ),
    );
    return_result_or_failure_2!(IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError), isolate);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeStringReplaceNonGlobalRegExpWithFunctionImplClosure {
    pub arguments: *mut DirectHandleVector<Object>,
}

impl RuntimeStringReplaceNonGlobalRegExpWithFunctionImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ix: i32) -> TaggedObject {
        (*DirectHandleVector::<Object>::index((*this).arguments, ix as usize)).deref_object()
    }
}

impl Call_2 for RuntimeStringReplaceNonGlobalRegExpWithFunctionImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, ix: i32) -> TaggedObject {
        RuntimeStringReplaceNonGlobalRegExpWithFunctionImplClosure::call(this, ix)
    }
}

pub unsafe fn to_uint32(
    isolate: *mut Isolate,
    object: DirectHandle<Object>,
    out: *mut u32,
) -> MaybeDirectHandle<Object> {
    if is_undefined_object(object.deref_object()) {
        *out = MAX_UINT32;
        return MaybeDirectHandle::from_direct_handle(object);
    }
    let mut number = DirectHandle::<Object>::new();
    if !Object::to_number_object_direct_handle(isolate, object).to_object(&raw mut number) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    *out = number_to_uint32(number.deref_object());
    MaybeDirectHandle::from_direct_handle(object)
}

pub unsafe fn new_js_array_with_elements(
    isolate: *mut Isolate,
    elems: DirectHandle<FixedArray>,
    num_elems: i32,
) -> DirectHandle<JSArray> {
    DirectHandle::from_handle(Factory::new_js_array_with_elements(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(FixedArray::right_trim_or_empty_direct_handle(
            isolate,
            elems,
            num_elems as u32,
        )),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ))
}

/// Slow path for:
/// https://tc39.es/ecma262/#sec-regexp.prototype-@@split
/// RegExp.prototype [ @@split ] ( string, limit )
pub unsafe fn runtime_regexp_split(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Slow path for:
    // https://tc39.es/ecma262/#sec-regexp.prototype-@@split
    // RegExp.prototype [ @@split ] ( string, limit )
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_regexp_split_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_split_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let recv = DirectHandle::<JSReceiver>::from_handle(args.at::<JSReceiver>(0));
    let string = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let limit_obj = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    let factory = Isolate::factory(isolate);
    let regexp_fun = DirectHandle::<JSFunction>::from_handle(Isolate::regexp_function(isolate));
    let mut ctor = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(&raw mut ctor, Object::species_constructor(isolate, recv, regexp_fun), isolate);
    if !ctor.is_identical_to_direct_handle::<JSFunction>(regexp_fun) {
        Isolate::count_usage(isolate, UseCounterFeature::RegExpCustomSpecies);
    }
    let mut flags_obj = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_2!(
        &raw mut flags_obj,
        JSReceiver::get_property(
            isolate,
            recv,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::flags_string::<Isolate>(
                factory as *mut FactoryBase<Factory>
            ))
        ),
        isolate
    );
    let mut flags = DirectHandle::<String>::new();
    assign_return_failure_on_exception!(
        &raw mut flags,
        Object::to_string_object_direct_handle(isolate, flags_obj),
        isolate
    );
    let u_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::lookup_single_character_string_from_code(
        factory as *mut FactoryBase<Factory>,
        b'u' as u16,
    ));
    let v_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::lookup_single_character_string_from_code(
        factory as *mut FactoryBase<Factory>,
        b'v' as u16,
    ));
    let unicode = String::index_of_string(isolate, flags, u_str, 0) >= 0
        || String::index_of_string(isolate, flags, v_str, 0) >= 0;
    let y_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::lookup_single_character_string_from_code(
        factory as *mut FactoryBase<Factory>,
        b'y' as u16,
    ));
    let sticky = String::index_of_string(isolate, flags, y_str, 0) >= 0;
    let mut new_flags = flags;
    if !sticky {
        assign_return_failure_on_exception!(
            &raw mut new_flags,
            FactoryBase::<Factory>::new_cons_string_left_direct_handle(
                factory as *mut FactoryBase<Factory>,
                flags,
                y_str,
                AllocationType::Young
            ),
            isolate
        );
    }
    let mut ctor_args = ArrayObjectDirectHandle2 {
        __elems: [
            DirectHandle::<Object>::from_direct_handle_js_receiver(recv),
            DirectHandle::<Object>::from_direct_handle(new_flags),
        ],
    };
    let mut splitter_obj = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_3!(
        &raw mut splitter_obj,
        Execution::make(
            isolate,
            ctor,
            vector_of_array_ref_2::<ArrayObjectDirectHandle2, DirectHandle<Object>>(&raw mut ctor_args)
                .to_object_direct_handle_vector()
        ),
        isolate
    );
    let splitter = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(splitter_obj);
    if is_js_regexp_heap_object(splitter.deref().base) {
        let splitter_flags = JSRegExp::flags(
            cast::<Tagged<JSReceiver>, Tagged<JSRegExp>, JSRegExp, JSReceiver>(splitter.deref()).arrow(),
        );
        let splitter_sticky = bitand_4::<JSRegExpFlag, u32>(splitter_flags, JSRegExpFlag::Sticky).to_u32() != 0;
        let splitter_unicode =
            bitand_3::<JSRegExpFlag>(splitter_flags, bitor(JSRegExpFlag::Unicode, JSRegExpFlag::UnicodeSets)).to_u32()
                != 0;
        if !splitter_sticky || splitter_unicode != unicode {
            Isolate::count_usage(isolate, UseCounterFeature::RegExpMatcherFlagsMismatch);
        }
    } else {
        Isolate::count_usage(isolate, UseCounterFeature::RegExpMatcherFlagsMismatch);
    }
    let mut limit: u32 = 0;
    if to_uint32(isolate, limit_obj, &raw mut limit).is_empty() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let length = String::length(string.arrow().arrow().arrow());
    if limit == 0 {
        return TaggedObject::from_tagged_impl(
            Factory::new_js_array(factory, 0, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, AllocationType::Young)
                .deref()
                .base
                .base,
        );
    }
    if length == 0 {
        let mut result = DirectHandle::<Object>::new();
        assign_return_failure_on_exception_3!(
            &raw mut result,
            Utils::regexp_exec(
                isolate,
                splitter,
                string,
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    factory as *mut FactoryBase<Factory>
                ))
            ),
            isolate
        );
        if !is_null_object(result.deref_object()) {
            return TaggedObject::from_tagged_impl(
                Factory::new_js_array(factory, 0, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, AllocationType::Young)
                    .deref()
                    .base
                    .base,
            );
        }
        let mut elems = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            elems.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            TaggedObject::from_tagged_impl(string.deref().base.base),
            DEFAULT_MODE,
        );
        return TaggedObject::from_tagged_impl(
            Factory::new_js_array_with_elements(
                factory,
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(elems),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )
            .deref()
            .base
            .base,
        );
    }
    let mut elems =
        DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
            factory as *mut FactoryBase<Factory>,
            INITIAL_ARRAY_SIZE as u32,
            AllocationType::Young,
        ));
    let mut num_elems: u32 = 0;
    let mut string_index: u32 = 0;
    let mut prev_string_index: u32 = 0;
    while string_index < length {
        if Utils::set_last_index(isolate, splitter, string_index as usize).is_empty() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        let mut result = DirectHandle::<UnionHeapNumberBigInt>::new();
        assign_return_failure_on_exception!(
            &raw mut result,
            Utils::regexp_exec(
                isolate,
                splitter,
                string,
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    factory as *mut FactoryBase<Factory>
                ))
            ),
            isolate
        );
        if is_null_object(result.deref_3().base) {
            string_index = Utils::advance_string_index(string.deref(), string_index as usize, unicode) as u32;
            continue;
        }
        let mut last_index_obj = DirectHandle::<Object>::new();
        assign_return_failure_on_exception!(&raw mut last_index_obj, Utils::get_last_index(isolate, splitter), isolate);
        assign_return_failure_on_exception_2!(
            &raw mut last_index_obj,
            Object::to_length(isolate, last_index_obj),
            isolate
        );
        let end = positive_number_to_uint32(last_index_obj.deref_object()).min(length);
        if end == prev_string_index {
            string_index = Utils::advance_string_index(string.deref(), string_index as usize, unicode) as u32;
            continue;
        }
        let substr = Factory::new_sub_string_direct_handle(factory, string, prev_string_index, string_index);
        elems = FixedArray::set_and_grow_direct_handle(
            isolate,
            elems,
            num_elems,
            DirectHandle::<Object>::from_direct_handle(substr),
        );
        num_elems = num_elems.wrapping_add(1);
        if num_elems == limit {
            return TaggedObject::from_tagged_impl(
                new_js_array_with_elements(isolate, elems, num_elems as i32).deref().base.base,
            );
        }
        prev_string_index = end;
        let mut num_captures_obj = DirectHandle::<Object>::new();
        assign_return_failure_on_exception_2!(
            &raw mut num_captures_obj,
            Object::get_property_isolate(
                isolate,
                result,
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            ),
            isolate
        );
        assign_return_failure_on_exception_2!(
            &raw mut num_captures_obj,
            Object::to_length(isolate, num_captures_obj),
            isolate
        );
        let num_captures = positive_number_to_uint32(num_captures_obj.deref_object());
        for i in 1..num_captures {
            let mut capture = DirectHandle::<Object>::new();
            assign_return_failure_on_exception_2!(&raw mut capture, Object::get_element(isolate, result, i), isolate);
            elems = FixedArray::set_and_grow_direct_handle(isolate, elems, num_elems, capture);
            num_elems = num_elems.wrapping_add(1);
            if num_elems == limit {
                return TaggedObject::from_tagged_impl(
                    new_js_array_with_elements(isolate, elems, num_elems as i32).deref().base.base,
                );
            }
        }
        string_index = prev_string_index;
    }
    let substr = Factory::new_sub_string_direct_handle(factory, string, prev_string_index, length);
    elems = FixedArray::set_and_grow_direct_handle(
        isolate,
        elems,
        num_elems,
        DirectHandle::<Object>::from_direct_handle(substr),
    );
    num_elems = num_elems.wrapping_add(1);
    TaggedObject::from_tagged_impl(new_js_array_with_elements(isolate, elems, num_elems as i32).deref().base.base)
}

pub const INITIAL_ARRAY_SIZE: i32 = 8;

#[inline]
pub unsafe fn is_contain_flag_impl<Char: Copy>(
    isolate: *mut Isolate,
    flags: ConstVector<Char>,
    target: *const i8,
    no_gc: PerThreadAssertScopeEmpty<false>,
) -> bool
where
    StringSearch<u8, Char>: New<u8>,
{
    let mut search = <StringSearch<u8, Char> as New<u8>>::new(isolate, one_byte_vector(target));
    StringSearch::<u8, Char>::search(&raw mut search, flags, 0) >= 0
}

#[inline]
pub unsafe fn is_contain_flag(
    isolate: *mut Isolate,
    flags: *mut FlatContent,
    target: *const i8,
    no_gc: PerThreadAssertScopeEmpty<false>,
) -> bool {
    if FlatContent::is_one_byte(flags) {
        is_contain_flag_impl::<u8>(isolate, FlatContent::to_one_byte_vector(flags), target, no_gc)
    } else {
        is_contain_flag_impl::<u16>(isolate, FlatContent::to_uc16_vector(flags), target, no_gc)
    }
}

/// Slow path for:
/// https://tc39.es/ecma262/#sec-regexp.prototype-@@replace
/// RegExp.prototype [ @@replace ] ( string, replaceValue )
pub unsafe fn runtime_regexp_replace_rt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Slow path for:
    // https://tc39.es/ecma262/#sec-regexp.prototype-@@replace
    // RegExp.prototype [ @@replace ] ( string, replaceValue )
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_regexp_replace_rt_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_replace_rt_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let recv = DirectHandle::<JSReceiver>::from_handle(args.at::<JSReceiver>(0));
    let mut string = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let replace_obj = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    let factory = Isolate::factory(isolate);
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let functional_replace = is_callable(replace_obj.deref_object());
    let mut replace = DirectHandle::<String>::new();
    if !functional_replace {
        assign_return_failure_on_exception!(
            &raw mut replace,
            Object::to_string_object_direct_handle(isolate, replace_obj),
            isolate
        );
    }
    // Fast-path for unmodified JSRegExps (and non-functional replace).
    if Utils::is_unmodified_regexp(isolate, DirectHandle::<Object>::from_direct_handle_js_receiver(recv)) {
        // We should never get here with functional replace because unmodified
        // regexp and functional replace should be fully handled in CSA code.
        check!(!functional_replace, c"!functional_replace");
        let mut result = DirectHandle::<Object>::new();
        assign_return_failure_on_exception_3!(
            &raw mut result,
            regexp_replace(
                isolate,
                cast::<DirectHandle<JSReceiver>, DirectHandle<JSRegExp>, JSRegExp, JSReceiver>(recv),
                string,
                replace
            ),
            isolate
        );
        return result.deref_object();
    }
    let length = String::length(string.arrow().arrow().arrow());
    let mut full_unicode = false;
    let mut flags_obj = DirectHandle::<Object>::new();
    let mut flag_str = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        &raw mut flags_obj,
        JSReceiver::get_property(
            isolate,
            recv,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::flags_string::<Isolate>(
                factory as *mut FactoryBase<Factory>
            ))
        ),
        isolate
    );
    // 7. Let flags be ? ToString(? Get(rx, "flags")).
    // 8. If flags contains "g", let global be true. Otherwise, let global be
    // false.
    assign_return_failure_on_exception!(
        &raw mut flag_str,
        Object::to_string_object_direct_handle(isolate, flags_obj),
        isolate
    );
    flag_str = String::flatten_isolate_string_direct_handle(isolate, flag_str, AllocationType::Young);
    let global: bool;
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut flat_flag = rt::room!(FlatContent);
        String::get_flat_content(&raw mut flat_flag, flag_str.arrow().arrow().arrow(), &raw const no_gc);
        global = is_contain_flag(isolate, &raw mut flat_flag, c"g".as_ptr(), no_gc);
        if global {
            // b. If flags contains "u" or flags contains "v", let fullUnicode be
            // true. Otherwise, let fullUnicode be false.
            full_unicode = is_contain_flag(isolate, &raw mut flat_flag, c"u".as_ptr(), no_gc)
                || is_contain_flag(isolate, &raw mut flat_flag, c"v".as_ptr(), no_gc);
        }
    }
    if global {
        if Utils::set_last_index(isolate, recv, 0).is_empty() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    rt::object!(DirectHandleSmallVector<UnionHeapNumberBigInt, 8>, results = DirectHandleSmallVector::<UnionHeapNumberBigInt, 8>::construct::<Isolate>(isolate));
    loop {
        let mut result = DirectHandle::<UnionHeapNumberBigInt>::new();
        {
            rt::scoped!(HandleScope, inner_scope = HandleScope::new(isolate));
            assign_return_failure_on_exception!(
                &raw mut result,
                Utils::regexp_exec(
                    isolate,
                    recv,
                    string,
                    DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                        factory as *mut FactoryBase<Factory>
                    ))
                ),
                isolate
            );
            result = HandleScope::close_and_escape_js_any_direct_handle(&raw mut inner_scope, result);
        }
        if is_null_object(result.deref_3().base) {
            break;
        }
        DirectHandleSmallVector::<UnionHeapNumberBigInt, 8>::emplace_back::<*mut DirectHandle<UnionHeapNumberBigInt>>(
            results,
            &raw mut result,
        );
        if !global {
            break;
        }
        {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            let mut match_obj = DirectHandle::<Object>::new();
            assign_return_failure_on_exception_2!(&raw mut match_obj, Object::get_element(isolate, result, 0), isolate);
            let mut match_ = DirectHandle::<String>::new();
            assign_return_failure_on_exception!(
                &raw mut match_,
                Object::to_string_object_direct_handle(isolate, match_obj),
                isolate
            );
            if String::length(match_.arrow().arrow().arrow()) == 0 {
                if Utils::set_advanced_string_index(isolate, recv, string, full_unicode).is_empty() {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
            }
        }
    }
    // TODO(jgruber): Look into ReplacementStringBuilder instead.
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    let mut next_source_position: u32 = 0;
    let mut begin = DirectHandleSmallVector::<UnionHeapNumberBigInt, 8>::begin(results);
    let end = DirectHandleSmallVector::<UnionHeapNumberBigInt, 8>::end(results);
    while !begin.eq_direct_handle_unchecked_ptr(&raw const end) {
        {
            let mut result = begin.deref_2() as *const DirectHandle<UnionHeapNumberBigInt>;
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let mut captures_length_obj = DirectHandle::<Object>::new();
            assign_return_failure_on_exception_2!(
                &raw mut captures_length_obj,
                Object::get_property_isolate(
                    isolate,
                    *result,
                    DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                        factory as *mut FactoryBase<Factory>
                    ))
                ),
                isolate
            );
            assign_return_failure_on_exception_2!(
                &raw mut captures_length_obj,
                Object::to_length(isolate, captures_length_obj),
                isolate
            );
            let captures_length = positive_number_to_uint32(captures_length_obj.deref_object());
            let mut match_obj = DirectHandle::<Object>::new();
            assign_return_failure_on_exception_2!(
                &raw mut match_obj,
                Object::get_element(isolate, *result, 0),
                isolate
            );
            let mut match_ = DirectHandle::<String>::new();
            assign_return_failure_on_exception!(
                &raw mut match_,
                Object::to_string_object_direct_handle(isolate, match_obj),
                isolate
            );
            let match_length = String::length(match_.arrow().arrow().arrow()) as i32;
            let mut position_obj = DirectHandle::<Object>::new();
            assign_return_failure_on_exception_2!(
                &raw mut position_obj,
                Object::get_property_isolate(
                    isolate,
                    *result,
                    DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::index_string::<
                        Isolate,
                    >(
                        factory as *mut FactoryBase<Factory>
                    ))
                ),
                isolate
            );
            assign_return_failure_on_exception_3!(
                &raw mut position_obj,
                Object::to_integer_direct_handle(isolate, position_obj),
                isolate
            );
            let position = positive_number_to_uint32(position_obj.deref_object()).min(length);
            // Do not reserve capacity since captures_length is user-controlled.
            rt::object!(DirectHandleSmallVector<Object, 8>, captures = DirectHandleSmallVector::<Object, 8>::construct::<Isolate>(isolate));
            DirectHandleSmallVector::<Object, 8>::emplace_back_string(captures, &raw mut match_);
            for n in 1..captures_length {
                let mut capture = DirectHandle::<Object>::new();
                assign_return_failure_on_exception_2!(
                    &raw mut capture,
                    Object::get_element(isolate, *result, n),
                    isolate
                );
                if !is_undefined_object(capture.deref_object()) {
                    assign_return_failure_on_exception_3!(
                        &raw mut capture,
                        Object::to_string_object_direct_handle(isolate, capture),
                        isolate
                    );
                }
                DirectHandleSmallVector::<Object, 8>::emplace_back::<*mut DirectHandle<Object>>(
                    captures,
                    &raw mut capture,
                );
            }
            let mut groups_obj = DirectHandle::<Object>::from_handle_undefined(
                FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            );
            assign_return_failure_on_exception_2!(
                &raw mut groups_obj,
                Object::get_property_isolate(
                    isolate,
                    *result,
                    DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::groups_string::<
                        Isolate,
                    >(
                        factory as *mut FactoryBase<Factory>
                    ))
                ),
                isolate
            );
            let has_named_captures = !is_undefined_object(groups_obj.deref_object());
            let mut replacement = DirectHandle::<String>::new();
            if functional_replace {
                // The first argument is always match string itself. So min argc value
                // should be 1.
                let argc = get_argc_for_replace_callable(
                    DirectHandleSmallVector::<Object, 8>::size(captures) as u32,
                    has_named_captures,
                );
                if argc == u32::MAX {
                    return Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::TooManyArguments)
                                .deref()
                                .base
                                .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                }
                rt::object!(call_args = DirectHandleVector::<Object>::construct(isolate, argc as usize));
                let mut cursor: i32 = 0;
                let mut j: u32 = 0;
                while (j as usize) < DirectHandleSmallVector::<Object, 8>::size(captures) {
                    *DirectHandleVector::<Object>::index(call_args, cursor as usize) =
                        *DirectHandleSmallVector::<Object, 8>::index(captures, j as usize);
                    cursor = cursor.wrapping_add(1);
                    j = j.wrapping_add(1);
                }
                *DirectHandleVector::<Object>::index(call_args, cursor as usize) =
                    DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                        Smi::from_int(position as i32),
                        isolate,
                    ));
                cursor = cursor.wrapping_add(1);
                *DirectHandleVector::<Object>::index(call_args, cursor as usize) =
                    DirectHandle::<Object>::from_direct_handle(string);
                cursor = cursor.wrapping_add(1);
                if has_named_captures {
                    *DirectHandleVector::<Object>::index(call_args, cursor as usize) = groups_obj;
                    cursor = cursor.wrapping_add(1);
                }
                let mut replacement_obj = DirectHandle::<Object>::new();
                assign_return_failure_on_exception_2!(
                    &raw mut replacement_obj,
                    Execution::call(
                        isolate,
                        replace_obj,
                        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                            factory as *mut FactoryBase<Factory>
                        )),
                        vector_of::<DirectHandleVector<Object>, DirectHandle<Object>>(call_args)
                            .to_object_direct_handle_vector()
                    ),
                    isolate
                );
                assign_return_failure_on_exception!(
                    &raw mut replacement,
                    Object::to_string_object_direct_handle(isolate, replacement_obj),
                    isolate
                );
            } else {
                if !is_undefined_object(groups_obj.deref_object()) {
                    assign_return_failure_on_exception_3!(
                        &raw mut groups_obj,
                        Object::to_object_object_direct_handle(isolate, groups_obj, std::ptr::null::<i8>()),
                        isolate
                    );
                }
                rt::local!(
                    m = VectorBackedMatch::construct(
                        isolate,
                        string,
                        match_,
                        position,
                        vector_of::<DirectHandleSmallVector<Object, 8>, DirectHandle<Object>>(captures),
                        groups_obj
                    )
                );
                assign_return_failure_on_exception!(
                    &raw mut replacement,
                    String::get_substitution(isolate, m as *mut StringMatch, replace, 0),
                    isolate
                );
            }
            if position >= next_source_position {
                IncrementalStringBuilder::append_string_string(
                    builder,
                    Factory::new_sub_string_direct_handle(factory, string, next_source_position, position),
                );
                IncrementalStringBuilder::append_string_string(builder, replacement);
                next_source_position = position.wrapping_add(match_length as u32);
            }
        }
        WrappedIteratorJSAny::inc_2(&raw mut begin);
    }
    if next_source_position < length {
        IncrementalStringBuilder::append_string_string(
            builder,
            Factory::new_sub_string_direct_handle(factory, string, next_source_position, length),
        );
    }
    let mut result = DirectHandle::<String>::new();
    if !IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_regexp_initialize_and_compile(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_regexp_initialize_and_compile_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_initialize_and_compile_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(pwong): To follow the spec more closely and simplify calling code,
    // this could handle the canonicalization of pattern and flags. See
    // https://tc39.es/ecma262/#sec-regexpinitialize
    let regexp = DirectHandle::<JSRegExp>::from_handle(args.at::<JSRegExp>(0));
    let source = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let flags = DirectHandle::<String>::from_handle(args.at::<String>(2));
    if JSRegExp::initialize(isolate, regexp, source, flags).is_empty() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(regexp.deref().base.base)
}

pub unsafe fn runtime_regexp_string_from_flags(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_regexp_string_from_flags_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_string_from_flags_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp = cast::<TaggedObject, Tagged<JSRegExp>, JSRegExp, Object>(args.index(0));
    let flags = JSRegExp::string_from_flags(isolate, JSRegExp::flags(regexp.arrow()));
    TaggedObject::from_tagged_impl(flags.deref().base.base)
}

#[inline]
pub unsafe fn regexp_match_global_atom_one_char_pattern_u8(
    isolate: *mut Isolate,
    subject: ConstVector<u8>,
    pattern: u8,
    start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: PerThreadAssertScopeEmpty<false>,
) {
    // We can utilize SIMD to check multiple characters at once.
    // Since the pattern is a single char, we create a mask setting each lane in
    // the vector to the pattern char.
    // Since reductions from a vector to a general purpose register (i.e.
    // reduce_sum in this algorithm) are expensive, we keep a count for each lane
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
    let mask = set_u8(tag, pattern);
    let mut matches: i32 = 0;
    let mut submatches = zero::<u8, 16>(tag);
    let mut last_match_block: *const u8 = std::ptr::null::<u8>();
    let mut last_match_vec = rt::room!(Mask128<u8, 16>);
    let mut block = subject.data().offset(start_index as isize);
    let end = subject.data().offset(subject.length() as isize);
    // reduce_sum is expensive, so we gather matches into a vector. max_count is
    // the maximum number of matches we can count in the vector before it
    // overflows.
    let max_count = u8::MAX as i32;
    while REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U8 * max_count as usize <= rt::ptr_diff(end, block) as usize
    {
        let mut i: i32 = 0;
        while i < max_count {
            let input = load_u::<u8, 16>(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = eq::<u8, 16>(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = sub::<u8, 16>(submatches, vec_from_mask_simd::<u8, 16>(tag, match_));
            if !all_false::<u8, 16>(tag, match_) {
                last_match_block = block;
                last_match_vec = match_;
            }
            i += 1;
            block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U8);
        }
        // sums_of2 promotes the sum of 2 consecutive lanes into a wider lane.
        let promoted_submatches = sums_of2::<u8, 16, u16, 8, 1, 2, 8>(submatches);
        // Wider lane sums can be reduces without overflows.
        matches = matches.wrapping_add(reduce_sum::<u16, 8>(sum_tag, promoted_submatches) as i32);
        submatches = zero::<u8, 16>(tag);
    }
    // For blocks shorter than stride * max_count, lanes in submatches can't
    // overflow.
    while REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U8 <= rt::ptr_diff(end, block) as usize {
        let input = load_u::<u8, 16>(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = eq::<u8, 16>(input, mask);
        submatches = sub::<u8, 16>(submatches, vec_from_mask_simd::<u8, 16>(tag, match_));
        if !all_false::<u8, 16>(tag, match_) {
            last_match_block = block;
            last_match_vec = match_;
        }
        block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U8);
    }
    let promoted_submatches = sums_of2::<u8, 16, u16, 8, 1, 2, 8>(submatches);
    matches = matches.wrapping_add(reduce_sum::<u16, 8>(sum_tag, promoted_submatches) as i32);
    // Handle remaining chars.
    // last_match_block already contains the last match position, so use a special
    // vector with lane 0 set to extract the last_match_index later.
    let scalar_last_match_vec = first_n_u8(tag, 1);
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
            rt::ptr_diff(last_match_block.add(find_known_last_true::<u8, 16>(tag, last_match_vec)), subject.data())
                as i32;
    }
}

#[inline]
pub unsafe fn regexp_match_global_atom_one_char_pattern_u16_u8(
    isolate: *mut Isolate,
    subject: ConstVector<u16>,
    pattern: u8,
    start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: PerThreadAssertScopeEmpty<false>,
) {
    // We can utilize SIMD to check multiple characters at once.
    // Since the pattern is a single char, we create a mask setting each lane in
    // the vector to the pattern char.
    // Since reductions from a vector to a general purpose register (i.e.
    // reduce_sum in this algorithm) are expensive, we keep a count for each lane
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
    let mask = set_u16(tag, pattern as u16);
    let mut matches: i32 = 0;
    let mut submatches = zero::<u16, 8>(tag);
    let mut last_match_block: *const u16 = std::ptr::null::<u16>();
    let mut last_match_vec = rt::room!(Mask128<u16, 8>);
    let mut block = subject.data().offset(start_index as isize);
    let end = subject.data().offset(subject.length() as isize);
    // reduce_sum is expensive, so we gather matches into a vector. max_count is
    // the maximum number of matches we can count in the vector before it
    // overflows.
    let max_count = u16::MAX as i32;
    while REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16 * max_count as usize <= rt::ptr_diff(end, block) as usize
    {
        let mut i: i32 = 0;
        while i < max_count {
            let input = load_u::<u16, 8>(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = eq::<u16, 8>(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = sub::<u16, 8>(submatches, vec_from_mask_simd::<u16, 8>(tag, match_));
            if !all_false::<u16, 8>(tag, match_) {
                last_match_block = block;
                last_match_vec = match_;
            }
            i += 1;
            block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16);
        }
        // sums_of2 promotes the sum of 2 consecutive lanes into a wider lane.
        let promoted_submatches = sums_of2::<u16, 8, u32, 4, 2, 4, 16>(submatches);
        // Wider lane sums can be reduces without overflows.
        matches = matches.wrapping_add(reduce_sum::<u32, 4>(sum_tag, promoted_submatches) as i32);
        submatches = zero::<u16, 8>(tag);
    }
    // For blocks shorter than stride * max_count, lanes in submatches can't
    // overflow.
    while REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16 <= rt::ptr_diff(end, block) as usize {
        let input = load_u::<u16, 8>(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = eq::<u16, 8>(input, mask);
        submatches = sub::<u16, 8>(submatches, vec_from_mask_simd::<u16, 8>(tag, match_));
        if !all_false::<u16, 8>(tag, match_) {
            last_match_block = block;
            last_match_vec = match_;
        }
        block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16);
    }
    let promoted_submatches = sums_of2::<u16, 8, u32, 4, 2, 4, 16>(submatches);
    matches = matches.wrapping_add(reduce_sum::<u32, 4>(sum_tag, promoted_submatches) as i32);
    // Handle remaining chars.
    // last_match_block already contains the last match position, so use a special
    // vector with lane 0 set to extract the last_match_index later.
    let scalar_last_match_vec = first_n_u16(tag, 1);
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
            rt::ptr_diff(last_match_block.add(find_known_last_true::<u16, 8>(tag, last_match_vec)), subject.data())
                as i32;
    }
}

#[inline]
pub unsafe fn regexp_match_global_atom_one_char_pattern_u16_u16(
    isolate: *mut Isolate,
    subject: ConstVector<u16>,
    pattern: u16,
    start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: PerThreadAssertScopeEmpty<false>,
) {
    // We can utilize SIMD to check multiple characters at once.
    // Since the pattern is a single char, we create a mask setting each lane in
    // the vector to the pattern char.
    // Since reductions from a vector to a general purpose register (i.e.
    // reduce_sum in this algorithm) are expensive, we keep a count for each lane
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
    let mask = set_u16(tag, pattern);
    let mut matches: i32 = 0;
    let mut submatches = zero::<u16, 8>(tag);
    let mut last_match_block: *const u16 = std::ptr::null::<u16>();
    let mut last_match_vec = rt::room!(Mask128<u16, 8>);
    let mut block = subject.data().offset(start_index as isize);
    let end = subject.data().offset(subject.length() as isize);
    // reduce_sum is expensive, so we gather matches into a vector. max_count is
    // the maximum number of matches we can count in the vector before it
    // overflows.
    let max_count = u16::MAX as i32;
    while REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16 * max_count as usize <= rt::ptr_diff(end, block) as usize
    {
        let mut i: i32 = 0;
        while i < max_count {
            let input = load_u::<u16, 8>(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = eq::<u16, 8>(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = sub::<u16, 8>(submatches, vec_from_mask_simd::<u16, 8>(tag, match_));
            if !all_false::<u16, 8>(tag, match_) {
                last_match_block = block;
                last_match_vec = match_;
            }
            i += 1;
            block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16);
        }
        // sums_of2 promotes the sum of 2 consecutive lanes into a wider lane.
        let promoted_submatches = sums_of2::<u16, 8, u32, 4, 2, 4, 16>(submatches);
        // Wider lane sums can be reduces without overflows.
        matches = matches.wrapping_add(reduce_sum::<u32, 4>(sum_tag, promoted_submatches) as i32);
        submatches = zero::<u16, 8>(tag);
    }
    // For blocks shorter than stride * max_count, lanes in submatches can't
    // overflow.
    while REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16 <= rt::ptr_diff(end, block) as usize {
        let input = load_u::<u16, 8>(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = eq::<u16, 8>(input, mask);
        submatches = sub::<u16, 8>(submatches, vec_from_mask_simd::<u16, 8>(tag, match_));
        if !all_false::<u16, 8>(tag, match_) {
            last_match_block = block;
            last_match_vec = match_;
        }
        block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16);
    }
    let promoted_submatches = sums_of2::<u16, 8, u32, 4, 2, 4, 16>(submatches);
    matches = matches.wrapping_add(reduce_sum::<u32, 4>(sum_tag, promoted_submatches) as i32);
    // Handle remaining chars.
    // last_match_block already contains the last match position, so use a special
    // vector with lane 0 set to extract the last_match_index later.
    let scalar_last_match_vec = first_n_u16(tag, 1);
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
            rt::ptr_diff(last_match_block.add(find_known_last_true::<u16, 8>(tag, last_match_vec)), subject.data())
                as i32;
    }
}

pub const REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U8: usize = 16;

pub const REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16: usize = 8;

pub trait AdvanceStringIndex: Sized {
    unsafe fn advance_string_index(subject: Self, index: i32, is_unicode: bool) -> i32;
}

#[inline]
pub unsafe fn advance_string_index_u8(subject: ConstVector<u8>, index: i32, is_unicode: bool) -> i32 {
    // Taken from regexp::Utils::advance_string_index:

    let subject_length = subject.length();
    if is_unicode && index < subject_length {
        let first = *subject.index(index as usize) as u16;
        if first >= 0xD800 && first <= 0xDBFF && index + 1 < subject_length {
            let second = *subject.index((index + 1) as usize) as u16;
            if second >= 0xDC00 && second <= 0xDFFF {
                return index.wrapping_add(2);
            }
        }
    }
    index.wrapping_add(1)
}

#[inline]
pub unsafe fn advance_string_index_u16(subject: ConstVector<u16>, index: i32, is_unicode: bool) -> i32 {
    // Taken from regexp::Utils::advance_string_index:

    let subject_length = subject.length();
    if is_unicode && index < subject_length {
        let first = *subject.index(index as usize);
        if first >= 0xD800 && first <= 0xDBFF && index + 1 < subject_length {
            let second = *subject.index((index + 1) as usize);
            if second >= 0xDC00 && second <= 0xDFFF {
                return index.wrapping_add(2);
            }
        }
    }
    index.wrapping_add(1)
}

impl AdvanceStringIndex for ConstVector<u8> {
    #[inline(always)]
    unsafe fn advance_string_index(subject: Self, index: i32, is_unicode: bool) -> i32 {
        advance_string_index_u8(subject, index, is_unicode)
    }
}

impl AdvanceStringIndex for ConstVector<u16> {
    #[inline(always)]
    unsafe fn advance_string_index(subject: Self, index: i32, is_unicode: bool) -> i32 {
        advance_string_index_u16(subject, index, is_unicode)
    }
}

#[inline]
pub unsafe fn regexp_match_global_atom_generic<SChar: Copy, PChar: Copy>(
    isolate: *mut Isolate,
    subject: ConstVector<SChar>,
    pattern: ConstVector<PChar>,
    is_unicode: bool,
    mut start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: PerThreadAssertScopeEmpty<false>,
) where
    StringSearch<PChar, SChar>: New<PChar>,
    ConstVector<SChar>: AdvanceStringIndex,
{
    let pattern_length = pattern.length();
    let mut search = <StringSearch<PChar, SChar> as New<PChar>>::new(isolate, pattern);
    let mut found_at_index: i32 = 0;
    loop {
        found_at_index = StringSearch::<PChar, SChar>::search(&raw mut search, subject, start_index);
        if found_at_index == -1 {
            return;
        }
        *number_of_matches = (*number_of_matches).wrapping_add(1);
        *last_match_index = found_at_index;
        start_index = if pattern_length > 0 {
            found_at_index.wrapping_add(pattern_length)
        } else {
            <ConstVector<SChar> as AdvanceStringIndex>::advance_string_index(subject, start_index, is_unicode)
        };
    }
}

#[inline]
pub unsafe fn regexp_match_global_atom_dispatch(
    isolate: *mut Isolate,
    subject: *const FlatContent,
    pattern: *const FlatContent,
    is_unicode: bool,
    start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: PerThreadAssertScopeEmpty<false>,
) {
    if FlatContent::is_one_byte(pattern) {
        let pv = FlatContent::to_one_byte_vector(pattern);
        if FlatContent::is_one_byte(subject) {
            let sv = FlatContent::to_one_byte_vector(subject);
            if FlatContent::length(pattern) == 1 {
                regexp_match_global_atom_one_char_pattern_u8(
                    isolate,
                    sv,
                    *pv.index(0),
                    start_index,
                    number_of_matches,
                    last_match_index,
                    no_gc,
                );
            } else {
                regexp_match_global_atom_generic::<u8, u8>(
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
            let sv = FlatContent::to_uc16_vector(subject);
            if FlatContent::length(pattern) == 1 {
                regexp_match_global_atom_one_char_pattern_u16_u8(
                    isolate,
                    sv,
                    *pv.index(0),
                    start_index,
                    number_of_matches,
                    last_match_index,
                    no_gc,
                );
            } else {
                regexp_match_global_atom_generic::<u16, u8>(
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
        let pv = FlatContent::to_uc16_vector(pattern);
        if FlatContent::is_one_byte(subject) {
            let sv = FlatContent::to_one_byte_vector(subject);
            regexp_match_global_atom_generic::<u8, u16>(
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
            let sv = FlatContent::to_uc16_vector(subject);
            if FlatContent::length(pattern) == 1 {
                regexp_match_global_atom_one_char_pattern_u16_u16(
                    isolate,
                    sv,
                    *pv.index(0),
                    start_index,
                    number_of_matches,
                    last_match_index,
                    no_gc,
                );
            } else {
                regexp_match_global_atom_generic::<u16, u16>(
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

pub unsafe fn runtime_regexp_match_global_atom(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_regexp_match_global_atom_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_match_global_atom_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp_handle = DirectHandle::<JSRegExp>::from_handle(args.at::<JSRegExp>(0));
    let subject_handle = DirectHandle::<String>::from_handle(String::flatten_isolate_string_handle(
        isolate,
        args.at::<String>(1),
        AllocationType::Young,
    ));
    let data_handle = DirectHandle::<AtomRegExpData>::from_handle(sbx_cast_trusted_object::<
        AtomRegExpData,
        CastTraitsAtomRegExpData,
    >(trusted_cast::<
        Handle<Object>,
        Handle<TrustedObject>,
        TrustedObject,
        Object,
    >(args.at::<Object>(2))));
    // Initialized below.
    let mut number_of_matches: u32 = 0;
    let mut last_match_index: i32 = -1;
    let pattern_handle: DirectHandle<String>;
    let pattern_length: i32;
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let regexp = regexp_handle.deref();
        let subject = subject_handle.deref();
        let pattern = AtomRegExpData::pattern(data_handle.arrow().arrow().arrow());
        pattern_handle = direct_handle_tagged::<Tagged<String>, String>(pattern, isolate);
        pattern_length = String::length(pattern.arrow()) as i32;
        // Reset lastIndex (the final state after this call is always 0).
        JSRegExp::set_last_index(
            regexp.arrow(),
            TaggedObject::from_tagged_impl(Smi::zero().base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // Caching.
        let mut start_index: i32 = 0; // Start matching at the beginning.
        if ResultsCacheMatchGlobalAtom::try_get(
            isolate,
            subject,
            pattern,
            &raw mut number_of_matches,
            &raw mut last_match_index,
        ) {
            start_index = last_match_index.wrapping_add(pattern_length);
        }
        let is_unicode =
            bitand_4::<JSRegExpFlag, u32>(JSRegExp::flags(regexp.arrow()), JSRegExpFlag::Unicode).to_u32() != 0;
        let mut subject_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut subject_content, subject.arrow(), &raw const no_gc);
        let mut pattern_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut pattern_content, pattern.arrow(), &raw const no_gc);
        regexp_match_global_atom_dispatch(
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
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
        }
        // Successfully matched at least once:
        // Caching.
        ResultsCacheMatchGlobalAtom::try_insert(isolate, subject, pattern, number_of_matches, last_match_index);
    }
    // Update the LastMatchInfo.
    let mut match_indices: [i32; 2] = [last_match_index, last_match_index.wrapping_add(pattern_length)];
    let last_match_info = DirectHandle::<RegExpMatchInfo>::from_handle(Isolate::regexp_last_match_info(isolate));
    RegExp::set_last_match_info(
        isolate,
        last_match_info,
        subject_handle,
        NUMBER_OF_CAPTURES,
        &raw mut match_indices as *mut i32,
    );
    // Create the result array.
    let elems = FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        number_of_matches,
        AllocationType::Young,
        AllocationHint::new(),
    );
    let dst_slot = <TaggedArrayBase<FixedArray, Object>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
        elems.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
    );
    memset_tagged_slot_base::<CompressedObjectSlot>(
        dst_slot.base,
        TaggedMaybeObject::from_tagged::<String>(pattern_handle.deref()),
        number_of_matches as usize,
    );
    if !HeapLayout::in_read_only_space(pattern_handle.deref().base) {
        WriteBarrier::for_range::<CompressedObjectSlot>(
            Isolate::heap(isolate),
            elems.deref().base,
            dst_slot,
            dst_slot.base.add(number_of_matches),
        );
    }
    let result = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_with_elements_u32(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::from_handle_fixed_array(elems),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        number_of_matches,
        AllocationType::Young,
    ));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

/// Update the LastMatchInfo.
/// ATOM.
pub const NUMBER_OF_CAPTURES: i32 = 0;
