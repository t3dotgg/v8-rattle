// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segments-inl.h, src/objects/js-segments.cc, src/objects/js-segments.h

use crate::imports::getChar32Start;
use crate::include::v8_internal::kIcuBreakIteratorTag;
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_BreakIterator;
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIterator_vtable};
use crate::lib::third_party::icu::source::common::unicode::ubrk::{
    UBRK_WORD_IDEO, UBRK_WORD_IDEO_LIMIT, UBRK_WORD_KANA, UBRK_WORD_KANA_LIMIT, UBRK_WORD_LETTER,
    UBRK_WORD_LETTER_LIMIT, UBRK_WORD_NUMBER, UBRK_WORD_NUMBER_LIMIT,
};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::src::base::bit_field::{BitField_i32_0_2, base_kShift_185f4};
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::copies::lib::__memory::shared_ptr::make_shared_adca;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_Number, Handle, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::intl_objects::{IcuBreakIteratorWithText, Intl};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_segment_iterator::{JSSegmentDataObject, JSSegmentDataObjectWithIsWordLike};
use crate::src::objects::js_segmenter::{JSSegmenter, JSSegmenter_Granularity, js_segmenter_granularity};
use crate::src::objects::managed::{CppGCManaged, CppGCManaged_Ptr, Managed, Managed_Ptr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};

impl JSSegments {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// SegmentIterator accessors.
    #[inline]
    pub unsafe fn icu_iterator_with_text(
        this: *const Self,
    ) -> internal_Tagged_c3d49<CppGCManaged<IcuBreakIteratorWithText>> {
        internal_Cast_T_SourceLocation_520_d1ea1::<
            CppGCManaged<IcuBreakIteratorWithText>,
            CppGCManaged<IcuBreakIteratorWithText>,
        >((*this).icu_iterator_with_text_.internal_load_const_2c95f(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_iterator_with_text(
        this: *mut Self,
        value: internal_Tagged_c3d49<CppGCManaged<IcuBreakIteratorWithText>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_iterator_with_text_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_string(this: *const Self) -> internal_Tagged_c3d49<String_> {
        (*this).raw_string_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_raw_string(this: *mut Self, value: internal_Tagged_c3d49<String_>, mode: WriteBarrierMode) {
        <TaggedMember<String_>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).raw_string_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSSegments_Flags { (*this).flags_.internal_load_const_f7163() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSSegments_Flags) {
        SmiBitFieldMember::<JSSegments_Flags>::internal_store_Flags_2ba38(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_granularity(this: *mut Self, granularity: JSSegmenter_Granularity) {
        Self::set_flags(this, Self::flags(this).with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(this: *const Self) -> JSSegmenter_Granularity { Self::flags(this).granularity() }

    /// https://tc39.es/ecma402/#sec-createsegmentsobject
    pub unsafe fn Create(
        isolate: *mut Isolate,
        segmenter: DirectHandle<JSSegmenter>,
        mut string: DirectHandle<String_>,
    ) -> MaybeDirectHandle<Self> {
        let mut cloned_iterator: unique_ptr_BreakIterator = {
            rt::temp!(t_2, Managed_Ptr<BreakIterator>);
            *t_2.p() = Managed::<BreakIterator>::ptr::<{ kIcuBreakIteratorTag }>(
                JSSegmenter::icu_break_iterator(segmenter.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow(),
            );
            let this_1 = Managed_Ptr::<BreakIterator>::op_arrow(t_2.live()) as *const BreakIterator;
            unique_ptr_BreakIterator::new_165(((**(this_1 as *const *const BreakIterator_vtable)).clone)(this_1))
        };
        let _cloned_iterator = rt::guard(&raw mut cloned_iterator);
        let mut iterator_with_text = make_shared_adca(isolate, &raw mut cloned_iterator, &raw mut string);
        let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
        let managed = DirectHandle::<CppGCManaged<IcuBreakIteratorWithText>>::internal_new_T_674_f08ef(
            CppGCManaged::<IcuBreakIteratorWithText>::Create_shared_ptr_IcuBreakIteratorWithText(
                isolate,
                0,
                <shared_ptr<IcuBreakIteratorWithText>>::__Cr_new_T_d58d3(iterator_with_text),
                allocation_type::kYoung,
            ),
        );
        // 1. Let internalSlotsList be « [[SegmentsSegmenter]], [[SegmentsString]] ».
        // 2. Let segments be ! ObjectCreate(%Segments.prototype%, internalSlotsList).
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::intl_segments_map(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            isolate,
        );
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let segments =
            internal_Cast_T_SourceLocation_520_cef79::<JSObject, Self>(result, SourceLocation::CurrentIfDebug());
        Self::set_flags(segments.op_arrow().internal_op_arrow_const_e867b().op_arrow(), JSSegments_Flags::new(0));
        // 3. Set segments.[[SegmentsSegmenter]] to segmenter.
        Self::set_icu_iterator_with_text(
            segments.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_granularity(
            segments.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            JSSegmenter::granularity(segmenter.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        // 4. Set segments.[[SegmentsString]] to string.
        Self::set_raw_string(
            segments.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            string.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // 5. Return segments.
        MaybeDirectHandle::<Self>::new_T_259::<Self>(segments)
    }

    /// https://tc39.es/ecma402/#sec-%segmentsprototype%.containing
    pub unsafe fn Containing(
        isolate: *mut Isolate,
        segments: DirectHandle<Self>,
        n_double: f64,
    ) -> MaybeDirectHandle<Object> {
        let mut iterator_with_text = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
            { TypeIdForManaged::<IcuBreakIteratorWithText>::internal_value_a8327 },
        >(
            Self::icu_iterator_with_text(segments.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
        // 5. Let len be the length of string.
        let unicode_string = IcuBreakIteratorWithText::text(CppGCManaged_Ptr::<IcuBreakIteratorWithText>::op_arrow(
            &raw mut iterator_with_text,
        )) as *const UnicodeString;
        let len = UnicodeString::length(unicode_string);
        // 7. If n < 0 or n ≥ len, return undefined.
        if n_double < 0.0 || n_double >= len as f64 {
            return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let mut n: i32 = rt::f64_to_i32(n_double);
        // n may point to the surrogate tail- adjust it back to the lead.
        n = getChar32Start(unicode_string, n);
        let break_iterator = IcuBreakIteratorWithText::iterator(
            CppGCManaged_Ptr::<IcuBreakIteratorWithText>::op_arrow(&raw mut iterator_with_text),
        );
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
        MaybeDirectHandle::<Object>::new_T_267::<JSSegmentDataObject>(Self::CreateSegmentDataObject(
            isolate,
            Self::granularity(segments.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            break_iterator,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                Self::raw_string(segments.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ),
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
    /// https://tc39.es/ecma402/#sec-createsegmentdataobject
    pub unsafe fn CreateSegmentDataObject(
        isolate: *mut Isolate,
        granularity: JSSegmenter_Granularity,
        break_iterator: *mut BreakIterator,
        input_string: DirectHandle<String_>,
        unicode_string: *const UnicodeString,
        start_index: i32,
        end_index: i32,
    ) -> MaybeDirectHandle<JSSegmentDataObject> {
        let factory = Isolate::factory(isolate);
        // 1. Let len be the length of string.
        // 2. Assert: startIndex ≥ 0.
        // 3. Assert: endIndex ≤ len.
        // 4. Assert: startIndex < endIndex.
        // 5. Let result be ! ObjectCreate(%ObjectPrototype%).
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            if granularity == js_segmenter_granularity::WORD {
                Context::intl_segment_data_object_wordlike_map(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
            } else {
                Context::intl_segment_data_object_map(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
            },
            isolate,
        );
        let result =
            DirectHandle::<JSSegmentDataObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSObject,
                JSSegmentDataObject,
            >(
                Factory::NewJSObjectFromMap(
                    factory,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        // 6. Let segment be the String value equal to the substring of string
        // consisting of the code units at indices startIndex (inclusive) through
        // endIndex (exclusive).
        let mut segment = DirectHandle::<String_>::new();
        if !Intl::ToString_i32(isolate, unicode_string, start_index, end_index)
            .internal_To_T_const_289_0bbc7(&raw mut segment)
        {
            return MaybeDirectHandle::<JSSegmentDataObject>::new_NullMaybeType(kNullMaybe);
        }
        let index = DirectHandle_Number::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewNumberFromInt_0(
            factory as *mut FactoryBase<Factory>,
            start_index,
        ));
        // 7. Perform ! CreateDataPropertyOrThrow(result, "segment", segment).
        let raw = internal_Cast_T_SourceLocation_520_d1ea1::<JSSegmentDataObject, JSSegmentDataObject>(
            result.internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        );
        JSSegmentDataObject::set_segment(raw.op_arrow(), segment.internal_op_deref_const_6bcd5(), UPDATE_WRITE_BARRIER);
        // 8. Perform ! CreateDataPropertyOrThrow(result, "index", startIndex).
        JSSegmentDataObject::set_index(raw.op_arrow(), index.internal_op_deref_const_8c205(), UPDATE_WRITE_BARRIER);
        // 9. Perform ! CreateDataPropertyOrThrow(result, "input", string).
        JSSegmentDataObject::set_input(
            raw.op_arrow(),
            input_string.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // 10. Let granularity be segmenter.[[SegmenterGranularity]].
        // 11. If granularity is "word", then
        if granularity == js_segmenter_granularity::WORD {
            // a. Let isWordLike be a Boolean value indicating whether the segment in
            //    string is "word-like" according to locale segmenter.[[Locale]].
            let is_word_like = DirectHandle::<Boolean>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                    factory as *mut FactoryBase<Factory>,
                    CurrentSegmentIsWordLike(break_iterator),
                ),
            );
            // b. Perform ! CreateDataPropertyOrThrow(result, "isWordLike", isWordLike).
            JSSegmentDataObjectWithIsWordLike::set_is_word_like(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSSegmentDataObject, JSSegmentDataObjectWithIsWordLike>(
                    raw,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                is_word_like.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        }
        MaybeDirectHandle::<JSSegmentDataObject>::new_T_259::<JSSegmentDataObject>(result)
    }

    pub unsafe fn GranularityAsString(this: *const Self, isolate: *mut Isolate) -> Handle<String_> {
        JSSegmenter::GetGranularityString(isolate, Self::granularity(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegments {
    pub base: JSObject,
    pub icu_iterator_with_text_: TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>,
    pub raw_string_: TaggedMember<String_>,
    pub flags_: SmiBitFieldMember<JSSegments_Flags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegments_Flags {
    pub base: BitFieldGroup<JSSegments_Flags, u32>,
}

impl JSSegments_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenter_Granularity {
        self.base.internal_get_const_64_83e79::<0, 2, { BitField_i32_0_2::base_kMask_1488b }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenter_Granularity) -> Self {
        self.base.internal_with_BitField_Granularity_0_2_Granularity_const_70_6c3ff(value)
    }
}

impl JSSegments {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
