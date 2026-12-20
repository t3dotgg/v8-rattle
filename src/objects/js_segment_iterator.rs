// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segment-iterator-inl.h, src/objects/js-segment-iterator.cc, src/objects/js-segment-iterator.h

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_BreakIterator;
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIterator_vtable};
use crate::src::base::bit_field::{BitField_i32_0_2, base_kShift_185f4};
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::copies::lib::__memory::shared_ptr::make_shared_adca;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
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
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_objects::{JSIteratorResult, JSObject, JSReceiver};
use crate::src::objects::js_segmenter::{JSSegmenter, JSSegmenter_Granularity, js_segmenter_granularity};
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::managed::{CppGCManaged, CppGCManaged_Ptr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_99ae, Tagged_HeapObject, Tagged_Number, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember, TaggedMember_Boolean, TaggedMember_Number, TaggedMember_String_, TaggedMember_e0a6,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::unicode::Latin1;

impl JSSegmentIterator {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// SegmentIterator accessors.
    #[inline]
    pub unsafe fn icu_iterator_with_text(this: *const Self) -> Tagged_99ae {
        internal_Cast_T_SourceLocation_520_d1ea1::<
            CppGCManaged<IcuBreakIteratorWithText>,
            CppGCManaged<IcuBreakIteratorWithText>,
        >((*this).icu_iterator_with_text_.internal_load_const_2c95f(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_iterator_with_text(this: *mut Self, value: Tagged_99ae, mode: WriteBarrierMode) {
        TaggedMember_e0a6::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_iterator_with_text_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_string(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).raw_string_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_raw_string(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).raw_string_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSSegmentIterator_Flags { (*this).flags_.internal_load_const_bca89() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSSegmentIterator_Flags) {
        SmiBitFieldMember::<JSSegmentIterator_Flags>::internal_store_Flags_8a67f(&raw mut (*this).flags_, value);
    }
}

impl JSSegmentDataObject {
    #[inline]
    pub unsafe fn set_segment(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).segment_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_index(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).index_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_input(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).input_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSSegmentDataObjectWithIsWordLike {
    #[inline]
    pub unsafe fn set_is_word_like(
        this: *mut Self,
        value: internal_Tagged_c3d49<Boolean, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Boolean::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).is_word_like_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl JSSegmentIterator {
    #[inline]
    pub unsafe fn set_granularity(this: *mut Self, granularity: JSSegmenter_Granularity) {
        Self::set_flags(this, Self::flags(this).with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(this: *const Self) -> JSSegmenter_Granularity { Self::flags(this).granularity() }

    pub unsafe fn GranularityAsString(this: *const Self, isolate: *mut Isolate) -> Handle<String_> {
        JSSegmenter::GetGranularityString(isolate, Self::granularity(this))
    }

    /// https://tc39.es/ecma402/#sec-CreateSegmentIterator
    /// https://tc39.es/ecma402/#sec-createsegmentiterator
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut input_string: DirectHandle<String_>,
        incoming_break_iterator: *const BreakIterator,
        granularity: JSSegmenter_Granularity,
    ) -> MaybeDirectHandle<Self> {
        // Clone a copy for both the ownership and not sharing with containing and
        // other calls to the iterator because icu::BreakIterator keep the iteration
        // position internally and cannot be shared across multiple calls to
        // JSSegmentIterator::Create and JSSegments::Containing.
        let mut cloned_iterator = unique_ptr_BreakIterator::new_165(((**(incoming_break_iterator
            as *const *const BreakIterator_vtable))
            .clone)(incoming_break_iterator));
        let _cloned_iterator = rt::guard(&raw mut cloned_iterator);
        let mut iterator_with_text = make_shared_adca(isolate, &raw mut cloned_iterator, &raw mut input_string);
        let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
        let managed = DirectHandle::<CppGCManaged<IcuBreakIteratorWithText>>::internal_new_T_674_f08ef(
            CppGCManaged::<IcuBreakIteratorWithText>::Create_shared_ptr_IcuBreakIteratorWithText(
                isolate,
                0,
                shared_ptr::<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText>::__Cr_new_T_d58d3(
                    iterator_with_text,
                ),
                allocation_type::kYoung,
            ),
        );
        // 5. Set iterator.[[IteratedStringNextSegmentCodeUnitIndex]] to 0.
        let this_1 = IcuBreakIteratorWithText::iterator(iterator_with_text.op_arrow());
        ((**(this_1 as *const *const BreakIterator_vtable)).first)(this_1);
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::intl_segment_iterator_map(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            isolate,
        );
        // Now all properties are ready, so we can allocate the result object.
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let segment_iterator =
            internal_Cast_T_SourceLocation_520_cef79::<JSObject, Self>(result, SourceLocation::CurrentIfDebug());
        Self::set_flags(
            segment_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            JSSegmentIterator_Flags::new(0),
        );
        Self::set_granularity(segment_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(), granularity);
        Self::set_icu_iterator_with_text(
            segment_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_raw_string(
            segment_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            input_string.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::<Self>::new_T_259::<Self>(segment_iterator)
    }

    /// https://tc39.es/ecma402/#sec-segment-iterator-prototype-next
    /// https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
    pub unsafe fn Next(isolate: *mut Isolate, segment_iterator: DirectHandle<Self>) -> MaybeDirectHandle<JSReceiver> {
        // Sketches of ideas for future performance improvements, roughly in order
        // of difficulty:
        // - Add a fast path for grapheme segmentation of one-byte strings that
        //   entirely skips calling into ICU.
        // - When we enter this function, perform a batch of calls into ICU and
        //   stash away the results, so the next couple of invocations can access
        //   them from a (Torque?) builtin without calling into C++.
        // - Implement compiler support for escape-analyzing the JSSegmentDataObject
        //   and avoid allocating it when possible.

        // TODO(v8:14681): We StackCheck here to break execution in the event of an
        // interrupt. Ordinarily in JS loops, this stack check should already be
        // occurring, however some loops implemented within CodeStubAssembler and
        // Torque builtins do not currently implement these checks. A preferable
        // solution which would benefit other iterators implemented in C++ include:
        //   1) Performing the stack check in CEntry, which would provide a solution
        //   for all methods implemented in C++.
        //
        //   2) Rewriting the loop to include an outer loop, which performs periodic
        //   stack checks every N loop bodies (where N is some arbitrary heuristic
        //   selected to allow short loop counts to run with few interruptions).
        let mut stack_check = StackLimitCheck::new(isolate);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeDirectHandle::<JSReceiver>::new();
        }
        let factory = Isolate::factory(isolate);
        let mut iterator_with_text = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
            { TypeIdForManaged::<IcuBreakIteratorWithText>::internal_value_a8327 },
        >(
            Self::icu_iterator_with_text(segment_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        );
        let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
        let icu_break_iterator = IcuBreakIteratorWithText::iterator(
            CppGCManaged_Ptr::<IcuBreakIteratorWithText>::op_arrow(&raw mut iterator_with_text),
        );
        // 5. Let startIndex be iterator.[[IteratedStringNextSegmentCodeUnitIndex]].
        let start_index: i32 =
            ((**(icu_break_iterator as *const *const BreakIterator_vtable)).current)(icu_break_iterator);
        // 6. Let endIndex be ! FindBoundary(segmenter, string, startIndex, after).
        let end_index: i32 = ((**(icu_break_iterator as *const *const BreakIterator_vtable)).next)(icu_break_iterator);
        // 7. If endIndex is not finite, then
        if end_index == BreakIterator::DONE {
            // a. Return ! CreateIterResultObject(undefined, true).
            return MaybeDirectHandle::<JSReceiver>::new_T_259::<JSIteratorResult>(Factory::NewJSIteratorResult(
                factory,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                true,
            ));
        }
        // 8. Set iterator.[[IteratedStringNextSegmentCodeUnitIndex]] to endIndex.

        // 9. Let segmentData be ! CreateSegmentDataObject(segmenter, string,
        // startIndex, endIndex).

        let mut segment_data = DirectHandle::<JSSegmentDataObject>::new();
        if Self::granularity(segment_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == js_segmenter_granularity::GRAPHEME
            && start_index == end_index.wrapping_sub(1)
        {
            // Fast path: use cached segment string and skip avoidable handle creations.
            let mut segment = DirectHandle::<String_>::new();
            let code = String_::Get(
                Self::raw_string(segment_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                start_index as u32,
            );
            if code > Latin1::kMaxChar {
                segment = DirectHandle::<String_>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                        factory as *mut FactoryBase<Factory>,
                        code,
                    ),
                );
            }
            let mut index = DirectHandle_Number::new();
            if !Smi::IsValid_i32(start_index) {
                index = DirectHandle_Number::internal_new_T_674_84c5b::<HeapNumber>(
                    FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        start_index as f64,
                    ),
                );
            }
            let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
                Context::intl_segment_data_object_map(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                isolate,
            );
            segment_data = DirectHandle::<JSSegmentDataObject>::internal_new_T_674_f08ef(
                internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSSegmentDataObject>(
                    Factory::NewJSObjectFromMap(
                        factory,
                        map,
                        allocation_type::kYoung,
                        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            let raw = segment_data.internal_op_deref_const_6bcd5();
            // We can skip write barriers because {segment_data} is the last object
            // that was allocated.
            JSSegmentDataObject::set_segment(
                raw.op_arrow(),
                if code <= Latin1::kMaxChar {
                    internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<String_>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).single_character_string(code as i32),
                    )
                } else {
                    segment.internal_op_deref_const_6bcd5()
                },
                SKIP_WRITE_BARRIER,
            );
            JSSegmentDataObject::set_index(
                raw.op_arrow(),
                if Smi::IsValid_i32(start_index) {
                    Tagged_Number::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(start_index))
                } else {
                    index.internal_op_deref_const_8c205()
                },
                SKIP_WRITE_BARRIER,
            );
            JSSegmentDataObject::set_input(
                raw.op_arrow(),
                Self::raw_string(segment_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SKIP_WRITE_BARRIER,
            );
        } else if !JSSegments::CreateSegmentDataObject(
            isolate,
            Self::granularity(segment_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            icu_break_iterator,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                Self::raw_string(segment_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ),
            IcuBreakIteratorWithText::text(CppGCManaged_Ptr::<IcuBreakIteratorWithText>::op_arrow(
                &raw mut iterator_with_text,
            )),
            start_index,
            end_index,
        )
        .internal_To_T_const_289_0bbc7(&raw mut segment_data)
        {
            return MaybeDirectHandle::<JSReceiver>::new_NullMaybeType(kNullMaybe);
        }
        // 10. Return ! CreateIterResultObject(segmentData, false).
        MaybeDirectHandle::<JSReceiver>::new_T_259::<JSIteratorResult>(Factory::NewJSIteratorResult(
            factory,
            DirectHandle::<Object>::new_T_669::<JSSegmentDataObject>(segment_data),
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
    pub flags_: SmiBitFieldMember<JSSegmentIterator_Flags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmentIterator_Flags {
    pub base: BitFieldGroup<JSSegmentIterator_Flags, u32>,
}

impl JSSegmentIterator_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenter_Granularity {
        self.base.internal_get_const_64_83e79::<0, 2, { BitField_i32_0_2::base_kMask_1488b }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenter_Granularity) -> Self {
        self.base.internal_with_BitField_Granularity_0_2_Granularity_const_70_cf706(value)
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
