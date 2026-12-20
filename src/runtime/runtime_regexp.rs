// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-regexp.cc

use crate::include::v8_internal::KB;
use crate::include::v8_maybe::{Just_ShouldThrow_148, Maybe_bool, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::string::memchr_void_ptr_i32_usize_a01e3;
use crate::src::base::logging::{CmpLEImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::small_vector::SmallVector_ReplacementPart_8;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{
    OneByteVector, VectorOf_DirectHandleVector_Object_ref, VectorOf_array_DirectHandle_Object_2_ref, VectorOf_ba73,
    Vector_DirectHandle_Object, Vector_const_u16, Vector_const_u8,
};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, allocation_type, kIntSize, kMaxInt, kMaxUInt32, kThrowOnError, store_origin,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::flags::{
    base_op_and_Flags_Flag_u32_ref_Flag_013a6, base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_b9f6c,
};
use crate::src::copies::base::logging::{CmpGEImpl_u32_i32, CmpLTImpl_i32_u32};
use crate::src::copies::include::v8_internal::WrappedIterator_79cf;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_i32_array;
use crate::src::copies::lib::__optional::comparison::op_eq_f679;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::array::array_DirectHandle_Object_2;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandleSmallVector_JSAny_8, DirectHandleSmallVector_Object_8, DirectHandleSmallVector_String__8,
    DirectHandleVector_Object, DirectHandle_AtomRegExpData, DirectHandle_FixedArray, DirectHandle_FixedArrayBase,
    DirectHandle_IrRegExpData, DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSFunction,
    DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_JSRegExp, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_Object, DirectHandle_RegExpData, DirectHandle_RegExpMatchInfo, DirectHandle_SeqOneByteString,
    DirectHandle_SeqString, DirectHandle_SeqTwoByteString, DirectHandle_String_, DirectHandle_TrustedFixedArray,
    HandleScope, Handle_SeqString, direct_handle_RegExpData,
    direct_handle_RegExpDataWrapper_Tagged_RegExpDataWrapper_Isolate_ptr_140, direct_handle_Smi, direct_handle_String_,
    direct_handle_TrustedFixedArray, indirect_handle_SeqOneByteString, indirect_handle_SeqTwoByteString,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeDirectHandle_SeqString, MaybeDirectHandle_String_};
use crate::src::heap::factory::{Factory, array_storage_allocation_mode};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::numbers::conversions::{NumberToInt32, NumberToUint32, PositiveNumberToUint32};
use crate::src::objects::casting::{
    Cast_FixedArray_FixedArrayBase_Tagged, Cast_FixedArray_Object_DirectHandle, Cast_FixedArray_Object_Tagged,
    Cast_JSArray_Object_Tagged, Cast_JSObject_Object_Tagged, Cast_JSReceiver_Object_DirectHandle,
    Cast_JSRegExp_JSReceiver_DirectHandle, Cast_JSRegExp_JSReceiver_Tagged, Cast_JSRegExp_Object_Tagged,
    Cast_RegExpMatchInfo_1a68, Cast_SeqOneByteString_2f20, Cast_SeqOneByteString_3ec4, Cast_SeqOneByteString_73cd,
    Cast_SeqTwoByteString_9d23, Cast_SeqTwoByteString_a3f8, Cast_SeqTwoByteString_cd3a, Cast_String__Object_Tagged,
    Cast_String__a408, SbxCast_AtomRegExpData_6e95, SbxCast_IrRegExpData_3298, SbxCast_RegExpData_TrustedObject_Handle,
    TrustedCast_AtomRegExpData_6b83, TrustedCast_IrRegExpData_2832, TrustedCast_IrRegExpData_RegExpData_Tagged,
    TrustedCast_TrustedObject_Object_Handle,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{PACKED_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_bb52};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::heap_object::{HeapObject, IsFixedArray, IsJSArray, IsJSRegExp_Tagged_HeapObject};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpResultIndices, RegExpData, op_or, reg_exp_data_type,
};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::objects::{IsCallable, Object, SKIP_WRITE_BARRIER, enforce_define_semantics};
use crate::src::objects::oddball_predicates::{IsExceptionHole_Tagged_HeapObject, IsNull, IsUndefined};
use crate::src::objects::property_details::NONE;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::slots::MemsetTagged_CompressedObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    SeqOneByteString, SeqString, SeqTwoByteString, String_, String__FlatContent, String__Match,
    String__Match_CaptureState,
};
use crate::src::objects::tagged::{
    Tagged_FixedArray, Tagged_JSRegExp, Tagged_MaybeObject, Tagged_NativeContext, Tagged_Object, Tagged_String_,
    Tagged_TrustedFixedArray, Tagged_Union_ExceptionHole_String_, Tagged_e1bc,
};
use crate::src::regexp::regexp::{GlobalExecRunner, RegExp, ResultsCache, ResultsCache_MatchGlobalAtom};
use crate::src::regexp::regexp_utils::Utils;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_builder::{FixedArrayBuilder, IncrementalStringBuilder, ReplacementStringBuilder};
use crate::src::strings::string_search::{
    StringSearch_u16_u16, StringSearch_u16_u8, StringSearch_u8_u16, StringSearch_u8_u8,
};
use crate::src::utils::utils::PrintF;
use crate::third_party::highway::src::hwy::ops::generic_ops::{
    Eq_Vec128_u16_8, Eq_Vec128_u8_16, ReduceSum_Simd_u16_8_0, ReduceSum_Simd_u32_4_0, Sub_Vec128_u16_8,
    Sub_Vec128_u8_16, SumsOf2_Vec128_u16_8, SumsOf2_Vec128_u8_16,
};
use crate::third_party::highway::src::hwy::ops::shared::{Simd_u16_8_0, Simd_u32_4_0, Simd_u8_16_0};
use crate::third_party::highway::src::hwy::ops::x86_128::{
    AllFalse_Simd_u16_8_0, AllFalse_Simd_u8_16_0, FindKnownLastTrue_Simd_u16_8_0, FindKnownLastTrue_Simd_u8_16_0,
    FirstN_Simd_u16_8_0_Mask128_u16_8, FirstN_Simd_u8_16_0_Mask128_u8_16, LoadU_Simd_u16_8_0, LoadU_Simd_u8_16_0,
    Mask128_u16_8, Mask128_u8_16, Set_Simd_u16_8_0, Set_Simd_u8_16_0, VecFromMask_Simd_u16_8_0,
    VecFromMask_Simd_u8_16_0, Zero_Simd_u16_8_0, Zero_Simd_u8_16_0,
};

// Returns -1 for failure.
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

// Looks up the capture of the given name. Returns the (1-based) numbered
// capture index or -1 on failure.
// The lookup starts at index |index_in_out|. On success |index_in_out| is set
// to the index after the entry was found (i.e. the start index to continue the
// search in the presence of duplicate group names).
pub unsafe fn local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_e6d08(
    name_matches: MatchInfoBackedMatch_GetNamedCapture_Lambda,
    capture_name_map: Tagged_TrustedFixedArray,
    index_in_out: *mut i32,
) -> i32 {
    let index_in_val = *index_in_out;
    let mut maybe_capture_index: i32 = -1;
    let named_capture_count: u32 = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
        &raw const (*capture_name_map.op_arrow()).base.base,
    )) >> 1;
    for j in index_in_val as u32..named_capture_count {
        // The format of {capture_name_map} is documented at
        // JSRegExp::kIrregexpCaptureNameMapIndex.
        let name_ix: u32 = j.wrapping_mul(2);
        let index_ix: u32 = j.wrapping_mul(2).wrapping_add(1);
        let capture_name = Cast_String__Object_Tagged(
            TaggedArrayBase_bb52::get(capture_name_map.op_arrow() as *const TaggedArrayBase_bb52, name_ix),
            SourceLocation::CurrentIfDebug(),
        );
        if !MatchInfoBackedMatch_GetNamedCapture_Lambda::call(&raw const name_matches, capture_name) {
            continue;
        }
        maybe_capture_index =
            Smi::ToInt(TaggedArrayBase_bb52::get(capture_name_map.op_arrow() as *const TaggedArrayBase_bb52, index_ix));
        *index_in_out = j.wrapping_add(1) as i32;
        break;
    }
    maybe_capture_index
}

pub unsafe fn local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_fb2ed(
    name_matches: CompiledReplacement_ParseReplacementPattern_const_u16_Lambda,
    capture_name_map: Tagged_TrustedFixedArray,
    index_in_out: *mut i32,
) -> i32 {
    let index_in_val = *index_in_out;
    let mut maybe_capture_index: i32 = -1;
    let named_capture_count: u32 = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
        &raw const (*capture_name_map.op_arrow()).base.base,
    )) >> 1;
    for j in index_in_val as u32..named_capture_count {
        // The format of {capture_name_map} is documented at
        // JSRegExp::kIrregexpCaptureNameMapIndex.
        let name_ix: u32 = j.wrapping_mul(2);
        let index_ix: u32 = j.wrapping_mul(2).wrapping_add(1);
        let capture_name = Cast_String__Object_Tagged(
            TaggedArrayBase_bb52::get(capture_name_map.op_arrow() as *const TaggedArrayBase_bb52, name_ix),
            SourceLocation::CurrentIfDebug(),
        );
        if !CompiledReplacement_ParseReplacementPattern_const_u16_Lambda::call(&raw const name_matches, capture_name) {
            continue;
        }
        maybe_capture_index =
            Smi::ToInt(TaggedArrayBase_bb52::get(capture_name_map.op_arrow() as *const TaggedArrayBase_bb52, index_ix));
        *index_in_out = j.wrapping_add(1) as i32;
        break;
    }
    maybe_capture_index
}

pub unsafe fn local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_c8729(
    name_matches: CompiledReplacement_ParseReplacementPattern_const_u8_Lambda,
    capture_name_map: Tagged_TrustedFixedArray,
    index_in_out: *mut i32,
) -> i32 {
    let index_in_val = *index_in_out;
    let mut maybe_capture_index: i32 = -1;
    let named_capture_count: u32 = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
        &raw const (*capture_name_map.op_arrow()).base.base,
    )) >> 1;
    for j in index_in_val as u32..named_capture_count {
        // The format of {capture_name_map} is documented at
        // JSRegExp::kIrregexpCaptureNameMapIndex.
        let name_ix: u32 = j.wrapping_mul(2);
        let index_ix: u32 = j.wrapping_mul(2).wrapping_add(1);
        let capture_name = Cast_String__Object_Tagged(
            TaggedArrayBase_bb52::get(capture_name_map.op_arrow() as *const TaggedArrayBase_bb52, name_ix),
            SourceLocation::CurrentIfDebug(),
        );
        if !CompiledReplacement_ParseReplacementPattern_const_u8_Lambda::call(&raw const name_matches, capture_name) {
            continue;
        }
        maybe_capture_index =
            Smi::ToInt(TaggedArrayBase_bb52::get(capture_name_map.op_arrow() as *const TaggedArrayBase_bb52, index_ix));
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
        SmallVector_ReplacementPart_8::dtor(&raw mut (*this).parts_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        SmallVector_ReplacementPart_8::ctor(&raw mut (*this).parts_);
        DirectHandleSmallVector_String__8::ctor_Isolate(&raw mut (*this).replacement_substrings_, isolate);
    }

    // Number of distinct parts of the replacement pattern.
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
    // Either a value of PartType or a non-positive number that is
    // the negation of an index into the replacement string.
    pub tag: i32,
    // The data value's interpretation depends on the value of tag:
    // tag == SUBJECT_PREFIX ||
    // tag == SUBJECT_SUFFIX:  data is unused.
    // tag == SUBJECT_CAPTURE: data is the number of the capture.
    // tag == REPLACEMENT_SUBSTRING ||
    // tag == REPLACEMENT_STRING:    data is index into array of substrings
    //                               of the replacement string.
    // tag == EMPTY_REPLACEMENT: data is unused.
    // tag <= 0: Temporary representation of the substring of the replacement
    //           string ranging over -tag .. data.
    //           Is replaced by REPLACEMENT_{SUB,}STRING when we create the
    //           substring objects.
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

    // If tag <= 0 then it is the negation of a start index of a substring of
    // the replacement pattern, otherwise it's a value from PartType.
    #[inline]
    pub unsafe fn new(tag: i32, data: i32) -> Self { Self { tag, data } }
}

impl CompiledReplacement {
    #[inline]
    pub unsafe fn ParseReplacementPattern_const_u8(
        this: *mut Self,
        characters: Vector_const_u8,
        capture_name_map: Tagged_TrustedFixedArray,
        capture_count: i32,
        subject_length: i32,
    ) -> bool {
        // Equivalent to String::GetSubstitution, except that this method converts
        // the replacement string into an internal representation that avoids
        // repeated parsing when used repeatedly.
        let length: i32 = characters.length();
        let mut last: i32 = 0;
        let mut i: i32 = 0;
        'outer: while i < length {
            'next: {
                let c = *characters.op_index(i as usize);
                if c == b'$' {
                    let mut next_index: i32 = i.wrapping_add(1);
                    if next_index == length {
                        break 'outer;
                    }
                    let c2 = *characters.op_index(next_index as usize);
                    match c2 {
                        b'$' => {
                            if i > last {
                                // There is a substring before. Include the first "$".
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
                                    &raw mut (*this).parts_,
                                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, next_index),
                                );
                                last = next_index.wrapping_add(1);
                            } else {
                                // Let the next substring start with the second "$".
                                last = next_index;
                            }
                            i = next_index;
                        }
                        b'`' => {
                            if i > last {
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
                                    &raw mut (*this).parts_,
                                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i),
                                );
                            }
                            SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
                                &raw mut (*this).parts_,
                                &mut CompiledReplacement_ReplacementPart::SubjectPrefix(),
                            );
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        b'\'' => {
                            if i > last {
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
                                    &raw mut (*this).parts_,
                                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i),
                                );
                            }
                            SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
                                &raw mut (*this).parts_,
                                &mut CompiledReplacement_ReplacementPart::SubjectSuffix(subject_length),
                            );
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        b'&' => {
                            if i > last {
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
                                    &raw mut (*this).parts_,
                                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i),
                                );
                            }
                            SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
                                &raw mut (*this).parts_,
                                &mut CompiledReplacement_ReplacementPart::SubjectMatch(),
                            );
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        b'0' | b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' => {
                            let mut capture_ref: i32 = (c2 as i32).wrapping_sub(b'0' as i32);
                            if capture_ref > capture_count {
                                i = next_index;
                                break 'next;
                            }
                            let second_digit_index: i32 = next_index.wrapping_add(1);
                            if second_digit_index < length {
                                // Peek ahead to see if we have two digits.
                                let c3 = *characters.op_index(second_digit_index as usize);
                                if b'0' <= c3 && c3 <= b'9' {
                                    let double_digit_ref: i32 =
                                        capture_ref.wrapping_mul(10).wrapping_add(c3 as i32).wrapping_sub(b'0' as i32);
                                    if double_digit_ref <= capture_count {
                                        next_index = second_digit_index;
                                        capture_ref = double_digit_ref;
                                    }
                                }
                            }
                            if capture_ref > 0 {
                                if i > last {
                                    SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
                                        &raw mut (*this).parts_,
                                        &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i),
                                    );
                                }
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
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
                            let name_start_index: i32 = next_index.wrapping_add(1);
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
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
                                    &raw mut (*this).parts_,
                                    &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i),
                                );
                            }
                            let requested_name: Vector_const_u8 =
                                characters.SubVector(name_start_index as usize, closing_bracket_index as usize);
                            let mut capture_index: i32 = 0;
                            let mut capture_name_map_index: i32 = 0;
                            while capture_index != -1 {
                                capture_index = local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_c8729(CompiledReplacement_ParseReplacementPattern_const_u8_Lambda { requested_name }, capture_name_map, &raw mut capture_name_map_index);
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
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
                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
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
        characters: Vector_const_u16,
        capture_name_map: Tagged_TrustedFixedArray,
        capture_count: i32,
        subject_length: i32,
    ) -> bool {
        // Equivalent to String::GetSubstitution, except that this method converts
        // the replacement string into an internal representation that avoids
        // repeated parsing when used repeatedly.
        let length: i32 = characters.length();
        let mut last: i32 = 0;
        let mut i: i32 = 0;
        'outer: while i < length {
            'next: {
                let c = *characters.op_index(i as usize);
                if c == b'$' as u16 {
                    let mut next_index: i32 = i.wrapping_add(1);
                    if next_index == length {
                        break 'outer;
                    }
                    let c2 = *characters.op_index(next_index as usize);
                    match c2 {
                        36 /* '$' */ => {
                            if i > last {
                                // There is a substring before. Include the first "$".
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, next_index));
                                last = next_index.wrapping_add(1);
                            } else {
                                // Let the next substring start with the second "$".
                                last = next_index;
                            }
                            i = next_index;
                        }
                        96 /* '`' */ => {
                            if i > last {
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i));
                            }
                            SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::SubjectPrefix());
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        39 /* '\'' */ => {
                            if i > last {
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i));
                            }
                            SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::SubjectSuffix(subject_length));
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        38 /* '&' */ => {
                            if i > last {
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i));
                            }
                            SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::SubjectMatch());
                            i = next_index;
                            last = i.wrapping_add(1);
                        }
                        48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ => {
                            let mut capture_ref: i32 = (c2 as i32).wrapping_sub(b'0' as i32);
                            if capture_ref > capture_count {
                                i = next_index;
                                break 'next;
                            }
                            let second_digit_index: i32 = next_index.wrapping_add(1);
                            if second_digit_index < length {
                                // Peek ahead to see if we have two digits.
                                let c3 = *characters.op_index(second_digit_index as usize);
                                if b'0' as u16 <= c3 && c3 <= b'9' as u16 {
                                    let double_digit_ref: i32 = capture_ref.wrapping_mul(10).wrapping_add(c3 as i32).wrapping_sub(b'0' as i32);
                                    if double_digit_ref <= capture_count {
                                        next_index = second_digit_index;
                                        capture_ref = double_digit_ref;
                                    }
                                }
                            }
                            if capture_ref > 0 {
                                if i > last {
                                    SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i));
                                }
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::SubjectCapture(capture_ref));
                                last = next_index.wrapping_add(1);
                            }
                            i = next_index;
                        }
                        60 /* '<' */ => 'switch: {
                            if capture_name_map.base.is_null() {
                                i = next_index;
                                break 'switch;
                            }
                            let name_start_index: i32 = next_index.wrapping_add(1);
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
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(&raw mut (*this).parts_, &mut CompiledReplacement_ReplacementPart::ReplacementSubString(last, i));
                            }
                            let requested_name: Vector_const_u16 = characters.SubVector(name_start_index as usize, closing_bracket_index as usize);
                            let mut capture_index: i32 = 0;
                            let mut capture_name_map_index: i32 = 0;
                            while capture_index != -1 {
                                capture_index = local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_fb2ed(CompiledReplacement_ParseReplacementPattern_const_u16_Lambda { requested_name }, capture_name_map, &raw mut capture_name_map_index);
                                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(&raw mut (*this).parts_, &mut if capture_index == -1 { CompiledReplacement_ReplacementPart::EmptyReplacement() } else { CompiledReplacement_ReplacementPart::SubjectCapture(capture_index) });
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
                SmallVector_ReplacementPart_8::emplace_back_ReplacementPart(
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
pub struct CompiledReplacement_ParseReplacementPattern_const_u8_Lambda {
    pub requested_name: Vector_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompiledReplacement_ParseReplacementPattern_const_u16_Lambda {
    pub requested_name: Vector_const_u16,
}

impl CompiledReplacement_ParseReplacementPattern_const_u8_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, capture_name: Tagged_String_) -> bool {
        String_::IsEqualTo_0_u8(capture_name.op_arrow(), (*this).requested_name)
    }
}

impl CompiledReplacement_ParseReplacementPattern_const_u16_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, capture_name: Tagged_String_) -> bool {
        String_::IsEqualTo_0_u16(capture_name.op_arrow(), (*this).requested_name)
    }
}

impl CompiledReplacement {
    pub unsafe fn Compile(
        this: *mut Self,
        isolate: *mut Isolate,
        regexp: DirectHandle_JSRegExp,
        regexp_data: DirectHandle_RegExpData,
        mut replacement: DirectHandle_String_,
        capture_count: i32,
        subject_length: i32,
    ) -> bool {
        {
            let no_gc = DisallowGarbageCollection::new();
            let mut content = rt::room!(String__FlatContent);
            String_::GetFlatContent(&raw mut content, replacement.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
            let mut capture_name_map = Tagged_TrustedFixedArray::new();
            if capture_count > 0 {
                // capture_count > 0 implies IrRegExpData. Since capture_count is in
                // trusted space, this is not a SBXCHECK.
                let re_data = TrustedCast_IrRegExpData_RegExpData_Tagged(
                    regexp_data.op_deref(),
                    SourceLocation::CurrentIfDebug(),
                );
                if IrRegExpData::has_capture_name_map(re_data.op_arrow()) {
                    capture_name_map = IrRegExpData::capture_name_map(re_data.op_arrow());
                }
            }
            let mut simple = false;
            if String__FlatContent::IsOneByte(&raw const content) {
                simple = Self::ParseReplacementPattern_const_u8(
                    this,
                    String__FlatContent::ToOneByteVector(&raw const content),
                    capture_name_map,
                    capture_count,
                    subject_length,
                );
            } else {
                simple = Self::ParseReplacementPattern_const_u16(
                    this,
                    String__FlatContent::ToUC16Vector(&raw const content),
                    capture_name_map,
                    capture_count,
                    subject_length,
                );
            }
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
                let from: i32 = tag.wrapping_neg();
                let to = (*part).data;
                DirectHandleSmallVector_String__8::emplace_back_DirectHandle_String_(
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
                DirectHandleSmallVector_String__8::emplace_back_DirectHandle_String__ref(
                    &raw mut (*this).replacement_substrings_,
                    &raw mut replacement,
                );
                (*part).data = substring_index;
                substring_index = substring_index.wrapping_add(1);
            }
        }
        false
    }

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
            match (*part).tag {
                1 /* SUBJECT_PREFIX */ => {
                    if match_from > 0 {
                        ReplacementStringBuilder::AddSubjectSlice(builder, 0, match_from);
                    }
                }
                2 /* SUBJECT_SUFFIX */ => {
                    let subject_length = (*part).data;
                    if match_to < subject_length {
                        ReplacementStringBuilder::AddSubjectSlice(builder, match_to, subject_length);
                    }
                }
                3 /* SUBJECT_CAPTURE */ => {
                    let capture = (*part).data;
                    let from = *match_.offset(capture.wrapping_mul(2) as isize);
                    let to = *match_.offset(capture.wrapping_mul(2).wrapping_add(1) as isize);
                    if from >= 0 && to > from {
                        ReplacementStringBuilder::AddSubjectSlice(builder, from, to);
                    }
                }
                4 /* REPLACEMENT_SUBSTRING */ | 5 /* REPLACEMENT_STRING */ => {
                    ReplacementStringBuilder::AddString(builder, *DirectHandleSmallVector_String__8::op_index(&raw mut (*this).replacement_substrings_, (*part).data as usize));
                }
                6 /* EMPTY_REPLACEMENT */ => {}
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
    }
}

pub unsafe fn FindOneByteStringIndices(
    subject: Vector_const_u8,
    pattern: u8,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    // Collect indices of pattern in subject using memchr.
    // Stop after finding at most limit values.
    let subject_start: *const u8 = subject.begin();
    let subject_end: *const u8 = subject_start.offset(subject.length() as isize);
    let mut pos: *const u8 = subject_start.offset(start_index as isize);
    while limit > 0 {
        pos = memchr_void_ptr_i32_usize_a01e3(
            pos as *const rt::c_void,
            pattern as i32,
            rt::ptr_diff(subject_end, pos) as usize,
        ) as *const u8;
        if pos.is_null() {
            return;
        }
        vector_i32::__Cr_push_back_i32_ref_f0add(indices, &mut (rt::ptr_diff(pos, subject_start) as i32));
        pos = pos.add(1);
        limit = limit.wrapping_sub(1);
    }
}

pub unsafe fn FindTwoByteStringIndices(
    subject: Vector_const_u16,
    pattern: u16,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    let subject_start: *const u16 = subject.begin();
    let subject_end: *const u16 = subject_start.offset(subject.length() as isize);
    let mut pos: *const u16 = subject_start.offset(start_index as isize);
    while pos < subject_end && limit > 0 {
        if *pos == pattern {
            vector_i32::__Cr_push_back_i32_ref_f0add(indices, &mut (rt::ptr_diff(pos, subject_start) as i32));
            limit = limit.wrapping_sub(1);
        }
        pos = pos.add(1);
    }
}

pub unsafe fn FindStringIndices_u8_u8(
    isolate: *mut Isolate,
    subject: Vector_const_u8,
    pattern: Vector_const_u8,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    // Collect indices of pattern in subject.
    // Stop after finding at most limit values.
    let pattern_length: i32 = pattern.length();
    let mut index = start_index;
    let mut search = StringSearch_u8_u8::new(isolate, pattern);
    while limit > 0 {
        index = StringSearch_u8_u8::Search(&raw mut search, subject, index);
        if index < 0 {
            return;
        }
        vector_i32::__Cr_push_back_i32_ref_d2721(indices, &raw const index);
        index = index.wrapping_add(pattern_length);
        limit = limit.wrapping_sub(1);
    }
}

pub unsafe fn FindStringIndices_u8_u16(
    isolate: *mut Isolate,
    subject: Vector_const_u8,
    pattern: Vector_const_u16,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    // Collect indices of pattern in subject.
    // Stop after finding at most limit values.
    let pattern_length: i32 = pattern.length();
    let mut index = start_index;
    let mut search = StringSearch_u16_u8::new(isolate, pattern);
    while limit > 0 {
        index = StringSearch_u16_u8::Search(&raw mut search, subject, index);
        if index < 0 {
            return;
        }
        vector_i32::__Cr_push_back_i32_ref_d2721(indices, &raw const index);
        index = index.wrapping_add(pattern_length);
        limit = limit.wrapping_sub(1);
    }
}

pub unsafe fn FindStringIndices_u16_u8(
    isolate: *mut Isolate,
    subject: Vector_const_u16,
    pattern: Vector_const_u8,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    // Collect indices of pattern in subject.
    // Stop after finding at most limit values.
    let pattern_length: i32 = pattern.length();
    let mut index = start_index;
    let mut search = StringSearch_u8_u16::new(isolate, pattern);
    while limit > 0 {
        index = StringSearch_u8_u16::Search(&raw mut search, subject, index);
        if index < 0 {
            return;
        }
        vector_i32::__Cr_push_back_i32_ref_d2721(indices, &raw const index);
        index = index.wrapping_add(pattern_length);
        limit = limit.wrapping_sub(1);
    }
}

pub unsafe fn FindStringIndices_u16_u16(
    isolate: *mut Isolate,
    subject: Vector_const_u16,
    pattern: Vector_const_u16,
    indices: *mut vector_i32,
    mut limit: u32,
    start_index: i32,
) {
    // Collect indices of pattern in subject.
    // Stop after finding at most limit values.
    let pattern_length: i32 = pattern.length();
    let mut index = start_index;
    let mut search = StringSearch_u16_u16::new(isolate, pattern);
    while limit > 0 {
        index = StringSearch_u16_u16::Search(&raw mut search, subject, index);
        if index < 0 {
            return;
        }
        vector_i32::__Cr_push_back_i32_ref_d2721(indices, &raw const index);
        index = index.wrapping_add(pattern_length);
        limit = limit.wrapping_sub(1);
    }
}

pub unsafe fn FindStringIndicesDispatch(
    isolate: *mut Isolate,
    subject: Tagged_String_,
    pattern: Tagged_String_,
    indices: *mut vector_i32,
    mut limit: u32,
    first_index: i32,
) {
    let mut start_index: i32 = 0;
    if first_index >= 0 {
        vector_i32::__Cr_push_back_i32_ref_d2721(indices, &raw const first_index);
        limit = limit.wrapping_sub(1);
        if limit == 0 {
            return;
        }
        start_index = (first_index as u32).wrapping_add(String_::length(pattern.op_arrow())) as i32;
    }
    {
        let no_gc = DisallowGarbageCollection::new();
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
    vector_i32::clear(list);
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
        vector_i32::clear(indices);
        vector_i32::shrink_to_fit(indices);
    }
}

// Same size as smallest zone segment, preserving behavior from the
// runtime zone.
// TODO(jgruber): Consider removing the reusable regexp_indices list and
// simply allocating a new list each time. It feels like we're needlessly
// optimizing an edge case.
pub const TruncateRegexpIndicesList_kMaxRegexpIndicesListCapacity: i32 = 8 * KB / kIntSize;

pub unsafe fn StringReplaceGlobalAtomRegExpWithString_SeqOneByteString(
    isolate: *mut Isolate,
    subject: DirectHandle_String_,
    pattern_regexp: DirectHandle_JSRegExp,
    replacement: DirectHandle_String_,
    last_match_info: DirectHandle_RegExpMatchInfo,
    regexp_data: DirectHandle_AtomRegExpData,
) -> Tagged_Union_ExceptionHole_String_ {
    let indices = GetRewoundRegexpIndicesList(isolate);
    let pattern = AtomRegExpData::pattern(regexp_data.op_arrow().op_arrow().op_arrow());
    let subject_len = String_::length(subject.op_arrow().op_arrow().op_arrow()) as i32;
    let pattern_len = String_::length(pattern.op_arrow()) as i32;
    let replacement_len = String_::length(replacement.op_arrow().op_arrow().op_arrow()) as i32;
    FindStringIndicesDispatch(isolate, subject.op_deref(), pattern, indices, 0xFFFFFFFF, -1);
    if vector_i32::empty(indices) {
        return Tagged_Union_ExceptionHole_String_::new_String_(subject.op_deref());
    }
    // Detect integer overflow.
    let result_len_64: isize = (replacement_len as isize)
        .wrapping_sub(pattern_len as isize)
        .wrapping_mul(vector_i32::size(indices) as isize)
        .wrapping_add(subject_len as isize);
    let mut result_len: i32 = 0;
    if result_len_64 > String_::kMaxLength as isize {
        result_len = kMaxInt;
    } else {
        result_len = result_len_64 as i32;
    }
    if result_len == 0 {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_InternalizedString(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
        );
    }
    let mut subject_pos: i32 = 0;
    let mut result_pos: i32 = 0;
    let mut maybe_res = MaybeDirectHandle_SeqString::new();
    if SeqOneByteString::kHasOneByteEncoding {
        maybe_res = MaybeDirectHandle_SeqString::new_SeqOneByteString(FactoryBase_Factory::NewRawOneByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            result_len as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
    } else {
        maybe_res = MaybeDirectHandle_SeqString::new_SeqTwoByteString(FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            result_len as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
    }
    let mut untyped_res = DirectHandle_SeqString::new();
    let isolate__ = isolate;
    if !maybe_res.To_SeqString(&raw mut untyped_res) {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception(),
        );
    }
    let result = Cast_SeqOneByteString_2f20(untyped_res, SourceLocation::CurrentIfDebug());
    let no_gc = DisallowGarbageCollection::new();
    let range_1: *mut vector_i32 = indices;
    for index in rt::values(vector_i32::begin(range_1).__i_, vector_i32::end(range_1).__i_) {
        // Copy non-matched subject content.
        if subject_pos < index {
            String_::WriteToFlat_u8(
                subject.op_deref(),
                SeqOneByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc).offset(result_pos as isize),
                subject_pos as u32,
                index.wrapping_sub(subject_pos) as u32,
            );
            result_pos = result_pos.wrapping_add(index.wrapping_sub(subject_pos));
        }
        // Replace match.
        if replacement_len > 0 {
            String_::WriteToFlat_u8(
                replacement.op_deref(),
                SeqOneByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc).offset(result_pos as isize),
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
            subject.op_deref(),
            SeqOneByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc).offset(result_pos as isize),
            subject_pos as u32,
            subject_len.wrapping_sub(subject_pos) as u32,
        );
    }
    let mut match_indices: [i32; 2] =
        [*vector_i32::back(indices), (*vector_i32::back(indices)).wrapping_add(pattern_len)];
    RegExp::SetLastMatchInfo(isolate, last_match_info, subject, 0, &raw mut match_indices as *mut i32);
    TruncateRegexpIndicesList(isolate);
    Tagged_Union_ExceptionHole_String_::new_SeqOneByteString(result.op_deref())
}

pub unsafe fn StringReplaceGlobalAtomRegExpWithString_SeqTwoByteString(
    isolate: *mut Isolate,
    subject: DirectHandle_String_,
    pattern_regexp: DirectHandle_JSRegExp,
    replacement: DirectHandle_String_,
    last_match_info: DirectHandle_RegExpMatchInfo,
    regexp_data: DirectHandle_AtomRegExpData,
) -> Tagged_Union_ExceptionHole_String_ {
    let indices = GetRewoundRegexpIndicesList(isolate);
    let pattern = AtomRegExpData::pattern(regexp_data.op_arrow().op_arrow().op_arrow());
    let subject_len = String_::length(subject.op_arrow().op_arrow().op_arrow()) as i32;
    let pattern_len = String_::length(pattern.op_arrow()) as i32;
    let replacement_len = String_::length(replacement.op_arrow().op_arrow().op_arrow()) as i32;
    FindStringIndicesDispatch(isolate, subject.op_deref(), pattern, indices, 0xFFFFFFFF, -1);
    if vector_i32::empty(indices) {
        return Tagged_Union_ExceptionHole_String_::new_String_(subject.op_deref());
    }
    // Detect integer overflow.
    let result_len_64: isize = (replacement_len as isize)
        .wrapping_sub(pattern_len as isize)
        .wrapping_mul(vector_i32::size(indices) as isize)
        .wrapping_add(subject_len as isize);
    let mut result_len: i32 = 0;
    if result_len_64 > String_::kMaxLength as isize {
        result_len = kMaxInt;
    } else {
        result_len = result_len_64 as i32;
    }
    if result_len == 0 {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_InternalizedString(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
        );
    }
    let mut subject_pos: i32 = 0;
    let mut result_pos: i32 = 0;
    let mut maybe_res = MaybeDirectHandle_SeqString::new();
    if SeqTwoByteString::kHasOneByteEncoding {
        maybe_res = MaybeDirectHandle_SeqString::new_SeqOneByteString(FactoryBase_Factory::NewRawOneByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            result_len as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
    } else {
        maybe_res = MaybeDirectHandle_SeqString::new_SeqTwoByteString(FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            result_len as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
    }
    let mut untyped_res = DirectHandle_SeqString::new();
    let isolate__ = isolate;
    if !maybe_res.To_SeqString(&raw mut untyped_res) {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception(),
        );
    }
    let result = Cast_SeqTwoByteString_9d23(untyped_res, SourceLocation::CurrentIfDebug());
    let no_gc = DisallowGarbageCollection::new();
    let range_1: *mut vector_i32 = indices;
    for index in rt::values(vector_i32::begin(range_1).__i_, vector_i32::end(range_1).__i_) {
        // Copy non-matched subject content.
        if subject_pos < index {
            String_::WriteToFlat_u16(
                subject.op_deref(),
                SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc).offset(result_pos as isize),
                subject_pos as u32,
                index.wrapping_sub(subject_pos) as u32,
            );
            result_pos = result_pos.wrapping_add(index.wrapping_sub(subject_pos));
        }
        // Replace match.
        if replacement_len > 0 {
            String_::WriteToFlat_u16(
                replacement.op_deref(),
                SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc).offset(result_pos as isize),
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
            subject.op_deref(),
            SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc).offset(result_pos as isize),
            subject_pos as u32,
            subject_len.wrapping_sub(subject_pos) as u32,
        );
    }
    let mut match_indices: [i32; 2] =
        [*vector_i32::back(indices), (*vector_i32::back(indices)).wrapping_add(pattern_len)];
    RegExp::SetLastMatchInfo(isolate, last_match_info, subject, 0, &raw mut match_indices as *mut i32);
    TruncateRegexpIndicesList(isolate);
    Tagged_Union_ExceptionHole_String_::new_SeqTwoByteString(result.op_deref())
}

pub unsafe fn StringReplaceGlobalRegExpWithString(
    isolate: *mut Isolate,
    subject: DirectHandle_String_,
    regexp: DirectHandle_JSRegExp,
    regexp_data: DirectHandle_RegExpData,
    replacement: DirectHandle_String_,
    last_match_info: DirectHandle_RegExpMatchInfo,
) -> Tagged_Union_ExceptionHole_String_ {
    let capture_count = RegExpData::capture_count(regexp_data.op_arrow().op_arrow().op_arrow());
    let subject_length = String_::length(subject.op_arrow().op_arrow().op_arrow()) as i32;
    // Ensure the RegExp is compiled so we can access the capture-name map.
    if !RegExp::EnsureFullyCompiled(isolate, regexp_data, subject) {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    rt::large!(compiled_replacement, CompiledReplacement);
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
    if RegExpData::type_tag(regexp_data.op_arrow().op_arrow().op_arrow()) == reg_exp_data_type::ATOM && simple_replace {
        if String_::IsOneByteRepresentation(subject.op_arrow().op_arrow().op_arrow())
            && String_::IsOneByteRepresentation(replacement.op_arrow().op_arrow().op_arrow())
        {
            return StringReplaceGlobalAtomRegExpWithString_SeqOneByteString(
                isolate,
                subject,
                regexp,
                replacement,
                last_match_info,
                TrustedCast_AtomRegExpData_6b83(regexp_data, SourceLocation::CurrentIfDebug()),
            );
        } else {
            return StringReplaceGlobalAtomRegExpWithString_SeqTwoByteString(
                isolate,
                subject,
                regexp,
                replacement,
                last_match_info,
                TrustedCast_AtomRegExpData_6b83(regexp_data, SourceLocation::CurrentIfDebug()),
            );
        }
    }
    let mut runner = rt::room!(GlobalExecRunner);
    GlobalExecRunner::ctor(
        &raw mut runner,
        direct_handle_RegExpData(regexp_data.op_deref(), isolate),
        subject,
        isolate,
    );
    let _runner = rt::guard(&raw mut runner);
    if GlobalExecRunner::HasException(&raw const runner) {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    let mut current_match = GlobalExecRunner::FetchNext(&raw mut runner);
    if current_match.is_null() {
        if GlobalExecRunner::HasException(&raw const runner) {
            return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
            );
        }
        return Tagged_Union_ExceptionHole_String_::new_String_(subject.op_deref());
    }
    // Guessing the number of parts that the final result string is built
    // from. Global regexps can match any number of times, so we guess
    // conservatively.
    let expected_parts: u32 =
        CompiledReplacement::parts(compiled_replacement).wrapping_add(1).wrapping_mul(4).wrapping_add(1);
    // TODO(v8:12843): improve the situation where the expected_parts exceeds
    // the maximum size of the backing store.
    let mut builder = rt::room!(ReplacementStringBuilder);
    ReplacementStringBuilder::ctor(&raw mut builder, Isolate::heap(isolate), subject, expected_parts);
    let mut prev: i32 = 0;
    loop {
        let start = *current_match.add(0);
        let end = *current_match.add(1);
        if prev < start {
            ReplacementStringBuilder::AddSubjectSlice(&raw mut builder, prev, start);
        }
        if simple_replace {
            ReplacementStringBuilder::AddString(&raw mut builder, replacement);
        } else {
            CompiledReplacement::Apply(compiled_replacement, &raw mut builder, start, end, current_match);
        }
        prev = end;
        current_match = GlobalExecRunner::FetchNext(&raw mut runner);
        if current_match.is_null() {
            break;
        }
    }
    if GlobalExecRunner::HasException(&raw const runner) {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    if prev < subject_length {
        ReplacementStringBuilder::AddSubjectSlice(&raw mut builder, prev, subject_length);
    }
    RegExp::SetLastMatchInfo(
        isolate,
        last_match_info,
        subject,
        capture_count,
        GlobalExecRunner::LastSuccessfulMatch(&raw const runner),
    );
    let mut result__ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !ReplacementStringBuilder::ToString(&raw mut builder).To_String_(&raw mut result__) {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception(),
        );
    }
    Tagged_Union_ExceptionHole_String_::new_String_(result__.op_deref())
}

pub unsafe fn StringReplaceGlobalRegExpWithEmptyString_SeqOneByteString(
    isolate: *mut Isolate,
    subject: DirectHandle_String_,
    regexp: DirectHandle_JSRegExp,
    regexp_data: DirectHandle_RegExpData,
    last_match_info: DirectHandle_RegExpMatchInfo,
) -> Tagged_Union_ExceptionHole_String_ {
    // Shortcut for simple non-regexp global replacements.
    if RegExpData::type_tag(regexp_data.op_arrow().op_arrow().op_arrow()) == reg_exp_data_type::ATOM {
        let empty_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        if String_::IsOneByteRepresentation(subject.op_arrow().op_arrow().op_arrow()) {
            return StringReplaceGlobalAtomRegExpWithString_SeqOneByteString(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                TrustedCast_AtomRegExpData_6b83(regexp_data, SourceLocation::CurrentIfDebug()),
            );
        } else {
            return StringReplaceGlobalAtomRegExpWithString_SeqTwoByteString(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                TrustedCast_AtomRegExpData_6b83(regexp_data, SourceLocation::CurrentIfDebug()),
            );
        }
    }
    let mut runner = rt::room!(GlobalExecRunner);
    GlobalExecRunner::ctor(
        &raw mut runner,
        direct_handle_RegExpData(regexp_data.op_deref(), isolate),
        subject,
        isolate,
    );
    let _runner = rt::guard(&raw mut runner);
    if GlobalExecRunner::HasException(&raw const runner) {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    let mut current_match = GlobalExecRunner::FetchNext(&raw mut runner);
    if current_match.is_null() {
        if GlobalExecRunner::HasException(&raw const runner) {
            return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
            );
        }
        return Tagged_Union_ExceptionHole_String_::new_String_(subject.op_deref());
    }
    let mut start = *current_match.add(0);
    let mut end = *current_match.add(1);
    let capture_count = RegExpData::capture_count(regexp_data.op_arrow().op_arrow().op_arrow());
    let subject_length = String_::length(subject.op_arrow().op_arrow().op_arrow()) as i32;
    let new_length: i32 = subject_length.wrapping_sub(end.wrapping_sub(start));
    if new_length == 0 {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_InternalizedString(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
        );
    }
    let mut answer = DirectHandle_SeqOneByteString::new();
    if SeqOneByteString::kHasOneByteEncoding {
        answer = DirectHandle_SeqOneByteString::new_SeqOneByteString(Cast_SeqOneByteString_73cd(
            FactoryBase_Factory::NewRawOneByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                new_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
    } else {
        answer = DirectHandle_SeqOneByteString::new_SeqOneByteString(Cast_SeqOneByteString_3ec4(
            FactoryBase_Factory::NewRawTwoByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                new_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
    }
    let mut prev: i32 = 0;
    let mut position: i32 = 0;
    loop {
        start = *current_match.add(0);
        end = *current_match.add(1);
        if prev < start {
            // Add substring subject[prev;start] to answer string.
            let no_gc = DisallowGarbageCollection::new();
            String_::WriteToFlat_u8(
                subject.op_deref(),
                SeqOneByteString::GetChars(answer.op_arrow().op_arrow().op_arrow(), no_gc).offset(position as isize),
                prev as u32,
                start.wrapping_sub(prev) as u32,
            );
            position = position.wrapping_add(start.wrapping_sub(prev));
        }
        prev = end;
        current_match = GlobalExecRunner::FetchNext(&raw mut runner);
        if current_match.is_null() {
            break;
        }
    }
    if GlobalExecRunner::HasException(&raw const runner) {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    RegExp::SetLastMatchInfo(
        isolate,
        last_match_info,
        subject,
        capture_count,
        GlobalExecRunner::LastSuccessfulMatch(&raw const runner),
    );
    if prev < subject_length {
        // Add substring subject[prev;length] to answer string.
        let no_gc = DisallowGarbageCollection::new();
        String_::WriteToFlat_u8(
            subject.op_deref(),
            SeqOneByteString::GetChars(answer.op_arrow().op_arrow().op_arrow(), no_gc).offset(position as isize),
            prev as u32,
            subject_length.wrapping_sub(prev) as u32,
        );
        position = position.wrapping_add(subject_length.wrapping_sub(prev));
    }
    Tagged_Union_ExceptionHole_String_::new_String_(
        SeqString::Truncate(
            isolate,
            Handle_SeqString::new_SeqOneByteString(indirect_handle_SeqOneByteString(answer, isolate)),
            position as u32,
        )
        .op_deref(),
    )
}

pub unsafe fn StringReplaceGlobalRegExpWithEmptyString_SeqTwoByteString(
    isolate: *mut Isolate,
    subject: DirectHandle_String_,
    regexp: DirectHandle_JSRegExp,
    regexp_data: DirectHandle_RegExpData,
    last_match_info: DirectHandle_RegExpMatchInfo,
) -> Tagged_Union_ExceptionHole_String_ {
    // Shortcut for simple non-regexp global replacements.
    if RegExpData::type_tag(regexp_data.op_arrow().op_arrow().op_arrow()) == reg_exp_data_type::ATOM {
        let empty_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        if String_::IsOneByteRepresentation(subject.op_arrow().op_arrow().op_arrow()) {
            return StringReplaceGlobalAtomRegExpWithString_SeqOneByteString(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                TrustedCast_AtomRegExpData_6b83(regexp_data, SourceLocation::CurrentIfDebug()),
            );
        } else {
            return StringReplaceGlobalAtomRegExpWithString_SeqTwoByteString(
                isolate,
                subject,
                regexp,
                empty_string,
                last_match_info,
                TrustedCast_AtomRegExpData_6b83(regexp_data, SourceLocation::CurrentIfDebug()),
            );
        }
    }
    let mut runner = rt::room!(GlobalExecRunner);
    GlobalExecRunner::ctor(
        &raw mut runner,
        direct_handle_RegExpData(regexp_data.op_deref(), isolate),
        subject,
        isolate,
    );
    let _runner = rt::guard(&raw mut runner);
    if GlobalExecRunner::HasException(&raw const runner) {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    let mut current_match = GlobalExecRunner::FetchNext(&raw mut runner);
    if current_match.is_null() {
        if GlobalExecRunner::HasException(&raw const runner) {
            return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
            );
        }
        return Tagged_Union_ExceptionHole_String_::new_String_(subject.op_deref());
    }
    let mut start = *current_match.add(0);
    let mut end = *current_match.add(1);
    let capture_count = RegExpData::capture_count(regexp_data.op_arrow().op_arrow().op_arrow());
    let subject_length = String_::length(subject.op_arrow().op_arrow().op_arrow()) as i32;
    let new_length: i32 = subject_length.wrapping_sub(end.wrapping_sub(start));
    if new_length == 0 {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_InternalizedString(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
        );
    }
    let mut answer = DirectHandle_SeqTwoByteString::new();
    if SeqTwoByteString::kHasOneByteEncoding {
        answer = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(Cast_SeqTwoByteString_cd3a(
            FactoryBase_Factory::NewRawOneByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                new_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
    } else {
        answer = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(Cast_SeqTwoByteString_a3f8(
            FactoryBase_Factory::NewRawTwoByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                new_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
    }
    let mut prev: i32 = 0;
    let mut position: i32 = 0;
    loop {
        start = *current_match.add(0);
        end = *current_match.add(1);
        if prev < start {
            // Add substring subject[prev;start] to answer string.
            let no_gc = DisallowGarbageCollection::new();
            String_::WriteToFlat_u16(
                subject.op_deref(),
                SeqTwoByteString::GetChars(answer.op_arrow().op_arrow().op_arrow(), no_gc).offset(position as isize),
                prev as u32,
                start.wrapping_sub(prev) as u32,
            );
            position = position.wrapping_add(start.wrapping_sub(prev));
        }
        prev = end;
        current_match = GlobalExecRunner::FetchNext(&raw mut runner);
        if current_match.is_null() {
            break;
        }
    }
    if GlobalExecRunner::HasException(&raw const runner) {
        return Tagged_Union_ExceptionHole_String_::new_ReadOnly_ExceptionHole(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception(),
        );
    }
    RegExp::SetLastMatchInfo(
        isolate,
        last_match_info,
        subject,
        capture_count,
        GlobalExecRunner::LastSuccessfulMatch(&raw const runner),
    );
    if prev < subject_length {
        // Add substring subject[prev;length] to answer string.
        let no_gc = DisallowGarbageCollection::new();
        String_::WriteToFlat_u16(
            subject.op_deref(),
            SeqTwoByteString::GetChars(answer.op_arrow().op_arrow().op_arrow(), no_gc).offset(position as isize),
            prev as u32,
            subject_length.wrapping_sub(prev) as u32,
        );
        position = position.wrapping_add(subject_length.wrapping_sub(prev));
    }
    Tagged_Union_ExceptionHole_String_::new_String_(
        SeqString::Truncate(
            isolate,
            Handle_SeqString::new_SeqTwoByteString(indirect_handle_SeqTwoByteString(answer, isolate)),
            position as u32,
        )
        .op_deref(),
    )
}

pub unsafe fn Runtime_StringSplit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringSplit(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringSplit(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut subject = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let mut pattern = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let limit = NumberToUint32(RuntimeArguments::op_index(&raw const args, 2));
    let first_index = NumberToInt32(RuntimeArguments::op_index(&raw const args, 3));
    let _cmp = CmpLTImpl_i32_u32(0, limit);
    rt::check!(_cmp, V8_Fatal, c"0 < limit");
    let subject_length = String_::length(subject.op_arrow().op_arrow().op_arrow()) as i32;
    let pattern_length = String_::length(pattern.op_arrow().op_arrow().op_arrow()) as i32;
    let _cmp = CmpLTImpl_i32_i32(0, pattern_length);
    rt::check!(_cmp, V8_Fatal, c"0 < pattern_length");
    if limit == 0xFFFFFFFF {
        let mut last_match_cache_unused = Tagged_FixedArray::new();
        let cached_answer = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            ResultsCache::Lookup(
                Isolate::heap(isolate),
                subject.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(pattern.op_deref().base.base),
                &raw mut last_match_cache_unused,
                ResultsCache::STRING_SPLIT_SUBSTRINGS,
            ),
            isolate,
        );
        if cached_answer.op_deref().base.op_ne_1_usize(Smi::zero().base) {
            // The cache FixedArray is a COW-array and can therefore be reused.
            let result = DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
                Isolate::factory(isolate),
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(
                    Cast_FixedArray_Object_DirectHandle(cached_answer, SourceLocation::CurrentIfDebug()),
                ),
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
            return Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base);
        }
    }
    subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
    pattern = String_::Flatten_String__DirectHandle(isolate, pattern, allocation_type::kYoung);
    let indices = GetRewoundRegexpIndicesList(isolate);
    FindStringIndicesDispatch(isolate, subject.op_deref(), pattern.op_deref(), indices, limit, first_index);
    if (vector_i32::size(indices) as u32) < limit {
        vector_i32::__Cr_push_back_i32_ref_d2721(indices, &raw const subject_length);
    }
    // Create JSArray of substrings separated by separator.
    let part_count = vector_i32::size(indices) as i32;
    let result = DirectHandle_JSArray::new_JSArray(Factory::NewJSArray_ElementsKind(
        Isolate::factory(isolate),
        PACKED_ELEMENTS,
        part_count as u32,
        part_count as u32,
        array_storage_allocation_mode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
        allocation_type::kYoung,
    ));
    let elements = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
        Cast_FixedArray_FixedArrayBase_Tagged(
            JSObject::elements(result.op_arrow().op_arrow().op_arrow() as *const JSObject),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if part_count == 1 && *vector_i32::at(indices, 0) == subject_length {
        TaggedArrayBase_FixedArray_Object::set(
            elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(subject.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    } else {
        let mut part_start: i32 = 0;
        let for_with_handle_isolate = isolate;
        let mut i: i32 = 0;
        let mut should_exit: bool = i >= part_count;
        let mut for_with_handle_limit: i32 = i.wrapping_add(1024);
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
                    let part_end = *vector_i32::at(indices, i as usize);
                    let substring = DirectHandle_String_::new_String_(Factory::NewProperSubString(
                        Isolate::factory(isolate),
                        subject,
                        part_start as u32,
                        part_end as u32,
                    ));
                    TaggedArrayBase_FixedArray_Object::set(
                        elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i as u32,
                        Tagged_Object::new_TaggedImpl_1_usize(substring.op_deref().base.base),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                    part_start = part_end.wrapping_add(pattern_length);
                    i = i.wrapping_add(1);
                }
            }
            for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
        }
    }
    if limit == 0xFFFFFFFF {
        if JSObject::HasObjectElements(result.op_arrow().op_arrow().op_arrow() as *const JSObject) {
            ResultsCache::Enter(
                isolate,
                subject,
                DirectHandle_Object::new_String__DirectHandle_String_(pattern),
                elements,
                DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                ResultsCache::STRING_SPLIT_SUBSTRINGS,
            );
        }
    }
    TruncateRegexpIndicesList(isolate);
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub unsafe fn RegExpExec(
    isolate: *mut Isolate,
    regexp_data: DirectHandle_RegExpData,
    subject: DirectHandle_String_,
    index: i32,
    result_offsets_vector: *mut i32,
    result_offsets_vector_length: u32,
) -> optional_i32 {
    let _cmp = CmpLEImpl_i32_i32(0, index);
    rt::check!(_cmp, V8_Fatal, c"0 <= index");
    let _cmp = CmpGEImpl_u32_i32(String_::length(subject.op_arrow().op_arrow().op_arrow()), index);
    rt::check!(_cmp, V8_Fatal, c"subject->length() >= index");
    StatsCounter::Increment(Counters::regexp_entry_runtime(Isolate::counters(isolate)), 1);
    RegExp::Exec(isolate, regexp_data, subject, index, result_offsets_vector, result_offsets_vector_length)
}

pub unsafe fn ExperimentalOneshotExec(
    isolate: *mut Isolate,
    regexp_data: DirectHandle_RegExpData,
    subject: DirectHandle_String_,
    index: i32,
    result_offsets_vector: *mut i32,
    result_offsets_vector_length: u32,
) -> optional_i32 {
    let _cmp = CmpGEImpl_u32_i32(
        result_offsets_vector_length,
        JSRegExp::RegistersForCaptureCount(RegExpData::capture_count(regexp_data.op_arrow().op_arrow().op_arrow())),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"result_offsets_vector_length >= JSRegExp::RegistersForCaptureCount(regexp_data->capture_count())"
    );
    let _cmp = CmpLEImpl_i32_i32(0, index);
    rt::check!(_cmp, V8_Fatal, c"0 <= index");
    let _cmp = CmpGEImpl_u32_i32(String_::length(subject.op_arrow().op_arrow().op_arrow()), index);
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegExpExec(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpExec(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp_data = DirectHandle_RegExpData::new_RegExpData(SbxCast_RegExpData_TrustedObject_Handle(
        TrustedCast_TrustedObject_Object_Handle(
            RuntimeArguments::at_Object(&raw const args, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    let subject = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let mut index: i32 = 0;
    rt::check!(
        Object::ToInt32(RuntimeArguments::op_index(&raw const args, 2), &raw mut index),
        V8_Fatal,
        c"Object::ToInt32(args[2], &index)"
    );
    let mut result_offsets_vector_length: u32 = 0;
    rt::check!(
        Object::ToUint32(RuntimeArguments::op_index(&raw const args, 3), &raw mut result_offsets_vector_length),
        V8_Fatal,
        c"Object::ToUint32(args[3], &result_offsets_vector_length)"
    );
    // This untagged arg must be passed as an implicit arg.
    let result_offsets_vector = IsolateData::regexp_exec_vector_argument(Isolate::isolate_data(isolate)) as *mut i32;
    let mut result =
        RegExpExec(isolate, regexp_data, subject, index, result_offsets_vector, result_offsets_vector_length);
    if !result.__Cr_to_bool_const_7d003() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(*optional_i32::value(&raw mut result)).base)
}

pub unsafe fn Runtime_RegExpGrowRegExpMatchInfo(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegExpGrowRegExpMatchInfo(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpGrowRegExpMatchInfo(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let match_info =
        DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(RuntimeArguments::at_RegExpMatchInfo(&raw const args, 0));
    let mut register_count: i32 = 0;
    rt::check!(
        Object::ToInt32(RuntimeArguments::op_index(&raw const args, 1), &raw mut register_count),
        V8_Fatal,
        c"Object::ToInt32(args[1], &register_count)"
    );
    let result =
        RegExpMatchInfo::ReserveCaptures(isolate, match_info, JSRegExp::CaptureCountForRegisters(register_count));
    if result.op_deref().base.base.op_ne_1_usize(match_info.op_deref().base.base) {
        Context::set_regexp_last_match_info(
            Isolate::native_context(isolate).op_arrow().op_arrow() as *mut Context,
            result.op_deref(),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub unsafe fn Runtime_RegExpExperimentalOneshotExec(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegExpExperimentalOneshotExec(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpExperimentalOneshotExec(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp_data = DirectHandle_RegExpData::new_RegExpData(SbxCast_RegExpData_TrustedObject_Handle(
        TrustedCast_TrustedObject_Object_Handle(
            RuntimeArguments::at_Object(&raw const args, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    let subject = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let mut index: i32 = 0;
    rt::check!(
        Object::ToInt32(RuntimeArguments::op_index(&raw const args, 2), &raw mut index),
        V8_Fatal,
        c"Object::ToInt32(args[2], &index)"
    );
    let mut result_offsets_vector_length: u32 = 0;
    rt::check!(
        Object::ToUint32(RuntimeArguments::op_index(&raw const args, 3), &raw mut result_offsets_vector_length),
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
    if !result.__Cr_to_bool_const_7d003() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(*optional_i32::value(&raw mut result)).base)
}

pub unsafe fn Runtime_RegExpBuildIndices(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegExpBuildIndices(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpBuildIndices(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp = DirectHandle_JSRegExp::new_JSRegExp(RuntimeArguments::at_JSRegExp(&raw const args, 0));
    let match_info =
        DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(RuntimeArguments::at_RegExpMatchInfo(&raw const args, 1));
    Tagged_Object::new_TaggedImpl_1_usize(
        JSRegExpResultIndices::BuildIndices(
            isolate,
            match_info,
            direct_handle_RegExpData(
                JSRegExp::data(regexp.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
                isolate,
            ),
        )
        .op_deref()
        .base
        .base,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchInfoBackedMatch_vtable {
    pub GetMatch: unsafe fn(*mut MatchInfoBackedMatch) -> DirectHandle_String_,
    pub GetPrefix: unsafe fn(*mut MatchInfoBackedMatch) -> DirectHandle_String_,
    pub GetSuffix: unsafe fn(*mut MatchInfoBackedMatch) -> DirectHandle_String_,
    pub CaptureCount: unsafe fn(*mut MatchInfoBackedMatch) -> i32,
    pub HasNamedCaptures: unsafe fn(*mut MatchInfoBackedMatch) -> bool,
    pub GetCapture: unsafe fn(*mut MatchInfoBackedMatch, i32, *mut bool) -> MaybeDirectHandle_String_,
    pub GetNamedCapture:
        unsafe fn(*mut MatchInfoBackedMatch, usize, *mut String__Match_CaptureState) -> MaybeDirectHandle_String_,
    pub destroy: unsafe fn(*mut MatchInfoBackedMatch),
    pub delete: unsafe fn(*mut MatchInfoBackedMatch),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchInfoBackedMatch {
    pub base: String__Match,
    pub isolate_: *mut Isolate,
    pub subject_: DirectHandle_String_,
    pub match_info_: DirectHandle_RegExpMatchInfo,
    pub has_named_captures_: bool,
    pub capture_name_map_: DirectHandle_TrustedFixedArray,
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
        regexp: DirectHandle_JSRegExp,
        regexp_data: DirectHandle_RegExpData,
        subject: DirectHandle_String_,
        match_info: DirectHandle_RegExpMatchInfo,
    ) -> Self {
        let mut this = Self {
            base: String__Match::new(),
            isolate_: isolate,
            subject_: DirectHandle_String_::new(),
            match_info_: match_info,
            has_named_captures_: false,
            capture_name_map_: DirectHandle_TrustedFixedArray::new(),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const MatchInfoBackedMatch_VTABLE.0.0.slots as *const rt::Table;
        this.subject_ = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
        if RegExpData::TypeSupportsCaptures(RegExpData::type_tag(regexp_data.op_arrow().op_arrow().op_arrow())) {
            let re_data = TrustedCast_IrRegExpData_2832(regexp_data, SourceLocation::CurrentIfDebug());
            this.has_named_captures_ = IrRegExpData::has_capture_name_map(re_data.op_arrow().op_arrow().op_arrow());
            if this.has_named_captures_ {
                this.capture_name_map_ = direct_handle_TrustedFixedArray(
                    IrRegExpData::capture_name_map(re_data.op_arrow().op_arrow().op_arrow()),
                    isolate,
                );
            }
        } else {
            this.has_named_captures_ = false;
        }
        this
    }

    #[inline]
    pub unsafe fn GetMatch(this: *mut Self) -> DirectHandle_String_ {
        DirectHandle_String_::new_String_(Utils::GenericCaptureGetter(
            (*this).isolate_,
            (*this).match_info_,
            0,
            std::ptr::null_mut::<bool>(),
        ))
    }

    #[inline]
    pub unsafe fn GetPrefix(this: *mut Self) -> DirectHandle_String_ {
        let match_start = RegExpMatchInfo::capture((*this).match_info_.op_arrow().op_arrow().op_arrow(), 0);
        Factory::NewSubString_String__DirectHandle(
            Isolate::factory((*this).isolate_),
            (*this).subject_,
            0,
            match_start as u32,
        )
    }

    #[inline]
    pub unsafe fn GetSuffix(this: *mut Self) -> DirectHandle_String_ {
        let match_end = RegExpMatchInfo::capture((*this).match_info_.op_arrow().op_arrow().op_arrow(), 1);
        Factory::NewSubString_String__DirectHandle(
            Isolate::factory((*this).isolate_),
            (*this).subject_,
            match_end as u32,
            String_::length((*this).subject_.op_arrow().op_arrow().op_arrow()),
        )
    }

    #[inline]
    pub unsafe fn HasNamedCaptures(this: *mut Self) -> bool { (*this).has_named_captures_ }

    #[inline]
    pub unsafe fn CaptureCount(this: *mut Self) -> i32 {
        RegExpMatchInfo::number_of_capture_registers((*this).match_info_.op_arrow().op_arrow().op_arrow()) / 2
    }

    #[inline]
    pub unsafe fn GetCapture(this: *mut Self, i: i32, capture_exists: *mut bool) -> MaybeDirectHandle_String_ {
        let capture_obj = DirectHandle_Object::new_String_(Utils::GenericCaptureGetter(
            (*this).isolate_,
            (*this).match_info_,
            i,
            capture_exists,
        ));
        if *capture_exists {
            Object::ToString_Object_DirectHandle((*this).isolate_, capture_obj)
        } else {
            MaybeDirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
                (*this).isolate_,
            )
                as *mut FactoryBase_Factory))
        }
    }

    #[inline]
    pub unsafe fn GetNamedCapture(
        this: *mut Self,
        name: DirectHandle_String_,
        state: *mut String__Match_CaptureState,
    ) -> MaybeDirectHandle_String_ {
        let mut capture_index: i32 = 0;
        let mut capture_name_map_index: i32 = 0;
        loop {
            capture_index =
                local_LookupNamedCapture_Lambda_enable_if_1_Lambda_Tagged_TrustedFixedArray_i32_ptr_59_e6d08(
                    MatchInfoBackedMatch_GetNamedCapture_Lambda { name },
                    (*this).capture_name_map_.op_deref(),
                    &raw mut capture_name_map_index,
                );
            if capture_index == -1 {
                *state = String__Match::UNMATCHED;
                return MaybeDirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                ));
            }
            if Utils::IsMatchedCapture((*this).match_info_.op_deref(), capture_index) {
                let mut capture_value = DirectHandle_String_::new();
                if !Object::ToString_String__Handle(
                    (*this).isolate_,
                    Utils::GenericCaptureGetter(
                        (*this).isolate_,
                        (*this).match_info_,
                        capture_index,
                        std::ptr::null_mut::<bool>(),
                    ),
                )
                .To_String__DirectHandle_String__ptr(&raw mut capture_value)
                {
                    return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
                }
                *state = String__Match::MATCHED;
                return MaybeDirectHandle_String_::new_String__DirectHandle_String_(capture_value);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchInfoBackedMatch_GetNamedCapture_Lambda {
    pub name: DirectHandle_String_,
}

impl MatchInfoBackedMatch_GetNamedCapture_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, capture_name: Tagged_String_) -> bool {
        String_::Equals(capture_name.op_arrow(), (*this).name.op_deref())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorBackedMatch_vtable {
    pub GetMatch: unsafe fn(*mut VectorBackedMatch) -> DirectHandle_String_,
    pub GetPrefix: unsafe fn(*mut VectorBackedMatch) -> DirectHandle_String_,
    pub GetSuffix: unsafe fn(*mut VectorBackedMatch) -> DirectHandle_String_,
    pub CaptureCount: unsafe fn(*mut VectorBackedMatch) -> i32,
    pub HasNamedCaptures: unsafe fn(*mut VectorBackedMatch) -> bool,
    pub GetCapture: unsafe fn(*mut VectorBackedMatch, i32, *mut bool) -> MaybeDirectHandle_String_,
    pub GetNamedCapture:
        unsafe fn(*mut VectorBackedMatch, usize, *mut String__Match_CaptureState) -> MaybeDirectHandle_String_,
    pub destroy: unsafe fn(*mut VectorBackedMatch),
    pub delete: unsafe fn(*mut VectorBackedMatch),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorBackedMatch {
    pub base: String__Match,
    pub isolate_: *mut Isolate,
    pub subject_: DirectHandle_String_,
    pub match_: DirectHandle_String_,
    pub match_position_: u32,
    pub captures_: Vector_DirectHandle_Object,
    pub has_named_captures_: bool,
    pub groups_obj_: DirectHandle_JSReceiver,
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
        subject: DirectHandle_String_,
        match_: DirectHandle_String_,
        match_position: u32,
        captures: Vector_DirectHandle_Object,
        groups_obj: DirectHandle_Object,
    ) {
        *(this as *mut String__Match) = String__Match::new();
        *(this as *mut *const rt::Table) = &raw const VectorBackedMatch_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).subject_ = DirectHandle_String_::new();
        (*this).match_ = match_;
        (*this).match_position_ = match_position;
        (*this).captures_ = captures;
        (*this).groups_obj_ = DirectHandle_JSReceiver::new();
        (*this).subject_ = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
        (*this).has_named_captures_ = !IsUndefined(groups_obj.op_deref());
        if (*this).has_named_captures_ {
            (*this).groups_obj_ = Cast_JSReceiver_Object_DirectHandle(groups_obj, SourceLocation::CurrentIfDebug());
        }
    }

    #[inline]
    pub unsafe fn GetMatch(this: *mut Self) -> DirectHandle_String_ { (*this).match_ }

    #[inline]
    pub unsafe fn GetPrefix(this: *mut Self) -> DirectHandle_String_ {
        // match_position_ and match_ are user-controlled, hence we manually clamp
        // the index here.
        let end: u32 = String_::length((*this).subject_.op_arrow().op_arrow().op_arrow()).min((*this).match_position_);
        Factory::NewSubString_String__DirectHandle(Isolate::factory((*this).isolate_), (*this).subject_, 0, end)
    }

    #[inline]
    pub unsafe fn GetSuffix(this: *mut Self) -> DirectHandle_String_ {
        // match_position_ and match_ are user-controlled, hence we manually clamp
        // the index here.
        let start: u32 = String_::length((*this).subject_.op_arrow().op_arrow().op_arrow()).min(
            (*this).match_position_.wrapping_add(String_::length((*this).match_.op_arrow().op_arrow().op_arrow())),
        );
        Factory::NewSubString_String__DirectHandle(
            Isolate::factory((*this).isolate_),
            (*this).subject_,
            start,
            String_::length((*this).subject_.op_arrow().op_arrow().op_arrow()),
        )
    }

    #[inline]
    pub unsafe fn HasNamedCaptures(this: *mut Self) -> bool { (*this).has_named_captures_ }

    #[inline]
    pub unsafe fn CaptureCount(this: *mut Self) -> i32 { (*this).captures_.length() }

    #[inline]
    pub unsafe fn GetCapture(this: *mut Self, i: i32, capture_exists: *mut bool) -> MaybeDirectHandle_String_ {
        let capture_obj = *(*this).captures_.op_index(i as usize);
        if IsUndefined(capture_obj.op_deref()) {
            *capture_exists = false;
            return MaybeDirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            ));
        }
        *capture_exists = true;
        Object::ToString_Object_DirectHandle((*this).isolate_, capture_obj)
    }

    #[inline]
    pub unsafe fn GetNamedCapture(
        this: *mut Self,
        name: DirectHandle_String_,
        state: *mut String__Match_CaptureState,
    ) -> MaybeDirectHandle_String_ {
        // Strings representing integer indices are not valid identifiers (and
        // therefore not valid capture names).
        let mut unused: usize = 0;
        if String_::AsIntegerIndex(name.op_arrow().op_arrow().op_arrow(), &raw mut unused) {
            *state = String__Match::UNMATCHED;
            return MaybeDirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            ));
        }
        let mut capture_obj = DirectHandle_Object::new();
        if !Object::GetProperty_Isolate_ptr(
            (*this).isolate_,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver((*this).groups_obj_),
            DirectHandle_Name::new_String__DirectHandle_String_(name),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut capture_obj)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        if IsUndefined(capture_obj.op_deref()) {
            *state = String__Match::UNMATCHED;
            MaybeDirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
                (*this).isolate_,
            )
                as *mut FactoryBase_Factory))
        } else {
            *state = String__Match::MATCHED;
            Object::ToString_Object_DirectHandle((*this).isolate_, capture_obj)
        }
    }
}

// Create the groups object (see also the RegExp result creation in
// RegExpBuiltinsAssembler::ConstructNewResultFromMatchInfo).
// TODO(42203211): We cannot simply pass a std::function here, as the closure
// may contain direct handles and they cannot be stored off-stack.
pub unsafe fn local_ConstructNamedCaptureGroupsObject_Lambda_void_Isolate_ptr_DirectHandle_TrustedFixedArray_Lamb_506fb(
    isolate: *mut Isolate,
    capture_map: DirectHandle_TrustedFixedArray,
    f_get_capture: *const SearchRegExpMultiple_1_Lambda,
) -> DirectHandle_JSObject {
    let groups = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(Isolate::factory(isolate)));
    let named_capture_count: u32 = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
        &raw const (*capture_map.op_arrow().op_arrow().op_arrow()).base.base,
    )) >> 1;
    for i in 0..named_capture_count {
        let name_ix: u32 = i.wrapping_mul(2);
        let index_ix: u32 = i.wrapping_mul(2).wrapping_add(1);
        let capture_name = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Cast_String__Object_Tagged(
                TaggedArrayBase_bb52::get(
                    capture_map.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                    name_ix,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let capture_ix = Smi::ToInt(TaggedArrayBase_bb52::get(
            capture_map.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
            index_ix,
        ));
        let capture_value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            SearchRegExpMultiple_1_Lambda::call(f_get_capture, capture_ix),
            isolate,
        );
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(groups),
            DirectHandle_Name::new_String__DirectHandle_String_(capture_name),
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(groups),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        if LookupIterator::IsFound(&raw const it) {
            if !IsUndefined(capture_value.op_deref()) {
                rt::check!(
                    Maybe_bool::ToChecked(&Object::SetDataProperty(&raw mut it, capture_value)),
                    V8_Fatal,
                    c"Object::SetDataProperty(&it, capture_value).ToChecked()"
                );
            }
        } else {
            rt::check!(Object::AddDataProperty(&raw mut it, capture_value, NONE, Just_ShouldThrow_148(kThrowOnError), store_origin::kNamed, enforce_define_semantics::kSet).IsJust(), V8_Fatal, c"Object::AddDataProperty(&it, capture_value, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
        }
    }
    groups
}

pub unsafe fn local_ConstructNamedCaptureGroupsObject_Lambda_void_Isolate_ptr_DirectHandle_TrustedFixedArray_Lamb_15f8b(
    isolate: *mut Isolate,
    capture_map: DirectHandle_TrustedFixedArray,
    f_get_capture: *const __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction_Lambda,
) -> DirectHandle_JSObject {
    let groups = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(Isolate::factory(isolate)));
    let named_capture_count: u32 = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
        &raw const (*capture_map.op_arrow().op_arrow().op_arrow()).base.base,
    )) >> 1;
    for i in 0..named_capture_count {
        let name_ix: u32 = i.wrapping_mul(2);
        let index_ix: u32 = i.wrapping_mul(2).wrapping_add(1);
        let capture_name = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Cast_String__Object_Tagged(
                TaggedArrayBase_bb52::get(
                    capture_map.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                    name_ix,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let capture_ix = Smi::ToInt(TaggedArrayBase_bb52::get(
            capture_map.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
            index_ix,
        ));
        let capture_value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction_Lambda::call(f_get_capture, capture_ix),
            isolate,
        );
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(groups),
            DirectHandle_Name::new_String__DirectHandle_String_(capture_name),
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(groups),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        if LookupIterator::IsFound(&raw const it) {
            if !IsUndefined(capture_value.op_deref()) {
                rt::check!(
                    Maybe_bool::ToChecked(&Object::SetDataProperty(&raw mut it, capture_value)),
                    V8_Fatal,
                    c"Object::SetDataProperty(&it, capture_value).ToChecked()"
                );
            }
        } else {
            rt::check!(Object::AddDataProperty(&raw mut it, capture_value, NONE, Just_ShouldThrow_148(kThrowOnError), store_origin::kNamed, enforce_define_semantics::kSet).IsJust(), V8_Fatal, c"Object::AddDataProperty(&it, capture_value, NONE, Just(ShouldThrow::kThrowOnError), StoreOrigin::kNamed) .IsJust()");
        }
    }
    groups
}

// Returns a copy of {matches} that shares nothing mutable with it: the array
// itself, and with named captures also the per-match argument arrays and the
// groups objects they hold.
//
// Callers must use this on both sides of the results cache: a replace callback
// can retain and mutate the groups object it is given, and the cache stores
// entries by reference. Copying on entry keeps the cached arrays unreachable
// from any callback, which is what lets the exit side be a plain clone.
pub unsafe fn CopyMatches(
    isolate: *mut Isolate,
    matches: DirectHandle_FixedArray,
    has_named_captures: bool,
    capture_count: i32,
) -> DirectHandle_FixedArray {
    let copy = DirectHandle_FixedArray::new_FixedArray(Factory::CopyFixedArrayWithMap(
        Isolate::factory(isolate),
        matches,
        DirectHandle_Map::new_Map(FactoryBase_Factory::fixed_array_map(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        allocation_type::kYoung,
    ));
    if !has_named_captures {
        return copy;
    }
    let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*copy.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    for i in 0..length {
        // Subject slices are encoded as smis; only matches carry captures.
        if !IsJSArray(TaggedArrayBase_FixedArray_Object::get(
            copy.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i,
        )) {
            continue;
        }
        let elements = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Cast_FixedArray_FixedArrayBase_Tagged(
                JSObject::elements(
                    Cast_JSArray_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::get(
                            copy.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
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
        let new_elements = DirectHandle_FixedArray::new_FixedArray(Factory::CopyFixedArrayWithMap(
            Isolate::factory(isolate),
            elements,
            DirectHandle_Map::new_Map(FactoryBase_Factory::fixed_array_map(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            allocation_type::kYoung,
        ));
        let groups_index: u32 = (*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*new_elements.op_arrow().op_arrow().op_arrow()).base.base,
        )))
        .wrapping_sub(1);
        let groups = DirectHandle_JSObject::new_Tagged_JSObject(
            Cast_JSObject_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    new_elements.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    groups_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let groups_copy = DirectHandle_JSObject::new_JSObject(Factory::CopyJSObject(Isolate::factory(isolate), groups));
        TaggedArrayBase_FixedArray_Object::set(
            new_elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            groups_index,
            Tagged_Object::new_TaggedImpl_1_usize(groups_copy.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        let new_match = DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(new_elements),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        TaggedArrayBase_FixedArray_Object::set(
            copy.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i,
            Tagged_Object::new_TaggedImpl_1_usize(new_match.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
    copy
}

// Returns whether the argument arrays in the cached {matches} were created in
// {native_context}.
pub unsafe fn CachedMatchesBelongTo(matches: Tagged_FixedArray, native_context: Tagged_NativeContext) -> bool {
    let length =
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(&raw const (*matches.op_arrow()).base.base));
    for i in 0..length {
        let match_ =
            TaggedArrayBase_FixedArray_Object::get(matches.op_arrow() as *const TaggedArrayBase_FixedArray_Object, i);
        if !IsJSArray(match_) {
            continue;
        }
        return op_eq_f679(
            &JSReceiver::GetCreationContext(
                &raw const (*Cast_JSArray_Object_Tagged(match_, SourceLocation::CurrentIfDebug()).op_arrow()).base.base,
            ),
            &raw const native_context,
        );
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

// Only called from Runtime_RegExpExecMultiple so it doesn't need to maintain
// separate last match info.  See comment on that function.
pub unsafe fn SearchRegExpMultiple_0(
    isolate: *mut Isolate,
    subject: DirectHandle_String_,
    regexp: DirectHandle_JSRegExp,
    regexp_data: DirectHandle_RegExpData,
    last_match_array: DirectHandle_RegExpMatchInfo,
) -> Tagged_e1bc {
    // Force tier up to native code for global replaces. The global replace is
    // implemented differently for native code and bytecode execution, where the
    // native code expects an array to store all the matches, and the bytecode
    // matches one at a time, so it's easier to tier-up to native code from the
    // start.
    if (*v8_flags.p()).regexp_tier_up.to_bool()
        && RegExpData::type_tag(regexp_data.op_arrow().op_arrow().op_arrow()) == reg_exp_data_type::IRREGEXP
    {
        IrRegExpData::MarkTierUpForNextExec(
            TrustedCast_IrRegExpData_2832(regexp_data, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        );
        if FlagValues::trace_regexp_tier_up.to_bool() {
            PrintF(
                c"Forcing tier-up of JSRegExp object %p in SearchRegExpMultiple\n".as_ptr(),
                rt::va!(HeapObject::ptr(&raw const (*regexp.op_arrow().op_arrow().op_arrow()).base.base.base)
                    as *mut rt::c_void),
            );
        }
    }
    let capture_count = RegExpData::capture_count(regexp_data.op_arrow().op_arrow().op_arrow());
    let subject_length = String_::length(subject.op_arrow().op_arrow().op_arrow()) as i32;
    // has_capture can only be true for IrRegExp.
    let re_data = DirectHandle_IrRegExpData::new();
    let has_named_captures: bool = false;
    if subject_length > SearchRegExpMultiple_0_kMinLengthToCache {
        let mut last_match_cache = Tagged_FixedArray::new();
        let cached_answer = ResultsCache::Lookup(
            Isolate::heap(isolate),
            subject.op_deref(),
            Tagged_Object::new_TaggedImpl_1_usize(
                RegExpData::wrapper(regexp_data.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            &raw mut last_match_cache,
            ResultsCache::REGEXP_MULTIPLE_INDICES,
        );
        if IsFixedArray(cached_answer) {
            let cached_answer_array = Cast_FixedArray_Object_Tagged(cached_answer, SourceLocation::CurrentIfDebug());
            // An entry from another native context is a miss.
            {
                let capture_registers = JSRegExp::RegistersForCaptureCount(capture_count);
                let mut last_match = unique_ptr_i32_array::new_i32_ptr_e3b5(rt::operator_new(rt::array_size::<i32>(
                    capture_registers as usize,
                    0,
                )) as *mut i32);
                let _last_match = rt::guard(&raw mut last_match);
                let raw_last_match: *mut i32 = last_match.get();
                for i in 0..capture_registers {
                    *raw_last_match.offset(i as isize) = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                        last_match_cache.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i as u32,
                    ));
                }
                let cached_fixed_array =
                    DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(cached_answer_array, isolate);
                // The cache FixedArray is a COW-array and we need to return a copy.
                let copied_fixed_array = CopyMatches(isolate, cached_fixed_array, has_named_captures, capture_count);
                RegExp::SetLastMatchInfo(isolate, last_match_array, subject, capture_count, raw_last_match);
                return Tagged_e1bc::new_FixedArray(copied_fixed_array.op_deref());
            }
        }
    }
    let mut runner = rt::room!(GlobalExecRunner);
    GlobalExecRunner::ctor(
        &raw mut runner,
        direct_handle_RegExpData(regexp_data.op_deref(), isolate),
        subject,
        isolate,
    );
    let _runner = rt::guard(&raw mut runner);
    if GlobalExecRunner::HasException(&raw const runner) {
        return Tagged_e1bc::new_ReadOnly_ExceptionHole(ReadOnlyRoots::new_Isolate_ptr(isolate).exception());
    }
    let mut builder = FixedArrayBuilder::Lazy(isolate);
    // Position to search from.
    let mut match_start: i32 = -1;
    let mut match_end: i32 = 0;
    let mut first: bool = true;
    // Two smis before and after the match, for very long strings.
    let mut capture_map = DirectHandle_TrustedFixedArray::new();
    if has_named_captures {
        capture_map = direct_handle_TrustedFixedArray(
            IrRegExpData::capture_name_map(re_data.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
    }
    loop {
        let current_match = GlobalExecRunner::FetchNext(&raw mut runner);
        if current_match.is_null() {
            break;
        }
        match_start = *current_match.add(0);
        FixedArrayBuilder::EnsureCapacity(
            &raw mut builder,
            isolate,
            SearchRegExpMultiple_0_kMaxBuilderEntriesPerRegExpMatch,
        );
        if match_end < match_start {
            ReplacementStringBuilder::AddSubjectSlice_FixedArrayBuilder_ptr(&raw mut builder, match_end, match_start);
        }
        match_end = *current_match.add(1);
        {
            // Avoid accumulating new handles inside loop.
            let _temp_scope = rt::scoped(HandleScope::new(isolate));
            let mut match_ = DirectHandle_String_::new();
            if !first {
                match_ = DirectHandle_String_::new_String_(Factory::NewProperSubString(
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
                Tagged_Object::new_TaggedImpl_1_usize(match_.op_deref().base.base),
            );
        }
    }
    if GlobalExecRunner::HasException(&raw const runner) {
        return Tagged_e1bc::new_ReadOnly_ExceptionHole(ReadOnlyRoots::new_Isolate_ptr(isolate).exception());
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
            GlobalExecRunner::LastSuccessfulMatch(&raw const runner),
        );
        if subject_length > SearchRegExpMultiple_0_kMinLengthToCache {
            // Store the last successful match into the array for caching.
            let capture_registers = JSRegExp::RegistersForCaptureCount(capture_count);
            let mut last_match_cache = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                capture_registers as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            let mut last_match = GlobalExecRunner::LastSuccessfulMatch(&raw const runner);
            for i in 0..capture_registers {
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    last_match_cache.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Smi::FromInt(*last_match.offset(i as isize)),
                );
            }
            let result_fixed_array = FixedArray::RightTrimOrEmpty_DirectHandle(
                isolate,
                FixedArrayBuilder::array(&raw mut builder),
                *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBuilder::length(&raw mut builder)),
            );
            // Cache the result and copy the FixedArray into a COW array. The copy
            // must be deep, or the entry would share its groups objects with the
            // array returned below.
            let copied_fixed_array = CopyMatches(isolate, result_fixed_array, has_named_captures, capture_count);
            ResultsCache::Enter(
                isolate,
                subject,
                DirectHandle_Object::new_RegExpDataWrapper(
                    direct_handle_RegExpDataWrapper_Tagged_RegExpDataWrapper_Isolate_ptr_140(
                        RegExpData::wrapper(regexp_data.op_arrow().op_arrow().op_arrow()),
                        isolate,
                    ),
                ),
                copied_fixed_array,
                last_match_cache,
                ResultsCache::REGEXP_MULTIPLE_INDICES,
            );
        }
        Tagged_e1bc::new_FixedArray(FixedArrayBuilder::array(&raw mut builder).op_deref())
    } else {
        Tagged_e1bc::new_ReadOnly_Null(ReadOnlyRoots::new_Isolate_ptr(isolate).null_value())
    }
}

pub unsafe fn SearchRegExpMultiple_1(
    isolate: *mut Isolate,
    subject: DirectHandle_String_,
    regexp: DirectHandle_JSRegExp,
    regexp_data: DirectHandle_RegExpData,
    last_match_array: DirectHandle_RegExpMatchInfo,
) -> Tagged_e1bc {
    // Force tier up to native code for global replaces. The global replace is
    // implemented differently for native code and bytecode execution, where the
    // native code expects an array to store all the matches, and the bytecode
    // matches one at a time, so it's easier to tier-up to native code from the
    // start.
    if (*v8_flags.p()).regexp_tier_up.to_bool()
        && RegExpData::type_tag(regexp_data.op_arrow().op_arrow().op_arrow()) == reg_exp_data_type::IRREGEXP
    {
        IrRegExpData::MarkTierUpForNextExec(
            TrustedCast_IrRegExpData_2832(regexp_data, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        );
        if FlagValues::trace_regexp_tier_up.to_bool() {
            PrintF(
                c"Forcing tier-up of JSRegExp object %p in SearchRegExpMultiple\n".as_ptr(),
                rt::va!(HeapObject::ptr(&raw const (*regexp.op_arrow().op_arrow().op_arrow()).base.base.base)
                    as *mut rt::c_void),
            );
        }
    }
    let capture_count = RegExpData::capture_count(regexp_data.op_arrow().op_arrow().op_arrow());
    let subject_length = String_::length(subject.op_arrow().op_arrow().op_arrow()) as i32;
    // has_capture can only be true for IrRegExp.
    let mut re_data = DirectHandle_IrRegExpData::new();
    re_data = TrustedCast_IrRegExpData_2832(regexp_data, SourceLocation::CurrentIfDebug());
    let has_named_captures: bool = IrRegExpData::has_capture_name_map(re_data.op_arrow().op_arrow().op_arrow());
    if subject_length > SearchRegExpMultiple_1_kMinLengthToCache {
        let mut last_match_cache = Tagged_FixedArray::new();
        let cached_answer = ResultsCache::Lookup(
            Isolate::heap(isolate),
            subject.op_deref(),
            Tagged_Object::new_TaggedImpl_1_usize(
                RegExpData::wrapper(regexp_data.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            &raw mut last_match_cache,
            ResultsCache::REGEXP_MULTIPLE_INDICES,
        );
        if IsFixedArray(cached_answer) {
            let cached_answer_array = Cast_FixedArray_Object_Tagged(cached_answer, SourceLocation::CurrentIfDebug());
            // An entry from another native context is a miss.
            if CachedMatchesBelongTo(cached_answer_array, Isolate::raw_native_context(isolate)) {
                let capture_registers = JSRegExp::RegistersForCaptureCount(capture_count);
                let mut last_match = unique_ptr_i32_array::new_i32_ptr_e3b5(rt::operator_new(rt::array_size::<i32>(
                    capture_registers as usize,
                    0,
                )) as *mut i32);
                let _last_match = rt::guard(&raw mut last_match);
                let raw_last_match: *mut i32 = last_match.get();
                for i in 0..capture_registers {
                    *raw_last_match.offset(i as isize) = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                        last_match_cache.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i as u32,
                    ));
                }
                let cached_fixed_array =
                    DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(cached_answer_array, isolate);
                // The cache FixedArray is a COW-array and we need to return a copy.
                let copied_fixed_array = CopyMatches(isolate, cached_fixed_array, has_named_captures, capture_count);
                RegExp::SetLastMatchInfo(isolate, last_match_array, subject, capture_count, raw_last_match);
                return Tagged_e1bc::new_FixedArray(copied_fixed_array.op_deref());
            }
        }
    }
    let mut runner = rt::room!(GlobalExecRunner);
    GlobalExecRunner::ctor(
        &raw mut runner,
        direct_handle_RegExpData(regexp_data.op_deref(), isolate),
        subject,
        isolate,
    );
    let _runner = rt::guard(&raw mut runner);
    if GlobalExecRunner::HasException(&raw const runner) {
        return Tagged_e1bc::new_ReadOnly_ExceptionHole(ReadOnlyRoots::new_Isolate_ptr(isolate).exception());
    }
    let mut builder = FixedArrayBuilder::Lazy(isolate);
    // Position to search from.
    let mut match_start: i32 = -1;
    let mut match_end: i32 = 0;
    let mut first: bool = true;
    // Two smis before and after the match, for very long strings.
    let mut capture_map = DirectHandle_TrustedFixedArray::new();
    if has_named_captures {
        capture_map = direct_handle_TrustedFixedArray(
            IrRegExpData::capture_name_map(re_data.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
    }
    loop {
        let current_match = GlobalExecRunner::FetchNext(&raw mut runner);
        if current_match.is_null() {
            break;
        }
        match_start = *current_match.add(0);
        FixedArrayBuilder::EnsureCapacity(
            &raw mut builder,
            isolate,
            SearchRegExpMultiple_1_kMaxBuilderEntriesPerRegExpMatch,
        );
        if match_end < match_start {
            ReplacementStringBuilder::AddSubjectSlice_FixedArrayBuilder_ptr(&raw mut builder, match_end, match_start);
        }
        match_end = *current_match.add(1);
        {
            // Avoid accumulating new handles inside loop.
            let _temp_scope = rt::scoped(HandleScope::new(isolate));
            let mut match_ = DirectHandle_String_::new();
            if !first {
                match_ = DirectHandle_String_::new_String_(Factory::NewProperSubString(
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
            let elements = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                argc,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            let mut cursor: i32 = 0;
            TaggedArrayBase_FixedArray_Object::set(
                elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                cursor as u32,
                Tagged_Object::new_TaggedImpl_1_usize(match_.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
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
                    TaggedArrayBase_FixedArray_Object::set(
                        elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        cursor as u32,
                        Tagged_Object::new_TaggedImpl_1_usize(substring.op_deref().base.base),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                    cursor = cursor.wrapping_add(1);
                } else {
                    TaggedArrayBase_FixedArray_Object::set(
                        elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        cursor as u32,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                        ),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                    cursor = cursor.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                cursor as u32,
                Smi::FromInt(match_start),
            );
            cursor = cursor.wrapping_add(1);
            TaggedArrayBase_FixedArray_Object::set(
                elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                cursor as u32,
                Tagged_Object::new_TaggedImpl_1_usize(subject.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            cursor = cursor.wrapping_add(1);
            if has_named_captures {
                let groups = local_ConstructNamedCaptureGroupsObject_Lambda_void_Isolate_ptr_DirectHandle_TrustedFixedArray_Lamb_506fb(isolate, capture_map, &SearchRegExpMultiple_1_Lambda { elements });
                TaggedArrayBase_FixedArray_Object::set(
                    elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    cursor as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(groups.op_deref().base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                cursor = cursor.wrapping_add(1);
            }
            FixedArrayBuilder::Add_Tagged_Object(
                &raw mut builder,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewJSArrayWithElements(
                        Isolate::factory(isolate),
                        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(elements),
                        TERMINAL_FAST_ELEMENTS_KIND,
                        allocation_type::kYoung,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
            );
        }
    }
    if GlobalExecRunner::HasException(&raw const runner) {
        return Tagged_e1bc::new_ReadOnly_ExceptionHole(ReadOnlyRoots::new_Isolate_ptr(isolate).exception());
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
            GlobalExecRunner::LastSuccessfulMatch(&raw const runner),
        );
        if subject_length > SearchRegExpMultiple_1_kMinLengthToCache {
            // Store the last successful match into the array for caching.
            let capture_registers = JSRegExp::RegistersForCaptureCount(capture_count);
            let mut last_match_cache = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                capture_registers as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            let mut last_match = GlobalExecRunner::LastSuccessfulMatch(&raw const runner);
            for i in 0..capture_registers {
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    last_match_cache.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Smi::FromInt(*last_match.offset(i as isize)),
                );
            }
            let result_fixed_array = FixedArray::RightTrimOrEmpty_DirectHandle(
                isolate,
                FixedArrayBuilder::array(&raw mut builder),
                *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBuilder::length(&raw mut builder)),
            );
            // Cache the result and copy the FixedArray into a COW array. The copy
            // must be deep, or the entry would share its groups objects with the
            // array returned below.
            let copied_fixed_array = CopyMatches(isolate, result_fixed_array, has_named_captures, capture_count);
            ResultsCache::Enter(
                isolate,
                subject,
                DirectHandle_Object::new_RegExpDataWrapper(
                    direct_handle_RegExpDataWrapper_Tagged_RegExpDataWrapper_Isolate_ptr_140(
                        RegExpData::wrapper(regexp_data.op_arrow().op_arrow().op_arrow()),
                        isolate,
                    ),
                ),
                copied_fixed_array,
                last_match_cache,
                ResultsCache::REGEXP_MULTIPLE_INDICES,
            );
        }
        Tagged_e1bc::new_FixedArray(FixedArrayBuilder::array(&raw mut builder).op_deref())
    } else {
        Tagged_e1bc::new_ReadOnly_Null(ReadOnlyRoots::new_Isolate_ptr(isolate).null_value())
    }
}

pub const SearchRegExpMultiple_1_kMinLengthToCache: i32 = 0x1000;

pub const SearchRegExpMultiple_0_kMinLengthToCache: i32 = 0x1000;

// Two smis before and after the match, for very long strings.
pub const SearchRegExpMultiple_0_kMaxBuilderEntriesPerRegExpMatch: u32 = 5;

pub const SearchRegExpMultiple_1_kMaxBuilderEntriesPerRegExpMatch: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchRegExpMultiple_1_Lambda {
    pub elements: DirectHandle_FixedArray,
}

impl SearchRegExpMultiple_1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ix: i32) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            (*this).elements.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            ix as u32,
        )
    }
}

pub unsafe fn RegExpReplace(
    isolate: *mut Isolate,
    regexp: DirectHandle_JSRegExp,
    string: DirectHandle_String_,
    mut replace: DirectHandle_String_,
) -> MaybeDirectHandle_String_ {
    let factory = Isolate::factory(isolate);
    let flags = JSRegExp::flags(regexp.op_arrow().op_arrow().op_arrow()).to_u32() as i32;
    let global: bool = (flags as u32 & JSRegExp::kGlobal) != 0;
    let sticky: bool = (flags as u32 & JSRegExp::kSticky) != 0;
    replace = String_::Flatten_String__DirectHandle(isolate, replace, allocation_type::kYoung);
    let last_match_info = DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate));
    let data = DirectHandle_RegExpData::new_Tagged_RegExpData(
        JSRegExp::data(regexp.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        isolate,
    );
    if !global {
        let mut last_index: u32 = 0;
        if sticky {
            let mut last_index_obj = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                JSRegExp::last_index(regexp.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            if !Object::ToLength(isolate, last_index_obj).To_Object_DirectHandle_Object_ptr(&raw mut last_index_obj) {
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            last_index = PositiveNumberToUint32(last_index_obj.op_deref());
        }
        let mut match_indices_obj = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base),
            isolate,
        );
        // A lastIndex exceeding the string length always returns null (signalling
        // failure) in RegExpBuiltinExec, thus we can skip the call.
        if last_index <= String_::length(string.op_arrow().op_arrow().op_arrow()) {
            if !RegExp::Exec_Single(isolate, regexp, string, last_index as i32, last_match_info)
                .To_Object(&raw mut match_indices_obj)
            {
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
        }
        if IsNull(match_indices_obj.op_deref()) {
            if sticky {
                JSRegExp::set_last_index(
                    regexp.op_arrow().op_arrow().op_arrow(),
                    Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                    SKIP_WRITE_BARRIER,
                );
            }
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(string);
        }
        let match_indices = Cast_RegExpMatchInfo_1a68(match_indices_obj, SourceLocation::CurrentIfDebug());
        let start_index = RegExpMatchInfo::capture(match_indices.op_arrow().op_arrow().op_arrow(), 0);
        let end_index = RegExpMatchInfo::capture(match_indices.op_arrow().op_arrow().op_arrow(), 1);
        if sticky {
            JSRegExp::set_last_index(
                regexp.op_arrow().op_arrow().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(end_index).base),
                SKIP_WRITE_BARRIER,
            );
        }
        let mut builder = rt::room!(IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(&raw mut builder, isolate);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            &raw mut builder,
            Factory::NewSubString_String__DirectHandle(factory, string, 0, start_index as u32),
        );
        if String_::length(replace.op_arrow().op_arrow().op_arrow()) > 0 {
            let mut m = MatchInfoBackedMatch::new(isolate, regexp, data, string, match_indices);
            let mut replacement = DirectHandle_String_::new();
            if !String_::GetSubstitution(isolate, &raw mut m as *mut String__Match, replace, 0)
                .To_String_(&raw mut replacement)
            {
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, replacement);
        }
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            &raw mut builder,
            Factory::NewSubString_String__DirectHandle(
                factory,
                string,
                end_index as u32,
                String_::length(string.op_arrow().op_arrow().op_arrow()),
            ),
        );
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError)
    } else {
        if Utils::SetLastIndex(isolate, DirectHandle_JSReceiver::new_JSRegExp_DirectHandle_JSRegExp(regexp), 0)
            .IsEmpty()
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // Force tier up to native code for global replaces. The global replace is
        // implemented differently for native code and bytecode execution, where the
        // native code expects an array to store all the matches, and the bytecode
        // matches one at a time, so it's easier to tier-up to native code from the
        // start.
        if (*v8_flags.p()).regexp_tier_up.to_bool()
            && RegExpData::type_tag(data.op_arrow().op_arrow().op_arrow()) == reg_exp_data_type::IRREGEXP
        {
            IrRegExpData::MarkTierUpForNextExec(
                TrustedCast_IrRegExpData_2832(data, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            );
            if FlagValues::trace_regexp_tier_up.to_bool() {
                PrintF(
                    c"Forcing tier-up of JSRegExp object %p in RegExpReplace\n".as_ptr(),
                    rt::va!(HeapObject::ptr(&raw const (*regexp.op_arrow().op_arrow().op_arrow()).base.base.base)
                        as *mut rt::c_void),
                );
            }
        }
        if String_::length(replace.op_arrow().op_arrow().op_arrow()) == 0 {
            if String_::IsOneByteRepresentation(string.op_arrow().op_arrow().op_arrow()) {
                let result = StringReplaceGlobalRegExpWithEmptyString_SeqOneByteString(
                    isolate,
                    string,
                    regexp,
                    data,
                    last_match_info,
                );
                return MaybeDirectHandle_String_::new_String__DirectHandle_String_(direct_handle_String_(
                    Cast_String__a408(result, SourceLocation::CurrentIfDebug()),
                    isolate,
                ));
            } else {
                let result = StringReplaceGlobalRegExpWithEmptyString_SeqTwoByteString(
                    isolate,
                    string,
                    regexp,
                    data,
                    last_match_info,
                );
                return MaybeDirectHandle_String_::new_String__DirectHandle_String_(direct_handle_String_(
                    Cast_String__a408(result, SourceLocation::CurrentIfDebug()),
                    isolate,
                ));
            }
        }
        let result = StringReplaceGlobalRegExpWithString(isolate, string, regexp, data, replace, last_match_info);
        if IsExceptionHole_Tagged_HeapObject(result.base) {
            MaybeDirectHandle_String_::new()
        } else {
            MaybeDirectHandle_String_::new_String__DirectHandle_String_(direct_handle_String_(
                Cast_String__a408(result, SourceLocation::CurrentIfDebug()),
                isolate,
            ))
        }
    }
}

pub unsafe fn Runtime_RegExpExecMultiple(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegExpExecMultiple(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpExecMultiple(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handles = rt::scoped(HandleScope::new(isolate));
    let regexp = DirectHandle_JSRegExp::new_JSRegExp(RuntimeArguments::at_JSRegExp(&raw const args, 0));
    let mut subject = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let last_match_info =
        DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(RuntimeArguments::at_RegExpMatchInfo(&raw const args, 2));
    let regexp_data = DirectHandle_RegExpData::new_Tagged_RegExpData(
        JSRegExp::data(regexp.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        isolate,
    );
    subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
    rt::check!(
        !base_op_and_Flags_Flag_u32_ref_Flag_013a6(
            JSRegExp::flags(regexp.op_arrow().op_arrow().op_arrow()),
            JSRegExp::kGlobal
        )
        .op_lnot(),
        V8_Fatal,
        c"regexp->flags() & JSRegExp::kGlobal"
    );
    let mut result = Tagged_e1bc::new();
    if RegExpData::capture_count(regexp_data.op_arrow().op_arrow().op_arrow()) == 0 {
        result = SearchRegExpMultiple_0(isolate, subject, regexp, regexp_data, last_match_info);
    } else {
        result = SearchRegExpMultiple_1(isolate, subject, regexp, regexp_data, last_match_info);
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.base.base)
}

pub unsafe fn Runtime_StringReplaceNonGlobalRegExpWithFunction(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let subject = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let regexp = DirectHandle_JSRegExp::new_JSRegExp(RuntimeArguments::at_JSRegExp(&raw const args, 1));
    let replace_obj = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 2));
    let factory = Isolate::factory(isolate);
    let last_match_info = DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate));
    let data = DirectHandle_RegExpData::new_Tagged_RegExpData(
        JSRegExp::data(regexp.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        isolate,
    );
    let flags = JSRegExp::flags(regexp.op_arrow().op_arrow().op_arrow()).to_u32() as i32;
    let sticky: bool = (flags as u32 & JSRegExp::kSticky) != 0;
    let mut last_index: u32 = 0;
    if sticky {
        let mut last_index_obj = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            JSRegExp::last_index(regexp.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let isolate__ = isolate;
        if !Object::ToLength(isolate, last_index_obj).To_Object_DirectHandle_Object_ptr(&raw mut last_index_obj) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        last_index = PositiveNumberToUint32(last_index_obj.op_deref());
    }
    let mut match_indices_obj = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base),
        isolate,
    );
    // A lastIndex exceeding the string length always returns null (signalling
    // failure) in RegExpBuiltinExec, thus we can skip the call.
    if last_index <= String_::length(subject.op_arrow().op_arrow().op_arrow()) {
        let isolate___2 = isolate;
        if !RegExp::Exec_Single(isolate, regexp, subject, last_index as i32, last_match_info)
            .To_Object(&raw mut match_indices_obj)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
    }
    if IsNull(match_indices_obj.op_deref()) {
        if sticky {
            JSRegExp::set_last_index(
                regexp.op_arrow().op_arrow().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                SKIP_WRITE_BARRIER,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(subject.op_deref().base.base);
    }
    let match_indices = Cast_RegExpMatchInfo_1a68(match_indices_obj, SourceLocation::CurrentIfDebug());
    let index = RegExpMatchInfo::capture(match_indices.op_arrow().op_arrow().op_arrow(), 0);
    let end_of_match = RegExpMatchInfo::capture(match_indices.op_arrow().op_arrow().op_arrow(), 1);
    if sticky {
        JSRegExp::set_last_index(
            regexp.op_arrow().op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(end_of_match).base),
            SKIP_WRITE_BARRIER,
        );
    }
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString_DirectHandle_String_(
        &raw mut builder,
        Factory::NewSubString_String__DirectHandle(factory, subject, 0, index as u32),
    );
    // The number of captures plus one for the match.
    let m: i32 = RegExpMatchInfo::number_of_capture_registers(match_indices.op_arrow().op_arrow().op_arrow()) / 2;
    let mut has_named_captures: bool = false;
    let mut capture_map = DirectHandle_TrustedFixedArray::new();
    if m > 1 {
        let re_data = SbxCast_IrRegExpData_3298(data, SourceLocation::CurrentIfDebug());
        if IrRegExpData::has_capture_name_map(re_data.op_arrow().op_arrow().op_arrow()) {
            has_named_captures = true;
            capture_map = direct_handle_TrustedFixedArray(
                IrRegExpData::capture_name_map(re_data.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
        }
    }
    let argc = GetArgcForReplaceCallable(m as u32, has_named_captures);
    if argc == u32::MAX {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate___3), message_template::kTooManyArguments)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut arguments = rt::room!(DirectHandleVector_Object);
    DirectHandleVector_Object::ctor_Isolate(&raw mut arguments, isolate, argc as usize);
    let _arguments = rt::guard(&raw mut arguments);
    let mut cursor: i32 = 0;
    for j in 0..m {
        let mut ok = false;
        let capture =
            DirectHandle_String_::new_String_(Utils::GenericCaptureGetter(isolate, match_indices, j, &raw mut ok));
        if ok {
            *DirectHandleVector_Object::op_index(&raw mut arguments, cursor as usize) =
                DirectHandle_Object::new_String__DirectHandle_String_(capture);
            cursor = cursor.wrapping_add(1);
        } else {
            *DirectHandleVector_Object::op_index(&raw mut arguments, cursor as usize) =
                DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    factory as *mut FactoryBase_Factory,
                ));
            cursor = cursor.wrapping_add(1);
        }
    }
    *DirectHandleVector_Object::op_index(&raw mut arguments, cursor as usize) =
        DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(index), isolate));
    cursor = cursor.wrapping_add(1);
    *DirectHandleVector_Object::op_index(&raw mut arguments, cursor as usize) =
        DirectHandle_Object::new_String__DirectHandle_String_(subject);
    cursor = cursor.wrapping_add(1);
    if has_named_captures {
        *DirectHandleVector_Object::op_index(&raw mut arguments, cursor as usize) = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(local_ConstructNamedCaptureGroupsObject_Lambda_void_Isolate_ptr_DirectHandle_TrustedFixedArray_Lamb_15f8b(isolate, capture_map, &__RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction_Lambda { arguments: &raw mut arguments }));
        cursor = cursor.wrapping_add(1);
    }
    let mut replacement_obj = DirectHandle_Object::new();
    let isolate___4 = isolate;
    if !Execution::Call(
        isolate,
        DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(replace_obj),
        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(factory as *mut FactoryBase_Factory)),
        VectorOf_DirectHandleVector_Object_ref(&raw mut arguments)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut replacement_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    let mut replacement = DirectHandle_String_::new();
    let isolate___5 = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, replacement_obj).To_String_(&raw mut replacement) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
        );
    }
    IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, replacement);
    IncrementalStringBuilder::AppendString_DirectHandle_String_(
        &raw mut builder,
        Factory::NewSubString_String__DirectHandle(
            factory,
            subject,
            end_of_match as u32,
            String_::length(subject.op_arrow().op_arrow().op_arrow()),
        ),
    );
    let mut result__ = DirectHandle_String_::new();
    let isolate___6 = isolate;
    if !IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction_Lambda {
    pub arguments: *mut DirectHandleVector_Object,
}

impl __RT_impl_Runtime_StringReplaceNonGlobalRegExpWithFunction_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ix: i32) -> Tagged_Object {
        (*DirectHandleVector_Object::op_index((*this).arguments, ix as usize)).op_deref()
    }
}

pub unsafe fn ToUint32(isolate: *mut Isolate, object: DirectHandle_Object, out: *mut u32) -> MaybeDirectHandle_Object {
    if IsUndefined(object.op_deref()) {
        *out = kMaxUInt32;
        return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(object);
    }
    let mut number = DirectHandle_Object::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, object).To_Object(&raw mut number) {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    *out = NumberToUint32(number.op_deref());
    MaybeDirectHandle_Object::new_Object_DirectHandle_Object(object)
}

pub unsafe fn NewJSArrayWithElements(
    isolate: *mut Isolate,
    elems: DirectHandle_FixedArray,
    num_elems: i32,
) -> DirectHandle_JSArray {
    DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
        Isolate::factory(isolate),
        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(FixedArray::RightTrimOrEmpty_DirectHandle(
            isolate,
            elems,
            num_elems as u32,
        )),
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ))
}

pub unsafe fn Runtime_RegExpSplit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegExpSplit(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpSplit(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let recv = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let string = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let limit_obj = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let factory = Isolate::factory(isolate);
    let regexp_fun = DirectHandle_JSFunction::new_JSFunction(Isolate::regexp_function(isolate));
    let mut ctor = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Object::SpeciesConstructor(isolate, recv, regexp_fun).To_Object(&raw mut ctor) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    if !ctor.is_identical_to_JSFunction(regexp_fun) {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpCustomSpecies);
    }
    let mut flags_obj = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        recv,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::flags_string(
            factory as *mut FactoryBase_Factory,
        )),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut flags_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut flags = DirectHandle_String_::new();
    let isolate___3 = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, flags_obj).To_String_(&raw mut flags) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    let u_str = DirectHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
        factory as *mut FactoryBase_Factory,
        b'u' as u16,
    ));
    let v_str = DirectHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
        factory as *mut FactoryBase_Factory,
        b'v' as u16,
    ));
    let unicode: bool =
        String_::IndexOf(isolate, flags, u_str, 0) >= 0 || String_::IndexOf(isolate, flags, v_str, 0) >= 0;
    let y_str = DirectHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
        factory as *mut FactoryBase_Factory,
        b'y' as u16,
    ));
    let sticky: bool = String_::IndexOf(isolate, flags, y_str, 0) >= 0;
    let mut new_flags = flags;
    if !sticky {
        let isolate___4 = isolate;
        if !FactoryBase_Factory::NewConsString_DirectHandle(
            factory as *mut FactoryBase_Factory,
            flags,
            y_str,
            allocation_type::kYoung,
        )
        .To_String_(&raw mut new_flags)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
            );
        }
    }
    let mut splitter = DirectHandle_JSReceiver::new();
    let mut ctor_args = array_DirectHandle_Object_2 {
        __elems_: [
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(recv),
            DirectHandle_Object::new_String__DirectHandle_String_(new_flags),
        ],
    };
    let mut splitter_obj = DirectHandle_Object::new();
    let isolate___5 = isolate;
    if !Execution::New(
        isolate,
        ctor,
        VectorOf_array_DirectHandle_Object_2_ref(&raw mut ctor_args)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    )
    .To_Object(&raw mut splitter_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
        );
    }
    splitter = Cast_JSReceiver_Object_DirectHandle(splitter_obj, SourceLocation::CurrentIfDebug());
    if IsJSRegExp_Tagged_HeapObject(splitter.op_deref().base) {
        let splitter_flags = JSRegExp::flags(
            Cast_JSRegExp_JSReceiver_Tagged(splitter.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        );
        let splitter_sticky: bool =
            base_op_and_Flags_Flag_u32_ref_Flag_013a6(splitter_flags, JSRegExp::kSticky).to_u32() != 0;
        let splitter_unicode: bool = base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_b9f6c(
            splitter_flags,
            op_or(JSRegExp::kUnicode, JSRegExp::kUnicodeSets),
        )
        .to_u32()
            != 0;
        if !splitter_sticky || splitter_unicode != unicode {
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpMatcherFlagsMismatch);
        }
    } else {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpMatcherFlagsMismatch);
    }
    let mut limit: u32 = 0;
    let isolate___6 = isolate;
    if ToUint32(isolate, limit_obj, &raw mut limit).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
        );
    }
    let length = String_::length(string.op_arrow().op_arrow().op_arrow());
    if limit == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewJSArray(factory, 0, TERMINAL_FAST_ELEMENTS_KIND, allocation_type::kYoung).op_deref().base.base,
        );
    }
    if length == 0 {
        let mut result = DirectHandle_Object::new();
        let isolate___7 = isolate;
        if !Utils::RegExpExec(
            isolate,
            splitter,
            string,
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                factory as *mut FactoryBase_Factory,
            )),
        )
        .To_Object(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___7).exception().base.base.base,
            );
        }
        if !IsNull(result.op_deref()) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewJSArray(factory, 0, TERMINAL_FAST_ELEMENTS_KIND, allocation_type::kYoung)
                    .op_deref()
                    .base
                    .base,
            );
        }
        let mut elems = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        TaggedArrayBase_FixedArray_Object::set(
            elems.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(string.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        return Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewJSArrayWithElements(
                factory,
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(elems),
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            )
            .op_deref()
            .base
            .base,
        );
    }
    let mut elems = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArrayWithHoles(
        factory as *mut FactoryBase_Factory,
        __RT_impl_Runtime_RegExpSplit_kInitialArraySize as u32,
        allocation_type::kYoung,
    ));
    let mut num_elems: u32 = 0;
    let mut string_index: u32 = 0;
    let mut prev_string_index: u32 = 0;
    while string_index < length {
        let isolate___8 = isolate;
        if Utils::SetLastIndex(isolate, splitter, string_index as usize).IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___8).exception().base.base.base,
            );
        }
        let mut result = DirectHandle_JSAny::new();
        let isolate___9 = isolate;
        if !Utils::RegExpExec(
            isolate,
            splitter,
            string,
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                factory as *mut FactoryBase_Factory,
            )),
        )
        .To_JSAny(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___9).exception().base.base.base,
            );
        }
        if IsNull(result.op_deref().base) {
            string_index = Utils::AdvanceStringIndex(string.op_deref(), string_index as usize, unicode) as u32;
            continue;
        }
        let mut last_index_obj = DirectHandle_Object::new();
        let isolate___10 = isolate;
        if !Utils::GetLastIndex(isolate, splitter).To_Object(&raw mut last_index_obj) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___10).exception().base.base.base,
            );
        }
        let isolate___11 = isolate;
        if !Object::ToLength(isolate, last_index_obj).To_Object_DirectHandle_Object_ptr(&raw mut last_index_obj) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___11).exception().base.base.base,
            );
        }
        let end: u32 = PositiveNumberToUint32(last_index_obj.op_deref()).min(length);
        if end == prev_string_index {
            string_index = Utils::AdvanceStringIndex(string.op_deref(), string_index as usize, unicode) as u32;
            continue;
        }
        let substr = Factory::NewSubString_String__DirectHandle(factory, string, prev_string_index, string_index);
        elems = FixedArray::SetAndGrow_DirectHandle_DirectHandle_Object(
            isolate,
            elems,
            num_elems,
            DirectHandle_Object::new_String__DirectHandle_String_(substr),
        );
        num_elems = num_elems.wrapping_add(1);
        if num_elems == limit {
            return Tagged_Object::new_TaggedImpl_1_usize(
                NewJSArrayWithElements(isolate, elems, num_elems as i32).op_deref().base.base,
            );
        }
        prev_string_index = end;
        let mut num_captures_obj = DirectHandle_Object::new();
        let isolate___12 = isolate;
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            result,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut num_captures_obj)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___12).exception().base.base.base,
            );
        }
        let isolate___13 = isolate;
        if !Object::ToLength(isolate, num_captures_obj).To_Object_DirectHandle_Object_ptr(&raw mut num_captures_obj) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___13).exception().base.base.base,
            );
        }
        let num_captures = PositiveNumberToUint32(num_captures_obj.op_deref());
        for i in 1..num_captures {
            let mut capture = DirectHandle_Object::new();
            let isolate___14 = isolate;
            if !Object::GetElement(isolate, result, i).To_Object_DirectHandle_Object_ptr(&raw mut capture) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___14).exception().base.base.base,
                );
            }
            elems = FixedArray::SetAndGrow_DirectHandle_DirectHandle_Object(isolate, elems, num_elems, capture);
            num_elems = num_elems.wrapping_add(1);
            if num_elems == limit {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    NewJSArrayWithElements(isolate, elems, num_elems as i32).op_deref().base.base,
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
        DirectHandle_Object::new_String__DirectHandle_String_(substr),
    );
    num_elems = num_elems.wrapping_add(1);
    Tagged_Object::new_TaggedImpl_1_usize(NewJSArrayWithElements(isolate, elems, num_elems as i32).op_deref().base.base)
}

pub const __RT_impl_Runtime_RegExpSplit_kInitialArraySize: i32 = 8;

#[inline]
pub unsafe fn IsContainFlagImpl_u8(
    isolate: *mut Isolate,
    flags: Vector_const_u8,
    target: *const i8,
    no_gc: DisallowGarbageCollection,
) -> bool {
    let mut search = StringSearch_u8_u8::new(isolate, OneByteVector(target));
    StringSearch_u8_u8::Search(&raw mut search, flags, 0) >= 0
}

#[inline]
pub unsafe fn IsContainFlagImpl_u16(
    isolate: *mut Isolate,
    flags: Vector_const_u16,
    target: *const i8,
    no_gc: DisallowGarbageCollection,
) -> bool {
    let mut search = StringSearch_u8_u16::new(isolate, OneByteVector(target));
    StringSearch_u8_u16::Search(&raw mut search, flags, 0) >= 0
}

#[inline]
pub unsafe fn IsContainFlag(
    isolate: *mut Isolate,
    flags: *mut String__FlatContent,
    target: *const i8,
    no_gc: DisallowGarbageCollection,
) -> bool {
    if String__FlatContent::IsOneByte(flags) {
        IsContainFlagImpl_u8(isolate, String__FlatContent::ToOneByteVector(flags), target, no_gc)
    } else {
        IsContainFlagImpl_u16(isolate, String__FlatContent::ToUC16Vector(flags), target, no_gc)
    }
}

pub unsafe fn Runtime_RegExpReplaceRT(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegExpReplaceRT(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpReplaceRT(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let recv = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let mut string = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let replace_obj = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let factory = Isolate::factory(isolate);
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let functional_replace = IsCallable(replace_obj.op_deref());
    let mut replace = DirectHandle_String_::new();
    if !functional_replace {
        let isolate__ = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, replace_obj).To_String_(&raw mut replace) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
    }
    // Fast-path for unmodified JSRegExps (and non-functional replace).
    if Utils::IsUnmodifiedRegExp(isolate, DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(recv)) {
        rt::check!(!functional_replace, V8_Fatal, c"!functional_replace");
        let mut result = DirectHandle_Object::new();
        let isolate___2 = isolate;
        if !RegExpReplace(
            isolate,
            Cast_JSRegExp_JSReceiver_DirectHandle(recv, SourceLocation::CurrentIfDebug()),
            string,
            replace,
        )
        .To_Object(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        return result.op_deref();
    }
    let length = String_::length(string.op_arrow().op_arrow().op_arrow());
    let mut global: bool = false;
    let mut fullUnicode: bool = false;
    let mut flags_obj = DirectHandle_Object::new();
    let mut flag_str = DirectHandle_String_::new();
    let isolate___3 = isolate;
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        recv,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::flags_string(
            factory as *mut FactoryBase_Factory,
        )),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut flags_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    let isolate___4 = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, flags_obj).To_String_(&raw mut flag_str) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    flag_str = String_::Flatten_String__DirectHandle(isolate, flag_str, allocation_type::kYoung);
    {
        let no_gc = DisallowGarbageCollection::new();
        let mut flat_flag = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut flat_flag, flag_str.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        global = IsContainFlag(isolate, &raw mut flat_flag, c"g".as_ptr(), no_gc);
        if global {
            // b. If flags contains "u" or flags contains "v", let fullUnicode be
            // true. Otherwise, let fullUnicode be false.
            fullUnicode = IsContainFlag(isolate, &raw mut flat_flag, c"u".as_ptr(), no_gc)
                || IsContainFlag(isolate, &raw mut flat_flag, c"v".as_ptr(), no_gc);
        }
    }
    if global {
        let isolate___5 = isolate;
        if Utils::SetLastIndex(isolate, recv, 0).IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
            );
        }
    }
    rt::large!(results, DirectHandleSmallVector_JSAny_8);
    DirectHandleSmallVector_JSAny_8::ctor_Isolate(results, isolate);
    let _results = rt::guard(results);
    loop {
        let mut result = DirectHandle_JSAny::new();
        {
            let mut inner_scope = HandleScope::new(isolate);
            let _inner_scope = rt::guard(&raw mut inner_scope);
            let isolate___6 = isolate;
            if !Utils::RegExpExec(
                isolate,
                recv,
                string,
                DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    factory as *mut FactoryBase_Factory,
                )),
            )
            .To_JSAny(&raw mut result)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
                );
            }
            result = HandleScope::CloseAndEscape_JSAny_DirectHandle(&raw mut inner_scope, result);
        }
        if IsNull(result.op_deref().base) {
            break;
        }
        DirectHandleSmallVector_JSAny_8::emplace_back_DirectHandle_JSAny_ref(results, &raw mut result);
        if !global {
            break;
        }
        {
            let _inner_scope_2 = rt::scoped(HandleScope::new(isolate));
            let mut match_obj = DirectHandle_Object::new();
            let isolate___7 = isolate;
            if !Object::GetElement(isolate, result, 0).To_Object_DirectHandle_Object_ptr(&raw mut match_obj) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___7).exception().base.base.base,
                );
            }
            let mut match_ = DirectHandle_String_::new();
            let isolate___8 = isolate;
            if !Object::ToString_Object_DirectHandle(isolate, match_obj).To_String_(&raw mut match_) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___8).exception().base.base.base,
                );
            }
            if String_::length(match_.op_arrow().op_arrow().op_arrow()) == 0 {
                let isolate___9 = isolate;
                if Utils::SetAdvancedStringIndex(isolate, recv, string, fullUnicode).IsEmpty() {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___9).exception().base.base.base,
                    );
                }
            }
        }
    }
    // TODO(jgruber): Look into ReplacementStringBuilder instead.
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    let mut next_source_position: u32 = 0;
    let mut begin_1 = DirectHandleSmallVector_JSAny_8::begin(results);
    let end_1 = DirectHandleSmallVector_JSAny_8::end(results);
    while !begin_1.op_eq_7cfa(&raw const end_1) {
        {
            let mut result: *const DirectHandle_JSAny = begin_1.op_deref();
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let mut captures_length_obj = DirectHandle_Object::new();
            let isolate___10 = isolate;
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                *result,
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                    factory as *mut FactoryBase_Factory,
                )),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut captures_length_obj)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___10).exception().base.base.base,
                );
            }
            let isolate___11 = isolate;
            if !Object::ToLength(isolate, captures_length_obj)
                .To_Object_DirectHandle_Object_ptr(&raw mut captures_length_obj)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___11).exception().base.base.base,
                );
            }
            let captures_length = PositiveNumberToUint32(captures_length_obj.op_deref());
            let mut match_obj = DirectHandle_Object::new();
            let isolate___12 = isolate;
            if !Object::GetElement(isolate, *result, 0).To_Object_DirectHandle_Object_ptr(&raw mut match_obj) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___12).exception().base.base.base,
                );
            }
            let mut match_ = DirectHandle_String_::new();
            let isolate___13 = isolate;
            if !Object::ToString_Object_DirectHandle(isolate, match_obj).To_String_(&raw mut match_) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___13).exception().base.base.base,
                );
            }
            let match_length = String_::length(match_.op_arrow().op_arrow().op_arrow()) as i32;
            let mut position_obj = DirectHandle_Object::new();
            let isolate___14 = isolate;
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                *result,
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::index_string(
                    factory as *mut FactoryBase_Factory,
                )),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut position_obj)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___14).exception().base.base.base,
                );
            }
            let isolate___15 = isolate;
            if !Object::ToInteger_Object_DirectHandle(isolate, position_obj).To_Object(&raw mut position_obj) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___15).exception().base.base.base,
                );
            }
            let position: u32 = PositiveNumberToUint32(position_obj.op_deref()).min(length);
            // Do not reserve capacity since captures_length is user-controlled.
            rt::large!(captures, DirectHandleSmallVector_Object_8);
            DirectHandleSmallVector_Object_8::ctor_Isolate(captures, isolate);
            let _captures = rt::guard(captures);
            DirectHandleSmallVector_Object_8::emplace_back_DirectHandle_String__ref(captures, &raw mut match_);
            for n in 1..captures_length {
                let mut capture = DirectHandle_Object::new();
                let isolate___16 = isolate;
                if !Object::GetElement(isolate, *result, n).To_Object_DirectHandle_Object_ptr(&raw mut capture) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___16).exception().base.base.base,
                    );
                }
                if !IsUndefined(capture.op_deref()) {
                    let isolate___17 = isolate;
                    if !Object::ToString_Object_DirectHandle(isolate, capture).To_Object(&raw mut capture) {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate___17).exception().base.base.base,
                        );
                    }
                }
                DirectHandleSmallVector_Object_8::emplace_back_DirectHandle_Object_ref(captures, &raw mut capture);
            }
            let mut groups_obj = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            let isolate___18 = isolate;
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                *result,
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::groups_string(
                    factory as *mut FactoryBase_Factory,
                )),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut groups_obj)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___18).exception().base.base.base,
                );
            }
            let has_named_captures: bool = !IsUndefined(groups_obj.op_deref());
            let mut replacement = DirectHandle_String_::new();
            if functional_replace {
                // The first argument is always match string itself. So min argc value
                // should be 1.
                let argc = GetArgcForReplaceCallable(
                    DirectHandleSmallVector_Object_8::size(captures) as u32,
                    has_named_captures,
                );
                if argc == u32::MAX {
                    let isolate___19 = isolate;
                    return Isolate::Throw(
                        isolate___19,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewRangeError(Isolate::factory(isolate___19), message_template::kTooManyArguments)
                                .op_deref()
                                .base
                                .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                }
                let mut call_args = rt::room!(DirectHandleVector_Object);
                DirectHandleVector_Object::ctor_Isolate(&raw mut call_args, isolate, argc as usize);
                let _call_args = rt::guard(&raw mut call_args);
                let mut cursor: i32 = 0;
                let mut j: u32 = 0;
                while (j as usize) < DirectHandleSmallVector_Object_8::size(captures) {
                    *DirectHandleVector_Object::op_index(&raw mut call_args, cursor as usize) =
                        *DirectHandleSmallVector_Object_8::op_index(captures, j as usize);
                    cursor = cursor.wrapping_add(1);
                    j = j.wrapping_add(1);
                }
                *DirectHandleVector_Object::op_index(&raw mut call_args, cursor as usize) =
                    DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                        Smi::FromInt(position as i32),
                        isolate,
                    ));
                cursor = cursor.wrapping_add(1);
                *DirectHandleVector_Object::op_index(&raw mut call_args, cursor as usize) =
                    DirectHandle_Object::new_String__DirectHandle_String_(string);
                cursor = cursor.wrapping_add(1);
                if has_named_captures {
                    *DirectHandleVector_Object::op_index(&raw mut call_args, cursor as usize) = groups_obj;
                    cursor = cursor.wrapping_add(1);
                }
                let mut replacement_obj = DirectHandle_Object::new();
                let isolate___20 = isolate;
                if !Execution::Call(
                    isolate,
                    replace_obj,
                    DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                        factory as *mut FactoryBase_Factory,
                    )),
                    VectorOf_DirectHandleVector_Object_ref(&raw mut call_args)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                )
                .To_Object_DirectHandle_Object_ptr(&raw mut replacement_obj)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___20).exception().base.base.base,
                    );
                }
                let isolate___21 = isolate;
                if !Object::ToString_Object_DirectHandle(isolate, replacement_obj).To_String_(&raw mut replacement) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___21).exception().base.base.base,
                    );
                }
            } else {
                if !IsUndefined(groups_obj.op_deref()) {
                    let isolate___22 = isolate;
                    if !Object::ToObject_Object_DirectHandle(isolate, groups_obj, std::ptr::null::<i8>())
                        .To_Object(&raw mut groups_obj)
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate___22).exception().base.base.base,
                        );
                    }
                }
                let mut m = rt::room!(VectorBackedMatch);
                VectorBackedMatch::ctor(
                    &raw mut m,
                    isolate,
                    string,
                    match_,
                    position,
                    VectorOf_ba73(captures),
                    groups_obj,
                );
                let isolate___23 = isolate;
                if !String_::GetSubstitution(isolate, &raw mut m as *mut String__Match, replace, 0)
                    .To_String_(&raw mut replacement)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___23).exception().base.base.base,
                    );
                }
            }
            if position >= next_source_position {
                IncrementalStringBuilder::AppendString_DirectHandle_String_(
                    &raw mut builder,
                    Factory::NewSubString_String__DirectHandle(factory, string, next_source_position, position),
                );
                IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, replacement);
                next_source_position = position.wrapping_add(match_length as u32);
            }
        }
        WrappedIterator_79cf::op_inc(&raw mut begin_1);
    }
    if next_source_position < length {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            &raw mut builder,
            Factory::NewSubString_String__DirectHandle(factory, string, next_source_position, length),
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___24 = isolate;
    if !IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___24).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_RegExpInitializeAndCompile(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegExpInitializeAndCompile(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpInitializeAndCompile(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(pwong): To follow the spec more closely and simplify calling code,
    // this could handle the canonicalization of pattern and flags. See
    // https://tc39.es/ecma262/#sec-regexpinitialize
    let regexp = DirectHandle_JSRegExp::new_JSRegExp(RuntimeArguments::at_JSRegExp(&raw const args, 0));
    let source = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let flags = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 2));
    let isolate__ = isolate;
    if JSRegExp::Initialize(isolate, regexp, source, flags).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(regexp.op_deref().base.base)
}

pub unsafe fn Runtime_RegExpStringFromFlags(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegExpStringFromFlags(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpStringFromFlags(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp =
        Cast_JSRegExp_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let flags = JSRegExp::StringFromFlags(isolate, JSRegExp::flags(regexp.op_arrow()));
    Tagged_Object::new_TaggedImpl_1_usize(flags.op_deref().base.base)
}

#[inline]
pub unsafe fn RegExpMatchGlobalAtom_OneCharPattern_u8_u8(
    isolate: *mut Isolate,
    subject: Vector_const_u8,
    pattern: u8,
    start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: DisallowGarbageCollection,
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
    let tag = rt::room!(Simd_u8_16_0);
    // We need a wider tag to avoid overflows on lanes when summing up submatches.
    let sum_tag = rt::room!(Simd_u16_8_0);
    // Subtle: the valid variants are {SChar,PChar} in:
    // {uint8_t,uint8_t}, {uc16,uc16}, {uc16,uint8_t}. In the latter case,
    // we cast the uint8_t pattern to uc16 for the comparison.
    let mask = Set_Simd_u8_16_0(tag, pattern);
    let mut matches: i32 = 0;
    let mut submatches = Zero_Simd_u8_16_0(tag);
    let mut last_match_block: *const u8 = std::ptr::null::<u8>();
    let mut last_match_vec = rt::room!(Mask128_u8_16);
    let mut block: *const u8 = subject.data().offset(start_index as isize);
    let end: *const u8 = subject.data().offset(subject.length() as isize);
    // ReduceSum is expensive, so we gather matches into a vector. max_count is
    // the maximum number of matches we can count in the vector before it
    // overflows.
    let max_count = u8::MAX as i32;
    while RegExpMatchGlobalAtom_OneCharPattern_u8_u8_stride.wrapping_mul(max_count as usize)
        <= rt::ptr_diff(end, block) as usize
    {
        let mut i: i32 = 0;
        while i < max_count {
            let input = LoadU_Simd_u8_16_0(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = Eq_Vec128_u8_16(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = Sub_Vec128_u8_16(submatches, VecFromMask_Simd_u8_16_0(tag, match_));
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
        submatches = Zero_Simd_u8_16_0(tag);
    }
    while RegExpMatchGlobalAtom_OneCharPattern_u8_u8_stride <= rt::ptr_diff(end, block) as usize {
        let input = LoadU_Simd_u8_16_0(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = Eq_Vec128_u8_16(input, mask);
        submatches = Sub_Vec128_u8_16(submatches, VecFromMask_Simd_u8_16_0(tag, match_));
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
    subject: Vector_const_u16,
    pattern: u8,
    start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: DisallowGarbageCollection,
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
    let tag = rt::room!(Simd_u16_8_0);
    // We need a wider tag to avoid overflows on lanes when summing up submatches.
    let sum_tag = rt::room!(Simd_u32_4_0);
    // Subtle: the valid variants are {SChar,PChar} in:
    // {uint8_t,uint8_t}, {uc16,uc16}, {uc16,uint8_t}. In the latter case,
    // we cast the uint8_t pattern to uc16 for the comparison.
    let mask = Set_Simd_u16_8_0(tag, pattern as u16);
    let mut matches: i32 = 0;
    let mut submatches = Zero_Simd_u16_8_0(tag);
    let mut last_match_block: *const u16 = std::ptr::null::<u16>();
    let mut last_match_vec = rt::room!(Mask128_u16_8);
    let mut block: *const u16 = subject.data().offset(start_index as isize);
    let end: *const u16 = subject.data().offset(subject.length() as isize);
    // ReduceSum is expensive, so we gather matches into a vector. max_count is
    // the maximum number of matches we can count in the vector before it
    // overflows.
    let max_count = u16::MAX as i32;
    while RegExpMatchGlobalAtom_OneCharPattern_u16_u8_stride.wrapping_mul(max_count as usize)
        <= rt::ptr_diff(end, block) as usize
    {
        let mut i: i32 = 0;
        while i < max_count {
            let input = LoadU_Simd_u16_8_0(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = Eq_Vec128_u16_8(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = Sub_Vec128_u16_8(submatches, VecFromMask_Simd_u16_8_0(tag, match_));
            if !AllFalse_Simd_u16_8_0(tag, match_) {
                last_match_block = block;
                last_match_vec = match_;
            }
            i = i.wrapping_add(1);
            block = block.add(RegExpMatchGlobalAtom_OneCharPattern_u16_u8_stride);
        }
        // SumsOf2 promotes the sum of 2 consecutive lanes into a wider lane.
        let promoted_submatches = SumsOf2_Vec128_u16_8(submatches);
        // Wider lane sums can be reduces without overflows.
        matches = (matches as u32).wrapping_add(ReduceSum_Simd_u32_4_0(sum_tag, promoted_submatches)) as i32;
        submatches = Zero_Simd_u16_8_0(tag);
    }
    while RegExpMatchGlobalAtom_OneCharPattern_u16_u8_stride <= rt::ptr_diff(end, block) as usize {
        let input = LoadU_Simd_u16_8_0(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = Eq_Vec128_u16_8(input, mask);
        submatches = Sub_Vec128_u16_8(submatches, VecFromMask_Simd_u16_8_0(tag, match_));
        if !AllFalse_Simd_u16_8_0(tag, match_) {
            last_match_block = block;
            last_match_vec = match_;
        }
        block = block.add(RegExpMatchGlobalAtom_OneCharPattern_u16_u8_stride);
    }
    let promoted_submatches = SumsOf2_Vec128_u16_8(submatches);
    matches = (matches as u32).wrapping_add(ReduceSum_Simd_u32_4_0(sum_tag, promoted_submatches)) as i32;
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
    subject: Vector_const_u16,
    pattern: u16,
    start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: DisallowGarbageCollection,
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
    let tag = rt::room!(Simd_u16_8_0);
    // We need a wider tag to avoid overflows on lanes when summing up submatches.
    let sum_tag = rt::room!(Simd_u32_4_0);
    // Subtle: the valid variants are {SChar,PChar} in:
    // {uint8_t,uint8_t}, {uc16,uc16}, {uc16,uint8_t}. In the latter case,
    // we cast the uint8_t pattern to uc16 for the comparison.
    let mask = Set_Simd_u16_8_0(tag, pattern);
    let mut matches: i32 = 0;
    let mut submatches = Zero_Simd_u16_8_0(tag);
    let mut last_match_block: *const u16 = std::ptr::null::<u16>();
    let mut last_match_vec = rt::room!(Mask128_u16_8);
    let mut block: *const u16 = subject.data().offset(start_index as isize);
    let end: *const u16 = subject.data().offset(subject.length() as isize);
    // ReduceSum is expensive, so we gather matches into a vector. max_count is
    // the maximum number of matches we can count in the vector before it
    // overflows.
    let max_count = u16::MAX as i32;
    while RegExpMatchGlobalAtom_OneCharPattern_u16_u16_stride.wrapping_mul(max_count as usize)
        <= rt::ptr_diff(end, block) as usize
    {
        let mut i: i32 = 0;
        while i < max_count {
            let input = LoadU_Simd_u16_8_0(tag, block);
            // TODO(floitsch): use an operator for the comparison when it is available
            // on RISC-V.
            let match_ = Eq_Vec128_u16_8(input, mask);
            // Lanes with matches have all bits set, so we subtract to increase the
            // count by 1.
            submatches = Sub_Vec128_u16_8(submatches, VecFromMask_Simd_u16_8_0(tag, match_));
            if !AllFalse_Simd_u16_8_0(tag, match_) {
                last_match_block = block;
                last_match_vec = match_;
            }
            i = i.wrapping_add(1);
            block = block.add(RegExpMatchGlobalAtom_OneCharPattern_u16_u16_stride);
        }
        // SumsOf2 promotes the sum of 2 consecutive lanes into a wider lane.
        let promoted_submatches = SumsOf2_Vec128_u16_8(submatches);
        // Wider lane sums can be reduces without overflows.
        matches = (matches as u32).wrapping_add(ReduceSum_Simd_u32_4_0(sum_tag, promoted_submatches)) as i32;
        submatches = Zero_Simd_u16_8_0(tag);
    }
    while RegExpMatchGlobalAtom_OneCharPattern_u16_u16_stride <= rt::ptr_diff(end, block) as usize {
        let input = LoadU_Simd_u16_8_0(tag, block);
        // TODO(floitsch): use an operator for the comparison when it is available
        // on RISC-V.
        let match_ = Eq_Vec128_u16_8(input, mask);
        submatches = Sub_Vec128_u16_8(submatches, VecFromMask_Simd_u16_8_0(tag, match_));
        if !AllFalse_Simd_u16_8_0(tag, match_) {
            last_match_block = block;
            last_match_vec = match_;
        }
        block = block.add(RegExpMatchGlobalAtom_OneCharPattern_u16_u16_stride);
    }
    let promoted_submatches = SumsOf2_Vec128_u16_8(submatches);
    matches = (matches as u32).wrapping_add(ReduceSum_Simd_u32_4_0(sum_tag, promoted_submatches)) as i32;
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

pub const RegExpMatchGlobalAtom_OneCharPattern_u16_u16_stride: usize = 8;

pub const RegExpMatchGlobalAtom_OneCharPattern_u16_u8_stride: usize = 8;

#[inline]
pub unsafe fn AdvanceStringIndex_u8(subject: Vector_const_u8, index: i32, is_unicode: bool) -> i32 {
    let subject_length: i32 = subject.length();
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
pub unsafe fn AdvanceStringIndex_u16(subject: Vector_const_u16, index: i32, is_unicode: bool) -> i32 {
    let subject_length: i32 = subject.length();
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
    subject: Vector_const_u8,
    pattern: Vector_const_u8,
    is_unicode: bool,
    mut start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: DisallowGarbageCollection,
) {
    let pattern_length: i32 = pattern.length();
    let mut search = StringSearch_u8_u8::new(isolate, pattern);
    let mut found_at_index: i32 = 0;
    loop {
        found_at_index = StringSearch_u8_u8::Search(&raw mut search, subject, start_index);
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
    subject: Vector_const_u8,
    pattern: Vector_const_u16,
    is_unicode: bool,
    mut start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: DisallowGarbageCollection,
) {
    let pattern_length: i32 = pattern.length();
    let mut search = StringSearch_u16_u8::new(isolate, pattern);
    let mut found_at_index: i32 = 0;
    loop {
        found_at_index = StringSearch_u16_u8::Search(&raw mut search, subject, start_index);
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
    subject: Vector_const_u16,
    pattern: Vector_const_u8,
    is_unicode: bool,
    mut start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: DisallowGarbageCollection,
) {
    let pattern_length: i32 = pattern.length();
    let mut search = StringSearch_u8_u16::new(isolate, pattern);
    let mut found_at_index: i32 = 0;
    loop {
        found_at_index = StringSearch_u8_u16::Search(&raw mut search, subject, start_index);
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
    subject: Vector_const_u16,
    pattern: Vector_const_u16,
    is_unicode: bool,
    mut start_index: i32,
    number_of_matches: *mut u32,
    last_match_index: *mut i32,
    no_gc: DisallowGarbageCollection,
) {
    let pattern_length: i32 = pattern.length();
    let mut search = StringSearch_u16_u16::new(isolate, pattern);
    let mut found_at_index: i32 = 0;
    loop {
        found_at_index = StringSearch_u16_u16::Search(&raw mut search, subject, start_index);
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
    no_gc: DisallowGarbageCollection,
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegExpMatchGlobalAtom(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpMatchGlobalAtom(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let regexp_handle = DirectHandle_JSRegExp::new_JSRegExp(RuntimeArguments::at_JSRegExp(&raw const args, 0));
    let subject_handle = DirectHandle_String_::new_String_(String_::Flatten_String__Handle(
        isolate,
        RuntimeArguments::at_String_(&raw const args, 1),
        allocation_type::kYoung,
    ));
    let data_handle = DirectHandle_AtomRegExpData::new_AtomRegExpData(SbxCast_AtomRegExpData_6e95(
        TrustedCast_TrustedObject_Object_Handle(
            RuntimeArguments::at_Object(&raw const args, 2),
            SourceLocation::CurrentIfDebug(),
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    // Initialized below.
    let mut pattern_handle = DirectHandle_String_::new();
    let mut pattern_length: i32 = 0;
    let mut number_of_matches: u32 = 0;
    let mut last_match_index: i32 = -1;
    {
        let no_gc = DisallowGarbageCollection::new();
        let regexp: Tagged_JSRegExp = regexp_handle.op_deref();
        let subject: Tagged_String_ = subject_handle.op_deref();
        let pattern = AtomRegExpData::pattern(data_handle.op_arrow().op_arrow().op_arrow());
        pattern_handle = direct_handle_String_(pattern, isolate);
        pattern_length = String_::length(pattern.op_arrow()) as i32;
        // Reset lastIndex (the final state after this call is always 0).
        JSRegExp::set_last_index(
            regexp.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            SKIP_WRITE_BARRIER,
        );
        // Caching.
        let mut start_index: i32 = 0;
        if ResultsCache_MatchGlobalAtom::TryGet(
            isolate,
            subject,
            pattern,
            &raw mut number_of_matches,
            &raw mut last_match_index,
        ) {
            start_index = last_match_index.wrapping_add(pattern_length);
        }
        let is_unicode: bool =
            base_op_and_Flags_Flag_u32_ref_Flag_013a6(JSRegExp::flags(regexp.op_arrow()), JSRegExp::kUnicode).to_u32()
                != 0;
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
        // Caching.
        ResultsCache_MatchGlobalAtom::TryInsert(isolate, subject, pattern, number_of_matches, last_match_index);
    }
    // Update the LastMatchInfo.
    let mut match_indices: [i32; 2] = [last_match_index, last_match_index.wrapping_add(pattern_length)];
    let last_match_info = DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate));
    RegExp::SetLastMatchInfo(
        isolate,
        last_match_info,
        subject_handle,
        __RT_impl_Runtime_RegExpMatchGlobalAtom_kNumberOfCaptures,
        &raw mut match_indices as *mut i32,
    );
    // Create the result array.
    let elems = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        number_of_matches,
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    let dst_slot = TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
        elems.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object
    );
    MemsetTagged_CompressedObjectSlot(
        dst_slot.base,
        Tagged_MaybeObject::new_String_(pattern_handle.op_deref()),
        number_of_matches as usize,
    );
    if !HeapLayout::InReadOnlySpace(pattern_handle.op_deref().base) {
        WriteBarrier::ForRange_CompressedObjectSlot(
            Isolate::heap(isolate),
            elems.op_deref().base,
            dst_slot,
            dst_slot.base.op_add(number_of_matches),
        );
    }
    let result = DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements_u32(
        Isolate::factory(isolate),
        DirectHandle_FixedArrayBase::new_FixedArray(elems),
        TERMINAL_FAST_ELEMENTS_KIND,
        number_of_matches,
        allocation_type::kYoung,
    ));
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

// Update the LastMatchInfo.
pub const __RT_impl_Runtime_RegExpMatchGlobalAtom_kNumberOfCaptures: i32 = 0;
