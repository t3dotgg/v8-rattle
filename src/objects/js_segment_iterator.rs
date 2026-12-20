// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segment-iterator-inl.h, src/objects/js-segment-iterator.cc, src/objects/js-segment-iterator.h

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::{make_shared_adca, shared_ptr_IcuBreakIteratorWithText};
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIterator_vtable};
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_BreakIterator;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::handles::handles::{
    DirectHandle_JSObject, DirectHandle_JSSegmentDataObject, DirectHandle_JSSegmentIterator, DirectHandle_Map,
    DirectHandle_Number, DirectHandle_Object, DirectHandle_String_, DirectHandle_c2b5, Handle_String_,
    direct_handle_String_,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_JSReceiver, MaybeDirectHandle_JSSegmentIterator,
    kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_e7ec3;
use crate::src::objects::casting::{Cast_129e, Cast_882c, Cast_cffd};
use crate::src::objects::contexts::Context;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_segmenter::{JSSegmenter, JSSegmenter_Granularity, js_segmenter_granularity};
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::managed::{CppGCManaged_IcuBreakIteratorWithText, CppGCManaged_IcuBreakIteratorWithText_Ptr};
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_99ae, Tagged_Boolean, Tagged_JSSegmentDataObject, Tagged_Number, Tagged_String_};
use crate::src::objects::tagged_field::{
    TaggedMember_Boolean, TaggedMember_Number, TaggedMember_String_, TaggedMember_e0a6,
    internal_SmiBitFieldMember_Flags_89eaa,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::unicode::Latin1;

impl JSSegmentIterator {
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
    pub unsafe fn flags(this: *const Self) -> JSSegmentIterator_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSSegmentIterator_Flags) {
        internal_SmiBitFieldMember_Flags_89eaa::store(&raw mut (*this).flags_, value);
    }
}

impl JSSegmentDataObject {
    #[inline]
    pub unsafe fn set_segment(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).segment_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_index(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::store(&raw mut (*this).index_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_input(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).input_, &raw mut (*this).base.base.base, value, mode);
    }
}

impl JSSegmentDataObjectWithIsWordLike {
    #[inline]
    pub unsafe fn set_is_word_like(this: *mut Self, value: Tagged_Boolean, mode: WriteBarrierMode) {
        TaggedMember_Boolean::store(&raw mut (*this).is_word_like_, &raw mut (*this).base.base.base.base, value, mode);
    }
}

impl JSSegmentIterator {
    #[inline]
    pub unsafe fn set_granularity(this: *mut Self, granularity: JSSegmenter_Granularity) {
        Self::set_flags(this, Self::flags(this).with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(this: *const Self) -> JSSegmenter_Granularity { Self::flags(this).granularity() }

    pub unsafe fn GranularityAsString(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        JSSegmenter::GetGranularityString(isolate, Self::granularity(this))
    }

    // https://tc39.es/ecma402/#sec-createsegmentiterator
    pub unsafe fn Create(
        mut isolate: *mut Isolate,
        mut input_string: DirectHandle_String_,
        incoming_break_iterator: *const BreakIterator,
        granularity: JSSegmenter_Granularity,
    ) -> MaybeDirectHandle_JSSegmentIterator {
        // Clone a copy for both the ownership and not sharing with containing and
        // other calls to the iterator because icu::BreakIterator keep the iteration
        // position internally and cannot be shared across multiple calls to
        // JSSegmentIterator::Create and JSSegments::Containing.
        let mut cloned_iterator = unique_ptr_BreakIterator::new_default_delete_BreakIterator_0_BreakIterator_ptr(
            ((**(incoming_break_iterator as *const *const BreakIterator_vtable)).clone)(incoming_break_iterator),
        );
        let _cloned_iterator = rt::guard(&raw mut cloned_iterator);
        let mut iterator_with_text =
            make_shared_adca(&raw mut isolate, &raw mut cloned_iterator, &raw mut input_string);
        let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
        let managed = DirectHandle_c2b5::new_4863(CppGCManaged_IcuBreakIteratorWithText::Create(
            isolate,
            0,
            shared_ptr_IcuBreakIteratorWithText::__Cr_new_shared_ptr_IcuBreakIteratorWithText_ref_94282(
                iterator_with_text,
            ),
            allocation_type::kYoung,
        ));
        // 5. Set iterator.[[IteratedStringNextSegmentCodeUnitIndex]] to 0.
        let this_1 = IcuBreakIteratorWithText::iterator(iterator_with_text.op_arrow());
        ((**(this_1 as *const *const BreakIterator_vtable)).first)(this_1);
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::intl_segment_iterator_map(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
            isolate,
        );
        // Now all properties are ready, so we can allocate the result object.
        let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let segment_iterator = Cast_129e(result, SourceLocation::CurrentIfDebug());
        Self::set_flags(segment_iterator.op_arrow().op_arrow().op_arrow(), JSSegmentIterator_Flags::new(0));
        Self::set_granularity(segment_iterator.op_arrow().op_arrow().op_arrow(), granularity);
        Self::set_icu_iterator_with_text(
            segment_iterator.op_arrow().op_arrow().op_arrow(),
            managed.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_raw_string(
            segment_iterator.op_arrow().op_arrow().op_arrow(),
            input_string.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle_JSSegmentIterator::new_JSSegmentIterator(segment_iterator)
    }

    // https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
    pub unsafe fn Next(
        isolate: *mut Isolate,
        segment_iterator: DirectHandle_JSSegmentIterator,
    ) -> MaybeDirectHandle_JSReceiver {
        let mut stack_check = StackLimitCheck::new(isolate);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeDirectHandle_JSReceiver::new();
        }
        let factory = Isolate::factory(isolate);
        let mut iterator_with_text = CppGCManaged_IcuBreakIteratorWithText::ptr(
            Self::icu_iterator_with_text(segment_iterator.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
        let icu_break_iterator = IcuBreakIteratorWithText::iterator(
            CppGCManaged_IcuBreakIteratorWithText_Ptr::op_arrow(&raw mut iterator_with_text),
        );
        // 5. Let startIndex be iterator.[[IteratedStringNextSegmentCodeUnitIndex]].
        let start_index: i32 =
            ((**(icu_break_iterator as *const *const BreakIterator_vtable)).current)(icu_break_iterator);
        // 6. Let endIndex be ! FindBoundary(segmenter, string, startIndex, after).
        let end_index: i32 = ((**(icu_break_iterator as *const *const BreakIterator_vtable)).next)(icu_break_iterator);
        // 7. If endIndex is not finite, then
        if end_index == BreakIterator::DONE {
            // a. Return ! CreateIterResultObject(undefined, true).
            return MaybeDirectHandle_JSReceiver::new_JSIteratorResult(Factory::NewJSIteratorResult(
                factory,
                DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                true,
            ));
        }
        let mut segment_data = DirectHandle_JSSegmentDataObject::new();
        if Self::granularity(segment_iterator.op_arrow().op_arrow().op_arrow()) == js_segmenter_granularity::GRAPHEME
            && start_index == end_index.wrapping_sub(1)
        {
            // Fast path: use cached segment string and skip avoidable handle creations.
            let mut segment = DirectHandle_String_::new();
            let code = String_::Get(
                Self::raw_string(segment_iterator.op_arrow().op_arrow().op_arrow()).op_arrow(),
                start_index as u32,
            );
            if code > Latin1::kMaxChar {
                segment = DirectHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                    factory as *mut FactoryBase_Factory,
                    code,
                ));
            }
            let mut index = DirectHandle_Number::new();
            if !Smi::IsValid_i32(start_index) {
                index = DirectHandle_Number::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
                    factory as *mut FactoryBase_Factory,
                    start_index as f64,
                ));
            }
            let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
                Context::intl_segment_data_object_map(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                ),
                isolate,
            );
            segment_data = DirectHandle_JSSegmentDataObject::new_JSSegmentDataObject(Cast_cffd(
                Factory::NewJSObjectFromMap(
                    factory,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
            let raw: Tagged_JSSegmentDataObject = segment_data.op_deref();
            // We can skip write barriers because {segment_data} is the last object
            // that was allocated.
            JSSegmentDataObject::set_segment(
                raw.op_arrow(),
                if code <= Latin1::kMaxChar {
                    Tagged_String_::new_ReadOnly_String_(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).single_character_string(code as i32),
                    )
                } else {
                    segment.op_deref()
                },
                SKIP_WRITE_BARRIER,
            );
            JSSegmentDataObject::set_index(
                raw.op_arrow(),
                if Smi::IsValid_i32(start_index) {
                    Tagged_Number::new_Smi(Smi::FromInt(start_index))
                } else {
                    index.op_deref()
                },
                SKIP_WRITE_BARRIER,
            );
            JSSegmentDataObject::set_input(
                raw.op_arrow(),
                Self::raw_string(segment_iterator.op_arrow().op_arrow().op_arrow()),
                SKIP_WRITE_BARRIER,
            );
        } else if !JSSegments::CreateSegmentDataObject(
            isolate,
            Self::granularity(segment_iterator.op_arrow().op_arrow().op_arrow()),
            icu_break_iterator,
            direct_handle_String_(Self::raw_string(segment_iterator.op_arrow().op_arrow().op_arrow()), isolate),
            IcuBreakIteratorWithText::text(CppGCManaged_IcuBreakIteratorWithText_Ptr::op_arrow(
                &raw mut iterator_with_text,
            )),
            start_index,
            end_index,
        )
        .To_JSSegmentDataObject(&raw mut segment_data)
        {
            return MaybeDirectHandle_JSReceiver::new_NullMaybeType(kNullMaybe);
        }
        // 10. Return ! CreateIterResultObject(segmentData, false).
        MaybeDirectHandle_JSReceiver::new_JSIteratorResult(Factory::NewJSIteratorResult(
            factory,
            DirectHandle_Object::new_JSSegmentDataObject(segment_data),
            false,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentIterator {
    pub base: JSObject,
    pub icu_iterator_with_text_: TaggedMember_e0a6,
    pub raw_string_: TaggedMember_String_,
    pub flags_: internal_SmiBitFieldMember_Flags_89eaa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentIterator_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_e7ec3,
}

impl JSSegmentIterator_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_e7ec3::new(p1) } }

    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenter_Granularity { self.base.get_BitField_Granularity_0_2() }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenter_Granularity) -> Self {
        self.base.with_BitField_Granularity_0_2(value)
    }
}

impl JSSegmentIterator {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentDataObject {
    pub base: JSObject,
    pub segment_: TaggedMember_String_,
    pub index_: TaggedMember_Number,
    pub input_: TaggedMember_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentDataObjectWithIsWordLike {
    pub base: JSSegmentDataObject,
    pub is_word_like_: TaggedMember_Boolean,
}
