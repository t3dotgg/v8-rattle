// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-relative-time-format-inl.h, src/objects/js-relative-time-format.cc, src/objects/js-relative-time-format.h

use crate::imports::{
    constrainCategory, createInstance_UNumberFormatStyle, formatNumericToValue, formatToValue_f64, getFormatStyle,
    icu_78_ctor_Locale_ref_4c688, icu_78_ctor_c9fb0, icu_78_ctor_i8_ptr_0e3bd, icu_78_getStaticClassID_e8ac7,
    setMinimumGroupingDigits, setUnicodeKeywordValue,
};
use crate::include::v8_maybe::{
    Just_bool_148, Maybe_MatcherOption, Maybe_Numeric, Maybe_ResolvedLocale, Maybe_bool, Maybe_string,
    Maybe_vector_string, kNullMaybe, v8_Maybe_Style_4ebe4,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::operations::less_string;
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{
    make_shared_5f73, op_eq_RelativeDateTimeFormatter, shared_ptr_RelativeDateTimeFormatter,
};
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::map::{__map_iterator_5ad6, map_string_string};
use crate::lib::set::set_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::UDISPCTX_CAPITALIZATION_NONE;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    UErrorCode, U_FAILURE, U_MISSING_RESOURCE_ERROR, U_SUCCESS, U_ZERO_ERROR,
};
use crate::lib::third_party::icu::source::i18n::unicode::decimfmt::DecimalFormat;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::ConstrainedFieldPosition;
use crate::lib::third_party::icu::source::i18n::unicode::numfmt::NumberFormat_vtable;
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::{
    FormattedRelativeDateTime, FormattedRelativeDateTime_vtable,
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
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__optional::optional::{__Cr_optional_Style_55b45, optional_Numeric};
use crate::src::copies::lib::__vector::vector::vector_pair_i32_i32;
use crate::src::copies::lib::array::{
    __Cr_array_Style_3_e52ba, array_Numeric_2, to_array_const_string_view_2, to_array_const_string_view_3,
};
use crate::src::copies::lib::map::op_ne___map_iterator_5ad6_ref;
use crate::src::copies::lib::span::{__Cr_span_const_Style_90ddf, span_const_Numeric, span_const_string_view};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSArray, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver,
    DirectHandle_JSRelativeTimeFormat, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, DirectHandle_String_,
    Handle_Object, Handle_String_,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSArray, MaybeDirectHandle_JSRelativeTimeFormat, MaybeDirectHandle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_cde14;
use crate::src::objects::casting::{Cast_6166, Cast_6e02};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::intl_objects::{Intl, Intl_ResolvedLocale, NumberFormatSpan};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::{Managed_RelativeDateTimeFormatter, Managed_RelativeDateTimeFormatter_Ptr};
use crate::src::objects::objects::{IsNaN, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{
    CoerceOptionsToObject, GetStringOption_Numeric,
    internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_feeae,
};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_2f4e, Tagged_Foreign, Tagged_JSObject, Tagged_Object, Tagged_String_};
use crate::src::objects::tagged_field::{
    TaggedMember_Foreign, TaggedMember_String_, internal_SmiBitFieldMember_Flags_73bb8,
};

impl JSRelativeTimeFormat {
    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged_String_ { (*this).locale_.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).locale_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn numberingSystem(this: *const Self) -> Tagged_String_ { (*this).numberingSystem_.load() }

    #[inline]
    pub unsafe fn set_numberingSystem(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).numberingSystem_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn icu_formatter(this: *const Self) -> Tagged_2f4e {
        Cast_6166((*this).icu_formatter_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_formatter(this: *mut Self, value: Tagged_2f4e, mode: WriteBarrierMode) {
        TaggedMember_Foreign::store(
            &raw mut (*this).icu_formatter_,
            &raw mut (*this).base.base.base,
            Tagged_Foreign::new_7421(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSRelativeTimeFormat_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSRelativeTimeFormat_Flags) {
        internal_SmiBitFieldMember_Flags_73bb8::store(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_numeric(this: *mut Self, numeric: JSRelativeTimeFormat_Numeric) {
        Self::set_flags(this, Self::flags(this).with_numeric(numeric));
    }

    #[inline]
    pub unsafe fn numeric(this: *const Self) -> JSRelativeTimeFormat_Numeric { Self::flags(this).numeric() }
}

pub type Style = i32;
pub mod style {
    pub const LONG: i32 = 0;
    pub const SHORT: i32 = 1;
    pub const NARROW: i32 = 2;
}

pub unsafe fn toIcuStyle(style: Style) -> UDateRelativeDateTimeFormatterStyle {
    match style {
        style::LONG => return UDAT_STYLE_LONG,
        style::SHORT => return UDAT_STYLE_SHORT,
        style::NARROW => return UDAT_STYLE_NARROW,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn fromIcuStyle(icu_style: UDateRelativeDateTimeFormatterStyle) -> Style {
    match icu_style {
        UDAT_STYLE_LONG => return style::LONG,
        UDAT_STYLE_SHORT => return style::SHORT,
        UDAT_STYLE_NARROW => return style::NARROW,
        UDAT_STYLE_COUNT => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSRelativeTimeFormat {
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        locales: DirectHandle_Object,
        input_options: DirectHandle_Object,
        service: *const i8,
    ) -> MaybeDirectHandle_JSRelativeTimeFormat {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        let mut maybe_requested_locales = rt::room!(Maybe_vector_string);
        Intl::CanonicalizeLocaleList(&raw mut maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(&raw mut maybe_requested_locales);
        if Maybe_vector_string::IsEmpty(&raw const maybe_requested_locales) {
            return MaybeDirectHandle_JSRelativeTimeFormat::new_JSRelativeTimeFormat(
                DirectHandle_JSRelativeTimeFormat::new(),
            );
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe_vector_string::FromJust(&raw mut requested_locales, &raw const maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !CoerceOptionsToObject(isolate, input_options, service).To_JSReceiver(&raw mut options) {
            return MaybeDirectHandle_JSRelativeTimeFormat::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let opt be a new Record.
        // 5. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        // 6. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.IsEmpty() {
            return MaybeDirectHandle_JSRelativeTimeFormat::new();
        }
        let matcher = Maybe_MatcherOption::FromJust(&raw const maybe_locale_matcher);
        // 7. Let _numberingSystem_ be ? GetOption(_options_, `"numberingSystem"`,
        //    `"string"`, *undefined*, *undefined*).
        let mut numbering_system_str = rt::room!(string);
        string::ctor(&raw mut numbering_system_str);
        let _numbering_system_str = rt::guard(&raw mut numbering_system_str);
        let maybe_numberingSystem =
            Intl::GetNumberingSystem_Isolate_ptr(isolate, options, service, &raw mut numbering_system_str);
        if maybe_numberingSystem.IsEmpty() {
            return MaybeDirectHandle_JSRelativeTimeFormat::new();
        }
        // 10. Let localeData be %RelativeTimeFormat%.[[LocaleData]].
        // 11. Let r be
        // ResolveLocale(%RelativeTimeFormat%.[[AvailableLocales]],
        //               requestedLocales, opt,
        //               %RelativeTimeFormat%.[[RelevantExtensionKeys]], localeData).
        rt::large!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_3, [string; 1]);
            rt::temp!(t_2, set_string);
            rt::large_temp!(t_1, Maybe_ResolvedLocale);
            Intl::ResolveLocale(
                t_1.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                        t_2.p(),
                        initializer_list_string {
                            __begin_: {
                                let a_4 = t_3.p() as *mut string;
                                string::ctor_0(a_4, c"nu".as_ptr(), rt::zeroed!(allocator_i8));
                                t_3.live()
                            } as *const string,
                            __size_: 1,
                        },
                        rt::zeroed!(less_string),
                    );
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
            return MaybeDirectHandle_JSRelativeTimeFormat::new_NullMaybeType(kNullMaybe);
        }
        let mut status: UErrorCode = U_ZERO_ERROR;
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        if Maybe_bool::FromJust_const(&raw const maybe_numberingSystem) {
            let nu_extension_it = map_string_string::find_i8_array_less_string_0(
                &raw mut (*r).extensions,
                c"nu".as_ptr() as *const [i8; 3],
            );
            if op_ne___map_iterator_5ad6_ref(
                nu_extension_it,
                map_string_string::__Cr_end_b1892(&raw mut (*r).extensions),
            ) && !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*__map_iterator_5ad6::__Cr_op_arrow_const_aad06(&raw const nu_extension_it)).second,
                &raw const numbering_system_str,
            ) && Intl::IsValidNumberingSystem(&raw const numbering_system_str)
            {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        let mut v_5 = rt::room!(StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_5, c"nu".as_ptr());
                        v_5
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        // 12. Let locale be r.[[Locale]].
        let mut maybe_locale_str = rt::room!(Maybe_string);
        Intl::ToLanguageTag(&raw mut maybe_locale_str, icu_locale);
        let _maybe_locale_str = rt::guard(&raw mut maybe_locale_str);
        if Maybe_string::IsEmpty(&raw const maybe_locale_str) {
            return MaybeDirectHandle_JSRelativeTimeFormat::new();
        }
        // 13. Set relativeTimeFormat.[[Locale]] to locale.
        let locale_str: DirectHandle_String_ = {
            rt::temp!(t_6, string);
            DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                string::c_str({
                    Maybe_string::FromJust_const(t_6.p(), &raw const maybe_locale_str);
                    t_6.live()
                }),
                allocation_type::kYoung,
            ))
        };
        // 14. Set relativeTimeFormat.[[NumberingSystem]] to r.[[nu]].
        if Maybe_bool::FromJust_const(&raw const maybe_numberingSystem)
            && Intl::IsValidNumberingSystem(&raw const numbering_system_str)
        {
            setUnicodeKeywordValue(
                icu_locale,
                {
                    let mut v_7 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_7, c"nu".as_ptr());
                    v_7
                },
                StringPiece::new_string_ref(&raw const numbering_system_str),
                &raw mut status,
            );
        }
        // 16. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_feeae(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::style_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            service,
            span_const_string_view::new_string_view_3(&to_array_const_string_view_3(&[
                string_view { __data_: c"long".as_ptr(), __size_: 4 },
                string_view { __data_: c"short".as_ptr(), __size_: 5 },
                string_view { __data_: c"narrow".as_ptr(), __size_: 6 },
            ])),
            __Cr_span_const_Style_90ddf::new_Style_3(&__Cr_array_Style_3_e52ba {
                __elems_: [style::LONG, style::SHORT, style::NARROW],
            }),
            __Cr_optional_Style_55b45::new_Style_0(style::LONG),
        );
        if maybe_style.IsEmpty() {
            return MaybeDirectHandle_JSRelativeTimeFormat::new();
        }
        let style_enum = v8_Maybe_Style_4ebe4::FromJust(&raw const maybe_style);
        // 18. Let numeric be ? GetOption(options, "numeric", "string",
        //                                «"always", "auto"», "always").
        let maybe_numeric = GetStringOption_Numeric(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::numeric_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            service,
            span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
                string_view { __data_: c"always".as_ptr(), __size_: 6 },
                string_view { __data_: c"auto".as_ptr(), __size_: 4 },
            ])),
            span_const_Numeric::new_Numeric_2(&array_Numeric_2 {
                __elems_: [js_relative_time_format_numeric::ALWAYS, js_relative_time_format_numeric::AUTO],
            }),
            optional_Numeric::new_Numeric_0(js_relative_time_format_numeric::ALWAYS),
        );
        if maybe_numeric.IsEmpty() {
            return MaybeDirectHandle_JSRelativeTimeFormat::new();
        }
        let numeric_enum = Maybe_Numeric::FromJust(&raw const maybe_numeric);
        // 23. Let relativeTimeFormat.[[NumberFormat]] be
        //     ? Construct(%NumberFormat%, « nfLocale, nfOptions »).
        let mut number_format = createInstance_UNumberFormatStyle(icu_locale, UNUM_DECIMAL, &raw mut status);
        if U_FAILURE(status) != 0 {
            // Data build filter files excluded data in "rbnf_tree" since ECMA402 does
            // not support "algorithmic" numbering systems. Therefore we may get the
            // U_MISSING_RESOURCE_ERROR here. Fallback to locale without the numbering
            // system and create the object again.
            if status == U_MISSING_RESOURCE_ERROR {
                if !number_format.is_null() {
                    ((**(number_format as *const *const NumberFormat_vtable)).delete)(number_format);
                }
                status = U_ZERO_ERROR;
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        let mut v_8 = rt::room!(StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_8, c"nu".as_ptr());
                        v_8
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
                number_format = createInstance_UNumberFormatStyle(icu_locale, UNUM_DECIMAL, &raw mut status);
            }
            if U_FAILURE(status) != 0 || number_format.is_null() {
                if !number_format.is_null() {
                    ((**(number_format as *const *const NumberFormat_vtable)).delete)(number_format);
                }
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(Isolate::factory(isolate___2), message_template::kIcuError)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_JSRelativeTimeFormat::new_NullMaybeType(kNullMaybe);
            }
        }
        if ((**(number_format as *const *const NumberFormat_vtable)).getDynamicClassID)(number_format)
            == icu_78_getStaticClassID_e8ac7()
        {
            let decimal_format = number_format as *mut DecimalFormat;
            setMinimumGroupingDigits(decimal_format, -2);
        }
        // Change UDISPCTX_CAPITALIZATION_NONE to other values if
        // ECMA402 later include option to change capitalization.
        // Ref: https://github.com/tc39/proposal-intl-relative-time/issues/11
        let mut icu_formatter = make_shared_5f73(
            icu_locale,
            &raw mut number_format,
            &mut toIcuStyle(style_enum),
            &mut UDISPCTX_CAPITALIZATION_NONE,
            &raw mut status,
        );
        let _icu_formatter = rt::guard(&raw mut icu_formatter);
        if U_FAILURE(status) != 0 || op_eq_RelativeDateTimeFormatter(icu_formatter, std::ptr::null_mut::<rt::c_void>())
        {
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate___3), message_template::kIcuError)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSRelativeTimeFormat::new_NullMaybeType(kNullMaybe);
        }
        let numbering_system_string: DirectHandle_String_ = {
            rt::temp!(t_9, string);
            DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                string::c_str({
                    Intl::GetNumberingSystem(t_9.p(), icu_locale);
                    t_9.live()
                }),
                allocation_type::kYoung,
            ))
        };
        let managed_formatter = Managed_RelativeDateTimeFormatter::From(
            isolate,
            0,
            shared_ptr_RelativeDateTimeFormatter::__Cr_new_shared_ptr_RelativeDateTimeFormatter_ref_69cc1(
                &raw mut icu_formatter,
            ),
            allocation_type::kYoung,
        );
        let relative_time_format_holder = DirectHandle_JSRelativeTimeFormat::new_JSRelativeTimeFormat(Cast_6e02(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
        Self::set_flags(
            relative_time_format_holder.op_arrow().op_arrow().op_arrow(),
            JSRelativeTimeFormat_Flags::new(0),
        );
        Self::set_locale(
            relative_time_format_holder.op_arrow().op_arrow().op_arrow(),
            locale_str.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_numberingSystem(
            relative_time_format_holder.op_arrow().op_arrow().op_arrow(),
            numbering_system_string.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_numeric(relative_time_format_holder.op_arrow().op_arrow().op_arrow(), numeric_enum);
        Self::set_icu_formatter(
            relative_time_format_holder.op_arrow().op_arrow().op_arrow(),
            managed_formatter.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        // 25. Return relativeTimeFormat.
        MaybeDirectHandle_JSRelativeTimeFormat::new_JSRelativeTimeFormat(relative_time_format_holder)
    }
}

pub unsafe fn StyleAsString(isolate: *mut Isolate, style: Style) -> DirectHandle_String_ {
    match style {
        style::LONG => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::long_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        style::SHORT => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::short_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        style::NARROW => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::narrow_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSRelativeTimeFormat {
    pub unsafe fn ResolvedOptions(
        isolate: *mut Isolate,
        format_holder: DirectHandle_JSRelativeTimeFormat,
    ) -> DirectHandle_JSObject {
        let factory = Isolate::factory(isolate);
        let mut formatter = Managed_RelativeDateTimeFormatter::ptr(
            Self::icu_formatter(format_holder.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _formatter = rt::guard(&raw mut formatter);
        let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Self::locale(format_holder.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let numberingSystem = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Self::numberingSystem(format_holder.op_arrow().op_arrow().op_arrow()),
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
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::style_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(StyleAsString(
                isolate,
                fromIcuStyle(getFormatStyle(Managed_RelativeDateTimeFormatter_Ptr::op_arrow(&raw mut formatter))),
            )),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::numeric_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String_(Self::NumericAsString(
                format_holder.op_arrow().op_arrow().op_arrow(),
                isolate,
            )),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::numberingSystem_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(numberingSystem),
            NONE,
        );
        result
    }

    pub unsafe fn NumericAsString(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        match Self::numeric(this) {
            js_relative_time_format_numeric::ALWAYS => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::always_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory));
            }
            js_relative_time_format_numeric::AUTO => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::auto_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn UnitAsString(isolate: *mut Isolate, unit_enum: URelativeDateTimeUnit) -> DirectHandle_String_ {
    let factory = Isolate::factory(isolate);
    match unit_enum {
        UDAT_REL_UNIT_SECOND => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::second_string(
            factory as *mut FactoryBase_Factory,
        )),
        UDAT_REL_UNIT_MINUTE => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::minute_string(
            factory as *mut FactoryBase_Factory,
        )),
        UDAT_REL_UNIT_HOUR => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::hour_string(
            factory as *mut FactoryBase_Factory,
        )),
        UDAT_REL_UNIT_DAY => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::day_string(
            factory as *mut FactoryBase_Factory,
        )),
        UDAT_REL_UNIT_WEEK => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::week_string(
            factory as *mut FactoryBase_Factory,
        )),
        UDAT_REL_UNIT_MONTH => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::month_string(
            factory as *mut FactoryBase_Factory,
        )),
        UDAT_REL_UNIT_QUARTER => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::quarter_string(
            factory as *mut FactoryBase_Factory,
        )),
        UDAT_REL_UNIT_YEAR => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::year_string(
            factory as *mut FactoryBase_Factory,
        )),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn GetURelativeDateTimeUnit(unit: DirectHandle_String_, unit_enum: *mut URelativeDateTimeUnit) -> bool {
    let mut unit_str = rt::room!(string);
    String_::ToStdString(&raw mut unit_str, unit.op_arrow().op_arrow().op_arrow());
    let _unit_str = rt::guard(&raw mut unit_str);
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"second".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"seconds".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_SECOND;
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"minute".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"minutes".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_MINUTE;
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"hour".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"hours".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_HOUR;
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"day".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"days".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_DAY;
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"week".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"weeks".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_WEEK;
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"month".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"months".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_MONTH;
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"quarter".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"quarters".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_QUARTER;
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"year".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(&raw const unit_str, c"years".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_YEAR;
    } else {
        return false;
    }
    true
}

pub unsafe fn FormatCommon_JSArray(
    isolate: *mut Isolate,
    format: DirectHandle_JSRelativeTimeFormat,
    value_obj: Handle_Object,
    unit_obj: Handle_Object,
    func_name: *const i8,
    formatToResult: Option<
        unsafe fn(*mut Isolate, *const FormattedRelativeDateTime, usize, bool) -> MaybeDirectHandle_JSArray,
    >,
) -> MaybeDirectHandle_JSArray {
    // 3. Let value be ? ToNumber(value).
    let mut value = DirectHandle_Object::new();
    if !Object::ToNumber_Object_Handle(isolate, value_obj).To_Object_DirectHandle_Object_ptr(&raw mut value) {
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    let number = Object::NumberValue_Tagged_Object(value.op_deref());
    // 4. Let unit be ? ToString(unit).
    let mut unit = Handle_String_::new();
    if !Object::ToString_Object_Handle(isolate, unit_obj).To_String_(&raw mut unit) {
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    // 4. If isFinite(value) is false, then throw a RangeError exception.
    if !isfinite_f64(number) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kNotFiniteNumber,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        func_name,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    let mut formatter = Managed_RelativeDateTimeFormatter::ptr(
        JSRelativeTimeFormat::icu_formatter(format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _formatter = rt::guard(&raw mut formatter);
    let mut unit_enum: URelativeDateTimeUnit = 0;
    if !GetURelativeDateTimeUnit(DirectHandle_String_::new_String_(unit), &raw mut unit_enum) {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String__Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kInvalidUnit,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        func_name,
                        allocation_type::kYoung,
                    ),
                    unit,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut formatted = rt::room!(FormattedRelativeDateTime);
    if JSRelativeTimeFormat::numeric(format.op_arrow().op_arrow().op_arrow()) == js_relative_time_format_numeric::ALWAYS
    {
        formatNumericToValue(
            &raw mut formatted,
            Managed_RelativeDateTimeFormatter_Ptr::op_arrow(&raw mut formatter),
            number,
            unit_enum,
            &raw mut status,
        );
    } else {
        formatToValue_f64(
            &raw mut formatted,
            Managed_RelativeDateTimeFormatter_Ptr::op_arrow(&raw mut formatter),
            number,
            unit_enum,
            &raw mut status,
        );
    }
    let _formatted = rt::guard(&raw mut formatted);
    if U_FAILURE(status) != 0 {
        let isolate___3 = isolate;
        Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___3), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    rt::known(formatToResult)(
        isolate,
        &raw const formatted,
        rt::same_bytes(UnitAsString(isolate, unit_enum)),
        IsNaN(value.op_deref()),
    )
}

pub unsafe fn FormatCommon_String_(
    isolate: *mut Isolate,
    format: DirectHandle_JSRelativeTimeFormat,
    value_obj: Handle_Object,
    unit_obj: Handle_Object,
    func_name: *const i8,
    formatToResult: Option<
        unsafe fn(*mut Isolate, *const FormattedRelativeDateTime, usize, bool) -> MaybeDirectHandle_String_,
    >,
) -> MaybeDirectHandle_String_ {
    // 3. Let value be ? ToNumber(value).
    let mut value = DirectHandle_Object::new();
    if !Object::ToNumber_Object_Handle(isolate, value_obj).To_Object_DirectHandle_Object_ptr(&raw mut value) {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let number = Object::NumberValue_Tagged_Object(value.op_deref());
    // 4. Let unit be ? ToString(unit).
    let mut unit = Handle_String_::new();
    if !Object::ToString_Object_Handle(isolate, unit_obj).To_String_(&raw mut unit) {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    // 4. If isFinite(value) is false, then throw a RangeError exception.
    if !isfinite_f64(number) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kNotFiniteNumber,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        func_name,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut formatter = Managed_RelativeDateTimeFormatter::ptr(
        JSRelativeTimeFormat::icu_formatter(format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _formatter = rt::guard(&raw mut formatter);
    let mut unit_enum: URelativeDateTimeUnit = 0;
    if !GetURelativeDateTimeUnit(DirectHandle_String_::new_String_(unit), &raw mut unit_enum) {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String__Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kInvalidUnit,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        func_name,
                        allocation_type::kYoung,
                    ),
                    unit,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut formatted = rt::room!(FormattedRelativeDateTime);
    if JSRelativeTimeFormat::numeric(format.op_arrow().op_arrow().op_arrow()) == js_relative_time_format_numeric::ALWAYS
    {
        formatNumericToValue(
            &raw mut formatted,
            Managed_RelativeDateTimeFormatter_Ptr::op_arrow(&raw mut formatter),
            number,
            unit_enum,
            &raw mut status,
        );
    } else {
        formatToValue_f64(
            &raw mut formatted,
            Managed_RelativeDateTimeFormatter_Ptr::op_arrow(&raw mut formatter),
            number,
            unit_enum,
            &raw mut status,
        );
    }
    let _formatted = rt::guard(&raw mut formatted);
    if U_FAILURE(status) != 0 {
        let isolate___3 = isolate;
        Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___3), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    rt::known(formatToResult)(
        isolate,
        &raw const formatted,
        rt::same_bytes(UnitAsString(isolate, unit_enum)),
        IsNaN(value.op_deref()),
    )
}

pub unsafe fn FormatToString(
    isolate: *mut Isolate,
    formatted: *const FormattedRelativeDateTime,
    unit: DirectHandle_String_,
    is_nan: bool,
) -> MaybeDirectHandle_String_ {
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(result, UnicodeString);
    ((**(formatted as *const *const FormattedRelativeDateTime_vtable)).toString)(result, formatted, &raw mut status);
    let _result = rt::guard(result);
    if U_FAILURE(status) != 0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Intl::ToString(isolate, result))
}

pub unsafe fn FormatToString_plain(
    p0: *mut Isolate,
    p1: *const FormattedRelativeDateTime,
    p2: usize,
    p3: bool,
) -> MaybeDirectHandle_String_ {
    FormatToString(p0, p1, rt::same_bytes(p2), p3)
}

pub unsafe fn AddLiteral(
    isolate: *mut Isolate,
    array: DirectHandle_JSArray,
    string: *const UnicodeString,
    index: i32,
    start: i32,
    limit: i32,
) -> Maybe_bool {
    let mut substring = DirectHandle_String_::new();
    if !Intl::ToString_i32(isolate, string, start, limit).To_String_(&raw mut substring) {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    Intl::AddElement(
        isolate,
        array,
        index as u32,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::literal_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        substring,
    );
    Just_bool_148(true)
}

pub unsafe fn AddUnit(
    isolate: *mut Isolate,
    array: DirectHandle_JSArray,
    string: *const UnicodeString,
    index: i32,
    part: *const NumberFormatSpan,
    unit: DirectHandle_String_,
    is_nan: bool,
) -> Maybe_bool {
    let mut substring = DirectHandle_String_::new();
    if !Intl::ToString_i32(isolate, string, (*part).begin_pos, (*part).end_pos).To_String_(&raw mut substring) {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    Intl::AddElement_DirectHandle_String_(
        isolate,
        array,
        index as u32,
        Intl::NumberFieldToType(isolate, part, string, is_nan),
        substring,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::unit_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        unit,
    );
    Just_bool_148(true)
}

pub unsafe fn FormatToJSArray(
    isolate: *mut Isolate,
    formatted: *const FormattedRelativeDateTime,
    unit: DirectHandle_String_,
    is_nan: bool,
) -> MaybeDirectHandle_JSArray {
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(string, UnicodeString);
    ((**(formatted as *const *const FormattedRelativeDateTime_vtable)).toString)(string, formatted, &raw mut status);
    let _string = rt::guard(string);
    let factory = Isolate::factory(isolate);
    let array = DirectHandle_JSArray::new_JSArray(Factory::NewJSArray(
        factory,
        0,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    let mut cfpos = rt::room!(ConstrainedFieldPosition);
    icu_78_ctor_c9fb0(&raw mut cfpos);
    let _cfpos = rt::guard(&raw mut cfpos);
    constrainCategory(&raw mut cfpos, UFIELD_CATEGORY_NUMBER as i32);
    let mut index: i32 = 0;
    let mut previous_end: i32 = 0;
    let mut groups = vector_pair_i32_i32::new();
    let _groups = rt::guard(&raw mut groups);
    while ((**(formatted as *const *const FormattedRelativeDateTime_vtable)).nextPosition)(
        formatted,
        &raw mut cfpos,
        &raw mut status,
    ) != 0
        && U_SUCCESS(status) != 0
    {
        let category = ConstrainedFieldPosition::getCategory(&raw const cfpos);
        let field = ConstrainedFieldPosition::getField(&raw const cfpos);
        let mut start = ConstrainedFieldPosition::getStart(&raw const cfpos);
        let limit = ConstrainedFieldPosition::getLimit(&raw const cfpos);
        if category == UFIELD_CATEGORY_NUMBER as i32 {
            if field == UNUM_GROUPING_SEPARATOR_FIELD as i32 {
                vector_pair_i32_i32::push_back(
                    &raw mut groups,
                    &mut pair_i32_i32::__Cr_new_i32_ref_i32_ref_0_i32_ref_i32_ref_155_9faf6(start, limit),
                );
                continue;
            }
            if start > previous_end {
                let mut maybe_added = AddLiteral(isolate, array, string, index, previous_end, start);
                index = index.wrapping_add(1);
                if maybe_added.IsEmpty() {
                    return MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(DirectHandle_JSArray::new());
                }
            }
            if field == UNUM_INTEGER_FIELD as i32 {
                for start_limit in rt::values(
                    vector_pair_i32_i32::begin(&raw mut groups).__i_,
                    vector_pair_i32_i32::end(&raw mut groups).__i_,
                ) {
                    if start_limit.first > start {
                        let mut maybe_added = AddUnit(
                            isolate,
                            array,
                            string,
                            index,
                            &NumberFormatSpan::new(field, start, start_limit.first),
                            unit,
                            is_nan,
                        );
                        index = index.wrapping_add(1);
                        if maybe_added.IsEmpty() {
                            return MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(
                                DirectHandle_JSArray::new(),
                            );
                        }
                        maybe_added = AddUnit(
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
                        if maybe_added.IsEmpty() {
                            return MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(
                                DirectHandle_JSArray::new(),
                            );
                        }
                        start = start_limit.second;
                    }
                }
            }
            let mut maybe_added =
                AddUnit(isolate, array, string, index, &NumberFormatSpan::new(field, start, limit), unit, is_nan);
            index = index.wrapping_add(1);
            if maybe_added.IsEmpty() {
                return MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(DirectHandle_JSArray::new());
            }
            previous_end = limit;
        }
    }
    if U_FAILURE(status) != 0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    if UnicodeString::length(string) > previous_end {
        let mut maybe_added = AddLiteral(isolate, array, string, index, previous_end, UnicodeString::length(string));
        if maybe_added.IsEmpty() {
            return MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(DirectHandle_JSArray::new());
        }
    }
    JSObject::ValidateElements(isolate, Tagged_JSObject::new_JSArray(array.op_deref()));
    MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(array)
}

pub unsafe fn FormatToJSArray_plain(
    p0: *mut Isolate,
    p1: *const FormattedRelativeDateTime,
    p2: usize,
    p3: bool,
) -> MaybeDirectHandle_JSArray {
    FormatToJSArray(p0, p1, rt::same_bytes(p2), p3)
}

impl JSRelativeTimeFormat {
    pub unsafe fn Format(
        isolate: *mut Isolate,
        value_obj: Handle_Object,
        unit_obj: Handle_Object,
        format: DirectHandle_JSRelativeTimeFormat,
    ) -> MaybeDirectHandle_String_ {
        FormatCommon_String_(
            isolate,
            format,
            value_obj,
            unit_obj,
            c"Intl.RelativeTimeFormat.prototype.format".as_ptr(),
            Some(FormatToString_plain),
        )
    }

    pub unsafe fn FormatToParts(
        isolate: *mut Isolate,
        value_obj: Handle_Object,
        unit_obj: Handle_Object,
        format: DirectHandle_JSRelativeTimeFormat,
    ) -> MaybeDirectHandle_JSArray {
        FormatCommon_JSArray(
            isolate,
            format,
            value_obj,
            unit_obj,
            c"Intl.RelativeTimeFormat.prototype.formatToParts".as_ptr(),
            Some(FormatToJSArray_plain),
        )
    }

    pub unsafe fn GetAvailableLocales() -> *const set_string {
        // Since RelativeTimeFormatter does not have a method to list all
        // available locales, work around by calling the DateFormat.
        Intl::GetAvailableLocalesForDateFormat()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRelativeTimeFormat {
    pub base: JSObject,
    pub locale_: TaggedMember_String_,
    pub numberingSystem_: TaggedMember_String_,
    pub icu_formatter_: TaggedMember_Foreign,
    pub flags_: internal_SmiBitFieldMember_Flags_73bb8,
}

// Numeric: identifying whether numerical descriptions are always used, or
// used only when no more specific version is available (e.g., "1 day ago" vs
// "yesterday").
//
// https://tc39.es/ecma402/#sec-properties-of-intl-relativetimeformat-instances
pub type JSRelativeTimeFormat_Numeric = i32;
pub mod js_relative_time_format_numeric {
    pub const ALWAYS: i32 = 0;
    pub const AUTO: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRelativeTimeFormat_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_cde14,
}

impl JSRelativeTimeFormat_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_cde14::new(p1) } }

    #[inline]
    pub unsafe fn numeric(self) -> JSRelativeTimeFormat_Numeric { self.base.get_BitField_Numeric_0_1() }

    #[inline]
    pub unsafe fn with_numeric(self, value: JSRelativeTimeFormat_Numeric) -> Self {
        self.base.with_BitField_Numeric_0_1(value)
    }
}

impl JSRelativeTimeFormat {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
