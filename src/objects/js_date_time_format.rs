// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-date-time-format-inl.h, src/objects/js-date-time-format.cc, src/objects/js-date-time-format.h

use crate::imports;
use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::base::json_parser::{Construct, ConstructCopy};
use crate::imports::{
    append_i32, assign_move, assign_move_unicode_string, assign_unicode_string, clone_const, clone_const_3,
    construct_3, construct_6, construct_7, construct_copy, construct_copy_field_position_iterator,
    construct_copy_unicode_string, construct_from_i32, construct_from_str, construct_from_str_2,
    construct_move_unicode_string, construct_with_language, construct_with_pattern_and_locale, create_date_instance,
    create_date_time_instance, create_default, create_instance_3, create_instance_for_skeleton,
    create_instance_time_zone, create_instance_unicode_string, create_time_instance, create_time_zone, format,
    format_to_value, format_with_pos_iter, get_base_name, get_best_pattern, get_canonical_id, get_country,
    get_default_hour_cycle, get_gmt, get_language, get_name, get_smp_fmt_locale, get_static_class_id_2, next_with_fp,
    operator_new, set_gregorian_change, set_time_zone, set_unicode_keyword_value, static_get_skeleton, strcmp, strncmp,
};
use crate::include::v8_internal::{ICU_DATE_INTERVAL_FORMAT_TAG, ICU_LOCALE_TAG, ICU_SIMPLE_DATE_FORMAT_TAG};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, MaybeStringView, NULL_MAYBE, just, just_move};
use crate::lib::string;
use crate::lib::array::{
    ArrayStringView2, ArrayStringView3, ArrayStringView5, ArrayStringView6, array, to_array_2, to_array_4,
};
use crate::lib::functional::{equal_to, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{
    MapStringBasicStringConst, MapStringBasicStringString, __map_const_iterator, __map_iterator, map, ne,
};
use crate::lib::math::isnan_f64;
use crate::lib::memory::{
    Reset, UniquePtrCalendar, UniquePtrDateIntervalFormat, UniquePtrDateTimePatternGenerator, UniquePtrLocale,
    UniquePtrSimpleDateFormat, UniquePtrStringValueTypeTreeNodeStringBasicString,
    UniquePtrStringValueTypeTreeNodeStringBasicStringConst, UniquePtrTimeZone, allocator, default_delete,
    eq_unique_ptr, eq_x, shared_ptr, shared_ptr_shared_ptr_default_delete, static_pointer_cast_u_memory, unique_ptr,
};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseUnicodeString, OptionalStorageBaseStringBasicString, OptionalStorageBaseUnicodeString,
    OptionalStringBasicString, OptionalStringView, optional, optional_2,
};
use crate::lib::set::{SetStringString, SetU16};
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UMemory;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_ZERO_ERROR, u_failure, u_success};
use crate::lib::third_party::icu::source::i18n::unicode::calendar;
use crate::lib::third_party::icu::source::i18n::unicode::calendar::CalendarVtable;
use crate::lib::third_party::icu::source::i18n::unicode::datefmt::{DateFormat, DateFormatVtable, EStyle};
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::{
    DateIntervalFormat, DateIntervalFormatVtable, FormattedDateInterval,
};
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
use crate::lib::third_party::icu::source::i18n::unicode::fieldpos::FieldPosition;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{
    ConstrainedFieldPosition, FormattedValue, FormattedValueVtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::fpositer::FieldPositionIterator;
use crate::lib::third_party::icu::source::i18n::unicode::gregocal::GregorianCalendar;
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::{SimpleDateFormat, SimpleDateFormatVtable};
use crate::lib::third_party::icu::source::i18n::unicode::timezone::{TimeZone, TimeZoneVtable};
use crate::lib::third_party::icu::source::i18n::unicode::udat::{
    UDAT_AM_PM_FIELD, UDAT_AM_PM_MIDNIGHT_NOON_FIELD, UDAT_DATE_FIELD, UDAT_DAY_OF_WEEK_FIELD, UDAT_DOW_LOCAL_FIELD,
    UDAT_ERA_FIELD, UDAT_EXTENDED_YEAR_FIELD, UDAT_FLEXIBLE_DAY_PERIOD_FIELD, UDAT_FRACTIONAL_SECOND_FIELD,
    UDAT_HOUR0_FIELD, UDAT_HOUR1_FIELD, UDAT_HOUR_CYCLE_11, UDAT_HOUR_CYCLE_12, UDAT_HOUR_CYCLE_23, UDAT_HOUR_CYCLE_24,
    UDAT_HOUR_OF_DAY0_FIELD, UDAT_HOUR_OF_DAY1_FIELD, UDAT_MINUTE_FIELD, UDAT_MONTH_FIELD, UDAT_RELATED_YEAR_FIELD,
    UDAT_SECOND_FIELD, UDAT_STANDALONE_DAY_FIELD, UDAT_STANDALONE_MONTH_FIELD, UDAT_TIMEZONE_FIELD,
    UDAT_TIMEZONE_GENERIC_FIELD, UDAT_TIMEZONE_ISO_FIELD, UDAT_TIMEZONE_ISO_LOCAL_FIELD,
    UDAT_TIMEZONE_LOCALIZED_GMT_OFFSET_FIELD, UDAT_TIMEZONE_RFC_FIELD, UDAT_TIMEZONE_SPECIAL_FIELD, UDAT_YEAR_FIELD,
    UDAT_YEAR_NAME_FIELD, UDAT_YEAR_WOY_FIELD, UDateFormatField, UDateFormatHourCycle,
};
use crate::lib::third_party::icu::source::i18n::unicode::udatpg::UDATPG_MATCH_HOUR_FIELD_LENGTH;
use crate::lib::third_party::icu::source::i18n::unicode::uformattedvalue::UFIELD_CATEGORY_DATE_INTERVAL_SPAN;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::{
    Calendar, PlainDate,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::lib::tree::{
    TreeConstIteratorStringValueTypeStringBasicStringConst, TreeConstIteratorU16, TreeIteratorStringBasicStringConst,
    __tree_node, __tree_node_2, ne_tree_const_iterator,
};
use crate::lib::utility::{PairStringBasicStringConstStringBasicStringConst, make_pair_2, pair};
use crate::lib::vector::{VectorPatternData, VectorPatternItem, VectorPatternMap, VectorStringAllocator};
use crate::opaque::ValueTypeStringBasicStringConst;
use crate::src::base::lazy_instance;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4,
    BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BIT_FIELD_SHIFT_9, BitFieldBool0U32,
    BitFieldBool10U32, BitFieldBool1U32, BitFieldBool2U32, BitFieldBool3U32, BitFieldBool4U32, BitFieldBool5U32,
    BitFieldBool6U32, BitFieldBool7U32, BitFieldBool8U32, BitFieldBool9U32, BitFieldDateTimeStyle3,
    BitFieldDateTimeStyle6, BitFieldHourCycle, BitFieldI32_10_11,
};
use crate::src::base::bounds::is_in_range_i8;
use crate::src::base::lazy_instance::{
    LazyInstanceImpl, LazyInstanceImplCalendarCache, LazyInstanceImplDateFormatCache,
    LazyInstanceImplDateTimePatternGeneratorCache, LazyInstanceImplPatternItems, LazyInstanceImplSpecialTimeZoneMap,
};
use crate::src::base::logging::{fatal, unreachable};
use crate::src::base::platform::mutex;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_map::{
    SmallMap, SmallMapCalendar, SmallMapDateTimePatternGenerator, SmallMapDefaultInit, SmallMapIteratorCalendar,
    SmallMapIteratorDateTimePatternGenerator, SmallMapIteratorSimpleDateFormat, SmallMapSimpleDateFormat,
};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::algorithm::transform_i8;
use crate::src::copies::lib::string::{add_string, add_string_move};
use crate::src::date::date::DateCache;
use crate::src::execution::isolate::{
    ICUObjectCacheType, Isolate, assign_return_on_exception_3, assign_return_on_exception_4, maybe_return,
    throw_new_error_2,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::api_callbacks::New;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::{
    is_js_date, is_js_date_time_format, is_js_date_time_format_heap_object, is_js_receiver, is_js_temporal_instant,
    is_js_temporal_plain_date, is_js_temporal_plain_date_time, is_js_temporal_plain_month_day,
    is_js_temporal_plain_time, is_js_temporal_plain_year_month, is_js_temporal_zoned_date_time, is_string,
};
use crate::src::objects::intl_objects::{FormatRangeSourceTracker, Intl, MatcherOption, ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSDate, JSObject, JSReceiver};
use crate::src::objects::js_temporal_objects::{
    GetEpochMillisecondsForUtc, GetEpochMillisecondsForUtc_2, JSTemporalInstant, JSTemporalPlainDate,
    JSTemporalPlainDateTime, JSTemporalPlainMonthDay, JSTemporalPlainTime, JSTemporalPlainYearMonth,
    JSTemporalZonedDateTime, TypeIdForManagedInstant, WrappedRust,
};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::option_utils::{
    coerce_options_to_object, get_bool_option, get_number_option, get_string_option,
    get_string_option_string_view_date_time_style, get_string_option_string_view_format_matcher_option,
    get_string_option_string_view_hour_cycle, get_string_option_string_view_string_view,
};
use crate::src::objects::string::{FlatContent, InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedJSFunctionUndefined, TaggedObject};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember, TaggedMemberJSFunctionUndefined};
use crate::src::objects::union::UnionHeapNumberBigInt;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDateTimeFormat {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub icu_locale: TaggedMember<Foreign>,
    pub icu_simple_date_format: TaggedMember<Foreign>,
    pub icu_date_interval_format: TaggedMember<Foreign>,
    pub bound_format: TaggedMemberJSFunctionUndefined,
    pub flags: SmiBitFieldMember<JSDateTimeFormatFlags>,
}

/// ecma-402/#sec-todatetimeoptions
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RequiredOption {
    Date,
    Time,
    Any,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DefaultsOption {
    Date,
    Time,
    All,
}

/// ecma-402/#sec-properties-of-intl-datetimeformat-instances
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DateTimeStyle {
    Undefined,
    Full,
    Long,
    Medium,
    Short,
}

/// enum for "hourCycle" option.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HourCycle {
    Undefined,
    H11,
    H12,
    H23,
    H24,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDateTimeFormatFlags {
    pub base: BitFieldGroup<JSDateTimeFormatFlags, u32>,
}

impl JSDateTimeFormatFlags {
    #[inline]
    pub unsafe fn hour_cycle(self) -> HourCycle { self.base.get::<HourCycle, 0, 3, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_hour_cycle(self, value: HourCycle) -> Self {
        self.base.with::<HourCycle, 0, 3, { BitFieldHourCycle::MASK_HOUR_CYCLE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn date_style(self) -> DateTimeStyle {
        self.base
            .get::<DateTimeStyle, 3, 3, { BitFieldDateTimeStyle3::MASK_DATE_TIME_STYLE }, { BIT_FIELD_SHIFT_3 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_date_style(self, value: DateTimeStyle) -> Self {
        self.base.with::<DateTimeStyle, 3, 3, { BitFieldDateTimeStyle3::MASK_DATE_TIME_STYLE }, { BIT_FIELD_SHIFT_3 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn time_style(self) -> DateTimeStyle {
        self.base
            .get::<DateTimeStyle, 6, 3, { BitFieldDateTimeStyle6::MASK_DATE_TIME_STYLE }, { BIT_FIELD_SHIFT_6 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_time_style(self, value: DateTimeStyle) -> Self {
        self.base.with::<DateTimeStyle, 6, 3, { BitFieldDateTimeStyle6::MASK_DATE_TIME_STYLE }, { BIT_FIELD_SHIFT_6 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn explicit_components_in_options(self) -> i32 {
        self.base.get::<i32, 10, 11, { BitFieldI32_10_11::MASK_I32 }, { BIT_FIELD_SHIFT_10 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_explicit_components_in_options(self, value: i32) -> Self {
        self.base
            .with_i32::<10, 11, { BitFieldI32_10_11::MASK_I32 }, { BitFieldI32_10_11::MAX }, { BIT_FIELD_SHIFT_10 }>(
                value,
            )
    }
}

impl DateTimeStyle {
    #[inline(always)]
    pub const fn date_time_style(number: i32) -> Self {
        if !matches!(number, 0..=4) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl HourCycle {
    #[inline(always)]
    pub const fn hour_cycle(number: i32) -> Self {
        if !matches!(number, 0..=4) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSDateTimeFormatFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl New<u32> for JSDateTimeFormatFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { JSDateTimeFormatFlags::new(p1) }
}

impl JSDateTimeFormat {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged<String> { (*this).locale.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).locale, &raw mut (*this).base.base.base, value, mode);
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
    pub unsafe fn icu_simple_date_format(this: *const Self) -> Tagged<Managed<SimpleDateFormat>> {
        cast::<Tagged<Foreign>, Tagged<Managed<SimpleDateFormat>>, Managed<SimpleDateFormat>, Foreign>(
            (*this).icu_simple_date_format.load(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_simple_date_format(
        this: *mut Self,
        value: Tagged<Managed<SimpleDateFormat>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::store(
            &raw mut (*this).icu_simple_date_format,
            &raw mut (*this).base.base.base,
            <Tagged<Foreign>>::from_tagged::<Managed<SimpleDateFormat>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn icu_date_interval_format(this: *const Self) -> Tagged<Managed<DateIntervalFormat>> {
        cast::<Tagged<Foreign>, Tagged<Managed<DateIntervalFormat>>, Managed<DateIntervalFormat>, Foreign>(
            (*this).icu_date_interval_format.load(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_date_interval_format(
        this: *mut Self,
        value: Tagged<Managed<DateIntervalFormat>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::store(
            &raw mut (*this).icu_date_interval_format,
            &raw mut (*this).base.base.base,
            <Tagged<Foreign>>::from_tagged::<Managed<DateIntervalFormat>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_format(this: *const Self) -> TaggedJSFunctionUndefined { (*this).bound_format.load_2() }

    #[inline]
    pub unsafe fn set_bound_format(this: *mut Self, value: TaggedJSFunctionUndefined, mode: WriteBarrierMode) {
        TaggedMemberJSFunctionUndefined::store_heap_object_ptr(
            &raw mut (*this).bound_format,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSDateTimeFormatFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSDateTimeFormatFlags) {
        SmiBitFieldMember::<JSDateTimeFormatFlags>::store(&raw mut (*this).flags, value);
    }

    /// [has_to_locale_string_time_zone]: true if the timezone is set from
    /// toLocaleStringTimeZone
    #[inline]
    pub unsafe fn has_to_locale_string_time_zone(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 9, 1, { BitFieldBool9U32::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_to_locale_string_time_zone(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<bool, 9, 1, { BitFieldBool9U32::MASK_BOOL }, { BIT_FIELD_SHIFT_9 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn set_explicit_components_in_options(this: *mut Self, explicit_components_in_options: i32) {
        Self::set_flags(this, Self::flags(this).with_explicit_components_in_options(explicit_components_in_options));
    }

    #[inline]
    pub unsafe fn explicit_components_in_options(this: *const Self) -> i32 {
        Self::flags(this).explicit_components_in_options()
    }

    #[inline]
    pub unsafe fn set_hour_cycle(this: *mut Self, hour_cycle: HourCycle) {
        Self::set_flags(this, Self::flags(this).with_hour_cycle(hour_cycle));
    }

    #[inline]
    pub unsafe fn hour_cycle(this: *const Self) -> HourCycle { Self::flags(this).hour_cycle() }

    #[inline]
    pub unsafe fn set_date_style(this: *mut Self, date_style: DateTimeStyle) {
        Self::set_flags(this, Self::flags(this).with_date_style(date_style));
    }

    #[inline]
    pub unsafe fn date_style(this: *const Self) -> DateTimeStyle { Self::flags(this).date_style() }

    #[inline]
    pub unsafe fn set_time_style(this: *mut Self, time_style: DateTimeStyle) {
        Self::set_flags(this, Self::flags(this).with_time_style(time_style));
    }

    #[inline]
    pub unsafe fn time_style(this: *const Self) -> DateTimeStyle { Self::flags(this).time_style() }
}

pub unsafe fn to_hour_cycle_string(ret: *mut basic_string<i8>, hc: HourCycle) {
    match hc {
        HourCycle::H11 => {
            <basic_string<i8>>::construct_with_s(ret, c"h11".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        HourCycle::H12 => {
            <basic_string<i8>>::construct_with_s(ret, c"h12".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        HourCycle::H23 => {
            <basic_string<i8>>::construct_with_s(ret, c"h23".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        HourCycle::H24 => {
            <basic_string<i8>>::construct_with_s(ret, c"h24".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        HourCycle::Undefined => {
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }
}

pub unsafe fn to_hour_cycle(hc: *const basic_string<i8>) -> HourCycle {
    if eq_str(hc, c"h11".as_ptr()) {
        return HourCycle::H11;
    }
    if eq_str(hc, c"h12".as_ptr()) {
        return HourCycle::H12;
    }
    if eq_str(hc, c"h23".as_ptr()) {
        return HourCycle::H23;
    }
    if eq_str(hc, c"h24".as_ptr()) {
        return HourCycle::H24;
    }
    HourCycle::Undefined
}

pub unsafe fn to_hour_cycle_u_date_format_hour_cycle(hc: UDateFormatHourCycle) -> HourCycle {
    match hc {
        UDAT_HOUR_CYCLE_11 => HourCycle::H11,
        UDAT_HOUR_CYCLE_12 => HourCycle::H12,
        UDAT_HOUR_CYCLE_23 => HourCycle::H23,
        UDAT_HOUR_CYCLE_24 => HourCycle::H24,
        _ => HourCycle::Undefined,
    }
}

/// The following two functions are hack until we add necessary API to ICU
/// to get default hour cycle for 12 hours system (h11 or h12) or 24 hours system
/// (h23 or h24).
/// From timeData in third_party/icu/source/data/misc/supplementalData.txt
/// we know the preferred values are either h or H.
/// And all allowed values are also h or H except in JP K (h11) is listed before
/// h (h12).
pub unsafe fn default_hour_cycle12(locale: *const Locale, default_hour_cycle: HourCycle) -> HourCycle {
    if matches!(default_hour_cycle, HourCycle::H11 | HourCycle::H12) {
        return default_hour_cycle;
    }
    if strcmp(get_country(locale), c"JP".as_ptr()) == 0 {
        return HourCycle::H11;
    }
    HourCycle::H12
}

pub unsafe fn default_hour_cycle24(locale: *const Locale, default_hour_cycle: HourCycle) -> HourCycle {
    if matches!(default_hour_cycle, HourCycle::H23 | HourCycle::H24) {
        return default_hour_cycle;
    }
    HourCycle::H23
}

pub unsafe fn get_hour_cycle(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<HourCycle> {
    get_string_option_string_view_hour_cycle(
        isolate,
        options,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::hour_cycle_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        method_name,
        SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
            *const [basic_string_view<i8, CharTraitsI8>; 4],
            basic_string_view<i8, CharTraitsI8>,
        >(&[
            basic_string_view::<i8, CharTraitsI8> { __data: c"h11".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> { __data: c"h12".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> { __data: c"h23".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> { __data: c"h24".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ])),
        span::<HourCycle, *const HourCycle>::from_array_arr::<4>(&array::<HourCycle, 4> {
            __elems: [HourCycle::H11, HourCycle::H12, HourCycle::H23, HourCycle::H24],
        }),
        optional::<HourCycle>::from_v(HourCycle::Undefined),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternMap {
    pub vptr: *const rt::Table,
    pub pattern: *const i8,
    pub value: *const i8,
}

impl PatternMap {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self {
            vptr: &raw const PATTERN_MAP_VTABLE.0.0.slots as *const rt::Table,
            pattern: (*p1).pattern,
            value: (*p1).value,
        }
    }
}

impl modules_fuzztest::New<*const PatternMap, false, (), (), (), false> for PatternMap {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { PatternMap::new_copy(p1) }
}

impl PatternMap {
    #[inline]
    pub unsafe fn new<const N: usize, const M: usize>(pattern: *const [i8; N], value: *const [i8; M]) -> Self {
        Self {
            vptr: &raw const PATTERN_MAP_VTABLE.0.0.slots as *const rt::Table,
            pattern: pattern as *const i8,
            value: value as *const i8,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternMapVtable {
    pub destroy: unsafe fn(*mut PatternMap),
    pub delete: unsafe fn(*mut PatternMap),
}

impl rt::Destroy for PatternMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut PatternMap) { PatternMap::destroy(this) }
}

pub static PATTERN_MAP_VTABLE: rt::Const<(rt::VTable<PatternMapVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PatternMapVtable {
        destroy: PatternMap::destroy,
        delete: |p0| unsafe {
            PatternMap::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DateTimeProperty {
    Weekday,
    Era,
    Year,
    Month,
    Day,
    DayPeriod,
    Hour,
    Minute,
    Second,
    TimeZoneName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItem {
    pub vptr: *const rt::Table,
    pub bit_shift: i32,
    pub property: DateTimeProperty,
    /// It is important for the pattern in the pairs from longer one to shorter one
    /// if the longer one contains substring of an shorter one.
    pub pairs: VectorPatternMap,
    pub allowed_values: SpanStringViewBasicStringViewConst,
}

impl PatternItem {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).vptr = &raw const PATTERN_ITEM_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_shift = (*p1).bit_shift;
        (*this).property = (*p1).property;
        VectorPatternMap::construct_copy_vector_2(&raw mut (*this).pairs, &raw const (*p1).pairs);
        (*this).allowed_values = (*p1).allowed_values;
    }
}

impl ConstructCopy<*const PatternItem, 0, (), (), (), (), (), (), (), (), (), (), 0> for PatternItem {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { PatternItem::construct_copy(this, p1) }
}

impl PatternItem {
    #[inline]
    pub unsafe fn new(
        shift: i32,
        property: DateTimeProperty,
        pairs: *mut VectorPatternMap,
        allowed_values: SpanStringViewBasicStringViewConst,
    ) -> Self {
        Self {
            vptr: &raw const PATTERN_ITEM_VTABLE.0.0.slots as *const rt::Table,
            bit_shift: shift,
            property,
            pairs: VectorPatternMap::new_move(pairs),
            allowed_values,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const PATTERN_ITEM_VTABLE.0.0.slots as *const rt::Table;
        VectorPatternMap::destroy_pattern_map(&raw mut (*this).pairs);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItemVtable {
    pub destroy: unsafe fn(*mut PatternItem),
    pub delete: unsafe fn(*mut PatternItem),
}

impl rt::Destroy for PatternItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut PatternItem) { PatternItem::destroy(this) }
}

pub static PATTERN_ITEM_VTABLE: rt::Const<(rt::VTable<PatternItemVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PatternItemVtable {
        destroy: PatternItem::destroy,
        delete: |p0| unsafe {
            PatternItem::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub static _2_DIGIT_NUMERIC: rt::Const<ArrayStringView2> = rt::Const::new(ArrayStringView2 {
    __elems: [
        basic_string_view::<i8, CharTraitsI8> { __data: c"2-digit".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"numeric".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ],
});

pub unsafe fn build_pattern_items(ret: *mut VectorPatternItem) {
    {
        rt::temp!(t, [PatternMap; 6]);
        rt::temp!(t_2, VectorPatternMap);
        rt::temp!(t_3, [PatternMap; 3]);
        rt::temp!(t_4, VectorPatternMap);
        rt::temp!(t_5, [PatternMap; 4]);
        rt::temp!(t_6, VectorPatternMap);
        rt::temp!(t_7, [PatternItem; 3]);
        let a = t_7.p() as *mut PatternItem;
        VectorPatternMap::construct_from_initializer_list_initializer_list_6(
            t_2.p(),
            initializer_list::<PatternMap> {
                __begin: {
                    let a_2 = t.p() as *mut PatternMap;
                    *a_2 = PatternMap::new::<6, 7>(rt::literal(b"EEEEE\0"), rt::literal(b"narrow\0"));
                    *a_2.add(1) = PatternMap::new::<5, 5>(rt::literal(b"EEEE\0"), rt::literal(b"long\0"));
                    *a_2.add(2) = PatternMap::new::<4, 6>(rt::literal(b"EEE\0"), rt::literal(b"short\0"));
                    *a_2.add(3) = PatternMap::new::<6, 7>(rt::literal(b"ccccc\0"), rt::literal(b"narrow\0"));
                    *a_2.add(4) = PatternMap::new::<5, 5>(rt::literal(b"cccc\0"), rt::literal(b"long\0"));
                    *a_2.add(5) = PatternMap::new::<4, 6>(rt::literal(b"ccc\0"), rt::literal(b"short\0"));
                    t.live()
                } as *const PatternMap,
                __size: 6,
            },
        );
        *a = PatternItem::new(
            BIT_FIELD_SHIFT_3,
            DateTimeProperty::Weekday,
            t_2.live(),
            SpanStringViewBasicStringViewConst::from_array_arr::<3>(NARROW_LONG_SHORT.p()),
        );
        VectorPatternMap::construct_from_initializer_list_initializer_list_6(
            t_4.p(),
            initializer_list::<PatternMap> {
                __begin: {
                    *t_3.p() = [
                        PatternMap::new::<6, 7>(rt::literal(b"GGGGG\0"), rt::literal(b"narrow\0")),
                        PatternMap::new::<5, 5>(rt::literal(b"GGGG\0"), rt::literal(b"long\0")),
                        PatternMap::new::<4, 6>(rt::literal(b"GGG\0"), rt::literal(b"short\0")),
                    ];
                    t_3.live()
                } as *const [PatternMap; 3] as *const PatternMap,
                __size: 3,
            },
        );
        *a.add(1) = PatternItem::new(
            BIT_FIELD_SHIFT_0,
            DateTimeProperty::Era,
            t_4.live(),
            SpanStringViewBasicStringViewConst::from_array_arr::<3>(NARROW_LONG_SHORT.p()),
        );
        VectorPatternMap::construct_from_initializer_list_initializer_list_6(
            t_6.p(),
            initializer_list::<PatternMap> {
                __begin: {
                    *t_5.p() = [
                        PatternMap::new::<3, 8>(rt::literal(b"yy\0"), rt::literal(b"2-digit\0")),
                        PatternMap::new::<2, 8>(rt::literal(b"y\0"), rt::literal(b"numeric\0")),
                        PatternMap::new::<3, 8>(rt::literal(b"YY\0"), rt::literal(b"2-digit\0")),
                        PatternMap::new::<2, 8>(rt::literal(b"Y\0"), rt::literal(b"numeric\0")),
                    ];
                    t_5.live()
                } as *const [PatternMap; 4] as *const PatternMap,
                __size: 4,
            },
        );
        *a.add(2) = PatternItem::new(
            BIT_FIELD_SHIFT_1,
            DateTimeProperty::Year,
            t_6.live(),
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(_2_DIGIT_NUMERIC.p()),
        );
        VectorPatternItem::construct_from_initializer_list_initializer_list(
            ret,
            initializer_list::<PatternItem> { __begin: t_7.live() as *const PatternItem, __size: 3 },
        );
    }
    let _items = rt::guard(ret);
    // Sometimes we get L instead of M for month - standalone name.
    {
        rt::temp!(t, [PatternMap; 10]);
        rt::temp!(t_2, VectorPatternMap);
        rt::temp!(t_3, PatternItem);
        VectorPatternMap::construct_from_initializer_list_initializer_list_6(
            t_2.p(),
            initializer_list::<PatternMap> {
                __begin: {
                    let a = t.p() as *mut PatternMap;
                    *a = PatternMap::new::<6, 7>(rt::literal(b"MMMMM\0"), rt::literal(b"narrow\0"));
                    *a.add(1) = PatternMap::new::<5, 5>(rt::literal(b"MMMM\0"), rt::literal(b"long\0"));
                    *a.add(2) = PatternMap::new::<4, 6>(rt::literal(b"MMM\0"), rt::literal(b"short\0"));
                    *a.add(3) = PatternMap::new::<3, 8>(rt::literal(b"MM\0"), rt::literal(b"2-digit\0"));
                    *a.add(4) = PatternMap::new::<2, 8>(rt::literal(b"M\0"), rt::literal(b"numeric\0"));
                    *a.add(5) = PatternMap::new::<6, 7>(rt::literal(b"LLLLL\0"), rt::literal(b"narrow\0"));
                    *a.add(6) = PatternMap::new::<5, 5>(rt::literal(b"LLLL\0"), rt::literal(b"long\0"));
                    *a.add(7) = PatternMap::new::<4, 6>(rt::literal(b"LLL\0"), rt::literal(b"short\0"));
                    *a.add(8) = PatternMap::new::<3, 8>(rt::literal(b"LL\0"), rt::literal(b"2-digit\0"));
                    *a.add(9) = PatternMap::new::<2, 8>(rt::literal(b"L\0"), rt::literal(b"numeric\0"));
                    t.live()
                } as *const PatternMap,
                __size: 10,
            },
        );
        *t_3.p() = PatternItem::new(
            BIT_FIELD_SHIFT_2,
            DateTimeProperty::Month,
            t_2.live(),
            SpanStringViewBasicStringViewConst::from_array_arr::<5>(NARROW_LONG_SHORT2_DIGIT_NUMERIC.p()),
        );
        VectorPatternItem::push_back_move_pattern_item(ret, t_3.live());
    }
    {
        rt::temp!(t, [PatternMap; 2]);
        rt::temp!(t_2, VectorPatternMap);
        rt::temp!(t_3, PatternItem);
        VectorPatternMap::construct_from_initializer_list_initializer_list_6(
            t_2.p(),
            initializer_list::<PatternMap> {
                __begin: {
                    *t.p() = [
                        PatternMap::new::<3, 8>(rt::literal(b"dd\0"), rt::literal(b"2-digit\0")),
                        PatternMap::new::<2, 8>(rt::literal(b"d\0"), rt::literal(b"numeric\0")),
                    ];
                    t.live()
                } as *const [PatternMap; 2] as *const PatternMap,
                __size: 2,
            },
        );
        *t_3.p() = PatternItem::new(
            BIT_FIELD_SHIFT_4,
            DateTimeProperty::Day,
            t_2.live(),
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(_2_DIGIT_NUMERIC.p()),
        );
        VectorPatternItem::push_back_move_pattern_item(ret, t_3.live());
    }
    {
        rt::temp!(t, [PatternMap; 6]);
        rt::temp!(t_2, VectorPatternMap);
        rt::temp!(t_3, PatternItem);
        VectorPatternMap::construct_from_initializer_list_initializer_list_6(
            t_2.p(),
            initializer_list::<PatternMap> {
                __begin: {
                    let a = t.p() as *mut PatternMap;
                    *a = PatternMap::new::<6, 7>(rt::literal(b"BBBBB\0"), rt::literal(b"narrow\0"));
                    *a.add(1) = PatternMap::new::<6, 7>(rt::literal(b"bbbbb\0"), rt::literal(b"narrow\0"));
                    *a.add(2) = PatternMap::new::<5, 5>(rt::literal(b"BBBB\0"), rt::literal(b"long\0"));
                    *a.add(3) = PatternMap::new::<5, 5>(rt::literal(b"bbbb\0"), rt::literal(b"long\0"));
                    *a.add(4) = PatternMap::new::<2, 6>(rt::literal(b"B\0"), rt::literal(b"short\0"));
                    *a.add(5) = PatternMap::new::<2, 6>(rt::literal(b"b\0"), rt::literal(b"short\0"));
                    t.live()
                } as *const PatternMap,
                __size: 6,
            },
        );
        *t_3.p() = PatternItem::new(
            BIT_FIELD_SHIFT_5,
            DateTimeProperty::DayPeriod,
            t_2.live(),
            SpanStringViewBasicStringViewConst::from_array_arr::<3>(NARROW_LONG_SHORT.p()),
        );
        VectorPatternItem::push_back_move_pattern_item(ret, t_3.live());
    }
    {
        rt::temp!(t, [PatternMap; 8]);
        rt::temp!(t_2, VectorPatternMap);
        rt::temp!(t_3, PatternItem);
        VectorPatternMap::construct_from_initializer_list_initializer_list_6(
            t_2.p(),
            initializer_list::<PatternMap> {
                __begin: {
                    let a = t.p() as *mut PatternMap;
                    *a = PatternMap::new::<3, 8>(rt::literal(b"HH\0"), rt::literal(b"2-digit\0"));
                    *a.add(1) = PatternMap::new::<2, 8>(rt::literal(b"H\0"), rt::literal(b"numeric\0"));
                    *a.add(2) = PatternMap::new::<3, 8>(rt::literal(b"hh\0"), rt::literal(b"2-digit\0"));
                    *a.add(3) = PatternMap::new::<2, 8>(rt::literal(b"h\0"), rt::literal(b"numeric\0"));
                    *a.add(4) = PatternMap::new::<3, 8>(rt::literal(b"kk\0"), rt::literal(b"2-digit\0"));
                    *a.add(5) = PatternMap::new::<2, 8>(rt::literal(b"k\0"), rt::literal(b"numeric\0"));
                    *a.add(6) = PatternMap::new::<3, 8>(rt::literal(b"KK\0"), rt::literal(b"2-digit\0"));
                    *a.add(7) = PatternMap::new::<2, 8>(rt::literal(b"K\0"), rt::literal(b"numeric\0"));
                    t.live()
                } as *const PatternMap,
                __size: 8,
            },
        );
        *t_3.p() = PatternItem::new(
            BIT_FIELD_SHIFT_6,
            DateTimeProperty::Hour,
            t_2.live(),
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(_2_DIGIT_NUMERIC.p()),
        );
        VectorPatternItem::push_back_move_pattern_item(ret, t_3.live());
    }
    {
        rt::temp!(t, [PatternMap; 2]);
        rt::temp!(t_2, VectorPatternMap);
        rt::temp!(t_3, PatternItem);
        VectorPatternMap::construct_from_initializer_list_initializer_list_6(
            t_2.p(),
            initializer_list::<PatternMap> {
                __begin: {
                    *t.p() = [
                        PatternMap::new::<3, 8>(rt::literal(b"mm\0"), rt::literal(b"2-digit\0")),
                        PatternMap::new::<2, 8>(rt::literal(b"m\0"), rt::literal(b"numeric\0")),
                    ];
                    t.live()
                } as *const [PatternMap; 2] as *const PatternMap,
                __size: 2,
            },
        );
        *t_3.p() = PatternItem::new(
            BIT_FIELD_SHIFT_7,
            DateTimeProperty::Minute,
            t_2.live(),
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(_2_DIGIT_NUMERIC.p()),
        );
        VectorPatternItem::push_back_move_pattern_item(ret, t_3.live());
    }
    {
        rt::temp!(t, [PatternMap; 2]);
        rt::temp!(t_2, VectorPatternMap);
        rt::temp!(t_3, PatternItem);
        VectorPatternMap::construct_from_initializer_list_initializer_list_6(
            t_2.p(),
            initializer_list::<PatternMap> {
                __begin: {
                    *t.p() = [
                        PatternMap::new::<3, 8>(rt::literal(b"ss\0"), rt::literal(b"2-digit\0")),
                        PatternMap::new::<2, 8>(rt::literal(b"s\0"), rt::literal(b"numeric\0")),
                    ];
                    t.live()
                } as *const [PatternMap; 2] as *const PatternMap,
                __size: 2,
            },
        );
        *t_3.p() = PatternItem::new(
            BIT_FIELD_SHIFT_8,
            DateTimeProperty::Second,
            t_2.live(),
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(_2_DIGIT_NUMERIC.p()),
        );
        VectorPatternItem::push_back_move_pattern_item(ret, t_3.live());
    }
    {
        rt::temp!(t, [PatternMap; 6]);
        rt::temp!(t_2, VectorPatternMap);
        rt::temp!(t_3, PatternItem);
        VectorPatternMap::construct_from_initializer_list_initializer_list_6(
            t_2.p(),
            initializer_list::<PatternMap> {
                __begin: {
                    let a = t.p() as *mut PatternMap;
                    *a = PatternMap::new::<5, 5>(rt::literal(b"zzzz\0"), rt::literal(b"long\0"));
                    *a.add(1) = PatternMap::new::<2, 6>(rt::literal(b"z\0"), rt::literal(b"short\0"));
                    *a.add(2) = PatternMap::new::<5, 11>(rt::literal(b"OOOO\0"), rt::literal(b"longOffset\0"));
                    *a.add(3) = PatternMap::new::<2, 12>(rt::literal(b"O\0"), rt::literal(b"shortOffset\0"));
                    *a.add(4) = PatternMap::new::<5, 12>(rt::literal(b"vvvv\0"), rt::literal(b"longGeneric\0"));
                    *a.add(5) = PatternMap::new::<2, 13>(rt::literal(b"v\0"), rt::literal(b"shortGeneric\0"));
                    t.live()
                } as *const PatternMap,
                __size: 6,
            },
        );
        *t_3.p() = PatternItem::new(
            BIT_FIELD_SHIFT_9,
            DateTimeProperty::TimeZoneName,
            t_2.live(),
            SpanStringViewBasicStringViewConst::from_array_arr::<6>(BUILD_PATTERN_ITEMS_TIMEZONE.p()),
        );
        VectorPatternItem::push_back_move_pattern_item(ret, t_3.live());
    }
    core::mem::forget(_items);
}

pub static NARROW_LONG_SHORT: rt::Const<ArrayStringView3> = rt::Const::new(ArrayStringView3 {
    __elems: [
        basic_string_view::<i8, CharTraitsI8> { __data: c"narrow".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"long".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"short".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ],
});

pub static NARROW_LONG_SHORT2_DIGIT_NUMERIC: rt::Const<ArrayStringView5> = rt::Const::new(ArrayStringView5 {
    __elems: [
        basic_string_view::<i8, CharTraitsI8> { __data: c"narrow".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"long".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"short".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"2-digit".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"numeric".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ],
});

pub static BUILD_PATTERN_ITEMS_TIMEZONE: rt::Const<ArrayStringView6> = rt::Const::new(ArrayStringView6 {
    __elems: [
        basic_string_view::<i8, CharTraitsI8> { __data: c"long".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"short".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"longOffset".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"shortOffset".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"longGeneric".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"shortGeneric".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
    ],
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItems {
    pub vptr: *const rt::Table,
    pub data: VectorPatternItem,
}

impl PatternItems {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const PATTERN_ITEMS_VTABLE.0.0.slots as *const rt::Table;
        build_pattern_items(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const PATTERN_ITEMS_VTABLE.0.0.slots as *const rt::Table;
        VectorPatternItem::destroy_pattern_item(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const VectorPatternItem { &raw const (*this).data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItemsVtable {
    pub destroy: unsafe fn(*mut PatternItems),
    pub delete: unsafe fn(*mut PatternItems),
}

pub static PATTERN_ITEMS_VTABLE: rt::Const<(rt::VTable<PatternItemsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PatternItemsVtable {
        destroy: PatternItems::destroy,
        delete: |p0| unsafe {
            PatternItems::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Construct for PatternItems {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { PatternItems::construct(this) }
}

pub unsafe fn get_pattern_items() -> *const VectorPatternItem {
    PatternItems::get(LazyInstanceImplPatternItems::pointer::<32>(GET_PATTERN_ITEMS_ITEMS.p()))
}

pub static GET_PATTERN_ITEMS_ITEMS: rt::Global<LazyInstanceImplPatternItems> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternData {
    pub vptr: *const rt::Table,
    pub bit_shift: i32,
    pub property: DateTimeProperty,
    /// std::less<> is a transparent comparator which allows us to compare
    /// against std::string_views
    pub map: MapStringBasicStringConst,
    pub allowed_values: SpanStringViewBasicStringViewConst,
}

impl PatternData {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).vptr = &raw const PATTERN_DATA_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_shift = (*p1).bit_shift;
        (*this).property = (*p1).property;
        MapStringBasicStringConst::construct_copy::<UniquePtrStringValueTypeTreeNodeStringBasicStringConst>(
            &raw mut (*this).map,
            &raw const (*p1).map,
        );
        (*this).allowed_values = (*p1).allowed_values;
    }
}

impl ConstructCopy<*const PatternData, 0, (), (), (), (), (), (), (), (), (), (), 0> for PatternData {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { PatternData::construct_copy(this, p1) }
}

impl PatternData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        shift: i32,
        property: DateTimeProperty,
        pairs: *mut VectorPatternMap,
        allowed_values: SpanStringViewBasicStringViewConst,
    ) {
        (*this).vptr = &raw const PATTERN_DATA_VTABLE.0.0.slots as *const rt::Table;
        (*this).bit_shift = shift;
        (*this).property = property;
        MapStringBasicStringConst::construct(&raw mut (*this).map);
        (*this).allowed_values = allowed_values;
        for pair in rt::each(VectorPatternMap::begin(pairs).__i, VectorPatternMap::end(pairs).__i) {
            MapStringBasicStringConst::insert_str::<*const i8>(
                &raw mut (*this).map,
                &mut make_pair_2::<*const i8, *const i8>((*pair).value, (*pair).pattern),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const PATTERN_DATA_VTABLE.0.0.slots as *const rt::Table;
        MapStringBasicStringConst::destroy_3(&raw mut (*this).map);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternDataVtable {
    pub destroy: unsafe fn(*mut PatternData),
    pub delete: unsafe fn(*mut PatternData),
}

impl rt::Destroy for PatternData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PatternData) { PatternData::destroy(this) }
}

pub static PATTERN_DATA_VTABLE: rt::Const<(rt::VTable<PatternDataVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PatternDataVtable {
        destroy: PatternData::destroy,
        delete: |p0| unsafe {
            PatternData::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub unsafe fn get_property_string(factory: *mut Factory, property: DateTimeProperty) -> Handle<String> {
    match property {
        DateTimeProperty::Weekday => Handle::<String>::from_handle::<InternalizedString>(
            FactoryBase::<Factory>::weekday_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        DateTimeProperty::Era => Handle::<String>::from_handle::<InternalizedString>(
            FactoryBase::<Factory>::era_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        DateTimeProperty::Year => Handle::<String>::from_handle::<InternalizedString>(
            FactoryBase::<Factory>::year_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        DateTimeProperty::Month => Handle::<String>::from_handle::<InternalizedString>(
            FactoryBase::<Factory>::month_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        DateTimeProperty::Day => Handle::<String>::from_handle::<InternalizedString>(
            FactoryBase::<Factory>::day_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        DateTimeProperty::DayPeriod => Handle::<String>::from_handle::<InternalizedString>(
            FactoryBase::<Factory>::day_period_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        DateTimeProperty::Hour => Handle::<String>::from_handle::<InternalizedString>(
            FactoryBase::<Factory>::hour_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        DateTimeProperty::Minute => Handle::<String>::from_handle::<InternalizedString>(
            FactoryBase::<Factory>::minute_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        DateTimeProperty::Second => Handle::<String>::from_handle::<InternalizedString>(
            FactoryBase::<Factory>::second_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        DateTimeProperty::TimeZoneName => Handle::<String>::from_handle::<InternalizedString>(
            FactoryBase::<Factory>::time_zone_name_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
    }
}

pub unsafe fn create_common_data(ret: *mut VectorPatternData, hour_data: *const PatternData) {
    *ret = VectorPatternData::new();
    let _build = rt::guard(ret);
    let range = get_pattern_items();
    for item in rt::each(VectorPatternItem::begin_const(range).__i, VectorPatternItem::end_const(range).__i) {
        if matches!((*item).property, DateTimeProperty::Hour) {
            VectorPatternData::push_back_pattern_data(ret, hour_data);
        } else {
            {
                rt::temp!(t, VectorPatternMap);
                rt::temp!(t_2, PatternData);
                PatternData::construct(
                    t_2.p(),
                    (*item).bit_shift,
                    (*item).property,
                    {
                        VectorPatternMap::construct_copy_vector_2(t.p(), &raw const (*item).pairs);
                        t.live()
                    },
                    (*item).allowed_values,
                );
                VectorPatternData::push_back_move_pattern_data(ret, t_2.live());
            }
        }
    }
    core::mem::forget(_build);
}

pub unsafe fn create_data(ret: *mut VectorPatternData, digit2: *const [i8; 3], numeric: *const [i8; 2]) {
    {
        rt::temp!(t, [PatternMap; 2]);
        rt::temp!(t_2, VectorPatternMap);
        rt::temp!(t_3, PatternData);
        PatternData::construct(
            t_3.p(),
            BIT_FIELD_SHIFT_6,
            DateTimeProperty::Hour,
            {
                VectorPatternMap::construct_from_initializer_list_initializer_list_6(
                    t_2.p(),
                    initializer_list::<PatternMap> {
                        __begin: {
                            *t.p() = [
                                PatternMap::new::<3, 8>(digit2, rt::literal(b"2-digit\0")),
                                PatternMap::new::<2, 8>(numeric, rt::literal(b"numeric\0")),
                            ];
                            t.live()
                        } as *const [PatternMap; 2] as *const PatternMap,
                        __size: 2,
                    },
                );
                t_2.live()
            },
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(_2_DIGIT_NUMERIC.p()),
        );
        create_common_data(ret, t_3.live());
    }
}

// According to "Date Field Symbol Table" in
// http://userguide.icu-project.org/formatparse/datetime
// Symbol | Meaning              | Example(s)
//   h      hour in am/pm (1~12)    h    7
//                                  hh   07
//   H      hour in day (0~23)      H    0
//                                  HH   00
//   k      hour in day (1~24)      k    24
//                                  kk   24
//   K      hour in am/pm (0~11)    K    0
//                                  KK   00

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pattern {
    pub vptr: *const rt::Table,
    pub data: VectorPatternData,
}

impl Pattern {
    #[inline]
    pub unsafe fn construct(this: *mut Self, d1: *const [i8; 3], d2: *const [i8; 2]) {
        (*this).vptr = &raw const PATTERN_VTABLE.0.0.slots as *const rt::Table;
        create_data(&raw mut (*this).data, d1, d2);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const PATTERN_VTABLE.0.0.slots as *const rt::Table;
        VectorPatternData::destroy_pattern_data(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const VectorPatternData { &raw const (*this).data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternVtable {
    pub destroy: unsafe fn(*mut Pattern),
    pub delete: unsafe fn(*mut Pattern),
    pub get: unsafe fn(*const Pattern) -> *const VectorPatternData,
}

pub static PATTERN_VTABLE: rt::Const<(rt::VTable<PatternVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PatternVtable {
        destroy: Pattern::destroy,
        delete: |p0| unsafe {
            Pattern::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get: Pattern::get,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H11Trait {
    pub _empty: u8,
}

impl lazy_instance::Construct for H11Trait {
    #[inline(always)]
    unsafe fn construct(allocated_ptr: *mut rt::c_void) { H11Trait::construct(allocated_ptr) }
}

impl H11Trait {
    #[inline]
    pub unsafe fn construct(allocated_ptr: *mut rt::c_void) {
        Pattern::construct(allocated_ptr as *mut Pattern, rt::literal(b"KK\0"), rt::literal(b"K\0"));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H12Trait {
    pub _empty: u8,
}

impl lazy_instance::Construct for H12Trait {
    #[inline(always)]
    unsafe fn construct(allocated_ptr: *mut rt::c_void) { H12Trait::construct(allocated_ptr) }
}

impl H12Trait {
    #[inline]
    pub unsafe fn construct(allocated_ptr: *mut rt::c_void) {
        Pattern::construct(allocated_ptr as *mut Pattern, rt::literal(b"hh\0"), rt::literal(b"h\0"));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H23Trait {
    pub _empty: u8,
}

impl lazy_instance::Construct for H23Trait {
    #[inline(always)]
    unsafe fn construct(allocated_ptr: *mut rt::c_void) { H23Trait::construct(allocated_ptr) }
}

impl H23Trait {
    #[inline]
    pub unsafe fn construct(allocated_ptr: *mut rt::c_void) {
        Pattern::construct(allocated_ptr as *mut Pattern, rt::literal(b"HH\0"), rt::literal(b"H\0"));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H24Trait {
    pub _empty: u8,
}

impl lazy_instance::Construct for H24Trait {
    #[inline(always)]
    unsafe fn construct(allocated_ptr: *mut rt::c_void) { H24Trait::construct(allocated_ptr) }
}

impl H24Trait {
    #[inline]
    pub unsafe fn construct(allocated_ptr: *mut rt::c_void) {
        Pattern::construct(allocated_ptr as *mut Pattern, rt::literal(b"kk\0"), rt::literal(b"k\0"));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HDefaultTrait {
    pub _empty: u8,
}

impl lazy_instance::Construct for HDefaultTrait {
    #[inline(always)]
    unsafe fn construct(allocated_ptr: *mut rt::c_void) { HDefaultTrait::construct(allocated_ptr) }
}

impl HDefaultTrait {
    #[inline]
    pub unsafe fn construct(allocated_ptr: *mut rt::c_void) {
        Pattern::construct(allocated_ptr as *mut Pattern, rt::literal(b"jj\0"), rt::literal(b"j\0"));
    }
}

pub unsafe fn get_pattern_data(hour_cycle: HourCycle) -> *const VectorPatternData {
    match hour_cycle {
        HourCycle::H11 => {
            let object =
                LazyInstanceImpl::<Pattern, H11Trait>::pointer::<32>(GET_PATTERN_DATA_H11.p()) as *const Pattern;
            Pattern::get(object)
        }
        HourCycle::H12 => {
            let object =
                LazyInstanceImpl::<Pattern, H12Trait>::pointer::<32>(GET_PATTERN_DATA_H12.p()) as *const Pattern;
            Pattern::get(object)
        }
        HourCycle::H23 => {
            let object =
                LazyInstanceImpl::<Pattern, H23Trait>::pointer::<32>(GET_PATTERN_DATA_H23.p()) as *const Pattern;
            Pattern::get(object)
        }
        HourCycle::H24 => {
            let object =
                LazyInstanceImpl::<Pattern, H24Trait>::pointer::<32>(GET_PATTERN_DATA_H24.p()) as *const Pattern;
            Pattern::get(object)
        }
        HourCycle::Undefined => {
            let object = LazyInstanceImpl::<Pattern, HDefaultTrait>::pointer::<32>(H_DEFAULT.p()) as *const Pattern;
            Pattern::get(object)
        }
    }
}

pub static GET_PATTERN_DATA_H11: rt::Global<LazyInstanceImpl<Pattern, H11Trait>> = rt::Global::zeroed();

pub static GET_PATTERN_DATA_H12: rt::Global<LazyInstanceImpl<Pattern, H12Trait>> = rt::Global::zeroed();

pub static GET_PATTERN_DATA_H23: rt::Global<LazyInstanceImpl<Pattern, H23Trait>> = rt::Global::zeroed();

pub static GET_PATTERN_DATA_H24: rt::Global<LazyInstanceImpl<Pattern, H24Trait>> = rt::Global::zeroed();

pub static H_DEFAULT: rt::Global<LazyInstanceImpl<Pattern, HDefaultTrait>> = rt::Global::zeroed();

pub unsafe fn get_gmt_tz_id(ret: *mut basic_string<i8>, input: *const basic_string<i8>) {
    rt::object!(
        basic_string<i8>,
        ret_ = <basic_string<i8>>::construct_with_s(c"Etc/GMT".as_ptr(), rt::zeroed!(allocator<i8>))
    );
    match <basic_string<i8>>::length(input) {
        8 => {
            if *<basic_string<i8>>::index(input, 7) as u8 == b'0' {
                add_string(ret, ret_, b'0' as i8);
                return;
            }
        }
        9 => {
            if (*<basic_string<i8>>::index(input, 7) as u8 == b'+'
                || *<basic_string<i8>>::index(input, 7) as u8 == b'-')
                && is_in_range_i8(*<basic_string<i8>>::index(input, 8), b'0' as i8, b'9' as i8)
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    add_string(t.p(), ret_, *<basic_string<i8>>::index(input, 7));
                    add_string_move(ret, t.live(), *<basic_string<i8>>::index(input, 8));
                }
                return;
            }
        }
        10 => {
            if (*<basic_string<i8>>::index(input, 7) as u8 == b'+'
                || *<basic_string<i8>>::index(input, 7) as u8 == b'-')
                && *<basic_string<i8>>::index(input, 8) as u8 == b'1'
                && is_in_range_i8(*<basic_string<i8>>::index(input, 9), b'0' as i8, b'4' as i8)
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_string_move(
                        t_2.p(),
                        {
                            add_string(t.p(), ret_, *<basic_string<i8>>::index(input, 7));
                            t.live()
                        },
                        *<basic_string<i8>>::index(input, 8),
                    );
                    add_string_move(ret, t_2.live(), *<basic_string<i8>>::index(input, 9));
                }
                return;
            }
        }
        _ => {}
    }
    <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
}

/// Locale independenty version of isalpha for ascii range. This will return
/// false if the ch is alpha but not in ascii range.
pub unsafe fn is_ascii_alpha(ch: i8) -> bool {
    is_in_range_i8(ch, b'A' as i8, b'Z' as i8) || is_in_range_i8(ch, b'a' as i8, b'z' as i8)
}

/// Locale independent toupper for ascii range. This will not return İ (dotted I)
/// for i under Turkish locale while std::toupper may.
pub unsafe fn locale_independent_ascii_to_upper(ch: i8) -> i8 {
    (if is_in_range_i8(ch, b'a' as i8, b'z' as i8) { ch as i32 - b'a' as i32 + b'A' as i32 } else { ch as i32 }) as i8
}

/// Locale independent tolower for ascii range.
pub unsafe fn locale_independent_ascii_to_lower(ch: i8) -> i8 {
    (if is_in_range_i8(ch, b'A' as i8, b'Z' as i8) { ch as i32 - b'A' as i32 + b'a' as i32 } else { ch as i32 }) as i8
}

/// Returns titlecased location, bueNos_airES -> Buenos_Aires
/// or ho_cHi_minH -> Ho_Chi_Minh. It is locale-agnostic and only
/// deals with ASCII only characters.
/// 'of', 'au' and 'es' are special-cased and lowercased.
/// ICU's timezone parsing is case sensitive, but ECMA_SCRIPT is case insensitive
pub unsafe fn to_title_case_timezone_location(ret: *mut basic_string<i8>, input: *const basic_string<i8>) {
    rt::object!(basic_string<i8>, title_cased = <basic_string<i8>>::construct());
    let mut word_length: i32 = 0;
    for ch in rt::values(<basic_string<i8>>::begin_const(input).__i, <basic_string<i8>>::end_const(input).__i) {
        // Convert first char to upper case, the rest to lower case
        if is_ascii_alpha(ch) {
            <basic_string<i8>>::add_assign_i8(
                title_cased,
                if word_length == 0 {
                    locale_independent_ascii_to_upper(ch)
                } else {
                    locale_independent_ascii_to_lower(ch)
                },
            );
            word_length = word_length.wrapping_add(1);
        } else if ch as u8 == b'_' || ch as u8 == b'-' || ch as u8 == b'/' {
            // Special case Au/Es/Of to be lower case.
            if word_length == 2 {
                let pos = <basic_string<i8>>::length(title_cased).wrapping_sub(2);
                let substr = <basic_string<i8>>::to_string_view(title_cased).substr_i8(pos, 2);
                if eq(
                    substr,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Of".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                ) || eq(
                    substr,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Es".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                ) || eq(
                    substr,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Au".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    *<basic_string<i8>>::index_mut(title_cased, pos) =
                        locale_independent_ascii_to_lower(*<basic_string<i8>>::index_mut(title_cased, pos));
                }
            }
            <basic_string<i8>>::add_assign_i8(title_cased, ch);
            word_length = 0;
        } else {
            // Invalid input
            <basic_string<i8>>::construct(ret);
            return;
        }
    }
    <basic_string<i8>>::construct_move(ret, title_cased);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialTimeZoneMap {
    pub map: MapStringBasicStringString,
}

impl SpecialTimeZoneMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapStringBasicStringString::construct(&raw mut (*this).map);
        Self::add(this, c"America/Argentina/ComodRivadavia".as_ptr());
        Self::add(this, c"America/Knox_IN".as_ptr());
        Self::add(this, c"Antarctica/DumontDUrville".as_ptr());
        Self::add(this, c"Antarctica/McMurdo".as_ptr());
        Self::add(this, c"Australia/ACT".as_ptr());
        Self::add(this, c"Australia/LHI".as_ptr());
        Self::add(this, c"Australia/NSW".as_ptr());
        Self::add(this, c"Brazil/DeNoronha".as_ptr());
        Self::add(this, c"Chile/EasterIsland".as_ptr());
        Self::add(this, c"GB".as_ptr());
        Self::add(this, c"GB-Eire".as_ptr());
        Self::add(this, c"Mexico/BajaNorte".as_ptr());
        Self::add(this, c"Mexico/BajaSur".as_ptr());
        Self::add(this, c"NZ".as_ptr());
        Self::add(this, c"NZ-CHAT".as_ptr());
        Self::add(this, c"W-SU".as_ptr());
    }

    #[inline]
    pub unsafe fn find(ret: *mut basic_string<i8>, this: *mut Self, id: *const basic_string<i8>) {
        let it = MapStringBasicStringString::find_string_basic_string(&raw mut (*this).map, id);
        if ne::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(it, MapStringBasicStringString::end_4(&raw mut (*this).map))
        {
            <basic_string<i8>>::construct_copy(
                ret,
                &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(&raw const it)).second,
            );
            return;
        }
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, mut id: *const i8) {
        rt::object!(basic_string<i8>, upper = <basic_string<i8>>::construct_with_s(id, rt::zeroed!(allocator<i8>)));
        transform_i8(
            <basic_string<i8>>::begin(upper),
            <basic_string<i8>>::end(upper),
            <basic_string<i8>>::begin(upper),
            Some(locale_independent_ascii_to_upper),
        );
        {
            rt::temp!(t, PairStringBasicStringConstStringBasicStringConst);
            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_str_ref_string(
                t.p(),
                upper,
                &raw mut id,
            );
            MapStringBasicStringString::insert_string_3::<UniquePtrStringValueTypeTreeNodeStringBasicString>(
                &raw mut (*this).map,
                t.live(),
            );
        }
    }
}

impl Construct for SpecialTimeZoneMap {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SpecialTimeZoneMap::construct(this) }
}

impl JSDateTimeFormat {
    /// Return the time zone id which match ICU's expectation of title casing
    /// return empty string when error.
    pub unsafe fn canonicalize_time_zone_id(ret: *mut basic_string<i8>, input: *const basic_string<i8>) {
        rt::object!(basic_string<i8>, upper = <basic_string<i8>>::construct_copy(input));
        transform_i8(
            <basic_string<i8>>::begin(upper),
            <basic_string<i8>>::end(upper),
            <basic_string<i8>>::begin(upper),
            Some(locale_independent_ascii_to_upper),
        );
        if <basic_string<i8>>::length(upper) == 3 {
            if eq_str(upper, c"GMT".as_ptr()) {
                <basic_string<i8>>::construct_with_s(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            // For id such as "CET", return upper case.
            <basic_string<i8>>::construct_move(ret, upper);
            return;
        } else if <basic_string<i8>>::length(upper) == 7
            && b'0' as i8 <= *<basic_string<i8>>::index_mut(upper, 3)
            && *<basic_string<i8>>::index_mut(upper, 3) <= b'9' as i8
        {
            // For id such as "CST6CDT", return upper case.
            <basic_string<i8>>::construct_move(ret, upper);
            return;
        } else if <basic_string<i8>>::length(upper) > 3 {
            if rt::memcmp(
                <basic_string<i8>>::c_str(upper) as *const rt::c_void,
                c"ETC".as_ptr() as *const rt::c_void,
                3usize,
            ) == 0
            {
                if eq_str(upper, c"ETC/UTC".as_ptr())
                    || eq_str(upper, c"ETC/GMT".as_ptr())
                    || eq_str(upper, c"ETC/UCT".as_ptr())
                {
                    <basic_string<i8>>::construct_with_s(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                if strncmp(<basic_string<i8>>::c_str(upper), c"ETC/GMT".as_ptr(), 7) == 0 {
                    get_gmt_tz_id(ret, input);
                    return;
                }
            } else if rt::memcmp(
                <basic_string<i8>>::c_str(upper) as *const rt::c_void,
                c"GMT".as_ptr() as *const rt::c_void,
                3usize,
            ) == 0
            {
                if eq_str(upper, c"GMT0".as_ptr())
                    || eq_str(upper, c"GMT+0".as_ptr())
                    || eq_str(upper, c"GMT-0".as_ptr())
                {
                    <basic_string<i8>>::construct_with_s(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
            } else if rt::memcmp(
                <basic_string<i8>>::c_str(upper) as *const rt::c_void,
                c"US/".as_ptr() as *const rt::c_void,
                3usize,
            ) == 0
            {
                to_title_case_timezone_location(ret, input);
                let _title = rt::guard(ret);
                if <basic_string<i8>>::length(ret) >= 2 {
                    // Change "Us/" to "US/"
                    *<basic_string<i8>>::index_mut(ret, 1) = b'S' as i8;
                }
                core::mem::forget(_title);
                return;
            } else if strncmp(<basic_string<i8>>::c_str(upper), c"SYSTEMV/".as_ptr(), 8) == 0 {
                <basic_string<i8>>::replace_s(upper, 0, 8, c"SystemV/".as_ptr());
                <basic_string<i8>>::construct_move(ret, upper);
                return;
            }
        }
        // We expect only _, '-' and / beside ASCII letters.

        let mut special_case = rt::room!(basic_string<i8>);
        SpecialTimeZoneMap::find(
            &raw mut special_case,
            LazyInstanceImplSpecialTimeZoneMap::pointer::<24>(SPECIAL_TIME_ZONE_MAP.p()),
            upper,
        );
        let _special_case = rt::guard(&raw mut special_case);
        if !<basic_string<i8>>::empty(&raw const special_case) {
            <basic_string<i8>>::construct_move(ret, &raw mut special_case);
            return;
        }
        to_title_case_timezone_location(ret, input);
    }
}

// We expect only _, '-' and / beside ASCII letters.

pub static SPECIAL_TIME_ZONE_MAP: rt::Global<LazyInstanceImplSpecialTimeZoneMap> = rt::Global::zeroed();

pub unsafe fn date_time_style_as_string(isolate: *mut Isolate, style: DateTimeStyle) -> DirectHandle<String> {
    match style {
        DateTimeStyle::Full => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::full_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        DateTimeStyle::Long => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::long_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        DateTimeStyle::Medium => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::medium_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        DateTimeStyle::Short => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::short_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        DateTimeStyle::Undefined => unreachable!(),
    }
}

pub unsafe fn fractional_second_digits_from_pattern(pattern: *const basic_string<i8>) -> i32 {
    let mut result: i32 = 0;
    let mut i: usize = 0;
    while i < <basic_string<i8>>::length(pattern) && result < 3 {
        if *<basic_string<i8>>::index(pattern, i) as u8 == b'S' {
            result += 1;
        }
        i += 1;
    }
    result
}

impl JSDateTimeFormat {
    pub unsafe fn time_zone_id(isolate: *mut Isolate, tz: *const TimeZone) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        rt::object!(time_zone = UnicodeString::construct());
        TimeZone::get_id(tz, time_zone);
        rt::object!(canonical_time_zone = UnicodeString::construct());
        if UnicodeString::eq(time_zone, (const { &rt::utf16::<4>("GMT") }).as_ptr() as *const [u16; 4]) {
            UnicodeString::assign(
                canonical_time_zone,
                (const { &rt::utf16::<7>("+00:00") }).as_ptr() as *const [u16; 7],
            );
        } else {
            let mut status = U_ZERO_ERROR;
            get_canonical_id(time_zone, canonical_time_zone, &raw mut status);
            if u_failure(status) != 0 {
                // When the time_zone is neither a known system time zone ID nor a
                // valid custom time zone ID, the status is a failure.
                return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    factory as *mut FactoryBase<Factory>,
                ));
            }
        }
        let mut timezone_value = DirectHandle::<String>::new();
        if !Intl::time_zone_id_to_string_isolate(isolate, canonical_time_zone).to_direct_handle(&raw mut timezone_value)
        {
            return DirectHandle::<Object>::new();
        }
        DirectHandle::from_direct_handle(timezone_value)
    }
}

pub unsafe fn get_calendar(isolate: *mut Isolate, simple_date_format: *const SimpleDateFormat) -> DirectHandle<String> {
    // getType() returns legacy calendar type name instead of LDML/BCP47 calendar
    // key values. intl.js maps them to BCP47 values for key "ca".
    // TODO(jshin): Consider doing it here, instead.
    rt::local!(calendar_str, basic_string<i8>);
    let object = ((**(simple_date_format as *const *const DateFormatVtable)).get_calendar)(
        simple_date_format as *const DateFormat,
    );
    <basic_string<i8>>::construct_with_s(
        calendar_str,
        ((**(object as *const *const CalendarVtable)).get_type)(object),
        rt::zeroed!(allocator<i8>),
    );
    let _calendar_str = rt::guard(calendar_str);
    // Maps ICU calendar names to LDML/BCP47 types for key 'ca'.
    // See typeMap section in third_party/icu/source/data/misc/keyTypeData.txt
    // and
    // http://www.unicode.org/repos/cldr/tags/latest/common/bcp47/calendar.xml
    if eq_str(calendar_str, c"gregorian".as_ptr()) {
        <basic_string<i8>>::assign_str_2(calendar_str, c"gregory".as_ptr());
    } else if eq_str(calendar_str, c"ethiopic-amete-alem".as_ptr()) {
        <basic_string<i8>>::assign_str_2(calendar_str, c"ethioaa".as_ptr());
    }
    DirectHandle::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        <basic_string<i8>>::c_str(calendar_str),
        AllocationType::Young,
    ))
}

pub unsafe fn get_time_zone(
    isolate: *mut Isolate,
    simple_date_format: *const SimpleDateFormat,
) -> DirectHandle<Object> {
    JSDateTimeFormat::time_zone_id(
        isolate,
        imports::get_time_zone(((**(simple_date_format as *const *const DateFormatVtable)).get_calendar)(
            simple_date_format as *const DateFormat,
        )),
    )
}

impl JSDateTimeFormat {
    pub unsafe fn calendar(isolate: *mut Isolate, date_time_format: DirectHandle<Self>) -> DirectHandle<String> {
        get_calendar(
            isolate,
            ManagedPtr::<SimpleDateFormat>::deref(
                &mut rt::scoped(Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
                    Self::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow(),
                ))
                .0,
            ),
        )
    }

    pub unsafe fn time_zone(isolate: *mut Isolate, date_time_format: DirectHandle<Self>) -> DirectHandle<Object> {
        get_time_zone(
            isolate,
            ManagedPtr::<SimpleDateFormat>::deref(
                &mut rt::scoped(Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
                    Self::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow(),
                ))
                .0,
            ),
        )
    }

    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
    pub unsafe fn resolved_options(
        isolate: *mut Isolate,
        date_time_format: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let options = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale =
            DirectHandle::<String>::with_object(Self::locale(date_time_format.arrow().arrow().arrow()), isolate);
        rt::scoped!(
            ManagedPtr<Locale>,
            icu_locale = Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                Self::icu_locale(date_time_format.arrow().arrow().arrow()).arrow()
            )
        );
        rt::scoped!(
            ManagedPtr<SimpleDateFormat>,
            icu_simple_date_format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
                Self::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
            )
        );
        let timezone = Self::time_zone(isolate, date_time_format);
        // Ugly hack. ICU doesn't expose numbering system in any way, so we have
        // to assume that for given locale NumberingSystem constructor produces the
        // same digits as NumberFormat/Calendar would.
        // Tracked by https://unicode-org.atlassian.net/browse/ICU-13431
        rt::object!(
            basic_string<i8>,
            numbering_system = Intl::get_numbering_system(ManagedPtr::<Locale>::deref(&raw mut icu_locale))
        );
        rt::object!(pattern_unicode = UnicodeString::construct());
        let object = ManagedPtr::<SimpleDateFormat>::arrow(&raw mut icu_simple_date_format) as *const SimpleDateFormat;
        ((**(object as *const *const SimpleDateFormatVtable)).to_pattern)(object, pattern_unicode);
        rt::object!(basic_string<i8>, pattern = <basic_string<i8>>::construct());
        UnicodeString::to_utf8_string(pattern_unicode, pattern);
        // 5. For each row of Table 6, except the header row, in table order, do
        // Table 6: Resolved Options of date_time_format Instances
        //  Internal Slot          Property
        //    [[Locale]]           "locale"
        //    [[Calendar]]         "calendar"
        //    [[NumberingSystem]]  "numberingSystem"
        //    [[TimeZone]]         "timeZone"
        //    [[HourCycle]]        "hourCycle"
        //                         "hour12"
        //    [[Weekday]]          "weekday"
        //    [[Era]]              "era"
        //    [[Year]]             "year"
        //    [[Month]]            "month"
        //    [[Day]]              "day"
        //    [[Hour]]             "hour"
        //    [[Minute]]           "minute"
        //    [[Second]]           "second"
        //    [[FractionalSecondDigits]]     "fractionalSecondDigits"
        //    [[TimeZoneName]]     "timeZoneName"
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::locale_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(locale),
            just_move::<ShouldThrow>(ShouldThrow::DontThrow),
        );
        let calendar = Self::calendar(isolate, date_time_format);
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::calendar_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(calendar),
            just_move::<ShouldThrow>(ShouldThrow::DontThrow),
        );
        if !<basic_string<i8>>::empty(numbering_system) {
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::numbering_system_string(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    factory as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::c_str(numbering_system),
                    AllocationType::Young,
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            );
        }
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::time_zone_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            timezone,
            just_move::<ShouldThrow>(ShouldThrow::DontThrow),
        );
        // 5.b.i. Let hc be dtf.[[HourCycle]].
        let hc = Self::hour_cycle(date_time_format.arrow().arrow().arrow());
        if !matches!(hc, HourCycle::Undefined) {
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::hour_cycle_string(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_handle_string(Self::hour_cycle_as_string(
                    date_time_format.arrow().arrow().arrow(),
                    isolate,
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            );
            match hc {
                //  ii. If hc is "h11" or "h12", let v be true.
                HourCycle::H11 | HourCycle::H12 => {
                    JSReceiver::create_data_property(
                        isolate,
                        DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::hour12_string::<
                            Isolate,
                        >(
                            factory as *mut FactoryBase<Factory>
                        )),
                        DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        just_move::<ShouldThrow>(ShouldThrow::DontThrow),
                    );
                }
                // iii. Else if, hc is "h23" or "h24", let v be false.
                HourCycle::H23 | HourCycle::H24 => {
                    JSReceiver::create_data_property(
                        isolate,
                        DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::hour12_string::<
                            Isolate,
                        >(
                            factory as *mut FactoryBase<Factory>
                        )),
                        DirectHandle::<Object>::from_handle_false(FactoryBase::<Factory>::false_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        just_move::<ShouldThrow>(ShouldThrow::DontThrow),
                    );
                }
                // iv. Else, let v be undefined.
                HourCycle::Undefined => {}
            }
        }
        // If dateStyle and timeStyle are undefined, then internal slots
        // listed in "Table 1: Components of date and time formats" will be set
        // in Step 33.f.iii.1 of InitializeDateTimeFormat
        if matches!(Self::date_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined)
            && matches!(Self::time_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined)
        {
            let range = get_pattern_items();
            for item in rt::each(VectorPatternItem::begin_const(range).__i, VectorPatternItem::end_const(range).__i) {
                // fractionalSecondsDigits need to be added before timeZoneName
                if matches!((*item).property, DateTimeProperty::TimeZoneName) {
                    let fsd = fractional_second_digits_from_pattern(pattern);
                    if fsd > 0 {
                        JSReceiver::create_data_property(
                            isolate,
                            DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                            DirectHandle::<Name>::from_handle_internalized_string(
                                FactoryBase::<Factory>::fractional_second_digits_string::<Isolate>(
                                    factory as *mut FactoryBase<Factory>,
                                ),
                            ),
                            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
                                factory as *mut FactoryBase<Factory>,
                                fsd,
                            )),
                            just_move::<ShouldThrow>(ShouldThrow::DontThrow),
                        );
                    }
                }
                for pair in rt::each(
                    VectorPatternMap::begin_const(&raw const (*item).pairs).__i,
                    VectorPatternMap::end_const(&raw const (*item).pairs).__i,
                ) {
                    if <basic_string<i8>>::find_str(pattern, (*pair).pattern, 0) != usize::MAX {
                        JSReceiver::create_data_property(
                            isolate,
                            DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                            DirectHandle::<Name>::from_handle_string(get_property_string(factory, (*item).property)),
                            DirectHandle::<Object>::from_handle_string(
                                FactoryBase::<Factory>::new_string_from_ascii_checked(
                                    factory as *mut FactoryBase<Factory>,
                                    (*pair).value,
                                    AllocationType::Young,
                                ),
                            ),
                            just_move::<ShouldThrow>(ShouldThrow::DontThrow),
                        );
                        break;
                    }
                }
            }
        }
        // dateStyle
        if !matches!(Self::date_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined) {
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::date_style_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_direct_handle(date_time_style_as_string(
                    isolate,
                    Self::date_style(date_time_format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            );
        }
        // timeStyle
        if !matches!(Self::time_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined) {
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::time_style_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_direct_handle(date_time_style_as_string(
                    isolate,
                    Self::time_style(date_time_format.arrow().arrow().arrow()),
                )),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            );
        }
        MaybeDirectHandle::from_direct_handle(options)
    }
}

/// https://tc39.es/ecma262/#sec-temporal-istemporalobject
pub unsafe fn is_temporal_object(value: DirectHandle<Object>) -> bool {
    // 1. If Type(value) is not Object, then
    if !is_js_receiver(value.deref_object()) {
        // a. Return false.
        return false;
    }
    // 2. If value does not have an [[InitializedTemporalDate]],
    // [[InitializedTemporalTime]], [[InitializedTemporalDateTime]],
    // [[InitializedTemporalZonedDateTime]], [[InitializedTemporalYearMonth]],
    // [[InitializedTemporalMonthDay]], or [[InitializedTemporalInstant]] internal
    // slot, then
    if !is_js_temporal_plain_date(value.deref_object())
        && !is_js_temporal_plain_time(value.deref_object())
        && !is_js_temporal_plain_date_time(value.deref_object())
        && !is_js_temporal_zoned_date_time(value.deref_object())
        && !is_js_temporal_plain_year_month(value.deref_object())
        && !is_js_temporal_plain_month_day(value.deref_object())
        && !is_js_temporal_instant(value.deref_object())
    {
        // a. Return false.
        return false;
    }
    // 3. Return true.
    true
}

/// https://tc39.es/ecma262/#sec-temporal-sametemporaltype
pub unsafe fn same_temporal_type(x: DirectHandle<Object>, y: DirectHandle<Object>) -> bool {
    // 1. If either of ! IsTemporalObject(x) or ! IsTemporalObject(y) is false,
    // return false.
    if !is_temporal_object(x) {
        return false;
    }
    if !is_temporal_object(y) {
        return false;
    }
    // 2. If x has an [[InitializedTemporalDate]] internal slot and y does not,
    // return false.
    if is_js_temporal_plain_date(x.deref_object()) && !is_js_temporal_plain_date(y.deref_object()) {
        return false;
    }
    // 3. If x has an [[InitializedTemporalTime]] internal slot and y does not,
    // return false.
    if is_js_temporal_plain_time(x.deref_object()) && !is_js_temporal_plain_time(y.deref_object()) {
        return false;
    }
    // 4. If x has an [[InitializedTemporalDateTime]] internal slot and y does
    // not, return false.
    if is_js_temporal_plain_date_time(x.deref_object()) && !is_js_temporal_plain_date_time(y.deref_object()) {
        return false;
    }
    // 5. If x has an [[InitializedTemporalZonedDateTime]] internal slot and y
    // does not, return false.
    if is_js_temporal_zoned_date_time(x.deref_object()) && !is_js_temporal_zoned_date_time(y.deref_object()) {
        return false;
    }
    // 6. If x has an [[InitializedTemporalYearMonth]] internal slot and y does
    // not, return false.
    if is_js_temporal_plain_year_month(x.deref_object()) && !is_js_temporal_plain_year_month(y.deref_object()) {
        return false;
    }
    // 7. If x has an [[InitializedTemporalMonthDay]] internal slot and y does
    // not, return false.
    if is_js_temporal_plain_month_day(x.deref_object()) && !is_js_temporal_plain_month_day(y.deref_object()) {
        return false;
    }
    // 8. If x has an [[InitializedTemporalInstant]] internal slot and y does not,
    // return false.
    if is_js_temporal_instant(x.deref_object()) && !is_js_temporal_instant(y.deref_object()) {
        return false;
    }
    // 9. Return true.
    true
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PatternKind {
    Date,
    PlainDate,
    PlainDateTime,
    PlainTime,
    PlainYearMonth,
    PlainMonthDay,
    Instant,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeValueRecord {
    pub epoch_milliseconds: f64,
    pub kind: PatternKind,
    pub is_plain: bool,
}

pub unsafe fn calendar_equals(kind: AnyCalendarKind, date_time_format: *const SimpleDateFormat) -> bool {
    let object =
        ((**(date_time_format as *const *const DateFormatVtable)).get_calendar)(date_time_format as *const DateFormat);
    let other_kind =
        basic_string_view::<i8, CharTraitsI8>::from_s(((**(object as *const *const CalendarVtable)).get_type)(object));
    // Note: some calendars have aliases, and "islamic" encompasses all Islamic
    // calendars
    //
    // We unfortuantely have to string match against ICU4C's values. We could
    // potentially get away with parsing AnyCalendarKind from string, however
    // ICU4C has slightly different calendar name behavior from ICU4X around
    // islamic calendars. This works for now, and perhaps temporal_rs can add
    // a match_icu4c_calendar function to move this logic out of V8.
    match kind.to_any_calendar_kind_value() {
        AnyCalendarKind::BUDDHIST => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"buddhist".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::CHINESE => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"chinese".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::COPTIC => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"coptic".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::DANGI => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"dangi".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::ETHIOPIAN => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ethiopic".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::ETHIOPIAN_AMETE_ALEM => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ethiopic-amete-alem".as_ptr(),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
            ) || eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ethioaa".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::GREGORIAN => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"gregorian".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::HEBREW => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"hebrew".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::INDIAN => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"indian".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::HIJRI_TABULAR_TYPE_II_FRIDAY => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"islamic-civil".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
            ) || eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"islamicc".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ) || eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"islamic".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::HIJRI_TABULAR_TYPE_II_THURSDAY => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"islamic-tbla".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ) || eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"islamic".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::HIJRI_UMM_AL_QURA => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"islamic-umalqura".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
            ) || eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"islamic".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::ISO => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"iso8601".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::JAPANESE | AnyCalendarKind::JAPANESE_EXTENDED => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"japanese".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::PERSIAN => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"persian".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        AnyCalendarKind::ROC => {
            return eq(
                other_kind,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"roc".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
            );
        }
        _ => {}
    }
    // Exhaustive match
    unreachable!()
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalinstant
pub unsafe fn handle_date_time_temporal_instant(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    instant: DirectHandle<JSTemporalInstant>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    // 1. Assert: instant has an [[InitializedTemporalInstant]] internal slot.
    // 2. Let pattern be dateTimeFormat.[[TemporalInstantPattern]].
    // 3. If pattern is null, throw a TypeError exception.

    // 4. Return the Record { [[pattern]]: pattern.[[pattern]], [[rangePatterns]]:
    // pattern.[[rangePatterns]], [[epochNanoseconds]]: instant.[[Nanoseconds]] }.

    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let milliseconds =
        Instant::epoch_milliseconds(CppGCManaged::<Instant>::raw::<{ TypeIdForManagedInstant::VALUE as u32 }>(
            JSTemporalInstant::instant(instant.arrow().arrow().arrow()).arrow(),
            no_gc,
        )) as f64;
    just_move::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: milliseconds,
        kind: PatternKind::Instant,
        is_plain: false,
    })
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalyearmonth
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalmonthday
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldatetime
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldate
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaltime
pub unsafe fn handle_date_time_temporal_generic<T: Copy, U: Copy>(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<T>,
) -> Maybe<DateTimeValueRecord>
where
    U: Calendar,
    T: WrappedRust<U> + GetEpochMillisecondsForUtc,
{
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
            JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
        )
    );
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar::kind(<U as Calendar>::calendar(CppGCManagedPtr::<U>::arrow(&mut rt::scoped(<T as WrappedRust<U>>::wrapped_rust(temporal.arrow().arrow().arrow())).0)));
    let mut throw_mismatch_calendar =
        !calendar_equals(calendar_kind, ManagedPtr::<SimpleDateFormat>::deref(&raw mut icu_date_format));
    throw_mismatch_calendar &= calendar_kind.to_any_calendar_kind_value() != AnyCalendarKind::ISO;
    if throw_mismatch_calendar {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::MismatchedCalendars)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    let mut epoch_milliseconds: isize = 0;
    if !Maybe::<isize>::to(
        &<T as GetEpochMillisecondsForUtc>::get_epoch_milliseconds_for_utc(temporal.arrow().arrow().arrow(), isolate),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    just_move::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

pub unsafe fn handle_date_time_temporal_generic_2<T: Copy, U: Copy>(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<T>,
) -> Maybe<DateTimeValueRecord>
where
    U: Calendar,
    T: WrappedRust<U> + GetEpochMillisecondsForUtc_2,
{
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
            JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
        )
    );
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar::kind(<U as Calendar>::calendar(CppGCManagedPtr::<U>::arrow(&mut rt::scoped(<T as WrappedRust<U>>::wrapped_rust(temporal.arrow().arrow().arrow())).0)));
    let throw_mismatch_calendar =
        !calendar_equals(calendar_kind, ManagedPtr::<SimpleDateFormat>::deref(&raw mut icu_date_format));
    if throw_mismatch_calendar {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::MismatchedCalendars)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    let mut epoch_milliseconds: isize = 0;
    if !Maybe::<isize>::to(
        &<T as GetEpochMillisecondsForUtc_2>::get_epoch_milliseconds_for_utc(temporal.arrow().arrow().arrow(), isolate),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    just_move::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

pub unsafe fn handle_date_time_temporal_generic_js_temporal_plain_time(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<JSTemporalPlainTime>,
) -> Maybe<DateTimeValueRecord> {
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
            JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
        )
    );
    // Onlt perform this check for calendared types (not Time)
    let mut epoch_milliseconds: isize = 0;
    if !Maybe::<isize>::to(
        &JSTemporalPlainTime::get_epoch_milliseconds_for_utc(temporal.arrow().arrow().arrow(), isolate),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    just_move::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalyearmonth
pub unsafe fn handle_date_time_temporal_year_month(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_year_month: DirectHandle<JSTemporalPlainYearMonth>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::to_ptr_2(
        &handle_date_time_temporal_generic_2::<JSTemporalPlainYearMonth, PlainYearMonth>(
            isolate,
            date_time_format,
            PatternKind::PlainYearMonth,
            temporal_year_month,
        ),
        &raw mut res,
    ) {
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainYearMonthFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainYearMonthFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if matches!(JSDateTimeFormat::date_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined)
        && !matches!(JSDateTimeFormat::time_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined)
    {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args::<DirectHandle<JSTemporalPlainYearMonth>, JSTemporalPlainYearMonth>(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidArgumentForTemporal,
                    temporal_year_month,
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
    just::<DateTimeValueRecord>(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalmonthday
pub unsafe fn handle_date_time_temporal_month_day(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_month_day: DirectHandle<JSTemporalPlainMonthDay>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::to_ptr_2(
        &handle_date_time_temporal_generic_2::<JSTemporalPlainMonthDay, PlainMonthDay>(
            isolate,
            date_time_format,
            PatternKind::PlainMonthDay,
            temporal_month_day,
        ),
        &raw mut res,
    ) {
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainMonthDayFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainMonthDayFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if matches!(JSDateTimeFormat::date_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined)
        && !matches!(JSDateTimeFormat::time_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined)
    {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args::<DirectHandle<JSTemporalPlainMonthDay>, JSTemporalPlainMonthDay>(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidArgumentForTemporal,
                    temporal_month_day,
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
    just::<DateTimeValueRecord>(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldatetime
pub unsafe fn handle_date_time_temporal_date_time(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    date_time: DirectHandle<JSTemporalPlainDateTime>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    handle_date_time_temporal_generic::<JSTemporalPlainDateTime, PlainDateTime>(
        isolate,
        date_time_format,
        PatternKind::PlainDateTime,
        date_time,
    )
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldate
pub unsafe fn handle_date_time_temporal_date(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_date: DirectHandle<JSTemporalPlainDate>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::to_ptr_2(
        &handle_date_time_temporal_generic::<JSTemporalPlainDate, PlainDate>(
            isolate,
            date_time_format,
            PatternKind::PlainDate,
            temporal_date,
        ),
        &raw mut res,
    ) {
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainDateFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if matches!(JSDateTimeFormat::date_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined)
        && !matches!(JSDateTimeFormat::time_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined)
    {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args::<DirectHandle<JSTemporalPlainDate>, JSTemporalPlainDate>(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidArgumentForTemporal,
                    temporal_date,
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
    just::<DateTimeValueRecord>(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaltime
pub unsafe fn handle_date_time_temporal_time(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_time: DirectHandle<JSTemporalPlainTime>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::to_ptr_2(
        &handle_date_time_temporal_generic_js_temporal_plain_time(
            isolate,
            date_time_format,
            PatternKind::PlainTime,
            temporal_time,
        ),
        &raw mut res,
    ) {
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainTimeFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainTimeFormat]] is null when timeStyle is undefined and
    // dateStyle is not undefined.
    if !matches!(JSDateTimeFormat::date_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined)
        && matches!(JSDateTimeFormat::time_style(date_time_format.arrow().arrow().arrow()), DateTimeStyle::Undefined)
    {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args::<DirectHandle<JSTemporalPlainTime>, JSTemporalPlainTime>(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidArgumentForTemporal,
                    temporal_time,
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
    just::<DateTimeValueRecord>(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimeothers
pub unsafe fn handle_date_time_others(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    // 1. Assert: ! IsTemporalObject(x) is false.
    // 2. Let pattern be dateTimeFormat.[[Pattern]].

    // 3. Let rangePatterns be dateTimeFormat.[[RangePatterns]].

    // 4. If x is undefined, then
    let mut x: f64;
    if is_undefined_object(x_obj.deref_object()) {
        // a. Set x to ! Call(%Date.now%, undefined).
        x = JSDate::current_time_value(isolate) as f64;
        // 5. Else,
    } else {
        // a. Set x to ? ToNumber(x).
        if !Object::to_number_object_direct_handle(isolate, x_obj).to_object(&raw mut x_obj) {
            return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
        }
        x = Object::number_value_object(x_obj.deref_object());
    }
    // 6. Set x to TimeClip(x).
    // 7. If x is NaN, throw a RangeError exception.
    if !DateCache::try_time_clip(&raw mut x) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidTimeValue)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 8. Let epochNanoseconds be ℤ(x) × 10^6ℤ.

    // 9. Return the Record { [[pattern]]: pattern, [[rangePatterns]]:
    // rangePatterns, [[epochNanoseconds]]: epochNanoseconds }.
    just_move::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: x,
        kind: PatternKind::Date,
        is_plain: false,
    })
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimevalue
/// We further transform the returned value in handle_date_time_value
pub unsafe fn handle_date_time_value(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    x: DirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    if is_temporal_object(x) {
        // a. If x has an [[InitializedTemporalDate]] internal slot, then
        if is_js_temporal_plain_date(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalDate(dateTimeFormat, x).
            return handle_date_time_temporal_date(
                isolate,
                date_time_format,
                cast::<DirectHandle<Object>, DirectHandle<JSTemporalPlainDate>, JSTemporalPlainDate, Object>(x),
                method_name,
            );
        }
        // b. If x has an [[InitializedTemporalYearMonth]] internal slot, then
        if is_js_temporal_plain_year_month(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalYearMonth(dateTimeFormat, x).
            return handle_date_time_temporal_year_month(
                isolate,
                date_time_format,
                cast::<DirectHandle<Object>, DirectHandle<JSTemporalPlainYearMonth>, JSTemporalPlainYearMonth, Object>(
                    x,
                ),
                method_name,
            );
        }
        // c. If x has an [[InitializedTemporalMonthDay]] internal slot, then
        if is_js_temporal_plain_month_day(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalMonthDay(dateTimeFormat, x).
            return handle_date_time_temporal_month_day(
                isolate,
                date_time_format,
                cast::<DirectHandle<Object>, DirectHandle<JSTemporalPlainMonthDay>, JSTemporalPlainMonthDay, Object>(x),
                method_name,
            );
        }
        // d. If x has an [[InitializedTemporalTime]] internal slot, then
        if is_js_temporal_plain_time(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalTime(dateTimeFormat, x).
            return handle_date_time_temporal_time(
                isolate,
                date_time_format,
                cast::<DirectHandle<Object>, DirectHandle<JSTemporalPlainTime>, JSTemporalPlainTime, Object>(x),
                method_name,
            );
        }
        // e. If x has an [[InitializedTemporalDateTime]] internal slot, then
        if is_js_temporal_plain_date_time(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalDateTime(dateTimeFormat, x).
            return handle_date_time_temporal_date_time(
                isolate,
                date_time_format,
                cast::<DirectHandle<Object>, DirectHandle<JSTemporalPlainDateTime>, JSTemporalPlainDateTime, Object>(x),
                method_name,
            );
        }
        // f. If x has an [[InitializedTemporalInstant]] internal slot, then
        if is_js_temporal_instant(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalInstant(dateTimeFormat, x).
            return handle_date_time_temporal_instant(
                isolate,
                date_time_format,
                cast::<DirectHandle<Object>, DirectHandle<JSTemporalInstant>, JSTemporalInstant, Object>(x),
                method_name,
            );
        }
        // h. Throw a TypeError exception.
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidArgumentForTemporal,
                    x,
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
    // 2. Return ? HandleDateTimeOthers(dateTimeFormat, x).
    handle_date_time_others(isolate, date_time_format, x, method_name)
}

pub unsafe fn equivalent_skeleton_char(in_: u16) -> u16 {
    match in_ {
        76 /* 'L' */ => b'M' as u16,
        104 /* 'h' */ => b'j' as u16,
        72 /* 'H' */ => b'j' as u16,
        107 /* 'k' */ => b'j' as u16,
        75 /* 'K' */ => b'j' as u16,
        79 /* 'O' */ => b'z' as u16,
        118 /* 'v' */ => b'z' as u16,
        114 /* 'r' */ => b'y' as u16,
        85 /* 'U' */ => b'y' as u16,
        _ => 0,
    }
}

/// https://tc39.es/proposal-temporal/#sec-adjustdatetimestyleformat
pub unsafe fn adjust_date_time_style_format(
    ret: *mut UnicodeString,
    input: *const UnicodeString,
    allowed_options: *const SetU16,
) {
    rt::object!(allowed = SetU16::construct_copy_2(allowed_options));
    let mut begin = SetU16::begin_const_2(allowed_options);
    let end = SetU16::end_const_2(allowed_options);
    while ne_tree_const_iterator::<u16, __tree_node_2<u16>>(begin, end) {
        let ch = *TreeConstIteratorU16::deref::<u16>(&raw const begin) as i32;
        let mut also = equivalent_skeleton_char(ch as u16);
        if also != 0 {
            SetU16::emplace(allowed, &raw mut also);
        }
        TreeConstIteratorU16::inc(&raw mut begin);
    }
    UnicodeString::construct(ret);
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    while i < UnicodeString::length(input) {
        let ch = UnicodeString::char_at(input, i);
        if SetU16::count_2(allowed, &raw const ch) > 0 {
            UnicodeString::append(ret, ch);
        }
        i += 1;
    }
    core::mem::forget(_result);
}

/// This helper function handles Supported fields and Default fields in Table 16
/// ( #table-temporal-patterns ).  It remove all the fields not stated in keep
/// from input, and add the fields in add_default if a skeleton in the same
/// category is in the input, with considering the equivalent.
/// For example, if input is "yyyyMMhm", keep is {y,M,d} and add_default is
/// {y,M,d}, the output will be "yyyyMMd". For example, if input is
/// "yyyyMMhmOOOO", keep is {h,m,s,z,O,v} and add_default is {h,m,s}, then the
/// output will be "hmOOOOs". The meaning of the skeleton letters is stated in
/// UTS35
/// https://www.unicode.org/reports/tr35/tr35-dates.html#table-date-field-symbol-table
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Inherit {
    All,
    Relevant,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EraOp {
    CopyEra,
    IgnoreEra,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HourCycleOp {
    CopyHourCycle,
    IgnoreHourCycle,
}

pub unsafe fn get_date_time_format(
    ret: *mut UnicodeString,
    options: *const UnicodeString,
    explicit_components_in_options: i32,
    required_options: *const SetU16,
    defaults_options: *const SetU16,
    inherit: Inherit,
    era_op: EraOp,
    hour_cycle_op: HourCycleOp,
    defaults_is_zone_date_time: bool,
) {
    rt::object!(format_options = UnicodeString::construct());
    // 11. If inherit is all, then
    if matches!(inherit, Inherit::All) {
        // a. Let formatOptions be a copy of options.
        assign_unicode_string(format_options, options);
    } else {
        //  a. Let formatOptions be a new Record.
        // b. If required is one of date, year-month, or any, then
        if matches!(era_op, EraOp::CopyEra) {
            //    i. Set formatOptions.[[era]] to options.[[era]].
            let mut i: i32 = 0;
            while i < UnicodeString::length(options) {
                let ch = UnicodeString::char_at(options, i);
                if ch == b'G' as u16 {
                    UnicodeString::append(format_options, ch);
                }
                i += 1;
            }
        }
        // c. If required is time or any, then
        if matches!(hour_cycle_op, HourCycleOp::CopyHourCycle) {
            //    i. Set formatOptions.[[hourCycle]] to options.[[hourCycle]].
            let mut i: i32 = 0;
            while i < UnicodeString::length(options) {
                let ch = UnicodeString::char_at(options, i);
                if ch == b'h' as u16 || ch == b'H' as u16 || ch == b'k' as u16 || ch == b'K' as u16 {
                    UnicodeString::append(format_options, ch);
                }
                i += 1;
            }
        }
    }
    // 13. Let anyPresent be false.
    // 14. For each property name prop of « "weekday", "year", "month", "day",
    // dayPeriod", "hour", "minute", "second", "fractionalSecondDigits" »,
    // do
    //  a. If options.[[<prop>]] is not undefined, set anyPresent to true.
    let any_present =
        BitFieldBool3U32::decode::<{ BitFieldBool3U32::MASK_BOOL }>(explicit_components_in_options as u32)
            || BitFieldBool1U32::decode::<{ BitFieldBool1U32::MASK_BOOL }>(explicit_components_in_options as u32)
            || BitFieldBool2U32::decode::<{ BitFieldBool2U32::MASK_BOOL }>(explicit_components_in_options as u32)
            || BitFieldBool4U32::decode::<{ BitFieldBool4U32::MASK_BOOL }>(explicit_components_in_options as u32)
            || BitFieldBool5U32::decode::<{ BitFieldBool5U32::MASK_BOOL }>(explicit_components_in_options as u32)
            || BitFieldBool6U32::decode::<{ BitFieldBool6U32::MASK_BOOL }>(explicit_components_in_options as u32)
            || BitFieldBool7U32::decode::<{ BitFieldBool7U32::MASK_BOOL }>(explicit_components_in_options as u32)
            || BitFieldBool8U32::decode::<{ BitFieldBool8U32::MASK_BOOL }>(explicit_components_in_options as u32)
            || BitFieldBool10U32::decode::<{ BitFieldBool10U32::MASK_BOOL }>(explicit_components_in_options as u32);
    rt::object!(result = UnicodeString::construct());
    // 15. Let needDefaults be true.
    let mut need_defaults = true;
    rt::object!(to_be_added = SetU16::construct_copy_2(defaults_options));
    // 16. For each property name prop of requiredOptions, do
    //  a. Let value be options.[[<prop>]].
    //  b. If value is not undefined, then
    let mut last_ch: u16 = 0;
    let mut i: i32 = 0;
    while i < UnicodeString::length(options) {
        let ch = UnicodeString::char_at(options, i);
        if ne_tree_const_iterator::<u16, __tree_node_2<u16>>(
            SetU16::find_const_2(required_options, &raw const ch),
            SetU16::end_const_2(required_options),
        ) {
            SetU16::erase_k_2(to_be_added, &raw const ch);
            let also = equivalent_skeleton_char(ch);
            if also != 0 {
                SetU16::erase_k_2(to_be_added, &raw const also);
            }
            //     i. Set formatOptions.[[<prop>]] to value.
            if last_ch != ch {
                let mut found: i32 = -1;
                while {
                    found = UnicodeString::index_of_u16(format_options, ch);
                    found
                } >= 0
                {
                    UnicodeString::remove_with_start(format_options, found, 1);
                }
            }
            UnicodeString::append(format_options, ch);
            //     ii. Set needDefaults to false.
            // The [[era]] option does not suppress defaults.
            if ch != b'G' as u16 {
                need_defaults = false;
            }
        }
        last_ch = ch;
        i += 1;
    }
    // 17. If needDefaults is true, then
    if need_defaults {
        // a. If anyPresent is true and inherit is relevant, return null.
        if any_present && matches!(inherit, Inherit::Relevant) {
            construct_from_str_2(ret, rt::EMPTY.as_ptr());
            return;
        }
        // b. For each property name prop of defaultOptions, do
        // i. Set formatOptions.[[<prop>]] to "numeric".
        let mut it = SetU16::begin_2(to_be_added);
        while ne_tree_const_iterator::<u16, __tree_node_2<u16>>(it, SetU16::end_2(to_be_added)) {
            UnicodeString::append(format_options, *TreeConstIteratorU16::deref::<u16>(&raw const it));
            TreeConstIteratorU16::inc(&raw mut it);
        }
        // c. If defaults is zoned-date-time and formatOptions.[[timeZoneName]] is
        // undefined, then
        if defaults_is_zone_date_time
            && (UnicodeString::index_of_i32(format_options, b'z' as i32) < 0
                && UnicodeString::index_of_i32(format_options, b'O' as i32) < 0
                && UnicodeString::index_of_i32(format_options, b'v' as i32) < 0)
        {
            // i. Set formatOptions.[[timeZoneName]] to "short".
            append_i32(format_options, b'z' as i32);
        }
    }
    construct_move_unicode_string(ret, format_options);
}

pub unsafe fn explicit_components_set(ret: *mut SetU16, components: i32) {
    SetU16::construct(ret);
    let _result = rt::guard(ret);
    if BitFieldBool3U32::decode::<{ BitFieldBool3U32::MASK_BOOL }>(components as u32) {
        SetU16::insert_move_move(ret, &mut (b'E' as u16));
        SetU16::insert_move_move(ret, &mut (b'c' as u16));
    }
    if BitFieldBool0U32::decode::<{ BitFieldBool0U32::MASK_BOOL }>(components as u32) {
        SetU16::insert_move_move(ret, &mut (b'G' as u16));
    }
    if BitFieldBool1U32::decode::<{ BitFieldBool1U32::MASK_BOOL }>(components as u32) {
        SetU16::insert_move_move(ret, &mut (b'y' as u16));
        SetU16::insert_move_move(ret, &mut (b'r' as u16));
        SetU16::insert_move_move(ret, &mut (b'U' as u16));
        SetU16::insert_move_move(ret, &mut (b'G' as u16));
    }
    if BitFieldBool2U32::decode::<{ BitFieldBool2U32::MASK_BOOL }>(components as u32) {
        SetU16::insert_move_move(ret, &mut (b'M' as u16));
        SetU16::insert_move_move(ret, &mut (b'L' as u16));
    }
    if BitFieldBool4U32::decode::<{ BitFieldBool4U32::MASK_BOOL }>(components as u32) {
        SetU16::insert_move_move(ret, &mut (b'd' as u16));
    }
    if BitFieldBool5U32::decode::<{ BitFieldBool5U32::MASK_BOOL }>(components as u32) {
        SetU16::insert_move_move(ret, &mut (b'B' as u16));
        SetU16::insert_move_move(ret, &mut (b'b' as u16));
    }
    if BitFieldBool6U32::decode::<{ BitFieldBool6U32::MASK_BOOL }>(components as u32) {
        SetU16::insert_move_move(ret, &mut (b'H' as u16));
        SetU16::insert_move_move(ret, &mut (b'h' as u16));
        SetU16::insert_move_move(ret, &mut (b'K' as u16));
        SetU16::insert_move_move(ret, &mut (b'k' as u16));
    }
    if BitFieldBool7U32::decode::<{ BitFieldBool7U32::MASK_BOOL }>(components as u32) {
        SetU16::insert_move_move(ret, &mut (b'm' as u16));
    }
    if BitFieldBool8U32::decode::<{ BitFieldBool8U32::MASK_BOOL }>(components as u32) {
        SetU16::insert_move_move(ret, &mut (b's' as u16));
    }
    if BitFieldBool9U32::decode::<{ BitFieldBool9U32::MASK_BOOL }>(components as u32) {
        SetU16::insert_move_move(ret, &mut (b'z' as u16));
        SetU16::insert_move_move(ret, &mut (b'O' as u16));
        SetU16::insert_move_move(ret, &mut (b'v' as u16));
    }
    if BitFieldBool10U32::decode::<{ BitFieldBool10U32::MASK_BOOL }>(components as u32) {
        SetU16::insert_move_move(ret, &mut (b'S' as u16));
    }
    core::mem::forget(_result);
}

pub unsafe fn origional_options(
    ret: *mut UnicodeString,
    best_format: *const UnicodeString,
    explicit_components_in_options: i32,
) {
    rt::object!(SetU16, keep = explicit_components_set(explicit_components_in_options));
    UnicodeString::construct(ret);
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    while i < UnicodeString::length(best_format) {
        let ch = UnicodeString::char_at(best_format, i);
        if ne_tree_const_iterator::<u16, __tree_node_2<u16>>(SetU16::find_2(keep, &raw const ch), SetU16::end_2(keep)) {
            UnicodeString::append(ret, ch);
        }
        i += 1;
    }
    core::mem::forget(_result);
}

/// This function implement the logic in both
/// adjust_date_time_style_format
/// https://tc39.es/proposal-temporal/#sec-adjustdatetimestyleformat
/// and get_date_time_format
/// https://tc39.es/proposal-temporal/#sec-getdatetimeformat
/// and step 45 and 46 of
/// https://tc39.es/proposal-temporal/#sec-createdatetimeformat
pub unsafe fn get_skeleton_for_pattern_kind(
    ret: *mut UnicodeString,
    best_format: *const UnicodeString,
    explicit_components_in_options: i32,
    kind: PatternKind,
    date_style: DateTimeStyle,
    time_style: DateTimeStyle,
    has_to_locale_string_time_zone: bool,
) {
    // [[weekday]] skeleton could be one or more 'E' or 'c'.
    // [[era]] skeleton could be one or more 'G'.
    // [[year]] skeleton could be one or more 'y'.
    // [[month]] skeleton could be one or more 'M' or 'L'.
    // [[day]] skeleton could be one or more 'd'.
    // [[hour]] skeleton could be one or more 'h', 'H', 'k', 'K', or 'j'.
    // [[minute]] skeleton could be one or more 'm'.
    // [[second]] skeleton could be one or more 's'.
    // [[dayPeriod]] skeleton could be one or more 'b', 'B' or 'a'.
    // [[fractionalSecondDigits]] skeleton could be one or more 'S'.
    // [[timeZoneName]] skeleton could be one or more 'z', 'O', or 'v'.

    // 47. Set dateTimeFormat.[[DateTimeFormat]] to bestFormat.
    if matches!(kind, PatternKind::Date) {
        construct_copy_unicode_string(ret, best_format);
        return;
    }
    // 45. If dateStyle is not undefined or timeStyle is not undefined, then
    if !matches!(date_style, DateTimeStyle::Undefined) || !matches!(time_style, DateTimeStyle::Undefined) {
        // f. If dateStyle is not undefined, then
        if !matches!(date_style, DateTimeStyle::Undefined) {
            if matches!(kind, PatternKind::PlainDate) {
                // i. Set dateTimeFormat.[[TemporalPlainDateFormat]] to
                // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
                // [[weekday]], [[era]], [[year]], [[month]], [[day]] »).
                // Allowed options:  [[weekday]], [[era]], [[year]], [[month]],
                // [[day]]
                {
                    let mut t = rt::room!([u16; 9]);
                    rt::temp!(t_2, SetU16);
                    SetU16::construct_with_il(
                        t_2.p(),
                        initializer_list::<u16> {
                            __begin: {
                                t = [
                                    b'E' as u16,
                                    b'c' as u16,
                                    b'G' as u16,
                                    b'y' as u16,
                                    b'r' as u16,
                                    b'U' as u16,
                                    b'M' as u16,
                                    b'L' as u16,
                                    b'd' as u16,
                                ];
                                &raw const t
                            } as *const u16,
                            __size: 9,
                        },
                        rt::zeroed!(less<u16>),
                    );
                    adjust_date_time_style_format(ret, best_format, t_2.live());
                }
                return;
            }
            // ii. Set dateTimeFormat.[[TemporalPlainYearMonthFormat]] to
            // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
            // [[era]], [[year]], [[month]] »).
            if matches!(kind, PatternKind::PlainYearMonth) {
                // ii. Set dateTimeFormat.[[TemporalPlainYearMonthFormat]] to
                // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
                // [[era]], [[year]], [[month]] »).
                // Allowed options: [[year]], [[month]]
                {
                    let mut t = rt::room!([u16; 6]);
                    rt::temp!(t_2, SetU16);
                    SetU16::construct_with_il(
                        t_2.p(),
                        initializer_list::<u16> {
                            __begin: {
                                t = [b'G' as u16, b'y' as u16, b'r' as u16, b'U' as u16, b'M' as u16, b'L' as u16];
                                &raw const t
                            } as *const u16,
                            __size: 6,
                        },
                        rt::zeroed!(less<u16>),
                    );
                    adjust_date_time_style_format(ret, best_format, t_2.live());
                }
                return;
            }
            if matches!(kind, PatternKind::PlainMonthDay) {
                // iii. Set dateTimeFormat.[[TemporalPlainMonthDayFormat]] to
                // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
                // [[month]], [[day]] »).
                // Allowed options: [[month]] [[day]]
                {
                    let mut t = rt::room!([u16; 3]);
                    rt::temp!(t_2, SetU16);
                    SetU16::construct_with_il(
                        t_2.p(),
                        initializer_list::<u16> {
                            __begin: {
                                t = [b'M' as u16, b'L' as u16, b'd' as u16];
                                &raw const t
                            } as *const u16,
                            __size: 3,
                        },
                        rt::zeroed!(less<u16>),
                    );
                    adjust_date_time_style_format(ret, best_format, t_2.live());
                }
                return;
            }
        }
        // h. If timeStyle is not undefined, then
        if !matches!(time_style, DateTimeStyle::Undefined) {
            if matches!(kind, PatternKind::PlainTime) {
                // i. Set dateTimeFormat.[[TemporalPlainTimeFormat]] to
                // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
                // [[dayPeriod]], [[hour]], [[minute]], [[second]],
                // [[fractionalSecondDigits]] »).
                // Allowed options:
                // [[hour]], [[minute]], [[second]], [[dayPeriod]],
                // [[fractionalSecondDigits]]
                {
                    let mut t = rt::room!([u16; 11]);
                    rt::temp!(t_2, SetU16);
                    SetU16::construct_with_il(
                        t_2.p(),
                        initializer_list::<u16> {
                            __begin: {
                                t = [
                                    b'h' as u16,
                                    b'H' as u16,
                                    b'k' as u16,
                                    b'K' as u16,
                                    b'j' as u16,
                                    b'm' as u16,
                                    b's' as u16,
                                    b'B' as u16,
                                    b'b' as u16,
                                    b'a' as u16,
                                    b'S' as u16,
                                ];
                                &raw const t
                            } as *const u16,
                            __size: 11,
                        },
                        rt::zeroed!(less<u16>),
                    );
                    adjust_date_time_style_format(ret, best_format, t_2.live());
                }
                return;
            }
        }
        match kind {
            PatternKind::PlainDateTime => {
                // j. Set dateTimeFormat.[[TemporalPlainDateTimeFormat]] to
                // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
                // [[weekday]], [[era]], [[year]], [[month]], [[day]], [[dayPeriod]],
                // [[hour]], [[minute]], [[second]], [[fractionalSecondDigits]] »).
                // Allowed options:
                // [[weekday]], [[era]], [[year]], [[month]],
                // [[day]], [[hour]], [[minute]], [[second]], [[dayPeriod]],
                // [[fractionalSecondDigits]]
                {
                    let mut t = rt::room!([u16; 20]);
                    rt::temp!(t_2, SetU16);
                    SetU16::construct_with_il(
                        t_2.p(),
                        initializer_list::<u16> {
                            __begin: {
                                t = [
                                    b'E' as u16,
                                    b'c' as u16,
                                    b'G' as u16,
                                    b'y' as u16,
                                    b'r' as u16,
                                    b'U' as u16,
                                    b'M' as u16,
                                    b'L' as u16,
                                    b'd' as u16,
                                    b'h' as u16,
                                    b'H' as u16,
                                    b'k' as u16,
                                    b'K' as u16,
                                    b'j' as u16,
                                    b'm' as u16,
                                    b's' as u16,
                                    b'B' as u16,
                                    b'b' as u16,
                                    b'a' as u16,
                                    b'S' as u16,
                                ];
                                &raw const t
                            } as *const u16,
                            __size: 20,
                        },
                        rt::zeroed!(less<u16>),
                    );
                    adjust_date_time_style_format(ret, best_format, t_2.live());
                }
            }
            PatternKind::Instant => {
                // k. Set dateTimeFormat.[[TemporalInstantFormat]] to bestFormat.
                construct_copy_unicode_string(ret, best_format);
            }
            _ => {
                fatal!(c"unreachable");
            }
        }
    } else {
        rt::object!(UnicodeString, options = origional_options(best_format, explicit_components_in_options));
        // 5. Else,
        //    a. Assert: required is any.
        //    b. Let requiredOptions be « "weekday", "year", "month", "day",
        //    "dayPeriod", "hour", "minute", "second", "fractionalSecondDigits" ».
        // 10. Else,
        //     a. Assert: defaults is zoned-date-time or all.
        //     b. Let defaultOptions be « "year", "month", "day", "hour", "minute",
        //     "second" ».
        match kind {
            PatternKind::PlainDate => {
                // 1. If required is date, then
                // a. Let requiredOptions be « "weekday", "year", "month", "day" ».
                // const std::set<char16_t> kRequireddate({{'E', 'c', 'G', 'y', 'M',
                // 'L', 'd'}});
                // 6. If defaults is date, then
                //   a. Let defaultOptions be « "year", "month", "day" ».
                // j. Set dateTimeFormat.[[TemporalPlainDateFormat]] to
                // get_date_time_format(formats, formatMatcher, formatOptions, date, date,
                // relevant).
                {
                    rt::temp!(t, SetU16);
                    rt::temp!(t_2, SetU16);
                    SetU16::construct_with_il(t.p(), *REQUIRED_DATE.p(), rt::zeroed!(less<u16>));
                    get_date_time_format(
                        ret,
                        options,
                        explicit_components_in_options,
                        t.live(),
                        {
                            SetU16::construct_with_il(t_2.p(), *DEFAULTS_DATE.p(), rt::zeroed!(less<u16>));
                            t_2.live()
                        },
                        Inherit::Relevant,
                        EraOp::CopyEra,
                        HourCycleOp::IgnoreHourCycle,
                        false,
                    );
                }
            }
            PatternKind::PlainYearMonth => {
                // 3. Else if required is year-month, then
                //    a. Let requiredOptions be « "year", "month" ».
                // 8. Else if defaults is year-month, then
                //    a. Let defaultOptions be « "year", "month" ».
                // k. Set dateTimeFormat.[[TemporalPlainYearMonthFormat]] to
                // get_date_time_format(formats, formatMatcher, formatOptions, year-month,
                // year-month, relevant).
                {
                    rt::temp!(t, SetU16);
                    rt::temp!(t_2, SetU16);
                    SetU16::construct_with_il(t.p(), *REQUIRED_YEAR_MONTH.p(), rt::zeroed!(less<u16>));
                    get_date_time_format(
                        ret,
                        options,
                        explicit_components_in_options,
                        t.live(),
                        {
                            SetU16::construct_with_il(t_2.p(), *DEFAULTS_YEAR_MONTH.p(), rt::zeroed!(less<u16>));
                            t_2.live()
                        },
                        Inherit::Relevant,
                        EraOp::CopyEra,
                        HourCycleOp::IgnoreHourCycle,
                        false,
                    );
                }
            }
            PatternKind::PlainMonthDay => {
                // 4. Else if required is month-day, then
                //    a. Let requiredOptions be « "month", "day" ».
                // 9. Else if defaults is month-day, then
                //    a. Let defaultOptions be « "month", "day" ».
                // l. Set dateTimeFormat.[[TemporalPlainMonthDayFormat]] to
                // get_date_time_format(formats, formatMatcher, formatOptions, month-day,
                // month-day, relevant).
                {
                    rt::temp!(t, SetU16);
                    rt::temp!(t_2, SetU16);
                    SetU16::construct_with_il(t.p(), *REQUIRED_MONTH_DAY.p(), rt::zeroed!(less<u16>));
                    get_date_time_format(
                        ret,
                        options,
                        explicit_components_in_options,
                        t.live(),
                        {
                            SetU16::construct_with_il(t_2.p(), *DEFAULTS_MONTH_DAY.p(), rt::zeroed!(less<u16>));
                            t_2.live()
                        },
                        Inherit::Relevant,
                        EraOp::IgnoreEra,
                        HourCycleOp::IgnoreHourCycle,
                        false,
                    );
                }
            }
            PatternKind::PlainTime => {
                // 2. Else if required is time, then
                // a. Let requiredOptions be « "dayPeriod", "hour", "minute", "second",
                // "fractionalSecondDigits" ».
                // 7. Else if defaults is time, then
                //    a. Let defaultOptions be « "hour", "minute", "second" ».
                // m. Set dateTimeFormat.[[TemporalPlainTimeFormat]] to
                // get_date_time_format(formats, formatMatcher, formatOptions, time, time,
                // relevant).
                {
                    rt::temp!(t, SetU16);
                    rt::temp!(t_2, SetU16);
                    SetU16::construct_with_il(t.p(), *REQUIRED_TIME.p(), rt::zeroed!(less<u16>));
                    get_date_time_format(
                        ret,
                        options,
                        explicit_components_in_options,
                        t.live(),
                        {
                            SetU16::construct_with_il(t_2.p(), *DEFAULTS_TIME.p(), rt::zeroed!(less<u16>));
                            t_2.live()
                        },
                        Inherit::Relevant,
                        EraOp::IgnoreEra,
                        HourCycleOp::CopyHourCycle,
                        false,
                    );
                }
            }
            PatternKind::PlainDateTime => {
                // n. Set dateTimeFormat.[[TemporalPlainDateTimeFormat]] to
                // get_date_time_format(formats, formatMatcher, formatOptions, any, all,
                // relevant).
                {
                    rt::temp!(t, SetU16);
                    rt::temp!(t_2, SetU16);
                    SetU16::construct_with_il(t.p(), *REQUIRED_ANY.p(), rt::zeroed!(less<u16>));
                    get_date_time_format(
                        ret,
                        options,
                        explicit_components_in_options,
                        t.live(),
                        {
                            SetU16::construct_with_il(t_2.p(), *DEFAULTS_ALL.p(), rt::zeroed!(less<u16>));
                            t_2.live()
                        },
                        Inherit::Relevant,
                        EraOp::CopyEra,
                        HourCycleOp::CopyHourCycle,
                        false,
                    );
                }
            }
            PatternKind::Instant => {
                //  o. If toLocaleStringTimeZone is present, then
                if has_to_locale_string_time_zone {
                    // i. Set dateTimeFormat.[[TemporalInstantFormat]] to
                    // get_date_time_format(formats, formatMatcher, formatOptions, any,
                    // zoned-date-time, all).
                    {
                        rt::temp!(t, SetU16);
                        rt::temp!(t_2, SetU16);
                        SetU16::construct_with_il(t.p(), *REQUIRED_ANY.p(), rt::zeroed!(less<u16>));
                        get_date_time_format(
                            ret,
                            options,
                            explicit_components_in_options,
                            t.live(),
                            {
                                SetU16::construct_with_il(t_2.p(), *DEFAULTS_ALL.p(), rt::zeroed!(less<u16>));
                                t_2.live()
                            },
                            Inherit::All,
                            EraOp::CopyEra,
                            HourCycleOp::CopyHourCycle,
                            true,
                        );
                    }
                } else {
                    // i. Set dateTimeFormat.[[TemporalInstantFormat]] to
                    // get_date_time_format(formats, formatMatcher, formatOptions, any, all,
                    // all).
                    {
                        rt::temp!(t, SetU16);
                        rt::temp!(t_2, SetU16);
                        SetU16::construct_with_il(t.p(), *REQUIRED_ANY.p(), rt::zeroed!(less<u16>));
                        get_date_time_format(
                            ret,
                            options,
                            explicit_components_in_options,
                            t.live(),
                            {
                                SetU16::construct_with_il(t_2.p(), *DEFAULTS_ALL.p(), rt::zeroed!(less<u16>));
                                t_2.live()
                            },
                            Inherit::All,
                            EraOp::CopyEra,
                            HourCycleOp::CopyHourCycle,
                            false,
                        );
                    }
                }
            }
            _ => {
                fatal!(c"unreachable");
            }
        }
    }
}

/// 5. Else,
///    a. Assert: required is any.
///    b. Let requiredOptions be « "weekday", "year", "month", "day",
///    "dayPeriod", "hour", "minute", "second", "fractionalSecondDigits" ».
pub static REQUIRED_ANY: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> { __begin: REQUIRED_ANY_VALUE.p() as *const u16, __size: 20 });

pub static REQUIRED_ANY_VALUE: rt::Const<[u16; 20]> = rt::Const::new(rt::utf16("EcGyrUMLdhHkKjmsBbaS"));

/// 10. Else,
///     a. Assert: defaults is zoned-date-time or all.
///     b. Let defaultOptions be « "year", "month", "day", "hour", "minute",
///     "second" ».
pub static DEFAULTS_ALL: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> { __begin: DEFAULTS_ALL_VALUE.p() as *const u16, __size: 6 });

pub static DEFAULTS_ALL_VALUE: rt::Const<[u16; 6]> = rt::Const::new(rt::utf16("yMdjms"));

/// 1. If required is date, then
/// a. Let requiredOptions be « "weekday", "year", "month", "day" ».
/// const std::set<char16_t> kRequireddate({{'E', 'c', 'G', 'y', 'M',
/// 'L', 'd'}});
pub static REQUIRED_DATE: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> { __begin: REQUIRED_DATE_VALUE.p() as *const u16, __size: 9 });

pub static REQUIRED_DATE_VALUE: rt::Const<[u16; 9]> = rt::Const::new(rt::utf16("EcGyrUMLd"));

/// 6. If defaults is date, then
///   a. Let defaultOptions be « "year", "month", "day" ».
pub static DEFAULTS_DATE: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> { __begin: DEFAULTS_DATE_VALUE.p() as *const u16, __size: 3 });

pub static DEFAULTS_DATE_VALUE: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("yMd"));

/// 3. Else if required is year-month, then
///    a. Let requiredOptions be « "year", "month" ».
pub static REQUIRED_YEAR_MONTH: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> { __begin: REQUIRED_YEAR_MONTH_VALUE.p() as *const u16, __size: 6 });

pub static REQUIRED_YEAR_MONTH_VALUE: rt::Const<[u16; 6]> = rt::Const::new(rt::utf16("GyrUML"));

/// 8. Else if defaults is year-month, then
///    a. Let defaultOptions be « "year", "month" ».
pub static DEFAULTS_YEAR_MONTH: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> { __begin: DEFAULTS_YEAR_MONTH_VALUE.p() as *const u16, __size: 2 });

pub static DEFAULTS_YEAR_MONTH_VALUE: rt::Const<[u16; 2]> = rt::Const::new(rt::utf16("yM"));

/// 4. Else if required is month-day, then
///    a. Let requiredOptions be « "month", "day" ».
pub static REQUIRED_MONTH_DAY: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> { __begin: REQUIRED_MONTH_DAY_VALUE.p() as *const u16, __size: 3 });

pub static REQUIRED_MONTH_DAY_VALUE: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("MLd"));

/// 9. Else if defaults is month-day, then
///    a. Let defaultOptions be « "month", "day" ».
pub static DEFAULTS_MONTH_DAY: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> { __begin: DEFAULTS_MONTH_DAY_VALUE.p() as *const u16, __size: 2 });

pub static DEFAULTS_MONTH_DAY_VALUE: rt::Const<[u16; 2]> = rt::Const::new(rt::utf16("Md"));

/// 2. Else if required is time, then
/// a. Let requiredOptions be « "dayPeriod", "hour", "minute", "second",
/// "fractionalSecondDigits" ».
pub static REQUIRED_TIME: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> { __begin: REQUIRED_TIME_VALUE.p() as *const u16, __size: 11 });

pub static REQUIRED_TIME_VALUE: rt::Const<[u16; 11]> = rt::Const::new(rt::utf16("hHkKjmsBbaS"));

/// 7. Else if defaults is time, then
///    a. Let defaultOptions be « "hour", "minute", "second" ».
pub static DEFAULTS_TIME: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> { __begin: DEFAULTS_TIME_VALUE.p() as *const u16, __size: 3 });

pub static DEFAULTS_TIME_VALUE: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("jms"));

pub unsafe fn skeleton_from_date_format(ret: *mut UnicodeString, icu_date_format: *const SimpleDateFormat) {
    rt::object!(pattern = UnicodeString::construct());
    assign_unicode_string(
        pattern,
        ((**(icu_date_format as *const *const SimpleDateFormatVtable)).to_pattern)(icu_date_format, pattern),
    );
    let mut status = U_ZERO_ERROR;
    static_get_skeleton(ret, pattern, &raw mut status);
    let _skeleton = rt::guard(ret);
    core::mem::forget(_skeleton);
}

pub unsafe fn get_simple_date_time_for_temporal(
    date_format: *const SimpleDateFormat,
    explicit_components_in_options: i32,
    kind: PatternKind,
    date_style: DateTimeStyle,
    time_style: DateTimeStyle,
    has_to_locale_string_time_zone: bool,
) -> UniquePtrSimpleDateFormat {
    rt::object!(UnicodeString, original_skeleton = skeleton_from_date_format(date_format));
    rt::object!(
        UnicodeString,
        skeleton = get_skeleton_for_pattern_kind(
            original_skeleton,
            explicit_components_in_options,
            kind,
            date_style,
            time_style,
            has_to_locale_string_time_zone
        )
    );
    if UnicodeString::length(skeleton) == 0 {
        return UniquePtrSimpleDateFormat::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if UnicodeString::eq_unicode_string(skeleton, original_skeleton) {
        return UniquePtrSimpleDateFormat::with_p(((**(date_format as *const *const SimpleDateFormatVtable)).clone)(
            date_format,
        ));
    }
    let mut status = U_ZERO_ERROR;
    let mut result = UniquePtrSimpleDateFormat::with_p(create_instance_for_skeleton(
        skeleton,
        get_smp_fmt_locale(date_format),
        &raw mut status,
    ) as *mut SimpleDateFormat);
    let _result = rt::guard(&raw mut result);
    let object = result.arrow() as *mut DateFormat;
    ((**(object as *const *const DateFormatVtable)).set_time_zone)(
        object,
        ((**(date_format as *const *const DateFormatVtable)).get_time_zone)(date_format as *const DateFormat),
    );
    core::mem::forget(_result);
    result
}

pub unsafe fn replace_unicode_spaces(ret: *mut UnicodeString, string: *mut UnicodeString) {
    // Revert ICU 72 change that introduced U+202F instead of U+0020
    // to separate time from AM/PM. See https://crbug.com/1414292.
    //
    // Revert ICU 78 change that inroduced U+2009 instead of U+0020
    // to separate date and time in "zh" locales.
    {
        rt::temp!(t, UnicodeString);
        rt::temp!(t_2, UnicodeString);
        rt::temp!(t_3, UnicodeString);
        rt::temp!(t_4, UnicodeString);
        construct_from_i32(t.p(), 0x202f);
        construct_copy_unicode_string(
            ret,
            UnicodeString::find_and_replace(
                UnicodeString::find_and_replace(string, t.live(), {
                    construct_from_i32(t_2.p(), 0x20);
                    t_2.live()
                }),
                {
                    construct_from_i32(t_3.p(), 0x2009);
                    t_3.live()
                },
                {
                    construct_from_i32(t_4.p(), 0x20);
                    t_4.live()
                },
            ),
        );
    }
}

pub unsafe fn call_icu_format(
    ret: *mut optional_2<UnicodeString, OptionalMoveBaseUnicodeString>,
    date_format: *const SimpleDateFormat,
    explicit_components_in_options: i32,
    kind: PatternKind,
    date_style: DateTimeStyle,
    time_style: DateTimeStyle,
    has_to_locale_string_time_zone: bool,
    is_plain: bool,
    time_in_milliseconds: f64,
    fp_iter: *mut FieldPositionIterator,
    status: *mut UErrorCode,
) {
    if u_failure(*status) != 0 {
        *ret = optional_2::<UnicodeString, OptionalMoveBaseUnicodeString>::from_nullopt_t(NULLOPT);
        return;
    }
    rt::object!(result = UnicodeString::construct());
    // Use the date_format directly for Date value.
    if matches!(kind, PatternKind::Date) {
        format_with_pos_iter(date_format as *const DateFormat, time_in_milliseconds, result, fp_iter, status);
        if u_failure(*status) != 0 {
            *ret = optional_2::<UnicodeString, OptionalMoveBaseUnicodeString>::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, UnicodeString);
            replace_unicode_spaces(t.p(), result);
            assign_move_unicode_string(result, t.live());
        }
        optional_2::<UnicodeString, OptionalMoveBaseUnicodeString>::construct_from_v_unicode_string(ret, result);
        return;
    }
    // For other Temporal objects, lazy generate a SimpleDateFormat for the kind.
    rt::scoped!(
        UniquePtrSimpleDateFormat,
        pattern = get_simple_date_time_for_temporal(
            date_format,
            explicit_components_in_options,
            kind,
            date_style,
            time_style,
            has_to_locale_string_time_zone
        )
    );
    if eq_unique_ptr::<SimpleDateFormat, default_delete<SimpleDateFormat>>(pattern, std::ptr::null_mut::<rt::c_void>())
    {
        *ret = optional_2::<UnicodeString, OptionalMoveBaseUnicodeString>::from_nullopt_t(NULLOPT);
        return;
    }
    let object = ((**(date_format as *const *const DateFormatVtable)).get_calendar)(date_format as *const DateFormat);
    rt::scoped!(
        UniquePtrCalendar,
        datetime = UniquePtrCalendar::with_p(((**(object as *const *const CalendarVtable)).clone)(object))
    );
    calendar::Calendar::set_time(datetime.arrow(), time_in_milliseconds, status);
    if is_plain {
        // 12. If isPlain is true, let timeZone be "+00:00"; else let timeZone be
        // dateTimeFormat.[[TimeZone]].

        set_time_zone(datetime.arrow(), get_gmt());
    }
    let object_2 = pattern.arrow() as *const SimpleDateFormat;
    ((**(object_2 as *const *const SimpleDateFormatVtable)).format_4)(
        object_2,
        datetime.deref(),
        result,
        fp_iter,
        status,
    );
    if u_failure(*status) != 0 {
        *ret = optional_2::<UnicodeString, OptionalMoveBaseUnicodeString>::from_nullopt_t(NULLOPT);
        return;
    }
    {
        rt::temp!(t, UnicodeString);
        replace_unicode_spaces(t.p(), result);
        assign_move_unicode_string(result, t.live());
    }
    optional_2::<UnicodeString, OptionalMoveBaseUnicodeString>::construct_from_v_unicode_string(ret, result);
}

/// https://tc39.es/ecma402/#sec-formatdatetime
/// format_date_time( dateTimeFormat, x )
pub unsafe fn format_date_time(
    isolate: *mut Isolate,
    date_format: *const SimpleDateFormat,
    mut x: f64,
) -> MaybeDirectHandle<String> {
    if !DateCache::try_time_clip(&raw mut x) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidTimeValue)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::object!(result = UnicodeString::construct());
    format(date_format as *const DateFormat, x, result);
    if strcmp((*V8_FLAGS.p()).icu_datetime_compat_lang.to_str(), c"*".as_ptr()) == 0
        || strcmp((*V8_FLAGS.p()).icu_datetime_compat_lang.to_str(), get_language(get_smp_fmt_locale(date_format))) == 0
    {
        // Revert ICU 72 change that introduced U+202F instead of U+0020
        // to separate time from AM/PM. See https://crbug.com/1414292.
        {
            rt::temp!(t, UnicodeString);
            replace_unicode_spaces(t.p(), result);
            assign_move_unicode_string(result, t.live());
        }
    }
    MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result))
}

pub unsafe fn format_milliseconds_by_kind_to_string(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    value: DirectHandle<Object>,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
) -> MaybeDirectHandle<String> {
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
            JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
        )
    );
    let mut status = U_ZERO_ERROR;
    rt::object!(optional_2<UnicodeString, OptionalMoveBaseUnicodeString>, result = call_icu_format(ManagedPtr::<SimpleDateFormat>::deref(&raw mut icu_date_format), JSDateTimeFormat::explicit_components_in_options(date_time_format.arrow().arrow().arrow()), kind, JSDateTimeFormat::date_style(date_time_format.arrow().arrow().arrow()), JSDateTimeFormat::time_style(date_time_format.arrow().arrow().arrow()), JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.arrow().arrow().arrow()), is_plain, x, std::ptr::null_mut::<FieldPositionIterator>(), &raw mut status));
    if u_failure(status) != 0
        || !OptionalStorageBaseUnicodeString::has_value_2(result as *const OptionalStorageBaseUnicodeString)
    {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidArgumentForTemporal,
                    value,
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
    rt::object!(
        UnicodeString,
        result_unwrapped = construct_move_unicode_string(
            optional_2::<UnicodeString, OptionalMoveBaseUnicodeString>::value_mut_unicode_string(result)
        )
    );
    MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result_unwrapped))
}

pub unsafe fn format_date_time_with_temporal_support(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    x: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<String> {
    let mut record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::to_ptr_2(
        &handle_date_time_value(isolate, date_time_format, x, method_name),
        &raw mut record,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    format_milliseconds_by_kind_to_string(
        isolate,
        date_time_format,
        x,
        record.kind,
        record.is_plain,
        record.epoch_milliseconds,
    )
}

impl JSDateTimeFormat {
    /// https://tc39.es/ecma402/#sec-datetime-format-functions
    /// DateTime Format Functions
    pub unsafe fn date_time_format(
        isolate: *mut Isolate,
        date_time_format: DirectHandle<Self>,
        mut date: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String> {
        // 2. Assert: Type(dtf) is Object and dtf has an [[InitializedDateTimeFormat]]
        // internal slot.
        if (*V8_FLAGS.p()).harmony_temporal.to_bool() {
            return format_date_time_with_temporal_support(isolate, date_time_format, date, method_name);
        }
        // 3. If date is not provided or is undefined, then
        let x: f64 = if is_undefined_object(date.deref_object()) {
            // 3.a Let x be Call(%Date_now%, undefined).
            JSDate::current_time_value(isolate) as f64
        } else {
            // 4. Else,
            //    a. Let x be ? ToNumber(date).
            if !Object::to_number_object_direct_handle(isolate, date).to_object(&raw mut date) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            Object::number_value_object(date.deref_object())
        };
        // 5. Return FormatDateTime(dtf, x).
        rt::scoped!(
            ManagedPtr<SimpleDateFormat>,
            format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
                Self::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
            )
        );
        format_date_time(isolate, ManagedPtr::<SimpleDateFormat>::deref(&raw mut format), x)
    }
}

pub unsafe fn convert_to_cache_type(type_: DefaultsOption) -> ICUObjectCacheType {
    match type_ {
        DefaultsOption::Date => ICUObjectCacheType::DefaultSimpleDateFormatForDate,
        DefaultsOption::Time => ICUObjectCacheType::DefaultSimpleDateFormatForTime,
        DefaultsOption::All => ICUObjectCacheType::DefaultSimpleDateFormat,
    }
}

impl JSDateTimeFormat {
    pub unsafe fn to_locale_date_time(
        isolate: *mut Isolate,
        date: DirectHandle<Object>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
        required: RequiredOption,
        defaults: DefaultsOption,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String> {
        let cache_type = convert_to_cache_type(defaults);
        let factory = Isolate::factory(isolate);
        // 1. Let x be ? thisTimeValue(this value);
        if !is_js_date(date.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_internalized_string(
                        Isolate::factory(isolate),
                        MessageTemplate::MethodInvokedOnWrongType,
                        FactoryBase::<Factory>::date_string::<Isolate>(factory as *mut FactoryBase<Factory>),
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
        let x = JSDate::value(
            cast::<DirectHandle<Object>, DirectHandle<JSDate>, JSDate, Object>(date).arrow().arrow().arrow(),
        );
        // 2. If x is NaN, return "Invalid Date"
        if isnan_f64(x) {
            return MaybeDirectHandle::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::invalid_date_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            );
        }
        // We only cache the instance when locales is a string/undefined and
        // options is undefined, as that is the only case when the specified
        // side-effects of examining those arguments are unobservable.
        let can_cache = (is_string(locales.deref_object()) || is_undefined_object(locales.deref_object()))
            && is_undefined_object(options.deref_object());
        if can_cache {
            // Both locales and options are undefined, check the cache.
            rt::scoped!(
                shared_ptr<SimpleDateFormat>,
                cached_icu_simple_date_format = static_pointer_cast_u_memory::<SimpleDateFormat>(
                    &mut rt::scoped(Isolate::get_cached_icu_object(isolate, cache_type, locales)).0
                )
            );
            if !eq_x::<SimpleDateFormat>(cached_icu_simple_date_format, std::ptr::null_mut::<rt::c_void>()) {
                return format_date_time(isolate, cached_icu_simple_date_format.deref(), x);
            }
        }
        // 4. Let dateFormat be ? Construct(%DateTimeFormat%, « locales, options »).
        let constructor = DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::intl_date_time_format_function(
                    Context::native_context(Isolate::context(isolate).arrow()).arrow() as *const Context,
                ),
            ),
            isolate,
        );
        let mut map = DirectHandle::<Map>::new();
        if !JSFunction::get_derived_map(
            isolate,
            constructor,
            DirectHandle::<JSReceiver>::from_direct_handle_js_function(constructor),
        )
        .to_direct_handle(&raw mut map)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut date_time_format = DirectHandle::<Self>::new();
        assign_return_on_exception_4!(
            &raw mut date_time_format,
            Self::create_date_time_format(
                isolate,
                map,
                locales,
                options,
                required,
                defaults,
                MaybeDirectHandle::<String>::new(),
                method_name
            )
        );
        rt::scoped!(
            ManagedPtr<SimpleDateFormat>,
            format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
                Self::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
            )
        );
        if can_cache {
            Isolate::set_icu_object_in_cache(
                isolate,
                cache_type,
                locales,
                <shared_ptr<UMemory>>::from_shared_ptr_move_2::<SimpleDateFormat>(
                    &mut rt::scoped(ManagedPtr::<SimpleDateFormat>::as_shared_ptr(&raw mut format)).0,
                ),
            );
        }
        // 5. Return FormatDateTime(dateFormat, x).
        format_date_time(isolate, ManagedPtr::<SimpleDateFormat>::deref(&raw mut format), x)
    }

    /// Function to support Temporal
    pub unsafe fn temporal_to_locale_string(
        isolate: *mut Isolate,
        x: DirectHandle<JSReceiver>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
        required: RequiredOption,
        defaults: DefaultsOption,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String> {
        // For Instant and PlainDateTime:
        // 3. Let dateFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%, locales,
        // options, ANY, ALL).

        // For PlainDate, PlainMonthDay, and PlainYearMonth:
        // 3. Let dateFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%, locales,
        // options, DATE, DATE).

        // For PlainTime:
        // 3. Let dateFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%, locales,
        // options, TIME, TIME).
        let constructor = DirectHandle::<JSFunction>::with_object(
            Context::intl_date_time_format_function(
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
        let mut date_time_format = DirectHandle::<Self>::new();
        assign_return_on_exception_4!(
            &raw mut date_time_format,
            Self::create_date_time_format(
                isolate,
                map,
                locales,
                options,
                required,
                defaults,
                MaybeDirectHandle::<String>::new(),
                method_name
            )
        );
        // 5. Return FormatDateTime(dateFormat, x).
        format_date_time_with_temporal_support(
            isolate,
            date_time_format,
            DirectHandle::<Object>::from_direct_handle_js_receiver(x),
            method_name,
        )
    }

    pub unsafe fn temporal_zoned_date_time_to_locale_string(
        isolate: *mut Isolate,
        x: DirectHandle<JSReceiver>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String> {
        let zdt = cast::<
            DirectHandle<JSReceiver>,
            DirectHandle<JSTemporalZonedDateTime>,
            JSTemporalZonedDateTime,
            JSReceiver,
        >(x);
        // 3. Let dateTimeFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%,
        // locales, options, ANY, ALL, zonedDateTime.[[TimeZone]]).
        let constructor = DirectHandle::<JSFunction>::with_object(
            Context::intl_date_time_format_function(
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
        let mut time_zone = DirectHandle::<String>::new();
        assign_return_on_exception_4!(&raw mut time_zone, JSTemporalZonedDateTime::time_zone_id(isolate, zdt));
        let mut date_time_format = DirectHandle::<Self>::new();
        assign_return_on_exception_4!(
            &raw mut date_time_format,
            Self::create_date_time_format(
                isolate,
                map,
                locales,
                options,
                RequiredOption::Any,
                DefaultsOption::All,
                MaybeDirectHandle::<String>::from_direct_handle(time_zone),
                method_name
            )
        );
        // 4. If zonedDateTime.[[Calendar]] is not "iso8601" and
        // calendar_equals(zonedDateTime.[[Calendar]], dateTimeFormat.[[Calendar]]) is
        // false, then
        let calendar_kind = crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar::kind(ZonedDateTime::calendar(CppGCManagedPtr::<ZonedDateTime>::arrow(&mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(zdt.arrow().arrow().arrow())).0)));
        if calendar_kind.to_any_calendar_kind_value() != AnyCalendarKind::ISO {
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let equals = calendar_equals(
                calendar_kind,
                Managed::<SimpleDateFormat>::raw::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
                    Self::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow(),
                    no_gc,
                ),
            );
            if !equals {
                // a. Throw a RangeError exception.
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::MismatchedCalendars)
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
        // 5. Let instant be
        // ! CreateTemporalInstant(zonedDateTime.[[epoch_nanoseconds]]).
        let mut instant = DirectHandle::<JSTemporalInstant>::new();
        assign_return_on_exception_4!(&raw mut instant, JSTemporalZonedDateTime::to_instant(isolate, zdt));
        // 6. Return ? FormatDateTime(dateTimeFormat, instant).
        format_date_time_with_temporal_support(
            isolate,
            date_time_format,
            DirectHandle::<Object>::from_direct_handle_js_temporal_instant(instant),
            method_name,
        )
    }

    /// https://tc39.es/ecma402/#sec-unwrapdatetimeformat
    pub unsafe fn unwrap_date_time_format(
        isolate: *mut Isolate,
        format_holder: Handle<JSReceiver>,
    ) -> MaybeDirectHandle<Self> {
        let native_context = DirectHandle::<Context>::with_object(
            <Tagged<Context>>::from_tagged::<NativeContext>(Context::native_context(Isolate::context(isolate).arrow())),
            isolate,
        );
        let constructor = DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::intl_date_time_format_function(native_context.arrow().arrow().arrow()),
            ),
            isolate,
        );
        let mut dtf = DirectHandle::<Object>::new();
        if !Intl::legacy_unwrap_receiver(
            isolate,
            DirectHandle::<JSReceiver>::from_handle(format_holder),
            constructor,
            is_js_date_time_format_heap_object(format_holder.deref().base),
        )
        .to(&raw mut dtf)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 2. If Type(dtf) is not Object or dtf does not have an
        //    [[InitializedDateTimeFormat]] internal slot, then
        if !is_js_date_time_format(dtf.deref_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_and_args_js_receiver(
                        Isolate::factory(isolate),
                        MessageTemplate::IncompatibleMethodReceiver,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"UnwrapDateTimeFormat".as_ptr(),
                            AllocationType::Young,
                        ),
                        format_holder,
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
        // 3. Return dtf.
        MaybeDirectHandle::from_direct_handle(cast::<DirectHandle<Object>, DirectHandle<Self>, Self, Object>(dtf))
    }
}

/// Convert the input in the form of
/// [+-\u2212]hh:?mm  to the ID acceptable for SimpleTimeZone
/// GMT[+-]hh or GMT[+-]hh:mm or empty
pub unsafe fn get_offset_time_zone(
    ret: *mut OptionalStringBasicString,
    isolate: *mut Isolate,
    mut time_zone: DirectHandle<String>,
) {
    time_zone = String::flatten_isolate_string_direct_handle(isolate, time_zone, AllocationType::Young);
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let mut flat = rt::room!(FlatContent);
    String::get_flat_content(&raw mut flat, time_zone.arrow().arrow().arrow(), &raw const no_gc);
    let len = FlatContent::length(&raw const flat) as i32;
    if len < 3 {
        // Error
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    rt::object!(
        basic_string<i8>,
        tz = <basic_string<i8>>::construct_with_s(c"GMT".as_ptr(), rt::zeroed!(allocator<i8>))
    );
    match FlatContent::get(&raw const flat, 0) {
        8722 | 45 /* '-' */ => {
            <basic_string<i8>>::add_assign_i8(tz, b'-' as i8);
        }
        43 /* '+' */ => {
            <basic_string<i8>>::add_assign_i8(tz, b'+' as i8);
        }
        _ => {
            // Error
            *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
            return;
        }
    }
    // 00 - 23
    let h0 = FlatContent::get(&raw const flat, 1);
    let h1 = FlatContent::get(&raw const flat, 2);
    if (h0 >= b'0' as u16 && h0 <= b'1' as u16 && h1 >= b'0' as u16 && h1 <= b'9' as u16)
        || (h0 == b'2' as u16 && h1 >= b'0' as u16 && h1 <= b'3' as u16)
    {
        <basic_string<i8>>::add_assign_i8(tz, h0 as i8);
        <basic_string<i8>>::add_assign_i8(tz, h1 as i8);
    } else {
        // Error
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    if len == 3 {
        OptionalStringBasicString::construct_from_v(ret, tz);
        return;
    }
    let mut p: i32 = 3;
    let mut m0 = FlatContent::get(&raw const flat, p as u32);
    if m0 == b':' as u16 {
        // Ignore ':'
        p = p.wrapping_add(1);
        if len == p {
            // Error
            *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
            return;
        }
        m0 = FlatContent::get(&raw const flat, p as u32);
    }
    if len.wrapping_sub(p) != 2 {
        // Error
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    let m1 = FlatContent::get(&raw const flat, p.wrapping_add(1) as u32);
    if m0 >= b'0' as u16 && m0 <= b'5' as u16 && m1 >= b'0' as u16 && m1 <= b'9' as u16 {
        <basic_string<i8>>::add_assign_i8(tz, m0 as i8);
        <basic_string<i8>>::add_assign_i8(tz, m1 as i8);
        OptionalStringBasicString::construct_from_v(ret, tz);
        return;
    }
    // Error
    *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
}

impl JSDateTimeFormat {
    pub unsafe fn create_time_zone(isolate: *mut Isolate, time_zone_string: DirectHandle<String>) -> UniquePtrTimeZone {
        // Create time zone as specified by the user. We have to re-create time zone
        // since calendar takes ownership.
        rt::object!(OptionalStringBasicString, offset_time_zone = get_offset_time_zone(isolate, time_zone_string));
        if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*offset_time_zone).base.base.base.base.base) {
            let mut tz: UniquePtrTimeZone = {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(
                    t.p(),
                    <basic_string<i8>>::c_str(OptionalStringBasicString::arrow_mut_2(offset_time_zone)),
                );
                UniquePtrTimeZone::with_p(create_time_zone(t.live()))
            };
            let _tz = rt::guard(&raw mut tz);
            core::mem::forget(_tz);
            return tz;
        }
        rt::object!(basic_string<i8>, time_zone = String::to_std_string(time_zone_string.arrow().arrow().arrow()));
        rt::object!(basic_string<i8>, canonicalized = Self::canonicalize_time_zone_id(time_zone));
        if <basic_string<i8>>::empty(canonicalized) {
            return UniquePtrTimeZone::new();
        }
        rt::scoped!(
            UniquePtrTimeZone,
            tz = {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p(), <basic_string<i8>>::c_str(canonicalized));
                UniquePtrTimeZone::with_p(create_time_zone(t.live()))
            }
        );
        // 18.b If the result of is_valid_time_zone_name(timeZone) is false, then
        // i. Throw a RangeError exception.
        if !Intl::is_valid_time_zone_name(tz.deref()) {
            return UniquePtrTimeZone::new();
        }
        UniquePtrTimeZone::new_move(&raw mut tz)
    }
}

pub const MAX_CACHE_SIZE: usize = 9;

pub unsafe fn clear_cache_if_full<T: Copy>(
    map: *mut SmallMap<
        map<
            basic_string<i8>,
            unique_ptr<T, default_delete<T>>,
            less<basic_string<i8>>,
            allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
        >,
        9,
        equal_to<basic_string<i8>>,
        SmallMapDefaultInit<
            map<
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
            >,
        >,
        basic_string<i8>,
        unique_ptr<T, default_delete<T>>,
    >,
) where
    unique_ptr<T, default_delete<T>>: Reset<T, (), (), ()>,
{
    if SmallMap::<
        map<
            basic_string<i8>,
            unique_ptr<T, default_delete<T>>,
            less<basic_string<i8>>,
            allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
        >,
        9,
        equal_to<basic_string<i8>>,
        SmallMapDefaultInit<
            map<
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
            >,
        >,
        basic_string<i8>,
        unique_ptr<T, default_delete<T>>,
    >::size(map)
        >= MAX_CACHE_SIZE
    {
        SmallMap::<
            map<
                basic_string<i8>,
                unique_ptr<T, default_delete<T>>,
                less<basic_string<i8>>,
                allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
            >,
            9,
            equal_to<basic_string<i8>>,
            SmallMapDefaultInit<
                map<
                    basic_string<i8>,
                    unique_ptr<T, default_delete<T>>,
                    less<basic_string<i8>>,
                    allocator<pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>>,
                >,
            >,
            basic_string<i8>,
            unique_ptr<T, default_delete<T>>,
        >::clear(map);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CalendarCache {
    pub map: SmallMapCalendar,
    pub mutex: Mutex,
}

impl CalendarCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SmallMapCalendar::construct(&raw mut (*this).map);
        Mutex::construct(&raw mut (*this).mutex);
    }
}

impl mutex::Construct for CalendarCache {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CalendarCache::construct(this) }
}

impl CalendarCache {
    #[inline]
    pub unsafe fn create_calendar(
        this: *mut Self,
        locale: *const Locale,
        tz: *mut TimeZone,
    ) -> *mut calendar::Calendar {
        rt::object!(tz_id = UnicodeString::construct());
        TimeZone::get_id(tz, tz_id);
        rt::object!(basic_string<i8>, key = <basic_string<i8>>::construct());
        UnicodeString::to_utf8_string(tz_id, key);
        <basic_string<i8>>::add_assign_i8(key, b':' as i8);
        <basic_string<i8>>::add_assign_2(key, get_name(locale));
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let it = SmallMapCalendar::find_string(&raw mut (*this).map, key);
        if !SmallMapIteratorCalendar::eq(&raw const it, SmallMapCalendar::end(&raw mut (*this).map)) {
            if !tz.is_null() {
                ((**(tz as *const *const TimeZoneVtable)).delete)(tz);
            }
            let object = (*SmallMapIteratorCalendar::arrow(&raw const it)).second.arrow() as *const calendar::Calendar;
            return ((**(object as *const *const CalendarVtable)).clone)(object);
        }
        // Create a calendar using locale, and apply time zone to it.
        let mut status = U_ZERO_ERROR;
        rt::scoped!(
            UniquePtrCalendar,
            calendar = UniquePtrCalendar::with_p(create_instance_time_zone(tz, locale, &raw mut status))
        );
        let object = calendar.arrow() as *const calendar::Calendar;
        if ((**(object as *const *const CalendarVtable)).get_dynamic_class_id)(object) == get_static_class_id_2()
            || strcmp(
                {
                    let object_2 = calendar.arrow() as *const calendar::Calendar;
                    ((**(object_2 as *const *const CalendarVtable)).get_type)(object_2)
                },
                c"iso8601".as_ptr(),
            ) == 0
        {
            let gc = calendar.get() as *mut GregorianCalendar;
            status = U_ZERO_ERROR;
            // The beginning of ECMA_SCRIPT time, namely -(2**53)
            let start_of_time: f64 = -9007199254740992.0;
            set_gregorian_change(gc, start_of_time, &raw mut status);
        }
        clear_cache_if_full::<calendar::Calendar>(&raw mut (*this).map);
        UniquePtrCalendar::assign_move::<(), ()>(SmallMapCalendar::index(&raw mut (*this).map, key), &raw mut calendar);
        let object_2 = (*SmallMapCalendar::index(&raw mut (*this).map, key)).arrow() as *const calendar::Calendar;
        ((**(object_2 as *const *const CalendarVtable)).clone)(object_2)
    }
}

pub unsafe fn create_calendar(
    isolate: *mut Isolate,
    icu_locale: *const Locale,
    tz: *mut TimeZone,
) -> *mut calendar::Calendar {
    CalendarCache::create_calendar(LazyInstanceImplCalendarCache::pointer::<312>(CALENDAR_CACHE.p()), icu_locale, tz)
}

pub static CALENDAR_CACHE: rt::Global<LazyInstanceImplCalendarCache> = rt::Global::zeroed();

pub unsafe fn replace_hour_cycle_in_pattern(ret: *mut UnicodeString, pattern: *mut UnicodeString, hc: HourCycle) {
    let replacement: u16 = match hc {
        HourCycle::Undefined => {
            construct_move_unicode_string(ret, pattern);
            return;
        }
        HourCycle::H11 => b'K' as u16,
        HourCycle::H12 => b'h' as u16,
        HourCycle::H23 => b'H' as u16,
        HourCycle::H24 => b'k' as u16,
    };
    let mut replace = true;
    UnicodeString::construct(ret);
    let _result = rt::guard(ret);
    let mut last: u16 = 0;
    let mut i: i32 = 0;
    while i < UnicodeString::length(pattern) {
        let ch = UnicodeString::char_at(pattern, i);
        match ch {
            39 /* '\'' */ => {
                replace = !replace;
                UnicodeString::append(ret, ch);
            }
            72 /* 'H' */ | 104 /* 'h' */ | 75 /* 'K' */ | 107 /* 'k' */ => {
                // If the previous field is a day, add a space before the hour.
                if replace && last == 100 {
                    append_i32(ret, b' ' as i32);
                }
                UnicodeString::append(ret, if replace { replacement } else { ch });
            }
            _ => {
                UnicodeString::append(ret, ch);
            }
        }
        last = ch;
        i += 1;
    }
    core::mem::forget(_result);
}

pub unsafe fn create_icu_date_format(
    icu_locale: *const Locale,
    skeleton: *const UnicodeString,
    generator: *mut DateTimePatternGenerator,
    hc: HourCycle,
) -> UniquePtrSimpleDateFormat {
    // See https://github.com/tc39/ecma402/issues/225 . The best pattern
    // generation needs to be done in the base locale according to the
    // current spec however odd it may be. See also crbug.com/826549 .
    // This is a temporary work-around to get v8's external behavior to match
    // the current spec, but does not follow the spec provisions mentioned
    // in the above Ecma 402 issue.
    // TODO(jshin): The spec may need to be revised because using the base
    // locale for the pattern match is not quite right. Moreover, what to
    // do with 'related year' part when 'chinese/dangi' calendar is specified
    // has to be discussed. Revisit once the spec is clarified/revised.
    rt::object!(pattern = UnicodeString::construct());
    let mut status = U_ZERO_ERROR;
    {
        rt::temp!(t, UnicodeString);
        get_best_pattern(t.p(), generator, skeleton, UDATPG_MATCH_HOUR_FIELD_LENGTH, &raw mut status);
        assign_move_unicode_string(pattern, t.live());
    }
    {
        rt::temp!(t, UnicodeString);
        rt::temp!(t_2, UnicodeString);
        replace_hour_cycle_in_pattern(
            t_2.p(),
            {
                construct_copy_unicode_string(t.p(), pattern);
                t.live()
            },
            hc,
        );
        assign_move_unicode_string(pattern, t_2.live());
    }
    // Make formatter from skeleton. Calendar and numbering system are added
    // to the locale as Unicode extension (if they were specified at all).
    status = U_ZERO_ERROR;
    let p = operator_new(size_of::<SimpleDateFormat>()) as *mut SimpleDateFormat;
    if !p.is_null() {
        construct_with_pattern_and_locale(p, pattern, icu_locale, &raw mut status);
    }
    rt::scoped!(UniquePtrSimpleDateFormat, date_format = UniquePtrSimpleDateFormat::with_p(p));
    if u_failure(status) != 0 {
        return UniquePtrSimpleDateFormat::new();
    }
    UniquePtrSimpleDateFormat::new_move(&raw mut date_format)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateFormatCache {
    pub map: SmallMapSimpleDateFormat,
    pub mutex: Mutex,
}

impl DateFormatCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SmallMapSimpleDateFormat::construct(&raw mut (*this).map);
        Mutex::construct(&raw mut (*this).mutex);
    }
}

impl mutex::Construct for DateFormatCache {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { DateFormatCache::construct(this) }
}

impl DateFormatCache {
    #[inline]
    pub unsafe fn create(
        this: *mut Self,
        icu_locale: *const Locale,
        skeleton: *const UnicodeString,
        generator: *mut DateTimePatternGenerator,
        hc: HourCycle,
    ) -> *mut SimpleDateFormat {
        rt::object!(basic_string<i8>, key = <basic_string<i8>>::construct());
        UnicodeString::to_utf8_string(skeleton, key);
        <basic_string<i8>>::add_assign_i8(key, b':' as i8);
        <basic_string<i8>>::add_assign_2(key, get_name(icu_locale));
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let it = SmallMapSimpleDateFormat::find_string(&raw mut (*this).map, key);
        if !SmallMapIteratorSimpleDateFormat::eq(&raw const it, SmallMapSimpleDateFormat::end(&raw mut (*this).map)) {
            let object =
                (*SmallMapIteratorSimpleDateFormat::arrow(&raw const it)).second.arrow() as *const SimpleDateFormat;
            return ((**(object as *const *const SimpleDateFormatVtable)).clone)(object);
        }
        clear_cache_if_full::<SimpleDateFormat>(&raw mut (*this).map);
        rt::scoped!(UniquePtrSimpleDateFormat, instance = create_icu_date_format(icu_locale, skeleton, generator, hc));
        if eq_unique_ptr::<SimpleDateFormat, default_delete<SimpleDateFormat>>(
            instance,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return std::ptr::null_mut::<SimpleDateFormat>();
        }
        UniquePtrSimpleDateFormat::assign_move::<(), ()>(
            SmallMapSimpleDateFormat::index(&raw mut (*this).map, key),
            &raw mut instance,
        );
        let object = (*SmallMapSimpleDateFormat::index(&raw mut (*this).map, key)).arrow() as *const SimpleDateFormat;
        ((**(object as *const *const SimpleDateFormatVtable)).clone)(object)
    }
}

pub unsafe fn create_icu_date_format_from_cache(
    icu_locale: *const Locale,
    skeleton: *const UnicodeString,
    generator: *mut DateTimePatternGenerator,
    hc: HourCycle,
) -> UniquePtrSimpleDateFormat {
    UniquePtrSimpleDateFormat::with_p(DateFormatCache::create(
        LazyInstanceImplDateFormatCache::pointer::<312>(CREATE_ICU_DATE_FORMAT_FROM_CACHE_CACHE.p()),
        icu_locale,
        skeleton,
        generator,
        hc,
    ))
}

pub static CREATE_ICU_DATE_FORMAT_FROM_CACHE_CACHE: rt::Global<LazyInstanceImplDateFormatCache> = rt::Global::zeroed();

/// We treat PatternKind::kDate different than other because most of the
/// pre-existing usage are using the formatter with Date() and Temporal is
/// new and not yet adopted by the web yet. We try to optimize the performance
/// and memory usage for the pre-existing code so we cache for it.
/// We may later consider caching Temporal one also if the usage increase.
/// Right now we want to avoid making the constructor more expensive and
/// increasing overhead in the object.
pub unsafe fn lazy_create_date_interval_format(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    date_style: DateTimeStyle,
    time_style: DateTimeStyle,
    has_to_locale_string_time_zone: bool,
) -> UniquePtrDateIntervalFormat {
    if matches!(kind, PatternKind::Date) {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let icu_format = Managed::<DateIntervalFormat>::raw::<{ ICU_DATE_INTERVAL_FORMAT_TAG }>(
            JSDateTimeFormat::icu_date_interval_format(date_time_format.arrow().arrow().arrow()).arrow(),
            no_gc,
        );
        if !icu_format.is_null() {
            return UniquePtrDateIntervalFormat::with_p(
                ((**(icu_format as *const *const DateIntervalFormatVtable)).clone)(icu_format)
            );
        }
    }
    let mut status = U_ZERO_ERROR;
    rt::object!(
        Locale,
        loc = construct_copy(ManagedPtr::<Locale>::deref(
            &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                JSDateTimeFormat::icu_locale(date_time_format.arrow().arrow().arrow()).arrow()
            ))
            .0
        ))
    );
    // We need to pass in the hc to DateIntervalFormat by using Unicode 'hc'
    // extension.
    rt::object!(
        basic_string<i8>,
        hc_string = to_hour_cycle_string(JSDateTimeFormat::hour_cycle(date_time_format.arrow().arrow().arrow()))
    );
    if !<basic_string<i8>>::empty(hc_string) {
        set_unicode_keyword_value(
            loc,
            {
                rt::local!(StringPiece, v = construct_from_str(c"hc".as_ptr()));
                *v
            },
            StringPiece::from_string(hc_string),
            &raw mut status,
        );
    }
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_simple_date_format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
            JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
        )
    );
    rt::local!(skeleton, UnicodeString);
    {
        rt::temp!(t, UnicodeString);
        skeleton_from_date_format(t.p(), ManagedPtr::<SimpleDateFormat>::deref(&raw mut icu_simple_date_format));
        get_skeleton_for_pattern_kind(
            skeleton,
            t.live(),
            JSDateTimeFormat::explicit_components_in_options(date_time_format.arrow().arrow().arrow()),
            kind,
            date_style,
            time_style,
            has_to_locale_string_time_zone,
        );
    }
    let _skeleton = rt::guard(skeleton);
    rt::scoped!(
        UniquePtrDateIntervalFormat,
        date_interval_format =
            UniquePtrDateIntervalFormat::with_p(create_instance_unicode_string(skeleton, loc, &raw mut status))
    );
    let object = date_interval_format.arrow();
    ((**(object as *const *const DateIntervalFormatVtable)).set_time_zone)(object, {
        let object_2 = ManagedPtr::<SimpleDateFormat>::arrow(&raw mut icu_simple_date_format) as *const DateFormat;
        ((**(object_2 as *const *const DateFormatVtable)).get_time_zone)(object_2)
    });
    if !matches!(kind, PatternKind::Date) {
        return UniquePtrDateIntervalFormat::new_move(&raw mut date_interval_format);
    }
    let managed_interval_format = Managed::<DateIntervalFormat>::from(
        isolate,
        0,
        <shared_ptr<DateIntervalFormat>>::from_unique_ptr(&raw mut date_interval_format),
        AllocationType::Young,
    );
    JSDateTimeFormat::set_icu_date_interval_format(
        date_time_format.arrow().arrow().arrow(),
        managed_interval_format.deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let object_2 = Managed::<DateIntervalFormat>::raw::<{ ICU_DATE_INTERVAL_FORMAT_TAG }>(
        managed_interval_format.arrow().arrow().arrow(),
        no_gc,
    ) as *const DateIntervalFormat;
    UniquePtrDateIntervalFormat::with_p(((**(object_2 as *const *const DateIntervalFormatVtable)).clone)(object_2))
}

pub unsafe fn hour_cycle_from_pattern(pattern: *mut UnicodeString) -> HourCycle {
    let mut in_quote = false;
    for i in 0..UnicodeString::length(pattern) {
        let ch = UnicodeString::index(pattern, i);
        match ch {
            39 /* '\'' */ => {
                in_quote = !in_quote;
            }
            75 /* 'K' */ => {
                if !in_quote {
                    return HourCycle::H11;
                }
            }
            104 /* 'h' */ => {
                if !in_quote {
                    return HourCycle::H12;
                }
            }
            72 /* 'H' */ => {
                if !in_quote {
                    return HourCycle::H23;
                }
            }
            107 /* 'k' */ => {
                if !in_quote {
                    return HourCycle::H24;
                }
            }
            _ => {}
        }
    }
    HourCycle::Undefined
}

pub unsafe fn date_time_style_to_e_style(style: DateTimeStyle) -> EStyle {
    match style {
        DateTimeStyle::Full => DateFormat::FULL,
        DateTimeStyle::Long => DateFormat::LONG,
        DateTimeStyle::Medium => DateFormat::MEDIUM,
        DateTimeStyle::Short => DateFormat::SHORT,
        DateTimeStyle::Undefined => unreachable!(),
    }
}

pub unsafe fn replace_skeleton(ret: *mut UnicodeString, input: *mut UnicodeString, hc: HourCycle) {
    UnicodeString::construct(ret);
    let _result = rt::guard(ret);
    let to: u16 = match hc {
        HourCycle::H11 => b'K' as u16,
        HourCycle::H12 => b'h' as u16,
        HourCycle::H23 => b'H' as u16,
        HourCycle::H24 => b'k' as u16,
        HourCycle::Undefined => unreachable!(),
    };
    let mut i: i32 = 0;
    while i < UnicodeString::length(input) {
        match UnicodeString::index(input, i) {
            // We need to skip 'a', 'b', 'B' here due to
            // https://unicode-org.atlassian.net/browse/ICU-20437
            97 /* 'a' */ | 98 /* 'b' */ | 66 /* 'B' */ => {
                // ignore
            }
            104 /* 'h' */ | 72 /* 'H' */ | 75 /* 'K' */ | 107 /* 'k' */ => {
                UnicodeString::add_assign(ret, to);
            }
            _ => {
                UnicodeString::add_assign(ret, UnicodeString::index(input, i));
            }
        }
        i += 1;
    }
    core::mem::forget(_result);
}

pub unsafe fn date_time_style_pattern(
    date_style: DateTimeStyle,
    time_style: DateTimeStyle,
    icu_locale: *mut Locale,
    hc: HourCycle,
    generator: *mut DateTimePatternGenerator,
) -> UniquePtrSimpleDateFormat {
    rt::scoped!(UniquePtrSimpleDateFormat, result = UniquePtrSimpleDateFormat::new());
    if !matches!(date_style, DateTimeStyle::Undefined) {
        if !matches!(time_style, DateTimeStyle::Undefined) {
            UniquePtrSimpleDateFormat::reset_simple_date_format(
                &raw mut result,
                create_date_time_instance(
                    date_time_style_to_e_style(date_style),
                    date_time_style_to_e_style(time_style),
                    icu_locale,
                ) as *mut SimpleDateFormat,
            );
        } else {
            UniquePtrSimpleDateFormat::reset_simple_date_format(
                &raw mut result,
                create_date_instance(date_time_style_to_e_style(date_style), icu_locale) as *mut SimpleDateFormat,
            );
            // For instance without time, we do not need to worry about the hour cycle
            // impact so we can return directly.
            if !eq_unique_ptr::<SimpleDateFormat, default_delete<SimpleDateFormat>>(
                result,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                return UniquePtrSimpleDateFormat::new_move(&raw mut result);
            }
        }
    } else if !matches!(time_style, DateTimeStyle::Undefined) {
        UniquePtrSimpleDateFormat::reset_simple_date_format(
            &raw mut result,
            create_time_instance(date_time_style_to_e_style(time_style), icu_locale) as *mut SimpleDateFormat,
        );
    } else {
        unreachable!();
    }
    let mut status = U_ZERO_ERROR;
    // Somehow we fail to create the instance.
    if result.get().is_null() {
        // Fallback to the locale without "nu".
        if {
            rt::temp!(t, basic_string<i8>);
            Locale::get_unicode_keyword_value(
                t.p(),
                icu_locale,
                {
                    rt::local!(StringPiece, v = construct_from_str(c"nu".as_ptr()));
                    *v
                },
                &raw mut status,
            );
            !<basic_string<i8>>::empty(t.live())
        } {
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
            return date_time_style_pattern(date_style, time_style, icu_locale, hc, generator);
        }
        status = U_ZERO_ERROR;
        // Fallback to the locale without "hc".
        if {
            rt::temp!(t, basic_string<i8>);
            Locale::get_unicode_keyword_value(
                t.p(),
                icu_locale,
                {
                    rt::local!(StringPiece, v = construct_from_str(c"hc".as_ptr()));
                    *v
                },
                &raw mut status,
            );
            !<basic_string<i8>>::empty(t.live())
        } {
            status = U_ZERO_ERROR;
            set_unicode_keyword_value(
                icu_locale,
                {
                    rt::local!(StringPiece, v = construct_from_str(c"hc".as_ptr()));
                    *v
                },
                StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                &raw mut status,
            );
            return date_time_style_pattern(date_style, time_style, icu_locale, hc, generator);
        }
        status = U_ZERO_ERROR;
        // Fallback to the locale without "ca".
        if {
            rt::temp!(t, basic_string<i8>);
            Locale::get_unicode_keyword_value(
                t.p(),
                icu_locale,
                {
                    rt::local!(StringPiece, v = construct_from_str(c"ca".as_ptr()));
                    *v
                },
                &raw mut status,
            );
            !<basic_string<i8>>::empty(t.live())
        } {
            status = U_ZERO_ERROR;
            set_unicode_keyword_value(
                icu_locale,
                {
                    rt::local!(StringPiece, v = construct_from_str(c"ca".as_ptr()));
                    *v
                },
                StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                &raw mut status,
            );
            return date_time_style_pattern(date_style, time_style, icu_locale, hc, generator);
        }
        return UniquePtrSimpleDateFormat::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    rt::object!(pattern = UnicodeString::construct());
    let object = result.arrow() as *const SimpleDateFormat;
    assign_unicode_string(pattern, ((**(object as *const *const SimpleDateFormatVtable)).to_pattern)(object, pattern));
    status = U_ZERO_ERROR;
    rt::object!(UnicodeString, skeleton = static_get_skeleton(pattern, &raw mut status));
    // If the skeleton match the HourCycle, we just return it.
    if {
        rt::temp!(t, UnicodeString);
        construct_copy_unicode_string(t.p(), pattern);
        hc == hour_cycle_from_pattern(t.live())
    } {
        return UniquePtrSimpleDateFormat::new_move(&raw mut result);
    }
    {
        rt::temp!(t, UnicodeString);
        rt::temp!(t_2, UnicodeString);
        replace_skeleton(
            t_2.p(),
            {
                construct_copy_unicode_string(t.p(), skeleton);
                t.live()
            },
            hc,
        );
        create_icu_date_format_from_cache(icu_locale, t_2.live(), generator, hc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimePatternGeneratorCache {
    pub map: SmallMapDateTimePatternGenerator,
    pub mutex: Mutex,
}

impl DateTimePatternGeneratorCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SmallMapDateTimePatternGenerator::construct(&raw mut (*this).map);
        Mutex::construct(&raw mut (*this).mutex);
    }
}

impl mutex::Construct for DateTimePatternGeneratorCache {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { DateTimePatternGeneratorCache::construct(this) }
}

impl DateTimePatternGeneratorCache {
    /// Return a clone copy that the caller have to free.
    #[inline]
    pub unsafe fn create_generator(
        this: *mut Self,
        isolate: *mut Isolate,
        locale: *const Locale,
    ) -> *mut DateTimePatternGenerator {
        rt::object!(
            basic_string<i8>,
            key = <basic_string<i8>>::construct_with_s(get_name(locale), rt::zeroed!(allocator<i8>))
        );
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let it = SmallMapDateTimePatternGenerator::find_string(&raw mut (*this).map, key);
        let mut orig: *mut DateTimePatternGenerator;
        if !SmallMapIteratorDateTimePatternGenerator::eq(
            &raw const it,
            SmallMapDateTimePatternGenerator::end(&raw mut (*this).map),
        ) {
            orig = (*SmallMapIteratorDateTimePatternGenerator::arrow(&raw const it)).second.get();
        } else {
            let mut status = U_ZERO_ERROR;
            orig = create_instance_3(locale, &raw mut status);
            // It may not be an U_MEMORY_ALLOCATION_ERROR.
            // Fallback to use "root".
            if u_failure(status) != 0 {
                status = U_ZERO_ERROR;
                {
                    rt::temp!(t, Locale);
                    construct_with_language(
                        t.p(),
                        c"root".as_ptr(),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                    );
                    orig = create_instance_3(t.live(), &raw mut status);
                }
            }
            if u_success(status) != 0 && !orig.is_null() {
                if (*V8_FLAGS.p()).intl_date_time_pattern_generator_cache_eviction.to_bool() {
                    clear_cache_if_full::<DateTimePatternGenerator>(&raw mut (*this).map);
                }
                UniquePtrDateTimePatternGenerator::reset_date_time_pattern_generator(
                    SmallMapDateTimePatternGenerator::index(&raw mut (*this).map, key),
                    orig,
                );
            } else {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"DateTimePatternGeneratorCache::CreateGenerator".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
        }
        let clone: *mut DateTimePatternGenerator =
            if !orig.is_null() { clone_const_3(orig) } else { std::ptr::null_mut::<DateTimePatternGenerator>() };
        if clone.is_null() {
            V8::fatal_process_out_of_memory(
                isolate,
                c"DateTimePatternGeneratorCache::CreateGenerator".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        clone
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormatMatcherOption {
    BestFit,
    Basic,
}

pub trait Make: Sized {
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self>;
}

impl JSDateTimeFormat {
    /// https://tc39.es/ecma402/#sec-initializedatetimeformat
    pub unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        Self::create_date_time_format(
            isolate,
            map,
            locales,
            input_options,
            RequiredOption::Any,
            DefaultsOption::Date,
            MaybeDirectHandle::<String>::new(),
            service,
        )
    }
}

impl Make for JSDateTimeFormat {
    #[inline(always)]
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<JSDateTimeFormat> {
        JSDateTimeFormat::make(isolate, map, locales, input_options, service)
    }
}

impl JSDateTimeFormat {
    pub unsafe fn create_date_time_format(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        required: RequiredOption,
        defaults: DefaultsOption,
        to_locale_string_time_zone: MaybeDirectHandle<String>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<VectorStringAllocator>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if Maybe::<VectorStringAllocator>::is_empty_2(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::new();
        }
        let mut requested_locales = rt::room!(VectorStringAllocator);
        Maybe::<VectorStringAllocator>::from_just_2(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Let options be ? CoerceOptionsToObject(_options_).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !coerce_options_to_object(isolate, input_options, service).to(&raw mut options) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 4. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 5. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let locale_matcher = Maybe::<MatcherOption>::from_just(&raw const maybe_locale_matcher);
        let mut calendar_str = DirectHandle::<String>::new();
        rt::object!(basic_string<i8>, numbering_system_str = <basic_string<i8>>::construct());
        // 6. Let calendar be ? GetOption(options, "calendar",
        //    "string", undefined, undefined).
        let maybe_calendar = get_string_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::calendar_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            &raw mut calendar_str,
        );
        maybe_return!(maybe_calendar, MaybeDirectHandle::<Self>::new());
        // Unfortunately needs to be a std::string because of Intl::is_valid_calendar
        rt::object!(basic_string<i8>, calendar_stdstr = <basic_string<i8>>::construct());
        if Maybe::<bool>::from_just(&raw const maybe_calendar) {
            {
                rt::temp!(t, basic_string<i8>);
                String::to_std_string(t.p(), calendar_str.arrow().arrow().arrow());
                <basic_string<i8>>::assign_move(calendar_stdstr, t.live());
            }
            rt::object!(Locale, default_locale = construct_3());
            if !Intl::is_well_formed_calendar(<basic_string<i8>>::to_string_view(calendar_stdstr)) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_handle_direct_handle::<String>(
                            Isolate::factory(isolate),
                            MessageTemplate::Invalid,
                            FactoryBase::<Factory>::calendar_string(factory as *mut FactoryBase<Factory>),
                            calendar_str,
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
        }
        // 8. Let numberingSystem be ? GetOption(options, "numberingSystem",
        //    "string", undefined, undefined).
        let maybe_numbering_system =
            Intl::get_numbering_system_isolate(isolate, options, service, numbering_system_str);
        maybe_return!(maybe_numbering_system, MaybeDirectHandle::<Self>::new());
        // 6. Let hour12 be ? GetOption(options, "hour12", "boolean", undefined,
        // undefined).
        let mut hour12 = false;
        let maybe_get_hour12 = get_bool_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::hour12_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            service,
            &raw mut hour12,
        );
        maybe_return!(maybe_get_hour12, MaybeDirectHandle::<Self>::new());
        // 7. Let hourCycle be ? GetOption(options, "hourCycle", "string", « "h11",
        // "h12", "h23", "h24" », undefined).
        let maybe_hour_cycle = get_hour_cycle(isolate, options, service);
        maybe_return!(maybe_hour_cycle, MaybeDirectHandle::<Self>::new());
        let mut hour_cycle = Maybe::<HourCycle>::from_just(&raw const maybe_hour_cycle);
        // 8. If hour12 is not undefined, then
        if Maybe::<bool>::from_just(&raw const maybe_get_hour12) {
            // a. Let hourCycle be null.
            hour_cycle = HourCycle::Undefined;
        }
        // 9. Set opt.[[hc]] to hourCycle.

        // https://tc39.es/ecma402/#sec-intl.datetimeformat-internal-slots
        // The value of the [[RelevantExtensionKeys]] internal slot is
        // « "ca", "nu", "hc" ».

        // 10. Let localeData be %DateTimeFormat%.[[LocaleData]].
        // 11. Let r be ResolveLocale( %DateTimeFormat%.[[AvailableLocales]],
        //     requestedLocales, opt, %date_time_format%.[[RelevantExtensionKeys]],
        //     localeData).
        //
        rt::object!(r = ResolvedLocale::construct());
        if {
            rt::temp!(t, [basic_string<i8>; 3]);
            rt::temp!(t_3, SetStringString);
            rt::temp!(t_2, Maybe<ResolvedLocale>);
            Intl::resolve_locale(
                t_2.p(),
                isolate,
                Self::get_available_locales(),
                &raw const requested_locales,
                locale_matcher,
                {
                    SetStringString::construct_with_il_string_2(
                        t_3.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"nu".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"ca".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"hc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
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
        rt::object!(Locale, icu_locale = construct_copy(&raw const (*r).icu_locale));
        let mut status = U_ZERO_ERROR;
        if Maybe::<bool>::from_just(&raw const maybe_calendar) {
            let ca_extension_it =
                MapStringBasicStringString::find_less::<[i8; 3]>(&raw mut (*r).extensions, rt::literal(b"ca\0"));
            if ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(ca_extension_it, MapStringBasicStringString::end_4(&raw mut (*r).extensions))
                && !string::eq(
                    &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(
                        &raw const ca_extension_it,
                    ))
                    .second,
                    calendar_stdstr,
                )
                && Intl::is_valid_calendar(icu_locale, calendar_stdstr)
            {
                set_unicode_keyword_value(
                    icu_locale,
                    {
                        rt::local!(StringPiece, v = construct_from_str(c"ca".as_ptr()));
                        *v
                    },
                    StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        if Maybe::<bool>::from_just(&raw const maybe_numbering_system) {
            let nu_extension_it =
                MapStringBasicStringString::find_less::<[i8; 3]>(&raw mut (*r).extensions, rt::literal(b"nu\0"));
            if ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(nu_extension_it, MapStringBasicStringString::end_4(&raw mut (*r).extensions))
                && !string::eq(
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
        // Need to keep a copy of icu_locale which not changing "ca", "nu", "hc"
        // by option.
        rt::object!(Locale, resolved_locale = construct_copy(icu_locale));
        if Maybe::<bool>::from_just(&raw const maybe_calendar) && Intl::is_valid_calendar(icu_locale, calendar_stdstr) {
            set_unicode_keyword_value(
                icu_locale,
                {
                    rt::local!(StringPiece, v = construct_from_str(c"ca".as_ptr()));
                    *v
                },
                StringPiece::from_string(calendar_stdstr),
                &raw mut status,
            );
        }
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
        rt::scoped!(
            UniquePtrDateTimePatternGenerator,
            generator = UniquePtrDateTimePatternGenerator::with_p(DateTimePatternGeneratorCache::create_generator(
                LazyInstanceImplDateTimePatternGeneratorCache::pointer::<312>(GENERATOR_CACHE.p()),
                isolate,
                icu_locale
            ))
        );
        // 15.let hcDefault be dataLocaleData.[[hourCycle]].
        let hc_default =
            to_hour_cycle_u_date_format_hour_cycle(get_default_hour_cycle(generator.arrow(), &raw mut status));
        // 16.let hc be r.[[hc]].
        let mut hc = HourCycle::Undefined;
        if matches!(hour_cycle, HourCycle::Undefined) {
            let hc_extension_it =
                MapStringBasicStringString::find_less::<[i8; 3]>(&raw mut (*r).extensions, rt::literal(b"hc\0"));
            if ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(hc_extension_it, MapStringBasicStringString::end_4(&raw mut (*r).extensions))
            {
                hc = to_hour_cycle(
                    &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(
                        &raw const hc_extension_it,
                    ))
                    .second,
                );
            }
        } else {
            hc = hour_cycle;
        }
        // 25. If hour12 is true, then
        if Maybe::<bool>::from_just(&raw const maybe_get_hour12) {
            if hour12 {
                // a. Let hc be dataLocaleData.[[hourCycle12]].
                hc = default_hour_cycle12(icu_locale, hc_default);
                // 26. Else if hour12 is false, then
            } else {
                // a. Let hc be dataLocaleData.[[hourCycle24]].
                hc = default_hour_cycle24(icu_locale, hc_default);
            }
        } else {
            // 27. Else,
            // a. Assert: hour12 is undefined.
            // b. Let hc be r.[[hc]].
            // c. If hc is null, set hc to dataLocaleData.[[hourCycle]].
            if matches!(hc, HourCycle::Undefined) {
                hc = hc_default;
            }
        }
        // 17. Let timeZone be ? Get(options, "timeZone").
        let mut time_zone_obj = DirectHandle::<Object>::new();
        if !Object::get_property_or_element(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(options),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::time_zone_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        )
        .to_direct_handle(&raw mut time_zone_obj)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::scoped!(UniquePtrTimeZone, tz = UniquePtrTimeZone::new());
        // 28. If timeZone is undefined, then
        if is_undefined_object(time_zone_obj.deref_object()) {
            // a. If toLocaleStringTimeZone is present, then
            if !to_locale_string_time_zone.is_empty() {
                //    i. Set timeZone to toLocaleStringTimeZone.
                UniquePtrTimeZone::assign_move::<(), ()>(
                    &raw mut tz,
                    &mut rt::scoped(Self::create_time_zone(isolate, to_locale_string_time_zone.to_handle_checked())).0,
                );
                // b. Else
            } else {
                //    i. Set timeZone to SystemTimeZoneIdentifier().
                UniquePtrTimeZone::reset_time_zone(&raw mut tz, create_default());
            }
        } else {
            // a. If toLocaleStringTimeZone is present, throw a TypeError exception.
            if !to_locale_string_time_zone.is_empty() {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                            Isolate::factory(isolate),
                            MessageTemplate::InvalidTimeZone,
                            to_locale_string_time_zone.to_handle_checked(),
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
            // b. Set timeZone to ? ToString(timeZone).
            let mut time_zone = DirectHandle::<String>::new();
            if !Object::to_string_object_direct_handle(isolate, time_zone_obj).to(&raw mut time_zone) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            UniquePtrTimeZone::assign_move::<(), ()>(
                &raw mut tz,
                &mut rt::scoped(Self::create_time_zone(isolate, time_zone)).0,
            );
        }
        if tz.get().is_null() {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_object(
                        Isolate::factory(isolate),
                        MessageTemplate::InvalidTimeZone,
                        time_zone_obj,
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
            UniquePtrCalendar,
            calendar = UniquePtrCalendar::with_p(create_calendar(
                isolate,
                icu_locale,
                UniquePtrTimeZone::release(&raw mut tz)
            ))
        );
        // 18.b If the result of is_valid_time_zone_name(timeZone) is false, then
        // i. Throw a RangeError exception.
        if calendar.get().is_null() {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_object(
                        Isolate::factory(isolate),
                        MessageTemplate::InvalidTimeZone,
                        time_zone_obj,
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
        rt::scoped!(UniquePtrSimpleDateFormat, icu_date_format = UniquePtrSimpleDateFormat::new());
        // 35. Let hasExplicitFormatComponents be false.
        let mut explicit_format_components: i32 = 0; // The fields which are not undefined.
        // 36. For each row of Table 1, except the header row, do
        let mut has_hour_option = false;
        rt::object!(basic_string<i8>, skeleton = <basic_string<i8>>::construct());
        let range = get_pattern_data(hc);
        for item in rt::each(VectorPatternData::begin_const(range).__i, VectorPatternData::end_const(range).__i) {
            // Need to read fractionalSecondDigits before reading the timeZoneName
            if matches!((*item).property, DateTimeProperty::TimeZoneName) {
                // Let _value_ be ? GetNumberOption(options, "fractionalSecondDigits", 1,
                // 3, *undefined*). The *undefined* is represented by value 0 here.
                let mut fsd: i32 = 0;
                if !Maybe::<i32>::to(
                    &get_number_option(
                        isolate,
                        options,
                        DirectHandle::<String>::from_handle_internalized_string(
                            FactoryBase::<Factory>::fractional_second_digits_string::<Isolate>(
                                factory as *mut FactoryBase<Factory>,
                            ),
                        ),
                        1,
                        3,
                        0,
                    ),
                    &raw mut fsd,
                ) {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                if fsd > 0 {
                    explicit_format_components = BitFieldBool10U32::update::<
                        { BitFieldBool10U32::MASK_BOOL },
                        { BIT_FIELD_SHIFT_10 },
                        0,
                    >(explicit_format_components as u32, true) as i32;
                }
                // Convert fractionalSecondDigits to skeleton.
                let mut i: i32 = 0;
                while i < fsd {
                    <basic_string<i8>>::add_assign_i8(skeleton, b'S' as i8);
                    i += 1;
                }
            }
            // i. Let prop be the name given in the Property column of the row.
            // ii. Let value be ? GetOption(options, prop, "string", « the strings
            // given in the Values column of the row », undefined).
            //
            // We use the empty string as a sentinel for "undefined" since it won't
            // match anything in the map anyway.
            let mut found_value = basic_string_view::<i8, CharTraitsI8>::new();
            if !MaybeStringView::to_ptr_2(
                &get_string_option_string_view_string_view(
                    isolate,
                    options,
                    DirectHandle::<String>::from_handle(get_property_string(factory, (*item).property)),
                    service,
                    (*item).allowed_values,
                    (*item).allowed_values,
                    OptionalStringView::from_v(basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    }),
                ),
                &raw mut found_value,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if !found_value.empty() {
                // Record which fields are not undefined into explicit_format_components.
                if matches!((*item).property, DateTimeProperty::Hour) {
                    has_hour_option = true;
                }
                // iii. Set opt.[[<prop>]] to value.
                <basic_string<i8>>::add_assign(
                    skeleton,
                    &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::arrow(
                        &MapStringBasicStringConst::find_const_less::<basic_string_view<i8, CharTraitsI8>>(
                            &raw const (*item).map,
                            &raw const found_value,
                        ),
                    ))
                    .second,
                );
                // e. If value is not undefined, then
                // i. Set hasExplicitFormatComponents to true.
                explicit_format_components |= 1i32.wrapping_shl((*item).bit_shift as u32);
            }
        }
        // 29. Let matcher be ? GetOption(options, "formatMatcher", "string", «
        // "basic", "best fit" », "best fit").
        // We implement only best fit algorithm, but still need to check
        // if the formatMatcher values are in range.
        // c. Let matcher be ? GetOption(options, "formatMatcher", "string",
        //     «  "basic", "best fit" », "best fit").
        let maybe_format_matcher = get_string_option_string_view_format_matcher_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::format_matcher_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"best fit".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"basic".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<FormatMatcherOption, *const FormatMatcherOption>::from_array_arr::<2>(&array::<
                FormatMatcherOption,
                2,
            > {
                __elems: [FormatMatcherOption::BestFit, FormatMatcherOption::Basic],
            }),
            optional::<FormatMatcherOption>::from_v(FormatMatcherOption::BestFit),
        );
        maybe_return!(maybe_format_matcher, MaybeDirectHandle::<Self>::new());
        // TODO(ftang): uncomment the following line and handle format_matcher.
        // FormatMatcherOption format_matcher = maybe_format_matcher.from_just();

        // 32. Let dateStyle be ? GetOption(options, "dateStyle", "string", «
        // "full", "long", "medium", "short" », undefined).
        let maybe_date_style = get_string_option_string_view_date_time_style(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::date_style_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
                *const [basic_string_view<i8, CharTraitsI8>; 4],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"full".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"long".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"medium".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"short".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<DateTimeStyle, *const DateTimeStyle>::from_array_arr::<4>(&array::<DateTimeStyle, 4> {
                __elems: [DateTimeStyle::Full, DateTimeStyle::Long, DateTimeStyle::Medium, DateTimeStyle::Short],
            }),
            optional::<DateTimeStyle>::from_v(DateTimeStyle::Undefined),
        );
        maybe_return!(maybe_date_style, MaybeDirectHandle::<Self>::new());
        // 33. Set dateTimeFormat.[[DateStyle]] to dateStyle.
        let date_style = Maybe::<DateTimeStyle>::from_just(&raw const maybe_date_style);
        // 34. Let timeStyle be ? GetOption(options, "timeStyle", "string", «
        // "full", "long", "medium", "short" »).
        let maybe_time_style = get_string_option_string_view_date_time_style(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::time_style_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
                *const [basic_string_view<i8, CharTraitsI8>; 4],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"full".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"long".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"medium".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"short".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<DateTimeStyle, *const DateTimeStyle>::from_array_arr::<4>(&array::<DateTimeStyle, 4> {
                __elems: [DateTimeStyle::Full, DateTimeStyle::Long, DateTimeStyle::Medium, DateTimeStyle::Short],
            }),
            optional::<DateTimeStyle>::from_v(DateTimeStyle::Undefined),
        );
        maybe_return!(maybe_time_style, MaybeDirectHandle::<Self>::new());
        // 35. Set dateTimeFormat.[[TimeStyle]] to timeStyle.
        let time_style = Maybe::<DateTimeStyle>::from_just(&raw const maybe_time_style);
        // 36. If timeStyle is not undefined, then
        let mut date_time_format_hour_cycle = HourCycle::Undefined;
        if !matches!(time_style, DateTimeStyle::Undefined) {
            // a. Set dateTimeFormat.[[HourCycle]] to hc.
            date_time_format_hour_cycle = hc;
        }
        // 37. If dateStyle or timeStyle are not undefined, then
        if !matches!(date_style, DateTimeStyle::Undefined) || !matches!(time_style, DateTimeStyle::Undefined) {
            // a. If hasExplicitFormatComponents is true, then
            if explicit_format_components != 0 {
                // i. Throw a TypeError exception.
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_and_args_string_string_handle(
                            Isolate::factory(isolate),
                            MessageTemplate::Invalid,
                            Factory::new_string_from_static_chars::<7>(
                                factory,
                                rt::literal(b"option\0"),
                                AllocationType::Young,
                            ),
                            Factory::new_string_from_static_chars::<7>(
                                factory,
                                rt::literal(b"option\0"),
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
            // b. If required is ~date~ and timeStyle is not *undefined*, then
            if matches!(required, RequiredOption::Date) && !matches!(time_style, DateTimeStyle::Undefined) {
                // i. Throw a *TypeError* exception.
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_and_args_internalized_string_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Invalid,
                            Factory::new_string_from_static_chars::<7>(
                                factory,
                                rt::literal(b"option\0"),
                                AllocationType::Young,
                            ),
                            FactoryBase::<Factory>::time_style_string::<Isolate>(factory as *mut FactoryBase<Factory>),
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
            // c. If required is ~time~ and dateStyle is not *undefined*, then
            if matches!(required, RequiredOption::Time) && !matches!(date_style, DateTimeStyle::Undefined) {
                // i. Throw a *TypeError* exception.
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_and_args_internalized_string_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Invalid,
                            Factory::new_string_from_static_chars::<7>(
                                factory,
                                rt::literal(b"option\0"),
                                AllocationType::Young,
                            ),
                            FactoryBase::<Factory>::date_style_string::<Isolate>(factory as *mut FactoryBase<Factory>),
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
            // b. Let pattern be DateTimeStylePattern(dateStyle, timeStyle,
            // dataLocaleData, hc).
            Isolate::count_usage(isolate, UseCounterFeature::DateTimeFormatDateTimeStyle);
            UniquePtrSimpleDateFormat::assign_move::<(), ()>(
                &raw mut icu_date_format,
                &mut rt::scoped(date_time_style_pattern(
                    date_style,
                    time_style,
                    icu_locale,
                    date_time_format_hour_cycle,
                    generator.get(),
                ))
                .0,
            );
            if icu_date_format.get().is_null() {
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
        } else {
            // a. Let needDefaults be *true*.
            let mut need_defaults = true;
            // b. If required is ~date~ or ~any~, then
            if matches!(required, RequiredOption::Date | RequiredOption::Any) {
                // 1. For each property name prop of << *"weekday"*, *"year"*, *"month"*,
                // *"day"* >>, do
                //    1. Let value be formatOptions.[[<prop>]].
                //    1. If value is not *undefined*, let needDefaults be *false*.

                need_defaults &=
                    !BitFieldBool3U32::decode::<{ BitFieldBool3U32::MASK_BOOL }>(explicit_format_components as u32);
                need_defaults &=
                    !BitFieldBool1U32::decode::<{ BitFieldBool1U32::MASK_BOOL }>(explicit_format_components as u32);
                need_defaults &=
                    !BitFieldBool2U32::decode::<{ BitFieldBool2U32::MASK_BOOL }>(explicit_format_components as u32);
                need_defaults &=
                    !BitFieldBool4U32::decode::<{ BitFieldBool4U32::MASK_BOOL }>(explicit_format_components as u32);
            }
            // c. If required is ~time~ or ~any~, then
            if matches!(required, RequiredOption::Time | RequiredOption::Any) {
                // 1. For each property name prop of &laquo; *"dayPeriod"*, *"hour"*,
                // *"minute"*, *"second"*, *"fractionalSecondDigits"* &raquo;, do
                //    1. Let value be formatOptions.[[&lt;_prop_&gt;]].
                //    1. If value is not *undefined*, let _needDefaults_ be *false*.
                need_defaults &=
                    !BitFieldBool5U32::decode::<{ BitFieldBool5U32::MASK_BOOL }>(explicit_format_components as u32);
                need_defaults &=
                    !BitFieldBool6U32::decode::<{ BitFieldBool6U32::MASK_BOOL }>(explicit_format_components as u32);
                need_defaults &=
                    !BitFieldBool7U32::decode::<{ BitFieldBool7U32::MASK_BOOL }>(explicit_format_components as u32);
                need_defaults &=
                    !BitFieldBool8U32::decode::<{ BitFieldBool8U32::MASK_BOOL }>(explicit_format_components as u32);
                need_defaults &=
                    !BitFieldBool10U32::decode::<{ BitFieldBool10U32::MASK_BOOL }>(explicit_format_components as u32);
            }
            // 1. If needDefaults is *true* and _defaults_ is either ~date~ or ~all~,
            // then
            if need_defaults && matches!(defaults, DefaultsOption::Date | DefaultsOption::All) {
                // 1. For each property name prop of <<*"year"*, *"month"*, *"day"* >>, do
                // 1. Set formatOptions.[[<<prop>>]] to *"numeric"*.
                <basic_string<i8>>::add_assign_2(skeleton, c"yMd".as_ptr());
            }
            // 1. If _needDefaults_ is *true* and defaults is either ~time~ or ~all~,
            // then
            if need_defaults && matches!(defaults, DefaultsOption::Time | DefaultsOption::All) {
                // 1. For each property name prop of << *"hour"*, *"minute"*, *"second"*
                // >>, do
                // 1. Set _formatOptions_.[[<<prop>>]] to *"numeric"*.
                // See
                // https://unicode.org/reports/tr35/tr35.html#UnicodeHourCycleIdentifier
                match hc {
                    HourCycle::H12 => {
                        <basic_string<i8>>::add_assign_2(skeleton, c"hms".as_ptr());
                    }
                    HourCycle::H23 | HourCycle::Undefined => {
                        <basic_string<i8>>::add_assign_2(skeleton, c"Hms".as_ptr());
                    }
                    HourCycle::H11 => {
                        <basic_string<i8>>::add_assign_2(skeleton, c"Kms".as_ptr());
                    }
                    HourCycle::H24 => {
                        <basic_string<i8>>::add_assign_2(skeleton, c"kms".as_ptr());
                    }
                }
            }
            // e. If dateTimeFormat.[[Hour]] is not undefined, then
            if has_hour_option {
                // v. Set dateTimeFormat.[[HourCycle]] to hc.
                date_time_format_hour_cycle = hc;
            } else {
                // f. Else,
                // Set dateTimeFormat.[[HourCycle]] to undefined.
                date_time_format_hour_cycle = HourCycle::Undefined;
            }
            rt::object!(UnicodeString, skeleton_ustr = construct_from_str_2(<basic_string<i8>>::c_str(skeleton)));
            UniquePtrSimpleDateFormat::assign_move::<(), ()>(
                &raw mut icu_date_format,
                &mut rt::scoped(create_icu_date_format_from_cache(
                    icu_locale,
                    skeleton_ustr,
                    generator.get(),
                    date_time_format_hour_cycle,
                ))
                .0,
            );
            if icu_date_format.get().is_null() {
                // Remove extensions and try again.
                {
                    rt::temp!(t, Locale);
                    construct_with_language(
                        t.p(),
                        get_base_name(icu_locale),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                    );
                    assign_move(icu_locale, t.live());
                }
                UniquePtrSimpleDateFormat::assign_move::<(), ()>(
                    &raw mut icu_date_format,
                    &mut rt::scoped(create_icu_date_format_from_cache(
                        icu_locale,
                        skeleton_ustr,
                        generator.get(),
                        date_time_format_hour_cycle,
                    ))
                    .0,
                );
                if icu_date_format.get().is_null() {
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
        }
        // The creation of Calendar depends on timeZone so we have to put 13 after 17.
        // Also icu_date_format is not created until here.
        // 13. Set dateTimeFormat.[[Calendar]] to r.[[ca]].
        let object = icu_date_format.arrow();
        ((**(object as *const *const SimpleDateFormatVtable)).adopt_calendar)(
            object,
            UniquePtrCalendar::release(&raw mut calendar),
        );
        // 12.1.1 InitializeDateTimeFormat ( dateTimeFormat, locales, options )
        //
        // Steps 8-9 set opt.[[hc]] to value *other than undefined*
        // if "hour12" is set or "hourCycle" is set in the option.
        //
        // 9.2.6 resolve_locale (... )
        // Step 8.h / 8.i and 8.k
        //
        // An hour12 option always overrides an hourCycle option.
        // Additionally hour12 and hourCycle both clear out any existing Unicode
        // extension key in the input locale.
        //
        // See details in https://github.com/tc39/test262/pull/2035
        if Maybe::<bool>::from_just(&raw const maybe_get_hour12)
            || !matches!(Maybe::<HourCycle>::from_just(&raw const maybe_hour_cycle), HourCycle::Undefined)
        {
            let hc_extension_it =
                MapStringBasicStringString::find_less::<[i8; 3]>(&raw mut (*r).extensions, rt::literal(b"hc\0"));
            if ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(hc_extension_it, MapStringBasicStringString::end_4(&raw mut (*r).extensions))
            {
                if {
                    rt::temp!(t, basic_string<i8>);
                    date_time_format_hour_cycle
                        != to_hour_cycle({
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                <basic_string<i8>>::c_str(
                                    &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(
                                        &raw const hc_extension_it,
                                    ))
                                    .second,
                                ),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        })
                } {
                    // Remove -hc- if it does not agree with what we used.
                    status = U_ZERO_ERROR;
                    set_unicode_keyword_value(
                        resolved_locale,
                        {
                            rt::local!(StringPiece, v = construct_from_str(c"hc".as_ptr()));
                            *v
                        },
                        StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                        &raw mut status,
                    );
                }
            }
        }
        rt::object!(Maybe<basic_string<i8>>, maybe_locale_str = Intl::to_language_tag(resolved_locale));
        if Maybe::<basic_string<i8>>::is_empty_2(maybe_locale_str) {
            return MaybeDirectHandle::<Self>::new();
        }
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
        let managed_locale = Managed::<Locale>::from(
            isolate,
            0,
            <shared_ptr<Locale>>::with_p::<UniquePtrLocale, Locale, shared_ptr_shared_ptr_default_delete<Locale, Locale>>(
                clone_const(icu_locale),
            ),
            AllocationType::Young,
        );
        let managed_format = Managed::<SimpleDateFormat>::from(
            isolate,
            0,
            <shared_ptr<SimpleDateFormat>>::from_unique_ptr(&raw mut icu_date_format),
            AllocationType::Young,
        );
        let managed_interval_format = Managed::<DateIntervalFormat>::from(
            isolate,
            0,
            <shared_ptr<DateIntervalFormat>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            AllocationType::Young,
        );
        // Now all properties are ready, so we can allocate the result object.
        let date_time_format =
            DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
                Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map),
            ));
        Self::set_flags(date_time_format.arrow().arrow().arrow(), JSDateTimeFormatFlags::new(0));
        if !matches!(date_style, DateTimeStyle::Undefined) {
            Self::set_date_style(date_time_format.arrow().arrow().arrow(), date_style);
        }
        if !matches!(time_style, DateTimeStyle::Undefined) {
            Self::set_time_style(date_time_format.arrow().arrow().arrow(), time_style);
        }
        Self::set_hour_cycle(date_time_format.arrow().arrow().arrow(), date_time_format_hour_cycle);
        Self::set_has_to_locale_string_time_zone(
            date_time_format.arrow().arrow().arrow(),
            !to_locale_string_time_zone.is_empty(),
        );
        Self::set_explicit_components_in_options(date_time_format.arrow().arrow().arrow(), explicit_format_components);
        Self::set_locale(
            date_time_format.arrow().arrow().arrow(),
            locale_str.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_locale(
            date_time_format.arrow().arrow().arrow(),
            managed_locale.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_simple_date_format(
            date_time_format.arrow().arrow().arrow(),
            managed_format.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_date_interval_format(
            date_time_format.arrow().arrow().arrow(),
            managed_interval_format.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(date_time_format)
    }
}

pub static GENERATOR_CACHE: rt::Global<LazyInstanceImplDateTimePatternGeneratorCache> = rt::Global::zeroed();

/// The list comes from third_party/icu/source/i18n/unicode/udat.h.
/// They're mapped to date_time_format components listed at
/// https://tc39.es/ecma402/#sec-datetimeformat-abstracts .
pub unsafe fn icu_date_field_id_to_date_type(field_id: i32, isolate: *mut Isolate) -> DirectHandle<String> {
    match field_id as UDateFormatField {
        4294967295 => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::literal_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_YEAR_FIELD | UDAT_EXTENDED_YEAR_FIELD | UDAT_YEAR_WOY_FIELD => {
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::year_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        }
        UDAT_YEAR_NAME_FIELD => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::year_name_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_MONTH_FIELD | UDAT_STANDALONE_MONTH_FIELD => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::month_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_DATE_FIELD => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::day_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_HOUR_OF_DAY1_FIELD | UDAT_HOUR_OF_DAY0_FIELD | UDAT_HOUR1_FIELD | UDAT_HOUR0_FIELD => {
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::hour_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        }
        UDAT_MINUTE_FIELD => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::minute_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_SECOND_FIELD => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::second_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_DAY_OF_WEEK_FIELD | UDAT_DOW_LOCAL_FIELD | UDAT_STANDALONE_DAY_FIELD => {
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::weekday_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        }
        UDAT_AM_PM_FIELD | UDAT_AM_PM_MIDNIGHT_NOON_FIELD | UDAT_FLEXIBLE_DAY_PERIOD_FIELD => {
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::day_period_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        }
        UDAT_TIMEZONE_FIELD
        | UDAT_TIMEZONE_RFC_FIELD
        | UDAT_TIMEZONE_GENERIC_FIELD
        | UDAT_TIMEZONE_SPECIAL_FIELD
        | UDAT_TIMEZONE_LOCALIZED_GMT_OFFSET_FIELD
        | UDAT_TIMEZONE_ISO_FIELD
        | UDAT_TIMEZONE_ISO_LOCAL_FIELD => {
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::time_zone_name_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        }
        UDAT_ERA_FIELD => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::era_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_FRACTIONAL_SECOND_FIELD => {
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::fractional_second_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        }
        UDAT_RELATED_YEAR_FIELD => {
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::related_year_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        }
        _ => {
            // Other UDAT_*_FIELD's cannot show up because there is no way to specify
            // them via options of Intl.date_time_format.
            unreachable!()
        }
    }
}

pub unsafe fn format_milliseconds_by_kind_to_array(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    value: DirectHandle<Object>,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    rt::object!(FieldPositionIterator, fp_iter = construct_7());
    let mut status = U_ZERO_ERROR;
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
            JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
        )
    );
    rt::object!(optional_2<UnicodeString, OptionalMoveBaseUnicodeString>, formatted = call_icu_format(ManagedPtr::<SimpleDateFormat>::deref(&raw mut icu_date_format), JSDateTimeFormat::explicit_components_in_options(date_time_format.arrow().arrow().arrow()), kind, JSDateTimeFormat::date_style(date_time_format.arrow().arrow().arrow()), JSDateTimeFormat::time_style(date_time_format.arrow().arrow().arrow()), JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.arrow().arrow().arrow()), is_plain, x, fp_iter, &raw mut status));
    if u_failure(status) != 0 {
        throw_new_error_2!(isolate);
    }
    if !OptionalStorageBaseUnicodeString::has_value_2(formatted as *const OptionalStorageBaseUnicodeString) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidArgumentForTemporal,
                    value,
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
    {
        rt::temp!(t, FieldPositionIterator);
        field_position_iterator_to_array(
            isolate,
            optional_2::<UnicodeString, OptionalMoveBaseUnicodeString>::value_mut_2(formatted),
            {
                construct_copy_field_position_iterator(t.p(), fp_iter);
                t.live()
            },
            output_source,
        )
    }
}

pub unsafe fn format_milliseconds_by_kind_to_array_output_source(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    value: DirectHandle<Object>,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
) -> MaybeDirectHandle<JSArray> {
    format_milliseconds_by_kind_to_array(isolate, date_time_format, value, kind, is_plain, x, true)
}

pub unsafe fn format_to_parts_with_temporal_support(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    x: DirectHandle<Object>,
    output_source: bool,
    method_name: *const i8,
) -> MaybeDirectHandle<JSArray> {
    // 1. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::to_ptr_2(
        &handle_date_time_value(isolate, date_time_format, x, method_name),
        &raw mut x_record,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    format_milliseconds_by_kind_to_array(
        isolate,
        date_time_format,
        x,
        x_record.kind,
        x_record.is_plain,
        x_record.epoch_milliseconds,
        output_source,
    )
}

pub unsafe fn format_milliseconds_to_array(
    isolate: *mut Isolate,
    format: *const SimpleDateFormat,
    value: f64,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    rt::object!(formatted = UnicodeString::construct());
    rt::object!(FieldPositionIterator, fp_iter = construct_7());
    let mut status = U_ZERO_ERROR;
    format_with_pos_iter(format as *const DateFormat, value, formatted, fp_iter, &raw mut status);
    if u_failure(status) != 0 {
        throw_new_error_2!(isolate);
    }
    {
        rt::temp!(t, FieldPositionIterator);
        construct_copy_field_position_iterator(t.p(), fp_iter);
        field_position_iterator_to_array(isolate, formatted, t.live(), output_source)
    }
}

pub unsafe fn format_milliseconds_to_array_output_source(
    isolate: *mut Isolate,
    format: *const SimpleDateFormat,
    value: f64,
) -> MaybeDirectHandle<JSArray> {
    format_milliseconds_to_array(isolate, format, value, true)
}

impl JSDateTimeFormat {
    /// https://tc39.es/ecma402/#sec-Intl.DateTimeFormat.prototype.formatToParts
    pub unsafe fn format_to_parts(
        isolate: *mut Isolate,
        date_time_format: DirectHandle<Self>,
        mut x: DirectHandle<Object>,
        output_source: bool,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSArray> {
        let factory = Isolate::factory(isolate);
        if (*V8_FLAGS.p()).harmony_temporal.to_bool() {
            return format_to_parts_with_temporal_support(isolate, date_time_format, x, output_source, method_name);
        }
        if is_undefined_object(x.deref_object()) {
            x = DirectHandle::<Object>::from_direct_handle_number(FactoryBase::<Factory>::new_number_from_int64::<
                Isolate,
                { AllocationType::Young as u8 },
            >(
                factory as *mut FactoryBase<Factory>,
                JSDate::current_time_value(isolate),
            ));
        } else if !Object::to_number_object_direct_handle(isolate, x).to_object(&raw mut x) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut date_value = Object::number_value_object(x.deref_object());
        if !DateCache::try_time_clip(&raw mut date_value) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidTimeValue)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        format_milliseconds_to_array(
            isolate,
            ManagedPtr::<SimpleDateFormat>::deref(
                &mut rt::scoped(Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
                    Self::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow(),
                ))
                .0,
            ),
            date_value,
            output_source,
        )
    }
}

pub unsafe fn field_position_iterator_to_array(
    isolate: *mut Isolate,
    formatted: *const UnicodeString,
    fp_iter: *mut FieldPositionIterator,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    rt::scoped!(FieldPosition, fp = FieldPosition::new());
    let result = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
        factory,
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    let length = UnicodeString::length(formatted);
    if length == 0 {
        return MaybeDirectHandle::from_direct_handle(result);
    }
    let mut index: i32 = 0;
    let mut previous_end_pos: i32 = 0;
    let mut substring = DirectHandle::<String>::new();
    while next_with_fp(fp_iter, &raw mut fp) != 0 {
        let begin_pos = FieldPosition::get_begin_index(&raw const fp);
        let end_pos = FieldPosition::get_end_index(&raw const fp);
        if previous_end_pos < begin_pos {
            if !Intl::to_string_with_begin(isolate, formatted, previous_end_pos, begin_pos).to(&raw mut substring) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if output_source {
                Intl::add_element_with_additional_property_name(
                    isolate,
                    result,
                    index as u32,
                    icu_date_field_id_to_date_type(-1, isolate),
                    substring,
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::source_string::<
                        Isolate,
                    >(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>)),
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::shared_string::<
                        Isolate,
                    >(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>)),
                );
            } else {
                Intl::add_element(
                    isolate,
                    result,
                    index as u32,
                    icu_date_field_id_to_date_type(-1, isolate),
                    substring,
                );
            }
            index = index.wrapping_add(1);
        }
        if !Intl::to_string_with_begin(isolate, formatted, begin_pos, end_pos).to(&raw mut substring) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if output_source {
            Intl::add_element_with_additional_property_name(
                isolate,
                result,
                index as u32,
                icu_date_field_id_to_date_type(FieldPosition::get_field(&raw const fp), isolate),
                substring,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::source_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::shared_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            );
        } else {
            Intl::add_element(
                isolate,
                result,
                index as u32,
                icu_date_field_id_to_date_type(FieldPosition::get_field(&raw const fp), isolate),
                substring,
            );
        }
        previous_end_pos = end_pos;
        index = index.wrapping_add(1);
    }
    if previous_end_pos < length {
        if !Intl::to_string_with_begin(isolate, formatted, previous_end_pos, length).to(&raw mut substring) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if output_source {
            Intl::add_element_with_additional_property_name(
                isolate,
                result,
                index as u32,
                icu_date_field_id_to_date_type(-1, isolate),
                substring,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::source_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::shared_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            );
        } else {
            Intl::add_element(isolate, result, index as u32, icu_date_field_id_to_date_type(-1, isolate), substring);
        }
    }
    JSObject::validate_elements(isolate, <Tagged<JSObject>>::from_tagged::<JSArray>(result.deref()));
    MaybeDirectHandle::from_direct_handle(result)
}

impl JSDateTimeFormat {
    pub unsafe fn get_available_locales() -> *const SetStringString { Intl::get_available_locales_for_date_format() }

    pub unsafe fn hour_cycle_as_string(this: *const Self, isolate: *mut Isolate) -> Handle<String> {
        match Self::hour_cycle(this) {
            HourCycle::Undefined => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
            HourCycle::H11 => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::h11_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
            HourCycle::H12 => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::h12_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
            HourCycle::H23 => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::h23_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
            HourCycle::H24 => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::h24_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
        }
    }
}

pub unsafe fn add_part_for_format_range(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    string: *const UnicodeString,
    index: i32,
    field: i32,
    start: i32,
    end: i32,
    tracker: *const FormatRangeSourceTracker,
) -> Maybe<bool> {
    let mut substring = DirectHandle::<String>::new();
    assign_return_on_exception_3!(&raw mut substring, Intl::to_string_with_begin(isolate, string, start, end));
    Intl::add_element_with_additional_property_name(
        isolate,
        array,
        index as u32,
        icu_date_field_id_to_date_type(field, isolate),
        substring,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::source_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        Intl::source_string(isolate, FormatRangeSourceTracker::get_source(tracker, start, end)),
    );
    just_move::<bool>(true)
}

/// If this function return a value, it could be a throw of type_error, or normal
/// formatted string. If it return a nullopt the caller should call the fallback
/// function.
pub unsafe fn formatted_to_string(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
) -> optional<MaybeDirectHandle<String>> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((**(formatted as *const *const FormattedValueVtable)).to_string)(result, formatted, &raw mut status);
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
        return optional::from_v_null_maybe_type(NULL_MAYBE);
    }
    rt::object!(ConstrainedFieldPosition, cfpos = construct_6());
    while ((**(formatted as *const *const FormattedValueVtable)).next_position)(formatted, cfpos, &raw mut status) != 0
    {
        if ConstrainedFieldPosition::get_category(cfpos) == UFIELD_CATEGORY_DATE_INTERVAL_SPAN as i32 {
            return {
                rt::temp!(t, UnicodeString);
                replace_unicode_spaces(t.p(), result);
                optional::<MaybeDirectHandle<String>>::from_v_6::<MaybeHandle<String>, String>(Intl::to_string(
                    isolate,
                    t.live(),
                ))
            };
        }
    }
    optional::from_nullopt_t(NULLOPT)
}

/// A helper function to convert the FormattedDateInterval to a
/// MaybeHandle<JSArray> for the implementation of formatRangeToParts.
/// If this function return a value, it could be a throw of type_error, or normal
/// formatted parts in JSArray. If it return a nullopt the caller should call
/// the fallback function.
pub unsafe fn formatted_date_interval_to_js_array(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
) -> optional<MaybeDirectHandle<JSArray>> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((**(formatted as *const *const FormattedValueVtable)).to_string)(result, formatted, &raw mut status);
    let _result = rt::guard(result);
    {
        rt::temp!(t, UnicodeString);
        replace_unicode_spaces(t.p(), result);
        assign_move_unicode_string(result, t.live());
    }
    let factory = Isolate::factory(isolate);
    let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
        factory,
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    rt::object!(ConstrainedFieldPosition, cfpos = construct_6());
    let mut index: i32 = 0;
    let mut previous_end_pos: i32 = 0;
    rt::local!(tracker = FormatRangeSourceTracker::construct());
    let mut output_range = false;
    while ((**(formatted as *const *const FormattedValueVtable)).next_position)(formatted, cfpos, &raw mut status) != 0
    {
        let category = ConstrainedFieldPosition::get_category(cfpos);
        let field = ConstrainedFieldPosition::get_field(cfpos);
        let start = ConstrainedFieldPosition::get_start(cfpos);
        let limit = ConstrainedFieldPosition::get_limit(cfpos);
        if category == UFIELD_CATEGORY_DATE_INTERVAL_SPAN as i32 {
            output_range = true;
            FormatRangeSourceTracker::add(tracker, field, start, limit);
        } else {
            if start > previous_end_pos {
                // Add "literal" from the previous end position to the start if
                // necessary.
                let maybe_added =
                    add_part_for_format_range(isolate, array, result, index, -1, previous_end_pos, start, tracker);
                maybe_return!(
                    maybe_added,
                    optional::<MaybeDirectHandle<JSArray>>::from_v_6::<Handle<JSArray>, JSArray>(
                        Handle::<JSArray>::new()
                    )
                );
                previous_end_pos = start;
                index = index.wrapping_add(1);
            }
            let maybe_added = add_part_for_format_range(isolate, array, result, index, field, start, limit, tracker);
            maybe_return!(
                maybe_added,
                optional::<MaybeDirectHandle<JSArray>>::from_v_6::<Handle<JSArray>, JSArray>(Handle::<JSArray>::new())
            );
            previous_end_pos = limit;
            index = index.wrapping_add(1);
        }
    }
    let end = UnicodeString::length(result);
    // Add "literal" in the end if necessary.
    if end > previous_end_pos {
        let maybe_added = add_part_for_format_range(isolate, array, result, index, -1, previous_end_pos, end, tracker);
        maybe_return!(
            maybe_added,
            optional::<MaybeDirectHandle<JSArray>>::from_v_6::<Handle<JSArray>, JSArray>(Handle::<JSArray>::new())
        );
    }
    if u_failure(status) != 0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional::from_v_null_maybe_type(NULL_MAYBE);
    }
    JSObject::validate_elements(isolate, <Tagged<JSObject>>::from_tagged::<JSArray>(array.deref()));
    if output_range {
        return optional::<MaybeDirectHandle<JSArray>>::from_v_6::<DirectHandle<JSArray>, JSArray>(array);
    }
    optional::from_nullopt_t(NULLOPT)
}

/// https://tc39.es/ecma262/#sec-partitiondatetimerangepattern
pub unsafe fn partition_date_time_range_pattern_js_array(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x: f64,
    mut y: f64,
    method_name: *const i8,
) -> optional<MaybeDirectHandle<JSArray>> {
    // 1. Let x be TimeClip(x).
    // 2. If x is NaN, throw a RangeError exception.
    if !DateCache::try_time_clip(&raw mut x) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidTimeValue)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional::from_v_null_maybe_type(NULL_MAYBE);
    }
    // 3. Let y be TimeClip(y).
    // 4. If y is NaN, throw a RangeError exception.
    if !DateCache::try_time_clip(&raw mut y) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidTimeValue)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional::from_v_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        UniquePtrDateIntervalFormat,
        format = lazy_create_date_interval_format(
            isolate,
            date_time_format,
            PatternKind::Date,
            JSDateTimeFormat::date_style(date_time_format.arrow().arrow().arrow()),
            JSDateTimeFormat::time_style(date_time_format.arrow().arrow().arrow()),
            JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.arrow().arrow().arrow())
        )
    );
    if format.get().is_null() {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional::from_v_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        date_format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
            JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
        )
    );
    let object = ManagedPtr::<SimpleDateFormat>::arrow(&raw mut date_format) as *const DateFormat;
    let calendar: *const calendar::Calendar = ((**(object as *const *const DateFormatVtable)).get_calendar)(object);
    // is_plain is false since this is a non-Temporal codepath
    call_icu_format_range_js_array(isolate, date_time_format, format.get(), calendar, /* is_plain */ false, x, y)
}

pub unsafe fn partition_date_time_range_pattern_string(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x: f64,
    mut y: f64,
    method_name: *const i8,
) -> optional<MaybeDirectHandle<String>> {
    // 1. Let x be TimeClip(x).
    // 2. If x is NaN, throw a RangeError exception.
    if !DateCache::try_time_clip(&raw mut x) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidTimeValue)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional::from_v_null_maybe_type(NULL_MAYBE);
    }
    // 3. Let y be TimeClip(y).
    // 4. If y is NaN, throw a RangeError exception.
    if !DateCache::try_time_clip(&raw mut y) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidTimeValue)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional::from_v_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        UniquePtrDateIntervalFormat,
        format = lazy_create_date_interval_format(
            isolate,
            date_time_format,
            PatternKind::Date,
            JSDateTimeFormat::date_style(date_time_format.arrow().arrow().arrow()),
            JSDateTimeFormat::time_style(date_time_format.arrow().arrow().arrow()),
            JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.arrow().arrow().arrow())
        )
    );
    if format.get().is_null() {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional::from_v_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        date_format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
            JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
        )
    );
    let object = ManagedPtr::<SimpleDateFormat>::arrow(&raw mut date_format) as *const DateFormat;
    let calendar: *const calendar::Calendar = ((**(object as *const *const DateFormatVtable)).get_calendar)(object);
    // is_plain is false since this is a non-Temporal codepath
    call_icu_format_range_string(isolate, date_time_format, format.get(), calendar, /* is_plain */ false, x, y)
}

/// The shared code between formatRange and formatRangeToParts
pub unsafe fn call_icu_format_range_js_array(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    format: *const DateIntervalFormat,
    calendar: *const calendar::Calendar,
    is_plain: bool,
    x: f64,
    y: f64,
) -> optional<MaybeDirectHandle<JSArray>> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(
        UniquePtrCalendar,
        c1 = UniquePtrCalendar::with_p(((**(calendar as *const *const CalendarVtable)).clone)(calendar))
    );
    rt::scoped!(
        UniquePtrCalendar,
        c2 = UniquePtrCalendar::with_p(((**(calendar as *const *const CalendarVtable)).clone)(calendar))
    );
    calendar::Calendar::set_time(c1.arrow(), x, &raw mut status);
    calendar::Calendar::set_time(c2.arrow(), y, &raw mut status);
    if is_plain {
        // 12. If isPlain is true, let timeZone be "+00:00"; else let timeZone be
        // dateTimeFormat.[[TimeZone]].

        set_time_zone(c1.arrow(), get_gmt());
        set_time_zone(c2.arrow(), get_gmt());
    }
    // We need to format by Calendar because we need the Gregorian change
    // adjustment already in the SimpleDateFormat to set the correct value of date
    // older than Oct 15, 1582.
    rt::object!(FormattedDateInterval, formatted = format_to_value(format, c1.deref(), c2.deref(), &raw mut status));
    if u_failure(status) != 0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional::from_v_null_maybe_type(NULL_MAYBE);
    }
    formatted_date_interval_to_js_array(isolate, formatted as *const FormattedValue)
}

pub unsafe fn call_icu_format_range_string(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    format: *const DateIntervalFormat,
    calendar: *const calendar::Calendar,
    is_plain: bool,
    x: f64,
    y: f64,
) -> optional<MaybeDirectHandle<String>> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(
        UniquePtrCalendar,
        c1 = UniquePtrCalendar::with_p(((**(calendar as *const *const CalendarVtable)).clone)(calendar))
    );
    rt::scoped!(
        UniquePtrCalendar,
        c2 = UniquePtrCalendar::with_p(((**(calendar as *const *const CalendarVtable)).clone)(calendar))
    );
    calendar::Calendar::set_time(c1.arrow(), x, &raw mut status);
    calendar::Calendar::set_time(c2.arrow(), y, &raw mut status);
    if is_plain {
        // 12. If isPlain is true, let timeZone be "+00:00"; else let timeZone be
        // dateTimeFormat.[[TimeZone]].

        set_time_zone(c1.arrow(), get_gmt());
        set_time_zone(c2.arrow(), get_gmt());
    }
    // We need to format by Calendar because we need the Gregorian change
    // adjustment already in the SimpleDateFormat to set the correct value of date
    // older than Oct 15, 1582.
    rt::object!(FormattedDateInterval, formatted = format_to_value(format, c1.deref(), c2.deref(), &raw mut status));
    if u_failure(status) != 0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional::from_v_null_maybe_type(NULL_MAYBE);
    }
    formatted_to_string(isolate, formatted as *const FormattedValue)
}

pub unsafe fn format_range_common_with_temporal_support_js_array(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object>,
    mut y_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSArray> {
    let x_is_temporal = is_temporal_object(x_obj);
    let y_is_temporal = is_temporal_object(y_obj);
    // These steps come from formatRange/formatRangeToParts

    // 4. Let x be ?ToDateTimeFormattable(startDate).
    if !x_is_temporal {
        if !Object::to_number_object_direct_handle(isolate, x_obj).to_object(&raw mut x_obj) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
    }
    // 4. Let y be ?ToDateTimeFormattable(startDate).
    if !y_is_temporal {
        if !Object::to_number_object_direct_handle(isolate, y_obj).to_object(&raw mut y_obj) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
    }
    // 5. If either of ! IsTemporalObject(x) or ! IsTemporalObject(y) is true,
    // then
    if x_is_temporal || y_is_temporal {
        // a. If ! SameTemporalType(x, y) is false, throw a TypeError exception.
        if !same_temporal_type(x_obj, y_obj) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_object(
                        Isolate::factory(isolate),
                        MessageTemplate::InvalidArgumentForTemporal,
                        y_obj,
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
    }
    // 6. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::to_ptr_2(
        &handle_date_time_value(isolate, date_time_format, x_obj, method_name),
        &raw mut x_record,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 7. Let y be ? HandleDateTimeValue(dateTimeFormat, y).
    let mut y_record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::to_ptr_2(
        &handle_date_time_value(isolate, date_time_format, y_obj, method_name),
        &raw mut y_record,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        UniquePtrDateIntervalFormat,
        format = lazy_create_date_interval_format(
            isolate,
            date_time_format,
            x_record.kind,
            JSDateTimeFormat::date_style(date_time_format.arrow().arrow().arrow()),
            JSDateTimeFormat::time_style(date_time_format.arrow().arrow().arrow()),
            JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.arrow().arrow().arrow())
        )
    );
    if format.get().is_null() {
        throw_new_error_2!(isolate);
    }
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
            JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
        )
    );
    // 17. Assert: xFormatRecord.[[IsPlain]] = yFormatRecord.[[IsPlain]].
    let mut result = call_icu_format_range_js_array(
        isolate,
        date_time_format,
        format.get(),
        {
            let object = ManagedPtr::<SimpleDateFormat>::arrow(&raw mut icu_date_format) as *const DateFormat;
            ((**(object as *const *const DateFormatVtable)).get_calendar)(object)
        },
        x_record.is_plain,
        x_record.epoch_milliseconds,
        y_record.epoch_milliseconds,
    );
    if result.base.base.base.base.base.has_value() {
        return *optional::<MaybeDirectHandle<JSArray>>::deref_mut(&raw mut result);
    }
    format_milliseconds_by_kind_to_array_output_source(
        isolate,
        date_time_format,
        x_obj,
        x_record.kind,
        x_record.is_plain,
        x_record.epoch_milliseconds,
    )
}

pub unsafe fn format_range_common_with_temporal_support_string(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object>,
    mut y_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<String> {
    let x_is_temporal = is_temporal_object(x_obj);
    let y_is_temporal = is_temporal_object(y_obj);
    // These steps come from formatRange/formatRangeToParts

    // 4. Let x be ?ToDateTimeFormattable(startDate).
    if !x_is_temporal {
        if !Object::to_number_object_direct_handle(isolate, x_obj).to_object(&raw mut x_obj) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
    }
    // 4. Let y be ?ToDateTimeFormattable(startDate).
    if !y_is_temporal {
        if !Object::to_number_object_direct_handle(isolate, y_obj).to_object(&raw mut y_obj) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
    }
    // 5. If either of ! IsTemporalObject(x) or ! IsTemporalObject(y) is true,
    // then
    if x_is_temporal || y_is_temporal {
        // a. If ! SameTemporalType(x, y) is false, throw a TypeError exception.
        if !same_temporal_type(x_obj, y_obj) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_object(
                        Isolate::factory(isolate),
                        MessageTemplate::InvalidArgumentForTemporal,
                        y_obj,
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
    }
    // 6. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::to_ptr_2(
        &handle_date_time_value(isolate, date_time_format, x_obj, method_name),
        &raw mut x_record,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 7. Let y be ? HandleDateTimeValue(dateTimeFormat, y).
    let mut y_record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::to_ptr_2(
        &handle_date_time_value(isolate, date_time_format, y_obj, method_name),
        &raw mut y_record,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        UniquePtrDateIntervalFormat,
        format = lazy_create_date_interval_format(
            isolate,
            date_time_format,
            x_record.kind,
            JSDateTimeFormat::date_style(date_time_format.arrow().arrow().arrow()),
            JSDateTimeFormat::time_style(date_time_format.arrow().arrow().arrow()),
            JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.arrow().arrow().arrow())
        )
    );
    if format.get().is_null() {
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
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
            JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow()
        )
    );
    // 17. Assert: xFormatRecord.[[IsPlain]] = yFormatRecord.[[IsPlain]].
    let mut result = call_icu_format_range_string(
        isolate,
        date_time_format,
        format.get(),
        {
            let object = ManagedPtr::<SimpleDateFormat>::arrow(&raw mut icu_date_format) as *const DateFormat;
            ((**(object as *const *const DateFormatVtable)).get_calendar)(object)
        },
        x_record.is_plain,
        x_record.epoch_milliseconds,
        y_record.epoch_milliseconds,
    );
    if result.base.base.base.base.base.has_value() {
        return *optional::<MaybeDirectHandle<String>>::deref_mut(&raw mut result);
    }
    format_milliseconds_by_kind_to_string(
        isolate,
        date_time_format,
        x_obj,
        x_record.kind,
        x_record.is_plain,
        x_record.epoch_milliseconds,
    )
}

pub unsafe fn format_range_common_js_array(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object>,
    mut y_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSArray> {
    // 4. Let x be ? ToNumber(startDate).
    if !Object::to_number_object_direct_handle(isolate, x_obj).to_object(&raw mut x_obj) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let x = Object::number_value_object(x_obj.deref_object());
    // 5. Let y be ? ToNumber(endDate).
    if !Object::to_number_object_direct_handle(isolate, y_obj).to_object(&raw mut y_obj) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let y = Object::number_value_object(y_obj.deref_object());
    let mut result = partition_date_time_range_pattern_js_array(isolate, date_time_format, x, y, method_name);
    if result.base.base.base.base.base.has_value() {
        return *optional::<MaybeDirectHandle<JSArray>>::deref_mut(&raw mut result);
    }
    format_milliseconds_to_array_output_source(
        isolate,
        ManagedPtr::<SimpleDateFormat>::deref(
            &mut rt::scoped(Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
                JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow(),
            ))
            .0,
        ),
        x,
    )
}

pub unsafe fn format_range_common_string(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object>,
    mut y_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<String> {
    // 4. Let x be ? ToNumber(startDate).
    if !Object::to_number_object_direct_handle(isolate, x_obj).to_object(&raw mut x_obj) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let x = Object::number_value_object(x_obj.deref_object());
    // 5. Let y be ? ToNumber(endDate).
    if !Object::to_number_object_direct_handle(isolate, y_obj).to_object(&raw mut y_obj) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let y = Object::number_value_object(y_obj.deref_object());
    let mut result = partition_date_time_range_pattern_string(isolate, date_time_format, x, y, method_name);
    if result.base.base.base.base.base.has_value() {
        return *optional::<MaybeDirectHandle<String>>::deref_mut(&raw mut result);
    }
    format_date_time(
        isolate,
        ManagedPtr::<SimpleDateFormat>::deref(
            &mut rt::scoped(Managed::<SimpleDateFormat>::ptr::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(
                JSDateTimeFormat::icu_simple_date_format(date_time_format.arrow().arrow().arrow()).arrow(),
            ))
            .0,
        ),
        x,
    )
}

impl JSDateTimeFormat {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatRange
    pub unsafe fn format_range(
        isolate: *mut Isolate,
        date_time_format: DirectHandle<Self>,
        x: DirectHandle<Object>,
        y: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String> {
        // Track newer feature formatRange and formatRangeToParts.
        Isolate::count_usage(isolate, UseCounterFeature::DateTimeFormatRange);
        if (*V8_FLAGS.p()).harmony_temporal.to_bool() {
            // For Temporal enable support.
            return format_range_common_with_temporal_support_string(isolate, date_time_format, x, y, method_name);
        }
        // Pre Temporal implementation.
        format_range_common_string(isolate, date_time_format, x, y, method_name)
    }

    /// https://tc39.es/ecma402/sec-Intl.DateTimeFormat.prototype.formatRangeToParts
    pub unsafe fn format_range_to_parts(
        isolate: *mut Isolate,
        date_time_format: DirectHandle<Self>,
        x: DirectHandle<Object>,
        y: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSArray> {
        // Track newer feature formatRange and formatRangeToParts.
        Isolate::count_usage(isolate, UseCounterFeature::DateTimeFormatRange);
        if (*V8_FLAGS.p()).harmony_temporal.to_bool() {
            // For Temporal enable support.
            return format_range_common_with_temporal_support_js_array(isolate, date_time_format, x, y, method_name);
        }
        // Pre Temporal implementation.
        format_range_common_js_array(isolate, date_time_format, x, y, method_name)
    }
}
