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
use crate::include::v8_internal::{KB, kIcuLocaleTag, kIcuLocalizedNumberFormatterTag};
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__math::exponential_functions::pow_rtf80_i32_0;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_ListFormatter;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_af2b};
use crate::lib::__utility::pair::pair_const_string_const_string;
use crate::lib::__vector::vector::{vector_Part, vector_UnicodeString, vector_string, vector_vector_Part};
use crate::lib::array::{__Cr_array_b7f31, array_string_view_3, array_string_view_4, array_string_view_5};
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
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_FAILURE, U_SUCCESS, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::dtfmtsym::DateFormatSymbols;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::{FormattedNumber, FormattedNumber_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{
    ConstrainedFieldPosition, FormattedValue, FormattedValue_vtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::FormattedList;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::{
    FractionPrecision, IntegerWidth, LocalizedNumberFormatter, NumberFormatterSettings, Scale,
    UnlocalizedNumberFormatter,
};
use crate::lib::third_party::icu::source::i18n::unicode::uformattedvalue::UFIELD_CATEGORY_LIST;
use crate::lib::third_party::icu::source::i18n::unicode::ulistformatter::{
    ULISTFMT_ELEMENT_FIELD, ULISTFMT_TYPE_UNITS, ULISTFMT_WIDTH_NARROW, ULISTFMT_WIDTH_SHORT, ULISTFMT_WIDTH_WIDE,
    UListFormatterWidth,
};
use crate::lib::third_party::icu::source::i18n::unicode::unumberformatter::{
    UNUM_SIGN_NEVER, UNUM_UNIT_WIDTH_FULL_NAME, UNUM_UNIT_WIDTH_NARROW, UNUM_UNIT_WIDTH_SHORT, UNumberUnitWidth,
};
use crate::lib::third_party::icu::source::i18n::unicode::unumberoptions::{
    UNUM_GROUPING_OFF, UNUM_ROUND_DOWN, UNUM_ROUND_HALFUP,
};
use crate::opaque::__value_type_const_string_const_string;
use crate::src::base::bit_field::{
    BitField_CallFeedbackContent_2_1, BitField_Display_4_1, BitField_Display_5_1, BitField_Display_6_1,
    BitField_Display_7_1, BitField_Display_8_1, BitField_Display_9_1, BitField_DisposableStackState_0_1,
    BitField_FieldStyle_10_3, BitField_FieldStyle_13_3, BitField_FieldStyle_16_3, BitField_FieldStyle_19_3,
    BitField_FieldStyle_22_3, BitField_FieldStyle_25_3, BitField_FieldStyle_6_2, BitField_FieldStyle_8_2,
    BitField_LanguageDisplay_3_1, BitField_Separator_28_2, BitField_SideEffectType_2_2, BitField_SideEffectType_4_2,
    BitField_i32_0_2, BitField_i32_10_4, DisposeHintBit, base_kShift_0b8df, base_kShift_148a0, base_kShift_185f4,
    base_kShift_1b599, base_kShift_20d63, base_kShift_21828, base_kShift_26d4c, base_kShift_2d3a5, base_kShift_41d33,
    base_kShift_55e82, base_kShift_65137, base_kShift_6949d, base_kShift_a1b38, base_kShift_aba77, base_kShift_c1c55,
    base_kShift_e82a8, base_kShift_f0bc7,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{ShouldThrow, allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__memory::shared_ptr::make_shared_4656;
use crate::src::copies::lib::array::{to_array_const_string_view_2, to_array_const_string_view_4};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, direct_handle_Smi};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, Intl_MatcherOption, Intl_ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_temporal_helpers::DurationRecord;
use crate::src::objects::js_temporal_objects::ToTemporalDurationAsRecord;
use crate::src::objects::managed::{Managed, Managed_Ptr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{GetNumberOption, GetOptionsObject, GetStringOption_span_const_string_view};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::third_party::libc__::src::src::string::to_string_isize;

impl JSDurationFormat {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn style_flags(this: *const Self) -> JSDurationFormat_StyleFlags {
        (*this).style_flags_.internal_load_const_fdc59()
    }

    #[inline]
    pub unsafe fn set_style_flags(this: *mut Self, value: JSDurationFormat_StyleFlags) {
        SmiBitFieldMember::<JSDurationFormat_StyleFlags>::store_StyleFlags(&raw mut (*this).style_flags_, value);
    }

    #[inline]
    pub unsafe fn display_flags(this: *const Self) -> JSDurationFormat_DisplayFlags {
        (*this).display_flags_.internal_load_const_09f4c()
    }

    #[inline]
    pub unsafe fn set_display_flags(this: *mut Self, value: JSDurationFormat_DisplayFlags) {
        SmiBitFieldMember::<JSDurationFormat_DisplayFlags>::store_DisplayFlags(&raw mut (*this).display_flags_, value);
    }

    #[inline]
    pub unsafe fn icu_locale(this: *const Self) -> internal_Tagged_c3d49<Managed<Locale>> {
        internal_Cast_T_SourceLocation_520_d1ea1::<Foreign, Managed<Locale>>(
            (*this).icu_locale_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_locale(
        this: *mut Self,
        value: internal_Tagged_c3d49<Managed<Locale>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_locale_,
            &raw mut (*this).base.base.base,
            <internal_Tagged_c3d49<Foreign>>::internal_new_T_768_2b277::<Managed<Locale>>(value),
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
        let v = Self::display_flags(this).fractional_digits();
        v
    }

    #[inline]
    pub unsafe fn icu_number_formatter(this: *const Self) -> internal_Tagged_c3d49<Managed<LocalizedNumberFormatter>> {
        internal_Cast_T_SourceLocation_520_d1ea1::<Foreign, Managed<LocalizedNumberFormatter>>(
            (*this).icu_number_formatter_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_number_formatter(
        this: *mut Self,
        value: internal_Tagged_c3d49<Managed<LocalizedNumberFormatter>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_number_formatter_,
            &raw mut (*this).base.base.base,
            <internal_Tagged_c3d49<Foreign>>::internal_new_T_768_2b277::<Managed<LocalizedNumberFormatter>>(value),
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
    ],
});

pub static kLongShortNarrowNumericStrings: rt::Const<array_string_view_4> = rt::Const::new(array_string_view_4 {
    __elems_: [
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
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"numeric".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ],
});

pub static kLongShortNarrowNumeric2DigitStrings: rt::Const<array_string_view_5> = rt::Const::new(array_string_view_5 {
    __elems_: [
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
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"numeric".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"2-digit".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ],
});

pub static kLongShortNarrowEnums: rt::Const<initializer_list<i32>> = rt::Const::new(initializer_list::<i32> {
    __begin_: kLongShortNarrowEnums_value.p() as *const JSDurationFormat_FieldStyle,
    __size_: 3,
});

pub static kLongShortNarrowEnums_value: rt::Const<[JSDurationFormat_FieldStyle; 3]> = rt::Const::new([
    js_duration_format_field_style::kLong,
    js_duration_format_field_style::kShort,
    js_duration_format_field_style::kNarrow,
]);

pub static kLongShortNarrowNumericEnums: rt::Const<initializer_list<i32>> = rt::Const::new(initializer_list::<i32> {
    __begin_: kLongShortNarrowNumericEnums_value.p() as *const JSDurationFormat_FieldStyle,
    __size_: 4,
});

pub static kLongShortNarrowNumericEnums_value: rt::Const<[JSDurationFormat_FieldStyle; 4]> = rt::Const::new([
    js_duration_format_field_style::kLong,
    js_duration_format_field_style::kShort,
    js_duration_format_field_style::kNarrow,
    js_duration_format_field_style::kNumeric,
]);

pub static kLongShortNarrowNumeric2DigitEnums: rt::Const<initializer_list<i32>> =
    rt::Const::new(initializer_list::<i32> {
        __begin_: kLongShortNarrowNumeric2DigitEnums_value.p() as *const JSDurationFormat_FieldStyle,
        __size_: 5,
    });

pub static kLongShortNarrowNumeric2DigitEnums_value: rt::Const<[JSDurationFormat_FieldStyle; 5]> = rt::Const::new([
    js_duration_format_field_style::kLong,
    js_duration_format_field_style::kShort,
    js_duration_format_field_style::kNarrow,
    js_duration_format_field_style::kNumeric,
    js_duration_format_field_style::k2Digit,
]);

pub unsafe fn GetDurationUnitOptions(
    isolate: *mut Isolate,
    unit: Unit,
    unit_string: DirectHandle<String_>,
    display_field: DirectHandle<String_>,
    options: DirectHandle<JSReceiver>,
    base_style: JSDurationFormat_Style,
    value_strings: span_const_string_view,
    value_enums: __Cr_span_af3c9<i32, *const i32>,
    digital_base: JSDurationFormat_FieldStyle,
    prev_style: JSDurationFormat_FieldStyle,
) -> Maybe<DurationUnitOptions> {
    let method_name: *const i8 = c"Intl.DurationFormat".as_ptr();
    let mut style: JSDurationFormat_FieldStyle = 0;
    // 1. Let style be ? GetOption(options, unit, "string", stylesList,
    // undefined).
    if !Maybe::<i32>::v8_To_T_const_78c1d(
        &GetStringOption_span_const_string_view(
            isolate,
            options,
            unit_string,
            method_name,
            value_strings,
            value_enums,
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_duration_format_field_style::kUndefined),
        ),
        &raw mut style,
    ) {
        return Maybe::<DurationUnitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 2. Let displayDefault be "always".
    let mut display_default = js_duration_format_display::kAlways;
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
            // b. Else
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
                // iii. Else,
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
    if !Maybe::<i32>::v8_To_T_const_78c1d(
        &GetStringOption_span_const_string_view(
            isolate,
            options,
            display_field,
            method_name,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"auto".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"always".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<2>(&__Cr_array_b7f31::<i32, 2> {
                __elems_: [js_duration_format_display::kAuto, js_duration_format_display::kAlways],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(display_default),
        ),
        &raw mut display,
    ) {
        return Maybe::<DurationUnitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 7. If display is "always" and style is "fractional", then
    if display == js_duration_format_display::kAlways && style == js_duration_format_field_style::kFractional {
        // a. Throw a RangeError exception.
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_MessageTemplate_T_T_1090::<InternalizedString, JSReceiver>(
                    Isolate::factory(isolate),
                    message_template::kInvalid,
                    FactoryBase::<Factory>::internal_object_string_4e092(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    options,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<DurationUnitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 8. If prevStyle is "fractional", then
    if prev_style == js_duration_format_field_style::kFractional {
        // a. If style is not "fractional", then
        if style != js_duration_format_field_style::kFractional {
            // i. Throw a RangeError exception.
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_MessageTemplate_T_T_1090::<InternalizedString, JSReceiver>(
                        Isolate::factory(isolate),
                        message_template::kInvalid,
                        FactoryBase::<Factory>::internal_object_string_4e092(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                        options,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<DurationUnitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
        }
    }
    // 7. If prevStyle is "numeric" or "2-digit", then
    if prev_style == js_duration_format_field_style::kNumeric || prev_style == js_duration_format_field_style::k2Digit {
        // a. If style is not "fractional", "numeric" or "2-digit", then
        if style != js_duration_format_field_style::kFractional
            && style != js_duration_format_field_style::kNumeric
            && style != js_duration_format_field_style::k2Digit
        {
            // i. Throw a RangeError exception.
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_MessageTemplate_T_T_1090::<InternalizedString, JSReceiver>(
                        Isolate::factory(isolate),
                        message_template::kInvalid,
                        FactoryBase::<Factory>::internal_object_string_4e092(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                        options,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<DurationUnitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
        }
        // b. If unit is "minutes" or "seconds", then
        if unit == unit::kMinutes || unit == unit::kSeconds {
            // i. Set style to "2-digit".
            style = js_duration_format_field_style::k2Digit;
        }
    }
    // 8. Return the Record { [[Style]]: style, [[Display]]: display }.
    v8_Just_T_148_b0ff5::<DurationUnitOptions>(DurationUnitOptions { style, display })
}

pub unsafe fn GetSeparator(l: *const Locale) -> JSDurationFormat_Separator {
    let mut status = U_ZERO_ERROR;
    rt::local!(sym, DateFormatSymbols);
    ctor_Locale_ref_UErrorCode_ref(sym, l, &raw mut status);
    let _sym = rt::guard(sym);
    if U_FAILURE(status) != 0 {
        return js_duration_format_separator::kColon;
    }
    rt::local!(sep, UnicodeString);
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
        // By default, or if we get anything else, just use ':'.
        _ => js_duration_format_separator::kColon,
    }
}

impl JSDurationFormat {
    /// Creates duration format object with properties derived from input
    /// locales and options.
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<Self> {
        let stack_check = StackLimitCheck::new(isolate);
        if StackLimitCheck::JsHasOverflowed(&raw const stack_check, (16 * KB) as usize) {
            Isolate::StackOverflow(isolate);
            return MaybeDirectHandle::<Self>::new();
        }
        let factory = Isolate::factory(isolate);
        // 3. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        let mut requested_locales = vector_string::new();
        let _requested_locales = rt::guard(&raw mut requested_locales);
        if {
            rt::temp!(t_1, Maybe<vector_string>);
            Intl::CanonicalizeLocaleList(t_1.p(), isolate, locales, false);
            !Maybe::<vector_string>::To_vector_string_ptr(t_1.live(), &raw mut requested_locales)
        } {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let options be ? GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !GetOptionsObject(isolate, input_options, method_name).internal_To_T_const_289_0bbc7(&raw mut options) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        let mut matcher: Intl_MatcherOption = 0;
        if !Maybe::<i32>::v8_To_T_const_78c1d(&Intl::GetLocaleMatcher(isolate, options, method_name), &raw mut matcher)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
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
        rt::local!(numbering_system_str, basic_string<i8>);
        <basic_string<i8>>::ctor(numbering_system_str);
        let _numbering_system_str = rt::guard(numbering_system_str);
        let mut get = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &Intl::GetNumberingSystem_Isolate_ptr(isolate, options, method_name, numbering_system_str),
            &raw mut get,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let opt be the Record { [[localeMatcher]]: matcher, [[nu]]:
        // numberingSystem }.
        // 9. Let r be ResolveLocale(%DurationFormat%.[[AvailableLocales]],
        // requestedLocales, opt, %DurationFormat%.[[RelevantExtensionKeys]],
        // %DurationFormat%.[[LocaleData]]).
        rt::local!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_4, [basic_string<i8>; 1]);
            rt::temp!(t_3, set_string);
            rt::temp!(t_2, Maybe<Intl_ResolvedLocale>);
            Intl::ResolveLocale(
                t_2.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                        t_3.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                <basic_string<i8>>::ctor_0(
                                    t_4.p() as *mut basic_string<i8>,
                                    c"nu".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_4.live()
                            } as *const basic_string<i8>,
                            __size_: 1,
                        },
                        rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                    );
                    t_3.live()
                },
            );
            !Maybe::<Intl_ResolvedLocale>::To_ResolvedLocale_ptr(t_2.live(), r)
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
        // 10. Let locale be r.[[locale]].
        rt::local!(r_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(r_locale, &raw const (*r).icu_locale);
        let _r_locale = rt::guard(r_locale);
        let mut status = U_ZERO_ERROR;
        // 11. Set durationFormat.[[Locale]] to locale.
        // 12. Set durationFormat.[[NumberingSystem]] to r.[[nu]].
        if get {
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
                    r_locale,
                    {
                        rt::local!(v_6, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_6, c"nu".as_ptr());
                        *v_6
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, r_locale);
        let _icu_locale = rt::guard(icu_locale);
        if get && Intl::IsValidNumberingSystem(numbering_system_str) {
            setUnicodeKeywordValue(
                r_locale,
                {
                    rt::local!(v_7, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_7, c"nu".as_ptr());
                    *v_7
                },
                StringPiece::new_string_ref(numbering_system_str),
                &raw mut status,
            );
        }
        rt::local!(numbering_system, basic_string<i8>);
        Intl::GetNumberingSystem(numbering_system, r_locale);
        let _numbering_system = rt::guard(numbering_system);
        let separator = GetSeparator(r_locale);
        // 13. Let style be ? GetOption(options, "style", "string", « "long", "short",
        // "narrow", "digital" », "long").
        let mut style: JSDurationFormat_Style = 0;
        if !Maybe::<i32>::v8_To_T_const_78c1d(
            &GetStringOption_span_const_string_view(
                isolate,
                options,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_style_string_b38fd(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                method_name,
                span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"digital".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                ])),
                __Cr_span_af3c9::<i32, *const i32>::new_T_461::<4>(&__Cr_array_b7f31::<i32, 4> {
                    __elems_: [
                        js_duration_format_style::kLong,
                        js_duration_format_style::kShort,
                        js_duration_format_style::kNarrow,
                        js_duration_format_style::kDigital,
                    ],
                }),
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_duration_format_style::kShort),
            ),
            &raw mut style,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 14. Set durationFormat.[[Style]] to style.
        // 15. Set durationFormat.[[DataLocale]] to r.[[dataLocale]].
        let managed_locale = Managed::<Locale>::From(
            isolate,
            0,
            <shared_ptr<Locale>>::new_Locale_0(icu_78_clone_const_19204(icu_locale)),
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
        // #table-durationformat
        // Table 3: Internal slots and property names of DurationFormat instances
        // relevant to Intl.DurationFormat constructor
        // [[YearsStyle]] [[YearsDisplay]] "years" « "long", "short",
        // "narrow" » "short"
        if !Maybe::<DurationUnitOptions>::v8_To_T_const_78c1d(
            &GetDurationUnitOptions(
                isolate,
                unit::kYears,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_years_string_9a6de(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_yearsDisplay_string_ac8eb(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                span_const_string_view::new_T_461::<3>(kLongShortNarrowStrings.p()),
                __Cr_span_af3c9::<i32, *const i32>::new_initializer_list_FieldStyle_ref(*kLongShortNarrowEnums.p()),
                js_duration_format_field_style::kShort,
                js_duration_format_field_style::kUndefined,
            ),
            &raw mut years_option,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // [[MonthsStyle]] [[MonthsDisplay]] "months" « "long",
        // "short", "narrow" » "short"
        if !Maybe::<DurationUnitOptions>::v8_To_T_const_78c1d(
            &GetDurationUnitOptions(
                isolate,
                unit::kMonths,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_months_string_69e10(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_monthsDisplay_string_04c17(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                span_const_string_view::new_T_461::<3>(kLongShortNarrowStrings.p()),
                __Cr_span_af3c9::<i32, *const i32>::new_initializer_list_FieldStyle_ref(*kLongShortNarrowEnums.p()),
                js_duration_format_field_style::kShort,
                years_option.style,
            ),
            &raw mut months_option,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // [[WeeksStyle]] [[WeeksDisplay]] "weeks" « "long", "short",
        // "narrow" » "short"
        if !Maybe::<DurationUnitOptions>::v8_To_T_const_78c1d(
            &GetDurationUnitOptions(
                isolate,
                unit::kWeeks,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_weeks_string_f341a(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_weeksDisplay_string_b0163(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                span_const_string_view::new_T_461::<3>(kLongShortNarrowStrings.p()),
                __Cr_span_af3c9::<i32, *const i32>::new_initializer_list_FieldStyle_ref(*kLongShortNarrowEnums.p()),
                js_duration_format_field_style::kShort,
                months_option.style,
            ),
            &raw mut weeks_option,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // [[DaysStyle]] [[DaysDisplay]] "days" « "long", "short", "narrow" »
        // "short"
        if !Maybe::<DurationUnitOptions>::v8_To_T_const_78c1d(
            &GetDurationUnitOptions(
                isolate,
                unit::kDays,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_days_string_df867(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_daysDisplay_string_e621d(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                span_const_string_view::new_T_461::<3>(kLongShortNarrowStrings.p()),
                __Cr_span_af3c9::<i32, *const i32>::new_initializer_list_FieldStyle_ref(*kLongShortNarrowEnums.p()),
                js_duration_format_field_style::kShort,
                weeks_option.style,
            ),
            &raw mut days_option,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // [[HoursStyle]] [[HoursDisplay]] "hours" « "long", "short",
        // "narrow", "numeric", "2-digit" » "numeric"
        if !Maybe::<DurationUnitOptions>::v8_To_T_const_78c1d(
            &GetDurationUnitOptions(
                isolate,
                unit::kHours,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_hours_string_be513(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_hoursDisplay_string_81e4c(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                span_const_string_view::new_T_461::<5>(kLongShortNarrowNumeric2DigitStrings.p()),
                __Cr_span_af3c9::<i32, *const i32>::new_initializer_list_FieldStyle_ref(
                    *kLongShortNarrowNumeric2DigitEnums.p(),
                ),
                js_duration_format_field_style::kNumeric,
                days_option.style,
            ),
            &raw mut hours_option,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // [[MinutesStyle]] [[MinutesDisplay]] "minutes" « "long",
        // "short", "narrow", "numeric", "2-digit" » "numeric"
        if !Maybe::<DurationUnitOptions>::v8_To_T_const_78c1d(
            &GetDurationUnitOptions(
                isolate,
                unit::kMinutes,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_minutes_string_76c04(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_minutesDisplay_string_3b6bc(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                span_const_string_view::new_T_461::<5>(kLongShortNarrowNumeric2DigitStrings.p()),
                __Cr_span_af3c9::<i32, *const i32>::new_initializer_list_FieldStyle_ref(
                    *kLongShortNarrowNumeric2DigitEnums.p(),
                ),
                js_duration_format_field_style::kNumeric,
                hours_option.style,
            ),
            &raw mut minutes_option,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // [[SecondsStyle]] [[SecondsDisplay]] "seconds" « "long",
        // "short", "narrow", "numeric", "2-digit" »
        if !Maybe::<DurationUnitOptions>::v8_To_T_const_78c1d(
            &GetDurationUnitOptions(
                isolate,
                unit::kSeconds,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_seconds_string_f6e82(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_secondsDisplay_string_437b8(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                span_const_string_view::new_T_461::<5>(kLongShortNarrowNumeric2DigitStrings.p()),
                __Cr_span_af3c9::<i32, *const i32>::new_initializer_list_FieldStyle_ref(
                    *kLongShortNarrowNumeric2DigitEnums.p(),
                ),
                js_duration_format_field_style::kNumeric,
                minutes_option.style,
            ),
            &raw mut seconds_option,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // [[MillisecondsStyle]] [[MillisecondsDisplay]] "milliseconds" «
        // "long", "short", "narrow", "numeric" » "numeric"
        if !Maybe::<DurationUnitOptions>::v8_To_T_const_78c1d(
            &GetDurationUnitOptions(
                isolate,
                unit::kMilliseconds,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_milliseconds_string_ad944(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_millisecondsDisplay_string_890cb(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                options,
                style,
                span_const_string_view::new_T_461::<4>(kLongShortNarrowNumericStrings.p()),
                __Cr_span_af3c9::<i32, *const i32>::new_initializer_list_FieldStyle_ref(
                    *kLongShortNarrowNumericEnums.p(),
                ),
                js_duration_format_field_style::kNumeric,
                seconds_option.style,
            ),
            &raw mut milliseconds_option,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // [[MicrosecondsStyle]] [[MicrosecondsDisplay]] "microseconds" «
        // "long", "short", "narrow", "numeric" » "numeric"
        if !Maybe::<DurationUnitOptions>::v8_To_T_const_78c1d(
            &GetDurationUnitOptions(
                isolate,
                unit::kMicroseconds,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_microseconds_string_d94e2(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_microsecondsDisplay_string_164ec(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                options,
                style,
                span_const_string_view::new_T_461::<4>(kLongShortNarrowNumericStrings.p()),
                __Cr_span_af3c9::<i32, *const i32>::new_initializer_list_FieldStyle_ref(
                    *kLongShortNarrowNumericEnums.p(),
                ),
                js_duration_format_field_style::kNumeric,
                milliseconds_option.style,
            ),
            &raw mut microseconds_option,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // [[NanosecondsStyle]] [[NanosecondsDisplay]] "nanoseconds" «
        // "long", "short", "narrow", "numeric" » "numeric"
        if !Maybe::<DurationUnitOptions>::v8_To_T_const_78c1d(
            &GetDurationUnitOptions(
                isolate,
                unit::kNanoseconds,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_nanoseconds_string_a0ec9(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_nanosecondsDisplay_string_727c7(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                options,
                style,
                span_const_string_view::new_T_461::<4>(kLongShortNarrowNumericStrings.p()),
                __Cr_span_af3c9::<i32, *const i32>::new_initializer_list_FieldStyle_ref(
                    *kLongShortNarrowNumericEnums.p(),
                ),
                js_duration_format_field_style::kNumeric,
                microseconds_option.style,
            ),
            &raw mut nanoseconds_option,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 18. Set durationFormat.[[FractionalDigits]] to ? GetNumberOption(options,
        // "fractionalDigits", 0, 9, undefined).
        let mut fractional_digits: i32 = 0;
        if !Maybe::<i32>::v8_To_T_const_78c1d(
            &GetNumberOption(
                isolate,
                options,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_fractionalDigits_string_70245(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                0,
                9,
                Self::kUndefinedFractionalDigits as i32,
            ),
            &raw mut fractional_digits,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        rt::local!(fmt, LocalizedNumberFormatter);
        {
            rt::temp!(t_9, UnlocalizedNumberFormatter);
            rt::temp!(t_8, UnlocalizedNumberFormatter);
            number_roundingMode_UNumberFormatRoundingMode_daca7(
                t_8.p(),
                {
                    *t_9.p() = rt::zeroed!(UnlocalizedNumberFormatter);
                    UnlocalizedNumberFormatter::ctor(t_9.p());
                    t_9.live()
                } as *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
                UNUM_ROUND_HALFUP,
            );
            number_locale_Locale_ref_e3f7c(fmt, t_8.live(), icu_locale);
        }
        let _fmt = rt::guard(fmt);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(numbering_system)
            && !op_eq_i8_char_traits_i8_allocator_i8(numbering_system, c"latn".as_ptr())
        {
            {
                rt::temp!(t_10, LocalizedNumberFormatter);
                number_adoptSymbols_NumberingSystem_ptr_const_25906(
                    t_10.p(),
                    fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                    createInstanceByName(<basic_string<i8>>::__Cr_c_str_const_e0295(numbering_system), &raw mut status),
                );
                op_assign_LocalizedNumberFormatter_ref(fmt, t_10.live());
            }
        }
        let managed_number_formatter = Managed::<LocalizedNumberFormatter>::From_shared_ptr_LocalizedNumberFormatter(
            isolate,
            0,
            make_shared_4656(fmt),
            allocation_type::kYoung,
        );
        // 19. Return durationFormat.
        let duration_format =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewFastOrSlowJSObjectFromMap(factory, map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_style_flags(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            JSDurationFormat_StyleFlags::new(0),
        );
        Self::set_display_flags(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            JSDurationFormat_DisplayFlags::new(0),
        );
        Self::set_style(duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(), style);
        Self::set_years_style(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            years_option.style,
        );
        Self::set_months_style(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            months_option.style,
        );
        Self::set_weeks_style(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            weeks_option.style,
        );
        Self::set_days_style(duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(), days_option.style);
        Self::set_hours_style(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            hours_option.style,
        );
        Self::set_minutes_style(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            minutes_option.style,
        );
        Self::set_seconds_style(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            seconds_option.style,
        );
        Self::set_milliseconds_style(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            milliseconds_option.style,
        );
        Self::set_microseconds_style(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            microseconds_option.style,
        );
        Self::set_nanoseconds_style(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            nanoseconds_option.style,
        );
        Self::set_separator(duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(), separator);
        Self::set_years_display(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            years_option.display,
        );
        Self::set_months_display(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            months_option.display,
        );
        Self::set_weeks_display(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            weeks_option.display,
        );
        Self::set_days_display(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            days_option.display,
        );
        Self::set_hours_display(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            hours_option.display,
        );
        Self::set_minutes_display(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            minutes_option.display,
        );
        Self::set_seconds_display(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            seconds_option.display,
        );
        Self::set_milliseconds_display(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            milliseconds_option.display,
        );
        Self::set_microseconds_display(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            microseconds_option.display,
        );
        Self::set_nanoseconds_display(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            nanoseconds_option.display,
        );
        Self::set_fractional_digits(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            fractional_digits,
        );
        Self::set_icu_locale(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_locale.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_number_formatter(
            duration_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_number_formatter.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::<Self>::new_T_259::<Self>(duration_format)
    }
}

pub unsafe fn StyleToString(isolate: *mut Isolate, style: JSDurationFormat_Style) -> DirectHandle<String_> {
    match style {
        js_duration_format_style::kLong => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_long_string_3756f(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_duration_format_style::kShort => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_short_string_8b845(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_duration_format_style::kNarrow => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_narrow_string_dcee5(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_duration_format_style::kDigital => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_digital_string_de6b4(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        _ => {}
    }
    // Avoid undefined behavior for enum values not handled by the exhaustive
    // switch, since they're read from inside the sandbox.
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn StyleToString_FieldStyle(
    isolate: *mut Isolate,
    style: JSDurationFormat_FieldStyle,
) -> DirectHandle<String_> {
    match style {
        js_duration_format_field_style::kLong => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_long_string_3756f(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_duration_format_field_style::kShort => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_short_string_8b845(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_duration_format_field_style::kNarrow => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_narrow_string_dcee5(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_duration_format_field_style::kNumeric => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_numeric_string_fa658(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_duration_format_field_style::k2Digit => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_two_digit_string_98f1e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_duration_format_field_style::kFractional => {
            // Step 3 in Intl.DurationFormat.prototype.resolvedOptions ( )
            // e. If v is "fractional", then
            // ii. Set v to "numeric".
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_numeric_string_fa658(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_duration_format_field_style::kUndefined => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    // Avoid undefined behavior for enum values not handled by the exhaustive
    // switch, since they're read from inside the sandbox.
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn DisplayToString(isolate: *mut Isolate, display: JSDurationFormat_Display) -> DirectHandle<String_> {
    match display {
        js_duration_format_display::kAuto => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_auto_string_dedf1(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_duration_format_display::kAlways => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_always_string_57900(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        _ => {}
    }
    // Avoid undefined behavior for enum values not handled by the exhaustive
    // switch, since they're read from inside the sandbox.
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSDurationFormat {
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, format: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        let options = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale: DirectHandle<String_> = {
            rt::temp!(t_3, Managed_Ptr<Locale>);
            rt::temp!(t_2, Maybe<basic_string<i8>>);
            rt::temp!(t_1, basic_string<i8>);
            Maybe::<basic_string<i8>>::v8_FromJust_7221e(t_1.p(), {
                Intl::ToLanguageTag(
                    t_2.p(),
                    Managed_Ptr::<Locale>::op_deref({
                        *t_3.p() = Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                            Self::icu_locale(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                        );
                        t_3.live()
                    }),
                );
                t_2.live()
            });
            DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    factory as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()),
                    allocation_type::kYoung,
                ),
            )
        };
        let mut status = U_ZERO_ERROR;
        rt::local!(skeleton, UnicodeString);
        toSkeleton(
            skeleton,
            Managed_Ptr::<LocalizedNumberFormatter>::op_arrow(
                &mut rt::scoped(Managed::<LocalizedNumberFormatter>::ptr::<{ kIcuLocalizedNumberFormatterTag }>(
                    Self::icu_number_formatter(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ))
                .0,
            ) as *const NumberFormatterSettings<LocalizedNumberFormatter>,
            &raw mut status,
        );
        let _skeleton = rt::guard(skeleton);
        let mut numbering_system = DirectHandle::<String_>::new();
        rt::check!(!{
            rt::temp!(t_4, UnicodeString);
            JSNumberFormat::NumberingSystemFromSkeleton(t_4.p(), skeleton);
            !Intl::ToString(isolate, t_4.live()).internal_ToHandle_T_const_35_257d1(&raw mut numbering_system)
        }, V8_Fatal, c"Intl::ToString(isolate, JSNumberFormat::NumberingSystemFromSkeleton(skeleton)) .ToHandle(&numbering_system)");
        let mut created = false;
        // #table-durationformat-resolvedoptions-properties
        // Table 4: Resolved Options of DurationFormat Instances
        // [[Locale]] "locale"
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_locale_string_a0be2(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(locale),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        // [[NumberingSystem]] "numberingSystem"
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_numberingSystem_string_b1c4d(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(numbering_system),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        // [[Style]] "style"
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_style_string_b38fd(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(StyleToString(
                    isolate,
                    Self::style(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_years_string_9a6de(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(StyleToString_FieldStyle(
                    isolate,
                    Self::years_style(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_yearsDisplay_string_ac8eb(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DisplayToString(
                    isolate,
                    Self::years_display(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_months_string_69e10(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(StyleToString_FieldStyle(
                    isolate,
                    Self::months_style(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_monthsDisplay_string_04c17(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DisplayToString(
                    isolate,
                    Self::months_display(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_weeks_string_f341a(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(StyleToString_FieldStyle(
                    isolate,
                    Self::weeks_style(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_weeksDisplay_string_b0163(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DisplayToString(
                    isolate,
                    Self::weeks_display(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_days_string_df867(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(StyleToString_FieldStyle(
                    isolate,
                    Self::days_style(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_daysDisplay_string_e621d(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DisplayToString(
                    isolate,
                    Self::days_display(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_hours_string_be513(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(StyleToString_FieldStyle(
                    isolate,
                    Self::hours_style(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_hoursDisplay_string_81e4c(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DisplayToString(
                    isolate,
                    Self::hours_display(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_minutes_string_76c04(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(StyleToString_FieldStyle(
                    isolate,
                    Self::minutes_style(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_minutesDisplay_string_3b6bc(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DisplayToString(
                    isolate,
                    Self::minutes_display(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_seconds_string_f6e82(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(StyleToString_FieldStyle(
                    isolate,
                    Self::seconds_style(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_secondsDisplay_string_437b8(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DisplayToString(
                    isolate,
                    Self::seconds_display(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_milliseconds_string_ad944(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(StyleToString_FieldStyle(
                    isolate,
                    Self::milliseconds_style(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_millisecondsDisplay_string_890cb(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DisplayToString(
                    isolate,
                    Self::milliseconds_display(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_microseconds_string_d94e2(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(StyleToString_FieldStyle(
                    isolate,
                    Self::microseconds_style(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_microsecondsDisplay_string_164ec(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DisplayToString(
                    isolate,
                    Self::microseconds_display(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_nanoseconds_string_a0ec9(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(StyleToString_FieldStyle(
                    isolate,
                    Self::nanoseconds_style(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_nanosecondsDisplay_string_727c7(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DisplayToString(
                    isolate,
                    Self::nanoseconds_display(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::<JSObject>::new();
        }
        rt::check!(created, V8_Fatal, c"created");
        // [[FractionalDigits]] "fractionalDigits"

        // c. If p is "fractionalDigits", then
        let fractional_digits = Self::fractional_digits(format.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // i. If v is not undefined, set v to 𝔽(v).
        if Self::kUndefinedFractionalDigits != fractional_digits as u32 {
            let fractional_digits_obj = direct_handle_Smi(Smi::FromInt(fractional_digits), isolate);
            // f. If v is not undefined, then
            // i. Perform ! CreateDataPropertyOrThrow(options, p, v).
            if !Maybe::<bool>::v8_To_T_const_78c1d(
                &JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                    isolate,
                    DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_fractionalDigits_string_70245(
                            factory as *mut FactoryBase<Factory>,
                        ),
                    ),
                    DirectHandle::<Object>::new_T_669::<Smi>(fractional_digits_obj),
                    v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
                ),
                &raw mut created,
            ) {
                return DirectHandle::<JSObject>::new();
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
    pub type_: basic_string<i8>,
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
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).type_, &raw mut (*p1).type_);
        ctor_FormattedNumber_ref(&raw mut (*this).formatted, &raw mut (*p1).formatted);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        number_dtor_26296(&raw mut (*this).formatted);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).type_);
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
    rt::local!(nfOpts, LocalizedNumberFormatter);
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
        // ii. Else,
        // 1. Perform ! CreateDataPropertyOrThrow(nfOpts, "signDisplay", "never").
        {
            rt::temp!(t_1, LocalizedNumberFormatter);
            number_sign_UNumberSignDisplay_const_3d2f1(
                t_1.p(),
                nfOpts as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                UNUM_SIGN_NEVER,
            );
            op_assign_LocalizedNumberFormatter_ref(nfOpts, t_1.live());
        }
    }
    let mut status = U_ZERO_ERROR;
    rt::local!(formatted, FormattedNumber);
    formatDouble(formatted, nfOpts, value, &raw mut status);
    let _formatted = rt::guard(formatted);
    FormattedToParts(type_, formatted, addToLast, display_negative_sign, separator, parts, strings)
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
    let mut status = U_ZERO_ERROR;
    rt::local!(unit_string, UnicodeString);
    ((**(formatted as *const *const FormattedNumber_vtable)).toString)(unit_string, formatted, &raw mut status);
    let _unit_string = rt::guard(unit_string);
    let mut p = rt::room!(Part);
    p.part_type = Part::kFormatted;
    <basic_string<i8>>::ctor_0(&raw mut p.type_, type_, rt::zeroed!(allocator<i8>));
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
            <basic_string<i8>>::ctor(&raw mut s.type_);
            ctor_FormattedNumber_ref(&raw mut s.formatted, &raw mut dummy);
            let _s = rt::guard(&raw mut s);
            vector_Part::push_back_Part_ref(vector_vector_Part::back(parts), &raw mut s);
            vector_Part::push_back_Part_ref(vector_vector_Part::back(parts), &raw mut p);
        }
        return display_negative_sign;
    }
    vector_UnicodeString::__Cr_push_back_UnicodeString_ref_9754d(strings, unit_string);
    if !parts.is_null() {
        let mut v = vector_Part::new();
        let _v = rt::guard(&raw mut v);
        vector_Part::push_back_Part_ref(&raw mut v, &raw mut p);
        vector_vector_Part::__Cr_push_back_T_5c91b(parts, &raw mut v);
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
            rt::temp!(t_1, LocalizedNumberFormatter);
            number_grouping_UNumberGroupingStrategy_const_a1359(
                t_1.p(),
                fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>,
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
        rt::temp!(t_3, LocalizedNumberFormatter);
        rt::temp!(t_2, LocalizedNumberFormatter);
        unitWidth(
            t_2.p(),
            {
                number_unit_MeasureUnit_ref_const_7974c(
                    t_3.p(),
                    fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                    unit,
                );
                t_3.live()
            } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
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

/// To format seconds/milliseconds/microseconds with high precision, the values
/// to be formatted are passed in three fields as value = integer * 10^powerOfTen
/// + nanoseconds This allow we pass in the information as large as 2^63 seconds,
/// which is more than the required 2^53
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
    rt::local!(nfOpts, LocalizedNumberFormatter);
    number_ctor_LocalizedNumberFormatter_ref_e0363(nfOpts, fmt);
    let _nfOpts = rt::guard(nfOpts);
    // i. If displayNegativeSign is true, then
    if display_negative_sign {
        // 1. Set displayNegativeSign to false.
        display_negative_sign = false;
    } else {
        // ii. Else,
        // 1. Perform ! CreateDataPropertyOrThrow(nfOpts, "signDisplay", "never").
        {
            rt::temp!(t_1, LocalizedNumberFormatter);
            number_sign_UNumberSignDisplay_const_3d2f1(
                t_1.p(),
                nfOpts as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                UNUM_SIGN_NEVER,
            );
            op_assign_LocalizedNumberFormatter_ref(nfOpts, t_1.live());
        }
    }
    let addToLast: bool = match style {
        js_duration_format_field_style::k2Digit => {
            {
                let mut t_4 = rt::room!(IntegerWidth);
                rt::temp!(t_3, LocalizedNumberFormatter);
                rt::temp!(t_2, LocalizedNumberFormatter);
                grouping(
                    t_2.p(),
                    {
                        number_integerWidth_IntegerWidth_ref_const_6e617(
                            t_3.p(),
                            nfOpts as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                            {
                                t_4 = rt::same_bytes(zeroFillTo(2));
                                &raw const t_4
                            },
                        );
                        t_3.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    UNUM_GROUPING_OFF,
                );
                op_assign_LocalizedNumberFormatter_ref(nfOpts, t_2.live());
            }
            true
        }
        js_duration_format_field_style::kNumeric => {
            {
                rt::temp!(t_5, LocalizedNumberFormatter);
                number_grouping_UNumberGroupingStrategy_const_a1359(
                    t_5.p(),
                    nfOpts as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                    UNUM_GROUPING_OFF,
                );
                op_assign_LocalizedNumberFormatter_ref(nfOpts, t_5.live());
            }
            true
        }
        _ => {
            {
                rt::temp!(t_7, LocalizedNumberFormatter);
                rt::temp!(t_6, LocalizedNumberFormatter);
                unitWidth(
                    t_6.p(),
                    {
                        number_unit_MeasureUnit_ref_const_7974c(
                            t_7.p(),
                            nfOpts as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                            unit,
                        );
                        t_7.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    ToUNumberUnitWidth(style),
                );
                op_assign_LocalizedNumberFormatter_ref(nfOpts, t_6.live());
            }
            false
        }
    };
    // Pass in the value as int64_t and ask ICU to scale down.
    {
        rt::temp!(t_9, Scale);
        rt::temp!(t_8, LocalizedNumberFormatter);
        scale_const(t_8.p(), nfOpts as *const NumberFormatterSettings<LocalizedNumberFormatter>, {
            crate::imports::powerOfTen(t_9.p(), powerOfTen.wrapping_neg());
            t_9.live()
        });
        op_assign_LocalizedNumberFormatter_ref(nfOpts, t_8.live());
    }
    let factor = rt::f80_to_i64(pow_rtf80_i32_0(rt::f80_from_bits(0xa000000000000000, 0x4002), powerOfTen)) as isize;
    let bound: isize = rt::div(isize::MAX, factor).wrapping_sub(1);
    let mut status = U_ZERO_ERROR;
    // Use faster ICU API formatInt if the value fit the precision int64_t,
    // otherwise convert the value to string and use the slower
    // formatDecimal method.
    if (integer as i64).wrapping_abs() < bound as i64 {
        rt::local!(formatted, FormattedNumber);
        formatInt(formatted, nfOpts, nanoseconds.wrapping_add(integer.wrapping_mul(factor)), &raw mut status);
        let _formatted = rt::guard(formatted);
        rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
        FormattedToParts(type_, formatted, addToLast, display_negative_sign, separator, parts, strings);
    } else {
        rt::local!(fraction, basic_string<i8>);
        to_string_isize(fraction, if nanoseconds < 0 { nanoseconds.wrapping_neg() } else { nanoseconds });
        let _fraction = rt::guard(fraction);
        rt::local!(digits, basic_string<i8>);
        to_string_isize(digits, integer);
        let _digits = rt::guard(digits);
        // add padding '0' to form total powerOfTen digits after '.'.
        if (<basic_string<i8>>::__Cr_length_const_f9999(fraction) as i32) < powerOfTen {
            <basic_string<i8>>::append_usize_i8(
                digits,
                (powerOfTen as usize).wrapping_sub(<basic_string<i8>>::__Cr_length_const_f9999(fraction)),
                b'0' as i8,
            );
        }
        <basic_string<i8>>::append_string_ref(digits, fraction);
        rt::local!(formatted, FormattedNumber);
        formatDecimal(
            formatted,
            nfOpts,
            {
                rt::local!(v_10, StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(v_10, <basic_string<i8>>::__Cr_c_str_const_e0295(digits));
                *v_10
            },
            &raw mut status,
        );
        let _formatted_2 = rt::guard(formatted);
        rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
        FormattedToParts(type_, formatted, addToLast, display_negative_sign, separator, parts, strings);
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
                rt::temp!(t_2, LocalizedNumberFormatter);
                rt::temp!(t_1, LocalizedNumberFormatter);
                grouping(
                    t_1.p(),
                    {
                        number_integerWidth_IntegerWidth_ref_const_6e617(
                            t_2.p(),
                            fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                            {
                                t_3 = rt::same_bytes(zeroFillTo(2));
                                &raw const t_3
                            },
                        );
                        t_2.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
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
        let addToLast = maybeAddToLast && js_duration_format_field_style::kNumeric == style;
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

pub unsafe fn DisplayRequired(df: DirectHandle<JSDurationFormat>, record: *const DurationRecord) -> bool {
    // 9-h. Let displayRequired be "false".
    // 9-i. Let hoursStyle be durationFormat.[[HoursStyle]].
    // 9-j-i. If hoursStyle is "numeric" or "2-digit", then
    if JSDurationFormat::hours_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        == js_duration_format_field_style::kNumeric
        || JSDurationFormat::hours_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == js_duration_format_field_style::k2Digit
    {
        // 1. Let hoursDisplay be durationFormat.[[HoursDisplay]].
        // 2. Let hoursValue be durationFormat.[[HoursValue]].
        // 3. If hoursDisplay is "always" or hoursValue is not 0, then
        if JSDurationFormat::hours_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == js_duration_format_display::kAlways
            || (*record).time_duration.hours != 0.0
        {
            // a. Let secondsDisplay be durationFormat.[[SecondsDisplay]].
            // c. If secondsDisplay is "always" or duration.[[Second]] is not 0, or
            // duration.[[Milliseconds]] is not 0, or duration.[[Microseconds]] is not
            // 0, or duration.[[Nanoseconds]] is not 0, then
            if JSDurationFormat::seconds_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow())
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
    df: DirectHandle<JSDurationFormat>,
    fmt: *const LocalizedNumberFormatter,
    record: *const DurationRecord,
    parts: *mut vector_vector_Part,
    strings: *mut vector_UnicodeString,
) {
    let separator = JSDurationFormat::separator(df.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    // 4. Let displayNegativeSign be true.
    let mut display_negative_sign = true;
    let negative_duration = DurationRecord::Sign(record) == -1;
    {
        rt::temp!(t_3, MeasureUnit);
        rt::temp!(t_2, LocalizedNumberFormatter);
        rt::temp!(t_1, LocalizedNumberFormatter);
        display_negative_sign = OutputLongShortOrNarrow(
            c"year".as_ptr(),
            (*record).years,
            JSDurationFormat::years_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            {
                unitWidth(
                    t_1.p(),
                    {
                        number_unit_MeasureUnit_ref_const_7974c(
                            t_2.p(),
                            fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                            {
                                getYear(t_3.p());
                                t_3.live()
                            },
                        );
                        t_2.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    ToUNumberUnitWidth(JSDurationFormat::years_style(
                        df.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )),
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
        rt::temp!(t_5, LocalizedNumberFormatter);
        rt::temp!(t_4, LocalizedNumberFormatter);
        display_negative_sign = OutputLongShortOrNarrow(
            c"month".as_ptr(),
            (*record).months,
            JSDurationFormat::months_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            {
                unitWidth(
                    t_4.p(),
                    {
                        number_unit_MeasureUnit_ref_const_7974c(
                            t_5.p(),
                            fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                            {
                                getMonth(t_6.p());
                                t_6.live()
                            },
                        );
                        t_5.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    ToUNumberUnitWidth(JSDurationFormat::months_style(
                        df.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )),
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
        rt::temp!(t_8, LocalizedNumberFormatter);
        rt::temp!(t_7, LocalizedNumberFormatter);
        display_negative_sign = OutputLongShortOrNarrow(
            c"week".as_ptr(),
            (*record).weeks,
            JSDurationFormat::weeks_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            {
                unitWidth(
                    t_7.p(),
                    {
                        number_unit_MeasureUnit_ref_const_7974c(
                            t_8.p(),
                            fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                            {
                                getWeek(t_9.p());
                                t_9.live()
                            },
                        );
                        t_8.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    ToUNumberUnitWidth(JSDurationFormat::weeks_style(
                        df.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )),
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
        rt::temp!(t_11, LocalizedNumberFormatter);
        rt::temp!(t_10, LocalizedNumberFormatter);
        display_negative_sign = OutputLongShortOrNarrow(
            c"day".as_ptr(),
            (*record).time_duration.days,
            JSDurationFormat::days_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            {
                unitWidth(
                    t_10.p(),
                    {
                        number_unit_MeasureUnit_ref_const_7974c(
                            t_11.p(),
                            fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                            {
                                getDay(t_12.p());
                                t_12.live()
                            },
                        );
                        t_11.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    ToUNumberUnitWidth(JSDurationFormat::days_style(
                        df.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )),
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
            JSDurationFormat::hours_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            JSDurationFormat::hours_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
    let minuteCouldAddToLast = JSDurationFormat::hours_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        == js_duration_format_field_style::kNumeric
        || JSDurationFormat::hours_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == js_duration_format_field_style::k2Digit;
    {
        rt::temp!(t_14, MeasureUnit);
        display_negative_sign = OutputLongShortNarrowNumericOr2Digit(
            c"minute".as_ptr(),
            (*record).time_duration.minutes,
            JSDurationFormat::minutes_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            JSDurationFormat::minutes_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
    let fractional_digits =
        JSDurationFormat::fractional_digits(df.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    // 2. If durationFormat.[[FractionalDigits]] is undefined, then
    let maximumFractionDigits: i32;
    let minimumFractionDigits: i32;
    if fractional_digits as u32 == JSDurationFormat::kUndefinedFractionalDigits {
        // a. Let maximumFractionDigits be 9𝔽.
        maximumFractionDigits = 9;
        // b. Let minimumFractionDigits be +0𝔽.
        minimumFractionDigits = 0;
    } else {
        // 3. Else,
        // a. Let maximumFractionDigits be 𝔽(durationFormat.[[FractionalDigits]]).
        maximumFractionDigits = fractional_digits;
        // b. Let minimumFractionDigits be 𝔽(durationFormat.[[FractionalDigits]]).
        minimumFractionDigits = fractional_digits;
    }
    // 4. Perform ! CreateDataPropertyOrThrow(nfOpts, "maximumFractionDigits",
    // maximumFractionDigits ).
    // 5. Perform ! CreateDataPropertyOrThrow(nfOpts, "minimumFractionDigits",
    // minimumFractionDigits ).
    // 6. Perform ! CreateDataPropertyOrThrow(nfOpts, "roundingMode",
    // "trunc").
    rt::local!(nfOps, LocalizedNumberFormatter);
    {
        let mut t_16 = rt::room!(FractionPrecision);
        rt::temp!(t_15, LocalizedNumberFormatter);
        number_precision_Precision_ref_const_bb2c0(
            t_15.p(),
            fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>,
            {
                t_16 = rt::same_bytes(minMaxFraction(minimumFractionDigits, maximumFractionDigits));
                &raw const t_16.base
            },
        );
        number_roundingMode_UNumberFormatRoundingMode_edb64(
            nfOps,
            t_15.live() as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
            UNUM_ROUND_DOWN,
        );
    }
    let _nfOps = rt::guard(nfOps);
    if JSDurationFormat::milliseconds_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow())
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
                JSDurationFormat::seconds_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                JSDurationFormat::seconds_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
            JSDurationFormat::seconds_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            JSDurationFormat::seconds_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
    if JSDurationFormat::microseconds_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow())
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
                JSDurationFormat::milliseconds_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                JSDurationFormat::milliseconds_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
            JSDurationFormat::milliseconds_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            JSDurationFormat::milliseconds_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
    if JSDurationFormat::nanoseconds_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow())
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
                JSDurationFormat::microseconds_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                JSDurationFormat::microseconds_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
            JSDurationFormat::microseconds_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            JSDurationFormat::microseconds_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
            JSDurationFormat::nanoseconds_display(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            JSDurationFormat::nanoseconds_style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
        );
    }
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

/// The last two arguments passed to the  Format function is only needed
/// for Format function to output detail structure and not needed if the
/// Format only needs to output a String.
pub unsafe fn PartitionDurationFormatPattern_JSArray_1_FormattedListToJSArray(
    isolate: *mut Isolate,
    df: DirectHandle<JSDurationFormat>,
    record: *const DurationRecord,
    method_name: *const i8,
) -> MaybeDirectHandle<JSArray> {
    // 4. Let lfOpts be ! OrdinaryObjectCreate(null).
    // 5. Perform ! CreateDataPropertyOrThrow(lfOpts, "type", "unit").
    let type_ = ULISTFMT_TYPE_UNITS;
    // 6. Let listStyle be durationFormat.[[Style]].
    // 7. If listStyle is "digital", then
    // a. Set listStyle to "short".
    // 8. Perform ! CreateDataPropertyOrThrow(lfOpts, "style", listStyle).
    let list_style = StyleToWidth(JSDurationFormat::style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
    // 9. Let lf be ! Construct(%ListFormat%, « durationFormat.[[Locale]], lfOpts
    // »).
    let mut status = U_ZERO_ERROR;
    rt::local!(icu_locale, Locale);
    icu_78_ctor_Locale_ref_4c688(
        icu_locale,
        Managed_Ptr::<Locale>::op_deref(
            &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                JSDurationFormat::icu_locale(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ))
            .0,
        ),
    );
    let _icu_locale = rt::guard(icu_locale);
    let mut formatter = unique_ptr_ListFormatter::new_165(createInstance_UListFormatterType(
        icu_locale,
        type_,
        list_style,
        &raw mut status,
    ));
    let _formatter = rt::guard(&raw mut formatter);
    let mut list = vector_vector_Part::new();
    let _list = rt::guard(&raw mut list);
    let parts = &raw mut list;
    let mut string_list = vector_UnicodeString::new();
    let _string_list = rt::guard(&raw mut string_list);
    DurationRecordToListOfFormattedNumber(
        df,
        Managed_Ptr::<LocalizedNumberFormatter>::op_deref(
            &mut rt::scoped(Managed::<LocalizedNumberFormatter>::ptr::<{ kIcuLocalizedNumberFormatterTag }>(
                JSDurationFormat::icu_number_formatter(df.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow(),
            ))
            .0,
        ),
        record,
        parts,
        &raw mut string_list,
    );
    rt::local!(formatted, FormattedList);
    formatStringsToValue(
        formatted,
        formatter.op_arrow(),
        vector_UnicodeString::data(&raw mut string_list),
        vector_UnicodeString::size(&raw const string_list) as i32,
        &raw mut status,
    );
    let _formatted = rt::guard(formatted);
    FormattedListToJSArray(
        isolate,
        formatted as *const FormattedValue,
        parts,
        JSDurationFormat::separator(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    )
}

pub unsafe fn PartitionDurationFormatPattern_String__0_FormattedToString(
    isolate: *mut Isolate,
    df: DirectHandle<JSDurationFormat>,
    record: *const DurationRecord,
    method_name: *const i8,
) -> MaybeDirectHandle<String_> {
    // 4. Let lfOpts be ! OrdinaryObjectCreate(null).
    // 5. Perform ! CreateDataPropertyOrThrow(lfOpts, "type", "unit").
    let type_ = ULISTFMT_TYPE_UNITS;
    // 6. Let listStyle be durationFormat.[[Style]].
    // 7. If listStyle is "digital", then
    // a. Set listStyle to "short".
    // 8. Perform ! CreateDataPropertyOrThrow(lfOpts, "style", listStyle).
    let list_style = StyleToWidth(JSDurationFormat::style(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
    // 9. Let lf be ! Construct(%ListFormat%, « durationFormat.[[Locale]], lfOpts
    // »).
    let mut status = U_ZERO_ERROR;
    rt::local!(icu_locale, Locale);
    icu_78_ctor_Locale_ref_4c688(
        icu_locale,
        Managed_Ptr::<Locale>::op_deref(
            &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                JSDurationFormat::icu_locale(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ))
            .0,
        ),
    );
    let _icu_locale = rt::guard(icu_locale);
    let mut formatter = unique_ptr_ListFormatter::new_165(createInstance_UListFormatterType(
        icu_locale,
        type_,
        list_style,
        &raw mut status,
    ));
    let _formatter = rt::guard(&raw mut formatter);
    let mut list = vector_vector_Part::new();
    let _list = rt::guard(&raw mut list);
    let parts: *mut vector_vector_Part = std::ptr::null_mut::<vector_vector_Part>();
    let mut string_list = vector_UnicodeString::new();
    let _string_list = rt::guard(&raw mut string_list);
    DurationRecordToListOfFormattedNumber(
        df,
        Managed_Ptr::<LocalizedNumberFormatter>::op_deref(
            &mut rt::scoped(Managed::<LocalizedNumberFormatter>::ptr::<{ kIcuLocalizedNumberFormatterTag }>(
                JSDurationFormat::icu_number_formatter(df.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow(),
            ))
            .0,
        ),
        record,
        parts,
        &raw mut string_list,
    );
    rt::local!(formatted, FormattedList);
    formatStringsToValue(
        formatted,
        formatter.op_arrow(),
        vector_UnicodeString::data(&raw mut string_list),
        vector_UnicodeString::size(&raw const string_list) as i32,
        &raw mut status,
    );
    let _formatted = rt::guard(formatted);
    FormattedToString(
        isolate,
        formatted as *const FormattedValue,
        parts,
        JSDurationFormat::separator(df.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    )
}

pub unsafe fn FormatCommon_JSArray_1_FormattedListToJSArray(
    isolate: *mut Isolate,
    df: DirectHandle<JSDurationFormat>,
    duration: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSArray> {
    // 1. Let df be this value.
    // 2. Perform ? RequireInternalSlot(df, [[InitializedDurationFormat]]).
    let mut record = rt::room!(DurationRecord);
    // 3. Let duration be ?ToTemporalDuration(durationLike).
    if !Maybe::<DurationRecord>::v8_To_T_const_14235(
        &ToTemporalDurationAsRecord(isolate, duration, method_name),
        &raw mut record,
    ) {
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    // 5. Let parts be ! PartitionDurationFormatPattern(df, record).
    PartitionDurationFormatPattern_JSArray_1_FormattedListToJSArray(isolate, df, &raw const record, method_name)
}

pub unsafe fn FormatCommon_String__0_FormattedToString(
    isolate: *mut Isolate,
    df: DirectHandle<JSDurationFormat>,
    duration: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<String_> {
    // 1. Let df be this value.
    // 2. Perform ? RequireInternalSlot(df, [[InitializedDurationFormat]]).
    let mut record = rt::room!(DurationRecord);
    // 3. Let duration be ?ToTemporalDuration(durationLike).
    if !Maybe::<DurationRecord>::v8_To_T_const_14235(
        &ToTemporalDurationAsRecord(isolate, duration, method_name),
        &raw mut record,
    ) {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    // 5. Let parts be ! PartitionDurationFormatPattern(df, record).
    PartitionDurationFormatPattern_String__0_FormattedToString(isolate, df, &raw const record, method_name)
}

pub unsafe fn FormattedToString(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    parts: *const vector_vector_Part,
    p4: JSDurationFormat_Separator,
) -> MaybeDirectHandle<String_> {
    Intl::FormattedToString(isolate, formatted)
}

pub unsafe fn FormattedListToJSArray(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    parts: *const vector_vector_Part,
    separator: JSDurationFormat_Separator,
) -> MaybeDirectHandle<JSArray> {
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
    constrainCategory(cfpos, UFIELD_CATEGORY_LIST as i32);
    let mut index: i32 = 0;
    let mut part_index: i32 = 0;
    let mut status = U_ZERO_ERROR;
    rt::local!(string, UnicodeString);
    ((**(formatted as *const *const FormattedValue_vtable)).toString)(string, formatted, &raw mut status);
    let _string = rt::guard(string);
    while ((**(formatted as *const *const FormattedValue_vtable)).nextPosition)(formatted, cfpos, &raw mut status) != 0
        && U_SUCCESS(status) != 0
    {
        if ConstrainedFieldPosition::getField(cfpos) == ULISTFMT_ELEMENT_FIELD as i32 {
            let range_1 = vector_vector_Part::__Cr_at_usize_const_2bde3(parts, part_index as usize);
            part_index = part_index.wrapping_add(1);
            for it in rt::each(vector_Part::begin_const(range_1).__i_, vector_Part::end_const(range_1).__i_) {
                match (*it).part_type {
                    Part::kSeparator => {
                        rt::local!(sep, UnicodeString);
                        ctor_u16(sep, SeparatorToChar(separator));
                        let _sep = rt::guard(sep);
                        let mut separator_string = DirectHandle::<String_>::new();
                        if !Intl::ToString(isolate, sep).internal_To_T_const_85_50569(&raw mut separator_string) {
                            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
                        }
                        Intl::AddElement(
                            isolate,
                            array,
                            index as u32,
                            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                                FactoryBase::<Factory>::internal_literal_string_b2953(
                                    factory as *mut FactoryBase<Factory>,
                                ),
                            ),
                            separator_string,
                        );
                        index = index.wrapping_add(1);
                    }
                    Part::kFormatted => {
                        let type_string = DirectHandle::<String_>::internal_new_T_674_f08ef(
                            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                                factory as *mut FactoryBase<Factory>,
                                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*it).type_),
                                allocation_type::kYoung,
                            ),
                        );
                        let index_after_add = Intl::AddNumberElements(
                            isolate,
                            &raw const (*it).formatted.base,
                            array,
                            index,
                            type_string,
                        );
                        if index_after_add.v8_IsEmpty_const_ccf13() {
                            return MaybeDirectHandle::<JSArray>::new();
                        }
                        index = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const index_after_add);
                    }
                    _ => {}
                }
            }
        } else {
            let mut substring = DirectHandle::<String_>::new();
            if !Intl::ToString_i32(
                isolate,
                string,
                ConstrainedFieldPosition::getStart(cfpos),
                ConstrainedFieldPosition::getLimit(cfpos),
            )
            .internal_To_T_const_289_0bbc7(&raw mut substring)
            {
                return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
            }
            Intl::AddElement(
                isolate,
                array,
                index as u32,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_literal_string_b2953(factory as *mut FactoryBase<Factory>),
                ),
                substring,
            );
            index = index.wrapping_add(1);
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
    JSObject::ValidateElements(
        isolate,
        <internal_Tagged_c3d49<JSObject>>::internal_new_T_768_2b277::<JSArray>(array.internal_op_deref_const_6bcd5()),
    );
    MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(array)
}

impl JSDurationFormat {
    pub unsafe fn Format(
        isolate: *mut Isolate,
        df: DirectHandle<Self>,
        duration: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        let method_name: *const i8 = c"Intl.DurationFormat.prototype.format".as_ptr();
        FormatCommon_String__0_FormattedToString(isolate, df, duration, method_name)
    }

    pub unsafe fn FormatToParts(
        isolate: *mut Isolate,
        df: DirectHandle<Self>,
        duration: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        let method_name: *const i8 = c"Intl.DurationFormat.prototype.formatToParts".as_ptr();
        FormatCommon_JSArray_1_FormattedListToJSArray(isolate, df, duration, method_name)
    }

    pub unsafe fn GetAvailableLocales() -> *const set_string { JSNumberFormat::GetAvailableLocales() }

    pub unsafe fn TemporalToLocaleString(
        isolate: *mut Isolate,
        duration: DirectHandle<JSReceiver>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        let method_name: *const i8 = c"Temporal.Duration.prototype.toLocaleString".as_ptr();
        // 3. Let formatter be ? Construct(%Intl.DurationFormat%, « locales,
        // options »).
        let constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::intl_duration_format_function(
                Context::native_context(Isolate::context(isolate).op_arrow()).op_arrow() as *const Context,
            ),
            isolate,
        );
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            JSFunction::GetDerivedMap(
                isolate,
                constructor,
                DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(constructor),
            )
            .ToHandleChecked(),
        );
        let mut df = DirectHandle::<Self>::new();
        if !Self::New(isolate, map, locales, options, method_name).internal_To_T_const_289_0bbc7(&raw mut df) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        FormatCommon_String__0_FormattedToString(
            isolate,
            df,
            DirectHandle::<Object>::new_T_669::<JSReceiver>(duration),
            method_name,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDurationFormat {
    pub base: JSObject,
    pub style_flags_: SmiBitFieldMember<JSDurationFormat_StyleFlags>,
    pub display_flags_: SmiBitFieldMember<JSDurationFormat_DisplayFlags>,
    pub icu_locale_: TaggedMember<Foreign>,
    pub icu_number_formatter_: TaggedMember<Foreign>,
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

/// To optimize per object memory usage, we use 2 bits
/// to store one of the four possible time separators encoded in
/// icu/source/data/locales/$locale/NumberElements/$numberingSystem/timeSeparator
pub type JSDurationFormat_Separator = i32;
pub mod js_duration_format_separator {
    /// U+003A
    pub const kColon: i32 = 0;
    /// U+002E
    pub const kFullStop: i32 = 1;
    /// U+FF1A
    pub const kFullwidthColon: i32 = 2;
    /// U+066B
    pub const kArabicDecimalSeparator: i32 = 3;
    pub const kMax: i32 = kArabicDecimalSeparator;
}

/// The ordering of these values is significant, because sub-ranges are
/// encoded using bitfields.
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
    /// Since we store the fractional_digits in 4 bits but only use 0-9 as valid
    /// value. We use value 15 (max of 4 bits) to denote "undefined".
    pub const kUndefinedFractionalDigits: u32 = 15;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDurationFormat_DisplayFlags {
    pub base: BitFieldGroup<JSDurationFormat_DisplayFlags, u32>,
}

impl JSDurationFormat_DisplayFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn with_years_display(self, value: JSDurationFormat_Display) -> Self {
        self.base
            .with_Display::<0, { BitField_DisposableStackState_0_1::base_kMask_d3c2c }, { base_kShift_185f4 }>(value)
    }

    #[inline]
    pub unsafe fn years_display(self) -> JSDurationFormat_Display {
        self.base.internal_get_const_64_83e79::<0, 1, { BitField_DisposableStackState_0_1::base_kMask_d3c2c }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn months_display(self) -> JSDurationFormat_Display {
        self.base.internal_get_const_64_83e79::<1, 1, { DisposeHintBit::base_kMask_04b09 }, { base_kShift_41d33 }>()
    }

    #[inline]
    pub unsafe fn with_months_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_Display::<1, { DisposeHintBit::base_kMask_04b09 }, { base_kShift_41d33 }>(value)
    }

    #[inline]
    pub unsafe fn weeks_display(self) -> JSDurationFormat_Display {
        self.base.internal_get_const_64_83e79::<2, 1, { BitField_CallFeedbackContent_2_1::base_kMask_24c14 }, { base_kShift_e82a8 }>()
    }

    #[inline]
    pub unsafe fn with_weeks_display(self, value: JSDurationFormat_Display) -> Self {
        self.base
            .with_Display::<2, { BitField_CallFeedbackContent_2_1::base_kMask_24c14 }, { base_kShift_e82a8 }>(value)
    }

    #[inline]
    pub unsafe fn days_display(self) -> JSDurationFormat_Display {
        self.base.internal_get_const_64_83e79::<3, 1, { BitField_LanguageDisplay_3_1::base_kMask_0d978 }, { base_kShift_26d4c }>()
    }

    #[inline]
    pub unsafe fn with_days_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_Display::<3, { BitField_LanguageDisplay_3_1::base_kMask_0d978 }, { base_kShift_26d4c }>(value)
    }

    #[inline]
    pub unsafe fn hours_display(self) -> JSDurationFormat_Display {
        self.base
            .internal_get_const_64_83e79::<4, 1, { BitField_Display_4_1::base_kMask_8d966 }, { base_kShift_148a0 }>()
    }

    #[inline]
    pub unsafe fn with_hours_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_Display::<4, { BitField_Display_4_1::base_kMask_8d966 }, { base_kShift_148a0 }>(value)
    }

    #[inline]
    pub unsafe fn minutes_display(self) -> JSDurationFormat_Display {
        self.base
            .internal_get_const_64_83e79::<5, 1, { BitField_Display_5_1::base_kMask_ad896 }, { base_kShift_aba77 }>()
    }

    #[inline]
    pub unsafe fn with_minutes_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_Display::<5, { BitField_Display_5_1::base_kMask_ad896 }, { base_kShift_aba77 }>(value)
    }

    #[inline]
    pub unsafe fn seconds_display(self) -> JSDurationFormat_Display {
        self.base
            .internal_get_const_64_83e79::<6, 1, { BitField_Display_6_1::base_kMask_6cff7 }, { base_kShift_1b599 }>()
    }

    #[inline]
    pub unsafe fn with_seconds_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_Display::<6, { BitField_Display_6_1::base_kMask_6cff7 }, { base_kShift_1b599 }>(value)
    }

    #[inline]
    pub unsafe fn milliseconds_display(self) -> JSDurationFormat_Display {
        self.base
            .internal_get_const_64_83e79::<7, 1, { BitField_Display_7_1::base_kMask_20240 }, { base_kShift_0b8df }>()
    }

    #[inline]
    pub unsafe fn with_milliseconds_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_Display::<7, { BitField_Display_7_1::base_kMask_20240 }, { base_kShift_0b8df }>(value)
    }

    #[inline]
    pub unsafe fn microseconds_display(self) -> JSDurationFormat_Display {
        self.base
            .internal_get_const_64_83e79::<8, 1, { BitField_Display_8_1::base_kMask_1ab67 }, { base_kShift_20d63 }>()
    }

    #[inline]
    pub unsafe fn with_microseconds_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_Display::<8, { BitField_Display_8_1::base_kMask_1ab67 }, { base_kShift_20d63 }>(value)
    }

    #[inline]
    pub unsafe fn nanoseconds_display(self) -> JSDurationFormat_Display {
        self.base
            .internal_get_const_64_83e79::<9, 1, { BitField_Display_9_1::base_kMask_f2897 }, { base_kShift_2d3a5 }>()
    }

    #[inline]
    pub unsafe fn with_nanoseconds_display(self, value: JSDurationFormat_Display) -> Self {
        self.base.with_Display::<9, { BitField_Display_9_1::base_kMask_f2897 }, { base_kShift_2d3a5 }>(value)
    }

    #[inline]
    pub unsafe fn fractional_digits(self) -> i32 {
        self.base.internal_get_const_64_83e79::<10, 4, { BitField_i32_10_4::base_kMask_c2640 }, { base_kShift_f0bc7 }>()
    }

    #[inline]
    pub unsafe fn with_fractional_digits(self, value: i32) -> Self { self.base.with_BitField_i32_10_4(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDurationFormat_StyleFlags {
    pub base: BitFieldGroup<JSDurationFormat_StyleFlags, u32>,
}

impl JSDurationFormat_StyleFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn style(self) -> JSDurationFormat_Style {
        self.base.internal_get_const_64_83e79::<0, 2, { BitField_i32_0_2::base_kMask_aa27c }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_style(self, value: JSDurationFormat_Style) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<0, 2, { BitField_i32_0_2::base_kMask_aa27c }, { base_kShift_185f4 }>(
            value,
        )
    }

    #[inline]
    pub unsafe fn with_years_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<2, 2, { BitField_SideEffectType_2_2::base_kMask_255a7 }, { base_kShift_e82a8 }>(value)
    }

    #[inline]
    pub unsafe fn years_style(self) -> JSDurationFormat_FieldStyle {
        self.base.internal_get_const_64_83e79::<2, 2, { BitField_SideEffectType_2_2::base_kMask_255a7 }, { base_kShift_e82a8 }>()
    }

    #[inline]
    pub unsafe fn months_style(self) -> JSDurationFormat_FieldStyle {
        self.base.internal_get_const_64_83e79::<4, 2, { BitField_SideEffectType_4_2::base_kMask_a5591 }, { base_kShift_148a0 }>()
    }

    #[inline]
    pub unsafe fn with_months_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<4, 2, { BitField_SideEffectType_4_2::base_kMask_a5591 }, { base_kShift_148a0 }>(value)
    }

    #[inline]
    pub unsafe fn weeks_style(self) -> JSDurationFormat_FieldStyle {
        self.base
            .internal_get_const_64_83e79::<6, 2, { BitField_FieldStyle_6_2::base_kMask_5359d }, { base_kShift_1b599 }>()
    }

    #[inline]
    pub unsafe fn with_weeks_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<6, 2, { BitField_FieldStyle_6_2::base_kMask_5359d }, { base_kShift_1b599 }>(value)
    }

    #[inline]
    pub unsafe fn days_style(self) -> JSDurationFormat_FieldStyle {
        self.base
            .internal_get_const_64_83e79::<8, 2, { BitField_FieldStyle_8_2::base_kMask_e860b }, { base_kShift_20d63 }>()
    }

    #[inline]
    pub unsafe fn with_days_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<8, 2, { BitField_FieldStyle_8_2::base_kMask_e860b }, { base_kShift_20d63 }>(value)
    }

    #[inline]
    pub unsafe fn hours_style(self) -> JSDurationFormat_FieldStyle {
        self.base.internal_get_const_64_83e79::<10, 3, { BitField_FieldStyle_10_3::base_kMask_77397 }, { base_kShift_f0bc7 }>()
    }

    #[inline]
    pub unsafe fn with_hours_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<10, 3, { BitField_FieldStyle_10_3::base_kMask_77397 }, { base_kShift_f0bc7 }>(value)
    }

    #[inline]
    pub unsafe fn minutes_style(self) -> JSDurationFormat_FieldStyle {
        self.base.internal_get_const_64_83e79::<13, 3, { BitField_FieldStyle_13_3::base_kMask_a873a }, { base_kShift_6949d }>()
    }

    #[inline]
    pub unsafe fn with_minutes_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<13, 3, { BitField_FieldStyle_13_3::base_kMask_a873a }, { base_kShift_6949d }>(value)
    }

    #[inline]
    pub unsafe fn seconds_style(self) -> JSDurationFormat_FieldStyle {
        self.base.internal_get_const_64_83e79::<16, 3, { BitField_FieldStyle_16_3::base_kMask_c7e73 }, { base_kShift_21828 }>()
    }

    #[inline]
    pub unsafe fn with_seconds_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<16, 3, { BitField_FieldStyle_16_3::base_kMask_c7e73 }, { base_kShift_21828 }>(value)
    }

    #[inline]
    pub unsafe fn milliseconds_style(self) -> JSDurationFormat_FieldStyle {
        self.base.internal_get_const_64_83e79::<19, 3, { BitField_FieldStyle_19_3::base_kMask_db517 }, { base_kShift_55e82 }>()
    }

    #[inline]
    pub unsafe fn with_milliseconds_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<19, 3, { BitField_FieldStyle_19_3::base_kMask_db517 }, { base_kShift_55e82 }>(value)
    }

    #[inline]
    pub unsafe fn microseconds_style(self) -> JSDurationFormat_FieldStyle {
        self.base.internal_get_const_64_83e79::<22, 3, { BitField_FieldStyle_22_3::base_kMask_a246c }, { base_kShift_a1b38 }>()
    }

    #[inline]
    pub unsafe fn with_microseconds_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<22, 3, { BitField_FieldStyle_22_3::base_kMask_a246c }, { base_kShift_a1b38 }>(value)
    }

    #[inline]
    pub unsafe fn nanoseconds_style(self) -> JSDurationFormat_FieldStyle {
        self.base.internal_get_const_64_83e79::<25, 3, { BitField_FieldStyle_25_3::base_kMask_60531 }, { base_kShift_65137 }>()
    }

    #[inline]
    pub unsafe fn with_nanoseconds_style(self, value: JSDurationFormat_FieldStyle) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<25, 3, { BitField_FieldStyle_25_3::base_kMask_60531 }, { base_kShift_65137 }>(value)
    }

    #[inline]
    pub unsafe fn separator(self) -> JSDurationFormat_Separator {
        self.base
            .internal_get_const_64_83e79::<28, 2, { BitField_Separator_28_2::base_kMask_94f8e }, { base_kShift_c1c55 }>(
            )
    }

    #[inline]
    pub unsafe fn with_separator(self, value: JSDurationFormat_Separator) -> Self {
        self.base.internal_with_T_const_70_b6c5f::<28, 2, { BitField_Separator_28_2::base_kMask_94f8e }, { base_kShift_c1c55 }>(value)
    }
}

impl JSDurationFormat {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
