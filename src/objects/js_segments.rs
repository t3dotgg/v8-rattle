// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segments-inl.h, src/objects/js-segments.cc, src/objects/js-segments.h

use crate::imports::getChar32Start;
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::{make_shared_adca, shared_ptr_IcuBreakIteratorWithText};
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIterator_vtable};
use crate::lib::third_party::icu::source::common::unicode::ubrk::{
    UBRK_WORD_IDEO, UBRK_WORD_IDEO_LIMIT, UBRK_WORD_KANA, UBRK_WORD_KANA_LIMIT, UBRK_WORD_LETTER,
    UBRK_WORD_LETTER_LIMIT, UBRK_WORD_NUMBER, UBRK_WORD_NUMBER_LIMIT,
};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_BreakIterator;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Boolean, DirectHandle_JSObject, DirectHandle_JSSegmentDataObject, DirectHandle_JSSegmenter,
    DirectHandle_JSSegments, DirectHandle_Map, DirectHandle_Number, DirectHandle_String_, DirectHandle_c2b5,
    Handle_String_, direct_handle_String_,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_JSSegmentDataObject, MaybeDirectHandle_JSSegments,
    MaybeDirectHandle_Object, kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_1d110;
use crate::src::objects::casting::{Cast_017b, Cast_1e84, Cast_882c, Cast_JSSegments_JSObject_DirectHandle, Cast_cffd};
use crate::src::objects::contexts::Context;
use crate::src::objects::intl_objects::{IcuBreakIteratorWithText, Intl};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_segment_iterator::{JSSegmentDataObject, JSSegmentDataObjectWithIsWordLike};
use crate::src::objects::js_segmenter::{JSSegmenter, JSSegmenter_Granularity, js_segmenter_granularity};
use crate::src::objects::managed::{
    CppGCManaged_IcuBreakIteratorWithText, CppGCManaged_IcuBreakIteratorWithText_Ptr, Managed_BreakIterator,
    Managed_BreakIterator_Ptr,
};
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::tagged::{Tagged_99ae, Tagged_String_};
use crate::src::objects::tagged_field::{TaggedMember_String_, TaggedMember_e0a6, internal_SmiBitFieldMember_Flags_538e1};

impl JSSegments {
    #[inline]
    pub unsafe fn icu_iterator_with_text(this: *const Self) -> Tagged_99ae {
        Cast_882c((*this).icu_iterator_with_text_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_iterator_with_text(this: *mut Self, value: Tagged_99ae, mode: WriteBarrierMode) {
        TaggedMember_e0a6::store(
            &raw mut (*this).icu_iterator_with_text_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_string(this: *const Self) -> Tagged_String_ { (*this).raw_string_.load() }

    #[inline]
    pub unsafe fn set_raw_string(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).raw_string_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSSegments_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSSegments_Flags) {
        internal_SmiBitFieldMember_Flags_538e1::store(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_granularity(this: *mut Self, granularity: JSSegmenter_Granularity) {
        Self::set_flags(this, Self::flags(this).with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(this: *const Self) -> JSSegmenter_Granularity { Self::flags(this).granularity() }

    // https://tc39.es/ecma402/#sec-createsegmentsobject
    pub unsafe fn Create(
        mut isolate: *mut Isolate,
        segmenter: DirectHandle_JSSegmenter,
        mut string: DirectHandle_String_,
    ) -> MaybeDirectHandle_JSSegments {
        let mut cloned_iterator: unique_ptr_BreakIterator = {
            rt::temp!(t_2, Managed_BreakIterator_Ptr);
            *t_2.p() = Managed_BreakIterator::ptr(
                JSSegmenter::icu_break_iterator(segmenter.op_arrow().op_arrow().op_arrow()).op_arrow(),
            );
            let this_1 = Managed_BreakIterator_Ptr::op_arrow(t_2.live()) as *const BreakIterator;
            unique_ptr_BreakIterator::new_default_delete_BreakIterator_0_BreakIterator_ptr(((**(this_1
                as *const *const BreakIterator_vtable))
                .clone)(
                this_1
            ))
        };
        let _cloned_iterator = rt::guard(&raw mut cloned_iterator);
        let mut iterator_with_text = make_shared_adca(&raw mut isolate, &raw mut cloned_iterator, &raw mut string);
        let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
        let managed = DirectHandle_c2b5::new_4863(CppGCManaged_IcuBreakIteratorWithText::Create(
            isolate,
            0,
            shared_ptr_IcuBreakIteratorWithText::__Cr_new_shared_ptr_IcuBreakIteratorWithText_ref_94282(
                iterator_with_text,
            ),
            allocation_type::kYoung,
        ));
        // 1. Let internalSlotsList be « [[SegmentsSegmenter]], [[SegmentsString]] ».
        // 2. Let segments be ! ObjectCreate(%Segments.prototype%, internalSlotsList).
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::intl_segments_map(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
            isolate,
        );
        let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let segments = Cast_JSSegments_JSObject_DirectHandle(result, SourceLocation::CurrentIfDebug());
        Self::set_flags(segments.op_arrow().op_arrow().op_arrow(), JSSegments_Flags::new(0));
        // 3. Set segments.[[SegmentsSegmenter]] to segmenter.
        Self::set_icu_iterator_with_text(
            segments.op_arrow().op_arrow().op_arrow(),
            managed.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_granularity(
            segments.op_arrow().op_arrow().op_arrow(),
            JSSegmenter::granularity(segmenter.op_arrow().op_arrow().op_arrow()),
        );
        // 4. Set segments.[[SegmentsString]] to string.
        Self::set_raw_string(segments.op_arrow().op_arrow().op_arrow(), string.op_deref(), UPDATE_WRITE_BARRIER);
        // 5. Return segments.
        MaybeDirectHandle_JSSegments::new_JSSegments(segments)
    }

    // https://tc39.es/ecma402/#sec-%segmentsprototype%.containing
    pub unsafe fn Containing(
        isolate: *mut Isolate,
        segments: DirectHandle_JSSegments,
        n_double: f64,
    ) -> MaybeDirectHandle_Object {
        let mut iterator_with_text = CppGCManaged_IcuBreakIteratorWithText::ptr(
            Self::icu_iterator_with_text(segments.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
        // 5. Let len be the length of string.
        let unicode_string: *const UnicodeString = IcuBreakIteratorWithText::text(
            CppGCManaged_IcuBreakIteratorWithText_Ptr::op_arrow(&raw mut iterator_with_text),
        );
        let len = UnicodeString::length(unicode_string);
        // 7. If n < 0 or n ≥ len, return undefined.
        if n_double < 0.0 || n_double >= len as f64 {
            return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        let mut n: i32 = rt::f64_to_i32(n_double);
        // n may point to the surrogate tail- adjust it back to the lead.
        n = getChar32Start(unicode_string, n);
        let break_iterator = IcuBreakIteratorWithText::iterator(CppGCManaged_IcuBreakIteratorWithText_Ptr::op_arrow(
            &raw mut iterator_with_text,
        ));
        // 8. Let startIndex be ! FindBoundary(segmenter, string, n, before).
        let start_index: i32 =
            if ((**(break_iterator as *const *const BreakIterator_vtable)).isBoundary)(break_iterator, n) != 0 {
                n
            } else {
                ((**(break_iterator as *const *const BreakIterator_vtable)).preceding)(break_iterator, n)
            };
        // 9. Let endIndex be ! FindBoundary(segmenter, string, n, after).
        let end_index: i32 = ((**(break_iterator as *const *const BreakIterator_vtable)).following)(break_iterator, n);
        // 10. Return ! CreateSegmentDataObject(segmenter, string, startIndex,
        // endIndex).
        MaybeDirectHandle_Object::new_JSSegmentDataObject(Self::CreateSegmentDataObject(
            isolate,
            Self::granularity(segments.op_arrow().op_arrow().op_arrow()),
            break_iterator,
            direct_handle_String_(Self::raw_string(segments.op_arrow().op_arrow().op_arrow()), isolate),
            unicode_string,
            start_index,
            end_index,
        ))
    }
}

pub unsafe fn CurrentSegmentIsWordLike(break_iterator: *mut BreakIterator) -> bool {
    let rule_status: i32 = ((**(break_iterator as *const *const BreakIterator_vtable)).getRuleStatus)(break_iterator);
    (rule_status >= UBRK_WORD_NUMBER as i32 && rule_status < UBRK_WORD_NUMBER_LIMIT as i32)
        || (rule_status >= UBRK_WORD_LETTER as i32 && rule_status < UBRK_WORD_LETTER_LIMIT as i32)
        || (rule_status >= UBRK_WORD_KANA as i32 && rule_status < UBRK_WORD_KANA_LIMIT as i32)
        || (rule_status >= UBRK_WORD_IDEO as i32 && rule_status < UBRK_WORD_IDEO_LIMIT as i32)
}

impl JSSegments {
    // https://tc39.es/ecma402/#sec-createsegmentdataobject
    pub unsafe fn CreateSegmentDataObject(
        isolate: *mut Isolate,
        granularity: JSSegmenter_Granularity,
        break_iterator: *mut BreakIterator,
        input_string: DirectHandle_String_,
        unicode_string: *const UnicodeString,
        start_index: i32,
        end_index: i32,
    ) -> MaybeDirectHandle_JSSegmentDataObject {
        let factory = Isolate::factory(isolate);
        // 5. Let result be ! ObjectCreate(%ObjectPrototype%).
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            if granularity == js_segmenter_granularity::WORD {
                Context::intl_segment_data_object_wordlike_map(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                )
            } else {
                Context::intl_segment_data_object_map(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                )
            },
            isolate,
        );
        let result = DirectHandle_JSSegmentDataObject::new_JSSegmentDataObject(Cast_cffd(
            Factory::NewJSObjectFromMap(
                factory,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        // 6. Let segment be the String value equal to the substring of string
        // consisting of the code units at indices startIndex (inclusive) through
        // endIndex (exclusive).
        let mut segment = DirectHandle_String_::new();
        if !Intl::ToString_i32(isolate, unicode_string, start_index, end_index).To_String_(&raw mut segment) {
            return MaybeDirectHandle_JSSegmentDataObject::new(kNullMaybe);
        }
        let index = DirectHandle_Number::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            factory as *mut FactoryBase_Factory,
            start_index,
        ));
        // 7. Perform ! CreateDataPropertyOrThrow(result, "segment", segment).
        let raw = Cast_1e84(result.op_deref(), SourceLocation::CurrentIfDebug());
        JSSegmentDataObject::set_segment(raw.op_arrow(), segment.op_deref(), UPDATE_WRITE_BARRIER);
        // 8. Perform ! CreateDataPropertyOrThrow(result, "index", startIndex).
        JSSegmentDataObject::set_index(raw.op_arrow(), index.op_deref(), UPDATE_WRITE_BARRIER);
        // 9. Perform ! CreateDataPropertyOrThrow(result, "input", string).
        JSSegmentDataObject::set_input(raw.op_arrow(), input_string.op_deref(), UPDATE_WRITE_BARRIER);
        // 10. Let granularity be segmenter.[[SegmenterGranularity]].
        // 11. If granularity is "word", then
        if granularity == js_segmenter_granularity::WORD {
            // a. Let isWordLike be a Boolean value indicating whether the segment in
            //    string is "word-like" according to locale segmenter.[[Locale]].
            let is_word_like = DirectHandle_Boolean::new_Boolean(FactoryBase_Factory::ToBoolean(
                factory as *mut FactoryBase_Factory,
                CurrentSegmentIsWordLike(break_iterator),
            ));
            // b. Perform ! CreateDataPropertyOrThrow(result, "isWordLike", isWordLike).
            JSSegmentDataObjectWithIsWordLike::set_is_word_like(
                Cast_017b(raw, SourceLocation::CurrentIfDebug()).op_arrow(),
                is_word_like.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        MaybeDirectHandle_JSSegmentDataObject::new_JSSegmentDataObject(result)
    }

    pub unsafe fn GranularityAsString(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        JSSegmenter::GetGranularityString(isolate, Self::granularity(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegments {
    pub base: JSObject,
    pub icu_iterator_with_text_: TaggedMember_e0a6,
    pub raw_string_: TaggedMember_String_,
    pub flags_: internal_SmiBitFieldMember_Flags_538e1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegments_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_1d110,
}

impl JSSegments_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_1d110::new(p1) } }

    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenter_Granularity { self.base.get_BitField_Granularity_0_2() }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenter_Granularity) -> Self {
        self.base.with_BitField_Granularity_0_2(value)
    }
}

impl JSSegments {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
