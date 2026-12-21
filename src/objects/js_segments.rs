// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segments-inl.h, src/objects/js-segments.cc, src/objects/js-segments.h

use crate::imports::get_char32_start;
use crate::lib::memory::{default_delete, make_shared_with_3_args, shared_ptr, unique_ptr};
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIteratorVtable};
use crate::lib::third_party::icu::source::common::unicode::ubrk::{
    UBRK_WORD_IDEO, UBRK_WORD_IDEO_LIMIT, UBRK_WORD_KANA, UBRK_WORD_KANA_LIMIT, UBRK_WORD_LETTER,
    UBRK_WORD_LETTER_LIMIT, UBRK_WORD_NUMBER, UBRK_WORD_NUMBER_LIMIT,
};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::src::base::bit_field::BitField;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::execution::isolate::{Isolate, assign_return_on_exception};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::intl_objects::{IcuBreakIteratorWithText, Intl};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_segment_iterator::{JSSegmentDataObject, JSSegmentDataObjectWithIsWordLike};
use crate::src::objects::js_segmenter::{JSSegmenter, JSSegmenterGranularity};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, ManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::Number;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegments {
    pub base: JSObject,
    pub icu_iterator_with_text: TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>,
    pub raw_string: TaggedMember<String>,
    pub flags: SmiBitFieldMember<JSSegmentsFlags>,
}

rt::derives!(JSSegments, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentsFlags {
    pub base: BitFieldGroup<JSSegmentsFlags, u32>,
}

rt::derives!(JSSegmentsFlags, base: BitFieldGroup<JSSegmentsFlags, u32>);

impl JSSegmentsFlags {
    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenterGranularity { self.get::<JSSegmenterGranularity, 0, 2, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenterGranularity) -> Self {
        self.with::<JSSegmenterGranularity, 0, 2, { <BitField<JSSegmenterGranularity, 0, 2>>::MASK_JS_SEGMENTER_GRANULARITY }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

rt::forward!(JSSegmentsFlags as New<u32>: new(p1: u32) -> Self = Self::new);

impl JSSegments {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// SegmentIterator accessors.
    #[inline]
    pub unsafe fn icu_iterator_with_text(&self) -> Tagged<CppGCManaged<IcuBreakIteratorWithText>> {
        cast::<CppGCManaged<IcuBreakIteratorWithText>, CppGCManaged<IcuBreakIteratorWithText>, _, _>(
            self.icu_iterator_with_text.load(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_iterator_with_text(
        &self,
        value: Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
        mode: WriteBarrierMode,
    ) {
        self.icu_iterator_with_text.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn raw_string(&self) -> Tagged<String> { self.raw_string.load() }

    #[inline]
    pub unsafe fn set_raw_string(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.raw_string.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> JSSegmentsFlags { self.flags.load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: JSSegmentsFlags) { self.flags.store(value); }

    #[inline]
    pub unsafe fn set_granularity(&self, granularity: JSSegmenterGranularity) {
        self.set_flags(self.flags().with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(&self) -> JSSegmenterGranularity { self.flags().granularity() }

    /// https://tc39.es/ecma402/#sec-createsegmentsobject
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        segmenter: DirectHandle<JSSegmenter>,
        mut string: DirectHandle<String>,
    ) -> MaybeDirectHandle<Self> {
        rt::scoped!(unique_ptr<BreakIterator, default_delete<BreakIterator>>, cloned_iterator = {
            rt::scoped!(ManagedPtr<BreakIterator>, t = segmenter.icu_break_iterator().ptr_break_iterator());
            let object = t.arrow();
            unique_ptr::<BreakIterator, default_delete<BreakIterator>>::with_ptr(Ptr::new(((*object.cast::<Ptr<BreakIteratorVtable>>()).clone)(object.raw())))
        });
        rt::scoped!(
            shared_ptr<IcuBreakIteratorWithText>,
            iterator_with_text = make_shared_with_3_args::<
                IcuBreakIteratorWithText,
                unique_ptr<BreakIterator, default_delete<BreakIterator>>,
                Ptr<DirectHandle<String>>,
                _,
                _,
                _,
            >(isolate, cloned_iterator.p(), string.p())
        );
        let managed = <DirectHandle<CppGCManaged<IcuBreakIteratorWithText>>>::from_handle(CppGCManaged::<
            IcuBreakIteratorWithText,
        >::create(
            isolate,
            0,
            shared_ptr::new_copy(iterator_with_text),
            AllocationType::Young,
        ));
        // 1. Let internalSlotsList be « [[SegmentsSegmenter]], [[SegmentsString]] ».
        // 2. Let segments be ! ObjectCreate(%Segments.prototype%, internalSlotsList).
        let map = <DirectHandle<Map>>::with_object(isolate.native_context().intl_segments_map(), isolate);
        let result = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let segments = cast::<Self, JSObject, _, DirectHandle<Self>>(result);
        segments.set_flags(JSSegmentsFlags::new(0));
        // 3. Set segments.[[SegmentsSegmenter]] to segmenter.
        segments.set_icu_iterator_with_text(managed.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        segments.set_granularity(segmenter.granularity());
        // 4. Set segments.[[SegmentsString]] to string.
        segments.set_raw_string(string.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 5. Return segments.
        MaybeDirectHandle::from_direct_handle(segments)
    }

    /// https://tc39.es/ecma402/#sec-%segmentsprototype%.containing
    pub unsafe fn containing(
        isolate: Ptr<Isolate>,
        segments: DirectHandle<Self>,
        n_double: f64,
    ) -> MaybeDirectHandle<Object> {
        rt::scoped!(
            CppGCManagedPtr<IcuBreakIteratorWithText>,
            iterator_with_text = segments
                .icu_iterator_with_text()
                .ptr::<{ TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 }>()
        );
        // 5. Let len be the length of string.
        let unicode_string = iterator_with_text.arrow_mut().text();
        let len = unicode_string.length();
        // 7. If n < 0 or n ≥ len, return undefined.
        if n_double < 0.0 || n_double >= len as f64 {
            return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
        }
        let mut n: i32 = rt::f64_to_i32(n_double);
        // n may point to the surrogate tail- adjust it back to the lead.
        n = get_char32_start(unicode_string.raw(), n);
        let break_iterator = iterator_with_text.arrow_mut().iterator();
        // 8. Let startIndex be ! FindBoundary(segmenter, string, n, before).
        let start_index: i32 =
            if ((*break_iterator.cast::<Ptr<BreakIteratorVtable>>()).is_boundary)(break_iterator.raw(), n) != 0 {
                n
            } else {
                ((*break_iterator.cast::<Ptr<BreakIteratorVtable>>()).preceding)(break_iterator.raw(), n)
            };
        // 9. Let endIndex be ! FindBoundary(segmenter, string, n, after).
        let end_index: i32 = ((*break_iterator.cast::<Ptr<BreakIteratorVtable>>()).following)(break_iterator.raw(), n);
        // 10. Return ! CreateSegmentDataObject(segmenter, string, startIndex,
        // endIndex).
        MaybeDirectHandle::from_maybe_direct_handle(Self::create_segment_data_object(
            isolate,
            segments.granularity(),
            break_iterator,
            direct_handle_tagged(segments.raw_string(), isolate),
            unicode_string,
            start_index,
            end_index,
        ))
    }
}

pub unsafe fn current_segment_is_word_like(break_iterator: Ptr<BreakIterator>) -> bool {
    let rule_status: i32 = ((*break_iterator.cast::<Ptr<BreakIteratorVtable>>()).get_rule_status)(break_iterator.raw());
    (rule_status >= UBRK_WORD_NUMBER as i32 && rule_status < UBRK_WORD_NUMBER_LIMIT as i32)
        || (rule_status >= UBRK_WORD_LETTER as i32 && rule_status < UBRK_WORD_LETTER_LIMIT as i32)
        || (rule_status >= UBRK_WORD_KANA as i32 && rule_status < UBRK_WORD_KANA_LIMIT as i32)
        || (rule_status >= UBRK_WORD_IDEO as i32 && rule_status < UBRK_WORD_IDEO_LIMIT as i32)
}

impl JSSegments {
    /// https://tc39.es/ecma402/#sec-createsegmentdataobject
    pub unsafe fn create_segment_data_object(
        isolate: Ptr<Isolate>,
        granularity: JSSegmenterGranularity,
        break_iterator: Ptr<BreakIterator>,
        input_string: DirectHandle<String>,
        unicode_string: Ptr<UnicodeString>,
        start_index: i32,
        end_index: i32,
    ) -> MaybeDirectHandle<JSSegmentDataObject> {
        let factory = isolate.factory();
        // 1. Let len be the length of string.
        // 2. Assert: startIndex ≥ 0.
        rt::dcheck!(start_index >= 0);
        // 3. Assert: endIndex ≤ len.
        rt::dcheck!(end_index <= unicode_string.length());
        // 4. Assert: startIndex < endIndex.
        rt::dcheck!(start_index < end_index);
        // 5. Let result be ! ObjectCreate(%ObjectPrototype%).
        let map = <DirectHandle<Map>>::with_object(
            if matches!(granularity, JSSegmenterGranularity::WORD) {
                isolate.native_context().intl_segment_data_object_wordlike_map()
            } else {
                isolate.native_context().intl_segment_data_object_map()
            },
            isolate,
        );
        let result = <DirectHandle<JSSegmentDataObject>>::from_handle(cast::<
            JSSegmentDataObject,
            JSObject,
            _,
            Handle_2<JSSegmentDataObject>,
        >(factory.new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        // 6. Let segment be the String value equal to the substring of string
        // consisting of the code units at indices startIndex (inclusive) through
        // endIndex (exclusive).
        let mut segment = <DirectHandle<String>>::new();
        assign_return_on_exception!(
            segment.p(),
            Intl::to_string_with_begin(isolate, unicode_string, start_index, end_index)
        );
        let index = DirectHandle::<Number, Handle<Number>>::from_handle(factory.new_number_from_int(start_index));
        // 7. Perform ! CreateDataPropertyOrThrow(result, "segment", segment).
        let raw = cast::<JSSegmentDataObject, JSSegmentDataObject, _, Tagged<JSSegmentDataObject>>(result.deref());
        raw.set_segment(segment.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 8. Perform ! CreateDataPropertyOrThrow(result, "index", startIndex).
        raw.set_index(index.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 9. Perform ! CreateDataPropertyOrThrow(result, "input", string).
        raw.set_input(input_string.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 10. Let granularity be segmenter.[[SegmenterGranularity]].
        // 11. If granularity is "word", then
        if matches!(granularity, JSSegmenterGranularity::WORD) {
            // a. Let isWordLike be a Boolean value indicating whether the segment in
            //    string is "word-like" according to locale segmenter.[[Locale]].
            let is_word_like =
                <DirectHandle<Boolean>>::from_handle(factory.to_boolean(current_segment_is_word_like(break_iterator)));
            // b. Perform ! CreateDataPropertyOrThrow(result, "isWordLike", isWordLike).
            cast::<JSSegmentDataObjectWithIsWordLike, JSSegmentDataObject, _, Tagged<JSSegmentDataObjectWithIsWordLike>>(raw).set_is_word_like(is_word_like.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        MaybeDirectHandle::from_direct_handle(result)
    }

    pub unsafe fn granularity_as_string(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        JSSegmenter::get_granularity_string(isolate, self.granularity())
    }
}
