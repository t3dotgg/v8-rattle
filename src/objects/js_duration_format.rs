// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-duration-format-inl.h, src/objects/js-duration-format.cc, src/objects/js-duration-format.h

use crate::imports;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::{
    adopt_symbols, assign_move_localized_number_formatter, clone_const, constrain_category, construct_6,
    construct_copy, construct_copy_localized_number_formatter, construct_copy_measure_unit, construct_from_str,
    construct_from_u16, construct_move_formatted_number, construct_with_locale, create_instance_by_name,
    create_instance_u_list_formatter_type, destroy_20, format_decimal, format_double, format_int,
    format_strings_to_value, get_day, get_hour, get_microsecond, get_millisecond, get_minute, get_month,
    get_nanosecond, get_second, get_time_separator_string, get_week, get_year, grouping, grouping_mut, integer_width,
    locale_mut, min_max_fraction, precision, rounding_mode_mut, rounding_mode_mut_2, scale, set_unicode_keyword_value,
    sign, to_skeleton, unit, unit_width_mut, zero_fill_to,
};
use crate::include::v8_internal::{ICU_LOCALE_TAG, ICU_LOCALIZED_NUMBER_FORMATTER_TAG, KB};
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just_move};
use crate::lib::array::{ArrayStringView3, ArrayStringView4, ArrayStringView5, array, to_array_2, to_array_4};
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapStringBasicStringString, __map_iterator, ne};
use crate::lib::memory::{
    UniquePtrListFormatter, UniquePtrLocale, allocator, make_shared, shared_ptr, shared_ptr_shared_ptr_default_delete,
};
use crate::lib::optional::optional;
use crate::lib::set::SetStringString;
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string, eq, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_failure, u_success};
use crate::lib::third_party::icu::source::i18n::unicode::dtfmtsym::DateFormatSymbols;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::{FormattedNumber, FormattedNumberVtable};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{
    ConstrainedFieldPosition, FormattedValue, FormattedValueVtable,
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
use crate::lib::tree::{TreeIteratorStringBasicStringConst, __tree_node};
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::vector::{VectorPartAllocator, VectorPartVectorAllocator, VectorStringAllocator, VectorUnicodeString};
use crate::opaque::ValueTypeStringBasicStringConst;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_16,
    BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_25, BIT_FIELD_SHIFT_3,
    BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BIT_FIELD_SHIFT_9,
    BitFieldFieldStyle10, BitFieldFieldStyle13, BitFieldFieldStyle16, BitFieldFieldStyle19, BitFieldFieldStyle2,
    BitFieldFieldStyle22, BitFieldFieldStyle25, BitFieldFieldStyle4, BitFieldFieldStyle6, BitFieldFieldStyle8,
    BitFieldI32_10_4, BitFieldJSDurationFormatDisplay0, BitFieldJSDurationFormatDisplay1,
    BitFieldJSDurationFormatDisplay2, BitFieldJSDurationFormatDisplay3, BitFieldJSDurationFormatDisplay4,
    BitFieldJSDurationFormatDisplay5, BitFieldJSDurationFormatDisplay6, BitFieldJSDurationFormatDisplay7,
    BitFieldJSDurationFormatDisplay8, BitFieldJSDurationFormatDisplay9, BitFieldJSDurationFormatSeparator,
    BitFieldJSDurationFormatStyle,
};
use crate::src::base::logging::{check_4, unreachable, v8_fatal};
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::math::pow_x_rtf80;
use crate::src::execution::isolate::{
    Isolate, StackLimitCheck, assign_return_on_exception_4, maybe_return, throw_new_error_2,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::api_callbacks::New;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, MatcherOption, ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_display_names::Make;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_temporal_helpers::DurationRecord;
use crate::src::objects::js_temporal_objects::to_temporal_duration_as_record;
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::option_utils::{
    get_number_option, get_options_object, get_string_option_string_view_field_style,
    get_string_option_string_view_js_duration_format_display, get_string_option_string_view_js_duration_format_style,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::third_party::libc__::src::src::string::to_string_isize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDurationFormat {
    pub base: JSObject,
    pub style_flags: SmiBitFieldMember<StyleFlags>,
    pub display_flags: SmiBitFieldMember<DisplayFlags>,
    pub icu_locale: TaggedMember<Foreign>,
    pub icu_number_formatter: TaggedMember<Foreign>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSDurationFormatDisplay {
    Auto,
    Always,
}

impl JSDurationFormatDisplay {
    pub const Max: Self = Self::Always;
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSDurationFormatStyle {
    Long,
    Short,
    Narrow,
    Digital,
}

impl JSDurationFormatStyle {
    pub const Max: Self = Self::Digital;
}

/// To optimize per object memory usage, we use 2 bits
/// to store one of the four possible time separators encoded in
/// icu/source/data/locales/$locale/NumberElements/$numberingSystem/timeSeparator
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSDurationFormatSeparator {
    /// U+003A
    Colon,
    /// U+002E
    FullStop,
    /// U+FF1A
    FullwidthColon,
    /// U+066B
    ArabicDecimalSeparator,
}

impl JSDurationFormatSeparator {
    pub const Max: Self = Self::ArabicDecimalSeparator;
}

/// The ordering of these values is significant, because sub-ranges are
/// encoded using bitfields.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldStyle {
    Long,
    Short,
    Narrow,
    Numeric,
    _2Digit,
    Fractional,
    Undefined,
}

impl FieldStyle {
    pub const Style3Max: Self = Self::Narrow;

    pub const Style4Max: Self = Self::Fractional;

    pub const Style5Max: Self = Self::_2Digit;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisplayFlags {
    pub base: BitFieldGroup<DisplayFlags, u32>,
}

impl DisplayFlags {
    #[inline]
    pub unsafe fn with_years_display(self, value: JSDurationFormatDisplay) -> Self {
        self.base.with_js_duration_format_display::<0, { BitFieldJSDurationFormatDisplay0::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_0 }>(value)
    }

    #[inline]
    pub unsafe fn years_display(self) -> JSDurationFormatDisplay {
        self.base.get::<JSDurationFormatDisplay, 0, 1, { BitFieldJSDurationFormatDisplay0::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_0 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn months_display(self) -> JSDurationFormatDisplay {
        self.base.get::<JSDurationFormatDisplay, 1, 1, { BitFieldJSDurationFormatDisplay1::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_1 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_months_display(self, value: JSDurationFormatDisplay) -> Self {
        self.base.with_js_duration_format_display::<1, { BitFieldJSDurationFormatDisplay1::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_1 }>(value)
    }

    #[inline]
    pub unsafe fn weeks_display(self) -> JSDurationFormatDisplay {
        self.base.get::<JSDurationFormatDisplay, 2, 1, { BitFieldJSDurationFormatDisplay2::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_2 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_weeks_display(self, value: JSDurationFormatDisplay) -> Self {
        self.base.with_js_duration_format_display::<2, { BitFieldJSDurationFormatDisplay2::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_2 }>(value)
    }

    #[inline]
    pub unsafe fn days_display(self) -> JSDurationFormatDisplay {
        self.base.get::<JSDurationFormatDisplay, 3, 1, { BitFieldJSDurationFormatDisplay3::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_3 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_days_display(self, value: JSDurationFormatDisplay) -> Self {
        self.base.with_js_duration_format_display::<3, { BitFieldJSDurationFormatDisplay3::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_3 }>(value)
    }

    #[inline]
    pub unsafe fn hours_display(self) -> JSDurationFormatDisplay {
        self.base.get::<JSDurationFormatDisplay, 4, 1, { BitFieldJSDurationFormatDisplay4::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_4 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_hours_display(self, value: JSDurationFormatDisplay) -> Self {
        self.base.with_js_duration_format_display::<4, { BitFieldJSDurationFormatDisplay4::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_4 }>(value)
    }

    #[inline]
    pub unsafe fn minutes_display(self) -> JSDurationFormatDisplay {
        self.base.get::<JSDurationFormatDisplay, 5, 1, { BitFieldJSDurationFormatDisplay5::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_5 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_minutes_display(self, value: JSDurationFormatDisplay) -> Self {
        self.base.with_js_duration_format_display::<5, { BitFieldJSDurationFormatDisplay5::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_5 }>(value)
    }

    #[inline]
    pub unsafe fn seconds_display(self) -> JSDurationFormatDisplay {
        self.base.get::<JSDurationFormatDisplay, 6, 1, { BitFieldJSDurationFormatDisplay6::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_6 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_seconds_display(self, value: JSDurationFormatDisplay) -> Self {
        self.base.with_js_duration_format_display::<6, { BitFieldJSDurationFormatDisplay6::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_6 }>(value)
    }

    #[inline]
    pub unsafe fn milliseconds_display(self) -> JSDurationFormatDisplay {
        self.base.get::<JSDurationFormatDisplay, 7, 1, { BitFieldJSDurationFormatDisplay7::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_7 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_milliseconds_display(self, value: JSDurationFormatDisplay) -> Self {
        self.base.with_js_duration_format_display::<7, { BitFieldJSDurationFormatDisplay7::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_7 }>(value)
    }

    #[inline]
    pub unsafe fn microseconds_display(self) -> JSDurationFormatDisplay {
        self.base.get::<JSDurationFormatDisplay, 8, 1, { BitFieldJSDurationFormatDisplay8::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_8 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_microseconds_display(self, value: JSDurationFormatDisplay) -> Self {
        self.base.with_js_duration_format_display::<8, { BitFieldJSDurationFormatDisplay8::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_8 }>(value)
    }

    #[inline]
    pub unsafe fn nanoseconds_display(self) -> JSDurationFormatDisplay {
        self.base.get::<JSDurationFormatDisplay, 9, 1, { BitFieldJSDurationFormatDisplay9::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_9 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_nanoseconds_display(self, value: JSDurationFormatDisplay) -> Self {
        self.base.with_js_duration_format_display::<9, { BitFieldJSDurationFormatDisplay9::MASK_JS_DURATION_FORMAT_DISPLAY }, { BIT_FIELD_SHIFT_9 }>(value)
    }

    #[inline]
    pub unsafe fn fractional_digits(self) -> i32 {
        self.base.get::<i32, 10, 4, { BitFieldI32_10_4::MASK_I32 }, { BIT_FIELD_SHIFT_10 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_fractional_digits(self, value: i32) -> Self {
        self.base
            .with_i32::<10, 4, { BitFieldI32_10_4::MASK_I32 }, { BitFieldI32_10_4::MAX }, { BIT_FIELD_SHIFT_10 }>(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StyleFlags {
    pub base: BitFieldGroup<StyleFlags, u32>,
}

impl StyleFlags {
    #[inline]
    pub unsafe fn style(self) -> JSDurationFormatStyle { self.base.get::<JSDurationFormatStyle, 0, 2, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_style(self, value: JSDurationFormatStyle) -> Self {
        self.base.with::<JSDurationFormatStyle, 0, 2, { BitFieldJSDurationFormatStyle::MASK_JS_DURATION_FORMAT_STYLE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_years_style(self, value: FieldStyle) -> Self {
        self.base.with_field_style::<2, 2, { BitFieldFieldStyle2::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_2 }>(value)
    }

    #[inline]
    pub unsafe fn years_style(self) -> FieldStyle {
        self.base.get::<FieldStyle, 2, 2, { BitFieldFieldStyle2::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_2 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn months_style(self) -> FieldStyle {
        self.base.get::<FieldStyle, 4, 2, { BitFieldFieldStyle4::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_4 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_months_style(self, value: FieldStyle) -> Self {
        self.base.with_field_style::<4, 2, { BitFieldFieldStyle4::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_4 }>(value)
    }

    #[inline]
    pub unsafe fn weeks_style(self) -> FieldStyle {
        self.base.get::<FieldStyle, 6, 2, { BitFieldFieldStyle6::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_6 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_weeks_style(self, value: FieldStyle) -> Self {
        self.base.with_field_style::<6, 2, { BitFieldFieldStyle6::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_6 }>(value)
    }

    #[inline]
    pub unsafe fn days_style(self) -> FieldStyle {
        self.base.get::<FieldStyle, 8, 2, { BitFieldFieldStyle8::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_8 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_days_style(self, value: FieldStyle) -> Self {
        self.base.with_field_style::<8, 2, { BitFieldFieldStyle8::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_8 }>(value)
    }

    #[inline]
    pub unsafe fn hours_style(self) -> FieldStyle {
        self.base.get::<FieldStyle, 10, 3, { BitFieldFieldStyle10::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_10 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_hours_style(self, value: FieldStyle) -> Self {
        self.base.with_field_style::<10, 3, { BitFieldFieldStyle10::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_10 }>(value)
    }

    #[inline]
    pub unsafe fn minutes_style(self) -> FieldStyle {
        self.base.get::<FieldStyle, 13, 3, { BitFieldFieldStyle13::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_13 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_minutes_style(self, value: FieldStyle) -> Self {
        self.base.with_field_style::<13, 3, { BitFieldFieldStyle13::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_13 }>(value)
    }

    #[inline]
    pub unsafe fn seconds_style(self) -> FieldStyle {
        self.base.get::<FieldStyle, 16, 3, { BitFieldFieldStyle16::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_16 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_seconds_style(self, value: FieldStyle) -> Self {
        self.base.with_field_style::<16, 3, { BitFieldFieldStyle16::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_16 }>(value)
    }

    #[inline]
    pub unsafe fn milliseconds_style(self) -> FieldStyle {
        self.base.get::<FieldStyle, 19, 3, { BitFieldFieldStyle19::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_19 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_milliseconds_style(self, value: FieldStyle) -> Self {
        self.base.with_field_style::<19, 3, { BitFieldFieldStyle19::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_19 }>(value)
    }

    #[inline]
    pub unsafe fn microseconds_style(self) -> FieldStyle {
        self.base.get::<FieldStyle, 22, 3, { BitFieldFieldStyle22::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_22 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_microseconds_style(self, value: FieldStyle) -> Self {
        self.base.with_field_style::<22, 3, { BitFieldFieldStyle22::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_22 }>(value)
    }

    #[inline]
    pub unsafe fn nanoseconds_style(self) -> FieldStyle {
        self.base.get::<FieldStyle, 25, 3, { BitFieldFieldStyle25::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_25 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_nanoseconds_style(self, value: FieldStyle) -> Self {
        self.base.with_field_style::<25, 3, { BitFieldFieldStyle25::MASK_FIELD_STYLE }, { BIT_FIELD_SHIFT_25 }>(value)
    }

    #[inline]
    pub unsafe fn separator(self) -> JSDurationFormatSeparator {
        self.base.get::<JSDurationFormatSeparator, 28, 2, 0, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_separator(self, value: JSDurationFormatSeparator) -> Self {
        self.base.with::<JSDurationFormatSeparator, 28, 2, { BitFieldJSDurationFormatSeparator::MASK_JS_DURATION_FORMAT_SEPARATOR }, 0, 0, 0, 0>(value)
    }
}

impl JSDurationFormatDisplay {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn display(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSDurationFormatStyle {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn style(number: i32) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSDurationFormatSeparator {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn separator(number: i32) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl FieldStyle {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn field_style(number: i32) -> Self {
        if !matches!(number, 0..=6) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSDurationFormat {
    /// Since we store the fractional_digits in 4 bits but only use 0-9 as valid
    /// value. We use value 15 (max of 4 bits) to denote "undefined".
    pub const UNDEFINED_FRACTIONAL_DIGITS: u32 = 15;
}

impl DisplayFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl StyleFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl New<u32> for DisplayFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { DisplayFlags::new(p1) }
}

impl New<u32> for StyleFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { StyleFlags::new(p1) }
}

impl JSDurationFormat {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn style_flags(this: *const Self) -> StyleFlags { (*this).style_flags.load() }

    #[inline]
    pub unsafe fn set_style_flags(this: *mut Self, value: StyleFlags) {
        SmiBitFieldMember::<StyleFlags>::store(&raw mut (*this).style_flags, value);
    }

    #[inline]
    pub unsafe fn display_flags(this: *const Self) -> DisplayFlags { (*this).display_flags.load() }

    #[inline]
    pub unsafe fn set_display_flags(this: *mut Self, value: DisplayFlags) {
        SmiBitFieldMember::<DisplayFlags>::store(&raw mut (*this).display_flags, value);
    }

    #[inline]
    pub unsafe fn icu_locale(this: *const Self) -> Tagged<Managed<Locale>> {
        cast::<Tagged<Foreign>, Tagged<Managed<Locale>>, Managed<Locale>, Foreign>((*this).icu_locale.load())
    }

    #[inline]
    pub unsafe fn set_icu_locale(this: *mut Self, value: Tagged<Managed<Locale>>, mode: WriteBarrierMode) {
        <TaggedMember<Foreign>>::store(
            &raw mut (*this).icu_locale,
            &raw mut (*this).base.base.base,
            <Tagged<Foreign>>::from_tagged::<Managed<Locale>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_years_display(this: *mut Self, value: JSDurationFormatDisplay) {
        Self::set_display_flags(this, Self::display_flags(this).with_years_display(value));
    }

    #[inline]
    pub unsafe fn years_display(this: *const Self) -> JSDurationFormatDisplay {
        Self::display_flags(this).years_display()
    }

    #[inline]
    pub unsafe fn months_display(this: *const Self) -> JSDurationFormatDisplay {
        Self::display_flags(this).months_display()
    }

    #[inline]
    pub unsafe fn set_months_display(this: *mut Self, value: JSDurationFormatDisplay) {
        Self::set_display_flags(this, Self::display_flags(this).with_months_display(value));
    }

    #[inline]
    pub unsafe fn set_weeks_display(this: *mut Self, value: JSDurationFormatDisplay) {
        Self::set_display_flags(this, Self::display_flags(this).with_weeks_display(value));
    }

    #[inline]
    pub unsafe fn weeks_display(this: *const Self) -> JSDurationFormatDisplay {
        Self::display_flags(this).weeks_display()
    }

    #[inline]
    pub unsafe fn days_display(this: *const Self) -> JSDurationFormatDisplay {
        Self::display_flags(this).days_display()
    }

    #[inline]
    pub unsafe fn set_days_display(this: *mut Self, value: JSDurationFormatDisplay) {
        Self::set_display_flags(this, Self::display_flags(this).with_days_display(value));
    }

    #[inline]
    pub unsafe fn hours_display(this: *const Self) -> JSDurationFormatDisplay {
        Self::display_flags(this).hours_display()
    }

    #[inline]
    pub unsafe fn set_hours_display(this: *mut Self, value: JSDurationFormatDisplay) {
        Self::set_display_flags(this, Self::display_flags(this).with_hours_display(value));
    }

    #[inline]
    pub unsafe fn minutes_display(this: *const Self) -> JSDurationFormatDisplay {
        Self::display_flags(this).minutes_display()
    }

    #[inline]
    pub unsafe fn set_minutes_display(this: *mut Self, value: JSDurationFormatDisplay) {
        Self::set_display_flags(this, Self::display_flags(this).with_minutes_display(value));
    }

    #[inline]
    pub unsafe fn seconds_display(this: *const Self) -> JSDurationFormatDisplay {
        Self::display_flags(this).seconds_display()
    }

    #[inline]
    pub unsafe fn set_seconds_display(this: *mut Self, value: JSDurationFormatDisplay) {
        Self::set_display_flags(this, Self::display_flags(this).with_seconds_display(value));
    }

    #[inline]
    pub unsafe fn milliseconds_display(this: *const Self) -> JSDurationFormatDisplay {
        Self::display_flags(this).milliseconds_display()
    }

    #[inline]
    pub unsafe fn set_milliseconds_display(this: *mut Self, value: JSDurationFormatDisplay) {
        Self::set_display_flags(this, Self::display_flags(this).with_milliseconds_display(value));
    }

    #[inline]
    pub unsafe fn microseconds_display(this: *const Self) -> JSDurationFormatDisplay {
        Self::display_flags(this).microseconds_display()
    }

    #[inline]
    pub unsafe fn set_microseconds_display(this: *mut Self, value: JSDurationFormatDisplay) {
        Self::set_display_flags(this, Self::display_flags(this).with_microseconds_display(value));
    }

    #[inline]
    pub unsafe fn nanoseconds_display(this: *const Self) -> JSDurationFormatDisplay {
        Self::display_flags(this).nanoseconds_display()
    }

    #[inline]
    pub unsafe fn set_nanoseconds_display(this: *mut Self, value: JSDurationFormatDisplay) {
        Self::set_display_flags(this, Self::display_flags(this).with_nanoseconds_display(value));
    }

    #[inline]
    pub unsafe fn set_style(this: *mut Self, value: JSDurationFormatStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_style(value));
    }

    #[inline]
    pub unsafe fn style(this: *const Self) -> JSDurationFormatStyle { Self::style_flags(this).style() }

    #[inline]
    pub unsafe fn separator(this: *const Self) -> JSDurationFormatSeparator { Self::style_flags(this).separator() }

    #[inline]
    pub unsafe fn set_separator(this: *mut Self, value: JSDurationFormatSeparator) {
        Self::set_style_flags(this, Self::style_flags(this).with_separator(value));
    }

    #[inline]
    pub unsafe fn set_years_style(this: *mut Self, value: FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_years_style(value));
    }

    #[inline]
    pub unsafe fn years_style(this: *const Self) -> FieldStyle { Self::style_flags(this).years_style() }

    #[inline]
    pub unsafe fn months_style(this: *const Self) -> FieldStyle { Self::style_flags(this).months_style() }

    #[inline]
    pub unsafe fn set_months_style(this: *mut Self, value: FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_months_style(value));
    }

    #[inline]
    pub unsafe fn set_weeks_style(this: *mut Self, value: FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_weeks_style(value));
    }

    #[inline]
    pub unsafe fn weeks_style(this: *const Self) -> FieldStyle { Self::style_flags(this).weeks_style() }

    #[inline]
    pub unsafe fn days_style(this: *const Self) -> FieldStyle { Self::style_flags(this).days_style() }

    #[inline]
    pub unsafe fn set_days_style(this: *mut Self, value: FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_days_style(value));
    }

    #[inline]
    pub unsafe fn hours_style(this: *const Self) -> FieldStyle { Self::style_flags(this).hours_style() }

    #[inline]
    pub unsafe fn set_hours_style(this: *mut Self, value: FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_hours_style(value));
    }

    #[inline]
    pub unsafe fn minutes_style(this: *const Self) -> FieldStyle { Self::style_flags(this).minutes_style() }

    #[inline]
    pub unsafe fn set_minutes_style(this: *mut Self, value: FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_minutes_style(value));
    }

    #[inline]
    pub unsafe fn seconds_style(this: *const Self) -> FieldStyle { Self::style_flags(this).seconds_style() }

    #[inline]
    pub unsafe fn set_seconds_style(this: *mut Self, value: FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_seconds_style(value));
    }

    #[inline]
    pub unsafe fn milliseconds_style(this: *const Self) -> FieldStyle { Self::style_flags(this).milliseconds_style() }

    #[inline]
    pub unsafe fn set_milliseconds_style(this: *mut Self, value: FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_milliseconds_style(value));
    }

    #[inline]
    pub unsafe fn microseconds_style(this: *const Self) -> FieldStyle { Self::style_flags(this).microseconds_style() }

    #[inline]
    pub unsafe fn set_microseconds_style(this: *mut Self, value: FieldStyle) {
        Self::set_style_flags(this, Self::style_flags(this).with_microseconds_style(value));
    }

    #[inline]
    pub unsafe fn nanoseconds_style(this: *const Self) -> FieldStyle { Self::style_flags(this).nanoseconds_style() }

    #[inline]
    pub unsafe fn set_nanoseconds_style(this: *mut Self, value: FieldStyle) {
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
    pub unsafe fn icu_number_formatter(this: *const Self) -> Tagged<Managed<LocalizedNumberFormatter>> {
        cast::<Tagged<Foreign>, Tagged<Managed<LocalizedNumberFormatter>>, Managed<LocalizedNumberFormatter>, Foreign>(
            (*this).icu_number_formatter.load(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_number_formatter(
        this: *mut Self,
        value: Tagged<Managed<LocalizedNumberFormatter>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::store(
            &raw mut (*this).icu_number_formatter,
            &raw mut (*this).base.base.base,
            <Tagged<Foreign>>::from_tagged::<Managed<LocalizedNumberFormatter>>(value),
            mode,
        );
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Years,
    Months,
    Weeks,
    Days,
    Hours,
    Minutes,
    Seconds,
    Milliseconds,
    Microseconds,
    Nanoseconds,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DurationUnitOptions {
    pub style: FieldStyle,
    pub display: JSDurationFormatDisplay,
}

pub static LONG_SHORT_NARROW_STRINGS: rt::Const<ArrayStringView3> = rt::Const::new(ArrayStringView3 {
    __elems: [
        basic_string_view::<i8, CharTraitsI8> { __data: c"long".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"short".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"narrow".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ],
});

pub static LONG_SHORT_NARROW_NUMERIC_STRINGS: rt::Const<ArrayStringView4> = rt::Const::new(ArrayStringView4 {
    __elems: [
        basic_string_view::<i8, CharTraitsI8> { __data: c"long".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"short".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"narrow".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"numeric".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ],
});

pub static LONG_SHORT_NARROW_NUMERIC2_DIGIT_STRINGS: rt::Const<ArrayStringView5> = rt::Const::new(ArrayStringView5 {
    __elems: [
        basic_string_view::<i8, CharTraitsI8> { __data: c"long".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"short".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"narrow".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"numeric".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"2-digit".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ],
});

pub static LONG_SHORT_NARROW_ENUMS: rt::Const<initializer_list<FieldStyle>> =
    rt::Const::new(initializer_list::<FieldStyle> {
        __begin: LONG_SHORT_NARROW_ENUMS_VALUE.p() as *const FieldStyle,
        __size: 3,
    });

pub static LONG_SHORT_NARROW_ENUMS_VALUE: rt::Const<[FieldStyle; 3]> =
    rt::Const::new([FieldStyle::Long, FieldStyle::Short, FieldStyle::Narrow]);

pub static LONG_SHORT_NARROW_NUMERIC_ENUMS: rt::Const<initializer_list<FieldStyle>> =
    rt::Const::new(initializer_list::<FieldStyle> {
        __begin: LONG_SHORT_NARROW_NUMERIC_ENUMS_VALUE.p() as *const FieldStyle,
        __size: 4,
    });

pub static LONG_SHORT_NARROW_NUMERIC_ENUMS_VALUE: rt::Const<[FieldStyle; 4]> =
    rt::Const::new([FieldStyle::Long, FieldStyle::Short, FieldStyle::Narrow, FieldStyle::Numeric]);

pub static LONG_SHORT_NARROW_NUMERIC2_DIGIT_ENUMS: rt::Const<initializer_list<FieldStyle>> =
    rt::Const::new(initializer_list::<FieldStyle> {
        __begin: LONG_SHORT_NARROW_NUMERIC2_DIGIT_ENUMS_VALUE.p() as *const FieldStyle,
        __size: 5,
    });

pub static LONG_SHORT_NARROW_NUMERIC2_DIGIT_ENUMS_VALUE: rt::Const<[FieldStyle; 5]> =
    rt::Const::new([FieldStyle::Long, FieldStyle::Short, FieldStyle::Narrow, FieldStyle::Numeric, FieldStyle::_2Digit]);

pub unsafe fn get_duration_unit_options(
    isolate: *mut Isolate,
    unit: Unit,
    unit_string: DirectHandle<String>,
    display_field: DirectHandle<String>,
    options: DirectHandle<JSReceiver>,
    base_style: JSDurationFormatStyle,
    value_strings: SpanStringViewBasicStringViewConst,
    value_enums: span<FieldStyle, *const FieldStyle>,
    digital_base: FieldStyle,
    prev_style: FieldStyle,
) -> Maybe<DurationUnitOptions> {
    let method_name: *const i8 = c"Intl.DurationFormat".as_ptr();
    let mut style = FieldStyle::Long;
    // 1. Let style be ? GetOption(options, unit, "string", stylesList,
    // undefined).
    if !Maybe::<FieldStyle>::to(
        &get_string_option_string_view_field_style(
            isolate,
            options,
            unit_string,
            method_name,
            value_strings,
            value_enums,
            optional::<FieldStyle>::from_v(FieldStyle::Undefined),
        ),
        &raw mut style,
    ) {
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 2. Let displayDefault be "always".
    let mut display_default = JSDurationFormatDisplay::Always;
    // 3. If style is undefined, then
    if matches!(style, FieldStyle::Undefined) {
        // a. If baseStyle is "digital", then
        if matches!(base_style, JSDurationFormatStyle::Digital) {
            // i. If unit is not one of "hours", "minutes", or "seconds", then
            if !matches!(unit, Unit::Hours | Unit::Minutes | Unit::Seconds) {
                // a. Set displayDefault to "auto".
                display_default = JSDurationFormatDisplay::Auto;
            }
            // ii. Set style to digitalBase.
            style = digital_base;
            // b. Else
        } else {
            // i. if prevStyle is "fractional", "numeric", or "2-digit", then
            if matches!(prev_style, FieldStyle::Fractional | FieldStyle::Numeric | FieldStyle::_2Digit) {
                // 1. If unit is not one of "minutes" or "seconds", then
                if !matches!(unit, Unit::Minutes | Unit::Seconds) {
                    // a. Set displayDefault to "auto".
                    display_default = JSDurationFormatDisplay::Auto;
                }
                // 2. Set style to "numeric".
                style = FieldStyle::Numeric;
                // iii. Else,
            } else {
                // 1. Set displayDefault to "auto".
                display_default = JSDurationFormatDisplay::Auto;
                // 2. Set style to baseStyle.
                match base_style {
                    JSDurationFormatStyle::Long => {
                        style = FieldStyle::Long;
                    }
                    JSDurationFormatStyle::Short => {
                        style = FieldStyle::Short;
                    }
                    JSDurationFormatStyle::Narrow => {
                        style = FieldStyle::Narrow;
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
        }
    }
    // 4. If style is "numeric", then
    if matches!(style, FieldStyle::Numeric) {
        // a. If unit is one of "milliseconds", "microseconds", or "nanoseconds",
        // then
        if matches!(unit, Unit::Milliseconds | Unit::Microseconds | Unit::Nanoseconds) {
            // i. Set style to "fractional".
            style = FieldStyle::Fractional;
            // ii. Set displayDefault to "auto".
            display_default = JSDurationFormatDisplay::Auto;
        }
    }
    // 5. Let displayField be the string-concatenation of unit and "Display".
    // 6. Let display be ? GetOption(options, displayField, "string", « "auto",
    // "always" », displayDefault).
    let mut display = JSDurationFormatDisplay::Auto;
    if !Maybe::<JSDurationFormatDisplay>::to(
        &get_string_option_string_view_js_duration_format_display(
            isolate,
            options,
            display_field,
            method_name,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"auto".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"always".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<JSDurationFormatDisplay, *const JSDurationFormatDisplay>::from_array_arr::<2>(&array::<
                JSDurationFormatDisplay,
                2,
            > {
                __elems: [JSDurationFormatDisplay::Auto, JSDurationFormatDisplay::Always],
            }),
            optional::<JSDurationFormatDisplay>::from_v_ref(display_default),
        ),
        &raw mut display,
    ) {
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 7. If display is "always" and style is "fractional", then
    if matches!(display, JSDurationFormatDisplay::Always) && matches!(style, FieldStyle::Fractional) {
        // a. Throw a RangeError exception.
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_handle_direct_handle::<JSReceiver>(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    FactoryBase::<Factory>::object_string_2::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    options,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 8. If prevStyle is "fractional", then
    if matches!(prev_style, FieldStyle::Fractional) {
        // a. If style is not "fractional", then
        if !matches!(style, FieldStyle::Fractional) {
            // i. Throw a RangeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_handle_direct_handle::<JSReceiver>(
                        Isolate::factory(isolate),
                        MessageTemplate::Invalid,
                        FactoryBase::<Factory>::object_string_2::<Isolate>(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                        options,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
        }
    }
    // 7. If prevStyle is "numeric" or "2-digit", then
    if matches!(prev_style, FieldStyle::Numeric | FieldStyle::_2Digit) {
        // a. If style is not "fractional", "numeric" or "2-digit", then
        if !matches!(style, FieldStyle::Fractional | FieldStyle::Numeric | FieldStyle::_2Digit) {
            // i. Throw a RangeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_handle_direct_handle::<JSReceiver>(
                        Isolate::factory(isolate),
                        MessageTemplate::Invalid,
                        FactoryBase::<Factory>::object_string_2::<Isolate>(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                        options,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
        }
        // b. If unit is "minutes" or "seconds", then
        if matches!(unit, Unit::Minutes | Unit::Seconds) {
            // i. Set style to "2-digit".
            style = FieldStyle::_2Digit;
        }
    }
    // 8. Return the Record { [[Style]]: style, [[Display]]: display }.
    just_move::<DurationUnitOptions>(DurationUnitOptions { style, display })
}

pub unsafe fn get_separator(l: *const Locale) -> JSDurationFormatSeparator {
    let mut status = U_ZERO_ERROR;
    rt::object!(DateFormatSymbols, sym = construct_with_locale(l, &raw mut status));
    if u_failure(status) != 0 {
        return JSDurationFormatSeparator::Colon;
    }
    rt::object!(sep = UnicodeString::construct());
    get_time_separator_string(sym, sep);
    if UnicodeString::length(sep) != 1 {
        return JSDurationFormatSeparator::Colon;
    }
    match UnicodeString::char_at(sep, 0) {
        46 /* '.' */ => JSDurationFormatSeparator::FullStop,
        65306 => JSDurationFormatSeparator::FullwidthColon,
        1643 => JSDurationFormatSeparator::ArabicDecimalSeparator,
        // By default, or if we get anything else, just use ':'.
        _ => JSDurationFormatSeparator::Colon,
    }
}

impl JSDurationFormat {
    /// Creates duration format object with properties derived from input
    /// locales and options.
    pub unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<Self> {
        let stack_check = StackLimitCheck::new(isolate);
        if StackLimitCheck::js_has_overflowed(&raw const stack_check, (16 * KB) as usize) {
            Isolate::stack_overflow(isolate);
            return MaybeDirectHandle::new();
        }
        let factory = Isolate::factory(isolate);
        // 3. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::scoped!(VectorStringAllocator, requested_locales = VectorStringAllocator::new());
        if {
            rt::temp!(t, Maybe<VectorStringAllocator>);
            Intl::canonicalize_locale_list(t.p(), isolate, locales, false);
            !Maybe::<VectorStringAllocator>::to_string(t.live(), &raw mut requested_locales)
        } {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 4. Let options be ? GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !get_options_object(isolate, input_options, method_name).to(&raw mut options) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        let mut matcher = MatcherOption::BestFit;
        if !Maybe::<MatcherOption>::to(&Intl::get_locale_matcher(isolate, options, method_name), &raw mut matcher) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 6. Let numberingSystem be ? GetOption(options, "numberingSystem", "string",
        // undefined, undefined).
        //
        // 7. If numberingSystem is not undefined, then
        //
        // a. If numberingSystem does not match the Unicode Locale Identifier type
        // nonterminal, throw a range_error exception.
        // Note: The matching test and throw in Step 7-a is throw inside
        // Intl::get_numbering_system.
        rt::object!(basic_string<i8>, numbering_system_str = <basic_string<i8>>::construct());
        let mut get = false;
        if !Maybe::<bool>::to(
            &Intl::get_numbering_system_isolate(isolate, options, method_name, numbering_system_str),
            &raw mut get,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Let opt be the Record { [[localeMatcher]]: matcher, [[nu]]:
        // numberingSystem }.
        // 9. Let r be ResolveLocale(%DurationFormat%.[[AvailableLocales]],
        // requestedLocales, opt, %DurationFormat%.[[RelevantExtensionKeys]],
        // %DurationFormat%.[[LocaleData]]).
        rt::object!(r = ResolvedLocale::construct());
        if {
            rt::temp!(t, [basic_string<i8>; 1]);
            rt::temp!(t_3, SetStringString);
            rt::temp!(t_2, Maybe<ResolvedLocale>);
            Intl::resolve_locale(
                t_2.p(),
                isolate,
                Self::get_available_locales(),
                &raw const requested_locales,
                matcher,
                {
                    SetStringString::construct_with_il_string_2(
                        t_3.p(),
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
                    t_3.live()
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
        // 10. Let locale be r.[[locale]].
        rt::object!(Locale, r_locale = construct_copy(&raw const (*r).icu_locale));
        let mut status = U_ZERO_ERROR;
        // 11. Set durationFormat.[[Locale]] to locale.
        // 12. Set durationFormat.[[NumberingSystem]] to r.[[nu]].
        if get {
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
                    r_locale,
                    {
                        rt::local!(StringPiece, v = construct_from_str(c"nu".as_ptr()));
                        *v
                    },
                    StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        rt::object!(Locale, icu_locale = construct_copy(r_locale));
        if get && Intl::is_valid_numbering_system(numbering_system_str) {
            set_unicode_keyword_value(
                r_locale,
                {
                    rt::local!(StringPiece, v = construct_from_str(c"nu".as_ptr()));
                    *v
                },
                StringPiece::from_string(numbering_system_str),
                &raw mut status,
            );
        }
        rt::object!(basic_string<i8>, numbering_system = Intl::get_numbering_system(r_locale));
        let separator = get_separator(r_locale);
        // 13. Let style be ? GetOption(options, "style", "string", « "long", "short",
        // "narrow", "digital" », "long").
        let mut style = JSDurationFormatStyle::Long;
        if !Maybe::<JSDurationFormatStyle>::to(
            &get_string_option_string_view_js_duration_format_style(
                isolate,
                options,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::style_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                method_name,
                SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
                    *const [basic_string_view<i8, CharTraitsI8>; 4],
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
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"digital".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                ])),
                span::<JSDurationFormatStyle, *const JSDurationFormatStyle>::from_array_arr::<4>(&array::<
                    JSDurationFormatStyle,
                    4,
                > {
                    __elems: [
                        JSDurationFormatStyle::Long,
                        JSDurationFormatStyle::Short,
                        JSDurationFormatStyle::Narrow,
                        JSDurationFormatStyle::Digital,
                    ],
                }),
                optional::<JSDurationFormatStyle>::from_v(JSDurationFormatStyle::Short),
            ),
            &raw mut style,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 14. Set durationFormat.[[Style]] to style.
        // 15. Set durationFormat.[[DataLocale]] to r.[[dataLocale]].
        let managed_locale = Managed::<Locale>::from(
            isolate,
            0,
            <shared_ptr<Locale>>::with_p::<UniquePtrLocale, Locale, shared_ptr_shared_ptr_default_delete<Locale, Locale>>(
                clone_const(icu_locale),
            ),
            AllocationType::Young,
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
        if !Maybe::<DurationUnitOptions>::to(
            &get_duration_unit_options(
                isolate,
                Unit::Years,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::years_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::years_display_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                SpanStringViewBasicStringViewConst::from_array_arr::<3>(LONG_SHORT_NARROW_STRINGS.p()),
                span::<FieldStyle, *const FieldStyle>::from_r_field_style(*LONG_SHORT_NARROW_ENUMS.p()),
                FieldStyle::Short,
                FieldStyle::Undefined,
            ),
            &raw mut years_option,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // [[MonthsStyle]] [[MonthsDisplay]] "months" « "long",
        // "short", "narrow" » "short"
        if !Maybe::<DurationUnitOptions>::to(
            &get_duration_unit_options(
                isolate,
                Unit::Months,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::months_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::months_display_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                SpanStringViewBasicStringViewConst::from_array_arr::<3>(LONG_SHORT_NARROW_STRINGS.p()),
                span::<FieldStyle, *const FieldStyle>::from_r_field_style(*LONG_SHORT_NARROW_ENUMS.p()),
                FieldStyle::Short,
                years_option.style,
            ),
            &raw mut months_option,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // [[WeeksStyle]] [[WeeksDisplay]] "weeks" « "long", "short",
        // "narrow" » "short"
        if !Maybe::<DurationUnitOptions>::to(
            &get_duration_unit_options(
                isolate,
                Unit::Weeks,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::weeks_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::weeks_display_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                SpanStringViewBasicStringViewConst::from_array_arr::<3>(LONG_SHORT_NARROW_STRINGS.p()),
                span::<FieldStyle, *const FieldStyle>::from_r_field_style(*LONG_SHORT_NARROW_ENUMS.p()),
                FieldStyle::Short,
                months_option.style,
            ),
            &raw mut weeks_option,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // [[DaysStyle]] [[DaysDisplay]] "days" « "long", "short", "narrow" »
        // "short"
        if !Maybe::<DurationUnitOptions>::to(
            &get_duration_unit_options(
                isolate,
                Unit::Days,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::days_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::days_display_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                options,
                style,
                SpanStringViewBasicStringViewConst::from_array_arr::<3>(LONG_SHORT_NARROW_STRINGS.p()),
                span::<FieldStyle, *const FieldStyle>::from_r_field_style(*LONG_SHORT_NARROW_ENUMS.p()),
                FieldStyle::Short,
                weeks_option.style,
            ),
            &raw mut days_option,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // [[HoursStyle]] [[HoursDisplay]] "hours" « "long", "short",
        // "narrow", "numeric", "2-digit" » "numeric"
        if !Maybe::<DurationUnitOptions>::to(
            &get_duration_unit_options(
                isolate,
                Unit::Hours,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::hours_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::hours_display_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                SpanStringViewBasicStringViewConst::from_array_arr::<5>(LONG_SHORT_NARROW_NUMERIC2_DIGIT_STRINGS.p()),
                span::<FieldStyle, *const FieldStyle>::from_r_field_style(*LONG_SHORT_NARROW_NUMERIC2_DIGIT_ENUMS.p()),
                FieldStyle::Numeric,
                days_option.style,
            ),
            &raw mut hours_option,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // [[MinutesStyle]] [[MinutesDisplay]] "minutes" « "long",
        // "short", "narrow", "numeric", "2-digit" » "numeric"
        if !Maybe::<DurationUnitOptions>::to(
            &get_duration_unit_options(
                isolate,
                Unit::Minutes,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::minutes_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::minutes_display_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                SpanStringViewBasicStringViewConst::from_array_arr::<5>(LONG_SHORT_NARROW_NUMERIC2_DIGIT_STRINGS.p()),
                span::<FieldStyle, *const FieldStyle>::from_r_field_style(*LONG_SHORT_NARROW_NUMERIC2_DIGIT_ENUMS.p()),
                FieldStyle::Numeric,
                hours_option.style,
            ),
            &raw mut minutes_option,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // [[SecondsStyle]] [[SecondsDisplay]] "seconds" « "long",
        // "short", "narrow", "numeric", "2-digit" »
        if !Maybe::<DurationUnitOptions>::to(
            &get_duration_unit_options(
                isolate,
                Unit::Seconds,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::seconds_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::seconds_display_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                SpanStringViewBasicStringViewConst::from_array_arr::<5>(LONG_SHORT_NARROW_NUMERIC2_DIGIT_STRINGS.p()),
                span::<FieldStyle, *const FieldStyle>::from_r_field_style(*LONG_SHORT_NARROW_NUMERIC2_DIGIT_ENUMS.p()),
                FieldStyle::Numeric,
                minutes_option.style,
            ),
            &raw mut seconds_option,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // [[MillisecondsStyle]] [[MillisecondsDisplay]] "milliseconds" «
        // "long", "short", "narrow", "numeric" » "numeric"
        if !Maybe::<DurationUnitOptions>::to(
            &get_duration_unit_options(
                isolate,
                Unit::Milliseconds,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::milliseconds_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::milliseconds_display_string::<Isolate>(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                options,
                style,
                SpanStringViewBasicStringViewConst::from_array_arr::<4>(LONG_SHORT_NARROW_NUMERIC_STRINGS.p()),
                span::<FieldStyle, *const FieldStyle>::from_r_field_style(*LONG_SHORT_NARROW_NUMERIC_ENUMS.p()),
                FieldStyle::Numeric,
                seconds_option.style,
            ),
            &raw mut milliseconds_option,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // [[MicrosecondsStyle]] [[MicrosecondsDisplay]] "microseconds" «
        // "long", "short", "narrow", "numeric" » "numeric"
        if !Maybe::<DurationUnitOptions>::to(
            &get_duration_unit_options(
                isolate,
                Unit::Microseconds,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::microseconds_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::microseconds_display_string::<Isolate>(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                options,
                style,
                SpanStringViewBasicStringViewConst::from_array_arr::<4>(LONG_SHORT_NARROW_NUMERIC_STRINGS.p()),
                span::<FieldStyle, *const FieldStyle>::from_r_field_style(*LONG_SHORT_NARROW_NUMERIC_ENUMS.p()),
                FieldStyle::Numeric,
                milliseconds_option.style,
            ),
            &raw mut microseconds_option,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // [[NanosecondsStyle]] [[NanosecondsDisplay]] "nanoseconds" «
        // "long", "short", "narrow", "numeric" » "numeric"
        if !Maybe::<DurationUnitOptions>::to(
            &get_duration_unit_options(
                isolate,
                Unit::Nanoseconds,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::nanoseconds_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::nanoseconds_display_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                options,
                style,
                SpanStringViewBasicStringViewConst::from_array_arr::<4>(LONG_SHORT_NARROW_NUMERIC_STRINGS.p()),
                span::<FieldStyle, *const FieldStyle>::from_r_field_style(*LONG_SHORT_NARROW_NUMERIC_ENUMS.p()),
                FieldStyle::Numeric,
                microseconds_option.style,
            ),
            &raw mut nanoseconds_option,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 18. Set durationFormat.[[FractionalDigits]] to ? GetNumberOption(options,
        // "fractionalDigits", 0, 9, undefined).
        let mut fractional_digits: i32 = 0;
        if !Maybe::<i32>::to(
            &get_number_option(
                isolate,
                options,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::fractional_digits_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                0,
                9,
                Self::UNDEFINED_FRACTIONAL_DIGITS as i32,
            ),
            &raw mut fractional_digits,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::local!(fmt, LocalizedNumberFormatter);
        {
            rt::temp!(t, UnlocalizedNumberFormatter);
            rt::temp!(t_2, UnlocalizedNumberFormatter);
            rounding_mode_mut_2(
                t_2.p(),
                {
                    *t.p() = rt::zeroed!(UnlocalizedNumberFormatter);
                    UnlocalizedNumberFormatter::construct(t.p());
                    t.live()
                } as *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
                UNUM_ROUND_HALFUP,
            );
            locale_mut(fmt, t_2.live(), icu_locale);
        }
        let _fmt = rt::guard(fmt);
        if !<basic_string<i8>>::empty(numbering_system) && !eq_str(numbering_system, c"latn".as_ptr()) {
            {
                rt::temp!(t, LocalizedNumberFormatter);
                adopt_symbols(
                    t.p(),
                    fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                    create_instance_by_name(<basic_string<i8>>::c_str(numbering_system), &raw mut status),
                );
                assign_move_localized_number_formatter(fmt, t.live());
            }
        }
        let managed_number_formatter = Managed::<LocalizedNumberFormatter>::from(
            isolate,
            0,
            make_shared::<*mut LocalizedNumberFormatter, LocalizedNumberFormatter, *mut LocalizedNumberFormatter>(fmt),
            AllocationType::Young,
        );
        // 19. Return durationFormat.
        let duration_format =
            DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
                Factory::new_fast_or_slow_js_object_from_map(factory, map),
            ));
        Self::set_style_flags(duration_format.arrow().arrow().arrow(), StyleFlags::new(0));
        Self::set_display_flags(duration_format.arrow().arrow().arrow(), DisplayFlags::new(0));
        Self::set_style(duration_format.arrow().arrow().arrow(), style);
        Self::set_years_style(duration_format.arrow().arrow().arrow(), years_option.style);
        Self::set_months_style(duration_format.arrow().arrow().arrow(), months_option.style);
        Self::set_weeks_style(duration_format.arrow().arrow().arrow(), weeks_option.style);
        Self::set_days_style(duration_format.arrow().arrow().arrow(), days_option.style);
        Self::set_hours_style(duration_format.arrow().arrow().arrow(), hours_option.style);
        Self::set_minutes_style(duration_format.arrow().arrow().arrow(), minutes_option.style);
        Self::set_seconds_style(duration_format.arrow().arrow().arrow(), seconds_option.style);
        Self::set_milliseconds_style(duration_format.arrow().arrow().arrow(), milliseconds_option.style);
        Self::set_microseconds_style(duration_format.arrow().arrow().arrow(), microseconds_option.style);
        Self::set_nanoseconds_style(duration_format.arrow().arrow().arrow(), nanoseconds_option.style);
        Self::set_separator(duration_format.arrow().arrow().arrow(), separator);
        Self::set_years_display(duration_format.arrow().arrow().arrow(), years_option.display);
        Self::set_months_display(duration_format.arrow().arrow().arrow(), months_option.display);
        Self::set_weeks_display(duration_format.arrow().arrow().arrow(), weeks_option.display);
        Self::set_days_display(duration_format.arrow().arrow().arrow(), days_option.display);
        Self::set_hours_display(duration_format.arrow().arrow().arrow(), hours_option.display);
        Self::set_minutes_display(duration_format.arrow().arrow().arrow(), minutes_option.display);
        Self::set_seconds_display(duration_format.arrow().arrow().arrow(), seconds_option.display);
        Self::set_milliseconds_display(duration_format.arrow().arrow().arrow(), milliseconds_option.display);
        Self::set_microseconds_display(duration_format.arrow().arrow().arrow(), microseconds_option.display);
        Self::set_nanoseconds_display(duration_format.arrow().arrow().arrow(), nanoseconds_option.display);
        Self::set_fractional_digits(duration_format.arrow().arrow().arrow(), fractional_digits);
        Self::set_icu_locale(
            duration_format.arrow().arrow().arrow(),
            managed_locale.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_number_formatter(
            duration_format.arrow().arrow().arrow(),
            managed_number_formatter.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(duration_format)
    }
}

impl Make for JSDurationFormat {
    #[inline(always)]
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSDurationFormat> {
        JSDurationFormat::make(isolate, map, locales, input_options, method_name)
    }
}

pub unsafe fn style_to_string(isolate: *mut Isolate, style: JSDurationFormatStyle) -> DirectHandle<String> {
    match style {
        JSDurationFormatStyle::Long => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::long_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        JSDurationFormatStyle::Short => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::short_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        JSDurationFormatStyle::Narrow => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::narrow_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        JSDurationFormatStyle::Digital => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::digital_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    }
}

pub unsafe fn style_to_string_field_style(isolate: *mut Isolate, style: FieldStyle) -> DirectHandle<String> {
    match style {
        FieldStyle::Long => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::long_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        FieldStyle::Short => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::short_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        FieldStyle::Narrow => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::narrow_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        FieldStyle::Numeric => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::numeric_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        FieldStyle::_2Digit => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::two_digit_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        FieldStyle::Fractional => {
            // Step 3 in Intl.DurationFormat.prototype.resolvedOptions ( )
            // e. If v is "fractional", then
            // ii. Set v to "numeric".
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::numeric_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        }
        FieldStyle::Undefined => unreachable!(),
    }
}

pub unsafe fn display_to_string(isolate: *mut Isolate, display: JSDurationFormatDisplay) -> DirectHandle<String> {
    match display {
        JSDurationFormatDisplay::Auto => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::auto_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        JSDurationFormatDisplay::Always => {
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::always_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        }
    }
}

impl JSDurationFormat {
    pub unsafe fn resolved_options(isolate: *mut Isolate, format: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        let options = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale: DirectHandle<String> = {
            rt::temp!(t, ManagedPtr<Locale>);
            rt::temp!(t_2, Maybe<basic_string<i8>>);
            rt::temp!(t_3, basic_string<i8>);
            Maybe::<basic_string<i8>>::from_just_mut_string(t_3.p(), {
                Intl::to_language_tag(
                    t_2.p(),
                    ManagedPtr::<Locale>::deref({
                        *t.p() = Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                            Self::icu_locale(format.arrow().arrow().arrow()).arrow(),
                        );
                        t.live()
                    }),
                );
                t_2.live()
            });
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                <basic_string<i8>>::c_str(t_3.live()),
                AllocationType::Young,
            ))
        };
        let mut status = U_ZERO_ERROR;
        rt::object!(
            UnicodeString,
            skeleton = to_skeleton(
                ManagedPtr::<LocalizedNumberFormatter>::arrow(
                    &mut rt::scoped(
                        Managed::<LocalizedNumberFormatter>::ptr::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(
                            Self::icu_number_formatter(format.arrow().arrow().arrow()).arrow()
                        )
                    )
                    .0
                ) as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                &raw mut status
            )
        );
        let mut numbering_system = DirectHandle::<String>::new();
        rt::check!(!{
            rt::temp!(t, UnicodeString);
            JSNumberFormat::numbering_system_from_skeleton(t.p(), skeleton);
            !Intl::to_string(isolate, t.live()).to_handle_direct_handle(&raw mut numbering_system)
        }, v8_fatal, c"Intl::ToString(isolate, JSNumberFormat::NumberingSystemFromSkeleton(skeleton)) .ToHandle(&numbering_system)");
        let mut created = false;
        // #table-durationformat-resolvedoptions-properties
        // Table 4: Resolved Options of DurationFormat Instances
        // [[Locale]] "locale"
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::locale_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::from_direct_handle(locale),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        // [[NumberingSystem]] "numberingSystem"
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::numbering_system_string(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_direct_handle(numbering_system),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        // [[Style]] "style"
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::style_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_direct_handle(style_to_string(
                    isolate,
                    Self::style(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::years_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_direct_handle(style_to_string_field_style(
                    isolate,
                    Self::years_style(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::years_display_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_direct_handle(display_to_string(
                    isolate,
                    Self::years_display(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::months_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::from_direct_handle(style_to_string_field_style(
                    isolate,
                    Self::months_style(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::months_display_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_direct_handle(display_to_string(
                    isolate,
                    Self::months_display(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::weeks_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_direct_handle(style_to_string_field_style(
                    isolate,
                    Self::weeks_style(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::weeks_display_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_direct_handle(display_to_string(
                    isolate,
                    Self::weeks_display(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_direct_handle(style_to_string_field_style(
                    isolate,
                    Self::days_style(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_display_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_direct_handle(display_to_string(
                    isolate,
                    Self::days_display(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::hours_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_direct_handle(style_to_string_field_style(
                    isolate,
                    Self::hours_style(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::hours_display_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_direct_handle(display_to_string(
                    isolate,
                    Self::hours_display(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::minutes_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::from_direct_handle(style_to_string_field_style(
                    isolate,
                    Self::minutes_style(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::minutes_display_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::from_direct_handle(display_to_string(
                    isolate,
                    Self::minutes_display(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::seconds_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::from_direct_handle(style_to_string_field_style(
                    isolate,
                    Self::seconds_style(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::seconds_display_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::from_direct_handle(display_to_string(
                    isolate,
                    Self::seconds_display(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::milliseconds_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_direct_handle(style_to_string_field_style(
                    isolate,
                    Self::milliseconds_style(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::milliseconds_display_string::<Isolate>(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                DirectHandle::<Object>::from_direct_handle(display_to_string(
                    isolate,
                    Self::milliseconds_display(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::microseconds_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_direct_handle(style_to_string_field_style(
                    isolate,
                    Self::microseconds_style(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::microseconds_display_string::<Isolate>(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                DirectHandle::<Object>::from_direct_handle(display_to_string(
                    isolate,
                    Self::microseconds_display(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::nanoseconds_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_direct_handle(style_to_string_field_style(
                    isolate,
                    Self::nanoseconds_style(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        if !Maybe::<bool>::to(
            &JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::nanoseconds_display_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::from_direct_handle(display_to_string(
                    isolate,
                    Self::nanoseconds_display(format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            ),
            &raw mut created,
        ) {
            return DirectHandle::new();
        }
        rt::check!(created, v8_fatal, c"created");
        // [[FractionalDigits]] "fractionalDigits"

        // c. If p is "fractionalDigits", then
        let fractional_digits = Self::fractional_digits(format.arrow().arrow().arrow());
        // i. If v is not undefined, set v to 𝔽(v).
        if Self::UNDEFINED_FRACTIONAL_DIGITS != fractional_digits as u32 {
            let fractional_digits_obj =
                direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(fractional_digits), isolate);
            // f. If v is not undefined, then
            // i. Perform ! CreateDataPropertyOrThrow(options, p, v).
            if !Maybe::<bool>::to(
                &JSReceiver::create_data_property(
                    isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                    DirectHandle::<Name>::from_handle_internalized_string(
                        FactoryBase::<Factory>::fractional_digits_string::<Isolate>(
                            factory as *mut FactoryBase<Factory>,
                        ),
                    ),
                    DirectHandle::<Object>::from_direct_handle_smi(fractional_digits_obj),
                    just_move::<ShouldThrow>(ShouldThrow::DontThrow),
                ),
                &raw mut created,
            ) {
                return DirectHandle::new();
            }
            rt::check!(created, v8_fatal, c"created");
        }
        options
    }
}

pub unsafe fn to_u_number_unit_width(style: FieldStyle) -> UNumberUnitWidth {
    match style {
        FieldStyle::Short => UNUM_UNIT_WIDTH_SHORT,
        FieldStyle::Long => UNUM_UNIT_WIDTH_FULL_NAME,
        FieldStyle::Narrow => UNUM_UNIT_WIDTH_NARROW,
        _ => unreachable!(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Part {
    pub part_type: PartType,
    pub type_: basic_string<i8>,
    pub formatted: FormattedNumber,
}

impl Part {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).part_type = (*p1).part_type;
        <basic_string<i8>>::construct_move(&raw mut (*this).type_, &raw mut (*p1).type_);
        construct_move_formatted_number(&raw mut (*this).formatted, &raw mut (*p1).formatted);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        destroy_20(&raw mut (*this).formatted);
        <basic_string<i8>>::destroy(&raw mut (*this).type_);
    }
}

impl ConstructCopy<*mut Part, 0, (), (), (), (), (), (), (), (), (), (), 0> for Part {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { Part::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Part {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Part::destroy(this) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PartType {
    Formatted,
    Separator,
}

impl rt::Destroy for Part {
    #[inline(always)]
    unsafe fn destroy(this: *mut Part) { Part::destroy(this) }
}

pub unsafe fn separator_to_char(separator: JSDurationFormatSeparator) -> u16 {
    match separator {
        JSDurationFormatSeparator::Colon => 58,
        JSDurationFormatSeparator::FullStop => 46,
        JSDurationFormatSeparator::FullwidthColon => 65306,
        JSDurationFormatSeparator::ArabicDecimalSeparator => 1643,
    }
}

pub unsafe fn output(
    type_: *const i8,
    mut value: f64,
    fmt: *const LocalizedNumberFormatter,
    add_to_last: bool,
    mut display_negative_sign: bool,
    negative_duration: bool,
    separator: JSDurationFormatSeparator,
    parts: *mut VectorPartVectorAllocator,
    strings: *mut VectorUnicodeString,
) -> bool {
    rt::object!(LocalizedNumberFormatter, nf_opts = construct_copy_localized_number_formatter(fmt));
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
            rt::temp!(t, LocalizedNumberFormatter);
            sign(t.p(), nf_opts as *const NumberFormatterSettings<LocalizedNumberFormatter>, UNUM_SIGN_NEVER);
            assign_move_localized_number_formatter(nf_opts, t.live());
        }
    }
    let mut status = U_ZERO_ERROR;
    rt::object!(FormattedNumber, formatted = format_double(nf_opts, value, &raw mut status));
    formatted_to_parts(type_, formatted, add_to_last, display_negative_sign, separator, parts, strings)
}

pub unsafe fn formatted_to_parts(
    type_: *const i8,
    formatted: *mut FormattedNumber,
    add_to_last: bool,
    display_negative_sign: bool,
    separator: JSDurationFormatSeparator,
    parts: *mut VectorPartVectorAllocator,
    strings: *mut VectorUnicodeString,
) -> bool {
    let mut status = U_ZERO_ERROR;
    rt::local!(unit_string, UnicodeString);
    ((**(formatted as *const *const FormattedNumberVtable)).to_string)(unit_string, formatted, &raw mut status);
    let _unit_string = rt::guard(unit_string);
    let mut p = rt::room!(Part);
    p.part_type = PartType::Formatted;
    <basic_string<i8>>::construct_with_s(&raw mut p.type_, type_, rt::zeroed!(allocator<i8>));
    construct_move_formatted_number(&raw mut p.formatted, formatted);
    let _p = rt::guard(&raw mut p);
    if add_to_last && !VectorUnicodeString::empty(strings) {
        UnicodeString::append(VectorUnicodeString::back(strings), separator_to_char(separator));
        UnicodeString::add_assign_unicode_string(VectorUnicodeString::back(strings), unit_string);
        if !parts.is_null() {
            rt::scoped!(FormattedNumber, dummy = FormattedNumber::new());
            let mut s = rt::room!(Part);
            s.part_type = PartType::Separator;
            <basic_string<i8>>::construct(&raw mut s.type_);
            construct_move_formatted_number(&raw mut s.formatted, &raw mut dummy);
            let _s = rt::guard(&raw mut s);
            VectorPartAllocator::push_back_move_move_3(VectorPartVectorAllocator::back(parts), &raw mut s);
            VectorPartAllocator::push_back_move_move_3(VectorPartVectorAllocator::back(parts), &raw mut p);
        }
        return display_negative_sign;
    }
    VectorUnicodeString::push_back_unicode_string(strings, unit_string);
    if !parts.is_null() {
        rt::scoped!(VectorPartAllocator, v = VectorPartAllocator::new());
        VectorPartAllocator::push_back_move_move_3(&raw mut v, &raw mut p);
        VectorPartVectorAllocator::push_back_move(parts, &raw mut v);
    }
    display_negative_sign
}

pub unsafe fn output_long_short_or_narrow(
    type_: *const i8,
    value: f64,
    display: JSDurationFormatDisplay,
    fmt: *const LocalizedNumberFormatter,
    add_to_last: bool,
    display_negative_sign: bool,
    negative_duration: bool,
    separator: JSDurationFormatSeparator,
    parts: *mut VectorPartVectorAllocator,
    strings: *mut VectorUnicodeString,
) -> bool {
    if value == 0.0 && matches!(display, JSDurationFormatDisplay::Auto) {
        return display_negative_sign;
    }
    output(type_, value, fmt, add_to_last, display_negative_sign, negative_duration, separator, parts, strings)
}

pub unsafe fn output_long_short_narrow_or_numeric(
    type_: *const i8,
    value: f64,
    display: JSDurationFormatDisplay,
    style: FieldStyle,
    fmt: *const LocalizedNumberFormatter,
    unit: *mut MeasureUnit,
    add_to_last: bool,
    display_negative_sign: bool,
    negative_duration: bool,
    separator: JSDurationFormatSeparator,
    parts: *mut VectorPartVectorAllocator,
    strings: *mut VectorUnicodeString,
) -> bool {
    if value == 0.0 && matches!(display, JSDurationFormatDisplay::Auto) {
        return display_negative_sign;
    }
    if matches!(style, FieldStyle::Numeric) {
        return {
            rt::temp!(t, LocalizedNumberFormatter);
            grouping(t.p(), fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>, UNUM_GROUPING_OFF);
            output(
                type_,
                value,
                t.live(),
                add_to_last,
                display_negative_sign,
                negative_duration,
                separator,
                parts,
                strings,
            )
        };
    }
    {
        rt::temp!(t, LocalizedNumberFormatter);
        rt::temp!(t_2, LocalizedNumberFormatter);
        unit_width_mut(
            t_2.p(),
            {
                imports::unit(t.p(), fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>, unit);
                t.live()
            } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
            to_u_number_unit_width(style),
        );
        output_long_short_or_narrow(
            type_,
            value,
            display,
            t_2.live(),
            add_to_last,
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
pub unsafe fn output_fractional(
    type_: *const i8,
    integer: isize,
    power_of_ten: i32,
    nanoseconds: isize,
    display: JSDurationFormatDisplay,
    style: FieldStyle,
    fmt: *const LocalizedNumberFormatter,
    unit: *mut MeasureUnit,
    mut display_negative_sign: bool,
    negative_duration: bool,
    separator: JSDurationFormatSeparator,
    parts: *mut VectorPartVectorAllocator,
    strings: *mut VectorUnicodeString,
) {
    // k. If value is not 0 or display is not "auto" or displayRequired is "true",
    // then
    if integer == 0 && nanoseconds == 0 && matches!(display, JSDurationFormatDisplay::Auto) {
        return;
    }
    rt::object!(LocalizedNumberFormatter, nf_opts = construct_copy_localized_number_formatter(fmt));
    // i. If displayNegativeSign is true, then
    if display_negative_sign {
        // 1. Set displayNegativeSign to false.
        display_negative_sign = false;
    } else {
        // ii. Else,
        // 1. Perform ! CreateDataPropertyOrThrow(nfOpts, "signDisplay", "never").
        {
            rt::temp!(t, LocalizedNumberFormatter);
            sign(t.p(), nf_opts as *const NumberFormatterSettings<LocalizedNumberFormatter>, UNUM_SIGN_NEVER);
            assign_move_localized_number_formatter(nf_opts, t.live());
        }
    }
    let add_to_last: bool = match style {
        FieldStyle::_2Digit => {
            {
                let mut t = rt::room!(IntegerWidth);
                rt::temp!(t_3, LocalizedNumberFormatter);
                rt::temp!(t_2, LocalizedNumberFormatter);
                grouping_mut(
                    t_2.p(),
                    {
                        integer_width(t_3.p(), nf_opts as *const NumberFormatterSettings<LocalizedNumberFormatter>, {
                            t = rt::same_bytes(zero_fill_to(2));
                            &raw const t
                        });
                        t_3.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    UNUM_GROUPING_OFF,
                );
                assign_move_localized_number_formatter(nf_opts, t_2.live());
            }
            true
        }
        FieldStyle::Numeric => {
            {
                rt::temp!(t, LocalizedNumberFormatter);
                grouping(t.p(), nf_opts as *const NumberFormatterSettings<LocalizedNumberFormatter>, UNUM_GROUPING_OFF);
                assign_move_localized_number_formatter(nf_opts, t.live());
            }
            true
        }
        _ => {
            {
                rt::temp!(t, LocalizedNumberFormatter);
                rt::temp!(t_2, LocalizedNumberFormatter);
                unit_width_mut(
                    t_2.p(),
                    {
                        imports::unit(t.p(), nf_opts as *const NumberFormatterSettings<LocalizedNumberFormatter>, unit);
                        t.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    to_u_number_unit_width(style),
                );
                assign_move_localized_number_formatter(nf_opts, t_2.live());
            }
            false
        }
    };
    // Pass in the value as int64_t and ask ICU to scale down.
    {
        rt::temp!(t, Scale);
        rt::temp!(t_2, LocalizedNumberFormatter);
        scale(t_2.p(), nf_opts as *const NumberFormatterSettings<LocalizedNumberFormatter>, {
            imports::power_of_ten(t.p(), power_of_ten.wrapping_neg());
            t.live()
        });
        assign_move_localized_number_formatter(nf_opts, t_2.live());
    }
    let factor = rt::f80_to_i64(pow_x_rtf80(rt::f80_from_bits(0xa000000000000000, 0x4002), power_of_ten)) as isize;
    let bound: isize = rt::div(isize::MAX, factor).wrapping_sub(1);
    let mut status = U_ZERO_ERROR;
    // Use faster ICU API formatInt if the value fit the precision int64_t,
    // otherwise convert the value to string and use the slower
    // formatDecimal method.
    if (integer as i64).wrapping_abs() < bound as i64 {
        rt::object!(
            FormattedNumber,
            formatted = format_int(nf_opts, nanoseconds.wrapping_add(integer.wrapping_mul(factor)), &raw mut status)
        );
        check_4!(u_success(status), c"U_SUCCESS(status)");
        formatted_to_parts(type_, formatted, add_to_last, display_negative_sign, separator, parts, strings);
    } else {
        rt::object!(
            basic_string<i8>,
            fraction = to_string_isize(if nanoseconds < 0 { nanoseconds.wrapping_neg() } else { nanoseconds })
        );
        rt::object!(basic_string<i8>, digits = to_string_isize(integer));
        // add padding '0' to form total powerOfTen digits after '.'.
        if (<basic_string<i8>>::length(fraction) as i32) < power_of_ten {
            <basic_string<i8>>::append_usize(
                digits,
                (power_of_ten as usize).wrapping_sub(<basic_string<i8>>::length(fraction)),
                b'0' as i8,
            );
        }
        <basic_string<i8>>::append(digits, fraction);
        rt::object!(
            FormattedNumber,
            formatted = format_decimal(
                nf_opts,
                {
                    rt::local!(StringPiece, v = construct_from_str(<basic_string<i8>>::c_str(digits)));
                    *v
                },
                &raw mut status
            )
        );
        check_4!(u_success(status), c"U_SUCCESS(status)");
        formatted_to_parts(type_, formatted, add_to_last, display_negative_sign, separator, parts, strings);
    }
}

pub unsafe fn output_long_short_narrow_numeric_or2_digit(
    type_: *const i8,
    value: f64,
    display: JSDurationFormatDisplay,
    style: FieldStyle,
    fmt: *const LocalizedNumberFormatter,
    unit: *mut MeasureUnit,
    maybe_add_to_last: bool,
    display_required: bool,
    display_negative_sign: bool,
    negative_duration: bool,
    separator: JSDurationFormatSeparator,
    parts: *mut VectorPartVectorAllocator,
    strings: *mut VectorUnicodeString,
) -> bool {
    // k. If value is not 0 or display is not "auto" or displayRequired is "true",
    // then
    if value != 0.0 || !matches!(display, JSDurationFormatDisplay::Auto) || display_required {
        if matches!(style, FieldStyle::_2Digit) {
            return {
                let mut t = rt::room!(IntegerWidth);
                rt::temp!(t_2, LocalizedNumberFormatter);
                rt::temp!(t_3, LocalizedNumberFormatter);
                grouping_mut(
                    t_3.p(),
                    {
                        integer_width(t_2.p(), fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>, {
                            t = rt::same_bytes(zero_fill_to(2));
                            &raw const t
                        });
                        t_2.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    UNUM_GROUPING_OFF,
                );
                output(
                    type_,
                    value,
                    t_3.live(),
                    maybe_add_to_last,
                    display_negative_sign,
                    negative_duration,
                    separator,
                    parts,
                    strings,
                )
            };
        }
        let add_to_last = maybe_add_to_last && matches!(style, FieldStyle::Numeric);
        return {
            rt::temp!(t, MeasureUnit);
            construct_copy_measure_unit(t.p(), unit);
            output_long_short_narrow_or_numeric(
                type_,
                value,
                display,
                style,
                fmt,
                t.live(),
                add_to_last,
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

pub unsafe fn display_required(df: DirectHandle<JSDurationFormat>, record: *const DurationRecord) -> bool {
    // 9-h. Let displayRequired be "false".
    // 9-i. Let hoursStyle be durationFormat.[[HoursStyle]].
    // 9-j-i. If hoursStyle is "numeric" or "2-digit", then
    if matches!(JSDurationFormat::hours_style(df.arrow().arrow().arrow()), FieldStyle::Numeric)
        || matches!(JSDurationFormat::hours_style(df.arrow().arrow().arrow()), FieldStyle::_2Digit)
    {
        // 1. Let hoursDisplay be durationFormat.[[HoursDisplay]].
        // 2. Let hoursValue be durationFormat.[[HoursValue]].
        // 3. If hoursDisplay is "always" or hoursValue is not 0, then
        if matches!(JSDurationFormat::hours_display(df.arrow().arrow().arrow()), JSDurationFormatDisplay::Always)
            || (*record).time_duration.hours != 0.0
        {
            // a. Let secondsDisplay be durationFormat.[[SecondsDisplay]].
            // c. If secondsDisplay is "always" or duration.[[Second]] is not 0, or
            // duration.[[Milliseconds]] is not 0, or duration.[[Microseconds]] is not
            // 0, or duration.[[Nanoseconds]] is not 0, then
            if matches!(JSDurationFormat::seconds_display(df.arrow().arrow().arrow()), JSDurationFormatDisplay::Always)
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

pub unsafe fn duration_record_to_list_of_formatted_number(
    df: DirectHandle<JSDurationFormat>,
    fmt: *const LocalizedNumberFormatter,
    record: *const DurationRecord,
    parts: *mut VectorPartVectorAllocator,
    strings: *mut VectorUnicodeString,
) {
    let separator = JSDurationFormat::separator(df.arrow().arrow().arrow());
    // 4. Let displayNegativeSign be true.
    let mut display_negative_sign = true;
    let negative_duration = DurationRecord::sign(record) == -1;
    {
        rt::temp!(t, MeasureUnit);
        rt::temp!(t_2, LocalizedNumberFormatter);
        rt::temp!(t_3, LocalizedNumberFormatter);
        display_negative_sign = output_long_short_or_narrow(
            c"year".as_ptr(),
            (*record).years,
            JSDurationFormat::years_display(df.arrow().arrow().arrow()),
            {
                unit_width_mut(
                    t_3.p(),
                    {
                        unit(t_2.p(), fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>, {
                            get_year(t.p());
                            t.live()
                        });
                        t_2.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    to_u_number_unit_width(JSDurationFormat::years_style(df.arrow().arrow().arrow())),
                );
                t_3.live()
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
        rt::temp!(t, MeasureUnit);
        rt::temp!(t_2, LocalizedNumberFormatter);
        rt::temp!(t_3, LocalizedNumberFormatter);
        display_negative_sign = output_long_short_or_narrow(
            c"month".as_ptr(),
            (*record).months,
            JSDurationFormat::months_display(df.arrow().arrow().arrow()),
            {
                unit_width_mut(
                    t_3.p(),
                    {
                        unit(t_2.p(), fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>, {
                            get_month(t.p());
                            t.live()
                        });
                        t_2.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    to_u_number_unit_width(JSDurationFormat::months_style(df.arrow().arrow().arrow())),
                );
                t_3.live()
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
        rt::temp!(t, MeasureUnit);
        rt::temp!(t_2, LocalizedNumberFormatter);
        rt::temp!(t_3, LocalizedNumberFormatter);
        display_negative_sign = output_long_short_or_narrow(
            c"week".as_ptr(),
            (*record).weeks,
            JSDurationFormat::weeks_display(df.arrow().arrow().arrow()),
            {
                unit_width_mut(
                    t_3.p(),
                    {
                        unit(t_2.p(), fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>, {
                            get_week(t.p());
                            t.live()
                        });
                        t_2.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    to_u_number_unit_width(JSDurationFormat::weeks_style(df.arrow().arrow().arrow())),
                );
                t_3.live()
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
        rt::temp!(t, MeasureUnit);
        rt::temp!(t_2, LocalizedNumberFormatter);
        rt::temp!(t_3, LocalizedNumberFormatter);
        display_negative_sign = output_long_short_or_narrow(
            c"day".as_ptr(),
            (*record).time_duration.days,
            JSDurationFormat::days_display(df.arrow().arrow().arrow()),
            {
                unit_width_mut(
                    t_3.p(),
                    {
                        unit(t_2.p(), fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>, {
                            get_day(t.p());
                            t.live()
                        });
                        t_2.live()
                    } as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
                    to_u_number_unit_width(JSDurationFormat::days_style(df.arrow().arrow().arrow())),
                );
                t_3.live()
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
        rt::temp!(t, MeasureUnit);
        display_negative_sign = output_long_short_narrow_numeric_or2_digit(
            c"hour".as_ptr(),
            (*record).time_duration.hours,
            JSDurationFormat::hours_display(df.arrow().arrow().arrow()),
            JSDurationFormat::hours_style(df.arrow().arrow().arrow()),
            fmt,
            {
                get_hour(t.p());
                t.live()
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
    let minute_could_add_to_last =
        matches!(JSDurationFormat::hours_style(df.arrow().arrow().arrow()), FieldStyle::Numeric)
            || matches!(JSDurationFormat::hours_style(df.arrow().arrow().arrow()), FieldStyle::_2Digit);
    {
        rt::temp!(t, MeasureUnit);
        display_negative_sign = output_long_short_narrow_numeric_or2_digit(
            c"minute".as_ptr(),
            (*record).time_duration.minutes,
            JSDurationFormat::minutes_display(df.arrow().arrow().arrow()),
            JSDurationFormat::minutes_style(df.arrow().arrow().arrow()),
            fmt,
            {
                get_minute(t.p());
                t.live()
            },
            minute_could_add_to_last,
            display_required(df, record),
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        );
    }
    let fractional_digits = JSDurationFormat::fractional_digits(df.arrow().arrow().arrow());
    // 2. If durationFormat.[[FractionalDigits]] is undefined, then
    let maximum_fraction_digits: i32;
    let minimum_fraction_digits: i32;
    if fractional_digits as u32 == JSDurationFormat::UNDEFINED_FRACTIONAL_DIGITS {
        // a. Let maximumFractionDigits be 9𝔽.
        maximum_fraction_digits = 9;
        // b. Let minimumFractionDigits be +0𝔽.
        minimum_fraction_digits = 0;
    } else {
        // 3. Else,
        // a. Let maximumFractionDigits be 𝔽(durationFormat.[[FractionalDigits]]).
        maximum_fraction_digits = fractional_digits;
        // b. Let minimumFractionDigits be 𝔽(durationFormat.[[FractionalDigits]]).
        minimum_fraction_digits = fractional_digits;
    }
    // 4. Perform ! CreateDataPropertyOrThrow(nfOpts, "maximumFractionDigits",
    // maximumFractionDigits ).
    // 5. Perform ! CreateDataPropertyOrThrow(nfOpts, "minimumFractionDigits",
    // minimumFractionDigits ).
    // 6. Perform ! CreateDataPropertyOrThrow(nfOpts, "roundingMode",
    // "trunc").
    rt::local!(nf_ops, LocalizedNumberFormatter);
    {
        let mut t = rt::room!(FractionPrecision);
        rt::temp!(t_2, LocalizedNumberFormatter);
        precision(t_2.p(), fmt as *const NumberFormatterSettings<LocalizedNumberFormatter>, {
            t = rt::same_bytes(min_max_fraction(minimum_fraction_digits, maximum_fraction_digits));
            &raw const t.base
        });
        rounding_mode_mut(
            nf_ops,
            t_2.live() as *mut NumberFormatterSettings<LocalizedNumberFormatter>,
            UNUM_ROUND_DOWN,
        );
    }
    let _nf_ops = rt::guard(nf_ops);
    if matches!(JSDurationFormat::milliseconds_style(df.arrow().arrow().arrow()), FieldStyle::Fractional) {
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
            rt::temp!(t, MeasureUnit);
            output_fractional(
                c"second".as_ptr(),
                seconds,
                9,
                nanoseconds,
                JSDurationFormat::seconds_display(df.arrow().arrow().arrow()),
                JSDurationFormat::seconds_style(df.arrow().arrow().arrow()),
                nf_ops,
                {
                    get_second(t.p());
                    t.live()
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
        rt::temp!(t, MeasureUnit);
        display_negative_sign = output_long_short_narrow_numeric_or2_digit(
            c"second".as_ptr(),
            (*record).time_duration.seconds,
            JSDurationFormat::seconds_display(df.arrow().arrow().arrow()),
            JSDurationFormat::seconds_style(df.arrow().arrow().arrow()),
            fmt,
            {
                get_second(t.p());
                t.live()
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
    if matches!(JSDurationFormat::microseconds_style(df.arrow().arrow().arrow()), FieldStyle::Fractional) {
        // 1. Set value to value + AddFractionalDigits(durationFormat, duration).
        let mut nanoseconds: isize =
            rt::f64_to_isize((*record).time_duration.nanoseconds + (*record).time_duration.microseconds * 1e03);
        let milliseconds: isize =
            rt::f64_to_isize((*record).time_duration.milliseconds + (nanoseconds as i64 / 1000000) as f64);
        nanoseconds = (nanoseconds as i64 % 1000000) as isize;
        {
            rt::temp!(t, MeasureUnit);
            output_fractional(
                c"millisecond".as_ptr(),
                milliseconds,
                6,
                nanoseconds,
                JSDurationFormat::milliseconds_display(df.arrow().arrow().arrow()),
                JSDurationFormat::milliseconds_style(df.arrow().arrow().arrow()),
                nf_ops,
                {
                    get_millisecond(t.p());
                    t.live()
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
        rt::temp!(t, MeasureUnit);
        display_negative_sign = output_long_short_narrow_or_numeric(
            c"millisecond".as_ptr(),
            (*record).time_duration.milliseconds,
            JSDurationFormat::milliseconds_display(df.arrow().arrow().arrow()),
            JSDurationFormat::milliseconds_style(df.arrow().arrow().arrow()),
            fmt,
            {
                get_millisecond(t.p());
                t.live()
            },
            false,
            display_negative_sign,
            negative_duration,
            separator,
            parts,
            strings,
        );
    }
    if matches!(JSDurationFormat::nanoseconds_style(df.arrow().arrow().arrow()), FieldStyle::Fractional) {
        // 1. Set value to value + AddFractionalDigits(durationFormat, duration).
        let mut nanoseconds: isize = rt::f64_to_isize((*record).time_duration.nanoseconds);
        let microseconds: isize =
            rt::f64_to_isize((*record).time_duration.microseconds + (nanoseconds as i64 / 1000) as f64);
        nanoseconds = (nanoseconds as i64 % 1000) as isize;
        {
            rt::temp!(t, MeasureUnit);
            output_fractional(
                c"microsecond".as_ptr(),
                microseconds,
                3,
                nanoseconds,
                JSDurationFormat::microseconds_display(df.arrow().arrow().arrow()),
                JSDurationFormat::microseconds_style(df.arrow().arrow().arrow()),
                nf_ops,
                {
                    get_microsecond(t.p());
                    t.live()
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
        rt::temp!(t, MeasureUnit);
        display_negative_sign = output_long_short_narrow_or_numeric(
            c"microsecond".as_ptr(),
            (*record).time_duration.microseconds,
            JSDurationFormat::microseconds_display(df.arrow().arrow().arrow()),
            JSDurationFormat::microseconds_style(df.arrow().arrow().arrow()),
            fmt,
            {
                get_microsecond(t.p());
                t.live()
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
        rt::temp!(t, MeasureUnit);
        output_long_short_narrow_or_numeric(
            c"nanosecond".as_ptr(),
            (*record).time_duration.nanoseconds,
            JSDurationFormat::nanoseconds_display(df.arrow().arrow().arrow()),
            JSDurationFormat::nanoseconds_style(df.arrow().arrow().arrow()),
            fmt,
            {
                get_nanosecond(t.p());
                t.live()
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

pub unsafe fn style_to_width(style: JSDurationFormatStyle) -> UListFormatterWidth {
    match style {
        JSDurationFormatStyle::Long => ULISTFMT_WIDTH_WIDE,
        JSDurationFormatStyle::Narrow => ULISTFMT_WIDTH_NARROW,
        JSDurationFormatStyle::Short | JSDurationFormatStyle::Digital => ULISTFMT_WIDTH_SHORT,
    }
}

pub trait PartitionDurationFormatPattern<T>: Sized {
    unsafe fn partition_duration_format_pattern(
        isolate: *mut Isolate,
        df: DirectHandle<JSDurationFormat>,
        record: *const DurationRecord,
        method_name: *const i8,
    ) -> MaybeDirectHandle<T>;
}

/// The last two arguments passed to the  Format function is only needed
/// for Format function to output detail structure and not needed if the
/// Format only needs to output a String.
pub unsafe fn partition_duration_format_pattern_js_array(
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
    let list_style = style_to_width(JSDurationFormat::style(df.arrow().arrow().arrow()));
    // 9. Let lf be ! Construct(%ListFormat%, « durationFormat.[[Locale]], lfOpts
    // »).
    let mut status = U_ZERO_ERROR;
    rt::object!(
        Locale,
        icu_locale = construct_copy(ManagedPtr::<Locale>::deref(
            &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                JSDurationFormat::icu_locale(df.arrow().arrow().arrow()).arrow()
            ))
            .0
        ))
    );
    rt::scoped!(
        UniquePtrListFormatter,
        formatter = UniquePtrListFormatter::with_p(create_instance_u_list_formatter_type(
            icu_locale,
            type_,
            list_style,
            &raw mut status
        ))
    );
    rt::scoped!(VectorPartVectorAllocator, list = VectorPartVectorAllocator::new());
    let parts = &raw mut list;
    rt::scoped!(VectorUnicodeString, string_list = VectorUnicodeString::new());
    duration_record_to_list_of_formatted_number(
        df,
        ManagedPtr::<LocalizedNumberFormatter>::deref(
            &mut rt::scoped(Managed::<LocalizedNumberFormatter>::ptr::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(
                JSDurationFormat::icu_number_formatter(df.arrow().arrow().arrow()).arrow(),
            ))
            .0,
        ),
        record,
        parts,
        &raw mut string_list,
    );
    rt::object!(
        FormattedList,
        formatted = format_strings_to_value(
            formatter.arrow(),
            VectorUnicodeString::data(&raw mut string_list),
            VectorUnicodeString::size(&raw const string_list) as i32,
            &raw mut status
        )
    );
    formatted_list_to_js_array(
        isolate,
        formatted as *const FormattedValue,
        parts,
        JSDurationFormat::separator(df.arrow().arrow().arrow()),
    )
}

pub unsafe fn partition_duration_format_pattern_string(
    isolate: *mut Isolate,
    df: DirectHandle<JSDurationFormat>,
    record: *const DurationRecord,
    method_name: *const i8,
) -> MaybeDirectHandle<String> {
    // 4. Let lfOpts be ! OrdinaryObjectCreate(null).
    // 5. Perform ! CreateDataPropertyOrThrow(lfOpts, "type", "unit").
    let type_ = ULISTFMT_TYPE_UNITS;
    // 6. Let listStyle be durationFormat.[[Style]].
    // 7. If listStyle is "digital", then
    // a. Set listStyle to "short".
    // 8. Perform ! CreateDataPropertyOrThrow(lfOpts, "style", listStyle).
    let list_style = style_to_width(JSDurationFormat::style(df.arrow().arrow().arrow()));
    // 9. Let lf be ! Construct(%ListFormat%, « durationFormat.[[Locale]], lfOpts
    // »).
    let mut status = U_ZERO_ERROR;
    rt::object!(
        Locale,
        icu_locale = construct_copy(ManagedPtr::<Locale>::deref(
            &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                JSDurationFormat::icu_locale(df.arrow().arrow().arrow()).arrow()
            ))
            .0
        ))
    );
    rt::scoped!(
        UniquePtrListFormatter,
        formatter = UniquePtrListFormatter::with_p(create_instance_u_list_formatter_type(
            icu_locale,
            type_,
            list_style,
            &raw mut status
        ))
    );
    rt::scoped!(VectorPartVectorAllocator, list = VectorPartVectorAllocator::new());
    let parts: *mut VectorPartVectorAllocator = std::ptr::null_mut::<VectorPartVectorAllocator>();
    rt::scoped!(VectorUnicodeString, string_list = VectorUnicodeString::new());
    duration_record_to_list_of_formatted_number(
        df,
        ManagedPtr::<LocalizedNumberFormatter>::deref(
            &mut rt::scoped(Managed::<LocalizedNumberFormatter>::ptr::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(
                JSDurationFormat::icu_number_formatter(df.arrow().arrow().arrow()).arrow(),
            ))
            .0,
        ),
        record,
        parts,
        &raw mut string_list,
    );
    rt::object!(
        FormattedList,
        formatted = format_strings_to_value(
            formatter.arrow(),
            VectorUnicodeString::data(&raw mut string_list),
            VectorUnicodeString::size(&raw const string_list) as i32,
            &raw mut status
        )
    );
    formatted_to_string(
        isolate,
        formatted as *const FormattedValue,
        parts,
        JSDurationFormat::separator(df.arrow().arrow().arrow()),
    )
}

impl PartitionDurationFormatPattern<JSArray> for *mut Isolate {
    #[inline(always)]
    unsafe fn partition_duration_format_pattern(
        isolate: Self,
        df: DirectHandle<JSDurationFormat>,
        record: *const DurationRecord,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSArray> {
        partition_duration_format_pattern_js_array(isolate, df, record, method_name)
    }
}

impl PartitionDurationFormatPattern<String> for *mut Isolate {
    #[inline(always)]
    unsafe fn partition_duration_format_pattern(
        isolate: Self,
        df: DirectHandle<JSDurationFormat>,
        record: *const DurationRecord,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String> {
        partition_duration_format_pattern_string(isolate, df, record, method_name)
    }
}

pub unsafe fn format_common<T: Copy>(
    isolate: *mut Isolate,
    df: DirectHandle<JSDurationFormat>,
    duration: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<T>
where
    *mut Isolate: PartitionDurationFormatPattern<T>,
{
    // 1. Let df be this value.
    // 2. Perform ? RequireInternalSlot(df, [[InitializedDurationFormat]]).
    let mut record = rt::room!(DurationRecord);
    // 3. Let duration be ?ToTemporalDuration(durationLike).
    if !Maybe::<DurationRecord>::to_ptr_2(
        &to_temporal_duration_as_record(isolate, duration, method_name),
        &raw mut record,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 5. Let parts be ! PartitionDurationFormatPattern(df, record).
    <*mut Isolate as PartitionDurationFormatPattern<T>>::partition_duration_format_pattern(
        isolate,
        df,
        &raw const record,
        method_name,
    )
}

pub unsafe fn formatted_to_string(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    parts: *const VectorPartVectorAllocator,
    p4: JSDurationFormatSeparator,
) -> MaybeDirectHandle<String> {
    Intl::formatted_to_string(isolate, formatted)
}

pub unsafe fn formatted_list_to_js_array(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    parts: *const VectorPartVectorAllocator,
    separator: JSDurationFormatSeparator,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
        factory,
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    rt::object!(ConstrainedFieldPosition, cfpos = construct_6());
    constrain_category(cfpos, UFIELD_CATEGORY_LIST as i32);
    let mut index: i32 = 0;
    let mut part_index: i32 = 0;
    let mut status = U_ZERO_ERROR;
    rt::local!(string, UnicodeString);
    ((**(formatted as *const *const FormattedValueVtable)).to_string)(string, formatted, &raw mut status);
    let _string = rt::guard(string);
    while ((**(formatted as *const *const FormattedValueVtable)).next_position)(formatted, cfpos, &raw mut status) != 0
        && u_success(status) != 0
    {
        if ConstrainedFieldPosition::get_field(cfpos) == ULISTFMT_ELEMENT_FIELD as i32 {
            let range = VectorPartVectorAllocator::at_const(parts, part_index as usize);
            part_index = part_index.wrapping_add(1);
            for it in rt::each(VectorPartAllocator::begin_const(range).__i, VectorPartAllocator::end_const(range).__i) {
                match (*it).part_type {
                    PartType::Separator => {
                        rt::object!(UnicodeString, sep = construct_from_u16(separator_to_char(separator)));
                        let mut separator_string = DirectHandle::<String>::new();
                        if !Intl::to_string(isolate, sep).to_direct_handle(&raw mut separator_string) {
                            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        Intl::add_element(
                            isolate,
                            array,
                            index as u32,
                            DirectHandle::<String>::from_handle_internalized_string(
                                FactoryBase::<Factory>::literal_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                            ),
                            separator_string,
                        );
                        index = index.wrapping_add(1);
                    }
                    PartType::Formatted => {
                        let type_string =
                            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                                factory as *mut FactoryBase<Factory>,
                                <basic_string<i8>>::c_str(&raw const (*it).type_),
                                AllocationType::Young,
                            ));
                        let index_after_add = Intl::add_number_elements(
                            isolate,
                            &raw const (*it).formatted.base,
                            array,
                            index,
                            type_string,
                        );
                        maybe_return!(index_after_add, MaybeDirectHandle::<JSArray>::new());
                        index = Maybe::<i32>::from_just(&raw const index_after_add);
                    }
                }
            }
        } else {
            let mut substring = DirectHandle::<String>::new();
            if !Intl::to_string_with_begin(
                isolate,
                string,
                ConstrainedFieldPosition::get_start(cfpos),
                ConstrainedFieldPosition::get_limit(cfpos),
            )
            .to(&raw mut substring)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            Intl::add_element(
                isolate,
                array,
                index as u32,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::literal_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                substring,
            );
            index = index.wrapping_add(1);
        }
    }
    if u_failure(status) != 0 {
        throw_new_error_2!(isolate);
    }
    JSObject::validate_elements(isolate, <Tagged<JSObject>>::from_tagged::<JSArray>(array.deref()));
    MaybeDirectHandle::from_direct_handle(array)
}

impl JSDurationFormat {
    pub unsafe fn format(
        isolate: *mut Isolate,
        df: DirectHandle<Self>,
        duration: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        let method_name: *const i8 = c"Intl.DurationFormat.prototype.format".as_ptr();
        format_common::<String>(isolate, df, duration, method_name)
    }

    pub unsafe fn format_to_parts(
        isolate: *mut Isolate,
        df: DirectHandle<Self>,
        duration: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        let method_name: *const i8 = c"Intl.DurationFormat.prototype.formatToParts".as_ptr();
        format_common::<JSArray>(isolate, df, duration, method_name)
    }

    pub unsafe fn get_available_locales() -> *const SetStringString { JSNumberFormat::get_available_locales() }

    pub unsafe fn temporal_to_locale_string(
        isolate: *mut Isolate,
        duration: DirectHandle<JSReceiver>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        let method_name: *const i8 = c"Temporal.Duration.prototype.toLocaleString".as_ptr();
        // 3. Let formatter be ? Construct(%Intl.DurationFormat%, « locales,
        // options »).
        let constructor = DirectHandle::<JSFunction>::with_object(
            Context::intl_duration_format_function(
                Context::native_context(Isolate::context(isolate).arrow()).arrow() as *const Context
            ),
            isolate,
        );
        let map = DirectHandle::<Map>::from_handle(
            JSFunction::get_derived_map(
                isolate,
                constructor,
                DirectHandle::<JSReceiver>::from_direct_handle_js_function(constructor),
            )
            .to_handle_checked(),
        );
        let mut df = DirectHandle::<Self>::new();
        assign_return_on_exception_4!(&raw mut df, Self::make(isolate, map, locales, options, method_name));
        format_common::<String>(
            isolate,
            df,
            DirectHandle::<Object>::from_direct_handle_js_receiver(duration),
            method_name,
        )
    }
}
