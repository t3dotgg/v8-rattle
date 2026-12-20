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
use crate::include::v8_internal::kIcuRelativeDateTimeFormatterTag;
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_af2b};
use crate::lib::__utility::pair::{pair, pair_const_string_const_string};
use crate::lib::__vector::vector::{vector_pair_i32_i32, vector_string};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_string_string};
use crate::lib::set::set_string;
use crate::lib::span::{__Cr_span_af3c9, span_const_string_view};
use crate::lib::string::{
    basic_string, op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::UDISPCTX_CAPITALIZATION_NONE;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    U_FAILURE, U_MISSING_RESOURCE_ERROR, U_SUCCESS, U_ZERO_ERROR,
};
use crate::lib::third_party::icu::source::i18n::unicode::decimfmt::DecimalFormat;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::ConstrainedFieldPosition;
use crate::lib::third_party::icu::source::i18n::unicode::numfmt::NumberFormat_vtable;
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::{
    FormattedRelativeDateTime, FormattedRelativeDateTime_vtable, RelativeDateTimeFormatter,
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
use crate::opaque::__value_type_const_string_const_string;
use crate::src::base::bit_field::{BitField_DisposableStackState_0_1, base_kShift_185f4};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__memory::shared_ptr::make_shared_5f73;
use crate::src::copies::lib::array::{to_array_const_string_view_2, to_array_const_string_view_3};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, Intl_ResolvedLocale, NumberFormatSpan};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, Managed_Ptr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{IsNaN, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{CoerceOptionsToObject, GetStringOption_span_const_string_view};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};

impl JSRelativeTimeFormat {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// RelativeTimeFormat accessors.
    #[inline]
    pub unsafe fn locale(this: *const Self) -> internal_Tagged_c3d49<String_> {
        (*this).locale_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: internal_Tagged_c3d49<String_>, mode: WriteBarrierMode) {
        <TaggedMember<String_>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).locale_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn numberingSystem(this: *const Self) -> internal_Tagged_c3d49<String_> {
        (*this).numberingSystem_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_numberingSystem(this: *mut Self, value: internal_Tagged_c3d49<String_>, mode: WriteBarrierMode) {
        <TaggedMember<String_>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).numberingSystem_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn icu_formatter(this: *const Self) -> internal_Tagged_c3d49<Managed<RelativeDateTimeFormatter>> {
        internal_Cast_T_SourceLocation_520_d1ea1::<Foreign, Managed<RelativeDateTimeFormatter>>(
            (*this).icu_formatter_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_formatter(
        this: *mut Self,
        value: internal_Tagged_c3d49<Managed<RelativeDateTimeFormatter>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_formatter_,
            &raw mut (*this).base.base.base,
            <internal_Tagged_c3d49<Foreign>>::internal_new_T_768_2b277::<Managed<RelativeDateTimeFormatter>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSRelativeTimeFormat_Flags { (*this).flags_.internal_load_const_cc735() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSRelativeTimeFormat_Flags) {
        SmiBitFieldMember::<JSRelativeTimeFormat_Flags>::internal_store_Flags_1f64f(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_numeric(this: *mut Self, numeric: JSRelativeTimeFormat_Numeric) {
        Self::set_flags(this, Self::flags(this).with_numeric(numeric));
    }

    #[inline]
    pub unsafe fn numeric(this: *const Self) -> JSRelativeTimeFormat_Numeric { Self::flags(this).numeric() }
}

// Style: identifying the relative time format style used.
//
// https://tc39.es/ecma402/#sec-properties-of-intl-relativetimeformat-instances

pub type Style = i32;
pub mod style {
    /// Everything spelled out.
    pub const LONG: i32 = 0;
    /// Abbreviations used when possible.
    pub const SHORT: i32 = 1;
    /// Use the shortest possible form.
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
    /// Creates relative time format object with properties derived from input
    /// locales and options.
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::local!(maybe_requested_locales, Maybe<vector_string>);
        Intl::CanonicalizeLocaleList(maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(maybe_requested_locales);
        if Maybe::<vector_string>::v8_IsEmpty_const_0dcf9(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(DirectHandle::<Self>::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe::<vector_string>::v8_FromJust_const_754ca(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !CoerceOptionsToObject(isolate, input_options, service).internal_To_T_const_289_0bbc7(&raw mut options) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let opt be a new Record.
        // 5. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        // 6. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let matcher = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_locale_matcher);
        // 7. Let _numberingSystem_ be ? GetOption(_options_, `"numberingSystem"`,
        //    `"string"`, *undefined*, *undefined*).
        rt::local!(numbering_system_str, basic_string<i8>);
        <basic_string<i8>>::ctor(numbering_system_str);
        let _numbering_system_str = rt::guard(numbering_system_str);
        let maybe_numberingSystem =
            Intl::GetNumberingSystem_Isolate_ptr(isolate, options, service, numbering_system_str);
        // 8. If _numberingSystem_ is not *undefined*, then
        // a. If _numberingSystem_ does not match the
        //    `(3*8alphanum) *("-" (3*8alphanum))` sequence, throw a *RangeError*
        //     exception.
        if maybe_numberingSystem.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        // 9. Set _opt_.[[nu]] to _numberingSystem_.

        // 10. Let localeData be %RelativeTimeFormat%.[[LocaleData]].
        // 11. Let r be
        // ResolveLocale(%RelativeTimeFormat%.[[AvailableLocales]],
        //               requestedLocales, opt,
        //               %RelativeTimeFormat%.[[RelevantExtensionKeys]], localeData).
        rt::local!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_3, [basic_string<i8>; 1]);
            rt::temp!(t_2, set_string);
            rt::temp!(t_1, Maybe<Intl_ResolvedLocale>);
            Intl::ResolveLocale(
                t_1.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                <basic_string<i8>>::ctor_0(
                                    t_3.p() as *mut basic_string<i8>,
                                    c"nu".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            } as *const basic_string<i8>,
                            __size_: 1,
                        },
                        rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                    );
                    t_2.live()
                },
            );
            !Maybe::<Intl_ResolvedLocale>::To_ResolvedLocale_ptr(t_1.live(), r)
        } {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let mut status = U_ZERO_ERROR;
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_numberingSystem) {
            let nu_extension_it =
                map_string_string::find_i8_array_ref::<3>(&raw mut (*r).extensions, c"nu".as_ptr() as *const [i8; 3]);
            if __Cr_op_ne_T_T_c0603::<
                basic_string<i8>,
                basic_string<i8>,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(
                nu_extension_it,
                map_string_string::end::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(&raw mut (*r).extensions),
            ) && !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_arrow_const_f7497(
                    &raw const nu_extension_it,
                ))
                .second,
                numbering_system_str,
            ) && Intl::IsValidNumberingSystem(numbering_system_str)
            {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        rt::local!(v_5, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_5, c"nu".as_ptr());
                        *v_5
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        // 12. Let locale be r.[[Locale]].
        rt::local!(maybe_locale_str, Maybe<basic_string<i8>>);
        Intl::ToLanguageTag(maybe_locale_str, icu_locale);
        let _maybe_locale_str = rt::guard(maybe_locale_str);
        if Maybe::<basic_string<i8>>::v8_IsEmpty_const_0dcf9(maybe_locale_str) {
            return MaybeDirectHandle::<Self>::new();
        }
        // 13. Set relativeTimeFormat.[[Locale]] to locale.
        let locale_str: DirectHandle<String_> = {
            rt::temp!(t_6, basic_string<i8>);
            DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        Maybe::<basic_string<i8>>::v8_FromJust_const_731d2(t_6.p(), maybe_locale_str);
                        t_6.live()
                    }),
                    allocation_type::kYoung,
                ),
            )
        };
        // 14. Set relativeTimeFormat.[[NumberingSystem]] to r.[[nu]].
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_numberingSystem)
            && Intl::IsValidNumberingSystem(numbering_system_str)
        {
            setUnicodeKeywordValue(
                icu_locale,
                {
                    rt::local!(v_7, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_7, c"nu".as_ptr());
                    *v_7
                },
                StringPiece::new_string_ref(numbering_system_str),
                &raw mut status,
            );
        }
        // 15. Let dataLocale be r.[[DataLocale]].

        // 16. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_style_string_b38fd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<3>(&to_array_const_string_view_3(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"long".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"short".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"narrow".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<3>(&__Cr_array_b7f31::<i32, 3> {
                __elems_: [style::LONG, style::SHORT, style::NARROW],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(style::LONG),
        );
        if maybe_style.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let style_enum = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_style);
        // 17. Set relativeTimeFormat.[[Style]] to s.

        // 18. Let numeric be ? GetOption(options, "numeric", "string",
        //                                «"always", "auto"», "always").
        let maybe_numeric = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_numeric_string_fa658(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"always".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"auto".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<2>(&__Cr_array_b7f31::<i32, 2> {
                __elems_: [js_relative_time_format_numeric::ALWAYS, js_relative_time_format_numeric::AUTO],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_relative_time_format_numeric::ALWAYS),
        );
        if maybe_numeric.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let numeric_enum = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_numeric);
        // 19. Set relativeTimeFormat.[[Numeric]] to numeric.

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
                        rt::local!(v_8, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_8, c"nu".as_ptr());
                        *v_8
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
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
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
            number_format,
            toIcuStyle(style_enum),
            UDISPCTX_CAPITALIZATION_NONE,
            &raw mut status,
        );
        let _icu_formatter = rt::guard(&raw mut icu_formatter);
        if U_FAILURE(status) != 0
            || __Cr_op_eq_T_mutrtcvoid_1005_5d793::<RelativeDateTimeFormatter>(
                icu_formatter,
                std::ptr::null_mut::<rt::c_void>(),
            )
        {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let numbering_system_string: DirectHandle<String_> = {
            rt::temp!(t_9, basic_string<i8>);
            DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        Intl::GetNumberingSystem(t_9.p(), icu_locale);
                        t_9.live()
                    }),
                    allocation_type::kYoung,
                ),
            )
        };
        let managed_formatter = Managed::<RelativeDateTimeFormatter>::From_shared_ptr_RelativeDateTimeFormatter(
            isolate,
            0,
            <shared_ptr<RelativeDateTimeFormatter>>::__Cr_new_T_8c1f9(&raw mut icu_formatter),
            allocation_type::kYoung,
        );
        let relative_time_format_holder =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_flags(
            relative_time_format_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            JSRelativeTimeFormat_Flags::new(0),
        );
        Self::set_locale(
            relative_time_format_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            locale_str.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_numberingSystem(
            relative_time_format_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            numbering_system_string.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_numeric(
            relative_time_format_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            numeric_enum,
        );
        Self::set_icu_formatter(
            relative_time_format_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_formatter.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // 25. Return relativeTimeFormat.
        MaybeDirectHandle::<Self>::new_T_259::<Self>(relative_time_format_holder)
    }
}

pub unsafe fn StyleAsString(isolate: *mut Isolate, style: Style) -> DirectHandle<String_> {
    match style {
        style::LONG => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_long_string_3756f(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        style::SHORT => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_short_string_8b845(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        style::NARROW => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_narrow_string_dcee5(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSRelativeTimeFormat {
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, format_holder: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        let mut formatter = Managed::<RelativeDateTimeFormatter>::ptr::<{ kIcuRelativeDateTimeFormatterTag }>(
            Self::icu_formatter(format_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _formatter = rt::guard(&raw mut formatter);
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            Self::locale(format_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let numberingSystem = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            Self::numberingSystem(format_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
                FactoryBase::<Factory>::internal_style_string_b38fd(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(StyleAsString(
                isolate,
                fromIcuStyle(getFormatStyle(Managed_Ptr::<RelativeDateTimeFormatter>::op_arrow(&raw mut formatter))),
            )),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_numeric_string_fa658(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Self::NumericAsString(
                format_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                isolate,
            )),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_numberingSystem_string_b1c4d(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(numberingSystem),
            NONE,
        );
        result
    }

    pub unsafe fn NumericAsString(this: *const Self, isolate: *mut Isolate) -> Handle<String_> {
        match Self::numeric(this) {
            js_relative_time_format_numeric::ALWAYS => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_always_string_57900(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            js_relative_time_format_numeric::AUTO => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_auto_string_dedf1(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn UnitAsString(isolate: *mut Isolate, unit_enum: URelativeDateTimeUnit) -> DirectHandle<String_> {
    let factory = Isolate::factory(isolate);
    match unit_enum {
        UDAT_REL_UNIT_SECOND => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_second_string_a125c(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_MINUTE => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_minute_string_4bf42(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_HOUR => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_hour_string_6be09(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_DAY => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_day_string_54940(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_WEEK => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_week_string_1a312(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_MONTH => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_month_string_0cbf7(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_QUARTER => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_quarter_string_2cbfc(factory as *mut FactoryBase<Factory>),
        ),
        UDAT_REL_UNIT_YEAR => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_year_string_1c3df(factory as *mut FactoryBase<Factory>),
        ),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn GetURelativeDateTimeUnit(unit: DirectHandle<String_>, unit_enum: *mut URelativeDateTimeUnit) -> bool {
    rt::local!(unit_str, basic_string<i8>);
    String_::ToStdString(unit_str, unit.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _unit_str = rt::guard(unit_str);
    if op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"second".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"seconds".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_SECOND;
    } else if op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"minute".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"minutes".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_MINUTE;
    } else if op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"hour".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"hours".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_HOUR;
    } else if op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"day".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"days".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_DAY;
    } else if op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"week".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"weeks".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_WEEK;
    } else if op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"month".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"months".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_MONTH;
    } else if op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"quarter".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"quarters".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_QUARTER;
    } else if op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"year".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(unit_str, c"years".as_ptr())
    {
        *unit_enum = UDAT_REL_UNIT_YEAR;
    } else {
        return false;
    }
    true
}

pub unsafe fn FormatCommon<T: Copy>(
    isolate: *mut Isolate,
    format: DirectHandle<JSRelativeTimeFormat>,
    value_obj: Handle<Object>,
    unit_obj: Handle<Object>,
    func_name: *const i8,
    formatToResult: Option<
        unsafe fn(*mut Isolate, *const FormattedRelativeDateTime, usize, bool) -> MaybeDirectHandle<T>,
    >,
) -> MaybeDirectHandle<T> {
    // 3. Let value be ? ToNumber(value).
    let mut value = DirectHandle::<Object>::new();
    if !Object::ToNumber_Object_Handle(isolate, value_obj).internal_To_T_const_85_94851::<Object>(&raw mut value) {
        return MaybeDirectHandle::<T>::new_NullMaybeType(kNullMaybe);
    }
    let number = Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3());
    // 4. Let unit be ? ToString(unit).
    let mut unit = Handle::<String_>::new();
    if !Object::ToString_Object_Handle(isolate, unit_obj).internal_To_T_const_80_722a3(&raw mut unit) {
        return MaybeDirectHandle::<T>::new_NullMaybeType(kNullMaybe);
    }
    // 4. If isFinite(value) is false, then throw a RangeError exception.
    if !isfinite_f64(number) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate),
                    message_template::kNotFiniteNumber,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        func_name,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<T>::new_NullMaybeType(kNullMaybe);
    }
    let mut formatter = Managed::<RelativeDateTimeFormatter>::ptr::<{ kIcuRelativeDateTimeFormatterTag }>(
        JSRelativeTimeFormat::icu_formatter(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    );
    let _formatter = rt::guard(&raw mut formatter);
    let mut unit_enum: URelativeDateTimeUnit = 0;
    if !GetURelativeDateTimeUnit(DirectHandle::<String_>::internal_new_T_674_f08ef(unit), &raw mut unit_enum) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String__Handle_String_(
                    Isolate::factory(isolate),
                    message_template::kInvalidUnit,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        func_name,
                        allocation_type::kYoung,
                    ),
                    unit,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<T>::new_NullMaybeType(kNullMaybe);
    }
    let mut status = U_ZERO_ERROR;
    let mut formatted = rt::room!(FormattedRelativeDateTime);
    if JSRelativeTimeFormat::numeric(format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        == js_relative_time_format_numeric::ALWAYS
    {
        formatNumericToValue(
            &raw mut formatted,
            Managed_Ptr::<RelativeDateTimeFormatter>::op_arrow(&raw mut formatter),
            number,
            unit_enum,
            &raw mut status,
        );
    } else {
        formatToValue_f64(
            &raw mut formatted,
            Managed_Ptr::<RelativeDateTimeFormatter>::op_arrow(&raw mut formatter),
            number,
            unit_enum,
            &raw mut status,
        );
    }
    let _formatted = rt::guard(&raw mut formatted);
    if U_FAILURE(status) != 0 {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<T>::new_NullMaybeType(kNullMaybe);
    }
    rt::known(formatToResult)(
        isolate,
        &raw const formatted,
        rt::same_bytes(UnitAsString(isolate, unit_enum)),
        IsNaN(value.internal_op_deref_const_1a7e3()),
    )
}

pub unsafe fn FormatToString(
    isolate: *mut Isolate,
    formatted: *const FormattedRelativeDateTime,
    unit: DirectHandle<String_>,
    is_nan: bool,
) -> MaybeDirectHandle<String_> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((**(formatted as *const *const FormattedRelativeDateTime_vtable)).toString)(result, formatted, &raw mut status);
    let _result = rt::guard(result);
    if U_FAILURE(status) != 0 {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Intl::ToString(isolate, result))
}

pub unsafe fn FormatToString_plain(
    p0: *mut Isolate,
    p1: *const FormattedRelativeDateTime,
    p2: usize,
    p3: bool,
) -> MaybeDirectHandle<String_> {
    FormatToString(p0, p1, rt::same_bytes(p2), p3)
}

pub unsafe fn AddLiteral(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    string: *const UnicodeString,
    index: i32,
    start: i32,
    limit: i32,
) -> Maybe<bool> {
    let mut substring = DirectHandle::<String_>::new();
    if !Intl::ToString_i32(isolate, string, start, limit).internal_To_T_const_289_0bbc7(&raw mut substring) {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    Intl::AddElement(
        isolate,
        array,
        index as u32,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_literal_string_b2953(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        substring,
    );
    v8_Just_T_148_b0ff5::<bool>(true)
}

pub unsafe fn AddUnit(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    string: *const UnicodeString,
    index: i32,
    part: *const NumberFormatSpan,
    unit: DirectHandle<String_>,
    is_nan: bool,
) -> Maybe<bool> {
    let mut substring = DirectHandle::<String_>::new();
    if !Intl::ToString_i32(isolate, string, (*part).begin_pos, (*part).end_pos)
        .internal_To_T_const_289_0bbc7(&raw mut substring)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    Intl::AddElement_DirectHandle_String_(
        isolate,
        array,
        index as u32,
        Intl::NumberFieldToType(isolate, part, string, is_nan),
        substring,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_unit_string_039e9(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        unit,
    );
    v8_Just_T_148_b0ff5::<bool>(true)
}

pub unsafe fn FormatToJSArray(
    isolate: *mut Isolate,
    formatted: *const FormattedRelativeDateTime,
    unit: DirectHandle<String_>,
    is_nan: bool,
) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::local!(string, UnicodeString);
    ((**(formatted as *const *const FormattedRelativeDateTime_vtable)).toString)(string, formatted, &raw mut status);
    let _string = rt::guard(string);
    let factory = Isolate::factory(isolate);
    let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray(
        factory,
        0,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    rt::local!(cfpos, ConstrainedFieldPosition);
    icu_78_ctor_c9fb0(cfpos);
    let _cfpos = rt::guard(cfpos);
    constrainCategory(cfpos, UFIELD_CATEGORY_NUMBER as i32);
    let mut index: i32 = 0;
    let mut previous_end: i32 = 0;
    let mut groups = vector_pair_i32_i32::new();
    let _groups = rt::guard(&raw mut groups);
    while ((**(formatted as *const *const FormattedRelativeDateTime_vtable)).nextPosition)(
        formatted,
        cfpos,
        &raw mut status,
    ) != 0
        && U_SUCCESS(status) != 0
    {
        let category = ConstrainedFieldPosition::getCategory(cfpos);
        let field = ConstrainedFieldPosition::getField(cfpos);
        let mut start = ConstrainedFieldPosition::getStart(cfpos);
        let limit = ConstrainedFieldPosition::getLimit(cfpos);
        if category == UFIELD_CATEGORY_NUMBER as i32 {
            if field == UNUM_GROUPING_SEPARATOR_FIELD as i32 {
                vector_pair_i32_i32::__Cr_push_back_T_780bf(
                    &raw mut groups,
                    pair::<i32, i32>::__Cr_new_T_T_155_a811d(start, limit),
                );
                continue;
            }
            if start > previous_end {
                let mut maybe_added = AddLiteral(isolate, array, string, index, previous_end, start);
                index = index.wrapping_add(1);
                if maybe_added.v8_IsEmpty_const_ccf13() {
                    return MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(DirectHandle::<JSArray>::new());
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
                        if maybe_added.v8_IsEmpty_const_ccf13() {
                            return MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(DirectHandle::<JSArray>::new());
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
                        if maybe_added.v8_IsEmpty_const_ccf13() {
                            return MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(DirectHandle::<JSArray>::new());
                        }
                        start = start_limit.second;
                    }
                }
            }
            let mut maybe_added =
                AddUnit(isolate, array, string, index, &NumberFormatSpan::new(field, start, limit), unit, is_nan);
            index = index.wrapping_add(1);
            if maybe_added.v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(DirectHandle::<JSArray>::new());
            }
            previous_end = limit;
        }
    }
    if U_FAILURE(status) != 0 {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    if UnicodeString::length(string) > previous_end {
        let mut maybe_added = AddLiteral(isolate, array, string, index, previous_end, UnicodeString::length(string));
        if maybe_added.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(DirectHandle::<JSArray>::new());
        }
    }
    JSObject::ValidateElements(
        isolate,
        <internal_Tagged_c3d49<JSObject>>::internal_new_T_768_2b277::<JSArray>(array.internal_op_deref_const_6bcd5()),
    );
    MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(array)
}

pub unsafe fn FormatToJSArray_plain(
    p0: *mut Isolate,
    p1: *const FormattedRelativeDateTime,
    p2: usize,
    p3: bool,
) -> MaybeDirectHandle<JSArray> {
    FormatToJSArray(p0, p1, rt::same_bytes(p2), p3)
}

impl JSRelativeTimeFormat {
    /// https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.prototype.format
    pub unsafe fn Format(
        isolate: *mut Isolate,
        value_obj: Handle<Object>,
        unit_obj: Handle<Object>,
        format: DirectHandle<Self>,
    ) -> MaybeDirectHandle<String_> {
        FormatCommon::<String_>(
            isolate,
            format,
            value_obj,
            unit_obj,
            c"Intl.RelativeTimeFormat.prototype.format".as_ptr(),
            Some(FormatToString_plain),
        )
    }

    /// https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.prototype.formatToParts
    pub unsafe fn FormatToParts(
        isolate: *mut Isolate,
        value_obj: Handle<Object>,
        unit_obj: Handle<Object>,
        format: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSArray> {
        FormatCommon::<JSArray>(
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
    pub locale_: TaggedMember<String_>,
    pub numberingSystem_: TaggedMember<String_>,
    pub icu_formatter_: TaggedMember<Foreign>,
    pub flags_: SmiBitFieldMember<JSRelativeTimeFormat_Flags>,
}

/// Numeric: identifying whether numerical descriptions are always used, or
/// used only when no more specific version is available (e.g., "1 day ago" vs
/// "yesterday").
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-relativetimeformat-instances
pub type JSRelativeTimeFormat_Numeric = i32;
pub mod js_relative_time_format_numeric {
    /// numerical descriptions are always used ("1 day ago")
    pub const ALWAYS: i32 = 0;
    /// numerical descriptions are used only when no more specific
    /// version is available ("yesterday")
    pub const AUTO: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRelativeTimeFormat_Flags {
    pub base: BitFieldGroup<JSRelativeTimeFormat_Flags, u32>,
}

impl JSRelativeTimeFormat_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn numeric(self) -> JSRelativeTimeFormat_Numeric {
        self.base.internal_get_const_64_83e79::<0, 1, { BitField_DisposableStackState_0_1::base_kMask_f47a7 }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_numeric(self, value: JSRelativeTimeFormat_Numeric) -> Self {
        self.base.with_BitField_Numeric_0_1(value)
    }
}

impl JSRelativeTimeFormat {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
