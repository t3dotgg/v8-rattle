// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segments-inl.h, src/objects/js-segments.cc, src/objects/js-segments.h

use crate::imports::get_char32_start;
use crate::include::v8_internal::ICU_BREAK_ITERATOR_TAG;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::memory::{UniquePtrBreakIterator, make_shared_0, shared_ptr};
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIteratorVtable};
use crate::lib::third_party::icu::source::common::unicode::ubrk::{
    UBRK_WORD_IDEO, UBRK_WORD_IDEO_LIMIT, UBRK_WORD_KANA, UBRK_WORD_KANA_LIMIT, UBRK_WORD_LETTER,
    UBRK_WORD_LETTER_LIMIT, UBRK_WORD_NUMBER, UBRK_WORD_NUMBER_LIMIT,
};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::src::base::bit_field::BitFieldJSSegmenterGranularity;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleHeapNumber, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::New;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::intl_objects::{IcuBreakIteratorWithText, Intl};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_segment_iterator::{JSSegmentDataObject, JSSegmentDataObjectWithIsWordLike};
use crate::src::objects::js_segmenter::{JSSegmenter, JSSegmenterGranularity};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, Managed, ManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegments {
    pub base: JSObject,
    pub icu_iterator_with_text: TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>,
    pub raw_string: TaggedMember<String>,
    pub flags: SmiBitFieldMember<JSSegmentsFlags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentsFlags {
    pub base: BitFieldGroup<JSSegmentsFlags, u32>,
}

impl JSSegmentsFlags {
    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenterGranularity {
        self.base.get::<JSSegmenterGranularity, 0, 2, 0, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenterGranularity) -> Self {
        self.base.with::<JSSegmenterGranularity, 0, 2, { BitFieldJSSegmenterGranularity::MASK_JS_SEGMENTER_GRANULARITY }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl New<u32> for JSSegmentsFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { JSSegmentsFlags::new(p1) }
}

impl JSSegments {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// SegmentIterator accessors.
    #[inline]
    pub unsafe fn icu_iterator_with_text(this: *const Self) -> Tagged<CppGCManaged<IcuBreakIteratorWithText>> {
        cast::<
            Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
            Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
            CppGCManaged<IcuBreakIteratorWithText>,
            CppGCManaged<IcuBreakIteratorWithText>,
        >((*this).icu_iterator_with_text.load())
    }

    #[inline]
    pub unsafe fn set_icu_iterator_with_text(
        this: *mut Self,
        value: Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>>::store(
            &raw mut (*this).icu_iterator_with_text,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_string(this: *const Self) -> Tagged<String> { (*this).raw_string.load() }

    #[inline]
    pub unsafe fn set_raw_string(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).raw_string, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSSegmentsFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSSegmentsFlags) {
        SmiBitFieldMember::<JSSegmentsFlags>::store(&raw mut (*this).flags, value);
    }

    #[inline]
    pub unsafe fn set_granularity(this: *mut Self, granularity: JSSegmenterGranularity) {
        Self::set_flags(this, Self::flags(this).with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(this: *const Self) -> JSSegmenterGranularity { Self::flags(this).granularity() }

    /// https://tc39.es/ecma402/#sec-createsegmentsobject
    pub unsafe fn create(
        isolate: *mut Isolate,
        segmenter: DirectHandle<JSSegmenter>,
        mut string: DirectHandle<String>,
    ) -> MaybeDirectHandle<Self> {
        rt::scoped!(
            UniquePtrBreakIterator,
            cloned_iterator = {
                rt::temp!(t, ManagedPtr<BreakIterator>);
                *t.p() = Managed::<BreakIterator>::ptr::<{ ICU_BREAK_ITERATOR_TAG }>(
                    JSSegmenter::icu_break_iterator(segmenter.arrow().arrow().arrow()).arrow(),
                );
                let object = ManagedPtr::<BreakIterator>::arrow(t.live()) as *const BreakIterator;
                UniquePtrBreakIterator::with_p(((**(object as *const *const BreakIteratorVtable)).clone)(object))
            }
        );
        rt::scoped!(
            shared_ptr<IcuBreakIteratorWithText>,
            iterator_with_text = make_shared_0::<
                *mut Isolate,
                *mut UniquePtrBreakIterator,
                *mut DirectHandle<String>,
                IcuBreakIteratorWithText,
                *mut *mut Isolate,
                UniquePtrBreakIterator,
                *mut DirectHandle<String>,
            >(isolate, &raw mut cloned_iterator, &raw mut string)
        );
        let managed = DirectHandle::<CppGCManaged<IcuBreakIteratorWithText>>::from_handle(CppGCManaged::<
            IcuBreakIteratorWithText,
        >::create(
            isolate,
            0,
            <shared_ptr<IcuBreakIteratorWithText>>::new_copy(iterator_with_text),
            AllocationType::Young,
        ));
        // 1. Let internalSlotsList be « [[SegmentsSegmenter]], [[SegmentsString]] ».
        // 2. Let segments be ! ObjectCreate(%Segments.prototype%, internalSlotsList).
        let map = DirectHandle::<Map>::with_object(
            Context::intl_segments_map(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_from_map(
            Isolate::factory(isolate),
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let segments = cast::<DirectHandle<JSObject>, DirectHandle<Self>, Self, JSObject>(result);
        Self::set_flags(segments.arrow().arrow().arrow(), JSSegmentsFlags::new(0));
        // 3. Set segments.[[SegmentsSegmenter]] to segmenter.
        Self::set_icu_iterator_with_text(
            segments.arrow().arrow().arrow(),
            managed.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_granularity(
            segments.arrow().arrow().arrow(),
            JSSegmenter::granularity(segmenter.arrow().arrow().arrow()),
        );
        // 4. Set segments.[[SegmentsString]] to string.
        Self::set_raw_string(segments.arrow().arrow().arrow(), string.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 5. Return segments.
        MaybeDirectHandle::from_direct_handle(segments)
    }

    /// https://tc39.es/ecma402/#sec-%segmentsprototype%.containing
    pub unsafe fn containing(
        isolate: *mut Isolate,
        segments: DirectHandle<Self>,
        n_double: f64,
    ) -> MaybeDirectHandle<Object> {
        rt::scoped!(
            CppGCManagedPtr<IcuBreakIteratorWithText>,
            iterator_with_text = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                { TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 },
            >(Self::icu_iterator_with_text(segments.arrow().arrow().arrow()).arrow())
        );
        // 5. Let len be the length of string.
        let unicode_string = IcuBreakIteratorWithText::text(CppGCManagedPtr::<IcuBreakIteratorWithText>::arrow(
            &raw mut iterator_with_text,
        )) as *const UnicodeString;
        let len = UnicodeString::length(unicode_string);
        // 7. If n < 0 or n ≥ len, return undefined.
        if n_double < 0.0 || n_double >= len as f64 {
            return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let mut n: i32 = rt::f64_to_i32(n_double);
        // n may point to the surrogate tail- adjust it back to the lead.
        n = get_char32_start(unicode_string, n);
        let break_iterator = IcuBreakIteratorWithText::iterator(CppGCManagedPtr::<IcuBreakIteratorWithText>::arrow(
            &raw mut iterator_with_text,
        ));
        // 8. Let startIndex be ! FindBoundary(segmenter, string, n, before).
        let start_index: i32 =
            if ((**(break_iterator as *const *const BreakIteratorVtable)).is_boundary)(break_iterator, n) != 0 {
                n
            } else {
                ((**(break_iterator as *const *const BreakIteratorVtable)).preceding)(break_iterator, n)
            };
        // 9. Let endIndex be ! FindBoundary(segmenter, string, n, after).
        let end_index: i32 = ((**(break_iterator as *const *const BreakIteratorVtable)).following)(break_iterator, n);
        // 10. Return ! CreateSegmentDataObject(segmenter, string, startIndex,
        // endIndex).
        MaybeDirectHandle::from_maybe_direct_handle::<JSSegmentDataObject>(Self::create_segment_data_object(
            isolate,
            Self::granularity(segments.arrow().arrow().arrow()),
            break_iterator,
            direct_handle_tagged::<Tagged<String>, String>(Self::raw_string(segments.arrow().arrow().arrow()), isolate),
            unicode_string,
            start_index,
            end_index,
        ))
    }
}

pub unsafe fn current_segment_is_word_like(break_iterator: *mut BreakIterator) -> bool {
    let rule_status: i32 = ((**(break_iterator as *const *const BreakIteratorVtable)).get_rule_status)(break_iterator);
    (rule_status >= UBRK_WORD_NUMBER as i32 && rule_status < UBRK_WORD_NUMBER_LIMIT as i32)
        || (rule_status >= UBRK_WORD_LETTER as i32 && rule_status < UBRK_WORD_LETTER_LIMIT as i32)
        || (rule_status >= UBRK_WORD_KANA as i32 && rule_status < UBRK_WORD_KANA_LIMIT as i32)
        || (rule_status >= UBRK_WORD_IDEO as i32 && rule_status < UBRK_WORD_IDEO_LIMIT as i32)
}

impl JSSegments {
    /// https://tc39.es/ecma402/#sec-createsegmentdataobject
    pub unsafe fn create_segment_data_object(
        isolate: *mut Isolate,
        granularity: JSSegmenterGranularity,
        break_iterator: *mut BreakIterator,
        input_string: DirectHandle<String>,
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
        let map = DirectHandle::<Map>::with_object(
            if matches!(granularity, JSSegmenterGranularity::WORD) {
                Context::intl_segment_data_object_wordlike_map(
                    Isolate::native_context(isolate).arrow().arrow() as *const Context
                )
            } else {
                Context::intl_segment_data_object_map(Isolate::native_context(isolate).arrow().arrow() as *const Context)
            },
            isolate,
        );
        let result = DirectHandle::<JSSegmentDataObject>::from_handle(cast::<
            Handle<JSObject>,
            Handle<JSSegmentDataObject>,
            JSSegmentDataObject,
            JSObject,
        >(Factory::new_js_object_from_map(
            factory,
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        // 6. Let segment be the String value equal to the substring of string
        // consisting of the code units at indices startIndex (inclusive) through
        // endIndex (exclusive).
        let mut segment = DirectHandle::<String>::new();
        if !Intl::to_string_with_begin(isolate, unicode_string, start_index, end_index).to(&raw mut segment) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let index = DirectHandleHeapNumber::from_handle(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            start_index,
        ));
        // 7. Perform ! CreateDataPropertyOrThrow(result, "segment", segment).
        let raw =
            cast::<Tagged<JSSegmentDataObject>, Tagged<JSSegmentDataObject>, JSSegmentDataObject, JSSegmentDataObject>(
                result.deref(),
            );
        JSSegmentDataObject::set_segment(raw.arrow(), segment.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 8. Perform ! CreateDataPropertyOrThrow(result, "index", startIndex).
        JSSegmentDataObject::set_index(raw.arrow(), index.deref_3(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 9. Perform ! CreateDataPropertyOrThrow(result, "input", string).
        JSSegmentDataObject::set_input(raw.arrow(), input_string.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 10. Let granularity be segmenter.[[SegmenterGranularity]].
        // 11. If granularity is "word", then
        if matches!(granularity, JSSegmenterGranularity::WORD) {
            // a. Let isWordLike be a Boolean value indicating whether the segment in
            //    string is "word-like" according to locale segmenter.[[Locale]].
            let is_word_like = DirectHandle::<Boolean>::from_handle(FactoryBase::<Factory>::to_boolean(
                factory as *mut FactoryBase<Factory>,
                current_segment_is_word_like(break_iterator),
            ));
            // b. Perform ! CreateDataPropertyOrThrow(result, "isWordLike", isWordLike).
            JSSegmentDataObjectWithIsWordLike::set_is_word_like(
                cast::<
                    Tagged<JSSegmentDataObject>,
                    Tagged<JSSegmentDataObjectWithIsWordLike>,
                    JSSegmentDataObjectWithIsWordLike,
                    JSSegmentDataObject,
                >(raw)
                .arrow(),
                is_word_like.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        MaybeDirectHandle::from_direct_handle(result)
    }

    pub unsafe fn granularity_as_string(this: *const Self, isolate: *mut Isolate) -> Handle<String> {
        JSSegmenter::get_granularity_string(isolate, Self::granularity(this))
    }
}
