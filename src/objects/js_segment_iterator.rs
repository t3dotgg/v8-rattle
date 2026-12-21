// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segment-iterator-inl.h, src/objects/js-segment-iterator.cc, src/objects/js-segment-iterator.h

use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::memory::{default_delete, make_shared_with_3_args, shared_ptr, unique_ptr};
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIteratorVtable};
use crate::src::base::bit_field::BitField;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::execution::isolate::{Isolate, stack_check};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_segmenter::{JSSegmenter, JSSegmenterGranularity};
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::Number;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::unicode::Latin1;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentIterator {
    pub base: JSObject,
    pub icu_iterator_with_text: TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>,
    pub raw_string: TaggedMember<String>,
    pub flags: SmiBitFieldMember<JSSegmentIteratorFlags>,
}

rt::derives!(JSSegmentIterator, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentIteratorFlags {
    pub base: BitFieldGroup<JSSegmentIteratorFlags, u32>,
}

rt::derives!(JSSegmentIteratorFlags, base: BitFieldGroup<JSSegmentIteratorFlags, u32>);

impl JSSegmentIteratorFlags {
    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenterGranularity { self.get::<JSSegmenterGranularity, 0, 2, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenterGranularity) -> Self {
        self.with::<JSSegmenterGranularity, 0, 2, { <BitField<JSSegmenterGranularity, 0, 2>>::MASK_JS_SEGMENTER_GRANULARITY }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

rt::forward!(JSSegmentIteratorFlags as New<u32>: new(p1: u32) -> Self = Self::new);

impl JSSegmentIterator {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentDataObject {
    pub base: JSObject,
    pub segment: TaggedMember<String>,
    pub index: TaggedMember<Number>,
    pub input: TaggedMember<String>,
}

rt::derives!(JSSegmentDataObject, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentDataObjectWithIsWordLike {
    pub base: JSSegmentDataObject,
    pub is_word_like: TaggedMember<Boolean>,
}

rt::derives!(JSSegmentDataObjectWithIsWordLike, base: JSSegmentDataObject);

impl JSSegmentIterator {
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
    pub unsafe fn flags(&self) -> JSSegmentIteratorFlags { self.flags.load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: JSSegmentIteratorFlags) { self.flags.store(value); }
}

impl JSSegmentDataObject {
    #[inline]
    pub unsafe fn set_segment(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.segment.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_index(&self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        self.index.store_heap_object_ptr_2(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_input(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.input.store(self.base.base.base.p(), value, mode);
    }
}

impl JSSegmentDataObjectWithIsWordLike {
    #[inline]
    pub unsafe fn set_is_word_like(&self, value: Tagged<Boolean>, mode: WriteBarrierMode) {
        self.is_word_like.store(self.base.base.base.base.p(), value, mode);
    }
}

impl JSSegmentIterator {
    #[inline]
    pub unsafe fn set_granularity(&self, granularity: JSSegmenterGranularity) {
        self.set_flags(self.flags().with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(&self) -> JSSegmenterGranularity { self.flags().granularity() }

    pub unsafe fn granularity_as_string(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        JSSegmenter::get_granularity_string(isolate, self.granularity())
    }

    /// https://tc39.es/ecma402/#sec-CreateSegmentIterator
    /// https://tc39.es/ecma402/#sec-createsegmentiterator
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        mut input_string: DirectHandle<String>,
        incoming_break_iterator: Ptr<BreakIterator>,
        granularity: JSSegmenterGranularity,
    ) -> MaybeDirectHandle<Self> {
        // Clone a copy for both the ownership and not sharing with containing and
        // other calls to the iterator because icu::BreakIterator keep the iteration
        // position internally and cannot be shared across multiple calls to
        // JSSegmentIterator::Create and JSSegments::containing.
        rt::scoped!(unique_ptr<BreakIterator, default_delete<BreakIterator>>, cloned_iterator = unique_ptr::<BreakIterator, default_delete<BreakIterator>>::with_ptr(Ptr::new(((*incoming_break_iterator.cast::<Ptr<BreakIteratorVtable>>()).clone)(incoming_break_iterator.raw()))));
        rt::scoped!(
            shared_ptr<IcuBreakIteratorWithText>,
            iterator_with_text = make_shared_with_3_args::<
                IcuBreakIteratorWithText,
                unique_ptr<BreakIterator, default_delete<BreakIterator>>,
                Ptr<DirectHandle<String>>,
                _,
                _,
                _,
            >(isolate, cloned_iterator.p(), input_string.p())
        );
        let managed = <DirectHandle<CppGCManaged<IcuBreakIteratorWithText>>>::from_handle(CppGCManaged::<
            IcuBreakIteratorWithText,
        >::create(
            isolate,
            0,
            shared_ptr::new_copy(iterator_with_text),
            AllocationType::Young,
        ));
        // 5. Set iterator.[[IteratedStringNextSegmentCodeUnitIndex]] to 0.
        let object = iterator_with_text.iterator();
        ((*object.cast::<Ptr<BreakIteratorVtable>>()).first)(object.raw());
        let map = <DirectHandle<Map>>::with_object(isolate.native_context().intl_segment_iterator_map(), isolate);
        // Now all properties are ready, so we can allocate the result object.
        let result = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let segment_iterator = cast::<Self, JSObject, _, DirectHandle<Self>>(result);
        segment_iterator.set_flags(JSSegmentIteratorFlags::new(0));
        segment_iterator.set_granularity(granularity);
        segment_iterator.set_icu_iterator_with_text(managed.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        segment_iterator.set_raw_string(input_string.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        MaybeDirectHandle::from_direct_handle(segment_iterator)
    }

    /// https://tc39.es/ecma402/#sec-segment-iterator-prototype-next
    /// https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
    pub unsafe fn next(isolate: Ptr<Isolate>, segment_iterator: DirectHandle<Self>) -> MaybeDirectHandle<JSReceiver> {
        // Sketches of ideas for future performance improvements, roughly in order
        // of difficulty:
        // - Add a fast path for grapheme segmentation of one-byte strings that
        //   entirely skips calling into ICU.
        // - When we enter this function, perform a batch of calls into ICU and
        //   stash away the results, so the next couple of invocations can access
        //   them from a (Torque?) builtin without calling into C++.
        // - Implement compiler support for escape-analyzing the JSSegmentDataObject
        //   and avoid allocating it when possible.

        // TODO(v8:14681): We stack_check here to break execution in the event of an
        // interrupt. Ordinarily in JS loops, this stack check should already be
        // occurring, however some loops implemented within CodeStubAssembler and
        // Torque builtins do not currently implement these checks. A preferable
        // solution which would benefit other iterators implemented in C++ include:
        //   1) Performing the stack check in c_entry, which would provide a solution
        //   for all methods implemented in C++.
        //
        //   2) Rewriting the loop to include an outer loop, which performs periodic
        //   stack checks every N loop bodies (where N is some arbitrary heuristic
        //   selected to allow short loop counts to run with few interruptions).
        stack_check!(isolate, MaybeDirectHandle::<JSReceiver>::new());
        let factory = isolate.factory();
        rt::scoped!(
            CppGCManagedPtr<IcuBreakIteratorWithText>,
            iterator_with_text = segment_iterator
                .icu_iterator_with_text()
                .ptr::<{ TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 }>()
        );
        let icu_break_iterator = iterator_with_text.arrow_mut().iterator();
        // 5. Let startIndex be iterator.[[IteratedStringNextSegmentCodeUnitIndex]].
        let start_index: i32 =
            ((*icu_break_iterator.cast::<Ptr<BreakIteratorVtable>>()).current)(icu_break_iterator.raw());
        // 6. Let endIndex be ! FindBoundary(segmenter, string, startIndex, after).
        let end_index: i32 = ((*icu_break_iterator.cast::<Ptr<BreakIteratorVtable>>()).next)(icu_break_iterator.raw());
        // 7. If endIndex is not finite, then
        if end_index == BreakIterator::DONE {
            // a. Return ! CreateIterResultObject(undefined, true).
            return MaybeDirectHandle::<JSReceiver>::from_direct_handle_js_iterator_result(
                factory.new_js_iterator_result(
                    DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
                    true,
                ),
            );
        }
        // 8. Set iterator.[[IteratedStringNextSegmentCodeUnitIndex]] to endIndex.

        // 9. Let segmentData be ! CreateSegmentDataObject(segmenter, string,
        // startIndex, endIndex).

        let mut segment_data = <DirectHandle<JSSegmentDataObject>>::new();
        if matches!(segment_iterator.granularity(), JSSegmenterGranularity::GRAPHEME)
            && start_index == end_index.wrapping_sub(1)
        {
            // Fast path: use cached segment string and skip avoidable handle creations.
            let mut segment = <DirectHandle<String>>::new();
            let code = segment_iterator.raw_string().get(start_index as u32);
            if code > Latin1::MAX_CHAR {
                segment = <DirectHandle<String>>::from_handle(factory.lookup_single_character_string_from_code(code));
            }
            let mut index = DirectHandle::<Number, Handle<Number>>::new();
            if !Smi::is_valid(start_index) {
                index = DirectHandle::<Number, Handle<Number>>::from_handle_heap_number(
                    factory.new_heap_number_young(start_index as f64),
                );
            }
            let map =
                <DirectHandle<Map>>::with_object(isolate.native_context().intl_segment_data_object_map(), isolate);
            segment_data =
                <DirectHandle<JSSegmentDataObject>>::from_handle(cast::<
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
            let raw = segment_data.deref();
            // We can skip write barriers because {segment_data} is the last object
            // that was allocated.
            raw.set_segment(
                if code <= Latin1::MAX_CHAR {
                    Tagged::from_tagged_read_only(
                        ReadOnlyRoots::from_isolate(isolate).single_character_string(code as i32),
                    )
                } else {
                    segment.deref()
                },
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            raw.set_index(
                if Smi::is_valid(start_index) {
                    TaggedUnion::<Number, TaggedObject>::from_tagged_smi(Smi::from_int(start_index))
                } else {
                    index.deref()
                },
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            raw.set_input(segment_iterator.raw_string(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        } else if !JSSegments::create_segment_data_object(
            isolate,
            segment_iterator.granularity(),
            icu_break_iterator,
            direct_handle_tagged(segment_iterator.raw_string(), isolate),
            iterator_with_text.arrow_mut().text(),
            start_index,
            end_index,
        )
        .to(segment_data.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Return ! CreateIterResultObject(segmentData, false).
        MaybeDirectHandle::<JSReceiver>::from_direct_handle_js_iterator_result(factory.new_js_iterator_result(
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_segment_data_object(segment_data),
            false,
        ))
    }
}
