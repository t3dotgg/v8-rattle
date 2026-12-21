// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-regexp.cc

use std::ptr;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{NULL_MAYBE, just};
use crate::lib::array::array_2;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::optional::{eq_value_value_tagged, optional_2};
use crate::lib::string::memchr;
use crate::lib::vector::vector;
use crate::src::base::flags::{bitand_2, bitand_4};
use crate::src::base::logging::{check, check_le, check_lt, unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, one_byte_vector, vector_of, vector_of_object};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, INT_SIZE, MAX_INT, MAX_UINT32, ShouldThrow, StoreOrigin};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::logging::{cmp_ge_impl_u32, cmp_lt_impl_i32_u32};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_3,
    assign_return_failure_on_exception_4, assign_return_failure_on_exception_5, assign_return_on_exception,
    assign_return_on_exception_2, assign_return_on_exception_6, return_on_exception, return_result_or_failure_2,
    throw_new_error_return_failure,
};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSmallVector, DirectHandleVector, Handle, HandleScope, Handle_2, direct_handle_tagged,
    indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::ArrayStorageAllocationMode;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::numbers::conversions::{number_to_int32, number_to_uint32, positive_number_to_uint32};
use crate::src::objects::casting::{cast, sbx_cast_direct_handle, sbx_cast_trusted_object, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TrustedFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{is_fixed_array, is_js_array, is_js_regexp_heap_object};
use crate::src::objects::hole::ExceptionHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpFlag, JSRegExpResultIndices, RegExpData, RegExpDataType, bitor,
};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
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
    CaptureState, EqualityType, FlatContent, InternalizedString, SeqOneByteString, SeqString, SeqTwoByteString, String,
    StringMatch,
};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{JSAny, Union, Union3};
use crate::src::regexp::regexp::{
    GlobalExecRunner, New, RegExp, ResultsCache, ResultsCacheMatchGlobalAtom, ResultsCacheType,
};
use crate::src::regexp::regexp_utils::Utils;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_builder::{FixedArrayBuilder, IncrementalStringBuilder, ReplacementStringBuilder};
use crate::src::strings::string_search::StringSearch;
use crate::src::utils::utils::printf;
use crate::third_party::highway::src::hwy::ops::generic_ops::{eq, reduce_sum, sub, sums_of2};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    Mask128, all_false, find_known_last_true, first_n_u16, first_n_u8, load_u, set_u16, set_u8, vec_from_mask_simd,
    zero,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::fixed_array::TaggedArrayBase, src::objects::heap_object::is_context_heap_object,
    src::objects::heap_object::is_js_object, src::objects::heap_object::is_js_receiver,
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
pub unsafe fn lookup_named_capture(
    name_matches: impl Fn(Tagged<String>) -> bool + Copy,
    capture_name_map: Tagged<TrustedFixedArray>,
    index_in_out: Ptr<i32>,
) -> i32 {
    let index_in_val = *index_in_out;
    // DCHECK_GE(index_in_val, 0);
    // TODO(jgruber): Sort capture_name_map and do binary search via
    // internalized strings.

    let mut maybe_capture_index: i32 = -1;
    let named_capture_count = *Ptr::to(&mut capture_name_map.ulength()).value_move() >> 1;
    // DCHECK_LE(static_cast<uint32_t>(index_in_val), named_capture_count);
    for j in index_in_val as u32..named_capture_count {
        // The format of {capture_name_map} is documented at
        // JSRegExp::kIrregexpCaptureNameMapIndex.
        let name_ix = j * 2;
        let index_ix = j * 2 + 1;
        let capture_name = cast::<String, Object, _, Tagged<String>>(capture_name_map.get(name_ix));
        if !name_matches(capture_name) {
            continue;
        }
        maybe_capture_index = Smi::to_int(capture_name_map.get(index_ix));
        *index_in_out.m() = (j + 1) as i32;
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
    pub unsafe fn destroy(&self) {
        self.replacement_substrings.destroy();
        self.parts.destroy();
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
    // DCHECK_LE(0, from);
    // DCHECK_GT(to, from);
    pub unsafe fn replacement_sub_string(from: i32, to: i32) -> Self { Self::new(from.wrapping_neg(), to) }

    /// If tag <= 0 then it is the negation of a start index of a substring of
    /// the replacement pattern, otherwise it's a value from PartType.
    #[inline]
    pub unsafe fn new(tag: i32, data: i32) -> Self {
        // Must be non-positive or a PartType value.
        rt::dcheck!(tag < CompiledReplacement::NUMBER_OF_PART_TYPES as i32);
        Self { tag, data }
    }
}

impl CompiledReplacement {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.parts.construct();
        self.replacement_substrings.construct(isolate);
    }

    /// Number of distinct parts of the replacement pattern.
    #[inline]
    pub unsafe fn parts(&self) -> u32 { self.parts.size() as u32 }

    #[inline]
    pub unsafe fn parse_replacement_pattern_u8(
        &self,
        characters: Vector<u8>,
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
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(
                                    last, next_index,
                                )));
                                last = next_index.wrapping_add(1); // Continue after the second "$".
                            } else {
                                // Let the next substring start with the second "$".
                                last = next_index;
                            }
                            i = next_index;
                        }
                        b'`' => {
                            if i > last {
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, i)));
                            }
                            self.parts.emplace_back(Ptr::to(&mut ReplacementPart::subject_prefix()));
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        b'\'' => {
                            if i > last {
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, i)));
                            }
                            self.parts.emplace_back(Ptr::to(&mut ReplacementPart::subject_suffix(subject_length)));
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        b'&' => {
                            if i > last {
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, i)));
                            }
                            self.parts.emplace_back(Ptr::to(&mut ReplacementPart::subject_match()));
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
                                    self.parts
                                        .emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, i)));
                                }
                                // DCHECK(capture_ref <= capture_count);
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::subject_capture(capture_ref)));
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
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, i)));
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
                                capture_index = lookup_named_capture(
                                    move |capture_name: Tagged<String>| {
                                        capture_name
                                            .is_equal_to::<{ EqualityType::WholeString as i32 }, _>(requested_name)
                                    },
                                    capture_name_map,
                                    capture_name_map_index.p(),
                                );
                                // DCHECK(capture_index == -1 || (1 <= capture_index && capture_index <= capture_count));
                                self.parts.emplace_back(Ptr::to(&mut if capture_index == -1 {
                                    ReplacementPart::empty_replacement()
                                } else {
                                    ReplacementPart::subject_capture(capture_index)
                                }));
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
                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, length)));
            }
        }
        false
    }

    #[inline]
    pub unsafe fn parse_replacement_pattern_u16(
        &self,
        characters: Vector<u16>,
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
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, next_index)));
                                last = next_index.wrapping_add(1);  // Continue after the second "$".
                            } else {
                                // Let the next substring start with the second "$".
                                last = next_index;
                            }
                            i = next_index;
                        }
                        96 /* '`' */ => {
                            if i > last {
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, i)));
                            }
                            self.parts.emplace_back(Ptr::to(&mut ReplacementPart::subject_prefix()));
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        39 /* '\'' */ => {
                            if i > last {
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, i)));
                            }
                            self.parts.emplace_back(Ptr::to(&mut ReplacementPart::subject_suffix(subject_length)));
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        38 /* '&' */ => {
                            if i > last {
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, i)));
                            }
                            self.parts.emplace_back(Ptr::to(&mut ReplacementPart::subject_match()));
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
                                    self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, i)));
                                }
    // DCHECK(capture_ref <= capture_count);
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::subject_capture(capture_ref)));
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
                                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, i)));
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
                                capture_index = lookup_named_capture(move |capture_name: Tagged<String>| capture_name.is_equal_to::<{ EqualityType::WholeString as i32 }, _>(requested_name), capture_name_map, capture_name_map_index.p());
    // DCHECK(capture_index == -1 || (1 <= capture_index && capture_index <= capture_count));
                                self.parts.emplace_back(Ptr::to(&mut if capture_index == -1 { ReplacementPart::empty_replacement() } else { ReplacementPart::subject_capture(capture_index) }));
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
                self.parts.emplace_back(Ptr::to(&mut ReplacementPart::replacement_sub_string(last, length)));
            }
        }
        false
    }
}

impl rt::Destroy for CompiledReplacement {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompiledReplacement) { CompiledReplacement::destroy(&*this) }
}

impl CompiledReplacement {
    /// Return whether the replacement is simple.
    pub unsafe fn compile(
        &self,
        isolate: Ptr<Isolate>,
        regexp: DirectHandle<JSRegExp>,
        regexp_data: DirectHandle<RegExpData>,
        mut replacement: DirectHandle<String>,
        capture_count: i32,
        subject_length: i32,
    ) -> bool {
        {
            let no_gc = DisallowGarbageCollection::new();
            rt::local!(FlatContent, mut content = replacement.get_flat_content(no_gc.p()));
            rt::dcheck!(content.is_flat());
            let mut capture_name_map = <Tagged<TrustedFixedArray>>::new();
            if capture_count > 0 {
                // capture_count > 0 implies IrRegExpData. Since capture_count is in
                // trusted space, this is not a SBXCHECK.
                let re_data = trusted_cast::<IrRegExpData, RegExpData, _, Tagged<IrRegExpData>>(regexp_data.deref());
                if re_data.has_capture_name_map() {
                    capture_name_map = re_data.capture_name_map();
                }
            }
            let simple: bool = if content.is_one_byte() {
                self.parse_replacement_pattern_u8(
                    content.to_one_byte_vector(),
                    capture_name_map,
                    capture_count,
                    subject_length,
                )
            } else {
                self.parse_replacement_pattern_u16(
                    content.to_uc16_vector(),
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
        self.replacement_substrings.reserve(self.parts() as usize);
        let mut substring_index: i32 = 0;
        for part in rt::each(self.parts.begin_mut(), self.parts.end_mut()) {
            let tag = part.tag;
            if tag <= 0 {
                // A replacement string slice.
                let from = tag.wrapping_neg();
                let to = part.data;
                self.replacement_substrings.emplace_back::<DirectHandle<String>>(Ptr::to(
                    &mut isolate.factory().new_sub_string_direct_handle(replacement, from as u32, to as u32),
                ));
                part.m().tag = Self::REPLACEMENT_SUBSTRING as i32;
                part.m().data = substring_index;
                substring_index = substring_index.wrapping_add(1);
            } else if tag == Self::REPLACEMENT_STRING as i32 {
                self.replacement_substrings.emplace_back::<Ptr<DirectHandle<String>>>(replacement.p());
                part.m().data = substring_index;
                substring_index = substring_index.wrapping_add(1);
            }
        }
        false
    }

    /// Use Apply only if Compile returned false.
    pub unsafe fn apply(
        &self,
        builder: Ptr<ReplacementStringBuilder>,
        match_from: i32,
        match_to: i32,
        match_: Ptr<i32>,
    ) {
        // DCHECK_LT(0, parts.size());
        for part in rt::each(self.parts.begin_mut(), self.parts.end_mut()) {
            match part.tag as CompiledReplacementPartType {
                Self::SUBJECT_PREFIX => {
                    if match_from > 0 {
                        builder.add_subject_slice(0, match_from);
                    }
                }
                Self::SUBJECT_SUFFIX => {
                    let subject_length = part.data;
                    if match_to < subject_length {
                        builder.add_subject_slice(match_to, subject_length);
                    }
                }
                Self::SUBJECT_CAPTURE => {
                    let capture = part.data;
                    let from = *match_.offset(capture.wrapping_mul(2) as isize);
                    let to = *match_.offset(capture.wrapping_mul(2).wrapping_add(1) as isize);
                    if from >= 0 && to > from {
                        builder.add_subject_slice(from, to);
                    }
                }
                Self::REPLACEMENT_SUBSTRING | Self::REPLACEMENT_STRING => {
                    builder.add_string(*self.replacement_substrings.index_mut(part.data as usize));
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
    subject: Vector<u8>,
    pattern: u8,
    indices: Ptr<vector<i32, allocator<i32>>>,
    mut limit: u32,
    start_index: i32,
) {
    rt::dcheck!(0 < limit);
    // Collect indices of pattern in subject using memchr.
    // Stop after finding at most limit values.
    let subject_start = subject.begin();
    let subject_end = subject_start.offset(subject.length() as isize);
    let mut pos = subject_start.offset(start_index as isize);
    while limit > 0 {
        pos = memchr(pos.cast(), pattern as i32, rt::ptr_diff(subject_end, pos) as usize).cast();
        if pos.is_null() {
            return;
        }
        indices.push_back_move(rt::ptr_diff(pos, subject_start) as i32);
        pos = pos.add(1);
        limit -= 1;
    }
}

pub unsafe fn find_two_byte_string_indices(
    subject: Vector<u16>,
    pattern: u16,
    indices: Ptr<vector<i32, allocator<i32>>>,
    mut limit: u32,
    start_index: i32,
) {
    rt::dcheck!(0 < limit);
    let subject_start = subject.begin();
    let subject_end = subject_start.offset(subject.length() as isize);
    let mut pos = subject_start.offset(start_index as isize);
    while pos < subject_end && limit > 0 {
        if *pos == pattern {
            indices.push_back_move(rt::ptr_diff(pos, subject_start) as i32);
            limit -= 1;
        }
        pos = pos.add(1);
    }
}

pub unsafe fn find_string_indices<SubjectChar: Copy, PatternChar: Copy>(
    isolate: Ptr<Isolate>,
    subject: Vector<SubjectChar>,
    pattern: Vector<PatternChar>,
    indices: Ptr<vector<i32, allocator<i32>>>,
    mut limit: u32,
    start_index: i32,
) where
    StringSearch<PatternChar, SubjectChar>: New<PatternChar>,
{
    // DCHECK_LT(0, limit);
    // Collect indices of pattern in subject.
    // Stop after finding at most limit values.
    let pattern_length = pattern.length();
    let mut index = start_index;
    let search = <StringSearch<PatternChar, SubjectChar> as New<PatternChar>>::new(isolate, pattern);
    while limit > 0 {
        index = search.search(subject, index);
        if index < 0 {
            return;
        }
        indices.push_back_copy(index);
        index = index.wrapping_add(pattern_length);
        limit -= 1;
    }
}

pub unsafe fn find_string_indices_dispatch(
    isolate: Ptr<Isolate>,
    subject: Tagged<String>,
    pattern: Tagged<String>,
    indices: Ptr<vector<i32, allocator<i32>>>,
    mut limit: u32,
    first_index: i32,
) {
    let mut start_index: i32 = 0;
    if first_index >= 0 {
        indices.push_back_copy(first_index);
        limit = limit.wrapping_sub(1);
        if limit == 0 {
            return;
        }
        start_index = first_index.wrapping_add(pattern.length() as i32);
    }
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut subject_content = subject.get_flat_content(no_gc.p()));
    rt::local!(FlatContent, mut pattern_content = pattern.get_flat_content(no_gc.p()));
    rt::dcheck!(subject_content.is_flat());
    rt::dcheck!(pattern_content.is_flat());
    if subject_content.is_one_byte() {
        let subject_vector = subject_content.to_one_byte_vector();
        if pattern_content.is_one_byte() {
            let pattern_vector = pattern_content.to_one_byte_vector();
            if pattern_vector.length() == 1 {
                find_one_byte_string_indices(subject_vector, *pattern_vector.index(0), indices, limit, start_index);
            } else {
                find_string_indices(isolate, subject_vector, pattern_vector, indices, limit, start_index);
            }
        } else {
            find_string_indices(isolate, subject_vector, pattern_content.to_uc16_vector(), indices, limit, start_index);
        }
    } else {
        let subject_vector = subject_content.to_uc16_vector();
        if pattern_content.is_one_byte() {
            let pattern_vector = pattern_content.to_one_byte_vector();
            if pattern_vector.length() == 1 {
                find_two_byte_string_indices(
                    subject_vector,
                    *pattern_vector.index(0) as u16,
                    indices,
                    limit,
                    start_index,
                );
            } else {
                find_string_indices(isolate, subject_vector, pattern_vector, indices, limit, start_index);
            }
        } else {
            let pattern_vector = pattern_content.to_uc16_vector();
            if pattern_vector.length() == 1 {
                find_two_byte_string_indices(subject_vector, *pattern_vector.index(0), indices, limit, start_index);
            } else {
                find_string_indices(isolate, subject_vector, pattern_vector, indices, limit, start_index);
            }
        }
    }
}

pub unsafe fn get_rewound_regexp_indices_list(isolate: Ptr<Isolate>) -> Ptr<vector<i32, allocator<i32>>> {
    let list = isolate.regexp_indices();
    list.clear();
    list
}

pub unsafe fn truncate_regexp_indices_list(isolate: Ptr<Isolate>) {
    // Same size as smallest zone segment, preserving behavior from the
    // runtime zone.
    // TODO(jgruber): Consider removing the reusable regexp_indices list and
    // simply allocating a new list each time. It feels like we're needlessly
    // optimizing an edge case.
    let indices = isolate.regexp_indices();
    if indices.capacity() > MAX_REGEXP_INDICES_LIST_CAPACITY as usize {
        // Throw away backing storage.
        indices.clear();
        indices.shrink_to_fit();
    }
}

/// Same size as smallest zone segment, preserving behavior from the
/// runtime zone.
/// TODO(jgruber): Consider removing the reusable regexp_indices list and
/// simply allocating a new list each time. It feels like we're needlessly
/// optimizing an edge case.
pub const MAX_REGEXP_INDICES_LIST_CAPACITY: i32 = 8 * KB / INT_SIZE;

pub unsafe fn string_replace_global_atom_regexp_with_string_seq_one_byte_string(
    isolate: Ptr<Isolate>,
    subject: DirectHandle<String>,
    pattern_regexp: DirectHandle<JSRegExp>,
    replacement: DirectHandle<String>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
    regexp_data: DirectHandle<AtomRegExpData>,
) -> TaggedUnion<Union<ExceptionHole, String>> {
    // DCHECK(subject->is_flat());
    // DCHECK(replacement->is_flat());
    let indices = get_rewound_regexp_indices_list(isolate);
    let pattern = regexp_data.pattern();
    let subject_len = subject.length() as i32;
    let pattern_len = pattern.length() as i32;
    let replacement_len = replacement.length() as i32;
    find_string_indices_dispatch(isolate, subject.deref(), pattern, indices, 0xFFFFFFFF, -1);
    if indices.empty() {
        return TaggedUnion::from_tagged(subject.deref());
    }
    // Detect integer overflow.
    let result_len_64 = (replacement_len as isize - pattern_len as isize)
        .wrapping_mul(indices.size() as isize)
        .wrapping_add(subject_len as isize);
    let result_len: i32 = if result_len_64 > String::MAX_LENGTH as isize { MAX_INT } else { result_len_64 as i32 };
    if result_len == 0 {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_string());
    }
    let mut subject_pos: i32 = 0;
    let mut result_pos: i32 = 0;
    let maybe_res: MaybeDirectHandle<SeqString> = if SeqOneByteString::HAS_ONE_BYTE_ENCODING {
        MaybeDirectHandle::<SeqString>::from_maybe_handle_2(isolate.factory().new_raw_one_byte_string(
            result_len as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ))
    } else {
        MaybeDirectHandle::<SeqString>::from_maybe_handle_2(isolate.factory().new_raw_two_byte_string(
            result_len as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ))
    };
    let mut untyped_res = <DirectHandle<SeqString>>::new();
    if !maybe_res.to(untyped_res.p()) {
        // DCHECK((isolate)->has_exception());
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    let result = cast::<SeqOneByteString, SeqString, _, DirectHandle<SeqOneByteString>>(untyped_res);
    let no_gc = DisallowGarbageCollection::new();
    for index in rt::values(indices.begin_mut().__i, indices.end_mut().__i) {
        // Copy non-matched subject content.
        if subject_pos < index {
            String::write_to_flat(
                subject.deref(),
                result.get_chars(no_gc).offset(result_pos as isize),
                subject_pos as u32,
                index.wrapping_sub(subject_pos) as u32,
            );
            result_pos = result_pos.wrapping_add(index.wrapping_sub(subject_pos));
        }
        // Replace match.
        if replacement_len > 0 {
            String::write_to_flat(
                replacement.deref(),
                result.get_chars(no_gc).offset(result_pos as isize),
                0,
                replacement_len as u32,
            );
            result_pos = result_pos.wrapping_add(replacement_len);
        }
        subject_pos = index.wrapping_add(pattern_len);
    }
    // Add remaining subject content at the end.
    if subject_pos < subject_len {
        String::write_to_flat(
            subject.deref(),
            result.get_chars(no_gc).offset(result_pos as isize),
            subject_pos as u32,
            subject_len.wrapping_sub(subject_pos) as u32,
        );
    }
    let mut match_indices: [i32; 2] = [*indices.back_mut(), (*indices.back_mut()).wrapping_add(pattern_len)];
    RegExp::set_last_match_info(isolate, last_match_info, subject, 0, match_indices.p().cast());
    truncate_regexp_indices_list(isolate);
    TaggedUnion::from_tagged(result.deref())
}

pub unsafe fn string_replace_global_atom_regexp_with_string_seq_two_byte_string(
    isolate: Ptr<Isolate>,
    subject: DirectHandle<String>,
    pattern_regexp: DirectHandle<JSRegExp>,
    replacement: DirectHandle<String>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
    regexp_data: DirectHandle<AtomRegExpData>,
) -> TaggedUnion<Union<ExceptionHole, String>> {
    // DCHECK(subject->is_flat());
    // DCHECK(replacement->is_flat());
    let indices = get_rewound_regexp_indices_list(isolate);
    let pattern = regexp_data.pattern();
    let subject_len = subject.length() as i32;
    let pattern_len = pattern.length() as i32;
    let replacement_len = replacement.length() as i32;
    find_string_indices_dispatch(isolate, subject.deref(), pattern, indices, 0xFFFFFFFF, -1);
    if indices.empty() {
        return TaggedUnion::from_tagged(subject.deref());
    }
    // Detect integer overflow.
    let result_len_64 = (replacement_len as isize - pattern_len as isize)
        .wrapping_mul(indices.size() as isize)
        .wrapping_add(subject_len as isize);
    let result_len: i32 = if result_len_64 > String::MAX_LENGTH as isize { MAX_INT } else { result_len_64 as i32 };
    if result_len == 0 {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_string());
    }
    let mut subject_pos: i32 = 0;
    let mut result_pos: i32 = 0;
    let maybe_res: MaybeDirectHandle<SeqString> = if SeqTwoByteString::HAS_ONE_BYTE_ENCODING {
        MaybeDirectHandle::<SeqString>::from_maybe_handle_2(isolate.factory().new_raw_one_byte_string(
            result_len as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ))
    } else {
        MaybeDirectHandle::<SeqString>::from_maybe_handle_2(isolate.factory().new_raw_two_byte_string(
            result_len as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ))
    };
    let mut untyped_res = <DirectHandle<SeqString>>::new();
    if !maybe_res.to(untyped_res.p()) {
        // DCHECK((isolate)->has_exception());
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    let result = cast::<SeqTwoByteString, SeqString, _, DirectHandle<SeqTwoByteString>>(untyped_res);
    let no_gc = DisallowGarbageCollection::new();
    for index in rt::values(indices.begin_mut().__i, indices.end_mut().__i) {
        // Copy non-matched subject content.
        if subject_pos < index {
            String::write_to_flat(
                subject.deref(),
                result.get_chars(no_gc).offset(result_pos as isize),
                subject_pos as u32,
                index.wrapping_sub(subject_pos) as u32,
            );
            result_pos = result_pos.wrapping_add(index.wrapping_sub(subject_pos));
        }
        // Replace match.
        if replacement_len > 0 {
            String::write_to_flat(
                replacement.deref(),
                result.get_chars(no_gc).offset(result_pos as isize),
                0,
                replacement_len as u32,
            );
            result_pos = result_pos.wrapping_add(replacement_len);
        }
        subject_pos = index.wrapping_add(pattern_len);
    }
    // Add remaining subject content at the end.
    if subject_pos < subject_len {
        String::write_to_flat(
            subject.deref(),
            result.get_chars(no_gc).offset(result_pos as isize),
            subject_pos as u32,
            subject_len.wrapping_sub(subject_pos) as u32,
        );
    }
    let mut match_indices: [i32; 2] = [*indices.back_mut(), (*indices.back_mut()).wrapping_add(pattern_len)];
    RegExp::set_last_match_info(isolate, last_match_info, subject, 0, match_indices.p().cast());
    truncate_regexp_indices_list(isolate);
    TaggedUnion::from_tagged(result.deref())
}

pub unsafe fn string_replace_global_regexp_with_string(
    isolate: Ptr<Isolate>,
    subject: DirectHandle<String>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    replacement: DirectHandle<String>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
) -> TaggedUnion<Union<ExceptionHole, String>> {
    // DCHECK(subject->is_flat());
    // DCHECK(replacement->is_flat());
    let capture_count = regexp_data.capture_count();
    let subject_length = subject.length() as i32;
    // Ensure the RegExp is compiled so we can access the capture-name map.
    if !RegExp::ensure_fully_compiled(isolate, regexp_data, subject) {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    rt::object!(compiled_replacement = CompiledReplacement::construct(isolate));
    let simple_replace =
        compiled_replacement.compile(isolate, regexp, regexp_data, replacement, capture_count, subject_length);
    // Shortcut for simple non-regexp global replacements.
    if matches!(regexp_data.type_tag(), RegExpDataType::ATOM) && simple_replace {
        if subject.is_one_byte_representation() && replacement.is_one_byte_representation() {
            return string_replace_global_atom_regexp_with_string_seq_one_byte_string(
                isolate,
                subject,
                regexp,
                replacement,
                last_match_info,
                trusted_cast::<AtomRegExpData, RegExpData, _, _>(regexp_data),
            );
        } else {
            return string_replace_global_atom_regexp_with_string_seq_two_byte_string(
                isolate,
                subject,
                regexp,
                replacement,
                last_match_info,
                trusted_cast::<AtomRegExpData, RegExpData, _, _>(regexp_data),
            );
        }
    }
    rt::object!(
        runner = GlobalExecRunner::construct(direct_handle_tagged(regexp_data.deref(), isolate), subject, isolate)
    );
    if runner.has_exception() {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    let mut current_match = runner.fetch_next();
    if current_match.is_null() {
        if runner.has_exception() {
            return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
        }
        return TaggedUnion::from_tagged(subject.deref());
    }
    // Guessing the number of parts that the final result string is built
    // from. Global regexps can match any number of times, so we guess
    // conservatively.
    let expected_parts = compiled_replacement.parts().wrapping_add(1).wrapping_mul(4).wrapping_add(1);
    // TODO(v8:12843): improve the situation where the expected_parts exceeds
    // the maximum size of the backing store.
    rt::local!(builder = ReplacementStringBuilder::construct(isolate.heap_mut(), subject, expected_parts));
    let mut prev: i32 = 0;
    loop {
        let start = *current_match.add(0);
        let end = *current_match.add(1);
        if prev < start {
            builder.add_subject_slice(prev, start);
        }
        if simple_replace {
            builder.add_string(replacement);
        } else {
            compiled_replacement.apply(builder, start, end, current_match);
        }
        prev = end;
        current_match = runner.fetch_next();
        if current_match.is_null() {
            break;
        }
    }
    if runner.has_exception() {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    if prev < subject_length {
        builder.add_subject_slice(prev, subject_length);
    }
    RegExp::set_last_match_info(isolate, last_match_info, subject, capture_count, runner.last_successful_match());
    let mut result = <DirectHandle<String>>::new();
    if !builder.to_string().to(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedUnion::from_tagged(result.deref());
}

pub unsafe fn string_replace_global_regexp_with_empty_string_seq_one_byte_string(
    isolate: Ptr<Isolate>,
    subject: DirectHandle<String>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
) -> TaggedUnion<Union<ExceptionHole, String>> {
    // DCHECK(subject->is_flat());
    // Shortcut for simple non-regexp global replacements.
    if matches!(regexp_data.type_tag(), RegExpDataType::ATOM) {
        let empty_string = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().empty_string());
        if subject.is_one_byte_representation() {
            return string_replace_global_atom_regexp_with_string_seq_one_byte_string(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                trusted_cast::<AtomRegExpData, RegExpData, _, _>(regexp_data),
            );
        } else {
            return string_replace_global_atom_regexp_with_string_seq_two_byte_string(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                trusted_cast::<AtomRegExpData, RegExpData, _, _>(regexp_data),
            );
        }
    }
    rt::object!(
        runner = GlobalExecRunner::construct(direct_handle_tagged(regexp_data.deref(), isolate), subject, isolate)
    );
    if runner.has_exception() {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    let mut current_match = runner.fetch_next();
    if current_match.is_null() {
        if runner.has_exception() {
            return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
        }
        return TaggedUnion::from_tagged(subject.deref());
    }
    let mut start = *current_match.add(0);
    let mut end = *current_match.add(1);
    let capture_count = regexp_data.capture_count();
    let subject_length = subject.length() as i32;
    let new_length = subject_length.wrapping_sub(end.wrapping_sub(start));
    if new_length == 0 {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_string());
    }
    let answer: DirectHandle<SeqOneByteString> = if SeqOneByteString::HAS_ONE_BYTE_ENCODING {
        <DirectHandle<SeqOneByteString>>::from_handle(cast::<
            SeqOneByteString,
            SeqOneByteString,
            _,
            Handle_2<SeqOneByteString>,
        >(
            isolate
                .factory()
                .new_raw_one_byte_string(new_length as u32, AllocationType::Young, AllocationHint::new())
                .to_handle_checked(),
        ))
    } else {
        <DirectHandle<SeqOneByteString>>::from_handle(cast::<
            SeqOneByteString,
            SeqTwoByteString,
            _,
            Handle_2<SeqOneByteString>,
        >(
            isolate
                .factory()
                .new_raw_two_byte_string(new_length as u32, AllocationType::Young, AllocationHint::new())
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
            let no_gc = DisallowGarbageCollection::new();
            String::write_to_flat(
                subject.deref(),
                answer.get_chars(no_gc).offset(position as isize),
                prev as u32,
                start.wrapping_sub(prev) as u32,
            );
            position = position.wrapping_add(start.wrapping_sub(prev));
        }
        prev = end;
        current_match = runner.fetch_next();
        if current_match.is_null() {
            break;
        }
    }
    if runner.has_exception() {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    RegExp::set_last_match_info(isolate, last_match_info, subject, capture_count, runner.last_successful_match());
    if prev < subject_length {
        // Add substring subject[prev;length] to answer string.
        let no_gc = DisallowGarbageCollection::new();
        String::write_to_flat(
            subject.deref(),
            answer.get_chars(no_gc).offset(position as isize),
            prev as u32,
            subject_length.wrapping_sub(prev) as u32,
        );
        position = position.wrapping_add(subject_length.wrapping_sub(prev));
    }
    TaggedUnion::from_tagged(
        SeqString::truncate(
            isolate,
            Handle_2::from_handle(indirect_handle_with_isolate(answer, isolate)),
            position as u32,
        )
        .deref(),
    )
}

pub unsafe fn string_replace_global_regexp_with_empty_string_seq_two_byte_string(
    isolate: Ptr<Isolate>,
    subject: DirectHandle<String>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    last_match_info: DirectHandle<RegExpMatchInfo>,
) -> TaggedUnion<Union<ExceptionHole, String>> {
    // DCHECK(subject->is_flat());
    // Shortcut for simple non-regexp global replacements.
    if matches!(regexp_data.type_tag(), RegExpDataType::ATOM) {
        let empty_string = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().empty_string());
        if subject.is_one_byte_representation() {
            return string_replace_global_atom_regexp_with_string_seq_one_byte_string(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                trusted_cast::<AtomRegExpData, RegExpData, _, _>(regexp_data),
            );
        } else {
            return string_replace_global_atom_regexp_with_string_seq_two_byte_string(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                trusted_cast::<AtomRegExpData, RegExpData, _, _>(regexp_data),
            );
        }
    }
    rt::object!(
        runner = GlobalExecRunner::construct(direct_handle_tagged(regexp_data.deref(), isolate), subject, isolate)
    );
    if runner.has_exception() {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    let mut current_match = runner.fetch_next();
    if current_match.is_null() {
        if runner.has_exception() {
            return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
        }
        return TaggedUnion::from_tagged(subject.deref());
    }
    let mut start = *current_match.add(0);
    let mut end = *current_match.add(1);
    let capture_count = regexp_data.capture_count();
    let subject_length = subject.length() as i32;
    let new_length = subject_length.wrapping_sub(end.wrapping_sub(start));
    if new_length == 0 {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_string());
    }
    let answer: DirectHandle<SeqTwoByteString> = if SeqTwoByteString::HAS_ONE_BYTE_ENCODING {
        <DirectHandle<SeqTwoByteString>>::from_handle(cast::<
            SeqTwoByteString,
            SeqOneByteString,
            _,
            Handle_2<SeqTwoByteString>,
        >(
            isolate
                .factory()
                .new_raw_one_byte_string(new_length as u32, AllocationType::Young, AllocationHint::new())
                .to_handle_checked(),
        ))
    } else {
        <DirectHandle<SeqTwoByteString>>::from_handle(cast::<
            SeqTwoByteString,
            SeqTwoByteString,
            _,
            Handle_2<SeqTwoByteString>,
        >(
            isolate
                .factory()
                .new_raw_two_byte_string(new_length as u32, AllocationType::Young, AllocationHint::new())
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
            let no_gc = DisallowGarbageCollection::new();
            String::write_to_flat(
                subject.deref(),
                answer.get_chars(no_gc).offset(position as isize),
                prev as u32,
                start.wrapping_sub(prev) as u32,
            );
            position = position.wrapping_add(start.wrapping_sub(prev));
        }
        prev = end;
        current_match = runner.fetch_next();
        if current_match.is_null() {
            break;
        }
    }
    if runner.has_exception() {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    RegExp::set_last_match_info(isolate, last_match_info, subject, capture_count, runner.last_successful_match());
    if prev < subject_length {
        // Add substring subject[prev;length] to answer string.
        let no_gc = DisallowGarbageCollection::new();
        String::write_to_flat(
            subject.deref(),
            answer.get_chars(no_gc).offset(position as isize),
            prev as u32,
            subject_length.wrapping_sub(prev) as u32,
        );
        position = position.wrapping_add(subject_length.wrapping_sub(prev));
    }
    TaggedUnion::from_tagged(
        SeqString::truncate(
            isolate,
            Handle_2::from_handle(indirect_handle_with_isolate(answer, isolate)),
            position as u32,
        )
        .deref(),
    )
}

pub unsafe fn runtime_string_split(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_split_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_split_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let mut subject = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let mut pattern = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let limit = number_to_uint32(args.index(2));
    let first_index = number_to_int32(args.index(3));
    let _cmp = cmp_lt_impl_i32_u32(0, limit);
    rt::check!(_cmp, v8_fatal, c"0 < limit");
    let subject_length = subject.length() as i32;
    let pattern_length = pattern.length() as i32;
    check_lt!(0, pattern_length, c"0 < pattern_length");
    if limit == 0xFFFFFFFF {
        let mut last_match_cache_unused = <Tagged<FixedArray>>::new();
        let cached_answer = DirectHandle::<Object, Handle<Object>>::with_object_object(
            ResultsCache::lookup(
                isolate.heap_mut(),
                subject.deref(),
                TaggedObject::from_tagged_impl(pattern.deref().base.base),
                last_match_cache_unused.p(),
                ResultsCacheType::STRING_SPLIT_SUBSTRINGS,
            ),
            isolate,
        );
        if cached_answer.deref_object().ne(Smi::zero().base) {
            // The cache FixedArray is a COW-array and can therefore be reused.
            let result = <DirectHandle<JSArray>>::from_handle(isolate.factory().new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(cast::<FixedArray, Object, _, _>(cached_answer)),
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
    if (indices.size() as u32) < limit {
        indices.push_back_copy(subject_length);
    }
    // The list indices now contains the end of each part to create.

    // Create JSArray of substrings separated by separator.
    let part_count = indices.size() as i32;
    let result = <DirectHandle<JSArray>>::from_handle(isolate.factory().new_js_array_elements_kind(
        ElementsKind::PACKED_ELEMENTS,
        part_count as u32,
        part_count as u32,
        ArrayStorageAllocationMode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
        AllocationType::Young,
    ));
    rt::dcheck!(JSObject::has_object_elements(&result));
    let elements = <DirectHandle<FixedArray>>::with_object(
        cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(result.elements()),
        isolate,
    );
    if part_count == 1 && *indices.at_mut(0) == subject_length {
        elements.set_value(0, TaggedObject::from_tagged_impl(subject.deref().base.base), DEFAULT_MODE);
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
                    let part_end = *indices.at_mut(i as usize);
                    let substring = <DirectHandle<String>>::from_handle(isolate.factory().new_proper_sub_string(
                        subject,
                        part_start as u32,
                        part_end as u32,
                    ));
                    elements.set_value(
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
        if result.has_object_elements() {
            ResultsCache::enter(
                isolate,
                subject,
                DirectHandle::from_direct_handle(pattern),
                elements,
                DirectHandle::from_handle(isolate.factory().empty_fixed_array()),
                ResultsCacheType::STRING_SPLIT_SUBSTRINGS,
            );
        }
    }
    truncate_regexp_indices_list(isolate);
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn regexp_exec(
    isolate: Ptr<Isolate>,
    regexp_data: DirectHandle<RegExpData>,
    subject: DirectHandle<String>,
    index: i32,
    result_offsets_vector: Ptr<i32>,
    result_offsets_vector_length: u32,
) -> optional_2<i32> {
    // Due to the way the JS calls are constructed this must be less than the
    // length of a string, i.e. it is always a Smi.  We check anyway for security.
    check_le!(0, index, c"0 <= index");
    let _cmp = cmp_ge_impl_u32(subject.length(), index);
    rt::check!(_cmp, v8_fatal, c"subject->length() >= index");
    isolate.counters().regexp_entry_runtime().increment(1);
    RegExp::exec_(isolate, regexp_data, subject, index, result_offsets_vector, result_offsets_vector_length)
}

pub unsafe fn experimental_oneshot_exec(
    isolate: Ptr<Isolate>,
    regexp_data: DirectHandle<RegExpData>,
    subject: DirectHandle<String>,
    index: i32,
    result_offsets_vector: Ptr<i32>,
    result_offsets_vector_length: u32,
) -> optional_2<i32> {
    let _cmp = cmp_ge_impl_u32(
        result_offsets_vector_length,
        JSRegExp::registers_for_capture_count(regexp_data.capture_count()),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"result_offsets_vector_length >= JSRegExp::RegistersForCaptureCount(regexp_data->capture_count())"
    );
    // Due to the way the JS calls are constructed this must be less than the
    // length of a string, i.e. it is always a Smi.  We check anyway for security.
    check_le!(0, index, c"0 <= index");
    let _cmp = cmp_ge_impl_u32(subject.length(), index);
    rt::check!(_cmp, v8_fatal, c"subject->length() >= index");
    isolate.counters().regexp_entry_runtime().increment(1);
    RegExp::experimental_oneshot_exec(
        isolate,
        regexp_data,
        subject,
        index,
        result_offsets_vector,
        result_offsets_vector_length,
    )
}

pub unsafe fn runtime_regexp_exec(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_exec_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_exec_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let regexp_data =
        <DirectHandle<RegExpData>>::from_handle(sbx_cast_trusted_object::<RegExpData, CastTraitsRegExpData>(
            trusted_cast::<TrustedObject, Object, _, _>(args.at::<Object, Handle<Object>>(0)),
        ));
    let subject = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let mut index: i32 = 0;
    check!(Object::to_int32_object(args.index(2), index.p()), c"Object::ToInt32(args[2], &index)");
    let mut result_offsets_vector_length: u32 = 0;
    check!(
        Object::to_uint32(args.index(3), result_offsets_vector_length.p()),
        c"Object::ToUint32(args[3], &result_offsets_vector_length)"
    );
    // This untagged arg must be passed as an implicit arg.
    let result_offsets_vector = Ptr::new(isolate.isolate_data_mut().regexp_exec_vector_argument() as *mut i32);
    rt::dcheck!(!result_offsets_vector.is_null());
    let result = regexp_exec(isolate, regexp_data, subject, index, result_offsets_vector, result_offsets_vector_length);
    // DCHECK_EQ(!result, isolate->has_exception());
    if !result.to_bool() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(Smi::from_int(*result.value_mut()).base)
}

pub unsafe fn runtime_regexp_grow_regexp_match_info(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_grow_regexp_match_info_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_grow_regexp_match_info_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let match_info =
        <DirectHandle<RegExpMatchInfo>>::from_handle(args.at::<RegExpMatchInfo, Handle_2<RegExpMatchInfo>>(0));
    let mut register_count: i32 = 0;
    check!(Object::to_int32_object(args.index(1), register_count.p()), c"Object::ToInt32(args[1], &register_count)");
    // We never pass anything besides the global last_match_info.
    // DCHECK_EQ(*match_info, *isolate->regexp_last_match_info());
    let result =
        RegExpMatchInfo::reserve_captures(isolate, match_info, JSRegExp::capture_count_for_registers(register_count));
    if result.deref().base.base.ne(match_info.deref().base.base) {
        isolate.native_context().set_regexp_last_match_info(result.deref());
    }
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_regexp_experimental_oneshot_exec(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_experimental_oneshot_exec_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_experimental_oneshot_exec_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let regexp_data =
        <DirectHandle<RegExpData>>::from_handle(sbx_cast_trusted_object::<RegExpData, CastTraitsRegExpData>(
            trusted_cast::<TrustedObject, Object, _, _>(args.at::<Object, Handle<Object>>(0)),
        ));
    let subject = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let mut index: i32 = 0;
    check!(Object::to_int32_object(args.index(2), index.p()), c"Object::ToInt32(args[2], &index)");
    let mut result_offsets_vector_length: u32 = 0;
    check!(
        Object::to_uint32(args.index(3), result_offsets_vector_length.p()),
        c"Object::ToUint32(args[3], &result_offsets_vector_length)"
    );
    // This untagged arg must be passed as an implicit arg.
    let result_offsets_vector = Ptr::new(isolate.isolate_data_mut().regexp_exec_vector_argument() as *mut i32);
    rt::dcheck!(!result_offsets_vector.is_null());
    let result = experimental_oneshot_exec(
        isolate,
        regexp_data,
        subject,
        index,
        result_offsets_vector,
        result_offsets_vector_length,
    );
    // DCHECK_EQ(!result, isolate->has_exception());
    if !result.to_bool() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(Smi::from_int(*result.value_mut()).base)
}

pub unsafe fn runtime_regexp_build_indices(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_build_indices_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_build_indices_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let regexp = <DirectHandle<JSRegExp>>::from_handle(args.at::<JSRegExp, Handle_2<JSRegExp>>(0));
    let match_info =
        <DirectHandle<RegExpMatchInfo>>::from_handle(args.at::<RegExpMatchInfo, Handle_2<RegExpMatchInfo>>(1));
    TaggedObject::from_tagged_impl(
        JSRegExpResultIndices::build_indices(
            isolate,
            match_info,
            direct_handle_tagged(regexp.data(IsolateForSandbox::from_isolate(isolate)), isolate),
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
    pub isolate: Ptr<Isolate>,
    pub subject: DirectHandle<String>,
    pub match_info: DirectHandle<RegExpMatchInfo>,
    pub has_named_captures: bool,
    pub capture_name_map: DirectHandle<TrustedFixedArray>,
}

rt::derives!(MatchInfoBackedMatch, base: StringMatch);

impl MatchInfoBackedMatch {
    #[inline]
    pub unsafe fn destroy(&self) { StringMatch::destroy(self); }

    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        regexp: DirectHandle<JSRegExp>,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String>,
        match_info: DirectHandle<RegExpMatchInfo>,
    ) -> Self {
        let mut this = Self {
            base: StringMatch::new(),
            isolate,
            subject: DirectHandle::new(),
            match_info,
            has_named_captures: false,
            capture_name_map: DirectHandle::new(),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MATCH_INFO_BACKED_MATCH_VTABLE));
        this.subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
        if RegExpData::type_supports_captures(regexp_data.type_tag()) {
            // DCHECK(Is<IrRegExpData>(*regexp_data));
            let re_data = trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(regexp_data);
            this.has_named_captures = re_data.has_capture_name_map();
            if this.has_named_captures {
                this.capture_name_map = direct_handle_tagged::<TrustedFixedArray, _, Handle_2<TrustedFixedArray>>(
                    re_data.capture_name_map(),
                    isolate,
                );
            }
        } else {
            this.has_named_captures = false;
        }
        this
    }

    #[inline]
    pub unsafe fn get_match(&self) -> DirectHandle<String> {
        DirectHandle::from_handle(Utils::generic_capture_getter(self.isolate, self.match_info, 0, Ptr::null()))
    }

    #[inline]
    pub unsafe fn get_prefix(&self) -> DirectHandle<String> {
        let match_start = self.match_info.capture(0);
        self.isolate.factory().new_sub_string_direct_handle(self.subject, 0, match_start as u32)
    }

    #[inline]
    pub unsafe fn get_suffix(&self) -> DirectHandle<String> {
        let match_end = self.match_info.capture(1);
        self.isolate.factory().new_sub_string_direct_handle(self.subject, match_end as u32, self.subject.length())
    }

    #[inline]
    pub unsafe fn has_named_captures(&self) -> bool { self.has_named_captures }

    #[inline]
    pub unsafe fn capture_count(&self) -> i32 { self.match_info.number_of_capture_registers() / 2 }

    #[inline]
    pub unsafe fn get_capture(&self, i: i32, capture_exists: Ptr<bool>) -> MaybeDirectHandle<String> {
        let capture_obj = DirectHandle::<Object, Handle<Object>>::from_handle_string(Utils::generic_capture_getter(
            self.isolate,
            self.match_info,
            i,
            capture_exists,
        ));
        if *capture_exists {
            Object::to_string_object_direct_handle(self.isolate, capture_obj)
        } else {
            MaybeDirectHandle::<String>::from_handle::<InternalizedString, _>(self.isolate.factory().empty_string())
        }
    }

    #[inline]
    pub unsafe fn get_named_capture(
        &self,
        name: DirectHandle<String>,
        state: Ptr<CaptureState>,
    ) -> MaybeDirectHandle<String> {
        rt::dcheck!(self.has_named_captures);
        let mut capture_index: i32 = 0;
        let mut capture_name_map_index: i32 = 0;
        loop {
            capture_index = lookup_named_capture(
                move |capture_name: Tagged<String>| capture_name.equals(name.deref()),
                self.capture_name_map.deref(),
                capture_name_map_index.p(),
            );
            if capture_index == -1 {
                *state.m() = CaptureState::UNMATCHED;
                return MaybeDirectHandle::from_handle::<InternalizedString, _>(self.isolate.factory().empty_string());
            }
            if Utils::is_matched_capture(self.match_info.deref(), capture_index) {
                let mut capture_value = <DirectHandle<String>>::new();
                if !Object::to_string(
                    self.isolate,
                    Utils::generic_capture_getter(self.isolate, self.match_info, capture_index, Ptr::null()),
                )
                .to_direct_handle_direct_handle_ptr(capture_value.p())
                {
                    rt::dcheck!(self.isolate.has_exception());
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                *state.m() = CaptureState::MATCHED;
                return MaybeDirectHandle::from_direct_handle(capture_value);
            }
        }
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
        type_info: ptr::null(),
        slots: MatchInfoBackedMatchVtable {
            get_match: |p0| unsafe { (*p0).get_match() },
            get_prefix: |p0| unsafe { (*p0).get_prefix() },
            get_suffix: |p0| unsafe { (*p0).get_suffix() },
            capture_count: |p0| unsafe { (*p0).capture_count() },
            has_named_captures: |p0| unsafe { (*p0).has_named_captures() },
            get_capture: |p0, p1, p2| unsafe { (*p0).get_capture(p1, Ptr::new(p2)) },
            get_named_capture: |p0, p1, p2| unsafe { (*p0).get_named_capture(rt::same_bytes(p1), Ptr::new(p2)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorBackedMatch {
    pub base: StringMatch,
    pub isolate: Ptr<Isolate>,
    pub subject: DirectHandle<String>,
    pub match_: DirectHandle<String>,
    pub match_position: u32,
    pub captures: Vector<DirectHandle<Object, Handle<Object>>>,
    pub has_named_captures: bool,
    pub groups_obj: DirectHandle<JSReceiver>,
}

rt::derives!(VectorBackedMatch, base: StringMatch);

impl VectorBackedMatch {
    #[inline]
    pub unsafe fn destroy(&self) { StringMatch::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        subject: DirectHandle<String>,
        match_: DirectHandle<String>,
        match_position: u32,
        captures: Vector<DirectHandle<Object, Handle<Object>>>,
        groups_obj: DirectHandle<Object, Handle<Object>>,
    ) {
        *self.p().cast::<StringMatch>().m() = StringMatch::new();
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(VECTOR_BACKED_MATCH_VTABLE));
        self.m().isolate = isolate;
        self.m().subject = <DirectHandle<String>>::new();
        self.m().match_ = match_;
        self.m().match_position = match_position;
        self.m().captures = captures;
        self.m().groups_obj = <DirectHandle<JSReceiver>>::new();
        self.m().subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
        rt::dcheck!(is_undefined_object(groups_obj.deref_object()) || is_js_receiver(groups_obj.deref_object()));
        self.m().has_named_captures = !is_undefined_object(groups_obj.deref_object());
        if self.has_named_captures {
            self.m().groups_obj = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(groups_obj);
        }
    }

    #[inline]
    pub unsafe fn get_match(&self) -> DirectHandle<String> { self.match_ }

    #[inline]
    pub unsafe fn get_prefix(&self) -> DirectHandle<String> {
        // match_position and match_ are user-controlled, hence we manually clamp
        // the index here.
        let end = self.subject.length().min(self.match_position);
        self.isolate.factory().new_sub_string_direct_handle(self.subject, 0, end)
    }

    #[inline]
    pub unsafe fn get_suffix(&self) -> DirectHandle<String> {
        // match_position and match_ are user-controlled, hence we manually clamp
        // the index here.
        let start = self.subject.length().min(self.match_position.wrapping_add(self.match_.length()));
        self.isolate.factory().new_sub_string_direct_handle(self.subject, start, self.subject.length())
    }

    #[inline]
    pub unsafe fn has_named_captures(&self) -> bool { self.has_named_captures }

    #[inline]
    pub unsafe fn capture_count(&self) -> i32 { self.captures.length() }

    #[inline]
    pub unsafe fn get_capture(&self, i: i32, capture_exists: Ptr<bool>) -> MaybeDirectHandle<String> {
        let capture_obj = *self.captures.index(i as usize);
        if is_undefined_object(capture_obj.deref_object()) {
            *capture_exists.m() = false;
            return MaybeDirectHandle::from_handle::<InternalizedString, _>(self.isolate.factory().empty_string());
        }
        *capture_exists.m() = true;
        Object::to_string_object_direct_handle(self.isolate, capture_obj)
    }

    #[inline]
    pub unsafe fn get_named_capture(
        &self,
        name: DirectHandle<String>,
        state: Ptr<CaptureState>,
    ) -> MaybeDirectHandle<String> {
        rt::dcheck!(self.has_named_captures);
        // Strings representing integer indices are not valid identifiers (and
        // therefore not valid capture names).
        let mut unused: usize = 0;
        if name.as_integer_index(unused.p()) {
            *state.m() = CaptureState::UNMATCHED;
            return MaybeDirectHandle::from_handle::<InternalizedString, _>(self.isolate.factory().empty_string());
        }
        let mut capture_obj = DirectHandle::<Object, Handle<Object>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_2!(
            capture_obj.p(),
            Object::get_property_isolate(
                self.isolate,
                DirectHandle::from_direct_handle_js_receiver(self.groups_obj),
                DirectHandle::from_direct_handle(name)
            )
        );
        if is_undefined_object(capture_obj.deref_object()) {
            *state.m() = CaptureState::UNMATCHED;
            MaybeDirectHandle::<String>::from_handle::<InternalizedString, _>(self.isolate.factory().empty_string())
        } else {
            *state.m() = CaptureState::MATCHED;
            Object::to_string_object_direct_handle(self.isolate, capture_obj)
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
        type_info: ptr::null(),
        slots: VectorBackedMatchVtable {
            get_match: |p0| unsafe { (*p0).get_match() },
            get_prefix: |p0| unsafe { (*p0).get_prefix() },
            get_suffix: |p0| unsafe { (*p0).get_suffix() },
            capture_count: |p0| unsafe { (*p0).capture_count() },
            has_named_captures: |p0| unsafe { (*p0).has_named_captures() },
            get_capture: |p0, p1, p2| unsafe { (*p0).get_capture(p1, Ptr::new(p2)) },
            get_named_capture: |p0, p1, p2| unsafe { (*p0).get_named_capture(rt::same_bytes(p1), Ptr::new(p2)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

/// Create the groups object (see also the RegExp result creation in
/// RegExpBuiltinsAssembler::construct_new_result_from_match_info).
/// TODO(42203211): We cannot simply pass a std::function here, as the closure
/// may contain direct handles and they cannot be stored off-stack.
pub unsafe fn construct_named_capture_groups_object(
    isolate: Ptr<Isolate>,
    capture_map: DirectHandle<TrustedFixedArray>,
    f_get_capture: impl Fn(i32) -> TaggedObject + Copy,
) -> DirectHandle<JSObject> {
    let groups = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object_with_null_proto());
    let named_capture_count = *Ptr::to(&mut capture_map.ulength()).value_move() >> 1;
    for i in 0..named_capture_count {
        let name_ix = i * 2;
        let index_ix = i * 2 + 1;
        let capture_name = <DirectHandle<String>>::with_object(
            cast::<String, Object, _, Tagged<String>>(capture_map.get(name_ix)),
            isolate,
        );
        let capture_ix = Smi::to_int(capture_map.get(index_ix));
        // DCHECK_GE(capture_ix, 1);  // Explicit groups start at index 1.
        let capture_value =
            DirectHandle::<Object, Handle<Object>>::with_object_object(f_get_capture(capture_ix), isolate);
        // DCHECK(IsUndefined(*capture_value) || IsString(*capture_value));
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_object(groups),
                DirectHandle::from_direct_handle(capture_name),
                DirectHandle::from_direct_handle_js_object(groups),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        if it.is_found() {
            if !is_undefined_object(capture_value.deref_object()) {
                // DCHECK(IsUndefined(*it.get_data_value()));
                check!(
                    Object::set_data_property(it, capture_value).to_checked(),
                    c"Object::SetDataProperty(&it, capture_value).ToChecked()"
                );
            }
        } else {
            check!(Object::add_data_property(it, capture_value, NONE, just(ShouldThrow::ThrowOnError), StoreOrigin::Named, EnforceDefineSemantics::Set).is_just(), c"Object::AddDataProperty(&it, capture_value, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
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
    isolate: Ptr<Isolate>,
    matches: DirectHandle<FixedArray>,
    has_named_captures: bool,
    capture_count: i32,
) -> DirectHandle<FixedArray> {
    let copy = <DirectHandle<FixedArray>>::from_handle(isolate.factory().copy_fixed_array_with_map(
        matches,
        DirectHandle::from_handle(isolate.factory().fixed_array_map()),
        AllocationType::Young,
    ));
    if !has_named_captures {
        return copy;
    }
    let length = *Ptr::to(&mut copy.ulength()).value_move();
    for i in 0..length {
        // Subject slices are encoded as smis; only matches carry captures.
        if !is_js_array(copy.get(i)) {
            continue;
        }
        let elements = <DirectHandle<FixedArray>>::with_object(
            cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(
                cast::<JSArray, Object, _, Tagged<JSArray>>(copy.get(i)).elements(),
            ),
            isolate,
        );
        let new_elements = <DirectHandle<FixedArray>>::from_handle(isolate.factory().copy_fixed_array_with_map(
            elements,
            DirectHandle::from_handle(isolate.factory().fixed_array_map()),
            AllocationType::Young,
        ));
        // The groups object is appended last, after match, captures, index and
        // subject. get_argc_for_replace_callable counts the match itself as a capture.
        // DCHECK_EQ(new_elements->ulength().value(), get_argc_for_replace_callable(capture_count + 1, true));
        let groups_index = (*Ptr::to(&mut new_elements.ulength()).value_move()).wrapping_sub(1);
        rt::dcheck!(is_js_object(<TaggedArrayBase<FixedArray, Object>>::get(&new_elements, groups_index)));
        let groups = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, Object, _, Tagged<JSObject>>(new_elements.get(groups_index)),
            isolate,
        );
        let groups_copy = <DirectHandle<JSObject>>::from_handle(isolate.factory().copy_js_object(groups));
        new_elements.set_value(
            groups_index,
            TaggedObject::from_tagged_impl(groups_copy.deref().base.base),
            DEFAULT_MODE,
        );
        let new_match = <DirectHandle<JSArray>>::from_handle(isolate.factory().new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(new_elements),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        copy.set_value(i, TaggedObject::from_tagged_impl(new_match.deref().base.base), DEFAULT_MODE);
    }
    copy
}

/// Returns whether the argument arrays in the cached {matches} were created in
/// {native_context}.
pub unsafe fn cached_matches_belong_to(matches: Tagged<FixedArray>, native_context: Tagged<NativeContext>) -> bool {
    let length = *Ptr::to(&mut matches.ulength()).value_move();
    for i in 0..length {
        let match_ = matches.get(i);
        if !is_js_array(match_) {
            continue;
        }
        return eq_value_value_tagged(
            Ptr::to(&mut cast::<JSArray, Object, _, Tagged<JSArray>>(match_).get_creation_context()),
            native_context.p(),
        );
    }
    // Entries are only created when there is at least one match.
    unreachable!()
}

/// Only called from runtime_regexp_exec_multiple so it doesn't need to maintain
/// separate last match info.  See comment on that function.
pub unsafe fn search_regexp_multiple_no_has_capture(
    isolate: Ptr<Isolate>,
    subject: DirectHandle<String>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    last_match_array: DirectHandle<RegExpMatchInfo>,
) -> TaggedUnion<Union3<ExceptionHole, Null, FixedArray>> {
    // DCHECK(regexp::Utils::is_unmodified_regexp(isolate, regexp));
    // DCHECK_NE(has_capture, regexp_data->capture_count() == 0);
    // DCHECK_IMPLIES(has_capture, Is<IrRegExpData>(*regexp_data));
    // DCHECK(subject->is_flat());
    // Force tier up to native code for global replaces. The global replace is
    // implemented differently for native code and bytecode execution, where the
    // native code expects an array to store all the matches, and the bytecode
    // matches one at a time, so it's easier to tier-up to native code from the
    // start.
    if V8_FLAGS.regexp_tier_up.to_value() && matches!(regexp_data.type_tag(), RegExpDataType::IRREGEXP) {
        trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(regexp_data)
            .mark_tier_up_for_next_exec();
        if FlagValues::TRACE_REGEXP_TIER_UP.to_value() {
            printf(
                c"Forcing tier-up of JSRegExp object %p in SearchRegExpMultiple\n".p(),
                rt::va!(Ptr::new(regexp.ptr() as *mut rt::c_void)),
            );
        }
    }
    let capture_count = regexp_data.capture_count();
    let subject_length = subject.length() as i32;
    // has_capture can only be true for IrRegExp.
    let re_data = <DirectHandle<IrRegExpData>>::new();
    let has_named_captures = false;
    if subject_length > MIN_LENGTH_TO_CACHE {
        let mut last_match_cache = <Tagged<FixedArray>>::new();
        let cached_answer = ResultsCache::lookup(
            isolate.heap_mut(),
            subject.deref(),
            TaggedObject::from_tagged_impl(regexp_data.wrapper().base.base),
            last_match_cache.p(),
            ResultsCacheType::REGEXP_MULTIPLE_INDICES,
        );
        if is_fixed_array(cached_answer) {
            let cached_answer_array = cast::<FixedArray, Object, _, Tagged<FixedArray>>(cached_answer);
            // An entry from another native context is a miss.
            let capture_registers = JSRegExp::registers_for_capture_count(capture_count);
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i32; 0]>, i32>,
                last_match = UniquePtrArray::<DefaultDeleteArray<[i32; 0]>, i32>::with_ptr(
                    rt::operator_new_array(rt::array_size::<i32>(capture_registers as usize, 0)).cast()
                )
            );
            let raw_last_match = last_match.get();
            for i in 0..capture_registers {
                *raw_last_match.offset(i as isize).m() = Smi::to_int(last_match_cache.get(i as u32));
            }
            let cached_fixed_array = <DirectHandle<FixedArray>>::with_object(cached_answer_array, isolate);
            // The cache FixedArray is a COW-array and we need to return a copy.
            let copied_fixed_array = copy_matches(isolate, cached_fixed_array, has_named_captures, capture_count);
            RegExp::set_last_match_info(isolate, last_match_array, subject, capture_count, raw_last_match);
            return TaggedUnion::from_tagged(copied_fixed_array.deref());
        }
    }
    rt::object!(
        runner = GlobalExecRunner::construct(direct_handle_tagged(regexp_data.deref(), isolate), subject, isolate)
    );
    if runner.has_exception() {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    let mut builder = FixedArrayBuilder::lazy(isolate);
    // Position to search from.
    let mut match_start: i32 = -1;
    let mut match_end: i32 = 0;
    let mut first = true;
    // Two smis before and after the match, for very long strings.
    let mut capture_map = <DirectHandle<TrustedFixedArray>>::new();
    if has_named_captures {
        capture_map = direct_handle_tagged::<TrustedFixedArray, _, Handle_2<TrustedFixedArray>>(
            re_data.capture_name_map(),
            isolate,
        );
    }
    loop {
        let current_match = runner.fetch_next();
        if current_match.is_null() {
            break;
        }
        match_start = *current_match.add(0);
        builder.ensure_capacity(isolate, MAX_BUILDER_ENTRIES_PER_REGEXP_MATCH);
        if match_end < match_start {
            ReplacementStringBuilder::add_subject_slice_fixed_array_builder(builder.p(), match_end, match_start);
        }
        match_end = *current_match.add(1);
        // Avoid accumulating new handles inside loop.
        let _temp_scope = rt::scoped(HandleScope::new(isolate));
        let match_: DirectHandle<String>;
        if !first {
            match_ = <DirectHandle<String>>::from_handle(isolate.factory().new_proper_sub_string(
                subject,
                match_start as u32,
                match_end as u32,
            ));
        } else {
            match_ = isolate.factory().new_sub_string_direct_handle(subject, match_start as u32, match_end as u32);
            first = false;
        }
        builder.add(TaggedObject::from_tagged_impl(match_.deref().base.base));
    }
    if runner.has_exception() {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    if match_start >= 0 {
        // Finished matching, with at least one match.
        if match_end < subject_length {
            ReplacementStringBuilder::add_subject_slice_fixed_array_builder(builder.p(), match_end, subject_length);
        }
        RegExp::set_last_match_info(isolate, last_match_array, subject, capture_count, runner.last_successful_match());
        if subject_length > MIN_LENGTH_TO_CACHE {
            // Store the last successful match into the array for caching.
            let capture_registers = JSRegExp::registers_for_capture_count(capture_count);
            let mut last_match_cache = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                capture_registers as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let mut last_match = runner.last_successful_match();
            for i in 0..capture_registers {
                last_match_cache.set(i as u32, Smi::from_int(*last_match.offset(i as isize)));
            }
            let result_fixed_array = FixedArray::right_trim_or_empty_direct_handle(
                isolate,
                builder.array(),
                *Ptr::to(&mut builder.length()).value_move(),
            );
            // Cache the result and copy the FixedArray into a COW array. The copy
            // must be deep, or the entry would share its groups objects with the
            // array returned below.
            let copied_fixed_array = copy_matches(isolate, result_fixed_array, has_named_captures, capture_count);
            ResultsCache::enter(
                isolate,
                subject,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_regexp_data_wrapper(direct_handle_tagged(
                    regexp_data.wrapper(),
                    isolate,
                )),
                copied_fixed_array,
                last_match_cache,
                ResultsCacheType::REGEXP_MULTIPLE_INDICES,
            );
        }
        <TaggedUnion<Union3<ExceptionHole, Null, FixedArray>>>::from_tagged(builder.array().deref())
    } else {
        // No matches at all.
        <TaggedUnion<Union3<ExceptionHole, Null, FixedArray>>>::from_tagged_read_only(
            ReadOnlyRoots::from_isolate(isolate).null_value(),
        )
    }
}

pub unsafe fn search_regexp_multiple_has_capture(
    isolate: Ptr<Isolate>,
    subject: DirectHandle<String>,
    regexp: DirectHandle<JSRegExp>,
    regexp_data: DirectHandle<RegExpData>,
    last_match_array: DirectHandle<RegExpMatchInfo>,
) -> TaggedUnion<Union3<ExceptionHole, Null, FixedArray>> {
    // DCHECK(regexp::Utils::is_unmodified_regexp(isolate, regexp));
    // DCHECK_NE(has_capture, regexp_data->capture_count() == 0);
    // DCHECK_IMPLIES(has_capture, Is<IrRegExpData>(*regexp_data));
    // DCHECK(subject->is_flat());
    // Force tier up to native code for global replaces. The global replace is
    // implemented differently for native code and bytecode execution, where the
    // native code expects an array to store all the matches, and the bytecode
    // matches one at a time, so it's easier to tier-up to native code from the
    // start.
    if V8_FLAGS.regexp_tier_up.to_value() && matches!(regexp_data.type_tag(), RegExpDataType::IRREGEXP) {
        trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(regexp_data)
            .mark_tier_up_for_next_exec();
        if FlagValues::TRACE_REGEXP_TIER_UP.to_value() {
            printf(
                c"Forcing tier-up of JSRegExp object %p in SearchRegExpMultiple\n".p(),
                rt::va!(Ptr::new(regexp.ptr() as *mut rt::c_void)),
            );
        }
    }
    let capture_count = regexp_data.capture_count();
    let subject_length = subject.length() as i32;
    // has_capture can only be true for IrRegExp.
    let re_data = trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(regexp_data);
    let has_named_captures = re_data.has_capture_name_map();
    if subject_length > MIN_LENGTH_TO_CACHE {
        let mut last_match_cache = <Tagged<FixedArray>>::new();
        let cached_answer = ResultsCache::lookup(
            isolate.heap_mut(),
            subject.deref(),
            TaggedObject::from_tagged_impl(regexp_data.wrapper().base.base),
            last_match_cache.p(),
            ResultsCacheType::REGEXP_MULTIPLE_INDICES,
        );
        if is_fixed_array(cached_answer) {
            let cached_answer_array = cast::<FixedArray, Object, _, Tagged<FixedArray>>(cached_answer);
            // An entry from another native context is a miss.
            if cached_matches_belong_to(cached_answer_array, isolate.raw_native_context()) {
                let capture_registers = JSRegExp::registers_for_capture_count(capture_count);
                rt::scoped!(
                    UniquePtrArray<DefaultDeleteArray<[i32; 0]>, i32>,
                    last_match = UniquePtrArray::<DefaultDeleteArray<[i32; 0]>, i32>::with_ptr(
                        rt::operator_new_array(rt::array_size::<i32>(capture_registers as usize, 0)).cast()
                    )
                );
                let raw_last_match = last_match.get();
                for i in 0..capture_registers {
                    *raw_last_match.offset(i as isize).m() = Smi::to_int(last_match_cache.get(i as u32));
                }
                let cached_fixed_array = <DirectHandle<FixedArray>>::with_object(cached_answer_array, isolate);
                // The cache FixedArray is a COW-array and we need to return a copy.
                let copied_fixed_array = copy_matches(isolate, cached_fixed_array, has_named_captures, capture_count);
                RegExp::set_last_match_info(isolate, last_match_array, subject, capture_count, raw_last_match);
                return TaggedUnion::from_tagged(copied_fixed_array.deref());
            }
        }
    }
    rt::object!(
        runner = GlobalExecRunner::construct(direct_handle_tagged(regexp_data.deref(), isolate), subject, isolate)
    );
    if runner.has_exception() {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    let mut builder = FixedArrayBuilder::lazy(isolate);
    // Position to search from.
    let mut match_start: i32 = -1;
    let mut match_end: i32 = 0;
    let mut first = true;
    // Two smis before and after the match, for very long strings.
    let mut capture_map = <DirectHandle<TrustedFixedArray>>::new();
    if has_named_captures {
        capture_map = direct_handle_tagged::<TrustedFixedArray, _, Handle_2<TrustedFixedArray>>(
            re_data.capture_name_map(),
            isolate,
        );
    }
    loop {
        let current_match = runner.fetch_next();
        if current_match.is_null() {
            break;
        }
        match_start = *current_match.add(0);
        builder.ensure_capacity(isolate, MAX_BUILDER_ENTRIES_PER_REGEXP_MATCH);
        if match_end < match_start {
            ReplacementStringBuilder::add_subject_slice_fixed_array_builder(builder.p(), match_end, match_start);
        }
        match_end = *current_match.add(1);
        // Avoid accumulating new handles inside loop.
        let _temp_scope = rt::scoped(HandleScope::new(isolate));
        let match_: DirectHandle<String>;
        if !first {
            match_ = <DirectHandle<String>>::from_handle(isolate.factory().new_proper_sub_string(
                subject,
                match_start as u32,
                match_end as u32,
            ));
        } else {
            match_ = isolate.factory().new_sub_string_direct_handle(subject, match_start as u32, match_end as u32);
            first = false;
        }
        // Arguments array to replace function is match, captures, index and
        // subject. If the RegExp contains named captures, they are also passed
        // as the last argument. get_argc_for_replace_callable counts the match
        // itself as a capture, and cannot overflow here because MAX_CAPTURES
        // is well below Code::MAX_ARGUMENTS.
        let argc = get_argc_for_replace_callable(capture_count.wrapping_add(1) as u32, has_named_captures);
        // DCHECK_NE(argc, static_cast<uint32_t>(-1));
        let elements = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            argc,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut cursor: i32 = 0;
        elements.set_value(cursor as u32, TaggedObject::from_tagged_impl(match_.deref().base.base), DEFAULT_MODE);
        cursor = cursor.wrapping_add(1);
        let mut i: i32 = 1;
        while i <= capture_count {
            let start = *current_match.offset(i.wrapping_mul(2) as isize);
            if start >= 0 {
                let end = *current_match.offset(i.wrapping_mul(2).wrapping_add(1) as isize);
                // DCHECK(start <= end);
                let substring = isolate.factory().new_sub_string_direct_handle(subject, start as u32, end as u32);
                elements.set_value(
                    cursor as u32,
                    TaggedObject::from_tagged_impl(substring.deref().base.base),
                    DEFAULT_MODE,
                );
                cursor = cursor.wrapping_add(1);
            } else {
                // DCHECK_GT(0, current_match[i * 2 + 1]);
                elements.set_value(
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
        elements.set(cursor as u32, Smi::from_int(match_start));
        cursor = cursor.wrapping_add(1);
        elements.set_value(cursor as u32, TaggedObject::from_tagged_impl(subject.deref().base.base), DEFAULT_MODE);
        cursor = cursor.wrapping_add(1);
        if has_named_captures {
            let groups =
                construct_named_capture_groups_object(isolate, capture_map, move |ix: i32| elements.get(ix as u32));
            elements.set_value(cursor as u32, TaggedObject::from_tagged_impl(groups.deref().base.base), DEFAULT_MODE);
            cursor = cursor.wrapping_add(1);
        }
        // DCHECK_EQ(cursor, argc);
        builder.add(TaggedObject::from_tagged_impl(
            isolate
                .factory()
                .new_js_array_with_elements(
                    DirectHandle::from_direct_handle_fixed_array(elements),
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    AllocationType::Young,
                )
                .deref()
                .base
                .base,
        ));
    }
    if runner.has_exception() {
        return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).exception());
    }
    if match_start >= 0 {
        // Finished matching, with at least one match.
        if match_end < subject_length {
            ReplacementStringBuilder::add_subject_slice_fixed_array_builder(builder.p(), match_end, subject_length);
        }
        RegExp::set_last_match_info(isolate, last_match_array, subject, capture_count, runner.last_successful_match());
        if subject_length > MIN_LENGTH_TO_CACHE {
            // Store the last successful match into the array for caching.
            let capture_registers = JSRegExp::registers_for_capture_count(capture_count);
            let mut last_match_cache = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                capture_registers as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let mut last_match = runner.last_successful_match();
            for i in 0..capture_registers {
                last_match_cache.set(i as u32, Smi::from_int(*last_match.offset(i as isize)));
            }
            let result_fixed_array = FixedArray::right_trim_or_empty_direct_handle(
                isolate,
                builder.array(),
                *Ptr::to(&mut builder.length()).value_move(),
            );
            // Cache the result and copy the FixedArray into a COW array. The copy
            // must be deep, or the entry would share its groups objects with the
            // array returned below.
            let copied_fixed_array = copy_matches(isolate, result_fixed_array, has_named_captures, capture_count);
            ResultsCache::enter(
                isolate,
                subject,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_regexp_data_wrapper(direct_handle_tagged(
                    regexp_data.wrapper(),
                    isolate,
                )),
                copied_fixed_array,
                last_match_cache,
                ResultsCacheType::REGEXP_MULTIPLE_INDICES,
            );
        }
        <TaggedUnion<Union3<ExceptionHole, Null, FixedArray>>>::from_tagged(builder.array().deref())
    } else {
        // No matches at all.
        <TaggedUnion<Union3<ExceptionHole, Null, FixedArray>>>::from_tagged_read_only(
            ReadOnlyRoots::from_isolate(isolate).null_value(),
        )
    }
}

pub const MIN_LENGTH_TO_CACHE: i32 = 0x1000;

/// Two smis before and after the match, for very long strings.
pub const MAX_BUILDER_ENTRIES_PER_REGEXP_MATCH: u32 = 5;

/// Legacy implementation of RegExp.prototype[Symbol.replace] which
/// doesn't properly call the underlying exec method.
pub unsafe fn regexp_replace(
    isolate: Ptr<Isolate>,
    regexp: DirectHandle<JSRegExp>,
    string: DirectHandle<String>,
    mut replace: DirectHandle<String>,
) -> MaybeDirectHandle<String> {
    // Functional fast-paths are dispatched directly by replace builtin.
    // DCHECK(regexp::Utils::is_unmodified_regexp(isolate, regexp));
    let factory = isolate.factory();
    let flags = regexp.flags().to_mask_type() as i32;
    let global = (flags & JSRegExpFlag::Global as i32) != 0;
    let sticky = (flags & JSRegExpFlag::Sticky as i32) != 0;
    replace = String::flatten_isolate_string_direct_handle(isolate, replace, AllocationType::Young);
    let last_match_info = <DirectHandle<RegExpMatchInfo>>::from_handle(isolate.regexp_last_match_info());
    let data = <DirectHandle<RegExpData>>::with_object(regexp.data(IsolateForSandbox::from_isolate(isolate)), isolate);
    if !global {
        // Non-global regexp search, string replace.

        let mut last_index: u32 = 0;
        if sticky {
            let mut last_index_obj =
                DirectHandle::<Object, Handle<Object>>::with_object_object(regexp.last_index(), isolate);
            assign_return_on_exception_2!(last_index_obj.p(), Object::to_length(isolate, last_index_obj));
            last_index = positive_number_to_uint32(last_index_obj.deref_object());
        }
        let mut match_indices_obj = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base),
            isolate,
        );
        // A lastIndex exceeding the string length always returns null (signalling
        // failure) in RegExpBuiltinExec, thus we can skip the call.
        if last_index <= string.length() {
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_6!(
                match_indices_obj.p(),
                RegExp::exec_single(isolate, regexp, string, last_index as i32, last_match_info)
            );
        }
        if is_null_object(match_indices_obj.deref_object()) {
            if sticky {
                regexp.set_last_index(
                    TaggedObject::from_tagged_impl(Smi::zero().base),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            return MaybeDirectHandle::from_direct_handle(string);
        }
        let match_indices = cast::<RegExpMatchInfo, Object, _, DirectHandle<RegExpMatchInfo>>(match_indices_obj);
        let start_index = match_indices.capture(0);
        let end_index = match_indices.capture(1);
        if sticky {
            regexp.set_last_index(
                TaggedObject::from_tagged_impl(Smi::from_int(end_index).base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        builder.append_string_string(factory.new_sub_string_direct_handle(string, 0, start_index as u32));
        if replace.length() > 0 {
            let mut m = MatchInfoBackedMatch::new(isolate, regexp, data, string, match_indices);
            let mut replacement = <DirectHandle<String>>::new();
            assign_return_on_exception!(replacement.p(), String::get_substitution(isolate, m.p().cast(), replace, 0));
            builder.append_string_string(replacement);
        }
        builder.append_string_string(factory.new_sub_string_direct_handle(string, end_index as u32, string.length()));
        builder.finish(ShouldThrow::ThrowOnError)
    } else {
        // Global regexp search, string replace.
        rt::dcheck!(global);
        return_on_exception!(Utils::set_last_index(isolate, DirectHandle::from_direct_handle_js_regexp(regexp), 0));
        // Force tier up to native code for global replaces. The global replace is
        // implemented differently for native code and bytecode execution, where the
        // native code expects an array to store all the matches, and the bytecode
        // matches one at a time, so it's easier to tier-up to native code from the
        // start.
        if V8_FLAGS.regexp_tier_up.to_value() && matches!(data.type_tag(), RegExpDataType::IRREGEXP) {
            trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(data).mark_tier_up_for_next_exec();
            if FlagValues::TRACE_REGEXP_TIER_UP.to_value() {
                printf(
                    c"Forcing tier-up of JSRegExp object %p in RegExpReplace\n".p(),
                    rt::va!(Ptr::new(regexp.ptr() as *mut rt::c_void)),
                );
            }
        }
        if replace.length() == 0 {
            if string.is_one_byte_representation() {
                let result = string_replace_global_regexp_with_empty_string_seq_one_byte_string(
                    isolate,
                    string,
                    regexp,
                    data,
                    last_match_info,
                );
                return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<String, _, Handle_2<String>>(
                    cast::<String, Union<ExceptionHole, String>, _, Tagged<String>>(result),
                    isolate,
                ));
            } else {
                let result = string_replace_global_regexp_with_empty_string_seq_two_byte_string(
                    isolate,
                    string,
                    regexp,
                    data,
                    last_match_info,
                );
                return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<String, _, Handle_2<String>>(
                    cast::<String, Union<ExceptionHole, String>, _, Tagged<String>>(result),
                    isolate,
                ));
            }
        }
        let result = string_replace_global_regexp_with_string(isolate, string, regexp, data, replace, last_match_info);
        if is_exception_hole_tagged(result.base) {
            MaybeDirectHandle::<String>::new()
        } else {
            MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<String, _, Handle_2<String>>(
                cast::<String, Union<ExceptionHole, String>, _, Tagged<String>>(result),
                isolate,
            ))
        }
    }
}

/// This is only called for StringReplaceGlobalRegExpWithFunction.
pub unsafe fn runtime_regexp_exec_multiple(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // This is only called for StringReplaceGlobalRegExpWithFunction.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_exec_multiple_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_exec_multiple_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handles = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let regexp = <DirectHandle<JSRegExp>>::from_handle(args.at::<JSRegExp, Handle_2<JSRegExp>>(0));
    let mut subject = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let last_match_info =
        <DirectHandle<RegExpMatchInfo>>::from_handle(args.at::<RegExpMatchInfo, Handle_2<RegExpMatchInfo>>(2));
    // DCHECK(regexp::Utils::is_unmodified_regexp(isolate, regexp));
    let regexp_data =
        <DirectHandle<RegExpData>>::with_object(regexp.data(IsolateForSandbox::from_isolate(isolate)), isolate);
    subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
    rt::check!(!bitand_4(regexp.flags(), JSRegExpFlag::Global).not(), v8_fatal, c"regexp->flags() & JSRegExp::kGlobal");
    let result: TaggedUnion<Union3<ExceptionHole, Null, FixedArray>> = if regexp_data.capture_count() == 0 {
        search_regexp_multiple_no_has_capture(isolate, subject, regexp, regexp_data, last_match_info)
    } else {
        search_regexp_multiple_has_capture(isolate, subject, regexp, regexp_data, last_match_info)
    };
    // DCHECK(regexp::Utils::is_unmodified_regexp(isolate, regexp));
    TaggedObject::from_tagged_impl(result.base.base)
}

pub unsafe fn runtime_string_replace_non_global_regexp_with_function(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_replace_non_global_regexp_with_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_replace_non_global_regexp_with_function_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let subject = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let regexp = <DirectHandle<JSRegExp>>::from_handle(args.at::<JSRegExp, Handle_2<JSRegExp>>(1));
    let replace_obj = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(2));
    // DCHECK(regexp::Utils::is_unmodified_regexp(isolate, regexp));
    // DCHECK(replace_obj->map()->is_callable());
    let factory = isolate.factory();
    let last_match_info = <DirectHandle<RegExpMatchInfo>>::from_handle(isolate.regexp_last_match_info());
    let data = <DirectHandle<RegExpData>>::with_object(regexp.data(IsolateForSandbox::from_isolate(isolate)), isolate);
    let flags = regexp.flags().to_mask_type() as i32;
    rt::dcheck!((flags & JSRegExpFlag::Global as i32) == 0);
    // TODO(jgruber): This should be an easy port to CSA with massive payback.

    let sticky = (flags & JSRegExpFlag::Sticky as i32) != 0;
    let mut last_index: u32 = 0;
    if sticky {
        let mut last_index_obj =
            DirectHandle::<Object, Handle<Object>>::with_object_object(regexp.last_index(), isolate);
        assign_return_failure_on_exception_4!(isolate, last_index_obj.p(), Object::to_length(isolate, last_index_obj));
        last_index = positive_number_to_uint32(last_index_obj.deref_object());
    }
    let mut match_indices_obj = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base),
        isolate,
    );
    // A lastIndex exceeding the string length always returns null (signalling
    // failure) in RegExpBuiltinExec, thus we can skip the call.
    if last_index <= subject.length() {
        assign_return_failure_on_exception_5!(
            isolate,
            match_indices_obj.p(),
            RegExp::exec_single(isolate, regexp, subject, last_index as i32, last_match_info)
        );
    }
    if is_null_object(match_indices_obj.deref_object()) {
        if sticky {
            regexp
                .set_last_index(TaggedObject::from_tagged_impl(Smi::zero().base), WriteBarrierMode::SKIP_WRITE_BARRIER);
        }
        return TaggedObject::from_tagged_impl(subject.deref().base.base);
    }
    let match_indices = cast::<RegExpMatchInfo, Object, _, DirectHandle<RegExpMatchInfo>>(match_indices_obj);
    let index = match_indices.capture(0);
    let end_of_match = match_indices.capture(1);
    if sticky {
        regexp.set_last_index(
            TaggedObject::from_tagged_impl(Smi::from_int(end_of_match).base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string_string(factory.new_sub_string_direct_handle(subject, 0, index as u32));
    // Compute the parameter list consisting of the match, captures, index,
    // and subject for the replace function invocation. If the RegExp contains
    // named captures, they are also passed as the last argument.

    // The number of captures plus one for the match.
    let m = match_indices.number_of_capture_registers() / 2;
    let mut has_named_captures = false;
    let mut capture_map = <DirectHandle<TrustedFixedArray>>::new();
    if m > 1 {
        let re_data = sbx_cast_direct_handle::<IrRegExpData, _, CastTraitsIrRegExpData>(data);
        if re_data.has_capture_name_map() {
            has_named_captures = true;
            capture_map = direct_handle_tagged::<TrustedFixedArray, _, Handle_2<TrustedFixedArray>>(
                re_data.capture_name_map(),
                isolate,
            );
        }
    }
    let argc = get_argc_for_replace_callable(m as u32, has_named_captures);
    if argc == u32::MAX {
        throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::TooManyArguments));
    }
    rt::scoped!(DirectHandleVector<Object, Handle<Object>>, arguments = DirectHandleVector::<Object, Handle<Object>>::new_isolate(isolate, argc as usize));
    let mut cursor: i32 = 0;
    for j in 0..m {
        let mut ok = false;
        let capture =
            <DirectHandle<String>>::from_handle(Utils::generic_capture_getter(isolate, match_indices, j, ok.p()));
        if ok {
            *arguments.index_mut(cursor as usize).m() = DirectHandle::from_direct_handle(capture);
            cursor = cursor.wrapping_add(1);
        } else {
            *arguments.index_mut(cursor as usize).m() = DirectHandle::from_handle_undefined(factory.undefined_value());
            cursor = cursor.wrapping_add(1);
        }
    }
    *arguments.index_mut(cursor as usize).m() =
        DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(index), isolate));
    cursor = cursor.wrapping_add(1);
    *arguments.index_mut(cursor as usize).m() = DirectHandle::from_direct_handle(subject);
    cursor = cursor.wrapping_add(1);
    if has_named_captures {
        *arguments.index_mut(cursor as usize).m() =
            DirectHandle::from_direct_handle_js_object(construct_named_capture_groups_object(isolate, capture_map, {
                let arguments = arguments.p();
                move |ix: i32| (*arguments.index_mut(ix as usize)).deref_object()
            }));
        cursor = cursor.wrapping_add(1);
    }
    rt::dcheck!(cursor as i128 == argc as i128);
    let mut replacement_obj = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_4!(
        isolate,
        replacement_obj.p(),
        Execution::call(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(replace_obj),
            DirectHandle::from_handle_undefined(factory.undefined_value()),
            vector_of(arguments.p()).to_vector()
        )
    );
    let mut replacement = <DirectHandle<String>>::new();
    assign_return_failure_on_exception!(
        isolate,
        replacement.p(),
        Object::to_string_object_direct_handle(isolate, replacement_obj)
    );
    builder.append_string_string(replacement);
    builder.append_string_string(factory.new_sub_string_direct_handle(subject, end_of_match as u32, subject.length()));
    return_result_or_failure_2!(isolate, builder.finish(ShouldThrow::ThrowOnError));
}

pub unsafe fn to_uint32(
    isolate: Ptr<Isolate>,
    object: DirectHandle<Object, Handle<Object>>,
    out: Ptr<u32>,
) -> MaybeDirectHandle<Object> {
    if is_undefined_object(object.deref_object()) {
        *out.m() = MAX_UINT32;
        return MaybeDirectHandle::from_direct_handle_2(object);
    }
    let mut number = DirectHandle::<Object, Handle<Object>>::new();
    if !Object::to_number_object_direct_handle(isolate, object).to_number(number.p()) {
        rt::dcheck!(isolate.has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    *out.m() = number_to_uint32(number.deref_object());
    MaybeDirectHandle::from_direct_handle_2(object)
}

pub unsafe fn new_js_array_with_elements(
    isolate: Ptr<Isolate>,
    elems: DirectHandle<FixedArray>,
    num_elems: i32,
) -> DirectHandle<JSArray> {
    DirectHandle::from_handle(isolate.factory().new_js_array_with_elements(
        DirectHandle::from_direct_handle_fixed_array(FixedArray::right_trim_or_empty_direct_handle(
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
pub unsafe fn runtime_regexp_split(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Slow path for:
    // https://tc39.es/ecma262/#sec-regexp.prototype-@@split
    // RegExp.prototype [ @@split ] ( string, limit )
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_split_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_split_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let recv = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let string = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let limit_obj = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let factory = isolate.factory();
    let regexp_fun = <DirectHandle<JSFunction>>::from_handle(isolate.regexp_function());
    let mut ctor = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(isolate, ctor.p(), Object::species_constructor(isolate, recv, regexp_fun));
    if !ctor.is_identical_to_direct_handle_2(regexp_fun) {
        isolate.count_usage(UseCounterFeature::RegExpCustomSpecies);
    }
    let mut flags_obj = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_4!(
        isolate,
        flags_obj.p(),
        JSReceiver::get_property(isolate, recv, DirectHandle::from_handle_internalized_string(factory.flags_string()))
    );
    let mut flags = <DirectHandle<String>>::new();
    assign_return_failure_on_exception!(isolate, flags.p(), Object::to_string_object_direct_handle(isolate, flags_obj));
    let u_str = <DirectHandle<String>>::from_handle(factory.lookup_single_character_string_from_code(b'u' as u16));
    let v_str = <DirectHandle<String>>::from_handle(factory.lookup_single_character_string_from_code(b'v' as u16));
    let unicode = String::index_of_string(isolate, flags, u_str, 0) >= 0
        || String::index_of_string(isolate, flags, v_str, 0) >= 0;
    let y_str = <DirectHandle<String>>::from_handle(factory.lookup_single_character_string_from_code(b'y' as u16));
    let sticky = String::index_of_string(isolate, flags, y_str, 0) >= 0;
    let mut new_flags = flags;
    if !sticky {
        assign_return_failure_on_exception!(
            isolate,
            new_flags.p(),
            factory.new_cons_string_left_direct_handle(flags, y_str, AllocationType::Young)
        );
    }
    let mut ctor_args = array_2 {
        __elems: [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(recv),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle(new_flags),
        ],
    };
    let mut splitter_obj = DirectHandle::<Object, Handle<Object>>::new();
    if !Execution::make(isolate, ctor, vector_of_object(ctor_args.p()).to_vector())
        .to_js_receiver_object(splitter_obj.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let splitter = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(splitter_obj);
    if is_js_regexp_heap_object(splitter.deref().base) {
        let splitter_flags = cast::<JSRegExp, JSReceiver, _, Tagged<JSRegExp>>(splitter.deref()).flags();
        let splitter_sticky = bitand_4(splitter_flags, JSRegExpFlag::Sticky).to_mask_type() != 0;
        let splitter_unicode =
            bitand_2(splitter_flags, bitor(JSRegExpFlag::Unicode, JSRegExpFlag::UnicodeSets)).to_mask_type() != 0;
        if !splitter_sticky || splitter_unicode != unicode {
            isolate.count_usage(UseCounterFeature::RegExpMatcherFlagsMismatch);
        }
    } else {
        isolate.count_usage(UseCounterFeature::RegExpMatcherFlagsMismatch);
    }
    let mut limit: u32 = 0;
    if to_uint32(isolate, limit_obj, limit.p()).is_empty() {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let length = string.length();
    if limit == 0 {
        return TaggedObject::from_tagged_impl(
            factory.new_js_array(0, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, AllocationType::Young).deref().base.base,
        );
    }
    if length == 0 {
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if !Utils::regexp_exec(
            isolate,
            splitter,
            string,
            DirectHandle::from_handle_undefined(factory.undefined_value()),
        )
        .to_js_any(result.p())
        {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        if !is_null_object(result.deref_object()) {
            return TaggedObject::from_tagged_impl(
                factory
                    .new_js_array(0, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, AllocationType::Young)
                    .deref()
                    .base
                    .base,
            );
        }
        let mut elems = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        elems.set_value(0, TaggedObject::from_tagged_impl(string.deref().base.base), DEFAULT_MODE);
        return TaggedObject::from_tagged_impl(
            factory
                .new_js_array_with_elements(
                    DirectHandle::from_direct_handle_fixed_array(elems),
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    AllocationType::Young,
                )
                .deref()
                .base
                .base,
        );
    }
    let mut elems = <DirectHandle<FixedArray>>::from_handle(
        factory.new_fixed_array_with_holes(INITIAL_ARRAY_SIZE as u32, AllocationType::Young),
    );
    let mut num_elems: u32 = 0;
    let mut string_index: u32 = 0;
    let mut prev_string_index: u32 = 0;
    while string_index < length {
        if Utils::set_last_index(isolate, splitter, string_index as usize).is_empty() {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        let mut result = DirectHandle::<JSAny, Handle<JSAny>>::new();
        assign_return_failure_on_exception_5!(
            isolate,
            result.p(),
            Utils::regexp_exec(
                isolate,
                splitter,
                string,
                DirectHandle::from_handle_undefined(factory.undefined_value())
            )
        );
        if is_null_object(result.deref().base) {
            string_index = Utils::advance_string_index(string.deref(), string_index as usize, unicode) as u32;
            continue;
        }
        let mut last_index_obj = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_failure_on_exception_5!(isolate, last_index_obj.p(), Utils::get_last_index(isolate, splitter));
        assign_return_failure_on_exception_4!(isolate, last_index_obj.p(), Object::to_length(isolate, last_index_obj));
        let end = positive_number_to_uint32(last_index_obj.deref_object()).min(length);
        if end == prev_string_index {
            string_index = Utils::advance_string_index(string.deref(), string_index as usize, unicode) as u32;
            continue;
        }
        let substr = factory.new_sub_string_direct_handle(string, prev_string_index, string_index);
        elems =
            FixedArray::set_and_grow_direct_handle(isolate, elems, num_elems, DirectHandle::from_direct_handle(substr));
        num_elems = num_elems.wrapping_add(1);
        if num_elems == limit {
            return TaggedObject::from_tagged_impl(
                new_js_array_with_elements(isolate, elems, num_elems as i32).deref().base.base,
            );
        }
        prev_string_index = end;
        let mut num_captures_obj = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_failure_on_exception_4!(
            isolate,
            num_captures_obj.p(),
            Object::get_property_isolate(
                isolate,
                result,
                DirectHandle::from_handle_internalized_string(isolate.factory().length_string())
            )
        );
        assign_return_failure_on_exception_4!(
            isolate,
            num_captures_obj.p(),
            Object::to_length(isolate, num_captures_obj)
        );
        let num_captures = positive_number_to_uint32(num_captures_obj.deref_object());
        for i in 1..num_captures {
            let mut capture = DirectHandle::<Object, Handle<Object>>::new();
            assign_return_failure_on_exception_4!(isolate, capture.p(), Object::get_element(isolate, result, i));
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
    let substr = factory.new_sub_string_direct_handle(string, prev_string_index, length);
    elems = FixedArray::set_and_grow_direct_handle(isolate, elems, num_elems, DirectHandle::from_direct_handle(substr));
    num_elems = num_elems.wrapping_add(1);
    TaggedObject::from_tagged_impl(new_js_array_with_elements(isolate, elems, num_elems as i32).deref().base.base)
}

pub const INITIAL_ARRAY_SIZE: i32 = 8;

#[inline]
pub unsafe fn is_contain_flag_impl<Char: Copy>(
    isolate: Ptr<Isolate>,
    flags: Vector<Char>,
    target: Ptr<i8>,
    no_gc: DisallowGarbageCollection,
) -> bool
where
    StringSearch<u8, Char>: New<u8>,
{
    let search = <StringSearch<u8, Char> as New<u8>>::new(isolate, one_byte_vector(target));
    search.search(flags, 0) >= 0
}

#[inline]
pub unsafe fn is_contain_flag(
    isolate: Ptr<Isolate>,
    flags: Ptr<FlatContent>,
    target: Ptr<i8>,
    no_gc: DisallowGarbageCollection,
) -> bool {
    if flags.is_one_byte() {
        is_contain_flag_impl(isolate, flags.to_one_byte_vector(), target, no_gc)
    } else {
        is_contain_flag_impl(isolate, flags.to_uc16_vector(), target, no_gc)
    }
}

/// Slow path for:
/// https://tc39.es/ecma262/#sec-regexp.prototype-@@replace
/// RegExp.prototype [ @@replace ] ( string, replaceValue )
pub unsafe fn runtime_regexp_replace_rt(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Slow path for:
    // https://tc39.es/ecma262/#sec-regexp.prototype-@@replace
    // RegExp.prototype [ @@replace ] ( string, replaceValue )
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_replace_rt_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_replace_rt_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let recv = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let mut string = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let replace_obj = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let factory = isolate.factory();
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let functional_replace = is_callable(replace_obj.deref_object());
    let mut replace = <DirectHandle<String>>::new();
    if !functional_replace {
        assign_return_failure_on_exception!(
            isolate,
            replace.p(),
            Object::to_string_object_direct_handle(isolate, replace_obj)
        );
    }
    // Fast-path for unmodified JSRegExps (and non-functional replace).
    if Utils::is_unmodified_regexp(isolate, DirectHandle::from_direct_handle_js_receiver(recv)) {
        // We should never get here with functional replace because unmodified
        // regexp and functional replace should be fully handled in CSA code.
        check!(!functional_replace, c"!functional_replace");
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if !regexp_replace(isolate, cast::<JSRegExp, JSReceiver, _, _>(recv), string, replace).to_string(result.p()) {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        // DCHECK(regexp::Utils::is_unmodified_regexp(isolate, recv));
        return result.deref_object();
    }
    let length = string.length();
    let mut full_unicode = false;
    let mut flags_obj = DirectHandle::<Object, Handle<Object>>::new();
    let mut flag_str = <DirectHandle<String>>::new();
    assign_return_failure_on_exception_4!(
        isolate,
        flags_obj.p(),
        JSReceiver::get_property(isolate, recv, DirectHandle::from_handle_internalized_string(factory.flags_string()))
    );
    // 7. Let flags be ? ToString(? Get(rx, "flags")).
    // 8. If flags contains "g", let global be true. Otherwise, let global be
    // false.
    assign_return_failure_on_exception!(
        isolate,
        flag_str.p(),
        Object::to_string_object_direct_handle(isolate, flags_obj)
    );
    flag_str = String::flatten_isolate_string_direct_handle(isolate, flag_str, AllocationType::Young);
    let global: bool;
    {
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut flat_flag = flag_str.get_flat_content(no_gc.p()));
        global = is_contain_flag(isolate, flat_flag.p(), c"g".p(), no_gc);
        if global {
            // b. If flags contains "u" or flags contains "v", let fullUnicode be
            // true. Otherwise, let fullUnicode be false.
            full_unicode = is_contain_flag(isolate, flat_flag.p(), c"u".p(), no_gc)
                || is_contain_flag(isolate, flat_flag.p(), c"v".p(), no_gc);
        }
    }
    if global {
        if Utils::set_last_index(isolate, recv, 0).is_empty() {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    rt::object!(DirectHandleSmallVector<JSAny, 8, Handle<JSAny>>, results = DirectHandleSmallVector::<JSAny, 8, Handle<JSAny>>::construct::<Isolate>(isolate));
    loop {
        let mut result = DirectHandle::<JSAny, Handle<JSAny>>::new();
        {
            rt::scoped!(HandleScope, inner_scope = HandleScope::new(isolate));
            assign_return_failure_on_exception_5!(
                isolate,
                result.p(),
                Utils::regexp_exec(
                    isolate,
                    recv,
                    string,
                    DirectHandle::from_handle_undefined(factory.undefined_value())
                )
            );
            result = inner_scope.close_and_escape_direct_handle::<_, _, TaggedUnion<JSAny, TaggedObject>>(result);
        }
        if is_null_object(result.deref().base) {
            break;
        }
        results.emplace_back::<Ptr<DirectHandle<JSAny, Handle<JSAny>>>>(result.p());
        if !global {
            break;
        }
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        let mut match_obj = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_failure_on_exception_4!(isolate, match_obj.p(), Object::get_element(isolate, result, 0));
        let mut match_ = <DirectHandle<String>>::new();
        assign_return_failure_on_exception!(
            isolate,
            match_.p(),
            Object::to_string_object_direct_handle(isolate, match_obj)
        );
        if match_.length() == 0 {
            if Utils::set_advanced_string_index(isolate, recv, string, full_unicode).is_empty() {
                rt::dcheck!(isolate.has_exception());
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
            }
        }
    }
    // TODO(jgruber): Look into ReplacementStringBuilder instead.
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    let mut next_source_position: u32 = 0;
    let begin = results.begin();
    let end = results.end();
    while !begin.eq(end.p()) {
        {
            let mut result = begin.deref();
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let mut captures_length_obj = DirectHandle::<Object, Handle<Object>>::new();
            assign_return_failure_on_exception_4!(
                isolate,
                captures_length_obj.p(),
                Object::get_property_isolate(
                    isolate,
                    *result,
                    DirectHandle::from_handle_internalized_string(factory.length_string())
                )
            );
            assign_return_failure_on_exception_4!(
                isolate,
                captures_length_obj.p(),
                Object::to_length(isolate, captures_length_obj)
            );
            let captures_length = positive_number_to_uint32(captures_length_obj.deref_object());
            let mut match_obj = DirectHandle::<Object, Handle<Object>>::new();
            assign_return_failure_on_exception_4!(isolate, match_obj.p(), Object::get_element(isolate, *result, 0));
            let mut match_ = <DirectHandle<String>>::new();
            assign_return_failure_on_exception!(
                isolate,
                match_.p(),
                Object::to_string_object_direct_handle(isolate, match_obj)
            );
            let match_length = match_.length() as i32;
            let mut position_obj = DirectHandle::<Object, Handle<Object>>::new();
            assign_return_failure_on_exception_4!(
                isolate,
                position_obj.p(),
                Object::get_property_isolate(
                    isolate,
                    *result,
                    DirectHandle::from_handle_internalized_string(factory.index_string())
                )
            );
            assign_return_failure_on_exception_3!(
                isolate,
                position_obj.p(),
                Object::to_integer_direct_handle(isolate, position_obj)
            );
            let position = positive_number_to_uint32(position_obj.deref_object()).min(length);
            // Do not reserve capacity since captures_length is user-controlled.
            rt::object!(DirectHandleSmallVector<Object, 8, Handle<Object>>, captures = DirectHandleSmallVector::<Object, 8, Handle<Object>>::construct::<Isolate>(isolate));
            captures.emplace_back_string(match_.p());
            for n in 1..captures_length {
                let mut capture = DirectHandle::<Object, Handle<Object>>::new();
                assign_return_failure_on_exception_4!(isolate, capture.p(), Object::get_element(isolate, *result, n));
                if !is_undefined_object(capture.deref_object()) {
                    if !Object::to_string_object_direct_handle(isolate, capture).to_string(capture.p()) {
                        rt::dcheck!(isolate.has_exception());
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                        );
                    }
                }
                captures.emplace_back::<Ptr<DirectHandle<Object, Handle<Object>>>>(capture.p());
            }
            let mut groups_obj =
                DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
            assign_return_failure_on_exception_4!(
                isolate,
                groups_obj.p(),
                Object::get_property_isolate(
                    isolate,
                    *result,
                    DirectHandle::from_handle_internalized_string(factory.groups_string())
                )
            );
            let has_named_captures = !is_undefined_object(groups_obj.deref_object());
            let mut replacement = <DirectHandle<String>>::new();
            if functional_replace {
                // The first argument is always match string itself. So min argc value
                // should be 1.
                let argc = get_argc_for_replace_callable(captures.size() as u32, has_named_captures);
                if argc == u32::MAX {
                    throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::TooManyArguments));
                }
                rt::scoped!(DirectHandleVector<Object, Handle<Object>>, call_args = DirectHandleVector::<Object, Handle<Object>>::new_isolate(isolate, argc as usize));
                let mut cursor: i32 = 0;
                let mut j: u32 = 0;
                while (j as usize) < captures.size() {
                    *call_args.index_mut(cursor as usize).m() = *captures.index_mut(j as usize);
                    cursor = cursor.wrapping_add(1);
                    j = j.wrapping_add(1);
                }
                *call_args.index_mut(cursor as usize).m() =
                    DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(position as i32), isolate));
                cursor = cursor.wrapping_add(1);
                *call_args.index_mut(cursor as usize).m() = DirectHandle::from_direct_handle(string);
                cursor = cursor.wrapping_add(1);
                if has_named_captures {
                    *call_args.index_mut(cursor as usize).m() = groups_obj;
                    cursor = cursor.wrapping_add(1);
                }
                rt::dcheck!(cursor as i128 == argc as i128);
                let mut replacement_obj = DirectHandle::<Object, Handle<Object>>::new();
                assign_return_failure_on_exception_4!(
                    isolate,
                    replacement_obj.p(),
                    Execution::call(
                        isolate,
                        replace_obj,
                        DirectHandle::from_handle_undefined(factory.undefined_value()),
                        vector_of(call_args.p()).to_vector()
                    )
                );
                assign_return_failure_on_exception!(
                    isolate,
                    replacement.p(),
                    Object::to_string_object_direct_handle(isolate, replacement_obj)
                );
            } else {
                rt::dcheck!(!functional_replace);
                if !is_undefined_object(groups_obj.deref_object()) {
                    if !Object::to_object_object_direct_handle(isolate, groups_obj, Ptr::null())
                        .to_js_receiver_object(groups_obj.p())
                    {
                        rt::dcheck!(isolate.has_exception());
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                        );
                    }
                }
                rt::local!(
                    m = VectorBackedMatch::construct(
                        isolate,
                        string,
                        match_,
                        position,
                        vector_of(captures),
                        groups_obj
                    )
                );
                assign_return_failure_on_exception!(
                    isolate,
                    replacement.p(),
                    String::get_substitution(isolate, m.cast(), replace, 0)
                );
            }
            if position >= next_source_position {
                builder.append_string_string(factory.new_sub_string_direct_handle(
                    string,
                    next_source_position,
                    position,
                ));
                builder.append_string_string(replacement);
                next_source_position = position.wrapping_add(match_length as u32);
            }
        }
        begin.inc();
    }
    if next_source_position < length {
        builder.append_string_string(factory.new_sub_string_direct_handle(string, next_source_position, length));
    }
    let mut result = <DirectHandle<String>>::new();
    if !builder.finish(ShouldThrow::ThrowOnError).to(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_regexp_initialize_and_compile(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_initialize_and_compile_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_initialize_and_compile_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // TODO(pwong): To follow the spec more closely and simplify calling code,
    // this could handle the canonicalization of pattern and flags. See
    // https://tc39.es/ecma262/#sec-regexpinitialize
    let regexp = <DirectHandle<JSRegExp>>::from_handle(args.at::<JSRegExp, Handle_2<JSRegExp>>(0));
    let source = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let flags = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(2));
    if JSRegExp::initialize(isolate, regexp, source, flags).is_empty() {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(regexp.deref().base.base)
}

pub unsafe fn runtime_regexp_string_from_flags(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_string_from_flags_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_string_from_flags_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let regexp = cast::<JSRegExp, Object, _, Tagged<JSRegExp>>(args.index(0));
    let flags = JSRegExp::string_from_flags(isolate, regexp.flags());
    TaggedObject::from_tagged_impl(flags.deref().base.base)
}

#[inline]
pub unsafe fn regexp_match_global_atom_one_char_pattern_u8(
    isolate: Ptr<Isolate>,
    subject: Vector<u8>,
    pattern: u8,
    start_index: i32,
    number_of_matches: Ptr<u32>,
    last_match_index: Ptr<i32>,
    no_gc: DisallowGarbageCollection,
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
    let mut submatches = zero(tag);
    let mut last_match_block: Ptr<u8> = Ptr::null();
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
            let input = load_u(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = eq(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = sub(submatches, vec_from_mask_simd(tag, match_));
            if !all_false(tag, match_) {
                last_match_block = block;
                last_match_vec = match_;
            }
            i += 1;
            block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U8);
        }
        // sums_of2 promotes the sum of 2 consecutive lanes into a wider lane.
        let promoted_submatches = sums_of2::<_, _, u16, 8, 1, 2, _>(submatches);
        // Wider lane sums can be reduces without overflows.
        matches = matches.wrapping_add(reduce_sum(sum_tag, promoted_submatches) as i32);
        submatches = zero(tag);
    }
    // For blocks shorter than stride * max_count, lanes in submatches can't
    // overflow.
    // DCHECK_LT(end - block, stride * max_count);
    while REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U8 <= rt::ptr_diff(end, block) as usize {
        let input = load_u(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = eq(input, mask);
        submatches = sub(submatches, vec_from_mask_simd(tag, match_));
        if !all_false(tag, match_) {
            last_match_block = block;
            last_match_vec = match_;
        }
        block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U8);
    }
    let promoted_submatches = sums_of2::<_, _, u16, 8, 1, 2, _>(submatches);
    matches = matches.wrapping_add(reduce_sum(sum_tag, promoted_submatches) as i32);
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
    *number_of_matches.m() = (*number_of_matches).wrapping_add(matches as u32);
    if !last_match_block.is_null() {
        // DCHECK(!hw::all_false(tag, last_match_vec));
        *last_match_index.m() =
            rt::ptr_diff(last_match_block.add(find_known_last_true(tag, last_match_vec)), subject.data()) as i32;
    }
}

#[inline]
pub unsafe fn regexp_match_global_atom_one_char_pattern_u16_u8(
    isolate: Ptr<Isolate>,
    subject: Vector<u16>,
    pattern: u8,
    start_index: i32,
    number_of_matches: Ptr<u32>,
    last_match_index: Ptr<i32>,
    no_gc: DisallowGarbageCollection,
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
    let mut submatches = zero(tag);
    let mut last_match_block: Ptr<u16> = Ptr::null();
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
            let input = load_u(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = eq(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = sub(submatches, vec_from_mask_simd(tag, match_));
            if !all_false(tag, match_) {
                last_match_block = block;
                last_match_vec = match_;
            }
            i += 1;
            block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16);
        }
        // sums_of2 promotes the sum of 2 consecutive lanes into a wider lane.
        let promoted_submatches = sums_of2::<_, _, u32, 4, 2, 4, _>(submatches);
        // Wider lane sums can be reduces without overflows.
        matches = matches.wrapping_add(reduce_sum(sum_tag, promoted_submatches) as i32);
        submatches = zero(tag);
    }
    // For blocks shorter than stride * max_count, lanes in submatches can't
    // overflow.
    // DCHECK_LT(end - block, stride * max_count);
    while REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16 <= rt::ptr_diff(end, block) as usize {
        let input = load_u(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = eq(input, mask);
        submatches = sub(submatches, vec_from_mask_simd(tag, match_));
        if !all_false(tag, match_) {
            last_match_block = block;
            last_match_vec = match_;
        }
        block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16);
    }
    let promoted_submatches = sums_of2::<_, _, u32, 4, 2, 4, _>(submatches);
    matches = matches.wrapping_add(reduce_sum(sum_tag, promoted_submatches) as i32);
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
    *number_of_matches.m() = (*number_of_matches).wrapping_add(matches as u32);
    if !last_match_block.is_null() {
        // DCHECK(!hw::all_false(tag, last_match_vec));
        *last_match_index.m() =
            rt::ptr_diff(last_match_block.add(find_known_last_true(tag, last_match_vec)), subject.data()) as i32;
    }
}

#[inline]
pub unsafe fn regexp_match_global_atom_one_char_pattern_u16_u16(
    isolate: Ptr<Isolate>,
    subject: Vector<u16>,
    pattern: u16,
    start_index: i32,
    number_of_matches: Ptr<u32>,
    last_match_index: Ptr<i32>,
    no_gc: DisallowGarbageCollection,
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
    let mut submatches = zero(tag);
    let mut last_match_block: Ptr<u16> = Ptr::null();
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
            let input = load_u(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = eq(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = sub(submatches, vec_from_mask_simd(tag, match_));
            if !all_false(tag, match_) {
                last_match_block = block;
                last_match_vec = match_;
            }
            i += 1;
            block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16);
        }
        // sums_of2 promotes the sum of 2 consecutive lanes into a wider lane.
        let promoted_submatches = sums_of2::<_, _, u32, 4, 2, 4, _>(submatches);
        // Wider lane sums can be reduces without overflows.
        matches = matches.wrapping_add(reduce_sum(sum_tag, promoted_submatches) as i32);
        submatches = zero(tag);
    }
    // For blocks shorter than stride * max_count, lanes in submatches can't
    // overflow.
    // DCHECK_LT(end - block, stride * max_count);
    while REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16 <= rt::ptr_diff(end, block) as usize {
        let input = load_u(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = eq(input, mask);
        submatches = sub(submatches, vec_from_mask_simd(tag, match_));
        if !all_false(tag, match_) {
            last_match_block = block;
            last_match_vec = match_;
        }
        block = block.add(REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16);
    }
    let promoted_submatches = sums_of2::<_, _, u32, 4, 2, 4, _>(submatches);
    matches = matches.wrapping_add(reduce_sum(sum_tag, promoted_submatches) as i32);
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
    *number_of_matches.m() = (*number_of_matches).wrapping_add(matches as u32);
    if !last_match_block.is_null() {
        // DCHECK(!hw::all_false(tag, last_match_vec));
        *last_match_index.m() =
            rt::ptr_diff(last_match_block.add(find_known_last_true(tag, last_match_vec)), subject.data()) as i32;
    }
}

pub const REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U8: usize = Simd::<u8, 16>::PRIVATE_LANES;

pub const REGEXP_MATCH_GLOBAL_ATOM_ONE_CHAR_PATTERN_STRIDE_U16: usize = Simd::<u16, 8>::PRIVATE_LANES;

#[inline]
pub unsafe fn advance_string_index_u8(subject: Vector<u8>, index: i32, is_unicode: bool) -> i32 {
    // Taken from regexp::Utils::advance_string_index:

    let subject_length = subject.length();
    if is_unicode && index < subject_length {
        let first = *subject.index(index as usize) as u16;
        if first >= 0xD800 && first <= 0xDBFF && index + 1 < subject_length {
            // DCHECK_LT(index, std::numeric_limits<int>::max());
            let second = *subject.index((index + 1) as usize) as u16;
            if second >= 0xDC00 && second <= 0xDFFF {
                return index.wrapping_add(2);
            }
        }
    }
    index.wrapping_add(1)
}

#[inline]
pub unsafe fn advance_string_index_u16(subject: Vector<u16>, index: i32, is_unicode: bool) -> i32 {
    // Taken from regexp::Utils::advance_string_index:

    let subject_length = subject.length();
    if is_unicode && index < subject_length {
        let first = *subject.index(index as usize);
        if first >= 0xD800 && first <= 0xDBFF && index + 1 < subject_length {
            // DCHECK_LT(index, std::numeric_limits<int>::max());
            let second = *subject.index((index + 1) as usize);
            if second >= 0xDC00 && second <= 0xDFFF {
                return index.wrapping_add(2);
            }
        }
    }
    index.wrapping_add(1)
}

rt::forward!(Vector<u8> as AdvanceStringIndex: advance_string_index(subject: Self, index: i32, is_unicode: bool) -> i32 = advance_string_index_u8);
rt::forward!(Vector<u16> as AdvanceStringIndex: advance_string_index(subject: Self, index: i32, is_unicode: bool) -> i32 = advance_string_index_u16);

pub trait AdvanceStringIndex: Sized {
    unsafe fn advance_string_index(subject: Self, index: i32, is_unicode: bool) -> i32;
}

#[inline]
pub unsafe fn regexp_match_global_atom_generic<SChar: Copy, PChar: Copy>(
    isolate: Ptr<Isolate>,
    subject: Vector<SChar>,
    pattern: Vector<PChar>,
    is_unicode: bool,
    mut start_index: i32,
    number_of_matches: Ptr<u32>,
    last_match_index: Ptr<i32>,
    no_gc: DisallowGarbageCollection,
) where
    StringSearch<PChar, SChar>: New<PChar>,
    Vector<SChar>: AdvanceStringIndex,
{
    let pattern_length = pattern.length();
    let search = <StringSearch<PChar, SChar> as New<PChar>>::new(isolate, pattern);
    let mut found_at_index: i32 = 0;
    loop {
        found_at_index = search.search(subject, start_index);
        if found_at_index == -1 {
            return;
        }
        *number_of_matches.m() = (*number_of_matches).wrapping_add(1);
        *last_match_index.m() = found_at_index;
        start_index = if pattern_length > 0 {
            found_at_index.wrapping_add(pattern_length)
        } else {
            <Vector<SChar> as AdvanceStringIndex>::advance_string_index(subject, start_index, is_unicode)
        };
    }
}

#[inline]
pub unsafe fn regexp_match_global_atom_dispatch(
    isolate: Ptr<Isolate>,
    subject: Ptr<FlatContent>,
    pattern: Ptr<FlatContent>,
    is_unicode: bool,
    start_index: i32,
    number_of_matches: Ptr<u32>,
    last_match_index: Ptr<i32>,
    no_gc: DisallowGarbageCollection,
) {
    rt::dcheck!(!number_of_matches.is_null());
    rt::dcheck!(!last_match_index.is_null());
    if pattern.is_one_byte() {
        let pv = pattern.to_one_byte_vector();
        if subject.is_one_byte() {
            let sv = subject.to_one_byte_vector();
            if pattern.length() == 1 {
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
                regexp_match_global_atom_generic(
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
            let sv = subject.to_uc16_vector();
            if pattern.length() == 1 {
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
                regexp_match_global_atom_generic(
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
        let pv = pattern.to_uc16_vector();
        if subject.is_one_byte() {
            let sv = subject.to_one_byte_vector();
            regexp_match_global_atom_generic(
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
            let sv = subject.to_uc16_vector();
            if pattern.length() == 1 {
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
                regexp_match_global_atom_generic(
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
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_regexp_match_global_atom_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_regexp_match_global_atom_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let regexp_handle = <DirectHandle<JSRegExp>>::from_handle(args.at::<JSRegExp, Handle_2<JSRegExp>>(0));
    let subject_handle = <DirectHandle<String>>::from_handle(String::flatten_isolate_string_handle(
        isolate,
        args.at::<String, Handle_2<String>>(1),
        AllocationType::Young,
    ));
    let data_handle = <DirectHandle<AtomRegExpData>>::from_handle(sbx_cast_trusted_object::<
        AtomRegExpData,
        CastTraitsAtomRegExpData,
    >(trusted_cast::<TrustedObject, Object, _, _>(
        args.at::<Object, Handle<Object>>(2),
    )));
    // DCHECK(regexp::Utils::is_unmodified_regexp(isolate, regexp_handle));
    // DCHECK(regexp_handle->flags() & JSRegExp::Global);
    rt::dcheck!(matches!(RegExpData::type_tag(&data_handle), RegExpDataType::ATOM));
    // Initialized below.
    let mut number_of_matches: u32 = 0;
    let mut last_match_index: i32 = -1;
    let pattern_handle: DirectHandle<String>;
    let pattern_length: i32;
    {
        let no_gc = DisallowGarbageCollection::new();
        let regexp = regexp_handle.deref();
        let subject = subject_handle.deref();
        let pattern = data_handle.pattern();
        // DCHECK(pattern->is_flat());
        pattern_handle = direct_handle_tagged::<String, _, Handle_2<String>>(pattern, isolate);
        pattern_length = pattern.length() as i32;
        // Reset lastIndex (the final state after this call is always 0).
        regexp.set_last_index(TaggedObject::from_tagged_impl(Smi::zero().base), WriteBarrierMode::SKIP_WRITE_BARRIER);
        // Caching.
        let mut start_index: i32 = 0; // Start matching at the beginning.
        if ResultsCacheMatchGlobalAtom::try_get(isolate, subject, pattern, number_of_matches.p(), last_match_index.p())
        {
            rt::dcheck!(number_of_matches > 0);
            rt::dcheck!(last_match_index != -1);
            start_index = last_match_index.wrapping_add(pattern_length);
        }
        let is_unicode = bitand_4(regexp.flags(), JSRegExpFlag::Unicode).to_mask_type() != 0;
        rt::local!(FlatContent, mut subject_content = subject.get_flat_content(no_gc.p()));
        rt::local!(FlatContent, mut pattern_content = pattern.get_flat_content(no_gc.p()));
        regexp_match_global_atom_dispatch(
            isolate,
            subject_content.p(),
            pattern_content.p(),
            is_unicode,
            start_index,
            number_of_matches.p(),
            last_match_index.p(),
            no_gc,
        );
        if last_match_index == -1 {
            // Not matched.
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
        }
        // Successfully matched at least once:
        rt::dcheck!(last_match_index >= 0);
        // Caching.
        ResultsCacheMatchGlobalAtom::try_insert(isolate, subject, pattern, number_of_matches, last_match_index);
    }
    // Update the LastMatchInfo.
    let mut match_indices: [i32; 2] = [last_match_index, last_match_index.wrapping_add(pattern_length)];
    let last_match_info = <DirectHandle<RegExpMatchInfo>>::from_handle(isolate.regexp_last_match_info());
    RegExp::set_last_match_info(isolate, last_match_info, subject_handle, NUMBER_OF_CAPTURES, match_indices.p().cast());
    // Create the result array.
    let elems = isolate.factory().new_fixed_array(number_of_matches, AllocationType::Young, AllocationHint::new());
    let dst_slot = elems.raw_field_of_first_element();
    memset_tagged_slot_base(
        dst_slot.base,
        TaggedUnion::from_tagged(pattern_handle.deref()),
        number_of_matches as usize,
    );
    if !HeapLayout::in_read_only_space(pattern_handle.deref().base) {
        WriteBarrier::for_range(isolate.heap_mut(), elems.deref().base, dst_slot, dst_slot.add(number_of_matches));
    }
    let result = <DirectHandle<JSArray>>::from_handle(isolate.factory().new_js_array_with_elements_u32(
        DirectHandle::from_handle_fixed_array(elems),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        number_of_matches,
        AllocationType::Young,
    ));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

/// Update the LastMatchInfo.
/// ATOM.
pub const NUMBER_OF_CAPTURES: i32 = 0;
