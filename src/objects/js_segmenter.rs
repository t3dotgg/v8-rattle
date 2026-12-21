// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-segmenter-inl.h, src/objects/js-segmenter.cc, src/objects/js-segmenter.h

use crate::imports::{construct_copy, create_character_instance, create_sentence_instance, create_word_instance};
use crate::include::v8_maybe::Maybe;
use crate::lib::array::{array, to_array_3};
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::set::SetStringString;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::brkiter::BreakIterator;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::U_ZERO_ERROR;
use crate::lib::vector::vector;
use crate::src::base::bit_field::BitField;
use crate::src::builtins::builtins_intl::Make;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception, maybe_return, throw_new_error};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, ResolvedLocale};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::Managed;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::option_utils::{get_options_object, get_string_option_string_view};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{lib::third_party::icu::source::common::unicode::utypes::u_success};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSegmenter {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub icu_break_iterator: TaggedMember<Foreign>,
    pub flags: SmiBitFieldMember<JSSegmenterFlags>,
}

rt::derives!(JSSegmenter, base: JSObject);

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

rt::derives!(JSSegmenterFlags, base: BitFieldGroup<JSSegmenterFlags, u32>);

impl JSSegmenterFlags {
    #[inline]
    pub unsafe fn granularity(self) -> JSSegmenterGranularity { self.get::<JSSegmenterGranularity, 0, 2, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_granularity(self, value: JSSegmenterGranularity) -> Self {
        self.with::<JSSegmenterGranularity, 0, 2, { <BitField<JSSegmenterGranularity, 0, 2>>::MASK_JS_SEGMENTER_GRANULARITY }, 0, 0, 0, 0>(value)
    }
}

impl JSSegmenterGranularity {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::GRAPHEME as i32 || number > Self::SENTENCE as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSSegmenterFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

rt::forward!(JSSegmenterFlags as New<u32>: new(p1: u32) -> Self = Self::new);

impl JSSegmenter {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Segmenter accessors.
    #[inline]
    pub unsafe fn locale(&self) -> Tagged<String> { self.locale.load() }

    #[inline]
    pub unsafe fn set_locale(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.locale.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn icu_break_iterator(&self) -> Tagged<Managed<BreakIterator>> {
        cast::<Managed<BreakIterator>, Foreign, _, _>(self.icu_break_iterator.load())
    }

    #[inline]
    pub unsafe fn set_icu_break_iterator(&self, value: Tagged<Managed<BreakIterator>>, mode: WriteBarrierMode) {
        self.icu_break_iterator.store(self.base.base.base.p(), <Tagged<Foreign>>::from_tagged(value), mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> JSSegmenterFlags { self.flags.load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: JSSegmenterFlags) { self.flags.store(value); }

    #[inline]
    pub unsafe fn set_granularity(&self, granularity: JSSegmenterGranularity) {
        self.set_flags(self.flags().with_granularity(granularity));
    }

    #[inline]
    pub unsafe fn granularity(&self) -> JSSegmenterGranularity { self.flags().granularity() }

    /// Creates segmenter object with properties derived from input locales and
    /// options.
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object, Handle<Object>>,
        input_options: DirectHandle<Object, Handle<Object>>,
        service: Ptr<i8>,
    ) -> MaybeDirectHandle<Self> {
        // 4. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<vector<string, allocator<string>>>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if maybe_requested_locales.is_empty_2() {
            return MaybeDirectHandle::from_direct_handle(<DirectHandle<Self>>::new());
        }
        rt::object!(vector<string, allocator<string>>, mut requested_locales = maybe_requested_locales.from_just_string_vector());
        let mut options = <DirectHandle<JSReceiver>>::new();
        // 5. Let options be GetOptionsObject(_options_).
        assign_return_on_exception!(options.p(), get_options_object(isolate, input_options, service));
        // 7. Let opt be a new Record.
        // 8. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 9. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let matcher = maybe_locale_matcher.from_just();
        // 10. Let localeData be %Segmenter%.[[LocaleData]].

        // 11. Let r be ResolveLocale(%Segmenter%.[[AvailableLocales]],
        // requestedLocales, opt, %Segmenter%.[[RelevantExtensionKeys]]).
        rt::object!(r = ResolvedLocale::construct());
        if {
            let a = Self::get_available_locales();
            rt::object!(t = SetStringString::construct());
            rt::object!(
                Maybe<ResolvedLocale>,
                t_2 = Intl::resolve_locale(isolate, a, requested_locales.p(), matcher, t)
            );
            !t_2.to_resolved_locale(r)
        } {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        // 12. Set segmenter.[[Locale]] to the value of r.[[locale]].
        let locale_str = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(r.locale.c_str(), AllocationType::Young),
        );
        // 13. Let granularity be ? GetOption(options, "granularity", "string", «
        // "grapheme", "word", "sentence" », "grapheme").
        let maybe_granularity = get_string_option_string_view::<JSSegmenterGranularity>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().granularity_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_3::<string_view>(Ptr::to(&mut [
                string_view::of(c"grapheme"),
                string_view::of(c"word"),
                string_view::of(c"sentence"),
            ])))),
            span::from_array(Ptr::to(&mut array::<JSSegmenterGranularity, 3> {
                __elems: [
                    JSSegmenterGranularity::GRAPHEME,
                    JSSegmenterGranularity::WORD,
                    JSSegmenterGranularity::SENTENCE,
                ],
            })),
            optional_2::from_value(JSSegmenterGranularity::GRAPHEME),
        );
        maybe_return!(maybe_granularity, MaybeDirectHandle::<Self>::new());
        let granularity_enum = maybe_granularity.from_just();
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), r.icu_locale.p().raw());
        let _icu_locale = rt::guard(icu_locale);
        rt::dcheck!(icu_locale.is_bogus() == 0);
        let mut status = U_ZERO_ERROR;
        rt::scoped!(unique_ptr<BreakIterator, default_delete<BreakIterator>>, icu_break_iterator = unique_ptr::<BreakIterator, default_delete<BreakIterator>>::new());
        match granularity_enum {
            JSSegmenterGranularity::GRAPHEME => {
                icu_break_iterator
                    .reset::<(), (), (), ()>(Ptr::new(create_character_instance(icu_locale.raw(), status.p().raw())));
            }
            JSSegmenterGranularity::WORD => {
                icu_break_iterator
                    .reset::<(), (), (), ()>(Ptr::new(create_word_instance(icu_locale.raw(), status.p().raw())));
            }
            JSSegmenterGranularity::SENTENCE => {
                icu_break_iterator
                    .reset::<(), (), (), ()>(Ptr::new(create_sentence_instance(icu_locale.raw(), status.p().raw())));
            }
        }
        rt::dcheck!(u_success(status) != 0);
        // DCHECK_NOT_NULL(icu_break_iterator.get());
        let managed_break_iterator = Managed::<BreakIterator>::from(
            isolate,
            0,
            shared_ptr::from_unique_ptr(icu_break_iterator.p()),
            AllocationType::Young,
        );
        // Now all properties are ready, so we can allocate the result object.
        let segmenter = <DirectHandle<Self>>::from_handle(cast::<Self, JSObject, _, Handle_2<Self>>(
            isolate.factory().new_fast_or_slow_js_object_from_map(map),
        ));
        segmenter.set_flags(JSSegmenterFlags::new(0));
        // 12. Set segmenter.[[Locale]] to the value of r.[[Locale]].
        segmenter.set_locale(locale_str.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 14. Set segmenter.[[SegmenterGranularity]] to granularity.
        segmenter.set_granularity(granularity_enum);
        segmenter.set_icu_break_iterator(managed_break_iterator.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 15. Return segmenter.
        MaybeDirectHandle::from_direct_handle(segmenter)
    }
}

rt::forward!(JSSegmenter as Make: make(isolate: Ptr<Isolate>, map: DirectHandle<Map>, locales: DirectHandle<Object, Handle<Object>>, input_options: DirectHandle<Object, Handle<Object>>, service: Ptr<i8>) -> MaybeDirectHandle<JSSegmenter> = Self::make);

impl JSSegmenter {
    /// https://tc39.es/ecma402/#sec-Intl.Segmenter.prototype.resolvedOptions
    pub unsafe fn resolved_options(isolate: Ptr<Isolate>, segmenter: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = isolate.factory();
        // 3. Let options be ! ObjectCreate(%ObjectPrototype%).
        let result = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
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

        let locale = <DirectHandle<String>>::with_object(segmenter.locale(), isolate);
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::from_handle_internalized_string(factory.locale_string()),
            DirectHandle::from_direct_handle(locale),
            NONE,
        );
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::from_handle_internalized_string(factory.granularity_string()),
            DirectHandle::from_handle_string(segmenter.granularity_as_string(isolate)),
            NONE,
        );
        // 5. Return options.
        result
    }

    pub unsafe fn granularity_as_string(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        Self::get_granularity_string(isolate, self.granularity())
    }

    pub unsafe fn get_granularity_string(
        isolate: Ptr<Isolate>,
        granularity: JSSegmenterGranularity,
    ) -> Handle_2<String> {
        let factory = isolate.factory();
        match granularity {
            JSSegmenterGranularity::GRAPHEME => Handle_2::<String>::from_handle(factory.grapheme_string()),
            JSSegmenterGranularity::WORD => Handle_2::<String>::from_handle(factory.word_string()),
            JSSegmenterGranularity::SENTENCE => Handle_2::<String>::from_handle(factory.sentence_string()),
        }
    }

    pub unsafe fn get_available_locales() -> Ptr<SetStringString> { Intl::get_available_locales() }
}
