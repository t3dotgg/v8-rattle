// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-relative-time-format-inl.h, src/objects/js-relative-time-format.cc, src/objects/js-relative-time-format.h

use crate::imports::{
    constrain_category, construct_6, construct_copy, construct_from_str, create_instance_u_number_format_style,
    format_numeric_to_value, format_to_value_f64, get_format_style, get_static_class_id, set_minimum_grouping_digits,
    set_unicode_keyword_value,
};
use crate::include::v8_internal::ICU_RELATIVE_DATE_TIME_FORMATTER_TAG;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just_move};
use crate::lib::array::{array, to_array_2, to_array_3};
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapStringBasicStringString, __map_iterator, ne};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{allocator, eq_x, shared_ptr};
use crate::lib::optional::optional;
use crate::lib::set::SetStringString;
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string, eq, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::UDISPCTX_CAPITALIZATION_NONE;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    U_MISSING_RESOURCE_ERROR, U_ZERO_ERROR, u_failure, u_success,
};
use crate::lib::third_party::icu::source::i18n::unicode::decimfmt::DecimalFormat;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::ConstrainedFieldPosition;
use crate::lib::third_party::icu::source::i18n::unicode::numfmt::NumberFormatVtable;
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::{
    FormattedRelativeDateTime, FormattedRelativeDateTimeVtable, RelativeDateTimeFormatter,
};
use crate::lib::third_party::icu::source::i18n::unicode::uformattedvalue::UFIELD_CATEGORY_NUMBER;
use crate::lib::third_party::icu::source::i18n::unicode::unum::{
    UNUM_DECIMAL, UNUM_GROUPING_SEPARATOR_FIELD, UNUM_INTEGER_FIELD,
};
use crate::lib::third_party::icu::source::i18n::unicode::ureldatefmt::{
    UDAT_REL_UNIT_DAY, UDAT_REL_UNIT_HOUR, UDAT_REL_UNIT_MINUTE, UDAT_REL_UNIT_MONTH, UDAT_REL_UNIT_QUARTER,
    UDAT_REL_UNIT_SECOND, UDAT_REL_UNIT_WEEK, UDAT_REL_UNIT_YEAR, UDAT_STYLE_COUNT, UDAT_STYLE_LONG, UDAT_STYLE_NARROW,
    UDAT_STYLE_SHORT, UDateRelativeDateTimeFormatterStyle, URelativeDateTimeUnit,
};
use crate::lib::tree::{TreeIteratorStringBasicStringConst, __tree_node};
use crate::lib::utility::{PairStringBasicStringConstStringBasicStringConst, pair};
use crate::lib::vector::{VectorI32PairAllocatorI32, VectorStringAllocator};
use crate::opaque::ValueTypeStringBasicStringConst;
use crate::src::base::logging::unreachable;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::memory::make_shared_relative_date_time_formatter;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception_3, maybe_return, throw_new_error_2};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::api_callbacks::New;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, MatcherOption, NumberFormatSpan, ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_display_names::Make;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_nan};
use crate::src::objects::option_utils::{
    coerce_options_to_object, get_string_option_string_view_js_relative_time_format_numeric,
    get_string_option_string_view_style_2,
};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRelativeTimeFormat {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub numbering_system: TaggedMember<String>,
    pub icu_formatter: TaggedMember<Foreign>,
    pub flags: SmiBitFieldMember<JSRelativeTimeFormatFlags>,
}

/// Numeric: identifying whether numerical descriptions are always used, or
/// used only when no more specific version is available (e.g., "1 day ago" vs
/// "yesterday").
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-relativetimeformat-instances
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSRelativeTimeFormatNumeric {
    /// numerical descriptions are always used ("1 day ago")
    ALWAYS,
    /// numerical descriptions are used only when no more specific
    /// version is available ("yesterday")
    AUTO,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRelativeTimeFormatFlags {
    pub base: BitFieldGroup<JSRelativeTimeFormatFlags, u32>,
}

impl JSRelativeTimeFormatFlags {
    #[inline]
    pub unsafe fn numeric(self) -> JSRelativeTimeFormatNumeric {
        self.base.get::<JSRelativeTimeFormatNumeric, 0, 1, 0, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_numeric(self, value: JSRelativeTimeFormatNumeric) -> Self {
        self.base.with_js_relative_time_format_numeric(value)
    }
}

impl JSRelativeTimeFormatNumeric {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn numeric(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSRelativeTimeFormatFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl New<u32> for JSRelativeTimeFormatFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { JSRelativeTimeFormatFlags::new(p1) }
}

impl JSRelativeTimeFormat {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// RelativeTimeFormat accessors.
    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged<String> { (*this).locale.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).locale, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn numbering_system(this: *const Self) -> Tagged<String> { (*this).numbering_system.load() }

    #[inline]
    pub unsafe fn set_numbering_system(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).numbering_system, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn icu_formatter(this: *const Self) -> Tagged<Managed<RelativeDateTimeFormatter>> {
        cast::<Tagged<Foreign>, Tagged<Managed<RelativeDateTimeFormatter>>, Managed<RelativeDateTimeFormatter>, Foreign>(
            (*this).icu_formatter.load(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_formatter(
        this: *mut Self,
        value: Tagged<Managed<RelativeDateTimeFormatter>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::store(
            &raw mut (*this).icu_formatter,
            &raw mut (*this).base.base.base,
            <Tagged<Foreign>>::from_tagged::<Managed<RelativeDateTimeFormatter>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSRelativeTimeFormatFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSRelativeTimeFormatFlags) {
        SmiBitFieldMember::<JSRelativeTimeFormatFlags>::store(&raw mut (*this).flags, value);
    }

    #[inline]
    pub unsafe fn set_numeric(this: *mut Self, numeric: JSRelativeTimeFormatNumeric) {
        Self::set_flags(this, Self::flags(this).with_numeric(numeric));
    }

    #[inline]
    pub unsafe fn numeric(this: *const Self) -> JSRelativeTimeFormatNumeric { Self::flags(this).numeric() }
}

// Style: identifying the relative time format style used.
//
// https://tc39.es/ecma402/#sec-properties-of-intl-relativetimeformat-instances

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Everything spelled out.
    LONG,
    /// Abbreviations used when possible.
    SHORT,
    /// Use the shortest possible form.
    NARROW,
}

pub unsafe fn to_icu_style(style: Style) -> UDateRelativeDateTimeFormatterStyle {
    match style {
        Style::LONG => UDAT_STYLE_LONG,
        Style::SHORT => UDAT_STYLE_SHORT,
        Style::NARROW => UDAT_STYLE_NARROW,
    }
}

pub unsafe fn from_icu_style(icu_style: UDateRelativeDateTimeFormatterStyle) -> Style {
    match icu_style {
        UDAT_STYLE_LONG => return Style::LONG,
        UDAT_STYLE_SHORT => return Style::SHORT,
        UDAT_STYLE_NARROW => return Style::NARROW,
        UDAT_STYLE_COUNT => {
            unreachable!();
        }
        _ => {}
    }
    unreachable!()
}

impl JSRelativeTimeFormat {
    /// Creates relative time format object with properties derived from input
    /// locales and options.
    pub unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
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
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !coerce_options_to_object(isolate, input_options, service).to(&raw mut options) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 4. Let opt be a new Record.
        // 5. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        // 6. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let matcher = Maybe::<MatcherOption>::from_just(&raw const maybe_locale_matcher);
        // 7. Let _numberingSystem_ be ? GetOption(_options_, `"numberingSystem"`,
        //    `"string"`, *undefined*, *undefined*).
        rt::object!(basic_string<i8>, numbering_system_str = <basic_string<i8>>::construct());
        let maybe_numbering_system =
            Intl::get_numbering_system_isolate(isolate, options, service, numbering_system_str);
        // 8. If _numberingSystem_ is not *undefined*, then
        // a. If _numberingSystem_ does not match the
        //    `(3*8alphanum) *("-" (3*8alphanum))` sequence, throw a *range_error*
        //     exception.
        maybe_return!(maybe_numbering_system, MaybeDirectHandle::<Self>::new());
        // 9. Set _opt_.[[nu]] to _numberingSystem_.

        // 10. Let localeData be %RelativeTimeFormat%.[[LocaleData]].
        // 11. Let r be
        // resolve_locale(%RelativeTimeFormat%.[[AvailableLocales]],
        //               requestedLocales, opt,
        //               %RelativeTimeFormat%.[[RelevantExtensionKeys]], localeData).
        rt::object!(r = ResolvedLocale::construct());
        if {
            rt::temp!(t, [basic_string<i8>; 1]);
            rt::temp!(t_2, SetStringString);
            rt::temp!(t_3, Maybe<ResolvedLocale>);
            Intl::resolve_locale(
                t_3.p(),
                isolate,
                Self::get_available_locales(),
                &raw const requested_locales,
                matcher,
                {
                    SetStringString::construct_with_il_string_2(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                <basic_string<i8>>::construct_with_s(
                                    t.p() as *mut basic_string<i8>,
                                    c"nu".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 1,
                        },
                        rt::zeroed!(less<basic_string<i8>>),
                    );
                    t_2.live()
                },
            );
            !Maybe::<ResolvedLocale>::to_ptr(t_3.live(), r)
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
        let mut status = U_ZERO_ERROR;
        rt::object!(Locale, icu_locale = construct_copy(&raw const (*r).icu_locale));
        if Maybe::<bool>::from_just(&raw const maybe_numbering_system) {
            let nu_extension_it =
                MapStringBasicStringString::find_less::<[i8; 3]>(&raw mut (*r).extensions, rt::literal(b"nu\0"));
            if ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(nu_extension_it, MapStringBasicStringString::end_4(&raw mut (*r).extensions))
                && !eq(
                    &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(
                        &raw const nu_extension_it,
                    ))
                    .second,
                    numbering_system_str,
                )
                && Intl::is_valid_numbering_system(numbering_system_str)
            {
                set_unicode_keyword_value(
                    icu_locale,
                    {
                        rt::local!(StringPiece, v = construct_from_str(c"nu".as_ptr()));
                        *v
                    },
                    StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        // 12. Let locale be r.[[Locale]].
        rt::object!(Maybe<basic_string<i8>>, maybe_locale_str = Intl::to_language_tag(icu_locale));
        if Maybe::<basic_string<i8>>::is_empty_2(maybe_locale_str) {
            return MaybeDirectHandle::<Self>::new();
        }
        // 13. Set relativeTimeFormat.[[Locale]] to locale.
        let locale_str: DirectHandle<String> = {
            rt::temp!(t, basic_string<i8>);
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                <basic_string<i8>>::c_str({
                    Maybe::<basic_string<i8>>::from_just_2(t.p(), maybe_locale_str);
                    t.live()
                }),
                AllocationType::Young,
            ))
        };
        // 14. Set relativeTimeFormat.[[NumberingSystem]] to r.[[nu]].
        if Maybe::<bool>::from_just(&raw const maybe_numbering_system)
            && Intl::is_valid_numbering_system(numbering_system_str)
        {
            set_unicode_keyword_value(
                icu_locale,
                {
                    rt::local!(StringPiece, v = construct_from_str(c"nu".as_ptr()));
                    *v
                },
                StringPiece::from_string(numbering_system_str),
                &raw mut status,
            );
        }
        // 15. Let dataLocale be r.[[DataLocale]].

        // 16. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = get_string_option_string_view_style_2(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::style_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<3>(&to_array_3::<
                *const [basic_string_view<i8, CharTraitsI8>; 3],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"long".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"short".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"narrow".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<Style, *const Style>::from_array_arr::<3>(&array::<Style, 3> {
                __elems: [Style::LONG, Style::SHORT, Style::NARROW],
            }),
            optional::<Style>::from_v(Style::LONG),
        );
        maybe_return!(maybe_style, MaybeDirectHandle::<Self>::new());
        let style_enum = Maybe::<Style>::from_just(&raw const maybe_style);
        // 17. Set relativeTimeFormat.[[Style]] to s.

        // 18. Let numeric be ? GetOption(options, "numeric", "string",
        //                                «"always", "auto"», "always").
        let maybe_numeric = get_string_option_string_view_js_relative_time_format_numeric(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::numeric_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"always".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"auto".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<JSRelativeTimeFormatNumeric, *const JSRelativeTimeFormatNumeric>::from_array_arr::<2>(&array::<
                JSRelativeTimeFormatNumeric,
                2,
            > {
                __elems: [JSRelativeTimeFormatNumeric::ALWAYS, JSRelativeTimeFormatNumeric::AUTO],
            }),
            optional::<JSRelativeTimeFormatNumeric>::from_v(JSRelativeTimeFormatNumeric::ALWAYS),
        );
        maybe_return!(maybe_numeric, MaybeDirectHandle::<Self>::new());
        let numeric_enum = Maybe::<JSRelativeTimeFormatNumeric>::from_just(&raw const maybe_numeric);
        // 19. Set relativeTimeFormat.[[Numeric]] to numeric.

        // 23. Let relativeTimeFormat.[[NumberFormat]] be
        //     ? Construct(%NumberFormat%, « nfLocale, nfOptions »).
        let mut number_format = create_instance_u_number_format_style(icu_locale, UNUM_DECIMAL, &raw mut status);
        if u_failure(status) != 0 {
            // Data build filter files excluded data in "rbnf_tree" since ECMA402 does
            // not support "algorithmic" numbering systems. Therefore we may get the
            // U_MISSING_RESOURCE_ERROR here. Fallback to locale without the numbering
            // system and create the object again.
            if status == U_MISSING_RESOURCE_ERROR {
                if !number_format.is_null() {
                    ((**(number_format as *const *const NumberFormatVtable)).delete)(number_format);
                }
                status = U_ZERO_ERROR;
                set_unicode_keyword_value(
                    icu_locale,
                    {
                        rt::local!(StringPiece, v = construct_from_str(c"nu".as_ptr()));
                        *v
                    },
                    StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
                number_format = create_instance_u_number_format_style(icu_locale, UNUM_DECIMAL, &raw mut status);
            }
            if u_failure(status) != 0 || number_format.is_null() {
                if !number_format.is_null() {
                    ((**(number_format as *const *const NumberFormatVtable)).delete)(number_format);
                }
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::IcuError)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        if ((**(number_format as *const *const NumberFormatVtable)).get_dynamic_class_id)(number_format)
            == get_static_class_id()
        {
            let decimal_format = number_format as *mut DecimalFormat;
            set_minimum_grouping_digits(decimal_format, -2);
        }
        // Change UDISPCTX_CAPITALIZATION_NONE to other values if
        // ECMA402 later include option to change capitalization.
        // Ref: https://github.com/tc39/proposal-intl-relative-time/issues/11
        rt::scoped!(
            shared_ptr<RelativeDateTimeFormatter>,
            icu_formatter = make_shared_relative_date_time_formatter(
                icu_locale,
                number_format,
                to_icu_style(style_enum),
                UDISPCTX_CAPITALIZATION_NONE,
                &raw mut status
            )
        );
        if u_failure(status) != 0
            || eq_x::<RelativeDateTimeFormatter>(icu_formatter, std::ptr::null_mut::<rt::c_void>())
        {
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
        let numbering_system_string: DirectHandle<String> = {
            rt::temp!(t, basic_string<i8>);
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                <basic_string<i8>>::c_str({
                    Intl::get_numbering_system(t.p(), icu_locale);
                    t.live()
                }),
                AllocationType::Young,
            ))
        };
        let managed_formatter = Managed::<RelativeDateTimeFormatter>::from(
            isolate,
            0,
            <shared_ptr<RelativeDateTimeFormatter>>::new_move(&raw mut icu_formatter),
            AllocationType::Young,
        );
        let relative_time_format_holder =
            DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
                Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map),
            ));
        Self::set_flags(relative_time_format_holder.arrow().arrow().arrow(), JSRelativeTimeFormatFlags::new(0));
        Self::set_locale(
            relative_time_format_holder.arrow().arrow().arrow(),
            locale_str.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_numbering_system(
            relative_time_format_holder.arrow().arrow().arrow(),
            numbering_system_string.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_numeric(relative_time_format_holder.arrow().arrow().arrow(), numeric_enum);
        Self::set_icu_formatter(
            relative_time_format_holder.arrow().arrow().arrow(),
            managed_formatter.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 25. Return relativeTimeFormat.
        MaybeDirectHandle::from_direct_handle(relative_time_format_holder)
    }
}

impl Make for JSRelativeTimeFormat {
    #[inline(always)]
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<JSRelativeTimeFormat> {
        JSRelativeTimeFormat::make(isolate, map, locales, input_options, service)
    }
}

pub unsafe fn style_as_string(isolate: *mut Isolate, style: Style) -> DirectHandle<String> {
    match style {
        Style::LONG => {
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::long_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        }
        Style::SHORT => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::short_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        Style::NARROW => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::narrow_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    }
}

impl JSRelativeTimeFormat {
    pub unsafe fn resolved_options(isolate: *mut Isolate, format_holder: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        rt::scoped!(
            ManagedPtr<RelativeDateTimeFormatter>,
            formatter = Managed::<RelativeDateTimeFormatter>::ptr::<{ ICU_RELATIVE_DATE_TIME_FORMATTER_TAG }>(
                Self::icu_formatter(format_holder.arrow().arrow().arrow()).arrow()
            )
        );
        let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = DirectHandle::<String>::with_object(Self::locale(format_holder.arrow().arrow().arrow()), isolate);
        let numbering_system =
            DirectHandle::<String>::with_object(Self::numbering_system(format_holder.arrow().arrow().arrow()), isolate);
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
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::style_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(style_as_string(
                isolate,
                from_icu_style(get_format_style(ManagedPtr::<RelativeDateTimeFormatter>::arrow(&raw mut formatter))),
            )),
            NONE,
        );
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::numeric_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_string(Self::numeric_as_string(
                format_holder.arrow().arrow().arrow(),
                isolate,
            )),
            NONE,
        );
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::numbering_system_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(numbering_system),
            NONE,
        );
        result
    }

    pub unsafe fn numeric_as_string(this: *const Self, isolate: *mut Isolate) -> Handle<String> {
        match Self::numeric(this) {
            JSRelativeTimeFormatNumeric::ALWAYS => {
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::always_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            }
            JSRelativeTimeFormatNumeric::AUTO => {
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::auto_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            }
        }
    }
}

pub unsafe fn unit_as_string(isolate: *mut Isolate, unit_enum: URelativeDateTimeUnit) -> DirectHandle<String> {
    let factory = Isolate::factory(isolate);
    match unit_enum {
        UDAT_REL_UNIT_SECOND => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::second_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_MINUTE => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::minute_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_HOUR => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::hour_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_DAY => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::day_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_WEEK => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::week_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_MONTH => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::month_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_QUARTER => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::quarter_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_YEAR => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::year_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        _ => unreachable!(),
    }
}

pub unsafe fn get_u_relative_date_time_unit(unit: DirectHandle<String>, unit_enum: *mut URelativeDateTimeUnit) -> bool {
    rt::object!(basic_string<i8>, unit_str = String::to_std_string(unit.arrow().arrow().arrow()));
    if eq_str(unit_str, c"second".as_ptr()) || eq_str(unit_str, c"seconds".as_ptr()) {
        *unit_enum = UDAT_REL_UNIT_SECOND;
    } else if eq_str(unit_str, c"minute".as_ptr()) || eq_str(unit_str, c"minutes".as_ptr()) {
        *unit_enum = UDAT_REL_UNIT_MINUTE;
    } else if eq_str(unit_str, c"hour".as_ptr()) || eq_str(unit_str, c"hours".as_ptr()) {
        *unit_enum = UDAT_REL_UNIT_HOUR;
    } else if eq_str(unit_str, c"day".as_ptr()) || eq_str(unit_str, c"days".as_ptr()) {
        *unit_enum = UDAT_REL_UNIT_DAY;
    } else if eq_str(unit_str, c"week".as_ptr()) || eq_str(unit_str, c"weeks".as_ptr()) {
        *unit_enum = UDAT_REL_UNIT_WEEK;
    } else if eq_str(unit_str, c"month".as_ptr()) || eq_str(unit_str, c"months".as_ptr()) {
        *unit_enum = UDAT_REL_UNIT_MONTH;
    } else if eq_str(unit_str, c"quarter".as_ptr()) || eq_str(unit_str, c"quarters".as_ptr()) {
        *unit_enum = UDAT_REL_UNIT_QUARTER;
    } else if eq_str(unit_str, c"year".as_ptr()) || eq_str(unit_str, c"years".as_ptr()) {
        *unit_enum = UDAT_REL_UNIT_YEAR;
    } else {
        return false;
    }
    true
}

pub unsafe fn format_common<T: Copy>(
    isolate: *mut Isolate,
    format: DirectHandle<JSRelativeTimeFormat>,
    value_obj: Handle<Object>,
    unit_obj: Handle<Object>,
    func_name: *const i8,
    format_to_result: Option<
        unsafe fn(*mut Isolate, *const FormattedRelativeDateTime, usize, bool) -> MaybeDirectHandle<T>,
    >,
) -> MaybeDirectHandle<T> {
    // 3. Let value be ? ToNumber(value).
    let mut value = DirectHandle::<Object>::new();
    if !Object::to_number_object_handle(isolate, value_obj).to_direct_handle_2::<Object>(&raw mut value) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let number = Object::number_value_object(value.deref_object());
    // 4. Let unit be ? ToString(unit).
    let mut unit = Handle::<String>::new();
    if !Object::to_string_object_handle(isolate, unit_obj).to(&raw mut unit) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 4. If isFinite(value) is false, then throw a RangeError exception.
    if !isfinite_f64(number) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::NotFiniteNumber,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        func_name,
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        ManagedPtr<RelativeDateTimeFormatter>,
        formatter = Managed::<RelativeDateTimeFormatter>::ptr::<{ ICU_RELATIVE_DATE_TIME_FORMATTER_TAG }>(
            JSRelativeTimeFormat::icu_formatter(format.arrow().arrow().arrow()).arrow()
        )
    );
    let mut unit_enum: URelativeDateTimeUnit = 0;
    if !get_u_relative_date_time_unit(DirectHandle::<String>::from_handle(unit), &raw mut unit_enum) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_handle_string(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidUnit,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        func_name,
                        AllocationType::Young,
                    ),
                    unit,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut status = U_ZERO_ERROR;
    let mut formatted = rt::room!(FormattedRelativeDateTime);
    if matches!(JSRelativeTimeFormat::numeric(format.arrow().arrow().arrow()), JSRelativeTimeFormatNumeric::ALWAYS) {
        format_numeric_to_value(
            &raw mut formatted,
            ManagedPtr::<RelativeDateTimeFormatter>::arrow(&raw mut formatter),
            number,
            unit_enum,
            &raw mut status,
        );
    } else {
        format_to_value_f64(
            &raw mut formatted,
            ManagedPtr::<RelativeDateTimeFormatter>::arrow(&raw mut formatter),
            number,
            unit_enum,
            &raw mut status,
        );
    }
    let _formatted = rt::guard(&raw mut formatted);
    if u_failure(status) != 0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::known(format_to_result)(
        isolate,
        &raw const formatted,
        rt::same_bytes(unit_as_string(isolate, unit_enum)),
        is_nan(value.deref_object()),
    )
}

pub unsafe fn format_to_string(
    isolate: *mut Isolate,
    formatted: *const FormattedRelativeDateTime,
    unit: DirectHandle<String>,
    is_nan: bool,
) -> MaybeDirectHandle<String> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((**(formatted as *const *const FormattedRelativeDateTimeVtable)).to_string)(result, formatted, &raw mut status);
    let _result = rt::guard(result);
    if u_failure(status) != 0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result))
}

pub unsafe fn format_to_string_plain(
    p0: *mut Isolate,
    p1: *const FormattedRelativeDateTime,
    p2: usize,
    p3: bool,
) -> MaybeDirectHandle<String> {
    format_to_string(p0, p1, rt::same_bytes(p2), p3)
}

pub unsafe fn add_literal(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    string: *const UnicodeString,
    index: i32,
    start: i32,
    limit: i32,
) -> Maybe<bool> {
    let mut substring = DirectHandle::<String>::new();
    assign_return_on_exception_3!(&raw mut substring, Intl::to_string_with_begin(isolate, string, start, limit));
    Intl::add_element(
        isolate,
        array,
        index as u32,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::literal_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        substring,
    );
    just_move::<bool>(true)
}

pub unsafe fn add_unit(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    string: *const UnicodeString,
    index: i32,
    part: *const NumberFormatSpan,
    unit: DirectHandle<String>,
    is_nan: bool,
) -> Maybe<bool> {
    let mut substring = DirectHandle::<String>::new();
    assign_return_on_exception_3!(
        &raw mut substring,
        Intl::to_string_with_begin(isolate, string, (*part).begin_pos, (*part).end_pos)
    );
    Intl::add_element_with_additional_property_name(
        isolate,
        array,
        index as u32,
        Intl::number_field_to_type(isolate, part, string, is_nan),
        substring,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::unit_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>)),
        unit,
    );
    just_move::<bool>(true)
}

pub unsafe fn format_to_js_array(
    isolate: *mut Isolate,
    formatted: *const FormattedRelativeDateTime,
    unit: DirectHandle<String>,
    is_nan: bool,
) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::local!(string, UnicodeString);
    ((**(formatted as *const *const FormattedRelativeDateTimeVtable)).to_string)(string, formatted, &raw mut status);
    let _string = rt::guard(string);
    let factory = Isolate::factory(isolate);
    let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
        factory,
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    rt::object!(ConstrainedFieldPosition, cfpos = construct_6());
    constrain_category(cfpos, UFIELD_CATEGORY_NUMBER as i32);
    let mut index: i32 = 0;
    let mut previous_end: i32 = 0;
    rt::scoped!(VectorI32PairAllocatorI32, groups = VectorI32PairAllocatorI32::new());
    while ((**(formatted as *const *const FormattedRelativeDateTimeVtable)).next_position)(
        formatted,
        cfpos,
        &raw mut status,
    ) != 0
        && u_success(status) != 0
    {
        let category = ConstrainedFieldPosition::get_category(cfpos);
        let field = ConstrainedFieldPosition::get_field(cfpos);
        let mut start = ConstrainedFieldPosition::get_start(cfpos);
        let limit = ConstrainedFieldPosition::get_limit(cfpos);
        if category == UFIELD_CATEGORY_NUMBER as i32 {
            if field == UNUM_GROUPING_SEPARATOR_FIELD as i32 {
                VectorI32PairAllocatorI32::push_back_move_move(
                    &raw mut groups,
                    pair::<i32, i32>::with_u1(start, limit),
                );
                continue;
            }
            if start > previous_end {
                let mut maybe_added = add_literal(isolate, array, string, index, previous_end, start);
                index = index.wrapping_add(1);
                maybe_return!(
                    maybe_added,
                    MaybeDirectHandle::<JSArray>::from_direct_handle(DirectHandle::<JSArray>::new())
                );
            }
            if field == UNUM_INTEGER_FIELD as i32 {
                for start_limit in rt::values(
                    VectorI32PairAllocatorI32::begin(&raw mut groups).__i,
                    VectorI32PairAllocatorI32::end(&raw mut groups).__i,
                ) {
                    if start_limit.first > start {
                        let mut maybe_added = add_unit(
                            isolate,
                            array,
                            string,
                            index,
                            &NumberFormatSpan::new(field, start, start_limit.first),
                            unit,
                            is_nan,
                        );
                        index = index.wrapping_add(1);
                        maybe_return!(
                            maybe_added,
                            MaybeDirectHandle::<JSArray>::from_direct_handle(DirectHandle::<JSArray>::new())
                        );
                        maybe_added = add_unit(
                            isolate,
                            array,
                            string,
                            index,
                            &NumberFormatSpan::new(
                                UNUM_GROUPING_SEPARATOR_FIELD as i32,
                                start_limit.first,
                                start_limit.second,
                            ),
                            unit,
                            is_nan,
                        );
                        index = index.wrapping_add(1);
                        maybe_return!(
                            maybe_added,
                            MaybeDirectHandle::<JSArray>::from_direct_handle(DirectHandle::<JSArray>::new())
                        );
                        start = start_limit.second;
                    }
                }
            }
            let mut maybe_added =
                add_unit(isolate, array, string, index, &NumberFormatSpan::new(field, start, limit), unit, is_nan);
            index = index.wrapping_add(1);
            maybe_return!(
                maybe_added,
                MaybeDirectHandle::<JSArray>::from_direct_handle(DirectHandle::<JSArray>::new())
            );
            previous_end = limit;
        }
    }
    if u_failure(status) != 0 {
        throw_new_error_2!(isolate);
    }
    if UnicodeString::length(string) > previous_end {
        let mut maybe_added = add_literal(isolate, array, string, index, previous_end, UnicodeString::length(string));
        if maybe_added.is_empty() {
            return MaybeDirectHandle::from_direct_handle(DirectHandle::<JSArray>::new());
        }
    }
    JSObject::validate_elements(isolate, <Tagged<JSObject>>::from_tagged::<JSArray>(array.deref()));
    MaybeDirectHandle::from_direct_handle(array)
}

pub unsafe fn format_to_js_array_plain(
    p0: *mut Isolate,
    p1: *const FormattedRelativeDateTime,
    p2: usize,
    p3: bool,
) -> MaybeDirectHandle<JSArray> {
    format_to_js_array(p0, p1, rt::same_bytes(p2), p3)
}

impl JSRelativeTimeFormat {
    /// https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.prototype.format
    pub unsafe fn format(
        isolate: *mut Isolate,
        value_obj: Handle<Object>,
        unit_obj: Handle<Object>,
        format: DirectHandle<Self>,
    ) -> MaybeDirectHandle<String> {
        format_common::<String>(
            isolate,
            format,
            value_obj,
            unit_obj,
            c"Intl.RelativeTimeFormat.prototype.format".as_ptr(),
            Some(format_to_string_plain),
        )
    }

    /// https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.prototype.formatToParts
    pub unsafe fn format_to_parts(
        isolate: *mut Isolate,
        value_obj: Handle<Object>,
        unit_obj: Handle<Object>,
        format: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSArray> {
        format_common::<JSArray>(
            isolate,
            format,
            value_obj,
            unit_obj,
            c"Intl.RelativeTimeFormat.prototype.formatToParts".as_ptr(),
            Some(format_to_js_array_plain),
        )
    }

    pub unsafe fn get_available_locales() -> *const SetStringString {
        // Since RelativeTimeFormatter does not have a method to list all
        // available locales, work around by calling the DateFormat.
        Intl::get_available_locales_for_date_format()
    }
}
