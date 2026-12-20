// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segmenter-inl.h, src/objects/js-segmenter.cc, src/objects/js-segmenter.h

use crate::imports::{createCharacterInstance, createSentenceInstance, createWordInstance, icu_78_ctor_Locale_ref_4c688};
use crate::include::v8_maybe::{Maybe, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_BreakIterator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::set::set_string;
use crate::lib::span::{__Cr_span_af3c9, span_const_string_view};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::brkiter::BreakIterator;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::U_ZERO_ERROR;
use crate::src::base::bit_field::{BitField_i32_0_2, base_kShift_185f4};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::array::to_array_const_string_view_3;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, Intl_ResolvedLocale};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::Managed;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{GetOptionsObject, GetStringOption_span_const_string_view};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Managed_BreakIterator, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember_Foreign, TaggedMember_String_};

impl JSSegmenter {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Segmenter accessors.
    #[inline]
    pub unsafe fn locale(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).locale_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_locale(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).locale_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn icu_break_iterator(this: *const Self) -> Tagged_Managed_BreakIterator {
        internal_Cast_T_SourceLocation_520_d1ea1::<Foreign, Managed<BreakIterator>>(
            (*this).icu_break_iterator_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_break_iterator(this: *mut Self, value: Tagged_Managed_BreakIterator, mode: WriteBarrierMode) {
        TaggedMember_Foreign::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_break_iterator_,
            &raw mut (*this).base.base.base,
            internal_Tagged_c3d49::<Foreign, Tagged_HeapObject>::internal_new_T_768_2b277::<Managed<BreakIterator>>(
                value,
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSSegmenter_Flags { (*this).flags_.internal_load_const_739d8() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSSegmenter_Flags) {
        SmiBitFieldMember::<JSSegmenter_Flags>::internal_store_Flags_3951c(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_granularity(this: *mut Self, granularity: JSSegmenter_Granularity) {
        Self::set_flags(this, Self::flags(this).with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(this: *const Self) -> JSSegmenter_Granularity { Self::flags(this).granularity() }

    /// Creates segmenter object with properties derived from input locales and
    /// options.
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        // 4. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::local!(maybe_requested_locales, Maybe<vector_string>);
        Intl::CanonicalizeLocaleList(maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(maybe_requested_locales);
        if Maybe::<vector_string>::v8_IsEmpty_const_0dcf9(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(DirectHandle::<Self>::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe::<vector_string>::v8_FromJust_const_754ca(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        let mut options = DirectHandle::<JSReceiver>::new();
        // 5. Let options be GetOptionsObject(_options_).
        if !GetOptionsObject(isolate, input_options, service).internal_To_T_const_289_0bbc7(&raw mut options) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let opt be a new Record.
        // 8. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 9. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let matcher = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_locale_matcher);
        // 10. Let localeData be %Segmenter%.[[LocaleData]].

        // 11. Let r be ResolveLocale(%Segmenter%.[[AvailableLocales]],
        // requestedLocales, opt, %Segmenter%.[[RelevantExtensionKeys]]).
        rt::local!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_2, set_string);
            rt::temp!(t_1, Maybe<Intl_ResolvedLocale>);
            Intl::ResolveLocale(
                t_1.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::ctor(t_2.p());
                    t_2.live()
                },
            );
            !Maybe::<Intl_ResolvedLocale>::To_ResolvedLocale_ptr(t_1.live(), r)
        } {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_2), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 12. Set segmenter.[[Locale]] to the value of r.[[locale]].
        let locale_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string::__Cr_c_str_const_e0295(&raw const (*r).locale),
                allocation_type::kYoung,
            ),
        );
        // 13. Let granularity be ? GetOption(options, "granularity", "string", «
        // "grapheme", "word", "sentence" », "grapheme").
        let maybe_granularity = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_granularity_string_e8529(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<3>(&to_array_const_string_view_3(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"grapheme".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"word".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"sentence".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<3>(&__Cr_array_b7f31::<i32, 3> {
                __elems_: [
                    js_segmenter_granularity::GRAPHEME,
                    js_segmenter_granularity::WORD,
                    js_segmenter_granularity::SENTENCE,
                ],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_segmenter_granularity::GRAPHEME),
        );
        if maybe_granularity.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let granularity_enum = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_granularity);
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        let mut status = U_ZERO_ERROR;
        let mut icu_break_iterator = unique_ptr_BreakIterator::new_157();
        let _icu_break_iterator = rt::guard(&raw mut icu_break_iterator);
        match granularity_enum {
            js_segmenter_granularity::GRAPHEME => {
                unique_ptr_BreakIterator::reset_BreakIterator_ptr(
                    &raw mut icu_break_iterator,
                    createCharacterInstance(icu_locale, &raw mut status),
                );
            }
            js_segmenter_granularity::WORD => {
                unique_ptr_BreakIterator::reset_BreakIterator_ptr(
                    &raw mut icu_break_iterator,
                    createWordInstance(icu_locale, &raw mut status),
                );
            }
            js_segmenter_granularity::SENTENCE => {
                unique_ptr_BreakIterator::reset_BreakIterator_ptr(
                    &raw mut icu_break_iterator,
                    createSentenceInstance(icu_locale, &raw mut status),
                );
            }
            _ => {}
        }
        let managed_break_iterator = Managed::<BreakIterator>::From_shared_ptr_BreakIterator(
            isolate,
            0,
            shared_ptr::<BreakIterator, *mut BreakIterator>::new_BreakIterator_cb2a(&raw mut icu_break_iterator),
            allocation_type::kYoung,
        );
        // Now all properties are ready, so we can allocate the result object.
        let segmenter =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_flags(segmenter.op_arrow().internal_op_arrow_const_e867b().op_arrow(), JSSegmenter_Flags::new(0));
        // 12. Set segmenter.[[Locale]] to the value of r.[[Locale]].
        Self::set_locale(
            segmenter.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            locale_str.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // 14. Set segmenter.[[SegmenterGranularity]] to granularity.
        Self::set_granularity(segmenter.op_arrow().internal_op_arrow_const_e867b().op_arrow(), granularity_enum);
        Self::set_icu_break_iterator(
            segmenter.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_break_iterator.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // 15. Return segmenter.
        MaybeDirectHandle::<Self>::new_T_259::<Self>(segmenter)
    }

    /// https://tc39.es/ecma402/#sec-Intl.Segmenter.prototype.resolvedOptions
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, segmenter: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        // 3. Let options be ! ObjectCreate(%ObjectPrototype%).
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // 4. For each row of Table 1, except the header row, do
        // a. Let p be the Property value of the current row.
        // b. Let v be the value of pr's internal slot whose name is the Internal Slot
        //    value of the current row.
        //
        // c. If v is not undefined, then
        //  i. Perform ! CreateDataPropertyOrThrow(options, p, v).
        //    Table 1: Resolved Options of Segmenter Instances
        //     Internal Slot                 Property
        //     [[Locale]]                    "locale"
        //     [[SegmenterGranularity]]      "granularity"

        let locale = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            Self::locale(segmenter.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_locale_string_a0be2(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(locale),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_granularity_string_e8529(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Self::GranularityAsString(
                segmenter.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                isolate,
            )),
            NONE,
        );
        // 5. Return options.
        result
    }

    pub unsafe fn GranularityAsString(this: *const Self, isolate: *mut Isolate) -> Handle<String_> {
        Self::GetGranularityString(isolate, Self::granularity(this))
    }

    pub unsafe fn GetGranularityString(isolate: *mut Isolate, granularity: JSSegmenter_Granularity) -> Handle<String_> {
        let factory = Isolate::factory(isolate);
        match granularity {
            js_segmenter_granularity::GRAPHEME => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_grapheme_string_fd668(factory as *mut FactoryBase<Factory>),
                );
            }
            js_segmenter_granularity::WORD => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_word_string_1e275(factory as *mut FactoryBase<Factory>),
                );
            }
            js_segmenter_granularity::SENTENCE => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_sentence_string_8b8f2(factory as *mut FactoryBase<Factory>),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetAvailableLocales() -> *const set_string { Intl::GetAvailableLocales() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmenter {
    pub base: JSObject,
    pub locale_: TaggedMember_String_,
    pub icu_break_iterator_: TaggedMember_Foreign,
    pub flags_: SmiBitFieldMember<JSSegmenter_Flags>,
}

/// Granularity: identifying the segmenter used.
///
/// https://tc39.es/ecma402/#sec-segmenter-internal-slots
pub type JSSegmenter_Granularity = i32;
pub mod js_segmenter_granularity {
    /// for character-breaks
    pub const GRAPHEME: i32 = 0;
    /// for word-breaks
    pub const WORD: i32 = 1;
    /// for sentence-breaks
    pub const SENTENCE: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmenter_Flags {
    pub base: BitFieldGroup<JSSegmenter_Flags, u32>,
}

impl JSSegmenter_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenter_Granularity {
        self.base.internal_get_const_64_83e79::<0, 2, { BitField_i32_0_2::base_kMask_1488b }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenter_Granularity) -> Self {
        self.base.internal_with_BitField_Granularity_0_2_Granularity_const_70_3255c(value)
    }
}

impl JSSegmenter {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
