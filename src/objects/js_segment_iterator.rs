// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segment-iterator-inl.h, src/objects/js-segment-iterator.cc, src/objects/js-segment-iterator.h

use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::memory::{default_delete, make_shared_0, shared_ptr, unique_ptr};
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIteratorVtable};
use crate::src::base::bit_field::BitField;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::execution::isolate::{Isolate, stack_check};
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentIterator {
    pub base: JSObject,
    pub icu_iterator_with_text: TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>,
    pub raw_string: TaggedMember<String>,
    pub flags: SmiBitFieldMember<JSSegmentIteratorFlags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentIteratorFlags {
    pub base: BitFieldGroup<JSSegmentIteratorFlags, u32>,
}

impl JSSegmentIteratorFlags {
    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenterGranularity {
        self.base.get::<JSSegmenterGranularity, 0, 2, 0, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenterGranularity) -> Self {
        self.base.with::<JSSegmenterGranularity, 0, 2, { <BitField<JSSegmenterGranularity, 0, 2>>::MASK_JS_SEGMENTER_GRANULARITY }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentDataObjectWithIsWordLike {
    pub base: JSSegmentDataObject,
    pub is_word_like: TaggedMember<Boolean>,
}

impl JSSegmentIterator {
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
    pub unsafe fn flags(this: *const Self) -> JSSegmentIteratorFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSSegmentIteratorFlags) {
        SmiBitFieldMember::<JSSegmentIteratorFlags>::store(&raw mut (*this).flags, value);
    }
}

impl JSSegmentDataObject {
    #[inline]
    pub unsafe fn set_segment(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).segment, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_index(this: *mut Self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        <TaggedMember<Number>>::store_heap_object_ptr_2(
            &raw mut (*this).index,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_input(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).input, &raw mut (*this).base.base.base, value, mode);
    }
}

impl JSSegmentDataObjectWithIsWordLike {
    #[inline]
    pub unsafe fn set_is_word_like(this: *mut Self, value: Tagged<Boolean>, mode: WriteBarrierMode) {
        <TaggedMember<Boolean>>::store(
            &raw mut (*this).is_word_like,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl JSSegmentIterator {
    #[inline]
    pub unsafe fn set_granularity(this: *mut Self, granularity: JSSegmenterGranularity) {
        Self::set_flags(this, Self::flags(this).with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(this: *const Self) -> JSSegmenterGranularity { Self::flags(this).granularity() }

    pub unsafe fn granularity_as_string(this: *const Self, isolate: *mut Isolate) -> Handle<String> {
        JSSegmenter::get_granularity_string(isolate, Self::granularity(this))
    }

    /// https://tc39.es/ecma402/#sec-CreateSegmentIterator
    /// https://tc39.es/ecma402/#sec-createsegmentiterator
    pub unsafe fn create(
        isolate: *mut Isolate,
        mut input_string: DirectHandle<String>,
        incoming_break_iterator: *const BreakIterator,
        granularity: JSSegmenterGranularity,
    ) -> MaybeDirectHandle<Self> {
        // Clone a copy for both the ownership and not sharing with containing and
        // other calls to the iterator because icu::BreakIterator keep the iteration
        // position internally and cannot be shared across multiple calls to
        // JSSegmentIterator::Create and JSSegments::containing.
        rt::scoped!(unique_ptr<BreakIterator, default_delete<BreakIterator>>, cloned_iterator = unique_ptr::<BreakIterator, default_delete<BreakIterator>>::with_p(((**(incoming_break_iterator as *const *const BreakIteratorVtable)).clone)(incoming_break_iterator)));
        rt::scoped!(
            shared_ptr<IcuBreakIteratorWithText>,
            iterator_with_text = make_shared_0::<
                *mut Isolate,
                *mut unique_ptr<BreakIterator, default_delete<BreakIterator>>,
                *mut DirectHandle<String>,
                IcuBreakIteratorWithText,
                *mut *mut Isolate,
                unique_ptr<BreakIterator, default_delete<BreakIterator>>,
                *mut DirectHandle<String>,
            >(isolate, &raw mut cloned_iterator, &raw mut input_string)
        );
        let managed = DirectHandle::<CppGCManaged<IcuBreakIteratorWithText>>::from_handle(CppGCManaged::<
            IcuBreakIteratorWithText,
        >::create(
            isolate,
            0,
            <shared_ptr<IcuBreakIteratorWithText>>::new_copy(iterator_with_text),
            AllocationType::Young,
        ));
        // 5. Set iterator.[[IteratedStringNextSegmentCodeUnitIndex]] to 0.
        let object = IcuBreakIteratorWithText::iterator(iterator_with_text.arrow());
        ((**(object as *const *const BreakIteratorVtable)).first)(object);
        let map = DirectHandle::<Map>::with_object(
            Context::intl_segment_iterator_map(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        // Now all properties are ready, so we can allocate the result object.
        let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_from_map(
            Isolate::factory(isolate),
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let segment_iterator = cast::<DirectHandle<JSObject>, DirectHandle<Self>, Self, JSObject>(result);
        Self::set_flags(segment_iterator.arrow().arrow().arrow(), JSSegmentIteratorFlags::new(0));
        Self::set_granularity(segment_iterator.arrow().arrow().arrow(), granularity);
        Self::set_icu_iterator_with_text(
            segment_iterator.arrow().arrow().arrow(),
            managed.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_raw_string(
            segment_iterator.arrow().arrow().arrow(),
            input_string.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(segment_iterator)
    }

    /// https://tc39.es/ecma402/#sec-segment-iterator-prototype-next
    /// https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
    pub unsafe fn next(isolate: *mut Isolate, segment_iterator: DirectHandle<Self>) -> MaybeDirectHandle<JSReceiver> {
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
        let factory = Isolate::factory(isolate);
        rt::scoped!(
            CppGCManagedPtr<IcuBreakIteratorWithText>,
            iterator_with_text =
                CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                    { TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 },
                >(Self::icu_iterator_with_text(segment_iterator.arrow().arrow().arrow()).arrow())
        );
        let icu_break_iterator = IcuBreakIteratorWithText::iterator(
            CppGCManagedPtr::<IcuBreakIteratorWithText>::arrow_mut(&raw mut iterator_with_text),
        );
        // 5. Let startIndex be iterator.[[IteratedStringNextSegmentCodeUnitIndex]].
        let start_index: i32 =
            ((**(icu_break_iterator as *const *const BreakIteratorVtable)).current)(icu_break_iterator);
        // 6. Let endIndex be ! FindBoundary(segmenter, string, startIndex, after).
        let end_index: i32 = ((**(icu_break_iterator as *const *const BreakIteratorVtable)).next)(icu_break_iterator);
        // 7. If endIndex is not finite, then
        if end_index == BreakIterator::DONE {
            // a. Return ! CreateIterResultObject(undefined, true).
            return MaybeDirectHandle::<JSReceiver>::from_direct_handle_js_iterator_result(
                Factory::new_js_iterator_result(
                    factory,
                    DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    )),
                    true,
                ),
            );
        }
        // 8. Set iterator.[[IteratedStringNextSegmentCodeUnitIndex]] to endIndex.

        // 9. Let segmentData be ! CreateSegmentDataObject(segmenter, string,
        // startIndex, endIndex).

        let mut segment_data = DirectHandle::<JSSegmentDataObject>::new();
        if matches!(Self::granularity(segment_iterator.arrow().arrow().arrow()), JSSegmenterGranularity::GRAPHEME)
            && start_index == end_index.wrapping_sub(1)
        {
            // Fast path: use cached segment string and skip avoidable handle creations.
            let mut segment = DirectHandle::<String>::new();
            let code =
                String::get(Self::raw_string(segment_iterator.arrow().arrow().arrow()).arrow(), start_index as u32);
            if code > Latin1::MAX_CHAR {
                segment = DirectHandle::<String>::from_handle(
                    FactoryBase::<Factory>::lookup_single_character_string_from_code(
                        factory as *mut FactoryBase<Factory>,
                        code,
                    ),
                );
            }
            let mut index = DirectHandle::<Number>::new();
            if !Smi::is_valid::<i32>(start_index) {
                index = DirectHandle::<Number>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
                    factory as *mut FactoryBase<Factory>,
                    start_index as f64,
                ));
            }
            let map = DirectHandle::<Map>::with_object(
                Context::intl_segment_data_object_map(
                    Isolate::native_context(isolate).arrow().arrow() as *const Context
                ),
                isolate,
            );
            segment_data =
                DirectHandle::<JSSegmentDataObject>::from_handle(cast::<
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
            let raw = segment_data.deref();
            // We can skip write barriers because {segment_data} is the last object
            // that was allocated.
            JSSegmentDataObject::set_segment(
                raw.arrow(),
                if code <= Latin1::MAX_CHAR {
                    <Tagged<String>>::from_tagged_read_only(
                        ReadOnlyRoots::from_isolate(isolate).single_character_string(code as i32),
                    )
                } else {
                    segment.deref()
                },
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            JSSegmentDataObject::set_index(
                raw.arrow(),
                if Smi::is_valid::<i32>(start_index) {
                    TaggedUnion::<Number, TaggedObject>::from_tagged_smi(Smi::from_int(start_index))
                } else {
                    index.deref_2()
                },
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            JSSegmentDataObject::set_input(
                raw.arrow(),
                Self::raw_string(segment_iterator.arrow().arrow().arrow()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else if !JSSegments::create_segment_data_object(
            isolate,
            Self::granularity(segment_iterator.arrow().arrow().arrow()),
            icu_break_iterator,
            direct_handle_tagged::<Tagged<String>, String>(
                Self::raw_string(segment_iterator.arrow().arrow().arrow()),
                isolate,
            ),
            IcuBreakIteratorWithText::text(CppGCManagedPtr::<IcuBreakIteratorWithText>::arrow_mut(
                &raw mut iterator_with_text,
            )),
            start_index,
            end_index,
        )
        .to(&raw mut segment_data)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Return ! CreateIterResultObject(segmentData, false).
        MaybeDirectHandle::<JSReceiver>::from_direct_handle_js_iterator_result(Factory::new_js_iterator_result(
            factory,
            DirectHandle::<Object>::from_direct_handle_js_segment_data_object(segment_data),
            false,
        ))
    }
}
