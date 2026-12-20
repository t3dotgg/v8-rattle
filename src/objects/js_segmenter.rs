// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segmenter-inl.h, src/objects/js-segmenter.cc, src/objects/js-segmenter.h

use crate::imports::{createCharacterInstance, createSentenceInstance, createWordInstance, icu_78_ctor_Locale_ref_4c688};
use crate::include::v8_maybe::{
    Maybe_Granularity, Maybe_MatcherOption, Maybe_ResolvedLocale, Maybe_vector_string, kNullMaybe,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr_BreakIterator;
use crate::lib::__vector::vector::vector_string;
use crate::lib::set::set_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_ZERO_ERROR};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_BreakIterator;
use crate::src::copies::lib::__optional::optional::optional_Granularity;
use crate::src::copies::lib::array::{array_Granularity_3, to_array_const_string_view_3};
use crate::src::copies::lib::span::{span_const_Granularity, span_const_string_view};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_JSSegmenter,
    DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, DirectHandle_String_, Handle_String_,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_JSSegmenter;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_a95b5;
use crate::src::objects::casting::{Cast_4016, Cast_JSSegmenter_JSObject_Handle};
use crate::src::objects::intl_objects::{Intl, Intl_ResolvedLocale};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::Managed_BreakIterator;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{GetOptionsObject, GetStringOption_Granularity};
use crate::src::objects::property_details::NONE;
use crate::src::objects::tagged::{Tagged_Foreign, Tagged_Managed_BreakIterator, Tagged_Object, Tagged_String_};
use crate::src::objects::tagged_field::{
    TaggedMember_Foreign, TaggedMember_String_, internal_SmiBitFieldMember_Flags_38bf5,
};

impl JSSegmenter {
    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged_String_ { (*this).locale_.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).locale_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn icu_break_iterator(this: *const Self) -> Tagged_Managed_BreakIterator {
        Cast_4016((*this).icu_break_iterator_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_break_iterator(this: *mut Self, value: Tagged_Managed_BreakIterator, mode: WriteBarrierMode) {
        TaggedMember_Foreign::store(
            &raw mut (*this).icu_break_iterator_,
            &raw mut (*this).base.base.base,
            Tagged_Foreign::new_Managed_BreakIterator(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSSegmenter_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSSegmenter_Flags) {
        internal_SmiBitFieldMember_Flags_38bf5::store(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_granularity(this: *mut Self, granularity: JSSegmenter_Granularity) {
        Self::set_flags(this, Self::flags(this).with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(this: *const Self) -> JSSegmenter_Granularity { Self::flags(this).granularity() }

    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        locales: DirectHandle_Object,
        input_options: DirectHandle_Object,
        service: *const i8,
    ) -> MaybeDirectHandle_JSSegmenter {
        // 4. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        let mut maybe_requested_locales = rt::room!(Maybe_vector_string);
        Intl::CanonicalizeLocaleList(&raw mut maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(&raw mut maybe_requested_locales);
        if Maybe_vector_string::IsEmpty(&raw const maybe_requested_locales) {
            return MaybeDirectHandle_JSSegmenter::new_JSSegmenter(DirectHandle_JSSegmenter::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe_vector_string::FromJust(&raw mut requested_locales, &raw const maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        let mut options = DirectHandle_JSReceiver::new();
        if !GetOptionsObject(isolate, input_options, service).To_JSReceiver(&raw mut options) {
            return MaybeDirectHandle_JSSegmenter::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let opt be a new Record.
        // 8. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 9. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.IsEmpty() {
            return MaybeDirectHandle_JSSegmenter::new();
        }
        let matcher = Maybe_MatcherOption::FromJust(&raw const maybe_locale_matcher);
        // 11. Let r be ResolveLocale(%Segmenter%.[[AvailableLocales]],
        // requestedLocales, opt, %Segmenter%.[[RelevantExtensionKeys]]).
        rt::large!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_2, set_string);
            rt::large_temp!(t_1, Maybe_ResolvedLocale);
            Intl::ResolveLocale(
                t_1.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::__Cr_ctor_82420(t_2.p());
                    t_2.live()
                },
            );
            !Maybe_ResolvedLocale::To(t_1.live(), r)
        } {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kIcuError)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSSegmenter::new_NullMaybeType(kNullMaybe);
        }
        // 12. Set segmenter.[[Locale]] to the value of r.[[locale]].
        let locale_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            string::c_str(&raw const (*r).locale),
            allocation_type::kYoung,
        ));
        // 13. Let granularity be ? GetOption(options, "granularity", "string", «
        // "grapheme", "word", "sentence" », "grapheme").
        let maybe_granularity = GetStringOption_Granularity(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::granularity_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            service,
            span_const_string_view::new_string_view_3(&to_array_const_string_view_3(&[
                string_view { __data_: c"grapheme".as_ptr(), __size_: 8 },
                string_view { __data_: c"word".as_ptr(), __size_: 4 },
                string_view { __data_: c"sentence".as_ptr(), __size_: 8 },
            ])),
            span_const_Granularity::new_Granularity_3(&array_Granularity_3 {
                __elems_: [
                    js_segmenter_granularity::GRAPHEME,
                    js_segmenter_granularity::WORD,
                    js_segmenter_granularity::SENTENCE,
                ],
            }),
            optional_Granularity::new_Granularity_0(js_segmenter_granularity::GRAPHEME),
        );
        if maybe_granularity.IsEmpty() {
            return MaybeDirectHandle_JSSegmenter::new();
        }
        let granularity_enum = Maybe_Granularity::FromJust(&raw const maybe_granularity);
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut icu_break_iterator = unique_ptr_BreakIterator::new_default_delete_BreakIterator_0();
        let _icu_break_iterator = rt::guard(&raw mut icu_break_iterator);
        match granularity_enum {
            js_segmenter_granularity::GRAPHEME => {
                unique_ptr_BreakIterator::reset(
                    &raw mut icu_break_iterator,
                    createCharacterInstance(icu_locale, &raw mut status),
                );
            }
            js_segmenter_granularity::WORD => {
                unique_ptr_BreakIterator::reset(
                    &raw mut icu_break_iterator,
                    createWordInstance(icu_locale, &raw mut status),
                );
            }
            js_segmenter_granularity::SENTENCE => {
                unique_ptr_BreakIterator::reset(
                    &raw mut icu_break_iterator,
                    createSentenceInstance(icu_locale, &raw mut status),
                );
            }
            _ => {}
        }
        let managed_break_iterator = Managed_BreakIterator::From(
            isolate,
            0,
            shared_ptr_BreakIterator::new_BreakIterator_cb2a(&raw mut icu_break_iterator),
            allocation_type::kYoung,
        );
        // Now all properties are ready, so we can allocate the result object.
        let segmenter = DirectHandle_JSSegmenter::new_JSSegmenter(Cast_JSSegmenter_JSObject_Handle(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
        Self::set_flags(segmenter.op_arrow().op_arrow().op_arrow(), JSSegmenter_Flags::new(0));
        // 12. Set segmenter.[[Locale]] to the value of r.[[Locale]].
        Self::set_locale(segmenter.op_arrow().op_arrow().op_arrow(), locale_str.op_deref(), UPDATE_WRITE_BARRIER);
        // 14. Set segmenter.[[SegmenterGranularity]] to granularity.
        Self::set_granularity(segmenter.op_arrow().op_arrow().op_arrow(), granularity_enum);
        Self::set_icu_break_iterator(
            segmenter.op_arrow().op_arrow().op_arrow(),
            managed_break_iterator.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        // 15. Return segmenter.
        MaybeDirectHandle_JSSegmenter::new_JSSegmenter(segmenter)
    }

    // https://tc39.es/ecma402/#sec-Intl.Segmenter.prototype.resolvedOptions
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, segmenter: DirectHandle_JSSegmenter) -> DirectHandle_JSObject {
        let factory = Isolate::factory(isolate);
        // 3. Let options be ! ObjectCreate(%ObjectPrototype%).
        let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Self::locale(segmenter.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::locale_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(locale),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::granularity_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String_(Self::GranularityAsString(
                segmenter.op_arrow().op_arrow().op_arrow(),
                isolate,
            )),
            NONE,
        );
        // 5. Return options.
        result
    }

    pub unsafe fn GranularityAsString(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        Self::GetGranularityString(isolate, Self::granularity(this))
    }

    pub unsafe fn GetGranularityString(isolate: *mut Isolate, granularity: JSSegmenter_Granularity) -> Handle_String_ {
        let factory = Isolate::factory(isolate);
        match granularity {
            js_segmenter_granularity::GRAPHEME => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::grapheme_string(
                    factory as *mut FactoryBase_Factory,
                ));
            }
            js_segmenter_granularity::WORD => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::word_string(
                    factory as *mut FactoryBase_Factory,
                ));
            }
            js_segmenter_granularity::SENTENCE => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::sentence_string(
                    factory as *mut FactoryBase_Factory,
                ));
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
    pub flags_: internal_SmiBitFieldMember_Flags_38bf5,
}

// Granularity: identifying the segmenter used.
//
// https://tc39.es/ecma402/#sec-segmenter-internal-slots
pub type JSSegmenter_Granularity = i32;
pub mod js_segmenter_granularity {
    pub const GRAPHEME: i32 = 0;
    pub const WORD: i32 = 1;
    pub const SENTENCE: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmenter_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_a95b5,
}

impl JSSegmenter_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_a95b5::new(p1) } }

    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenter_Granularity { self.base.get_BitField_Granularity_0_2() }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenter_Granularity) -> Self {
        self.base.with_BitField_Granularity_0_2(value)
    }
}

impl JSSegmenter {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
