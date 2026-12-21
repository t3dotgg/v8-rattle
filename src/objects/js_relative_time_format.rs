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
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just};
use crate::lib::array::{array, to_array_2, to_array_3};
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::ne;
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{allocator, eq_value_ptrrtcvoid, shared_ptr};
use crate::lib::optional::optional_2;
use crate::lib::set::SetStringString;
use crate::lib::span::span;
use crate::lib::string::{eq, eq_str, string};
use crate::lib::string_view::string_view;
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
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI32PairI32, vector};
use crate::src::base::bit_field::BitField;
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins_intl::Make;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::memory::make_shared_relative_date_time_formatter;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception, maybe_return, throw_new_error};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, NumberFormatSpan, ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_nan};
use crate::src::objects::option_utils::{coerce_options_to_object, get_string_option_string_view};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRelativeTimeFormat {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub numbering_system: TaggedMember<String>,
    pub icu_formatter: TaggedMember<Foreign>,
    pub flags: SmiBitFieldMember<JSRelativeTimeFormatFlags>,
}

rt::derives!(JSRelativeTimeFormat, base: JSObject);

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

rt::derives!(JSRelativeTimeFormatFlags, base: BitFieldGroup<JSRelativeTimeFormatFlags, u32>);

impl JSRelativeTimeFormatFlags {
    #[inline]
    pub unsafe fn numeric(self) -> JSRelativeTimeFormatNumeric {
        self.get::<JSRelativeTimeFormatNumeric, 0, 1, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_numeric(self, value: JSRelativeTimeFormatNumeric) -> Self {
        self.with::<JSRelativeTimeFormatNumeric, 0, 1, { <BitField<JSRelativeTimeFormatNumeric, 0, 1>>::MASK_JS_RELATIVE_TIME_FORMAT_NUMERIC }, 0, 0, 0, 0>(value)
    }
}

impl JSRelativeTimeFormatNumeric {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::ALWAYS as i32 || number > Self::AUTO as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSRelativeTimeFormatFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

rt::forward!(JSRelativeTimeFormatFlags as New<u32>: new(p1: u32) -> Self = Self::new);

impl JSRelativeTimeFormat {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// RelativeTimeFormat accessors.
    #[inline]
    pub unsafe fn locale(&self) -> Tagged<String> { self.locale.load() }

    #[inline]
    pub unsafe fn set_locale(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.locale.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn numbering_system(&self) -> Tagged<String> { self.numbering_system.load() }

    #[inline]
    pub unsafe fn set_numbering_system(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.numbering_system.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn icu_formatter(&self) -> Tagged<Managed<RelativeDateTimeFormatter>> {
        cast::<Managed<RelativeDateTimeFormatter>, Foreign, _, _>(self.icu_formatter.load())
    }

    #[inline]
    pub unsafe fn set_icu_formatter(&self, value: Tagged<Managed<RelativeDateTimeFormatter>>, mode: WriteBarrierMode) {
        self.icu_formatter.store(self.base.base.base.p(), <Tagged<Foreign>>::from_tagged(value), mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> JSRelativeTimeFormatFlags { self.flags.load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: JSRelativeTimeFormatFlags) { self.flags.store(value); }

    #[inline]
    pub unsafe fn set_numeric(&self, numeric: JSRelativeTimeFormatNumeric) {
        // DCHECK(Flags::NumericBit::is_valid(numeric));
        self.set_flags(self.flags().with_numeric(numeric));
    }

    #[inline]
    pub unsafe fn numeric(&self) -> JSRelativeTimeFormatNumeric { self.flags().numeric() }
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
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object, Handle<Object>>,
        input_options: DirectHandle<Object, Handle<Object>>,
        service: Ptr<i8>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<vector<string, allocator<string>>>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if maybe_requested_locales.is_empty_2() {
            return MaybeDirectHandle::from_direct_handle(<DirectHandle<Self>>::new());
        }
        rt::object!(vector<string, allocator<string>>, mut requested_locales = maybe_requested_locales.from_just_string_vector());
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(options.p(), coerce_options_to_object(isolate, input_options, service));
        // 4. Let opt be a new Record.
        // 5. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        // 6. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let matcher = maybe_locale_matcher.from_just();
        // 7. Let _numberingSystem_ be ? GetOption(_options_, `"numberingSystem"`,
        //    `"string"`, *undefined*, *undefined*).
        rt::scoped!(string, numbering_system_str = string::new());
        let maybe_numbering_system =
            Intl::get_numbering_system_isolate(isolate, options, service, numbering_system_str.p());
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
            let a = Self::get_available_locales();
            rt::scoped!([string; 1], t = [string::with_value(c"nu".p(), rt::zeroed!(allocator<i8>))]);
            rt::object!(
                t_2 = SetStringString::construct_with_il_string(
                    initializer_list::<string>::of(t.p().raw()),
                    rt::zeroed!(less<string>)
                )
            );
            rt::object!(
                Maybe<ResolvedLocale>,
                t_3 = Intl::resolve_locale(isolate, a, requested_locales.p(), matcher, t_2)
            );
            !t_3.to_resolved_locale(r)
        } {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        let mut status = U_ZERO_ERROR;
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), r.icu_locale.p().raw());
        let _icu_locale = rt::guard(icu_locale);
        if maybe_numbering_system.from_just() {
            let nu_extension_it = r.extensions.find_mut_less::<[i8; 3]>(Ptr::new(rt::literal(b"nu\0")));
            if ne(nu_extension_it, r.extensions.end_mut_2())
                && !eq(nu_extension_it.second.p(), numbering_system_str.p())
                && Intl::is_valid_numbering_system(numbering_system_str.p())
            {
                set_unicode_keyword_value(
                    icu_locale.raw(),
                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"nu".as_ptr());
                        *v
                    }),
                    rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
            }
        }
        // 12. Let locale be r.[[Locale]].
        rt::object!(Maybe<string>, maybe_locale_str = Intl::to_language_tag(icu_locale));
        if maybe_locale_str.is_empty_2() {
            return MaybeDirectHandle::<Self>::new();
        }
        // 13. Set relativeTimeFormat.[[Locale]] to locale.
        let locale_str: DirectHandle<String> = {
            rt::temp!(t, string);
            <DirectHandle<String>>::from_handle(
                isolate.factory().new_string_from_ascii_checked(
                    ({
                        maybe_locale_str.from_just_string_basic_string(t.p());
                        t.live()
                    })
                    .c_str(),
                    AllocationType::Young,
                ),
            )
        };
        // 14. Set relativeTimeFormat.[[NumberingSystem]] to r.[[nu]].
        if maybe_numbering_system.from_just() && Intl::is_valid_numbering_system(numbering_system_str.p()) {
            set_unicode_keyword_value(
                icu_locale.raw(),
                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                    rt::local!(v, StringPiece);
                    construct_from_str(v.raw(), c"nu".as_ptr());
                    *v
                }),
                rt::same_bytes(StringPiece::from_string(numbering_system_str.p())),
                status.p().raw(),
            );
            rt::dcheck!(u_success(status) != 0);
        }
        // 15. Let dataLocale be r.[[DataLocale]].

        // 16. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = get_string_option_string_view::<Style>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().style_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_3::<string_view>(Ptr::to(&mut [
                string_view::of(c"long"),
                string_view::of(c"short"),
                string_view::of(c"narrow"),
            ])))),
            span::from_array(Ptr::to(&mut array::<Style, 3> { __elems: [Style::LONG, Style::SHORT, Style::NARROW] })),
            optional_2::from_value(Style::LONG),
        );
        maybe_return!(maybe_style, MaybeDirectHandle::<Self>::new());
        let style_enum = maybe_style.from_just();
        // 17. Set relativeTimeFormat.[[Style]] to s.

        // 18. Let numeric be ? GetOption(options, "numeric", "string",
        //                                «"always", "auto"», "always").
        let maybe_numeric = get_string_option_string_view::<JSRelativeTimeFormatNumeric>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().numeric_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
                string_view::of(c"always"),
                string_view::of(c"auto"),
            ])))),
            span::from_array(Ptr::to(&mut array::<JSRelativeTimeFormatNumeric, 2> {
                __elems: [JSRelativeTimeFormatNumeric::ALWAYS, JSRelativeTimeFormatNumeric::AUTO],
            })),
            optional_2::from_value(JSRelativeTimeFormatNumeric::ALWAYS),
        );
        maybe_return!(maybe_numeric, MaybeDirectHandle::<Self>::new());
        let numeric_enum = maybe_numeric.from_just();
        // 19. Set relativeTimeFormat.[[Numeric]] to numeric.

        // 23. Let relativeTimeFormat.[[NumberFormat]] be
        //     ? Construct(%NumberFormat%, « nfLocale, nfOptions »).
        let mut number_format =
            Ptr::new(create_instance_u_number_format_style(icu_locale.raw(), UNUM_DECIMAL, status.p().raw()));
        if u_failure(status) != 0 {
            // Data build filter files excluded data in "rbnf_tree" since ECMA402 does
            // not support "algorithmic" numbering systems. Therefore we may get the
            // U_MISSING_RESOURCE_ERROR here. Fallback to locale without the numbering
            // system and create the object again.
            if status == U_MISSING_RESOURCE_ERROR {
                if !number_format.is_null() {
                    ((*number_format.cast::<Ptr<NumberFormatVtable>>()).delete)(number_format.raw());
                }
                status = U_ZERO_ERROR;
                set_unicode_keyword_value(
                    icu_locale.raw(),
                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"nu".as_ptr());
                        *v
                    }),
                    rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
                number_format =
                    Ptr::new(create_instance_u_number_format_style(icu_locale.raw(), UNUM_DECIMAL, status.p().raw()));
            }
            if u_failure(status) != 0 || number_format.is_null() {
                if !number_format.is_null() {
                    ((*number_format.cast::<Ptr<NumberFormatVtable>>()).delete)(number_format.raw());
                }
                throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
            }
        }
        if Ptr::new(((*number_format.cast::<Ptr<NumberFormatVtable>>()).get_dynamic_class_id)(number_format.raw()))
            == Ptr::new(get_static_class_id())
        {
            let decimal_format = number_format.cast::<DecimalFormat>();
            set_minimum_grouping_digits(decimal_format.raw(), -2);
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
                status.p()
            )
        );
        if u_failure(status) != 0 || eq_value_ptrrtcvoid(icu_formatter, Ptr::null()) {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        let numbering_system_string: DirectHandle<String> = {
            rt::temp!(t, string);
            <DirectHandle<String>>::from_handle(
                isolate.factory().new_string_from_ascii_checked(
                    ({
                        Intl::get_numbering_system(t.p(), icu_locale);
                        t.live()
                    })
                    .c_str(),
                    AllocationType::Young,
                ),
            )
        };
        let managed_formatter = Managed::<RelativeDateTimeFormatter>::from(
            isolate,
            0,
            shared_ptr::new_move(icu_formatter.p()),
            AllocationType::Young,
        );
        let relative_time_format_holder = <DirectHandle<Self>>::from_handle(cast::<Self, JSObject, _, Handle_2<Self>>(
            isolate.factory().new_fast_or_slow_js_object_from_map(map),
        ));
        relative_time_format_holder.set_flags(JSRelativeTimeFormatFlags::new(0));
        relative_time_format_holder.set_locale(locale_str.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        relative_time_format_holder
            .set_numbering_system(numbering_system_string.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        relative_time_format_holder.set_numeric(numeric_enum);
        relative_time_format_holder
            .set_icu_formatter(managed_formatter.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 25. Return relativeTimeFormat.
        MaybeDirectHandle::from_direct_handle(relative_time_format_holder)
    }
}

rt::forward!(JSRelativeTimeFormat as Make: make(isolate: Ptr<Isolate>, map: DirectHandle<Map>, locales: DirectHandle<Object, Handle<Object>>, input_options: DirectHandle<Object, Handle<Object>>, service: Ptr<i8>) -> MaybeDirectHandle<JSRelativeTimeFormat> = Self::make);

pub unsafe fn style_as_string(isolate: Ptr<Isolate>, style: Style) -> DirectHandle<String> {
    match style {
        Style::LONG => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().long_string()),
        Style::SHORT => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().short_string()),
        Style::NARROW => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().narrow_string()),
    }
}

impl JSRelativeTimeFormat {
    pub unsafe fn resolved_options(isolate: Ptr<Isolate>, format_holder: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = isolate.factory();
        rt::scoped!(
            ManagedPtr<RelativeDateTimeFormatter>,
            formatter = format_holder.icu_formatter().ptr_relative_date_time_formatter()
        );
        // DCHECK_NOT_NULL(formatter);
        let result = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = <DirectHandle<String>>::with_object(format_holder.locale(), isolate);
        let numbering_system = <DirectHandle<String>>::with_object(format_holder.numbering_system(), isolate);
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
            DirectHandle::from_handle_internalized_string(factory.style_string()),
            DirectHandle::from_direct_handle(style_as_string(
                isolate,
                from_icu_style(get_format_style(formatter.arrow().raw())),
            )),
            NONE,
        );
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::from_handle_internalized_string(factory.numeric_string()),
            DirectHandle::from_handle_string(format_holder.numeric_as_string(isolate)),
            NONE,
        );
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::from_handle_internalized_string(factory.numbering_system_string()),
            DirectHandle::from_direct_handle(numbering_system),
            NONE,
        );
        result
    }

    pub unsafe fn numeric_as_string(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        match self.numeric() {
            JSRelativeTimeFormatNumeric::ALWAYS => Handle_2::<String>::from_handle(isolate.factory().always_string()),
            JSRelativeTimeFormatNumeric::AUTO => Handle_2::<String>::from_handle(isolate.factory().auto_string()),
        }
    }
}

pub unsafe fn unit_as_string(isolate: Ptr<Isolate>, unit_enum: URelativeDateTimeUnit) -> DirectHandle<String> {
    let factory = isolate.factory();
    match unit_enum {
        UDAT_REL_UNIT_SECOND => <DirectHandle<String>>::from_handle_internalized_string(factory.second_string()),
        UDAT_REL_UNIT_MINUTE => <DirectHandle<String>>::from_handle_internalized_string(factory.minute_string()),
        UDAT_REL_UNIT_HOUR => <DirectHandle<String>>::from_handle_internalized_string(factory.hour_string()),
        UDAT_REL_UNIT_DAY => <DirectHandle<String>>::from_handle_internalized_string(factory.day_string()),
        UDAT_REL_UNIT_WEEK => <DirectHandle<String>>::from_handle_internalized_string(factory.week_string()),
        UDAT_REL_UNIT_MONTH => <DirectHandle<String>>::from_handle_internalized_string(factory.month_string()),
        UDAT_REL_UNIT_QUARTER => <DirectHandle<String>>::from_handle_internalized_string(factory.quarter_string()),
        UDAT_REL_UNIT_YEAR => <DirectHandle<String>>::from_handle_internalized_string(factory.year_string()),
        _ => unreachable!(),
    }
}

pub unsafe fn get_u_relative_date_time_unit(unit: DirectHandle<String>, unit_enum: Ptr<URelativeDateTimeUnit>) -> bool {
    rt::object!(string, unit_str = unit.to_std_string());
    if eq_str(unit_str, c"second".p()) || eq_str(unit_str, c"seconds".p()) {
        *unit_enum.m() = UDAT_REL_UNIT_SECOND;
    } else if eq_str(unit_str, c"minute".p()) || eq_str(unit_str, c"minutes".p()) {
        *unit_enum.m() = UDAT_REL_UNIT_MINUTE;
    } else if eq_str(unit_str, c"hour".p()) || eq_str(unit_str, c"hours".p()) {
        *unit_enum.m() = UDAT_REL_UNIT_HOUR;
    } else if eq_str(unit_str, c"day".p()) || eq_str(unit_str, c"days".p()) {
        *unit_enum.m() = UDAT_REL_UNIT_DAY;
    } else if eq_str(unit_str, c"week".p()) || eq_str(unit_str, c"weeks".p()) {
        *unit_enum.m() = UDAT_REL_UNIT_WEEK;
    } else if eq_str(unit_str, c"month".p()) || eq_str(unit_str, c"months".p()) {
        *unit_enum.m() = UDAT_REL_UNIT_MONTH;
    } else if eq_str(unit_str, c"quarter".p()) || eq_str(unit_str, c"quarters".p()) {
        *unit_enum.m() = UDAT_REL_UNIT_QUARTER;
    } else if eq_str(unit_str, c"year".p()) || eq_str(unit_str, c"years".p()) {
        *unit_enum.m() = UDAT_REL_UNIT_YEAR;
    } else {
        return false;
    }
    true
}

pub unsafe fn format_common<T: Copy>(
    isolate: Ptr<Isolate>,
    format: DirectHandle<JSRelativeTimeFormat>,
    value_obj: Handle<Object>,
    unit_obj: Handle<Object>,
    func_name: Ptr<i8>,
    format_to_result: Option<
        unsafe fn(*mut Isolate, *const FormattedRelativeDateTime, usize, bool) -> MaybeDirectHandle<T>,
    >,
) -> MaybeDirectHandle<T> {
    // 3. Let value be ? ToNumber(value).
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    if !Object::to_number_object_handle(isolate, value_obj).to_direct_handle_number(value.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let number = Object::number_value_object(value.deref_object());
    // 4. Let unit be ? ToString(unit).
    let mut unit = Handle_2::<String>::new();
    assign_return_on_exception!(unit.p(), Object::to_string_object_handle(isolate, unit_obj));
    // 4. If isFinite(value) is false, then throw a RangeError exception.
    if !isfinite_f64(number) {
        throw_new_error!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::NotFiniteNumber,
                isolate.factory().new_string_from_ascii_checked(func_name, AllocationType::Young)
            )
        );
    }
    rt::scoped!(
        ManagedPtr<RelativeDateTimeFormatter>,
        formatter = format.icu_formatter().ptr_relative_date_time_formatter()
    );
    // DCHECK_NOT_NULL(formatter);
    let mut unit_enum: URelativeDateTimeUnit = 0;
    if !get_u_relative_date_time_unit(DirectHandle::from_handle(unit), unit_enum.p()) {
        throw_new_error!(
            isolate,
            new_range_error_with_2_args_string_handle(
                MessageTemplate::InvalidUnit,
                isolate.factory().new_string_from_ascii_checked(func_name, AllocationType::Young),
                unit
            )
        );
    }
    let mut status = U_ZERO_ERROR;
    let mut formatted = rt::room!(FormattedRelativeDateTime);
    if matches!(format.numeric(), JSRelativeTimeFormatNumeric::ALWAYS) {
        format_numeric_to_value(formatted.p().raw(), formatter.arrow().raw(), number, unit_enum, status.p().raw());
    } else {
        format_to_value_f64(formatted.p().raw(), formatter.arrow().raw(), number, unit_enum, status.p().raw());
    }
    let _formatted = rt::guard(formatted.p());
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    rt::known(format_to_result)(
        isolate.raw(),
        formatted.p().raw(),
        rt::same_bytes(unit_as_string(isolate, unit_enum)),
        is_nan(value.deref_object()),
    )
}

pub unsafe fn format_to_string(
    isolate: Ptr<Isolate>,
    formatted: Ptr<FormattedRelativeDateTime>,
    unit: DirectHandle<String>,
    is_nan: bool,
) -> MaybeDirectHandle<String> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((*formatted.cast::<Ptr<FormattedRelativeDateTimeVtable>>()).to_string)(
        result.raw(),
        formatted.raw(),
        status.p().raw(),
    );
    let _result = rt::guard(result);
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result))
}

pub unsafe fn format_to_string_plain(
    p0: *mut Isolate,
    p1: *const FormattedRelativeDateTime,
    p2: usize,
    p3: bool,
) -> MaybeDirectHandle<String> {
    format_to_string(Ptr::new(p0), Ptr::new(p1), rt::same_bytes(p2), p3)
}

pub unsafe fn add_literal(
    isolate: Ptr<Isolate>,
    array: DirectHandle<JSArray>,
    string: Ptr<UnicodeString>,
    index: i32,
    start: i32,
    limit: i32,
) -> Maybe<bool> {
    let mut substring = <DirectHandle<String>>::new();
    if !Intl::to_string_with_begin(isolate, string, start, limit).to(substring.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    Intl::add_element(
        isolate,
        array,
        index as u32,
        DirectHandle::from_handle_internalized_string(isolate.factory().literal_string()),
        substring,
    );
    just(true)
}

pub unsafe fn add_unit(
    isolate: Ptr<Isolate>,
    array: DirectHandle<JSArray>,
    string: Ptr<UnicodeString>,
    index: i32,
    part: Ptr<NumberFormatSpan>,
    unit: DirectHandle<String>,
    is_nan: bool,
) -> Maybe<bool> {
    let mut substring = <DirectHandle<String>>::new();
    if !Intl::to_string_with_begin(isolate, string, part.begin_pos, part.end_pos).to(substring.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    Intl::add_element_with_additional_property_name(
        isolate,
        array,
        index as u32,
        Intl::number_field_to_type(isolate, part, string, is_nan),
        substring,
        DirectHandle::from_handle_internalized_string(isolate.factory().unit_string()),
        unit,
    );
    just(true)
}

pub unsafe fn format_to_js_array(
    isolate: Ptr<Isolate>,
    formatted: Ptr<FormattedRelativeDateTime>,
    unit: DirectHandle<String>,
    is_nan: bool,
) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::local!(string, UnicodeString);
    ((*formatted.cast::<Ptr<FormattedRelativeDateTimeVtable>>()).to_string)(
        string.raw(),
        formatted.raw(),
        status.p().raw(),
    );
    let _string = rt::guard(string);
    let factory = isolate.factory();
    let array = <DirectHandle<JSArray>>::from_handle(factory.new_js_array(
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    rt::local!(cfpos, ConstrainedFieldPosition);
    construct_6(cfpos.raw());
    let _cfpos = rt::guard(cfpos);
    constrain_category(cfpos.raw(), UFIELD_CATEGORY_NUMBER as i32);
    let mut index: i32 = 0;
    let mut previous_end: i32 = 0;
    rt::scoped!(VectorI32PairI32, groups = VectorI32PairI32::new());
    while ((*formatted.cast::<Ptr<FormattedRelativeDateTimeVtable>>()).next_position)(
        formatted.raw(),
        cfpos.raw(),
        status.p().raw(),
    ) != 0
        && u_success(status) != 0
    {
        let category = cfpos.get_category();
        let field = cfpos.get_field();
        let mut start = cfpos.get_start();
        let limit = cfpos.get_limit();
        if category == UFIELD_CATEGORY_NUMBER as i32 {
            if field == UNUM_GROUPING_SEPARATOR_FIELD as i32 {
                groups.push_back_move(pair::with_u1(start, limit));
                continue;
            }
            if start > previous_end {
                let mut maybe_added = add_literal(isolate, array, string, index, previous_end, start);
                index = index.wrapping_add(1);
                maybe_return!(maybe_added, MaybeDirectHandle::from_direct_handle(<DirectHandle<JSArray>>::new()));
            }
            if field == UNUM_INTEGER_FIELD as i32 {
                for start_limit in rt::values(groups.begin_mut().__i, groups.end_mut().__i) {
                    if start_limit.first > start {
                        let mut maybe_added = add_unit(
                            isolate,
                            array,
                            string,
                            index,
                            Ptr::to(&mut NumberFormatSpan::new(field, start, start_limit.first)),
                            unit,
                            is_nan,
                        );
                        index = index.wrapping_add(1);
                        maybe_return!(
                            maybe_added,
                            MaybeDirectHandle::from_direct_handle(<DirectHandle<JSArray>>::new())
                        );
                        maybe_added = add_unit(
                            isolate,
                            array,
                            string,
                            index,
                            Ptr::to(&mut NumberFormatSpan::new(
                                UNUM_GROUPING_SEPARATOR_FIELD as i32,
                                start_limit.first,
                                start_limit.second,
                            )),
                            unit,
                            is_nan,
                        );
                        index = index.wrapping_add(1);
                        maybe_return!(
                            maybe_added,
                            MaybeDirectHandle::from_direct_handle(<DirectHandle<JSArray>>::new())
                        );
                        start = start_limit.second;
                    }
                }
            }
            let mut maybe_added = add_unit(
                isolate,
                array,
                string,
                index,
                Ptr::to(&mut NumberFormatSpan::new(field, start, limit)),
                unit,
                is_nan,
            );
            index = index.wrapping_add(1);
            maybe_return!(maybe_added, MaybeDirectHandle::from_direct_handle(<DirectHandle<JSArray>>::new()));
            previous_end = limit;
        }
    }
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    if string.length() > previous_end {
        let mut maybe_added = add_literal(isolate, array, string, index, previous_end, string.length());
        maybe_return!(maybe_added, MaybeDirectHandle::from_direct_handle(<DirectHandle<JSArray>>::new()));
    }
    JSObject::validate_elements(isolate, Tagged::from_tagged(array.deref()));
    MaybeDirectHandle::from_direct_handle(array)
}

pub unsafe fn format_to_js_array_plain(
    p0: *mut Isolate,
    p1: *const FormattedRelativeDateTime,
    p2: usize,
    p3: bool,
) -> MaybeDirectHandle<JSArray> {
    format_to_js_array(Ptr::new(p0), Ptr::new(p1), rt::same_bytes(p2), p3)
}

impl JSRelativeTimeFormat {
    /// https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.prototype.format
    pub unsafe fn format(
        isolate: Ptr<Isolate>,
        value_obj: Handle<Object>,
        unit_obj: Handle<Object>,
        format: DirectHandle<Self>,
    ) -> MaybeDirectHandle<String> {
        format_common(
            isolate,
            format,
            value_obj,
            unit_obj,
            c"Intl.RelativeTimeFormat.prototype.format".p(),
            Some(format_to_string_plain),
        )
    }

    /// https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.prototype.formatToParts
    pub unsafe fn format_to_parts(
        isolate: Ptr<Isolate>,
        value_obj: Handle<Object>,
        unit_obj: Handle<Object>,
        format: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSArray> {
        format_common(
            isolate,
            format,
            value_obj,
            unit_obj,
            c"Intl.RelativeTimeFormat.prototype.formatToParts".p(),
            Some(format_to_js_array_plain),
        )
    }

    pub unsafe fn get_available_locales() -> Ptr<SetStringString> {
        // Since RelativeTimeFormatter does not have a method to list all
        // available locales, work around by calling the DateFormat.
        Intl::get_available_locales_for_date_format()
    }
}
