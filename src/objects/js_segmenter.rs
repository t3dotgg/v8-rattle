// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segmenter-inl.h, src/objects/js-segmenter.cc, src/objects/js-segmenter.h

use crate::imports::{construct_copy, create_character_instance, create_sentence_instance, create_word_instance};
use crate::include::v8_maybe::{Maybe, NULL_MAYBE};
use crate::lib::array::{array, to_array_3};
use crate::lib::memory::{UniquePtrBreakIterator, shared_ptr};
use crate::lib::optional::optional;
use crate::lib::set::SetStringString;
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::brkiter::BreakIterator;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::U_ZERO_ERROR;
use crate::lib::vector::VectorStringAllocator;
use crate::src::base::bit_field::BitFieldJSSegmenterGranularity;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, maybe_return};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::api_callbacks::New;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::cast;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, MatcherOption, ResolvedLocale};
use crate::src::objects::js_display_names::Make;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::Managed;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::option_utils::{get_options_object, get_string_option_string_view_js_segmenter_granularity};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmenter {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub icu_break_iterator: TaggedMember<Foreign>,
    pub flags: SmiBitFieldMember<JSSegmenterFlags>,
}

/// Granularity: identifying the segmenter used.
///
/// https://tc39.es/ecma402/#sec-segmenter-internal-slots
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSSegmenterGranularity {
    /// for character-breaks
    GRAPHEME,
    /// for word-breaks
    WORD,
    /// for sentence-breaks
    SENTENCE,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmenterFlags {
    pub base: BitFieldGroup<JSSegmenterFlags, u32>,
}

impl JSSegmenterFlags {
    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenterGranularity {
        self.base.get::<JSSegmenterGranularity, 0, 2, 0, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenterGranularity) -> Self {
        self.base.with::<JSSegmenterGranularity, 0, 2, { BitFieldJSSegmenterGranularity::MASK_JS_SEGMENTER_GRANULARITY }, 0, 0, 0, 0>(value)
    }
}

impl JSSegmenterGranularity {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn granularity(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSSegmenterFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl New<u32> for JSSegmenterFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { JSSegmenterFlags::new(p1) }
}

impl JSSegmenter {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Segmenter accessors.
    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged<String> { (*this).locale.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).locale, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn icu_break_iterator(this: *const Self) -> Tagged<Managed<BreakIterator>> {
        cast::<Tagged<Foreign>, Tagged<Managed<BreakIterator>>, Managed<BreakIterator>, Foreign>(
            (*this).icu_break_iterator.load(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_break_iterator(
        this: *mut Self,
        value: Tagged<Managed<BreakIterator>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::store(
            &raw mut (*this).icu_break_iterator,
            &raw mut (*this).base.base.base,
            <Tagged<Foreign>>::from_tagged::<Managed<BreakIterator>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSSegmenterFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSSegmenterFlags) {
        SmiBitFieldMember::<JSSegmenterFlags>::store(&raw mut (*this).flags, value);
    }

    #[inline]
    pub unsafe fn set_granularity(this: *mut Self, granularity: JSSegmenterGranularity) {
        Self::set_flags(this, Self::flags(this).with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(this: *const Self) -> JSSegmenterGranularity { Self::flags(this).granularity() }

    /// Creates segmenter object with properties derived from input locales and
    /// options.
    pub unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        // 4. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<VectorStringAllocator>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if Maybe::<VectorStringAllocator>::is_empty_2(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::from_direct_handle(DirectHandle::<Self>::new());
        }
        let mut requested_locales = rt::room!(VectorStringAllocator);
        Maybe::<VectorStringAllocator>::from_just_2(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        let mut options = DirectHandle::<JSReceiver>::new();
        // 5. Let options be GetOptionsObject(_options_).
        if !get_options_object(isolate, input_options, service).to(&raw mut options) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 7. Let opt be a new Record.
        // 8. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 9. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let matcher = Maybe::<MatcherOption>::from_just(&raw const maybe_locale_matcher);
        // 10. Let localeData be %Segmenter%.[[LocaleData]].

        // 11. Let r be ResolveLocale(%Segmenter%.[[AvailableLocales]],
        // requestedLocales, opt, %Segmenter%.[[RelevantExtensionKeys]]).
        rt::object!(r = ResolvedLocale::construct());
        if {
            rt::temp!(t, SetStringString);
            rt::temp!(t_2, Maybe<ResolvedLocale>);
            Intl::resolve_locale(
                t_2.p(),
                isolate,
                Self::get_available_locales(),
                &raw const requested_locales,
                matcher,
                {
                    SetStringString::construct(t.p());
                    t.live()
                },
            );
            !Maybe::<ResolvedLocale>::to_ptr(t_2.live(), r)
        } {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 12. Set segmenter.[[Locale]] to the value of r.[[locale]].
        let locale_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            <basic_string<i8>>::c_str(&raw const (*r).locale),
            AllocationType::Young,
        ));
        // 13. Let granularity be ? GetOption(options, "granularity", "string", «
        // "grapheme", "word", "sentence" », "grapheme").
        let maybe_granularity = get_string_option_string_view_js_segmenter_granularity(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::granularity_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<3>(&to_array_3::<
                *const [basic_string_view<i8, CharTraitsI8>; 3],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"grapheme".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"word".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"sentence".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<JSSegmenterGranularity, *const JSSegmenterGranularity>::from_array_arr::<3>(&array::<
                JSSegmenterGranularity,
                3,
            > {
                __elems: [
                    JSSegmenterGranularity::GRAPHEME,
                    JSSegmenterGranularity::WORD,
                    JSSegmenterGranularity::SENTENCE,
                ],
            }),
            optional::<JSSegmenterGranularity>::from_v(JSSegmenterGranularity::GRAPHEME),
        );
        maybe_return!(maybe_granularity, MaybeDirectHandle::<Self>::new());
        let granularity_enum = Maybe::<JSSegmenterGranularity>::from_just(&raw const maybe_granularity);
        rt::object!(Locale, icu_locale = construct_copy(&raw const (*r).icu_locale));
        let mut status = U_ZERO_ERROR;
        rt::scoped!(UniquePtrBreakIterator, icu_break_iterator = UniquePtrBreakIterator::new());
        match granularity_enum {
            JSSegmenterGranularity::GRAPHEME => {
                UniquePtrBreakIterator::reset_break_iterator(
                    &raw mut icu_break_iterator,
                    create_character_instance(icu_locale, &raw mut status),
                );
            }
            JSSegmenterGranularity::WORD => {
                UniquePtrBreakIterator::reset_break_iterator(
                    &raw mut icu_break_iterator,
                    create_word_instance(icu_locale, &raw mut status),
                );
            }
            JSSegmenterGranularity::SENTENCE => {
                UniquePtrBreakIterator::reset_break_iterator(
                    &raw mut icu_break_iterator,
                    create_sentence_instance(icu_locale, &raw mut status),
                );
            }
        }
        let managed_break_iterator = Managed::<BreakIterator>::from(
            isolate,
            0,
            <shared_ptr<BreakIterator>>::from_unique_ptr(&raw mut icu_break_iterator),
            AllocationType::Young,
        );
        // Now all properties are ready, so we can allocate the result object.
        let segmenter = DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
            Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map),
        ));
        Self::set_flags(segmenter.arrow().arrow().arrow(), JSSegmenterFlags::new(0));
        // 12. Set segmenter.[[Locale]] to the value of r.[[Locale]].
        Self::set_locale(segmenter.arrow().arrow().arrow(), locale_str.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 14. Set segmenter.[[SegmenterGranularity]] to granularity.
        Self::set_granularity(segmenter.arrow().arrow().arrow(), granularity_enum);
        Self::set_icu_break_iterator(
            segmenter.arrow().arrow().arrow(),
            managed_break_iterator.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 15. Return segmenter.
        MaybeDirectHandle::from_direct_handle(segmenter)
    }
}

impl Make for JSSegmenter {
    #[inline(always)]
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<JSSegmenter> {
        JSSegmenter::make(isolate, map, locales, input_options, service)
    }
}

impl JSSegmenter {
    /// https://tc39.es/ecma402/#sec-Intl.Segmenter.prototype.resolvedOptions
    pub unsafe fn resolved_options(isolate: *mut Isolate, segmenter: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        // 3. Let options be ! ObjectCreate(%ObjectPrototype%).
        let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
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

        let locale = DirectHandle::<String>::with_object(Self::locale(segmenter.arrow().arrow().arrow()), isolate);
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::locale_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(locale),
            NONE,
        );
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::granularity_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::from_handle_string(Self::granularity_as_string(
                segmenter.arrow().arrow().arrow(),
                isolate,
            )),
            NONE,
        );
        // 5. Return options.
        result
    }

    pub unsafe fn granularity_as_string(this: *const Self, isolate: *mut Isolate) -> Handle<String> {
        Self::get_granularity_string(isolate, Self::granularity(this))
    }

    pub unsafe fn get_granularity_string(isolate: *mut Isolate, granularity: JSSegmenterGranularity) -> Handle<String> {
        let factory = Isolate::factory(isolate);
        match granularity {
            JSSegmenterGranularity::GRAPHEME => {
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::grapheme_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                ))
            }
            JSSegmenterGranularity::WORD => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::word_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            JSSegmenterGranularity::SENTENCE => {
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::sentence_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                ))
            }
        }
    }

    pub unsafe fn get_available_locales() -> *const SetStringString { Intl::get_available_locales() }
}
