// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-duration-format-inl.h, src/objects/js-duration-format.cc, src/objects/js-duration-format.h

use crate::imports::{
    constrainCategory, createInstanceByName, createInstance_UListFormatterType, ctor_FormattedNumber_ref,
    ctor_Locale_ref_UErrorCode_ref, ctor_MeasureUnit_ref, ctor_u16, formatDecimal, formatDouble, formatInt,
    formatStringsToValue, getDay, getHour, getMicrosecond, getMillisecond, getMinute, getMonth, getNanosecond,
    getSecond, getTimeSeparatorString, getWeek, getYear, grouping, icu_78_clone_const_19204,
    icu_78_ctor_Locale_ref_4c688, icu_78_ctor_c9fb0, icu_78_ctor_i8_ptr_0e3bd, minMaxFraction,
    number_adoptSymbols_NumberingSystem_ptr_const_25906, number_ctor_LocalizedNumberFormatter_ref_e0363,
    number_dtor_26296, number_grouping_UNumberGroupingStrategy_const_a1359,
    number_integerWidth_IntegerWidth_ref_const_6e617, number_locale_Locale_ref_e3f7c,
    number_precision_Precision_ref_const_bb2c0, number_roundingMode_UNumberFormatRoundingMode_daca7,
    number_roundingMode_UNumberFormatRoundingMode_edb64, number_sign_UNumberSignDisplay_const_3d2f1,
    number_unit_MeasureUnit_ref_const_7974c, op_assign_LocalizedNumberFormatter_ref, scale_const,
    setUnicodeKeywordValue, toSkeleton, unitWidth, zeroFillTo,
};
use crate::include::v8_internal::KB;
use crate::include::v8_maybe::{
    Just_DurationUnitOptions, Just_ShouldThrow_148, Maybe_Display, Maybe_DurationRecord, Maybe_DurationUnitOptions,
    Maybe_FieldStyle, Maybe_MatcherOption, Maybe_ResolvedLocale, Maybe_bool, Maybe_i32, Maybe_string,
    Maybe_vector_string, kNullMaybe, v8_Maybe_Style_0ac02,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::operations::less_string;
use crate::lib::__math::exponential_functions::pow_rtf80_i32_0;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{make_shared_4656, shared_ptr_Locale};
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::map::{__map_iterator_5ad6, map_string_string};
use crate::lib::set::set_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_FAILURE, U_SUCCESS, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::dtfmtsym::DateFormatSymbols;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::{FormattedNumber, FormattedNumber_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{
    ConstrainedFieldPosition, FormattedValue, FormattedValue_vtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::FormattedList;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::{
    FractionPrecision, IntegerWidth, LocalizedNumberFormatter, NumberFormatterSettings_LocalizedNumberFormatter,
    NumberFormatterSettings_UnlocalizedNumberFormatter, Scale, UnlocalizedNumberFormatter,
};
use crate::lib::third_party::icu::source::i18n::unicode::uformattedvalue::UFIELD_CATEGORY_LIST;
use crate::lib::third_party::icu::source::i18n::unicode::ulistformatter::{
    ULISTFMT_ELEMENT_FIELD, ULISTFMT_TYPE_UNITS, ULISTFMT_WIDTH_NARROW, ULISTFMT_WIDTH_SHORT, ULISTFMT_WIDTH_WIDE,
    UListFormatterType, UListFormatterWidth,
};
use crate::lib::third_party::icu::source::i18n::unicode::unumberformatter::{
    UNUM_SIGN_NEVER, UNUM_UNIT_WIDTH_FULL_NAME, UNUM_UNIT_WIDTH_NARROW, UNUM_UNIT_WIDTH_SHORT, UNumberUnitWidth,
};
use crate::lib::third_party::icu::source::i18n::unicode::unumberoptions::{
    UNUM_GROUPING_OFF, UNUM_ROUND_DOWN, UNUM_ROUND_HALFUP,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_ListFormatter;
use crate::src::copies::lib::__optional::optional::{__Cr_optional_Style_37603, optional_Display, optional_FieldStyle};
use crate::src::copies::lib::__vector::vector::{vector_Part, vector_UnicodeString, vector_vector_Part};
use crate::src::copies::lib::array::{
    __Cr_array_Style_4_beb81, array_Display_2, array_string_view_3, array_string_view_4, array_string_view_5,
    to_array_const_string_view_2, to_array_const_string_view_4,
};
use crate::src::copies::lib::initializer_list::initializer_list_FieldStyle;
use crate::src::copies::lib::map::op_ne___map_iterator_5ad6_ref;
use crate::src::copies::lib::span::{
    __Cr_span_const_Style_714cc, span_const_Display, span_const_FieldStyle, span_const_string_view,
};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSArray, DirectHandle_JSDurationFormat, DirectHandle_JSFunction, DirectHandle_JSObject,
    DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, DirectHandle_String_,
    direct_handle_Smi,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSArray, MaybeDirectHandle_JSDurationFormat, MaybeDirectHandle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bit_field_group::{BitFieldGroup_DisplayFlags_u32, BitFieldGroup_StyleFlags_u32};
use crate::src::objects::casting::{Cast_0b44, Cast_JSDurationFormat_JSObject_Handle, Cast_Managed_Locale_Foreign_Tagged};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::intl_objects::{Intl, Intl_MatcherOption, Intl_ResolvedLocale};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_temporal_helpers::DurationRecord;
use crate::src::objects::js_temporal_objects::ToTemporalDurationAsRecord;
use crate::src::objects::managed::{
    Managed_Locale, Managed_Locale_Ptr, Managed_LocalizedNumberFormatter, Managed_LocalizedNumberFormatter_Ptr,
};
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{
    GetNumberOption, GetOptionsObject, GetStringOption_Display, GetStringOption_FieldStyle,
    internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_b9a95,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_Foreign, Tagged_JSObject, Tagged_Managed_Locale, Tagged_Managed_LocalizedNumberFormatter, Tagged_Object,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember_DisplayFlags, SmiBitFieldMember_StyleFlags, TaggedMember_Foreign,
};
use crate::third_party::libc__::src::src::string::to_string_isize;

impl JSDurationFormat {
    #[inline]
    pub unsafe fn style_flags(this: *const Self) -> JSDurationFormat_StyleFlags { (*this).style_flags_.load() }

    #[inline]
    pub unsafe fn set_style_flags(this: *mut Self, value: JSDurationFormat_StyleFlags) {
        SmiBitFieldMember_StyleFlags::store(&raw mut (*this).style_flags_, value);
    }

    #[inline]
    pub unsafe fn display_flags(this: *const Self) -> JSDurationFormat_DisplayFlags { (*this).display_flags_.load() }

    #[inline]
    pub unsafe fn set_display_flags(this: *mut Self, value: JSDurationFormat_DisplayFlags) {
        SmiBitFieldMember_DisplayFlags::store(&raw mut (*this).display_flags_, value);
    }

    #[inline]
    pub unsafe fn icu_locale(this: *const Self) -> Tagged_Managed_Locale {
        Cast_Managed_Locale_Foreign_Tagged((*this).icu_locale_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_locale(this: *mut Self, value: Tagged_Managed_Locale, mode: WriteBarrierMode) {
        TaggedMember_Foreign::store(
            &raw mut (*this).icu_locale_,
            &raw mut (*this).base.base.base,
            Tagged_Foreign::new_Managed_Locale(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_years_display(this: *mut Self, value: JSDurationFormat_Display) {
        Self::set_display_flags(this, Self::display_flags(this).with_years_display(value));
    }

    #[inline]
    pub unsafe fn years_display(this: *const Self) -> JSDurationFormat_Display {
        Self::display_flags(this).years_display()
    }

    #[inline]
    pub unsafe fn months_display(this: *const Self) -> JSDurationFormat_Display {
        Self::display_flags(this).months_display()
    }

    #[inline]
    pub unsafe fn set_months_display(this: *mut Self, value: JSDurationFormat_Display) {
        Self::set_display_flags(this, Self::display_flags(this).with_months_display(value));
    }

    #[inline]
    pub unsafe fn set_weeks_display(this: *mut Self, value: JSDurationFormat_Display) {
        Self::set_display_flags(this, Self::display_flags(this).with_weeks_display(value));
    }

    #[inline]
    pub unsafe fn weeks_display(this: *const Self) -> JSDurationFormat_Display {
        Self::display_flags(this).weeks_display()
    }

    #[inline]
    pub unsafe fn days_display(this: *const Self) -> JSDurationFormat_Display {
        Self::display_flags(this).days_display()
    }

    #[inline]
    pub unsafe fn set_days_display(this: *mut Self, value: JSDurationFormat_Display) {
        Self::set_display_flags(this, Self::display_flags(this).with_days_display(value));
    }

    #[inline]
    pub unsafe fn hours_display(this: *const Self) -> JSDurationFormat_Display {
        Self::display_flags(this).hours_display()
    }

    #[inline]
    pub unsafe fn set_hours_display(this: *mut Self, value: JSDurationFormat_Display) {
        Self::set_display_flags(this, Self::display_flags(this).with_hours_display(value));
    }

    #[inline]
    pub unsafe fn minutes_display(this: *const Self) -> JSDurationFormat_Display {
        Self::display_flags(this).minutes_display()
    }

    #[inline]
    pub unsafe fn set_minutes_display(this: *mut Self, value: JSDurationFormat_Display) {
        Self::set_display_flags(this, Self::display_flags(this).with_minutes_display(value));
    }

    #[inline]
    pub unsafe fn seconds_display(this: *const Self) -> JSDurationFormat_Display {
        Self::display_flags(this).seconds_display()
    }

    #[inline]
    pub unsafe fn set_seconds_display(this: *mut Self, value: JSDurationFormat_Display) {
        Self::set_display_flags(this, Self::display_flags(this).with_seconds_display(value));
    }

    #[inline]
    pub unsafe fn milliseconds_display(this: *const Self) -> JSDurationFormat_Display {
        Self::display_flags(this).milliseconds_display()
    }

    #[inline]
    pub unsafe fn set_milliseconds_display(this: *mut Self, value: JSDurationFormat_Display) {
        Self::set_display_flags(this, Self::display_flags(this).with_milliseconds_display(value));
    }

    #[inline]
    pub unsafe fn microseconds_display(this: *const Self) -> JSDurationFormat_Display {
        Self::display_flags(this).microseconds_display()
    }

    #[inline]
    pub unsafe fn set_microseconds_display(this: *mut Self, value: JSDurationFormat_Display) {
        Self::set_display_flags(this, Self::display_flags(this).with_microseconds_display(value));
    }

    #[inline]
    pub unsafe fn nanoseconds_display(this: *const Self) -> JSDurationFormat_Display {
        Self::display_flags(this).nanoseconds_display()
    }

    #[inline]
    pub unsafe fn set_nanoseconds_display(this: *mut Self, value: JSDurationFormat_Display) {
        Self::set_display_flags(this, Self::display_flags(this).with_nanoseconds_display(value));
    }

    #[inline]
    pub unsafe fn set_style(this: *mut Self, value: JSDurationFormat_Style) {
        Self::set_style_flags(this, Self::style_flags(this).with_style(value));
    }

    #[inline]
    pub unsafe fn style(this: *const Self) -> JSDurationFormat_Style { Self::style_flags(this).style() }

    #[inline]
    pub unsafe fn separator(this: *const Self) -> JSDurationFormat_Separator { Self::style_flags(this).separator() }

    #[inline]
    pub unsafe fn set_separator(this: *mut Self, value: JSDurationFormat_Separator) {
        Self::set_style_flags(this, Self::style_flags(this).with_separator(value));
    }

    #[inline]
    pub unsafe fn set_years_style(this: *mut Self, value: JSDurationFormat_FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_years_style(value));
    }

    #[inline]
    pub unsafe fn years_style(this: *const Self) -> JSDurationFormat_FieldStyle {
        Self::style_flags(this).years_style()
    }

    #[inline]
    pub unsafe fn months_style(this: *const Self) -> JSDurationFormat_FieldStyle {
        Self::style_flags(this).months_style()
    }

    #[inline]
    pub unsafe fn set_months_style(this: *mut Self, value: JSDurationFormat_FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_months_style(value));
    }

    #[inline]
    pub unsafe fn set_weeks_style(this: *mut Self, value: JSDurationFormat_FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_weeks_style(value));
    }

    #[inline]
    pub unsafe fn weeks_style(this: *const Self) -> JSDurationFormat_FieldStyle {
        Self::style_flags(this).weeks_style()
    }

    #[inline]
    pub unsafe fn days_style(this: *const Self) -> JSDurationFormat_FieldStyle { Self::style_flags(this).days_style() }

    #[inline]
    pub unsafe fn set_days_style(this: *mut Self, value: JSDurationFormat_FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_days_style(value));
    }

    #[inline]
    pub unsafe fn hours_style(this: *const Self) -> JSDurationFormat_FieldStyle {
        Self::style_flags(this).hours_style()
    }

    #[inline]
    pub unsafe fn set_hours_style(this: *mut Self, value: JSDurationFormat_FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_hours_style(value));
    }

    #[inline]
    pub unsafe fn minutes_style(this: *const Self) -> JSDurationFormat_FieldStyle {
        Self::style_flags(this).minutes_style()
    }

    #[inline]
    pub unsafe fn set_minutes_style(this: *mut Self, value: JSDurationFormat_FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_minutes_style(value));
    }

    #[inline]
    pub unsafe fn seconds_style(this: *const Self) -> JSDurationFormat_FieldStyle {
        Self::style_flags(this).seconds_style()
    }

    #[inline]
    pub unsafe fn set_seconds_style(this: *mut Self, value: JSDurationFormat_FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_seconds_style(value));
    }

    #[inline]
    pub unsafe fn milliseconds_style(this: *const Self) -> JSDurationFormat_FieldStyle {
        Self::style_flags(this).milliseconds_style()
    }

    #[inline]
    pub unsafe fn set_milliseconds_style(this: *mut Self, value: JSDurationFormat_FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_milliseconds_style(value));
    }

    #[inline]
    pub unsafe fn microseconds_style(this: *const Self) -> JSDurationFormat_FieldStyle {
        Self::style_flags(this).microseconds_style()
    }

    #[inline]
    pub unsafe fn set_microseconds_style(this: *mut Self, value: JSDurationFormat_FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_microseconds_style(value));
    }

    #[inline]
    pub unsafe fn nanoseconds_style(this: *const Self) -> JSDurationFormat_FieldStyle {
        Self::style_flags(this).nanoseconds_style()
    }

    #[inline]
    pub unsafe fn set_nanoseconds_style(this: *mut Self, value: JSDurationFormat_FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_nanoseconds_style(value));
    }

    #[inline]
    pub unsafe fn set_fractional_digits(this: *mut Self, digits: i32) {
        Self::set_display_flags(this, Self::display_flags(this).with_fractional_digits(digits));
    }

    #[inline]
    pub unsafe fn fractional_digits(this: *const Self) -> i32 {
        let v: i32 = Self::display_flags(this).fractional_digits();
        v
    }

    #[inline]
    pub unsafe fn icu_number_formatter(this: *const Self) -> Tagged_Managed_LocalizedNumberFormatter {
        Cast_0b44((*this).icu_number_formatter_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_number_formatter(
        this: *mut Self,
        value: Tagged_Managed_LocalizedNumberFormatter,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Foreign::store(
            &raw mut (*this).icu_number_formatter_,
            &raw mut (*this).base.base.base,
            Tagged_Foreign::new_Managed_LocalizedNumberFormatter(value),
            mode,
        );
    }
}

pub type Unit = i32;
pub mod unit {
    pub const kYears: i32 = 0;
    pub const kMonths: i32 = 1;
    pub const kWeeks: i32 = 2;
    pub const kDays: i32 = 3;
    pub const kHours: i32 = 4;
    pub const kMinutes: i32 = 5;
    pub const kSeconds: i32 = 6;
    pub const kMilliseconds: i32 = 7;
    pub const kMicroseconds: i32 = 8;
    pub const kNanoseconds: i32 = 9;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DurationUnitOptions {
    pub style: JSDurationFormat_FieldStyle,
    pub display: JSDurationFormat_Display,
}

pub static kLongShortNarrowStrings: rt::Const<array_string_view_3> = rt::Const::new(array_string_view_3 {
    __elems_: [
        string_view { __data_: c"long".as_ptr(), __size_: 4 },
        string_view { __data_: c"short".as_ptr(), __size_: 5 },
        string_view { __data_: c"narrow".as_ptr(), __size_: 6 },
    ],
});

pub static kLongShortNarrowNumericStrings: rt::Const<array_string_view_4> = rt::Const::new(array_string_view_4 {
    __elems_: [
        string_view { __data_: c"long".as_ptr(), __size_: 4 },
        string_view { __data_: c"short".as_ptr(), __size_: 5 },
        string_view { __data_: c"narrow".as_ptr(), __size_: 6 },
        string_view { __data_: c"numeric".as_ptr(), __size_: 7 },
    ],
});

pub static kLongShortNarrowNumeric2DigitStrings: rt::Const<array_string_view_5> = rt::Const::new(array_string_view_5 {
    __elems_: [
        string_view { __data_: c"long".as_ptr(), __size_: 4 },
        string_view { __data_: c"short".as_ptr(), __size_: 5 },
        string_view { __data_: c"narrow".as_ptr(), __size_: 6 },
        string_view { __data_: c"numeric".as_ptr(), __size_: 7 },
        string_view { __data_: c"2-digit".as_ptr(), __size_: 7 },
    ],
});

pub static kLongShortNarrowEnums: rt::Const<initializer_list_FieldStyle> =
    rt::Const::new(initializer_list_FieldStyle {
        __begin_: kLongShortNarrowEnums_value.p() as *const JSDurationFormat_FieldStyle,
        __size_: 3,
    });

pub static kLongShortNarrowEnums_value: rt::Const<[JSDurationFormat_FieldStyle; 3]> =
    rt::Const::new([js_duration_format_field_style::kLong, js_duration_format_field_style::kShort, 2]);

pub static kLongShortNarrowNumericEnums: rt::Const<initializer_list_FieldStyle> =
    rt::Const::new(initializer_list_FieldStyle {
        __begin_: kLongShortNarrowNumericEnums_value.p() as *const JSDurationFormat_FieldStyle,
        __size_: 4,
    });

pub static kLongShortNarrowNumericEnums_value: rt::Const<[JSDurationFormat_FieldStyle; 4]> = rt::Const::new([
    js_duration_format_field_style::kLong,
    js_duration_format_field_style::kShort,
    2,
    js_duration_format_field_style::kNumeric,
]);

pub static kLongShortNarrowNumeric2DigitEnums: rt::Const<initializer_list_FieldStyle> =
    rt::Const::new(initializer_list_FieldStyle {
        __begin_: kLongShortNarrowNumeric2DigitEnums_value.p() as *const JSDurationFormat_FieldStyle,
        __size_: 5,
    });

pub static kLongShortNarrowNumeric2DigitEnums_value: rt::Const<[JSDurationFormat_FieldStyle; 5]> = rt::Const::new([
    js_duration_format_field_style::kLong,
    js_duration_format_field_style::kShort,
    2,
    js_duration_format_field_style::kNumeric,
    4,
]);

pub unsafe fn GetDurationUnitOptions(
    isolate: *mut Isolate,
    unit: Unit,
    unit_string: DirectHandle_String_,
    display_field: DirectHandle_String_,
    options: DirectHandle_JSReceiver,
    base_style: JSDurationFormat_Style,
    value_strings: span_const_string_view,
    value_enums: span_const_FieldStyle,
    digital_base: JSDurationFormat_FieldStyle,
    prev_style: JSDurationFormat_FieldStyle,
) -> Maybe_DurationUnitOptions {
    let method_name: *const i8 = c"Intl.DurationFormat".as_ptr();
    let mut style: JSDurationFormat_FieldStyle = 0;
    if !Maybe_FieldStyle::To(
        &GetStringOption_FieldStyle(
            isolate,
            options,
            unit_string,
            method_name,
            value_strings,
            value_enums,
            optional_FieldStyle::new_FieldStyle_0(js_duration_format_field_style::kUndefined),
        ),
        &raw mut style,
    ) {
        return Maybe_DurationUnitOptions::new(kNullMaybe);
    }
    // 2. Let displayDefault be "always".
    let mut display_default: JSDurationFormat_Display = js_duration_format_display::kAlways;
    // 3. If style is undefined, then
    if style == js_duration_format_field_style::kUndefined {
        // a. If baseStyle is "digital", then
        if base_style == js_duration_format_style::kDigital {
            // i. If unit is not one of "hours", "minutes", or "seconds", then
            if unit != unit::kHours && unit != unit::kMinutes && unit != unit::kSeconds {
                // a. Set displayDefault to "auto".
                display_default = js_duration_format_display::kAuto;
            }
            // ii. Set style to digitalBase.
            style = digital_base;
        } else {
            // i. if prevStyle is "fractional", "numeric", or "2-digit", then
            if prev_style == js_duration_format_field_style::kFractional
                || prev_style == js_duration_format_field_style::kNumeric
                || prev_style == js_duration_format_field_style::k2Digit
            {
                // 1. If unit is not one of "minutes" or "seconds", then
                if unit != unit::kMinutes && unit != unit::kSeconds {
                    // a. Set displayDefault to "auto".
                    display_default = js_duration_format_display::kAuto;
                }
                // 2. Set style to "numeric".
                style = js_duration_format_field_style::kNumeric;
            } else {
                // 1. Set displayDefault to "auto".
                display_default = js_duration_format_display::kAuto;
                // 2. Set style to baseStyle.
                match base_style {
                    js_duration_format_style::kLong => {
                        style = js_duration_format_field_style::kLong;
                    }
                    js_duration_format_style::kShort => {
                        style = js_duration_format_field_style::kShort;
                    }
                    js_duration_format_style::kNarrow => {
                        style = js_duration_format_field_style::kNarrow;
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
        }
    }
    // 4. If style is "numeric", then
    if style == js_duration_format_field_style::kNumeric {
        // a. If unit is one of "milliseconds", "microseconds", or "nanoseconds",
        // then
        if unit == unit::kMilliseconds || unit == unit::kMicroseconds || unit == unit::kNanoseconds {
            // i. Set style to "fractional".
            style = js_duration_format_field_style::kFractional;
            // ii. Set displayDefault to "auto".
            display_default = js_duration_format_display::kAuto;
        }
    }
    // 5. Let displayField be the string-concatenation of unit and "Display".
    // 6. Let display be ? GetOption(options, displayField, "string", « "auto",
    // "always" », displayDefault).
    let mut display: JSDurationFormat_Display = 0;
    if !Maybe_Display::To(
        &GetStringOption_Display(
            isolate,
            options,
            display_field,
            method_name,
            span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
                string_view { __data_: c"auto".as_ptr(), __size_: 4 },
                string_view { __data_: c"always".as_ptr(), __size_: 6 },
            ])),
            span_const_Display::new_Display_2(&array_Display_2 {
                __elems_: [js_duration_format_display::kAuto, js_duration_format_display::kAlways],
            }),
            optional_Display::new_Display_ref_0(display_default),
        ),
        &raw mut display,
    ) {
        return Maybe_DurationUnitOptions::new(kNullMaybe);
    }
    // 7. If display is "always" and style is "fractional", then
    if display == js_duration_format_display::kAlways && style == js_duration_format_field_style::kFractional {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_92a8(
                    Isolate::factory(isolate__),
                    message_template::kInvalid,
                    FactoryBase_Factory::object_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                    options,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_DurationUnitOptions::new(kNullMaybe);
    }
    // 8. If prevStyle is "fractional", then
    if prev_style == js_duration_format_field_style::kFractional {
        // a. If style is not "fractional", then
        if style != js_duration_format_field_style::kFractional {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_92a8(
                        Isolate::factory(isolate___2),
                        message_template::kInvalid,
                        FactoryBase_Factory::object_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                        options,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe_DurationUnitOptions::new(kNullMaybe);
        }
    }
    // 7. If prevStyle is "numeric" or "2-digit", then
    if prev_style == js_duration_format_field_style::kNumeric || prev_style == js_duration_format_field_style::k2Digit {
        // a. If style is not "fractional", "numeric" or "2-digit", then
        if style != js_duration_format_field_style::kFractional
            && style != js_duration_format_field_style::kNumeric
            && style != js_duration_format_field_style::k2Digit
        {
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_92a8(
                        Isolate::factory(isolate___3),
                        message_template::kInvalid,
                        FactoryBase_Factory::object_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                        options,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe_DurationUnitOptions::new(kNullMaybe);
        }
        // b. If unit is "minutes" or "seconds", then
        if unit == unit::kMinutes || unit == unit::kSeconds {
            // i. Set style to "2-digit".
            style = js_duration_format_field_style::k2Digit;
        }
    }
    // 8. Return the Record { [[Style]]: style, [[Display]]: display }.
    Just_DurationUnitOptions(DurationUnitOptions { style, display })
}

pub unsafe fn GetSeparator(l: *const Locale) -> JSDurationFormat_Separator {
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(sym, DateFormatSymbols);
    ctor_Locale_ref_UErrorCode_ref(sym, l, &raw mut status);
    let _sym = rt::guard(sym);
    if U_FAILURE(status) != 0 {
        return js_duration_format_separator::kColon;
    }
    rt::large!(sep, UnicodeString);
    UnicodeString::ctor(sep);
    let _sep = rt::guard(sep);
    getTimeSeparatorString(sym, sep);
    if UnicodeString::length(sep) != 1 {
        return js_duration_format_separator::kColon;
    }
    match UnicodeString::charAt(sep, 0) {
        46 /* '.' */ => js_duration_format_separator::kFullStop,
        65306 => js_duration_format_separator::kFullwidthColon,
        1643 => js_duration_format_separator::kArabicDecimalSeparator,
        _ => js_duration_format_separator::kColon,
    }
}

impl JSDurationFormat {
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        locales: DirectHandle_Object,
        input_options: DirectHandle_Object,
        method_name: *const i8,
    ) -> MaybeDirectHandle_JSDurationFormat {
        let stack_check = StackLimitCheck::new(isolate);
        if StackLimitCheck::JsHasOverflowed(&raw const stack_check, (16 * KB) as usize) {
            Isolate::StackOverflow(isolate);
            return MaybeDirectHandle_JSDurationFormat::new();
        }
        let factory = Isolate::factory(isolate);
        // 3. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        let mut requested_locales = vector_string::__Cr_new_5aa64();
        let _requested_locales = rt::guard(&raw mut requested_locales);
        if {
            rt::temp!(t_1, Maybe_vector_string);
            Intl::CanonicalizeLocaleList(t_1.p(), isolate, locales, false);
            !Maybe_vector_string::To(t_1.live(), &raw mut requested_locales)
        } {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let options be ? GetOptionsObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !GetOptionsObject(isolate, input_options, method_name).To_JSReceiver(&raw mut options) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        let mut matcher: Intl_MatcherOption = 0;
        if !Maybe_MatcherOption::To(&Intl::GetLocaleMatcher(isolate, options, method_name), &raw mut matcher) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        // 6. Let numberingSystem be ? GetOption(options, "numberingSystem", "string",
        // undefined, undefined).
        //
        // 7. If numberingSystem is not undefined, then
        //
        // a. If numberingSystem does not match the Unicode Locale Identifier type
        // nonterminal, throw a RangeError exception.
        // Note: The matching test and throw in Step 7-a is throw inside
        // Intl::GetNumberingSystem.
        let mut numbering_system_str = rt::room!(string);
        string::ctor(&raw mut numbering_system_str);
        let _numbering_system_str = rt::guard(&raw mut numbering_system_str);
        let mut get = false;
        if !Maybe_bool::To(
            &Intl::GetNumberingSystem_Isolate_ptr(isolate, options, method_name, &raw mut numbering_system_str),
            &raw mut get,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let opt be the Record { [[localeMatcher]]: matcher, [[nu]]:
        // numberingSystem }.
        // 9. Let r be ResolveLocale(%DurationFormat%.[[AvailableLocales]],
        // requestedLocales, opt, %DurationFormat%.[[RelevantExtensionKeys]],
        // %DurationFormat%.[[LocaleData]]).
        rt::large!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_4, [string; 1]);
            rt::temp!(t_3, set_string);
            rt::large_temp!(t_2, Maybe_ResolvedLocale);
            Intl::ResolveLocale(
                t_2.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                        t_3.p(),
                        initializer_list_string {
                            __begin_: {
                                let a_5 = t_4.p() as *mut string;
                                string::ctor_0(a_5, c"nu".as_ptr(), rt::zeroed!(allocator_i8));
                                t_4.live()
                            } as *const string,
                            __size_: 1,
                        },
                        rt::zeroed!(less_string),
                    );
                    t_3.live()
                },
            );
            !Maybe_ResolvedLocale::To(t_2.live(), r)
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
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        // 10. Let locale be r.[[locale]].
        rt::large!(r_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(r_locale, &raw const (*r).icu_locale);
        let _r_locale = rt::guard(r_locale);
        let mut status: UErrorCode = U_ZERO_ERROR;
        // 11. Set durationFormat.[[Locale]] to locale.
        // 12. Set durationFormat.[[NumberingSystem]] to r.[[nu]].
        if get {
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
                    r_locale,
                    {
                        let mut v_6 = rt::room!(StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_6, c"nu".as_ptr());
                        v_6
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, r_locale);
        let _icu_locale = rt::guard(icu_locale);
        if get && Intl::IsValidNumberingSystem(&raw const numbering_system_str) {
            setUnicodeKeywordValue(
                r_locale,
                {
                    let mut v_7 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_7, c"nu".as_ptr());
                    v_7
                },
                StringPiece::new_string_ref(&raw const numbering_system_str),
                &raw mut status,
            );
        }
        let mut numbering_system = rt::room!(string);
        Intl::GetNumberingSystem(&raw mut numbering_system, r_locale);
        let _numbering_system = rt::guard(&raw mut numbering_system);
        let separator = GetSeparator(r_locale);
        // 13. Let style be ? GetOption(options, "style", "string", « "long", "short",
        // "narrow", "digital" », "long").
        let mut style: JSDurationFormat_Style = 0;
        if !v8_Maybe_Style_0ac02::To(
            &internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_b9a95(
                isolate,
                options,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::style_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                method_name,
                span_const_string_view::new_string_view_4(&to_array_const_string_view_4(&[
                    string_view { __data_: c"long".as_ptr(), __size_: 4 },
                    string_view { __data_: c"short".as_ptr(), __size_: 5 },
                    string_view { __data_: c"narrow".as_ptr(), __size_: 6 },
                    string_view { __data_: c"digital".as_ptr(), __size_: 7 },
                ])),
                __Cr_span_const_Style_714cc::new_Style_4(&__Cr_array_Style_4_beb81 {
                    __elems_: [
                        js_duration_format_style::kLong,
                        js_duration_format_style::kShort,
                        js_duration_format_style::kNarrow,
                        js_duration_format_style::kDigital,
                    ],
                }),
                __Cr_optional_Style_37603::new_Style_0(js_duration_format_style::kShort),
            ),
            &raw mut style,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        // 14. Set durationFormat.[[Style]] to style.
        // 15. Set durationFormat.[[DataLocale]] to r.[[dataLocale]].
        let managed_locale = Managed_Locale::From(
            isolate,
            0,
            shared_ptr_Locale::new_Locale_0(icu_78_clone_const_19204(icu_locale)),
            allocation_type::kYoung,
        );
        // 16. Let prevStyle be the empty String.
        // 17. For each row of Table 1, except the header row, in table order, do
        //   a. Let styleSlot be the Style Slot value of the current row.
        //   b. Let displaySlot be the Display Slot value of the current row.
        //   c. Let unit be the Unit value.
        //   d. Let valueList be the Values value.
        //   e. Let digitalBase be the Digital Default value.
        //   f. Let unitOptions be ? GetDurationUnitOptions(unit, options, style,
        //      valueList, digitalBase, prevStyle).
        //      of durationFormat to unitOptions.[[Style]].
        //   h. Set the value of the
        //      displaySlot slot of durationFormat to unitOptions.[[Display]].
        //   i. If unit is one of "hours", "minutes", "seconds", "milliseconds",
        //      or "microseconds", then
        //      i. Set prevStyle to unitOptions.[[Style]].
        //   g. Set the value of the styleSlot slot
        let mut years_option = rt::room!(DurationUnitOptions);
        let mut months_option = rt::room!(DurationUnitOptions);
        let mut weeks_option = rt::room!(DurationUnitOptions);
        let mut days_option = rt::room!(DurationUnitOptions);
        let mut hours_option = rt::room!(DurationUnitOptions);
        let mut minutes_option = rt::room!(DurationUnitOptions);
        let mut seconds_option = rt::room!(DurationUnitOptions);
        let mut milliseconds_option = rt::room!(DurationUnitOptions);
        let mut microseconds_option = rt::room!(DurationUnitOptions);
        let mut nanoseconds_option = rt::room!(DurationUnitOptions);
        if !Maybe_DurationUnitOptions::To(
            &GetDurationUnitOptions(
                isolate,
                unit::kYears,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::years_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::yearsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                options,
                style,
                span_const_string_view::new_string_view_3(kLongShortNarrowStrings.p()),
                span_const_FieldStyle::new_initializer_list_FieldStyle_ref(*kLongShortNarrowEnums.p()),
                js_duration_format_field_style::kShort,
                js_duration_format_field_style::kUndefined,
            ),
            &raw mut years_option,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        if !Maybe_DurationUnitOptions::To(
            &GetDurationUnitOptions(
                isolate,
                unit::kMonths,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::months_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::monthsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                options,
                style,
                span_const_string_view::new_string_view_3(kLongShortNarrowStrings.p()),
                span_const_FieldStyle::new_initializer_list_FieldStyle_ref(*kLongShortNarrowEnums.p()),
                js_duration_format_field_style::kShort,
                years_option.style,
            ),
            &raw mut months_option,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        if !Maybe_DurationUnitOptions::To(
            &GetDurationUnitOptions(
                isolate,
                unit::kWeeks,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::weeks_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::weeksDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                options,
                style,
                span_const_string_view::new_string_view_3(kLongShortNarrowStrings.p()),
                span_const_FieldStyle::new_initializer_list_FieldStyle_ref(*kLongShortNarrowEnums.p()),
                js_duration_format_field_style::kShort,
                months_option.style,
            ),
            &raw mut weeks_option,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        if !Maybe_DurationUnitOptions::To(
            &GetDurationUnitOptions(
                isolate,
                unit::kDays,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::days_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::daysDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                options,
                style,
                span_const_string_view::new_string_view_3(kLongShortNarrowStrings.p()),
                span_const_FieldStyle::new_initializer_list_FieldStyle_ref(*kLongShortNarrowEnums.p()),
                js_duration_format_field_style::kShort,
                weeks_option.style,
            ),
            &raw mut days_option,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        if !Maybe_DurationUnitOptions::To(
            &GetDurationUnitOptions(
                isolate,
                unit::kHours,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::hours_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::hoursDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                options,
                style,
                span_const_string_view::new_string_view_5(kLongShortNarrowNumeric2DigitStrings.p()),
                span_const_FieldStyle::new_initializer_list_FieldStyle_ref(*kLongShortNarrowNumeric2DigitEnums.p()),
                js_duration_format_field_style::kNumeric,
                days_option.style,
            ),
            &raw mut hours_option,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        if !Maybe_DurationUnitOptions::To(
            &GetDurationUnitOptions(
                isolate,
                unit::kMinutes,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::minutes_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::minutesDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                options,
                style,
                span_const_string_view::new_string_view_5(kLongShortNarrowNumeric2DigitStrings.p()),
                span_const_FieldStyle::new_initializer_list_FieldStyle_ref(*kLongShortNarrowNumeric2DigitEnums.p()),
                js_duration_format_field_style::kNumeric,
                hours_option.style,
            ),
            &raw mut minutes_option,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        if !Maybe_DurationUnitOptions::To(
            &GetDurationUnitOptions(
                isolate,
                unit::kSeconds,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::seconds_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::secondsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                options,
                style,
                span_const_string_view::new_string_view_5(kLongShortNarrowNumeric2DigitStrings.p()),
                span_const_FieldStyle::new_initializer_list_FieldStyle_ref(*kLongShortNarrowNumeric2DigitEnums.p()),
                js_duration_format_field_style::kNumeric,
                minutes_option.style,
            ),
            &raw mut seconds_option,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        if !Maybe_DurationUnitOptions::To(
            &GetDurationUnitOptions(
                isolate,
                unit::kMilliseconds,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::milliseconds_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::millisecondsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                options,
                style,
                span_const_string_view::new_string_view_4(kLongShortNarrowNumericStrings.p()),
                span_const_FieldStyle::new_initializer_list_FieldStyle_ref(*kLongShortNarrowNumericEnums.p()),
                js_duration_format_field_style::kNumeric,
                seconds_option.style,
            ),
            &raw mut milliseconds_option,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        if !Maybe_DurationUnitOptions::To(
            &GetDurationUnitOptions(
                isolate,
                unit::kMicroseconds,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::microseconds_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::microsecondsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                options,
                style,
                span_const_string_view::new_string_view_4(kLongShortNarrowNumericStrings.p()),
                span_const_FieldStyle::new_initializer_list_FieldStyle_ref(*kLongShortNarrowNumericEnums.p()),
                js_duration_format_field_style::kNumeric,
                milliseconds_option.style,
            ),
            &raw mut microseconds_option,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        if !Maybe_DurationUnitOptions::To(
            &GetDurationUnitOptions(
                isolate,
                unit::kNanoseconds,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::nanoseconds_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::nanosecondsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                options,
                style,
                span_const_string_view::new_string_view_4(kLongShortNarrowNumericStrings.p()),
                span_const_FieldStyle::new_initializer_list_FieldStyle_ref(*kLongShortNarrowNumericEnums.p()),
                js_duration_format_field_style::kNumeric,
                microseconds_option.style,
            ),
            &raw mut nanoseconds_option,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        // 18. Set durationFormat.[[FractionalDigits]] to ? GetNumberOption(options,
        // "fractionalDigits", 0, 9, undefined).
        let mut fractional_digits: i32 = 0;
        if !Maybe_i32::To(
            &GetNumberOption(
                isolate,
                options,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::fractionalDigits_string(
                    factory as *mut FactoryBase_Factory,
                )),
                0,
                9,
                Self::kUndefinedFractionalDigits as i32,
            ),
            &raw mut fractional_digits,
        ) {
            return MaybeDirectHandle_JSDurationFormat::new_NullMaybeType(kNullMaybe);
        }
        rt::large!(fmt, LocalizedNumberFormatter);
        {
            rt::large_temp!(t_9, UnlocalizedNumberFormatter);
            rt::large_temp!(t_8, UnlocalizedNumberFormatter);
            number_roundingMode_UNumberFormatRoundingMode_daca7(
                t_8.p(),
                {
                    *t_9.p() = rt::zeroed!(UnlocalizedNumberFormatter);
                    UnlocalizedNumberFormatter::ctor(t_9.p());
                    t_9.live()
                } as *mut NumberFormatterSettings_UnlocalizedNumberFormatter,
                UNUM_ROUND_HALFUP,
            );
            number_locale_Locale_ref_e3f7c(fmt, t_8.live(), icu_locale);
        }
        let _fmt = rt::guard(fmt);
        if !string::empty(&raw const numbering_system)
            && !op_eq_i8_char_traits_i8_allocator_i8(&raw const numbering_system, c"latn".as_ptr())
        {
            {
                rt::large_temp!(t_10, LocalizedNumberFormatter);
                number_adoptSymbols_NumberingSystem_ptr_const_25906(
                    t_10.p(),
                    fmt as *const NumberFormatterSettings_LocalizedNumberFormatter,
                    createInstanceByName(string::c_str(&raw const numbering_system), &raw mut status),
                );
                op_assign_LocalizedNumberFormatter_ref(fmt, t_10.live())
            };
        }
        let managed_number_formatter =
            Managed_LocalizedNumberFormatter::From(isolate, 0, make_shared_4656(fmt), allocation_type::kYoung);
        // 19. Return durationFormat.
        let duration_format =
            DirectHandle_JSDurationFormat::new_JSDurationFormat(Cast_JSDurationFormat_JSObject_Handle(
                Factory::NewFastOrSlowJSObjectFromMap(factory, map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_style_flags(duration_format.op_arrow().op_arrow().op_arrow(), JSDurationFormat_StyleFlags::new(0));
        Self::set_display_flags(
            duration_format.op_arrow().op_arrow().op_arrow(),
            JSDurationFormat_DisplayFlags::new(0),
        );
        Self::set_style(duration_format.op_arrow().op_arrow().op_arrow(), style);
        Self::set_years_style(duration_format.op_arrow().op_arrow().op_arrow(), years_option.style);
        Self::set_months_style(duration_format.op_arrow().op_arrow().op_arrow(), months_option.style);
        Self::set_weeks_style(duration_format.op_arrow().op_arrow().op_arrow(), weeks_option.style);
        Self::set_days_style(duration_format.op_arrow().op_arrow().op_arrow(), days_option.style);
        Self::set_hours_style(duration_format.op_arrow().op_arrow().op_arrow(), hours_option.style);
        Self::set_minutes_style(duration_format.op_arrow().op_arrow().op_arrow(), minutes_option.style);
        Self::set_seconds_style(duration_format.op_arrow().op_arrow().op_arrow(), seconds_option.style);
        Self::set_milliseconds_style(duration_format.op_arrow().op_arrow().op_arrow(), milliseconds_option.style);
        Self::set_microseconds_style(duration_format.op_arrow().op_arrow().op_arrow(), microseconds_option.style);
        Self::set_nanoseconds_style(duration_format.op_arrow().op_arrow().op_arrow(), nanoseconds_option.style);
        Self::set_separator(duration_format.op_arrow().op_arrow().op_arrow(), separator);
        Self::set_years_display(duration_format.op_arrow().op_arrow().op_arrow(), years_option.display);
        Self::set_months_display(duration_format.op_arrow().op_arrow().op_arrow(), months_option.display);
        Self::set_weeks_display(duration_format.op_arrow().op_arrow().op_arrow(), weeks_option.display);
        Self::set_days_display(duration_format.op_arrow().op_arrow().op_arrow(), days_option.display);
        Self::set_hours_display(duration_format.op_arrow().op_arrow().op_arrow(), hours_option.display);
        Self::set_minutes_display(duration_format.op_arrow().op_arrow().op_arrow(), minutes_option.display);
        Self::set_seconds_display(duration_format.op_arrow().op_arrow().op_arrow(), seconds_option.display);
        Self::set_milliseconds_display(duration_format.op_arrow().op_arrow().op_arrow(), milliseconds_option.display);
        Self::set_microseconds_display(duration_format.op_arrow().op_arrow().op_arrow(), microseconds_option.display);
        Self::set_nanoseconds_display(duration_format.op_arrow().op_arrow().op_arrow(), nanoseconds_option.display);
        Self::set_fractional_digits(duration_format.op_arrow().op_arrow().op_arrow(), fractional_digits);
        Self::set_icu_locale(
            duration_format.op_arrow().op_arrow().op_arrow(),
            managed_locale.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_number_formatter(
            duration_format.op_arrow().op_arrow().op_arrow(),
            managed_number_formatter.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle_JSDurationFormat::new_JSDurationFormat(duration_format)
    }
}

pub unsafe fn StyleToString(isolate: *mut Isolate, style: JSDurationFormat_Style) -> DirectHandle_String_ {
    match style {
        js_duration_format_style::kLong => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::long_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_duration_format_style::kShort => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::short_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_duration_format_style::kNarrow => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::narrow_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_duration_format_style::kDigital => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::digital_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn StyleToString_FieldStyle(
    isolate: *mut Isolate,
    style: JSDurationFormat_FieldStyle,
) -> DirectHandle_String_ {
    match style {
        js_duration_format_field_style::kLong => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::long_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_duration_format_field_style::kShort => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::short_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_duration_format_field_style::kNarrow => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::narrow_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_duration_format_field_style::kNumeric => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::numeric_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_duration_format_field_style::k2Digit => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::two_digit_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        js_duration_format_field_style::kFractional => {
            // Step 3 in Intl.DurationFormat.prototype.resolvedOptions ( )
            // e. If v is "fractional", then
            // ii. Set v to "numeric".
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::numeric_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        js_duration_format_field_style::kUndefined => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn DisplayToString(isolate: *mut Isolate, display: JSDurationFormat_Display) -> DirectHandle_String_ {
    match display {
        js_duration_format_display::kAuto => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::auto_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_duration_format_display::kAlways => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::always_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSDurationFormat {
    pub unsafe fn ResolvedOptions(
        isolate: *mut Isolate,
        format: DirectHandle_JSDurationFormat,
    ) -> DirectHandle_JSObject {
        let factory = Isolate::factory(isolate);
        let options = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale: DirectHandle_String_ = {
            rt::temp!(t_3, Managed_Locale_Ptr);
            rt::temp!(t_2, Maybe_string);
            rt::temp!(t_1, string);
            Maybe_string::FromJust(t_1.p(), {
                Intl::ToLanguageTag(
                    t_2.p(),
                    Managed_Locale_Ptr::op_deref({
                        *t_3.p() =
                            Managed_Locale::ptr(Self::icu_locale(format.op_arrow().op_arrow().op_arrow()).op_arrow());
                        t_3.live()
                    }),
                );
                t_2.live()
            });
            DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                factory as *mut FactoryBase_Factory,
                string::c_str(t_1.live()),
                allocation_type::kYoung,
            ))
        };
        let mut status: UErrorCode = U_ZERO_ERROR;
        rt::large!(skeleton, UnicodeString);
        toSkeleton(
            skeleton,
            Managed_LocalizedNumberFormatter_Ptr::op_arrow(
                &mut rt::scoped(Managed_LocalizedNumberFormatter::ptr(
                    Self::icu_number_formatter(format.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            ) as *const NumberFormatterSettings_LocalizedNumberFormatter,
            &raw mut status,
        );
        let _skeleton = rt::guard(skeleton);
        let mut numbering_system = DirectHandle_String_::new();
        rt::check!(!{
            rt::large_temp!(t_4, UnicodeString);
            JSNumberFormat::NumberingSystemFromSkeleton(t_4.p(), skeleton);
            !Intl::ToString(isolate, t_4.live()).ToHandle_String__DirectHandle_String__ptr(&raw mut numbering_system)
        }, V8_Fatal, c"Intl::ToString(isolate, JSNumberFormat::NumberingSystemFromSkeleton(skeleton)) .ToHandle(&numbering_system)");
        let mut created = false;
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::locale_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(locale),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::numberingSystem_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(numbering_system),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::style_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(StyleToString(
                    isolate,
                    Self::style(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::years_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(StyleToString_FieldStyle(
                    isolate,
                    Self::years_style(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::yearsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(DisplayToString(
                    isolate,
                    Self::years_display(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::months_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(StyleToString_FieldStyle(
                    isolate,
                    Self::months_style(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::monthsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(DisplayToString(
                    isolate,
                    Self::months_display(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::weeks_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(StyleToString_FieldStyle(
                    isolate,
                    Self::weeks_style(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::weeksDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(DisplayToString(
                    isolate,
                    Self::weeks_display(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::days_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(StyleToString_FieldStyle(
                    isolate,
                    Self::days_style(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::daysDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(DisplayToString(
                    isolate,
                    Self::days_display(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::hours_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(StyleToString_FieldStyle(
                    isolate,
                    Self::hours_style(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::hoursDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(DisplayToString(
                    isolate,
                    Self::hours_display(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::minutes_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(StyleToString_FieldStyle(
                    isolate,
                    Self::minutes_style(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::minutesDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(DisplayToString(
                    isolate,
                    Self::minutes_display(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::seconds_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(StyleToString_FieldStyle(
                    isolate,
                    Self::seconds_style(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::secondsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(DisplayToString(
                    isolate,
                    Self::seconds_display(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::milliseconds_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(StyleToString_FieldStyle(
                    isolate,
                    Self::milliseconds_style(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::millisecondsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(DisplayToString(
                    isolate,
                    Self::milliseconds_display(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::microseconds_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(StyleToString_FieldStyle(
                    isolate,
                    Self::microseconds_style(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::microsecondsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(DisplayToString(
                    isolate,
                    Self::microseconds_display(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::nanoseconds_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(StyleToString_FieldStyle(
                    isolate,
                    Self::nanoseconds_style(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe_bool::To(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::nanosecondsDisplay_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(DisplayToString(
                    isolate,
                    Self::nanoseconds_display(format.op_arrow().op_arrow().op_arrow()),
                )),
                Just_ShouldThrow_148(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle_JSObject::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        // c. If p is "fractionalDigits", then
        let fractional_digits = Self::fractional_digits(format.op_arrow().op_arrow().op_arrow());
        // i. If v is not undefined, set v to 𝔽(v).
        if Self::kUndefinedFractionalDigits != fractional_digits as u32 {
            let fractional_digits_obj = direct_handle_Smi(Smi::FromInt(fractional_digits), isolate);
            if !Maybe_bool::To(
                &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                    isolate,
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::fractionalDigits_string(
                        factory as *mut FactoryBase_Factory,
                    )),
                    DirectHandle_Object::new_Smi_DirectHandle_Smi(fractional_digits_obj),
                    Just_ShouldThrow_148(kDontThrow),
                ),
                &raw mut created,
            ) {
                return DirectHandle_JSObject::new();
            }
            rt::check!(created, V8_Fatal, c"created");
        }
        options
    }
}

pub unsafe fn ToUNumberUnitWidth(style: JSDurationFormat_FieldStyle) -> UNumberUnitWidth {
    match style {
        js_duration_format_field_style::kShort => UNUM_UNIT_WIDTH_SHORT,
        js_duration_format_field_style::kLong => UNUM_UNIT_WIDTH_FULL_NAME,
        js_duration_format_field_style::kNarrow => UNUM_UNIT_WIDTH_NARROW,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Part {
    pub part_type: Part_Type,
    pub type_: string,
    pub formatted: FormattedNumber,
}

impl rt::Destroy for Part {
    #[inline(always)]
    unsafe fn destroy(this: *mut Part) { Part::dtor(this) }
}

impl Part {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).part_type = (*p1).part_type;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).type_, &raw mut (*p1).type_);
        ctor_FormattedNumber_ref(&raw mut (*this).formatted, &raw mut (*p1).formatted);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        number_dtor_26296(&raw mut (*this).formatted);
        string::dtor(&raw mut (*this).type_);
    }
}

pub type Part_Type = u32;
impl Part {
    pub const kFormatted: Part_Type = 0;
    pub const kSeparator: Part_Type = 1;
}

pub unsafe fn SeparatorToChar(separator: JSDurationFormat_Separator) -> u16 {
    match separator {
        js_duration_format_separator::kColon => return 58,
        js_duration_format_separator::kFullStop => return 46,
        js_duration_format_separator::kFullwidthColon => return 65306,
        js_duration_format_separator::kArabicDecimalSeparator => return 1643,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Output(
    type_: *const i8,
    mut value: f64,
    fmt: *const LocalizedNumberFormatter,
    addToLast: bool,
    mut display_negative_sign: bool,
    negative_duration: bool,
    separator: JSDurationFormat_Separator,
    parts: *mut vector_vector_Part,
    strings: *mut vector_UnicodeString,
) -> bool {
    rt::large!(nfOpts, LocalizedNumberFormatter);
    number_ctor_LocalizedNumberFormatter_ref_e0363(nfOpts, fmt);
    let _nfOpts = rt::guard(nfOpts);
    // i. If displayNegativeSign is true, then
    if display_negative_sign {
        // 1. Set displayNegativeSign to false.
        display_negative_sign = false;
        // 2. If value is 0 and DurationRecordSign(duration) is -1, then
        if value == 0.0 && negative_duration {
            // a. Set value to negative-zero.
            value = -0.0;
        }
    } else {
        // 1. Perform ! CreateDataPropertyOrThrow(nfOpts, "signDisplay", "never").
        {
            rt::large_temp!(t_1, LocalizedNumberFormatter);
            number_sign_UNumberSignDisplay_const_3d2f1(
                t_1.p(),
                nfOpts as *const NumberFormatterSettings_LocalizedNumberFormatter,
                UNUM_SIGN_NEVER,
            );
            op_assign_LocalizedNumberFormatter_ref(nfOpts, t_1.live())
        };
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut formatted = rt::room!(FormattedNumber);
    formatDouble(&raw mut formatted, nfOpts, value, &raw mut status);
    let _formatted = rt::guard(&raw mut formatted);
    FormattedToParts(type_, &raw mut formatted, addToLast, display_negative_sign, separator, parts, strings)
}

pub unsafe fn FormattedToParts(
    type_: *const i8,
    formatted: *mut FormattedNumber,
    addToLast: bool,
    display_negative_sign: bool,
    separator: JSDurationFormat_Separator,
    parts: *mut vector_vector_Part,
    strings: *mut vector_UnicodeString,
) -> bool {
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(unit_string, UnicodeString);
    ((**(formatted as *const *const FormattedNumber_vtable)).toString)(unit_string, formatted, &raw mut status);
    let _unit_string = rt::guard(unit_string);
    let mut p = rt::room!(Part);
    p.part_type = Part::kFormatted;
    string::ctor_0(&raw mut p.type_, type_, rt::zeroed!(allocator_i8));
    ctor_FormattedNumber_ref(&raw mut p.formatted, formatted);
    let _p = rt::guard(&raw mut p);
    if addToLast && !vector_UnicodeString::empty(strings) {
        UnicodeString::append(vector_UnicodeString::back(strings), SeparatorToChar(separator));
        UnicodeString::op_add_assign_UnicodeString_ref(vector_UnicodeString::back(strings), unit_string);
        if !parts.is_null() {
            let mut dummy = FormattedNumber::new();
            let _dummy = rt::guard(&raw mut dummy);
            let mut s = rt::room!(Part);
            s.part_type = Part::kSeparator;
            string::ctor(&raw mut s.type_);
            ctor_FormattedNumber_ref(&raw mut s.formatted, &raw mut dummy);
            let _s = rt::guard(&raw mut s);
            vector_Part::push_back(vector_vector_Part::back(parts), &raw mut s);
            vector_Part::push_back(vector_vector_Part::back(parts), &raw mut p);
        }
        return display_negative_sign;
    }
    vector_UnicodeString::__Cr_push_back_UnicodeString_ref_9754d(strings, unit_string);
    if !parts.is_null() {
        let mut v = vector_Part::new();
        let _v = rt::guard(&raw mut v);
        vector_Part::push_back(&raw mut v, &raw mut p);
        vector_vector_Part::push_back(parts, &raw mut v);
    }
    display_negative_sign
}

pub unsafe fn OutputLongShortOrNarrow(
    type_: *const i8,
    value: f64,
    display: JSDurationFormat_Display,
    fmt: *const LocalizedNumberFormatter,
    addToLast: bool,
    display_negative_sign: bool,
    negative_duration: bool,
    separator: JSDurationFormat_Separator,
    parts: *mut vector_vector_Part,
    strings: *mut vector_UnicodeString,
) -> bool {
    if value == 0.0 && display == js_duration_format_display::kAuto {
        return display_negative_sign;
    }
    Output(type_, value, fmt, addToLast, display_negative_sign, negative_duration, separator, parts, strings)
}

pub unsafe fn OutputLongShortNarrowOrNumeric(
    type_: *const i8,
    value: f64,
    display: JSDurationFormat_Display,
    style: JSDurationFormat_FieldStyle,
    fmt: *const LocalizedNumberFormatter,
    unit: *mut MeasureUnit,
    addToLast: bool,
    display_negative_sign: bool,
    negative_duration: bool,
    separator: JSDurationFormat_Separator,
    parts: *mut vector_vector_Part,
    strings: *mut vector_UnicodeString,
) -> bool {
    if value == 0.0 && display == js_duration_format_display::kAuto {
        return display_negative_sign;
    }
    if style == js_duration_format_field_style::kNumeric {
        return {
            rt::large_temp!(t_1, LocalizedNumberFormatter);
            number_grouping_UNumberGroupingStrategy_const_a1359(
                t_1.p(),
                fmt as *const NumberFormatterSettings_LocalizedNumberFormatter,
                UNUM_GROUPING_OFF,
            );
            Output(
                type_,
                value,
                t_1.live(),
                addToLast,
                display_negative_sign,
                negative_duration,
                separator,
                parts,
                strings,
            )
        };
    }
    {
        rt::large_temp!(t_3, LocalizedNumberFormatter);
        rt::large_temp!(t_2, LocalizedNumberFormatter);
        unitWidth(
            t_2.p(),
            {
                number_unit_MeasureUnit_ref_const_7974c(
                    t_3.p(),
                    fmt as *const NumberFormatterSettings_LocalizedNumberFormatter,
                    unit,
                );
                t_3.live()
            } as *mut NumberFormatterSettings_LocalizedNumberFormatter,
            ToUNumberUnitWidth(style),
        );
        OutputLongShortOrNarrow(
            type_,
            value,
            display,
            t_2.live(),
            addToLast,
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        )
    }
}

// To format seconds/milliseconds/microseconds with high precision, the values
// to be formatted are passed in three fields as value = integer * 10^powerOfTen
// + nanoseconds This allow we pass in the information as large as 2^63 seconds,
// which is more than the required 2^53
pub unsafe fn OutputFractional(
    type_: *const i8,
    integer: isize,
    powerOfTen: i32,
    nanoseconds: isize,
    display: JSDurationFormat_Display,
    style: JSDurationFormat_FieldStyle,
    fmt: *const LocalizedNumberFormatter,
    unit: *mut MeasureUnit,
    mut display_negative_sign: bool,
    negative_duration: bool,
    separator: JSDurationFormat_Separator,
    parts: *mut vector_vector_Part,
    strings: *mut vector_UnicodeString,
) {
    // k. If value is not 0 or display is not "auto" or displayRequired is "true",
    // then
    if integer == 0 && nanoseconds == 0 && display == js_duration_format_display::kAuto {
        return;
    }
    rt::large!(nfOpts, LocalizedNumberFormatter);
    number_ctor_LocalizedNumberFormatter_ref_e0363(nfOpts, fmt);
    let _nfOpts = rt::guard(nfOpts);
    let mut addToLast = false;
    // i. If displayNegativeSign is true, then
    if display_negative_sign {
        // 1. Set displayNegativeSign to false.
        display_negative_sign = false;
    } else {
        // 1. Perform ! CreateDataPropertyOrThrow(nfOpts, "signDisplay", "never").
        {
            rt::large_temp!(t_1, LocalizedNumberFormatter);
            number_sign_UNumberSignDisplay_const_3d2f1(
                t_1.p(),
                nfOpts as *const NumberFormatterSettings_LocalizedNumberFormatter,
                UNUM_SIGN_NEVER,
            );
            op_assign_LocalizedNumberFormatter_ref(nfOpts, t_1.live())
        };
    }
    match style {
        js_duration_format_field_style::k2Digit => {
            {
                let mut t_4 = rt::room!(IntegerWidth);
                rt::large_temp!(t_3, LocalizedNumberFormatter);
                rt::large_temp!(t_2, LocalizedNumberFormatter);
                grouping(
                    t_2.p(),
                    {
                        number_integerWidth_IntegerWidth_ref_const_6e617(
                            t_3.p(),
                            nfOpts as *const NumberFormatterSettings_LocalizedNumberFormatter,
                            {
                                t_4 = rt::same_bytes(zeroFillTo(2));
                                &raw const t_4
                            },
                        );
                        t_3.live()
                    } as *mut NumberFormatterSettings_LocalizedNumberFormatter,
                    UNUM_GROUPING_OFF,
                );
                op_assign_LocalizedNumberFormatter_ref(nfOpts, t_2.live())
            };
            addToLast = true;
        }
        js_duration_format_field_style::kNumeric => {
            {
                rt::large_temp!(t_5, LocalizedNumberFormatter);
                number_grouping_UNumberGroupingStrategy_const_a1359(
                    t_5.p(),
                    nfOpts as *const NumberFormatterSettings_LocalizedNumberFormatter,
                    UNUM_GROUPING_OFF,
                );
                op_assign_LocalizedNumberFormatter_ref(nfOpts, t_5.live())
            };
            addToLast = true;
        }
        _ => {
            {
                rt::large_temp!(t_7, LocalizedNumberFormatter);
                rt::large_temp!(t_6, LocalizedNumberFormatter);
                unitWidth(
                    t_6.p(),
                    {
                        number_unit_MeasureUnit_ref_const_7974c(
                            t_7.p(),
                            nfOpts as *const NumberFormatterSettings_LocalizedNumberFormatter,
                            unit,
                        );
                        t_7.live()
                    } as *mut NumberFormatterSettings_LocalizedNumberFormatter,
                    ToUNumberUnitWidth(style),
                );
                op_assign_LocalizedNumberFormatter_ref(nfOpts, t_6.live())
            };
            addToLast = false;
        }
    }
    // Pass in the value as int64_t and ask ICU to scale down.
    {
        rt::temp!(t_9, Scale);
        rt::large_temp!(t_8, LocalizedNumberFormatter);
        scale_const(t_8.p(), nfOpts as *const NumberFormatterSettings_LocalizedNumberFormatter, {
            crate::imports::powerOfTen(t_9.p(), powerOfTen.wrapping_neg());
            t_9.live()
        });
        op_assign_LocalizedNumberFormatter_ref(nfOpts, t_8.live())
    };
    let factor = rt::f80_to_i64(pow_rtf80_i32_0(rt::f80_from_bits(0xa000000000000000, 0x4002), powerOfTen)) as isize;
    let bound: isize = rt::div(isize::MAX, factor).wrapping_sub(1);
    let mut status: UErrorCode = U_ZERO_ERROR;
    // Use faster ICU API formatInt if the value fit the precision int64_t,
    // otherwise convert the value to string and use the slower
    // formatDecimal method.
    if (integer as i64).wrapping_abs() < bound as i64 {
        let mut formatted = rt::room!(FormattedNumber);
        formatInt(&raw mut formatted, nfOpts, nanoseconds.wrapping_add(integer.wrapping_mul(factor)), &raw mut status);
        let _formatted = rt::guard(&raw mut formatted);
        rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
        FormattedToParts(type_, &raw mut formatted, addToLast, display_negative_sign, separator, parts, strings);
    } else {
        let mut fraction = rt::room!(string);
        to_string_isize(&raw mut fraction, if nanoseconds < 0 { nanoseconds.wrapping_neg() } else { nanoseconds });
        let _fraction = rt::guard(&raw mut fraction);
        let mut digits = rt::room!(string);
        to_string_isize(&raw mut digits, integer);
        let _digits = rt::guard(&raw mut digits);
        // add padding '0' to form total powerOfTen digits after '.'.
        if (string::length(&raw const fraction) as i32) < powerOfTen {
            string::append_usize_i8(
                &raw mut digits,
                (powerOfTen as usize).wrapping_sub(string::length(&raw const fraction)),
                b'0' as i8,
            );
        }
        string::append_string_ref(&raw mut digits, &raw const fraction);
        let mut formatted = rt::room!(FormattedNumber);
        formatDecimal(
            &raw mut formatted,
            nfOpts,
            {
                let mut v_10 = rt::room!(StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(&raw mut v_10, string::c_str(&raw const digits));
                v_10
            },
            &raw mut status,
        );
        let _formatted_2 = rt::guard(&raw mut formatted);
        rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
        FormattedToParts(type_, &raw mut formatted, addToLast, display_negative_sign, separator, parts, strings);
    }
}

pub unsafe fn OutputLongShortNarrowNumericOr2Digit(
    type_: *const i8,
    value: f64,
    display: JSDurationFormat_Display,
    style: JSDurationFormat_FieldStyle,
    fmt: *const LocalizedNumberFormatter,
    unit: *mut MeasureUnit,
    maybeAddToLast: bool,
    displayRequired: bool,
    display_negative_sign: bool,
    negative_duration: bool,
    separator: JSDurationFormat_Separator,
    parts: *mut vector_vector_Part,
    strings: *mut vector_UnicodeString,
) -> bool {
    // k. If value is not 0 or display is not "auto" or displayRequired is "true",
    // then
    if value != 0.0 || display != js_duration_format_display::kAuto || displayRequired {
        if style == js_duration_format_field_style::k2Digit {
            return {
                let mut t_3 = rt::room!(IntegerWidth);
                rt::large_temp!(t_2, LocalizedNumberFormatter);
                rt::large_temp!(t_1, LocalizedNumberFormatter);
                grouping(
                    t_1.p(),
                    {
                        number_integerWidth_IntegerWidth_ref_const_6e617(
                            t_2.p(),
                            fmt as *const NumberFormatterSettings_LocalizedNumberFormatter,
                            {
                                t_3 = rt::same_bytes(zeroFillTo(2));
                                &raw const t_3
                            },
                        );
                        t_2.live()
                    } as *mut NumberFormatterSettings_LocalizedNumberFormatter,
                    UNUM_GROUPING_OFF,
                );
                Output(
                    type_,
                    value,
                    t_1.live(),
                    maybeAddToLast,
                    display_negative_sign,
                    negative_duration,
                    separator,
                    parts,
                    strings,
                )
            };
        }
        let addToLast: bool = maybeAddToLast && js_duration_format_field_style::kNumeric == style;
        return {
            rt::temp!(t_4, MeasureUnit);
            ctor_MeasureUnit_ref(t_4.p(), unit);
            OutputLongShortNarrowOrNumeric(
                type_,
                value,
                display,
                style,
                fmt,
                t_4.live(),
                addToLast,
                display_negative_sign,
                negative_duration,
                separator,
                parts,
                strings,
            )
        };
    }
    display_negative_sign
}

pub unsafe fn DisplayRequired(df: DirectHandle_JSDurationFormat, record: *const DurationRecord) -> bool {
    // 9-h. Let displayRequired be "false".
    // 9-i. Let hoursStyle be durationFormat.[[HoursStyle]].
    // 9-j-i. If hoursStyle is "numeric" or "2-digit", then
    if JSDurationFormat::hours_style(df.op_arrow().op_arrow().op_arrow()) == js_duration_format_field_style::kNumeric
        || JSDurationFormat::hours_style(df.op_arrow().op_arrow().op_arrow()) == js_duration_format_field_style::k2Digit
    {
        // 1. Let hoursDisplay be durationFormat.[[HoursDisplay]].
        // 2. Let hoursValue be durationFormat.[[HoursValue]].
        // 3. If hoursDisplay is "always" or hoursValue is not 0, then
        if JSDurationFormat::hours_display(df.op_arrow().op_arrow().op_arrow()) == js_duration_format_display::kAlways
            || (*record).time_duration.hours != 0.0
        {
            // a. Let secondsDisplay be durationFormat.[[SecondsDisplay]].
            // c. If secondsDisplay is "always" or duration.[[Second]] is not 0, or
            // duration.[[Milliseconds]] is not 0, or duration.[[Microseconds]] is not
            // 0, or duration.[[Nanoseconds]] is not 0, then
            if JSDurationFormat::seconds_display(df.op_arrow().op_arrow().op_arrow())
                == js_duration_format_display::kAlways
                || (*record).time_duration.seconds != 0.0
                || (*record).time_duration.milliseconds != 0.0
                || (*record).time_duration.microseconds != 0.0
                || (*record).time_duration.nanoseconds != 0.0
            {
                // i. Set displayRequired to "true".
                return true;
            }
        }
    }
    false
}

pub unsafe fn DurationRecordToListOfFormattedNumber(
    df: DirectHandle_JSDurationFormat,
    fmt: *const LocalizedNumberFormatter,
    record: *const DurationRecord,
    parts: *mut vector_vector_Part,
    strings: *mut vector_UnicodeString,
) {
    let separator = JSDurationFormat::separator(df.op_arrow().op_arrow().op_arrow());
    // 4. Let displayNegativeSign be true.
    let mut display_negative_sign: bool = true;
    let negative_duration: bool = DurationRecord::Sign(record) == -1;
    {
        rt::temp!(t_3, MeasureUnit);
        rt::large_temp!(t_2, LocalizedNumberFormatter);
        rt::large_temp!(t_1, LocalizedNumberFormatter);
        display_negative_sign = OutputLongShortOrNarrow(
            c"year".as_ptr(),
            (*record).years,
            JSDurationFormat::years_display(df.op_arrow().op_arrow().op_arrow()),
            {
                unitWidth(
                    t_1.p(),
                    {
                        number_unit_MeasureUnit_ref_const_7974c(
                            t_2.p(),
                            fmt as *const NumberFormatterSettings_LocalizedNumberFormatter,
                            {
                                getYear(t_3.p());
                                t_3.live()
                            },
                        );
                        t_2.live()
                    } as *mut NumberFormatterSettings_LocalizedNumberFormatter,
                    ToUNumberUnitWidth(JSDurationFormat::years_style(df.op_arrow().op_arrow().op_arrow())),
                );
                t_1.live()
            },
            false,
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        );
    }
    {
        rt::temp!(t_6, MeasureUnit);
        rt::large_temp!(t_5, LocalizedNumberFormatter);
        rt::large_temp!(t_4, LocalizedNumberFormatter);
        display_negative_sign = OutputLongShortOrNarrow(
            c"month".as_ptr(),
            (*record).months,
            JSDurationFormat::months_display(df.op_arrow().op_arrow().op_arrow()),
            {
                unitWidth(
                    t_4.p(),
                    {
                        number_unit_MeasureUnit_ref_const_7974c(
                            t_5.p(),
                            fmt as *const NumberFormatterSettings_LocalizedNumberFormatter,
                            {
                                getMonth(t_6.p());
                                t_6.live()
                            },
                        );
                        t_5.live()
                    } as *mut NumberFormatterSettings_LocalizedNumberFormatter,
                    ToUNumberUnitWidth(JSDurationFormat::months_style(df.op_arrow().op_arrow().op_arrow())),
                );
                t_4.live()
            },
            false,
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        );
    }
    {
        rt::temp!(t_9, MeasureUnit);
        rt::large_temp!(t_8, LocalizedNumberFormatter);
        rt::large_temp!(t_7, LocalizedNumberFormatter);
        display_negative_sign = OutputLongShortOrNarrow(
            c"week".as_ptr(),
            (*record).weeks,
            JSDurationFormat::weeks_display(df.op_arrow().op_arrow().op_arrow()),
            {
                unitWidth(
                    t_7.p(),
                    {
                        number_unit_MeasureUnit_ref_const_7974c(
                            t_8.p(),
                            fmt as *const NumberFormatterSettings_LocalizedNumberFormatter,
                            {
                                getWeek(t_9.p());
                                t_9.live()
                            },
                        );
                        t_8.live()
                    } as *mut NumberFormatterSettings_LocalizedNumberFormatter,
                    ToUNumberUnitWidth(JSDurationFormat::weeks_style(df.op_arrow().op_arrow().op_arrow())),
                );
                t_7.live()
            },
            false,
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        );
    }
    {
        rt::temp!(t_12, MeasureUnit);
        rt::large_temp!(t_11, LocalizedNumberFormatter);
        rt::large_temp!(t_10, LocalizedNumberFormatter);
        display_negative_sign = OutputLongShortOrNarrow(
            c"day".as_ptr(),
            (*record).time_duration.days,
            JSDurationFormat::days_display(df.op_arrow().op_arrow().op_arrow()),
            {
                unitWidth(
                    t_10.p(),
                    {
                        number_unit_MeasureUnit_ref_const_7974c(
                            t_11.p(),
                            fmt as *const NumberFormatterSettings_LocalizedNumberFormatter,
                            {
                                getDay(t_12.p());
                                t_12.live()
                            },
                        );
                        t_11.live()
                    } as *mut NumberFormatterSettings_LocalizedNumberFormatter,
                    ToUNumberUnitWidth(JSDurationFormat::days_style(df.op_arrow().op_arrow().op_arrow())),
                );
                t_10.live()
            },
            false,
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        );
    }
    {
        rt::temp!(t_13, MeasureUnit);
        display_negative_sign = OutputLongShortNarrowNumericOr2Digit(
            c"hour".as_ptr(),
            (*record).time_duration.hours,
            JSDurationFormat::hours_display(df.op_arrow().op_arrow().op_arrow()),
            JSDurationFormat::hours_style(df.op_arrow().op_arrow().op_arrow()),
            fmt,
            {
                getHour(t_13.p());
                t_13.live()
            },
            false,
            false,
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        );
    }
    let minuteCouldAddToLast: bool = JSDurationFormat::hours_style(df.op_arrow().op_arrow().op_arrow())
        == js_duration_format_field_style::kNumeric
        || JSDurationFormat::hours_style(df.op_arrow().op_arrow().op_arrow())
            == js_duration_format_field_style::k2Digit;
    {
        rt::temp!(t_14, MeasureUnit);
        display_negative_sign = OutputLongShortNarrowNumericOr2Digit(
            c"minute".as_ptr(),
            (*record).time_duration.minutes,
            JSDurationFormat::minutes_display(df.op_arrow().op_arrow().op_arrow()),
            JSDurationFormat::minutes_style(df.op_arrow().op_arrow().op_arrow()),
            fmt,
            {
                getMinute(t_14.p());
                t_14.live()
            },
            minuteCouldAddToLast,
            DisplayRequired(df, record),
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        );
    }
    let fractional_digits = JSDurationFormat::fractional_digits(df.op_arrow().op_arrow().op_arrow());
    let mut maximumFractionDigits: i32 = 0;
    let mut minimumFractionDigits: i32 = 0;
    // 2. If durationFormat.[[FractionalDigits]] is undefined, then
    if fractional_digits as u32 == JSDurationFormat::kUndefinedFractionalDigits {
        // a. Let maximumFractionDigits be 9𝔽.
        maximumFractionDigits = 9;
        // b. Let minimumFractionDigits be +0𝔽.
        minimumFractionDigits = 0;
    } else {
        // a. Let maximumFractionDigits be 𝔽(durationFormat.[[FractionalDigits]]).
        maximumFractionDigits = fractional_digits;
        // b. Let minimumFractionDigits be 𝔽(durationFormat.[[FractionalDigits]]).
        minimumFractionDigits = fractional_digits;
    }
    // 4. Perform ! CreateDataPropertyOrThrow(nfOpts, "maximumFractionDigits",
    // maximumFractionDigits ).
    // 5. Perform ! CreateDataPropertyOrThrow(nfOpts, "minimumFractionDigits",
    // minimumFractionDigits ).
    rt::large!(nfOps, LocalizedNumberFormatter);
    {
        let mut t_16 = rt::room!(FractionPrecision);
        rt::large_temp!(t_15, LocalizedNumberFormatter);
        number_precision_Precision_ref_const_bb2c0(
            t_15.p(),
            fmt as *const NumberFormatterSettings_LocalizedNumberFormatter,
            {
                t_16 = rt::same_bytes(minMaxFraction(minimumFractionDigits, maximumFractionDigits));
                &raw const t_16.base
            },
        );
        number_roundingMode_UNumberFormatRoundingMode_edb64(
            nfOps,
            t_15.live() as *mut NumberFormatterSettings_LocalizedNumberFormatter,
            UNUM_ROUND_DOWN,
        );
    }
    let _nfOps = rt::guard(nfOps);
    if JSDurationFormat::milliseconds_style(df.op_arrow().op_arrow().op_arrow())
        == js_duration_format_field_style::kFractional
    {
        // 1. Set value to value + AddFractionalDigits(durationFormat, duration).
        let mut nanoseconds: isize = rt::f64_to_isize(
            (*record).time_duration.nanoseconds
                + (*record).time_duration.microseconds * 1e03
                + (*record).time_duration.milliseconds * 1e06,
        );
        let seconds: isize =
            rt::f64_to_isize((*record).time_duration.seconds + (nanoseconds as i64 / 1000000000) as f64);
        nanoseconds = (nanoseconds as i64 % 1000000000) as isize;
        {
            rt::temp!(t_17, MeasureUnit);
            OutputFractional(
                c"second".as_ptr(),
                seconds,
                9,
                nanoseconds,
                JSDurationFormat::seconds_display(df.op_arrow().op_arrow().op_arrow()),
                JSDurationFormat::seconds_style(df.op_arrow().op_arrow().op_arrow()),
                nfOps,
                {
                    getSecond(t_17.p());
                    t_17.live()
                },
                display_negative_sign,
                negative_duration,
                separator,
                parts,
                strings,
            );
        }
        return;
    }
    {
        rt::temp!(t_18, MeasureUnit);
        display_negative_sign = OutputLongShortNarrowNumericOr2Digit(
            c"second".as_ptr(),
            (*record).time_duration.seconds,
            JSDurationFormat::seconds_display(df.op_arrow().op_arrow().op_arrow()),
            JSDurationFormat::seconds_style(df.op_arrow().op_arrow().op_arrow()),
            fmt,
            {
                getSecond(t_18.p());
                t_18.live()
            },
            true,
            false,
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        );
    }
    if JSDurationFormat::microseconds_style(df.op_arrow().op_arrow().op_arrow())
        == js_duration_format_field_style::kFractional
    {
        // 1. Set value to value + AddFractionalDigits(durationFormat, duration).
        let mut nanoseconds: isize =
            rt::f64_to_isize((*record).time_duration.nanoseconds + (*record).time_duration.microseconds * 1e03);
        let milliseconds: isize =
            rt::f64_to_isize((*record).time_duration.milliseconds + (nanoseconds as i64 / 1000000) as f64);
        nanoseconds = (nanoseconds as i64 % 1000000) as isize;
        {
            rt::temp!(t_19, MeasureUnit);
            OutputFractional(
                c"millisecond".as_ptr(),
                milliseconds,
                6,
                nanoseconds,
                JSDurationFormat::milliseconds_display(df.op_arrow().op_arrow().op_arrow()),
                JSDurationFormat::milliseconds_style(df.op_arrow().op_arrow().op_arrow()),
                nfOps,
                {
                    getMillisecond(t_19.p());
                    t_19.live()
                },
                display_negative_sign,
                negative_duration,
                separator,
                parts,
                strings,
            );
        }
        return;
    }
    {
        rt::temp!(t_20, MeasureUnit);
        display_negative_sign = OutputLongShortNarrowOrNumeric(
            c"millisecond".as_ptr(),
            (*record).time_duration.milliseconds,
            JSDurationFormat::milliseconds_display(df.op_arrow().op_arrow().op_arrow()),
            JSDurationFormat::milliseconds_style(df.op_arrow().op_arrow().op_arrow()),
            fmt,
            {
                getMillisecond(t_20.p());
                t_20.live()
            },
            false,
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        );
    }
    if JSDurationFormat::nanoseconds_style(df.op_arrow().op_arrow().op_arrow())
        == js_duration_format_field_style::kFractional
    {
        // 1. Set value to value + AddFractionalDigits(durationFormat, duration).
        let mut nanoseconds: isize = rt::f64_to_isize((*record).time_duration.nanoseconds);
        let microseconds: isize =
            rt::f64_to_isize((*record).time_duration.microseconds + (nanoseconds as i64 / 1000) as f64);
        nanoseconds = (nanoseconds as i64 % 1000) as isize;
        {
            rt::temp!(t_21, MeasureUnit);
            OutputFractional(
                c"microsecond".as_ptr(),
                microseconds,
                3,
                nanoseconds,
                JSDurationFormat::microseconds_display(df.op_arrow().op_arrow().op_arrow()),
                JSDurationFormat::microseconds_style(df.op_arrow().op_arrow().op_arrow()),
                nfOps,
                {
                    getMicrosecond(t_21.p());
                    t_21.live()
                },
                display_negative_sign,
                negative_duration,
                separator,
                parts,
                strings,
            );
        }
        return;
    }
    {
        rt::temp!(t_22, MeasureUnit);
        display_negative_sign = OutputLongShortNarrowOrNumeric(
            c"microsecond".as_ptr(),
            (*record).time_duration.microseconds,
            JSDurationFormat::microseconds_display(df.op_arrow().op_arrow().op_arrow()),
            JSDurationFormat::microseconds_style(df.op_arrow().op_arrow().op_arrow()),
            fmt,
            {
                getMicrosecond(t_22.p());
                t_22.live()
            },
            false,
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        );
    }
    {
        rt::temp!(t_23, MeasureUnit);
        OutputLongShortNarrowOrNumeric(
            c"nanosecond".as_ptr(),
            (*record).time_duration.nanoseconds,
            JSDurationFormat::nanoseconds_display(df.op_arrow().op_arrow().op_arrow()),
            JSDurationFormat::nanoseconds_style(df.op_arrow().op_arrow().op_arrow()),
            fmt,
            {
                getNanosecond(t_23.p());
                t_23.live()
            },
            false,
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        )
    };
}

pub unsafe fn StyleToWidth(style: JSDurationFormat_Style) -> UListFormatterWidth {
    match style {
        js_duration_format_style::kLong => return ULISTFMT_WIDTH_WIDE,
        js_duration_format_style::kNarrow => return ULISTFMT_WIDTH_NARROW,
        js_duration_format_style::kShort | js_duration_format_style::kDigital => return ULISTFMT_WIDTH_SHORT,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

// The last two arguments passed to the  Format function is only needed
// for Format function to output detail structure and not needed if the
// Format only needs to output a String.
pub unsafe fn PartitionDurationFormatPattern_JSArray_1_FormattedListToJSArray(
    isolate: *mut Isolate,
    df: DirectHandle_JSDurationFormat,
    record: *const DurationRecord,
    method_name: *const i8,
) -> MaybeDirectHandle_JSArray {
    // 4. Let lfOpts be ! OrdinaryObjectCreate(null).
    // 5. Perform ! CreateDataPropertyOrThrow(lfOpts, "type", "unit").
    let type_: UListFormatterType = ULISTFMT_TYPE_UNITS;
    // 6. Let listStyle be durationFormat.[[Style]].
    // 7. If listStyle is "digital", then
    // a. Set listStyle to "short".
    // 8. Perform ! CreateDataPropertyOrThrow(lfOpts, "style", listStyle).
    let list_style = StyleToWidth(JSDurationFormat::style(df.op_arrow().op_arrow().op_arrow()));
    // 9. Let lf be ! Construct(%ListFormat%, « durationFormat.[[Locale]], lfOpts
    // »).
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(icu_locale, Locale);
    icu_78_ctor_Locale_ref_4c688(
        icu_locale,
        Managed_Locale_Ptr::op_deref(
            &mut rt::scoped(Managed_Locale::ptr(
                JSDurationFormat::icu_locale(df.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ))
            .0,
        ),
    );
    let _icu_locale = rt::guard(icu_locale);
    let mut formatter = unique_ptr_ListFormatter::new_default_delete_ListFormatter_0(
        createInstance_UListFormatterType(icu_locale, type_, list_style, &raw mut status),
    );
    let _formatter = rt::guard(&raw mut formatter);
    let mut list = vector_vector_Part::new();
    let _list = rt::guard(&raw mut list);
    let parts: *mut vector_vector_Part = &raw mut list;
    let mut string_list = vector_UnicodeString::new();
    let _string_list = rt::guard(&raw mut string_list);
    DurationRecordToListOfFormattedNumber(
        df,
        Managed_LocalizedNumberFormatter_Ptr::op_deref(
            &mut rt::scoped(Managed_LocalizedNumberFormatter::ptr(
                JSDurationFormat::icu_number_formatter(df.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ))
            .0,
        ),
        record,
        parts,
        &raw mut string_list,
    );
    let mut formatted = rt::room!(FormattedList);
    formatStringsToValue(
        &raw mut formatted,
        formatter.op_arrow(),
        vector_UnicodeString::data(&raw mut string_list),
        vector_UnicodeString::size(&raw const string_list) as i32,
        &raw mut status,
    );
    let _formatted = rt::guard(&raw mut formatted);
    FormattedListToJSArray(
        isolate,
        &raw const formatted.base,
        parts,
        JSDurationFormat::separator(df.op_arrow().op_arrow().op_arrow()),
    )
}

pub unsafe fn PartitionDurationFormatPattern_String__0_FormattedToString(
    isolate: *mut Isolate,
    df: DirectHandle_JSDurationFormat,
    record: *const DurationRecord,
    method_name: *const i8,
) -> MaybeDirectHandle_String_ {
    // 4. Let lfOpts be ! OrdinaryObjectCreate(null).
    // 5. Perform ! CreateDataPropertyOrThrow(lfOpts, "type", "unit").
    let type_: UListFormatterType = ULISTFMT_TYPE_UNITS;
    // 6. Let listStyle be durationFormat.[[Style]].
    // 7. If listStyle is "digital", then
    // a. Set listStyle to "short".
    // 8. Perform ! CreateDataPropertyOrThrow(lfOpts, "style", listStyle).
    let list_style = StyleToWidth(JSDurationFormat::style(df.op_arrow().op_arrow().op_arrow()));
    // 9. Let lf be ! Construct(%ListFormat%, « durationFormat.[[Locale]], lfOpts
    // »).
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(icu_locale, Locale);
    icu_78_ctor_Locale_ref_4c688(
        icu_locale,
        Managed_Locale_Ptr::op_deref(
            &mut rt::scoped(Managed_Locale::ptr(
                JSDurationFormat::icu_locale(df.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ))
            .0,
        ),
    );
    let _icu_locale = rt::guard(icu_locale);
    let mut formatter = unique_ptr_ListFormatter::new_default_delete_ListFormatter_0(
        createInstance_UListFormatterType(icu_locale, type_, list_style, &raw mut status),
    );
    let _formatter = rt::guard(&raw mut formatter);
    let mut list = vector_vector_Part::new();
    let _list = rt::guard(&raw mut list);
    let parts: *mut vector_vector_Part = std::ptr::null_mut::<vector_vector_Part>();
    let mut string_list = vector_UnicodeString::new();
    let _string_list = rt::guard(&raw mut string_list);
    DurationRecordToListOfFormattedNumber(
        df,
        Managed_LocalizedNumberFormatter_Ptr::op_deref(
            &mut rt::scoped(Managed_LocalizedNumberFormatter::ptr(
                JSDurationFormat::icu_number_formatter(df.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ))
            .0,
        ),
        record,
        parts,
        &raw mut string_list,
    );
    let mut formatted = rt::room!(FormattedList);
    formatStringsToValue(
        &raw mut formatted,
        formatter.op_arrow(),
        vector_UnicodeString::data(&raw mut string_list),
        vector_UnicodeString::size(&raw const string_list) as i32,
        &raw mut status,
    );
    let _formatted = rt::guard(&raw mut formatted);
    FormattedToString(
        isolate,
        &raw const formatted.base,
        parts,
        JSDurationFormat::separator(df.op_arrow().op_arrow().op_arrow()),
    )
}

pub unsafe fn FormatCommon_JSArray_1_FormattedListToJSArray(
    isolate: *mut Isolate,
    df: DirectHandle_JSDurationFormat,
    duration: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSArray {
    // 1. Let df be this value.
    // 2. Perform ? RequireInternalSlot(df, [[InitializedDurationFormat]]).
    let mut record = rt::room!(DurationRecord);
    if !Maybe_DurationRecord::To(&ToTemporalDurationAsRecord(isolate, duration, method_name), &raw mut record) {
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    // 5. Let parts be ! PartitionDurationFormatPattern(df, record).
    PartitionDurationFormatPattern_JSArray_1_FormattedListToJSArray(isolate, df, &raw const record, method_name)
}

pub unsafe fn FormatCommon_String__0_FormattedToString(
    isolate: *mut Isolate,
    df: DirectHandle_JSDurationFormat,
    duration: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_String_ {
    // 1. Let df be this value.
    // 2. Perform ? RequireInternalSlot(df, [[InitializedDurationFormat]]).
    let mut record = rt::room!(DurationRecord);
    if !Maybe_DurationRecord::To(&ToTemporalDurationAsRecord(isolate, duration, method_name), &raw mut record) {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    // 5. Let parts be ! PartitionDurationFormatPattern(df, record).
    PartitionDurationFormatPattern_String__0_FormattedToString(isolate, df, &raw const record, method_name)
}

pub unsafe fn FormattedToString(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    parts: *const vector_vector_Part,
    p4: JSDurationFormat_Separator,
) -> MaybeDirectHandle_String_ {
    Intl::FormattedToString(isolate, formatted)
}

pub unsafe fn FormattedListToJSArray(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    parts: *const vector_vector_Part,
    separator: JSDurationFormat_Separator,
) -> MaybeDirectHandle_JSArray {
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
    constrainCategory(&raw mut cfpos, UFIELD_CATEGORY_LIST as i32);
    let mut index: i32 = 0;
    let mut part_index: i32 = 0;
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(string, UnicodeString);
    ((**(formatted as *const *const FormattedValue_vtable)).toString)(string, formatted, &raw mut status);
    let _string = rt::guard(string);
    while ((**(formatted as *const *const FormattedValue_vtable)).nextPosition)(
        formatted,
        &raw mut cfpos,
        &raw mut status,
    ) != 0
        && U_SUCCESS(status) != 0
    {
        if ConstrainedFieldPosition::getField(&raw const cfpos) == ULISTFMT_ELEMENT_FIELD as i32 {
            let range_1: *const vector_Part = vector_vector_Part::at(parts, part_index as usize);
            part_index = part_index.wrapping_add(1);
            for it in rt::each(vector_Part::begin(range_1).__i_, vector_Part::end_const(range_1).__i_) {
                match (*it).part_type {
                    Part::kSeparator => {
                        rt::large!(sep, UnicodeString);
                        ctor_u16(sep, SeparatorToChar(separator));
                        let _sep = rt::guard(sep);
                        let mut separator_string = DirectHandle_String_::new();
                        if !Intl::ToString(isolate, sep).To_String__DirectHandle_String__ptr(&raw mut separator_string)
                        {
                            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
                        }
                        Intl::AddElement(
                            isolate,
                            array,
                            index as u32,
                            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::literal_string(
                                factory as *mut FactoryBase_Factory,
                            )),
                            separator_string,
                        );
                        index = index.wrapping_add(1);
                    }
                    Part::kFormatted => {
                        let type_string =
                            DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                                factory as *mut FactoryBase_Factory,
                                string::c_str(&raw const (*it).type_),
                                allocation_type::kYoung,
                            ));
                        let index_after_add = Intl::AddNumberElements(
                            isolate,
                            &raw const (*it).formatted.base,
                            array,
                            index,
                            type_string,
                        );
                        if index_after_add.IsEmpty() {
                            return MaybeDirectHandle_JSArray::new();
                        }
                        index = Maybe_i32::FromJust_const(&raw const index_after_add);
                    }
                    _ => {}
                }
            }
        } else {
            let mut substring = DirectHandle_String_::new();
            if !Intl::ToString_i32(
                isolate,
                string,
                ConstrainedFieldPosition::getStart(&raw const cfpos),
                ConstrainedFieldPosition::getLimit(&raw const cfpos),
            )
            .To_String_(&raw mut substring)
            {
                return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
            }
            Intl::AddElement(
                isolate,
                array,
                index as u32,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::literal_string(
                    factory as *mut FactoryBase_Factory,
                )),
                substring,
            );
            index = index.wrapping_add(1);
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
    JSObject::ValidateElements(isolate, Tagged_JSObject::new_JSArray(array.op_deref()));
    MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(array)
}

impl JSDurationFormat {
    pub unsafe fn Format(
        isolate: *mut Isolate,
        df: DirectHandle_JSDurationFormat,
        duration: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        let method_name: *const i8 = c"Intl.DurationFormat.prototype.format".as_ptr();
        FormatCommon_String__0_FormattedToString(isolate, df, duration, method_name)
    }

    pub unsafe fn FormatToParts(
        isolate: *mut Isolate,
        df: DirectHandle_JSDurationFormat,
        duration: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSArray {
        let method_name: *const i8 = c"Intl.DurationFormat.prototype.formatToParts".as_ptr();
        FormatCommon_JSArray_1_FormattedListToJSArray(isolate, df, duration, method_name)
    }

    pub unsafe fn GetAvailableLocales() -> *const set_string { JSNumberFormat::GetAvailableLocales() }

    pub unsafe fn TemporalToLocaleString(
        isolate: *mut Isolate,
        duration: DirectHandle_JSReceiver,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        let method_name: *const i8 = c"Temporal.Duration.prototype.toLocaleString".as_ptr();
        // 3. Let formatter be ? Construct(%Intl.DurationFormat%, « locales,
        // options »).
        let constructor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::intl_duration_format_function(
                Context::native_context(Isolate::context(isolate).op_arrow()).op_arrow() as *const Context,
            ),
            isolate,
        );
        let map = DirectHandle_Map::new_Map(
            JSFunction::GetDerivedMap(
                isolate,
                constructor,
                DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(constructor),
            )
            .ToHandleChecked(),
        );
        let mut df = DirectHandle_JSDurationFormat::new();
        if !Self::New(isolate, map, locales, options, method_name).To_JSDurationFormat(&raw mut df) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        FormatCommon_String__0_FormattedToString(
            isolate,
            df,
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(duration),
            method_name,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDurationFormat {
    pub base: JSObject,
    pub style_flags_: SmiBitFieldMember_StyleFlags,
    pub display_flags_: SmiBitFieldMember_DisplayFlags,
    pub icu_locale_: TaggedMember_Foreign,
    pub icu_number_formatter_: TaggedMember_Foreign,
}

pub type JSDurationFormat_Display = i32;
pub mod js_duration_format_display {
    pub const kAuto: i32 = 0;
    pub const kAlways: i32 = 1;
    pub const kMax: i32 = kAlways;
}

pub type JSDurationFormat_Style = i32;
pub mod js_duration_format_style {
    pub const kLong: i32 = 0;
    pub const kShort: i32 = 1;
    pub const kNarrow: i32 = 2;
    pub const kDigital: i32 = 3;
    pub const kMax: i32 = kDigital;
}

// To optimize per object memory usage, we use 2 bits
// to store one of the four possible time separators encoded in
// icu/source/data/locales/$locale/NumberElements/$numberingSystem/timeSeparator
pub type JSDurationFormat_Separator = i32;
pub mod js_duration_format_separator {
    pub const kColon: i32 = 0;
    pub const kFullStop: i32 = 1;
    pub const kFullwidthColon: i32 = 2;
    pub const kArabicDecimalSeparator: i32 = 3;
    pub const kMax: i32 = kArabicDecimalSeparator;
}

// The ordering of these values is significant, because sub-ranges are
// encoded using bitfields.
pub type JSDurationFormat_FieldStyle = i32;
pub mod js_duration_format_field_style {
    pub const kLong: i32 = 0;
    pub const kShort: i32 = 1;
    pub const kNarrow: i32 = 2;
    pub const kNumeric: i32 = 3;
    pub const k2Digit: i32 = 4;
    pub const kFractional: i32 = 5;
    pub const kUndefined: i32 = 6;
    pub const kStyle3Max: i32 = kNarrow;
    pub const kStyle4Max: i32 = kFractional;
    pub const kStyle5Max: i32 = k2Digit;
}

impl JSDurationFormat {
    // Since we store the fractional_digits in 4 bits but only use 0-9 as valid
    // value. We use value 15 (max of 4 bits) to denote "undefined".
    pub const kUndefinedFractionalDigits: u32 = 15;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDurationFormat_DisplayFlags {
    pub base: BitFieldGroup_DisplayFlags_u32,
}

impl JSDurationFormat_DisplayFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup_DisplayFlags_u32::new(p1) } }

    #[inline]
    pub unsafe fn with_years_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_BitField_Display_0_1(value)
    }

    #[inline]
    pub unsafe fn years_display(self) -> JSDurationFormat_Display { self.base.get_BitField_Display_0_1() }

    #[inline]
    pub unsafe fn months_display(self) -> JSDurationFormat_Display { self.base.get_BitField_Display_1_1() }

    #[inline]
    pub unsafe fn with_months_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_BitField_Display_1_1(value)
    }

    #[inline]
    pub unsafe fn weeks_display(self) -> JSDurationFormat_Display { self.base.get_BitField_Display_2_1() }

    #[inline]
    pub unsafe fn with_weeks_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_BitField_Display_2_1(value)
    }

    #[inline]
    pub unsafe fn days_display(self) -> JSDurationFormat_Display { self.base.get_BitField_Display_3_1() }

    #[inline]
    pub unsafe fn with_days_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_BitField_Display_3_1(value)
    }

    #[inline]
    pub unsafe fn hours_display(self) -> JSDurationFormat_Display { self.base.get_BitField_Display_4_1() }

    #[inline]
    pub unsafe fn with_hours_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_BitField_Display_4_1(value)
    }

    #[inline]
    pub unsafe fn minutes_display(self) -> JSDurationFormat_Display { self.base.get_BitField_Display_5_1() }

    #[inline]
    pub unsafe fn with_minutes_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_BitField_Display_5_1(value)
    }

    #[inline]
    pub unsafe fn seconds_display(self) -> JSDurationFormat_Display { self.base.get_BitField_Display_6_1() }

    #[inline]
    pub unsafe fn with_seconds_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_BitField_Display_6_1(value)
    }

    #[inline]
    pub unsafe fn milliseconds_display(self) -> JSDurationFormat_Display { self.base.get_BitField_Display_7_1() }

    #[inline]
    pub unsafe fn with_milliseconds_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_BitField_Display_7_1(value)
    }

    #[inline]
    pub unsafe fn microseconds_display(self) -> JSDurationFormat_Display { self.base.get_BitField_Display_8_1() }

    #[inline]
    pub unsafe fn with_microseconds_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_BitField_Display_8_1(value)
    }

    #[inline]
    pub unsafe fn nanoseconds_display(self) -> JSDurationFormat_Display { self.base.get_BitField_Display_9_1() }

    #[inline]
    pub unsafe fn with_nanoseconds_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_BitField_Display_9_1(value)
    }

    #[inline]
    pub unsafe fn fractional_digits(self) -> i32 { self.base.get_BitField_i32_10_4() }

    #[inline]
    pub unsafe fn with_fractional_digits(self, value: i32) -> Self { self.base.with_BitField_i32_10_4(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDurationFormat_StyleFlags {
    pub base: BitFieldGroup_StyleFlags_u32,
}

impl JSDurationFormat_StyleFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup_StyleFlags_u32::new(p1) } }

    #[inline]
    pub unsafe fn style(self) -> JSDurationFormat_Style { self.base.get_BitField_Style_0_2() }

    #[inline]
    pub unsafe fn with_style(self, value: JSDurationFormat_Style) -> Self { self.base.with_BitField_Style_0_2(value) }

    #[inline]
    pub unsafe fn with_years_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.with_BitField_FieldStyle_2_2(value)
    }

    #[inline]
    pub unsafe fn years_style(self) -> JSDurationFormat_FieldStyle { self.base.get_BitField_FieldStyle_2_2() }

    #[inline]
    pub unsafe fn months_style(self) -> JSDurationFormat_FieldStyle { self.base.get_BitField_FieldStyle_4_2() }

    #[inline]
    pub unsafe fn with_months_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.with_BitField_FieldStyle_4_2(value)
    }

    #[inline]
    pub unsafe fn weeks_style(self) -> JSDurationFormat_FieldStyle { self.base.get_BitField_FieldStyle_6_2() }

    #[inline]
    pub unsafe fn with_weeks_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.with_BitField_FieldStyle_6_2(value)
    }

    #[inline]
    pub unsafe fn days_style(self) -> JSDurationFormat_FieldStyle { self.base.get_BitField_FieldStyle_8_2() }

    #[inline]
    pub unsafe fn with_days_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.with_BitField_FieldStyle_8_2(value)
    }

    #[inline]
    pub unsafe fn hours_style(self) -> JSDurationFormat_FieldStyle { self.base.get_BitField_FieldStyle_10_3() }

    #[inline]
    pub unsafe fn with_hours_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.with_BitField_FieldStyle_10_3(value)
    }

    #[inline]
    pub unsafe fn minutes_style(self) -> JSDurationFormat_FieldStyle { self.base.get_BitField_FieldStyle_13_3() }

    #[inline]
    pub unsafe fn with_minutes_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.with_BitField_FieldStyle_13_3(value)
    }

    #[inline]
    pub unsafe fn seconds_style(self) -> JSDurationFormat_FieldStyle { self.base.get_BitField_FieldStyle_16_3() }

    #[inline]
    pub unsafe fn with_seconds_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.with_BitField_FieldStyle_16_3(value)
    }

    #[inline]
    pub unsafe fn milliseconds_style(self) -> JSDurationFormat_FieldStyle { self.base.get_BitField_FieldStyle_19_3() }

    #[inline]
    pub unsafe fn with_milliseconds_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.with_BitField_FieldStyle_19_3(value)
    }

    #[inline]
    pub unsafe fn microseconds_style(self) -> JSDurationFormat_FieldStyle { self.base.get_BitField_FieldStyle_22_3() }

    #[inline]
    pub unsafe fn with_microseconds_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.with_BitField_FieldStyle_22_3(value)
    }

    #[inline]
    pub unsafe fn nanoseconds_style(self) -> JSDurationFormat_FieldStyle { self.base.get_BitField_FieldStyle_25_3() }

    #[inline]
    pub unsafe fn with_nanoseconds_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.with_BitField_FieldStyle_25_3(value)
    }

    #[inline]
    pub unsafe fn separator(self) -> JSDurationFormat_Separator { self.base.get_BitField_Separator_28_2() }

    #[inline]
    pub unsafe fn with_separator(self, value: JSDurationFormat_Separator) -> Self {
        self.base.with_BitField_Separator_28_2(value)
    }
}

impl JSDurationFormat {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
