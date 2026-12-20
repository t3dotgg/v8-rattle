// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-date-time-format-inl.h, src/objects/js-date-time-format.cc, src/objects/js-date-time-format.h

use crate::imports::{
    append, createDateInstance, createDateTimeInstance, createDefault, createInstanceForSkeleton,
    createInstance_TimeZone_ptr, createInstance_UnicodeString_ref, createTimeInstance, createTimeZone,
    ctor_FieldPositionIterator_ref, ctor_UnicodeString_ref_Locale_ref_UErrorCode_ref, ctor_i32,
    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr, format, formatToValue, format_FieldPositionIterator_ptr, getBaseName,
    getBestPattern, getCanonicalID, getCountry, getDefaultHourCycle, getGMT, getLanguage, getSmpFmtLocale, getTimeZone,
    icu_78_clone_const_19204, icu_78_clone_const_6ddd9, icu_78_createInstance_Locale_ref_UErrorCode_ref_b0f42,
    icu_78_ctor_Locale_ref_4c688, icu_78_ctor_UnicodeString_ref_6bcf6, icu_78_ctor_UnicodeString_ref_9c910,
    icu_78_ctor_c9646, icu_78_ctor_c9fb0, icu_78_ctor_d8abf, icu_78_ctor_i8_ptr_0e3bd, icu_78_ctor_i8_ptr_e511e,
    icu_78_getName_const_1aa0f, icu_78_getStaticClassID_f355d, icu_78_op_assign_Locale_ref_b9a73,
    icu_78_op_assign_UnicodeString_ref_5ecf9, icu_78_op_assign_UnicodeString_ref_c40d1, next_FieldPosition_ref, op_new,
    setGregorianChange, setTimeZone, setUnicodeKeywordValue, staticGetSkeleton, strcmp, strncmp,
};
use crate::include::v8_internal::{kIcuDateIntervalFormatTag, kIcuLocaleTag, kIcuSimpleDateFormatTag};
use crate::include::v8_maybe::{Maybe, Maybe_string_view, kNullMaybe, v8_Just_T_140_d378b, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr, static_pointer_cast};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, op_eq, unique_ptr_Calendar, unique_ptr_DateIntervalFormat,
    unique_ptr_DateTimePatternGenerator, unique_ptr_SimpleDateFormat, unique_ptr_TimeZone,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_UnicodeString_0,
    __optional_storage_base_UnicodeString, __optional_storage_base_string, optional_string, optional_string_view,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_717c,
    __tree_const_iterator_u16_c121, __tree_iterator_af2b,
};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_a8df9, pair_const_string_const_string};
use crate::lib::__vector::vector::{vector_PatternData, vector_PatternItem, vector_PatternMap, vector_string};
use crate::lib::array::{
    __Cr_array_b7f31, array_string_view_2, array_string_view_3, array_string_view_5, array_string_view_6,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{
    __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator, map_const_string_const_string_less, map_string_string,
};
use crate::lib::set::{set_string, set_u16};
use crate::lib::span::{__Cr_span_af3c9, span_const_string_view};
use crate::lib::string::{
    basic_string, op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UMemory;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_FAILURE, U_SUCCESS, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar_vtable;
use crate::lib::third_party::icu::source::i18n::unicode::datefmt::{DateFormat, DateFormat_EStyle, DateFormat_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::{
    DateIntervalFormat, DateIntervalFormat_vtable, FormattedDateInterval,
};
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
use crate::lib::third_party::icu::source::i18n::unicode::fieldpos::FieldPosition;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{
    ConstrainedFieldPosition, FormattedValue, FormattedValue_vtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::fpositer::FieldPositionIterator;
use crate::lib::third_party::icu::source::i18n::unicode::gregocal::GregorianCalendar;
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::{SimpleDateFormat, SimpleDateFormat_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::timezone::{TimeZone, TimeZone_vtable};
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::temporal_rs_AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::opaque::__value_type_const_string_const_string;
use crate::src::base::bit_field::{
    BitField_DateTimeStyle_3_3, BitField_DateTimeStyle_6_3, BitField_HourCycle_0_3, BitField_bool_0_1,
    BitField_bool_10_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1, BitField_bool_5_1,
    BitField_bool_6_1, BitField_bool_7_1, BitField_bool_8_1, BitField_bool_9_1, BitField_i32_10_11, base_kShift_0b8df,
    base_kShift_148a0, base_kShift_185f4, base_kShift_1b599, base_kShift_20d63, base_kShift_26d4c, base_kShift_2d3a5,
    base_kShift_41d33, base_kShift_aba77, base_kShift_e82a8, base_kShift_f0bc7,
};
use crate::src::base::bounds::base_IsInRange_T_T_T_20_32219;
use crate::src::base::lazy_instance::{
    LazyInstanceImpl_2e52, LazyInstanceImpl_3948, LazyInstanceImpl_CalendarCache_b747,
    LazyInstanceImpl_DateFormatCache_9311, LazyInstanceImpl_PatternItems_025c, LazyInstanceImpl_Pattern_09c6,
    LazyInstanceImpl_Pattern_37b9, LazyInstanceImpl_Pattern_64a7, LazyInstanceImpl_Pattern_6f6d,
    LazyInstanceImpl_Pattern_931b,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_map::{
    SmallMap_6129, SmallMap_6129_iterator, SmallMap_abde, SmallMap_abde_iterator, SmallMap_bc8d, SmallMap_bc8d_iterator,
};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{ShouldThrow, allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__algorithm::transform::transform_6d81;
use crate::src::copies::lib::array::{to_array_const_string_view_2, to_array_const_string_view_4};
use crate::src::copies::lib::string::{op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3759};
use crate::src::date::date::DateCache;
use crate::src::execution::isolate::{Isolate, Isolate_ICUObjectCacheType, isolate_icu_object_cache_type};
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    IsJSDate, IsJSDateTimeFormat, IsJSDateTimeFormat_Tagged_HeapObject, IsJSReceiver, IsJSTemporalInstant,
    IsJSTemporalPlainDate, IsJSTemporalPlainDateTime, IsJSTemporalPlainMonthDay, IsJSTemporalPlainTime,
    IsJSTemporalPlainYearMonth, IsJSTemporalZonedDateTime, IsString,
};
use crate::src::objects::intl_objects::{Intl, Intl_FormatRangeSourceTracker, Intl_ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSDate, JSObject, JSReceiver};
use crate::src::objects::js_temporal_objects::{
    JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainDateTime, JSTemporalPlainMonthDay, JSTemporalPlainTime,
    JSTemporalPlainYearMonth, JSTemporalZonedDateTime, TypeIdForManaged_Instant,
};
use crate::src::objects::managed::{CppGCManaged, CppGCManaged_Ptr, Managed, Managed_Ptr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::{False, True, Undefined};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::option_utils::{
    CoerceOptionsToObject, GetBoolOption, GetNumberOption, GetStringOption, GetStringOption_FormatMatcherOption,
    GetStringOption_span_const_string_view, GetStringOption_string_view,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_JSFunction_Undefined, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember, TaggedMember_Union_JSFunction_Undefined};
use crate::src::objects::union::{JSAny, internal_Union_e13b5};

impl JSDateTimeFormat {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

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
    pub unsafe fn icu_simple_date_format(this: *const Self) -> internal_Tagged_c3d49<Managed<SimpleDateFormat>> {
        internal_Cast_T_SourceLocation_520_d1ea1::<Foreign, Managed<SimpleDateFormat>>(
            (*this).icu_simple_date_format_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_simple_date_format(
        this: *mut Self,
        value: internal_Tagged_c3d49<Managed<SimpleDateFormat>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_simple_date_format_,
            &raw mut (*this).base.base.base,
            <internal_Tagged_c3d49<Foreign>>::internal_new_T_768_2b277::<Managed<SimpleDateFormat>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn icu_date_interval_format(this: *const Self) -> internal_Tagged_c3d49<Managed<DateIntervalFormat>> {
        internal_Cast_T_SourceLocation_520_d1ea1::<Foreign, Managed<DateIntervalFormat>>(
            (*this).icu_date_interval_format_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_date_interval_format(
        this: *mut Self,
        value: internal_Tagged_c3d49<Managed<DateIntervalFormat>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_date_interval_format_,
            &raw mut (*this).base.base.base,
            <internal_Tagged_c3d49<Foreign>>::internal_new_T_768_2b277::<Managed<DateIntervalFormat>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_format(this: *const Self) -> Tagged_Union_JSFunction_Undefined {
        (*this).bound_format_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_bound_format(this: *mut Self, value: Tagged_Union_JSFunction_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_JSFunction_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).bound_format_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSDateTimeFormat_Flags { (*this).flags_.internal_load_const_330a7() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSDateTimeFormat_Flags) {
        SmiBitFieldMember::<JSDateTimeFormat_Flags>::internal_store_Flags_4d946(&raw mut (*this).flags_, value);
    }

    /// [has_to_locale_string_time_zone]: true if the timezone is set from
    /// toLocaleStringTimeZone
    #[inline]
    pub unsafe fn has_to_locale_string_time_zone(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<9, { BitField_bool_9_1::base_kMask_fa0a0 }>()
    }

    #[inline]
    pub unsafe fn set_has_to_locale_string_time_zone(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_9_1(value));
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
    pub unsafe fn set_hour_cycle(this: *mut Self, hour_cycle: JSDateTimeFormat_HourCycle) {
        Self::set_flags(this, Self::flags(this).with_hour_cycle(hour_cycle));
    }

    #[inline]
    pub unsafe fn hour_cycle(this: *const Self) -> JSDateTimeFormat_HourCycle { Self::flags(this).hour_cycle() }

    #[inline]
    pub unsafe fn set_date_style(this: *mut Self, date_style: JSDateTimeFormat_DateTimeStyle) {
        Self::set_flags(this, Self::flags(this).with_date_style(date_style));
    }

    #[inline]
    pub unsafe fn date_style(this: *const Self) -> JSDateTimeFormat_DateTimeStyle { Self::flags(this).date_style() }

    #[inline]
    pub unsafe fn set_time_style(this: *mut Self, time_style: JSDateTimeFormat_DateTimeStyle) {
        Self::set_flags(this, Self::flags(this).with_time_style(time_style));
    }

    #[inline]
    pub unsafe fn time_style(this: *const Self) -> JSDateTimeFormat_DateTimeStyle { Self::flags(this).time_style() }
}

pub unsafe fn ToHourCycleString(ret: *mut basic_string<i8>, hc: JSDateTimeFormat_HourCycle) {
    match hc {
        js_date_time_format_hour_cycle::kH11 => {
            <basic_string<i8>>::ctor_0(ret, c"h11".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        js_date_time_format_hour_cycle::kH12 => {
            <basic_string<i8>>::ctor_0(ret, c"h12".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        js_date_time_format_hour_cycle::kH23 => {
            <basic_string<i8>>::ctor_0(ret, c"h23".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        js_date_time_format_hour_cycle::kH24 => {
            <basic_string<i8>>::ctor_0(ret, c"h24".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        js_date_time_format_hour_cycle::kUndefined => {
            <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

pub unsafe fn ToHourCycle(hc: *const basic_string<i8>) -> JSDateTimeFormat_HourCycle {
    if op_eq_i8_char_traits_i8_allocator_i8(hc, c"h11".as_ptr()) {
        return js_date_time_format_hour_cycle::kH11;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(hc, c"h12".as_ptr()) {
        return js_date_time_format_hour_cycle::kH12;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(hc, c"h23".as_ptr()) {
        return js_date_time_format_hour_cycle::kH23;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(hc, c"h24".as_ptr()) {
        return js_date_time_format_hour_cycle::kH24;
    }
    js_date_time_format_hour_cycle::kUndefined
}

pub unsafe fn ToHourCycle_UDateFormatHourCycle(hc: UDateFormatHourCycle) -> JSDateTimeFormat_HourCycle {
    match hc {
        UDAT_HOUR_CYCLE_11 => js_date_time_format_hour_cycle::kH11,
        UDAT_HOUR_CYCLE_12 => js_date_time_format_hour_cycle::kH12,
        UDAT_HOUR_CYCLE_23 => js_date_time_format_hour_cycle::kH23,
        UDAT_HOUR_CYCLE_24 => js_date_time_format_hour_cycle::kH24,
        _ => js_date_time_format_hour_cycle::kUndefined,
    }
}

/// The following two functions are hack until we add necessary API to ICU
/// to get default hour cycle for 12 hours system (h11 or h12) or 24 hours system
/// (h23 or h24).
/// From timeData in third_party/icu/source/data/misc/supplementalData.txt
/// we know the preferred values are either h or H.
/// And all allowed values are also h or H except in JP K (h11) is listed before
/// h (h12).
pub unsafe fn DefaultHourCycle12(
    locale: *const Locale,
    defaultHourCycle: JSDateTimeFormat_HourCycle,
) -> JSDateTimeFormat_HourCycle {
    if defaultHourCycle == js_date_time_format_hour_cycle::kH11
        || defaultHourCycle == js_date_time_format_hour_cycle::kH12
    {
        return defaultHourCycle;
    }
    if strcmp(getCountry(locale), c"JP".as_ptr()) == 0 {
        return js_date_time_format_hour_cycle::kH11;
    }
    js_date_time_format_hour_cycle::kH12
}

pub unsafe fn DefaultHourCycle24(
    locale: *const Locale,
    defaultHourCycle: JSDateTimeFormat_HourCycle,
) -> JSDateTimeFormat_HourCycle {
    if defaultHourCycle == js_date_time_format_hour_cycle::kH23
        || defaultHourCycle == js_date_time_format_hour_cycle::kH24
    {
        return defaultHourCycle;
    }
    js_date_time_format_hour_cycle::kH23
}

pub unsafe fn GetHourCycle(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<i32> {
    GetStringOption_span_const_string_view(
        isolate,
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_hourCycle_string_56e31(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        method_name,
        span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"h11".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"h12".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"h23".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"h24".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ])),
        __Cr_span_af3c9::<i32, *const i32>::new_T_461::<4>(&__Cr_array_b7f31::<i32, 4> {
            __elems_: [
                js_date_time_format_hour_cycle::kH11,
                js_date_time_format_hour_cycle::kH12,
                js_date_time_format_hour_cycle::kH23,
                js_date_time_format_hour_cycle::kH24,
            ],
        }),
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_date_time_format_hour_cycle::kUndefined),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternMap_vtable {
    pub destroy: unsafe fn(*mut PatternMap),
    pub delete: unsafe fn(*mut PatternMap),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternMap {
    pub vptr: *const rt::Table,
    pub pattern: *const i8,
    pub value: *const i8,
}

impl rt::Destroy for PatternMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut PatternMap) { PatternMap::dtor(this) }
}

pub static PatternMap_VTABLE: rt::Const<(rt::VTable<PatternMap_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PatternMap_vtable {
        destroy: PatternMap::dtor,
        delete: |p0| unsafe {
            PatternMap::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl PatternMap {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self {
            vptr: &raw const PatternMap_VTABLE.0.0.slots as *const rt::Table,
            pattern: (*p1).pattern,
            value: (*p1).value,
        }
    }

    #[inline]
    pub unsafe fn new_i8_array_ref<const N: usize, const M: usize>(
        pattern: *const [i8; N],
        value: *const [i8; M],
    ) -> Self {
        Self {
            vptr: &raw const PatternMap_VTABLE.0.0.slots as *const rt::Table,
            pattern: pattern as *const i8,
            value: value as *const i8,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub type DateTimeProperty = i32;
pub mod date_time_property {
    pub const kWeekday: i32 = 0;
    pub const kEra: i32 = 1;
    pub const kYear: i32 = 2;
    pub const kMonth: i32 = 3;
    pub const kDay: i32 = 4;
    pub const kDayPeriod: i32 = 5;
    pub const kHour: i32 = 6;
    pub const kMinute: i32 = 7;
    pub const kSecond: i32 = 8;
    pub const kTimeZoneName: i32 = 9;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItem_vtable {
    pub destroy: unsafe fn(*mut PatternItem),
    pub delete: unsafe fn(*mut PatternItem),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItem {
    pub vptr: *const rt::Table,
    pub bitShift: i32,
    pub property: DateTimeProperty,
    /// It is important for the pattern in the pairs from longer one to shorter one
    /// if the longer one contains substring of an shorter one.
    pub pairs: vector_PatternMap,
    pub allowed_values: span_const_string_view,
}

impl rt::Destroy for PatternItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut PatternItem) { PatternItem::dtor(this) }
}

pub static PatternItem_VTABLE: rt::Const<(rt::VTable<PatternItem_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PatternItem_vtable {
        destroy: PatternItem::dtor,
        delete: |p0| unsafe {
            PatternItem::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl PatternItem {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).vptr = &raw const PatternItem_VTABLE.0.0.slots as *const rt::Table;
        (*this).bitShift = (*p1).bitShift;
        (*this).property = (*p1).property;
        vector_PatternMap::ctor_vector_PatternMap_ref(&raw mut (*this).pairs, &raw const (*p1).pairs);
        (*this).allowed_values = (*p1).allowed_values;
    }

    #[inline]
    pub unsafe fn new(
        shift: i32,
        property: DateTimeProperty,
        pairs: *mut vector_PatternMap,
        allowed_values: span_const_string_view,
    ) -> Self {
        Self {
            vptr: &raw const PatternItem_VTABLE.0.0.slots as *const rt::Table,
            bitShift: shift,
            property,
            pairs: vector_PatternMap::__Cr_new_T_8c437(pairs),
            allowed_values,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const PatternItem_VTABLE.0.0.slots as *const rt::Table;
        vector_PatternMap::__Cr_dtor_a6f2b(&raw mut (*this).pairs);
    }
}

pub static k2DigitNumeric: rt::Const<array_string_view_2> = rt::Const::new(array_string_view_2 {
    __elems_: [
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"2-digit".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"numeric".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ],
});

pub unsafe fn BuildPatternItems(ret: *mut vector_PatternItem) {
    {
        rt::temp!(t_4, [PatternMap; 6]);
        rt::temp!(t_3, vector_PatternMap);
        rt::temp!(t_8, [PatternMap; 3]);
        rt::temp!(t_6, vector_PatternMap);
        rt::temp!(t_9, [PatternMap; 4]);
        rt::temp!(t_7, vector_PatternMap);
        rt::temp!(t_1, [PatternItem; 3]);
        let a_2 = t_1.p() as *mut PatternItem;
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_3.p(),
            initializer_list::<PatternMap> {
                __begin_: {
                    let a_5 = t_4.p() as *mut PatternMap;
                    *a_5 = PatternMap::new_i8_array_ref::<6, 7>(
                        c"EEEEE".as_ptr() as *const [i8; 6],
                        c"narrow".as_ptr() as *const [i8; 7],
                    );
                    *a_5.add(1) = PatternMap::new_i8_array_ref::<5, 5>(
                        c"EEEE".as_ptr() as *const [i8; 5],
                        c"long".as_ptr() as *const [i8; 5],
                    );
                    *a_5.add(2) = PatternMap::new_i8_array_ref::<4, 6>(
                        c"EEE".as_ptr() as *const [i8; 4],
                        c"short".as_ptr() as *const [i8; 6],
                    );
                    *a_5.add(3) = PatternMap::new_i8_array_ref::<6, 7>(
                        c"ccccc".as_ptr() as *const [i8; 6],
                        c"narrow".as_ptr() as *const [i8; 7],
                    );
                    *a_5.add(4) = PatternMap::new_i8_array_ref::<5, 5>(
                        c"cccc".as_ptr() as *const [i8; 5],
                        c"long".as_ptr() as *const [i8; 5],
                    );
                    *a_5.add(5) = PatternMap::new_i8_array_ref::<4, 6>(
                        c"ccc".as_ptr() as *const [i8; 4],
                        c"short".as_ptr() as *const [i8; 6],
                    );
                    t_4.live()
                } as *const PatternMap,
                __size_: 6,
            },
        );
        *a_2 = PatternItem::new(
            base_kShift_26d4c,
            date_time_property::kWeekday,
            t_3.live(),
            span_const_string_view::new_T_461::<3>(BuildPatternItems_kNarrowLongShort.p()),
        );
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_6.p(),
            initializer_list::<PatternMap> {
                __begin_: {
                    *t_8.p() = [
                        PatternMap::new_i8_array_ref::<6, 7>(
                            c"GGGGG".as_ptr() as *const [i8; 6],
                            c"narrow".as_ptr() as *const [i8; 7],
                        ),
                        PatternMap::new_i8_array_ref::<5, 5>(
                            c"GGGG".as_ptr() as *const [i8; 5],
                            c"long".as_ptr() as *const [i8; 5],
                        ),
                        PatternMap::new_i8_array_ref::<4, 6>(
                            c"GGG".as_ptr() as *const [i8; 4],
                            c"short".as_ptr() as *const [i8; 6],
                        ),
                    ];
                    t_8.live()
                } as *const [PatternMap; 3] as *const PatternMap,
                __size_: 3,
            },
        );
        *a_2.add(1) = PatternItem::new(
            base_kShift_185f4,
            date_time_property::kEra,
            t_6.live(),
            span_const_string_view::new_T_461::<3>(BuildPatternItems_kNarrowLongShort.p()),
        );
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_7.p(),
            initializer_list::<PatternMap> {
                __begin_: {
                    *t_9.p() = [
                        PatternMap::new_i8_array_ref::<3, 8>(
                            c"yy".as_ptr() as *const [i8; 3],
                            c"2-digit".as_ptr() as *const [i8; 8],
                        ),
                        PatternMap::new_i8_array_ref::<2, 8>(
                            c"y".as_ptr() as *const [i8; 2],
                            c"numeric".as_ptr() as *const [i8; 8],
                        ),
                        PatternMap::new_i8_array_ref::<3, 8>(
                            c"YY".as_ptr() as *const [i8; 3],
                            c"2-digit".as_ptr() as *const [i8; 8],
                        ),
                        PatternMap::new_i8_array_ref::<2, 8>(
                            c"Y".as_ptr() as *const [i8; 2],
                            c"numeric".as_ptr() as *const [i8; 8],
                        ),
                    ];
                    t_9.live()
                } as *const [PatternMap; 4] as *const PatternMap,
                __size_: 4,
            },
        );
        *a_2.add(2) = PatternItem::new(
            base_kShift_41d33,
            date_time_property::kYear,
            t_7.live(),
            span_const_string_view::new_T_461::<2>(k2DigitNumeric.p()),
        );
        vector_PatternItem::ctor_initializer_list_PatternItem(
            ret,
            initializer_list::<PatternItem> { __begin_: t_1.live() as *const PatternItem, __size_: 3 },
        );
    }
    let _items = rt::guard(ret);
    // Sometimes we get L instead of M for month - standalone name.
    {
        rt::temp!(t_11, [PatternMap; 10]);
        rt::temp!(t_10, vector_PatternMap);
        rt::temp!(t_13, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_10.p(),
            initializer_list::<PatternMap> {
                __begin_: {
                    let a_12 = t_11.p() as *mut PatternMap;
                    *a_12 = PatternMap::new_i8_array_ref::<6, 7>(
                        c"MMMMM".as_ptr() as *const [i8; 6],
                        c"narrow".as_ptr() as *const [i8; 7],
                    );
                    *a_12.add(1) = PatternMap::new_i8_array_ref::<5, 5>(
                        c"MMMM".as_ptr() as *const [i8; 5],
                        c"long".as_ptr() as *const [i8; 5],
                    );
                    *a_12.add(2) = PatternMap::new_i8_array_ref::<4, 6>(
                        c"MMM".as_ptr() as *const [i8; 4],
                        c"short".as_ptr() as *const [i8; 6],
                    );
                    *a_12.add(3) = PatternMap::new_i8_array_ref::<3, 8>(
                        c"MM".as_ptr() as *const [i8; 3],
                        c"2-digit".as_ptr() as *const [i8; 8],
                    );
                    *a_12.add(4) = PatternMap::new_i8_array_ref::<2, 8>(
                        c"M".as_ptr() as *const [i8; 2],
                        c"numeric".as_ptr() as *const [i8; 8],
                    );
                    *a_12.add(5) = PatternMap::new_i8_array_ref::<6, 7>(
                        c"LLLLL".as_ptr() as *const [i8; 6],
                        c"narrow".as_ptr() as *const [i8; 7],
                    );
                    *a_12.add(6) = PatternMap::new_i8_array_ref::<5, 5>(
                        c"LLLL".as_ptr() as *const [i8; 5],
                        c"long".as_ptr() as *const [i8; 5],
                    );
                    *a_12.add(7) = PatternMap::new_i8_array_ref::<4, 6>(
                        c"LLL".as_ptr() as *const [i8; 4],
                        c"short".as_ptr() as *const [i8; 6],
                    );
                    *a_12.add(8) = PatternMap::new_i8_array_ref::<3, 8>(
                        c"LL".as_ptr() as *const [i8; 3],
                        c"2-digit".as_ptr() as *const [i8; 8],
                    );
                    *a_12.add(9) = PatternMap::new_i8_array_ref::<2, 8>(
                        c"L".as_ptr() as *const [i8; 2],
                        c"numeric".as_ptr() as *const [i8; 8],
                    );
                    t_11.live()
                } as *const PatternMap,
                __size_: 10,
            },
        );
        *t_13.p() = PatternItem::new(
            base_kShift_e82a8,
            date_time_property::kMonth,
            t_10.live(),
            span_const_string_view::new_T_461::<5>(BuildPatternItems_kNarrowLongShort2DigitNumeric.p()),
        );
        vector_PatternItem::push_back_PatternItem_ref(ret, t_13.live());
    }
    {
        rt::temp!(t_15, [PatternMap; 2]);
        rt::temp!(t_14, vector_PatternMap);
        rt::temp!(t_16, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_14.p(),
            initializer_list::<PatternMap> {
                __begin_: {
                    *t_15.p() = [
                        PatternMap::new_i8_array_ref::<3, 8>(
                            c"dd".as_ptr() as *const [i8; 3],
                            c"2-digit".as_ptr() as *const [i8; 8],
                        ),
                        PatternMap::new_i8_array_ref::<2, 8>(
                            c"d".as_ptr() as *const [i8; 2],
                            c"numeric".as_ptr() as *const [i8; 8],
                        ),
                    ];
                    t_15.live()
                } as *const [PatternMap; 2] as *const PatternMap,
                __size_: 2,
            },
        );
        *t_16.p() = PatternItem::new(
            base_kShift_148a0,
            date_time_property::kDay,
            t_14.live(),
            span_const_string_view::new_T_461::<2>(k2DigitNumeric.p()),
        );
        vector_PatternItem::push_back_PatternItem_ref(ret, t_16.live());
    }
    {
        rt::temp!(t_18, [PatternMap; 6]);
        rt::temp!(t_17, vector_PatternMap);
        rt::temp!(t_20, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_17.p(),
            initializer_list::<PatternMap> {
                __begin_: {
                    let a_19 = t_18.p() as *mut PatternMap;
                    *a_19 = PatternMap::new_i8_array_ref::<6, 7>(
                        c"BBBBB".as_ptr() as *const [i8; 6],
                        c"narrow".as_ptr() as *const [i8; 7],
                    );
                    *a_19.add(1) = PatternMap::new_i8_array_ref::<6, 7>(
                        c"bbbbb".as_ptr() as *const [i8; 6],
                        c"narrow".as_ptr() as *const [i8; 7],
                    );
                    *a_19.add(2) = PatternMap::new_i8_array_ref::<5, 5>(
                        c"BBBB".as_ptr() as *const [i8; 5],
                        c"long".as_ptr() as *const [i8; 5],
                    );
                    *a_19.add(3) = PatternMap::new_i8_array_ref::<5, 5>(
                        c"bbbb".as_ptr() as *const [i8; 5],
                        c"long".as_ptr() as *const [i8; 5],
                    );
                    *a_19.add(4) = PatternMap::new_i8_array_ref::<2, 6>(
                        c"B".as_ptr() as *const [i8; 2],
                        c"short".as_ptr() as *const [i8; 6],
                    );
                    *a_19.add(5) = PatternMap::new_i8_array_ref::<2, 6>(
                        c"b".as_ptr() as *const [i8; 2],
                        c"short".as_ptr() as *const [i8; 6],
                    );
                    t_18.live()
                } as *const PatternMap,
                __size_: 6,
            },
        );
        *t_20.p() = PatternItem::new(
            base_kShift_aba77,
            date_time_property::kDayPeriod,
            t_17.live(),
            span_const_string_view::new_T_461::<3>(BuildPatternItems_kNarrowLongShort.p()),
        );
        vector_PatternItem::push_back_PatternItem_ref(ret, t_20.live());
    }
    {
        rt::temp!(t_22, [PatternMap; 8]);
        rt::temp!(t_21, vector_PatternMap);
        rt::temp!(t_24, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_21.p(),
            initializer_list::<PatternMap> {
                __begin_: {
                    let a_23 = t_22.p() as *mut PatternMap;
                    *a_23 = PatternMap::new_i8_array_ref::<3, 8>(
                        c"HH".as_ptr() as *const [i8; 3],
                        c"2-digit".as_ptr() as *const [i8; 8],
                    );
                    *a_23.add(1) = PatternMap::new_i8_array_ref::<2, 8>(
                        c"H".as_ptr() as *const [i8; 2],
                        c"numeric".as_ptr() as *const [i8; 8],
                    );
                    *a_23.add(2) = PatternMap::new_i8_array_ref::<3, 8>(
                        c"hh".as_ptr() as *const [i8; 3],
                        c"2-digit".as_ptr() as *const [i8; 8],
                    );
                    *a_23.add(3) = PatternMap::new_i8_array_ref::<2, 8>(
                        c"h".as_ptr() as *const [i8; 2],
                        c"numeric".as_ptr() as *const [i8; 8],
                    );
                    *a_23.add(4) = PatternMap::new_i8_array_ref::<3, 8>(
                        c"kk".as_ptr() as *const [i8; 3],
                        c"2-digit".as_ptr() as *const [i8; 8],
                    );
                    *a_23.add(5) = PatternMap::new_i8_array_ref::<2, 8>(
                        c"k".as_ptr() as *const [i8; 2],
                        c"numeric".as_ptr() as *const [i8; 8],
                    );
                    *a_23.add(6) = PatternMap::new_i8_array_ref::<3, 8>(
                        c"KK".as_ptr() as *const [i8; 3],
                        c"2-digit".as_ptr() as *const [i8; 8],
                    );
                    *a_23.add(7) = PatternMap::new_i8_array_ref::<2, 8>(
                        c"K".as_ptr() as *const [i8; 2],
                        c"numeric".as_ptr() as *const [i8; 8],
                    );
                    t_22.live()
                } as *const PatternMap,
                __size_: 8,
            },
        );
        *t_24.p() = PatternItem::new(
            base_kShift_1b599,
            date_time_property::kHour,
            t_21.live(),
            span_const_string_view::new_T_461::<2>(k2DigitNumeric.p()),
        );
        vector_PatternItem::push_back_PatternItem_ref(ret, t_24.live());
    }
    {
        rt::temp!(t_26, [PatternMap; 2]);
        rt::temp!(t_25, vector_PatternMap);
        rt::temp!(t_27, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_25.p(),
            initializer_list::<PatternMap> {
                __begin_: {
                    *t_26.p() = [
                        PatternMap::new_i8_array_ref::<3, 8>(
                            c"mm".as_ptr() as *const [i8; 3],
                            c"2-digit".as_ptr() as *const [i8; 8],
                        ),
                        PatternMap::new_i8_array_ref::<2, 8>(
                            c"m".as_ptr() as *const [i8; 2],
                            c"numeric".as_ptr() as *const [i8; 8],
                        ),
                    ];
                    t_26.live()
                } as *const [PatternMap; 2] as *const PatternMap,
                __size_: 2,
            },
        );
        *t_27.p() = PatternItem::new(
            base_kShift_0b8df,
            date_time_property::kMinute,
            t_25.live(),
            span_const_string_view::new_T_461::<2>(k2DigitNumeric.p()),
        );
        vector_PatternItem::push_back_PatternItem_ref(ret, t_27.live());
    }
    {
        rt::temp!(t_29, [PatternMap; 2]);
        rt::temp!(t_28, vector_PatternMap);
        rt::temp!(t_30, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_28.p(),
            initializer_list::<PatternMap> {
                __begin_: {
                    *t_29.p() = [
                        PatternMap::new_i8_array_ref::<3, 8>(
                            c"ss".as_ptr() as *const [i8; 3],
                            c"2-digit".as_ptr() as *const [i8; 8],
                        ),
                        PatternMap::new_i8_array_ref::<2, 8>(
                            c"s".as_ptr() as *const [i8; 2],
                            c"numeric".as_ptr() as *const [i8; 8],
                        ),
                    ];
                    t_29.live()
                } as *const [PatternMap; 2] as *const PatternMap,
                __size_: 2,
            },
        );
        *t_30.p() = PatternItem::new(
            base_kShift_20d63,
            date_time_property::kSecond,
            t_28.live(),
            span_const_string_view::new_T_461::<2>(k2DigitNumeric.p()),
        );
        vector_PatternItem::push_back_PatternItem_ref(ret, t_30.live());
    }
    {
        rt::temp!(t_32, [PatternMap; 6]);
        rt::temp!(t_31, vector_PatternMap);
        rt::temp!(t_34, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_31.p(),
            initializer_list::<PatternMap> {
                __begin_: {
                    let a_33 = t_32.p() as *mut PatternMap;
                    *a_33 = PatternMap::new_i8_array_ref::<5, 5>(
                        c"zzzz".as_ptr() as *const [i8; 5],
                        c"long".as_ptr() as *const [i8; 5],
                    );
                    *a_33.add(1) = PatternMap::new_i8_array_ref::<2, 6>(
                        c"z".as_ptr() as *const [i8; 2],
                        c"short".as_ptr() as *const [i8; 6],
                    );
                    *a_33.add(2) = PatternMap::new_i8_array_ref::<5, 11>(
                        c"OOOO".as_ptr() as *const [i8; 5],
                        c"longOffset".as_ptr() as *const [i8; 11],
                    );
                    *a_33.add(3) = PatternMap::new_i8_array_ref::<2, 12>(
                        c"O".as_ptr() as *const [i8; 2],
                        c"shortOffset".as_ptr() as *const [i8; 12],
                    );
                    *a_33.add(4) = PatternMap::new_i8_array_ref::<5, 12>(
                        c"vvvv".as_ptr() as *const [i8; 5],
                        c"longGeneric".as_ptr() as *const [i8; 12],
                    );
                    *a_33.add(5) = PatternMap::new_i8_array_ref::<2, 13>(
                        c"v".as_ptr() as *const [i8; 2],
                        c"shortGeneric".as_ptr() as *const [i8; 13],
                    );
                    t_32.live()
                } as *const PatternMap,
                __size_: 6,
            },
        );
        *t_34.p() = PatternItem::new(
            base_kShift_2d3a5,
            date_time_property::kTimeZoneName,
            t_31.live(),
            span_const_string_view::new_T_461::<6>(BuildPatternItems_kTimezone.p()),
        );
        vector_PatternItem::push_back_PatternItem_ref(ret, t_34.live());
    }
    core::mem::forget(_items);
}

pub static BuildPatternItems_kNarrowLongShort: rt::Const<array_string_view_3> = rt::Const::new(array_string_view_3 {
    __elems_: [
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"narrow".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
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
    ],
});

pub static BuildPatternItems_kNarrowLongShort2DigitNumeric: rt::Const<array_string_view_5> =
    rt::Const::new(array_string_view_5 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"narrow".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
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
                __data_: c"2-digit".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"numeric".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ],
    });

pub static BuildPatternItems_kTimezone: rt::Const<array_string_view_6> = rt::Const::new(array_string_view_6 {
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
            __data_: c"longOffset".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"shortOffset".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"longGeneric".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"shortGeneric".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
    ],
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItems_vtable {
    pub destroy: unsafe fn(*mut PatternItems),
    pub delete: unsafe fn(*mut PatternItems),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItems {
    pub vptr: *const rt::Table,
    pub data: vector_PatternItem,
}

pub static PatternItems_VTABLE: rt::Const<(rt::VTable<PatternItems_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PatternItems_vtable {
        destroy: PatternItems::dtor,
        delete: |p0| unsafe {
            PatternItems::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl PatternItems {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const PatternItems_VTABLE.0.0.slots as *const rt::Table;
        BuildPatternItems(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const PatternItems_VTABLE.0.0.slots as *const rt::Table;
        vector_PatternItem::__Cr_dtor_26fd9(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const vector_PatternItem { &raw const (*this).data }
}

pub unsafe fn GetPatternItems() -> *const vector_PatternItem {
    PatternItems::Get(LazyInstanceImpl_PatternItems_025c::base_Pointer_abaa8(GetPatternItems_items.p()))
}

pub static GetPatternItems_items: rt::Global<LazyInstanceImpl_PatternItems_025c> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternData_vtable {
    pub destroy: unsafe fn(*mut PatternData),
    pub delete: unsafe fn(*mut PatternData),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternData {
    pub vptr: *const rt::Table,
    pub bitShift: i32,
    pub property: DateTimeProperty,
    /// std::less<> is a transparent comparator which allows us to compare
    /// against std::string_views
    pub map: map_const_string_const_string_less,
    pub allowed_values: span_const_string_view,
}

impl rt::Destroy for PatternData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PatternData) { PatternData::dtor(this) }
}

pub static PatternData_VTABLE: rt::Const<(rt::VTable<PatternData_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PatternData_vtable {
        destroy: PatternData::dtor,
        delete: |p0| unsafe {
            PatternData::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl PatternData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).vptr = &raw const PatternData_VTABLE.0.0.slots as *const rt::Table;
        (*this).bitShift = (*p1).bitShift;
        (*this).property = (*p1).property;
        map_const_string_const_string_less::ctor_map_const_string_const_string_less_ref(
            &raw mut (*this).map,
            &raw const (*p1).map,
        );
        (*this).allowed_values = (*p1).allowed_values;
    }

    #[inline]
    pub unsafe fn ctor_i32(
        this: *mut Self,
        shift: i32,
        property: DateTimeProperty,
        pairs: *mut vector_PatternMap,
        allowed_values: span_const_string_view,
    ) {
        (*this).vptr = &raw const PatternData_VTABLE.0.0.slots as *const rt::Table;
        (*this).bitShift = shift;
        (*this).property = property;
        map_const_string_const_string_less::ctor(&raw mut (*this).map);
        (*this).allowed_values = allowed_values;
        for pair in rt::each(vector_PatternMap::begin(pairs).__i_, vector_PatternMap::end(pairs).__i_) {
            map_const_string_const_string_less::insert_pair_const_i8_ptr_const_i8_ptr_0(
                &raw mut (*this).map,
                &mut __Cr_make_pair_T_T_525_a8df9::<*const i8, *const i8>((*pair).value, (*pair).pattern),
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const PatternData_VTABLE.0.0.slots as *const rt::Table;
        map_const_string_const_string_less::__Cr_dtor_66949(&raw mut (*this).map);
    }
}

pub unsafe fn GetPropertyString(factory: *mut Factory, property: DateTimeProperty) -> Handle<String_> {
    match property {
        date_time_property::kWeekday => {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_weekday_string_6de1e(factory as *mut FactoryBase<Factory>),
            );
        }
        date_time_property::kEra => {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_era_string_cc8dc(factory as *mut FactoryBase<Factory>),
            );
        }
        date_time_property::kYear => {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_year_string_1c3df(factory as *mut FactoryBase<Factory>),
            );
        }
        date_time_property::kMonth => {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_month_string_0cbf7(factory as *mut FactoryBase<Factory>),
            );
        }
        date_time_property::kDay => {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_day_string_54940(factory as *mut FactoryBase<Factory>),
            );
        }
        date_time_property::kDayPeriod => {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_dayPeriod_string_074bf(factory as *mut FactoryBase<Factory>),
            );
        }
        date_time_property::kHour => {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_hour_string_6be09(factory as *mut FactoryBase<Factory>),
            );
        }
        date_time_property::kMinute => {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_minute_string_4bf42(factory as *mut FactoryBase<Factory>),
            );
        }
        date_time_property::kSecond => {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_second_string_a125c(factory as *mut FactoryBase<Factory>),
            );
        }
        date_time_property::kTimeZoneName => {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_timeZoneName_string_dd3a8(factory as *mut FactoryBase<Factory>),
            );
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn CreateCommonData(ret: *mut vector_PatternData, hour_data: *const PatternData) {
    *ret = vector_PatternData::new();
    let _build = rt::guard(ret);
    let range_1 = GetPatternItems();
    for item in rt::each(vector_PatternItem::begin_const(range_1).__i_, vector_PatternItem::end_const(range_1).__i_) {
        if (*item).property == date_time_property::kHour {
            vector_PatternData::__Cr_push_back_PatternData_ref_72449(ret, hour_data);
        } else {
            {
                rt::temp!(t_2, vector_PatternMap);
                rt::temp!(t_1, PatternData);
                PatternData::ctor_i32(
                    t_1.p(),
                    (*item).bitShift,
                    (*item).property,
                    {
                        vector_PatternMap::ctor_vector_PatternMap_ref(t_2.p(), &raw const (*item).pairs);
                        t_2.live()
                    },
                    (*item).allowed_values,
                );
                vector_PatternData::__Cr_push_back_PatternData_ref_750df(ret, t_1.live());
            }
        }
    }
    core::mem::forget(_build);
}

pub unsafe fn CreateData_3_2(ret: *mut vector_PatternData, digit2: *const [i8; 3], numeric: *const [i8; 2]) {
    {
        rt::temp!(t_3, [PatternMap; 2]);
        rt::temp!(t_2, vector_PatternMap);
        rt::temp!(t_1, PatternData);
        PatternData::ctor_i32(
            t_1.p(),
            base_kShift_1b599,
            date_time_property::kHour,
            {
                vector_PatternMap::ctor_initializer_list_PatternMap(
                    t_2.p(),
                    initializer_list::<PatternMap> {
                        __begin_: {
                            *t_3.p() = [
                                PatternMap::new_i8_array_ref::<3, 8>(digit2, c"2-digit".as_ptr() as *const [i8; 8]),
                                PatternMap::new_i8_array_ref::<2, 8>(numeric, c"numeric".as_ptr() as *const [i8; 8]),
                            ];
                            t_3.live()
                        } as *const [PatternMap; 2] as *const PatternMap,
                        __size_: 2,
                    },
                );
                t_2.live()
            },
            span_const_string_view::new_T_461::<2>(k2DigitNumeric.p()),
        );
        CreateCommonData(ret, t_1.live());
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
pub struct Pattern_vtable {
    pub destroy: unsafe fn(*mut Pattern),
    pub delete: unsafe fn(*mut Pattern),
    pub Get: unsafe fn(*const Pattern) -> *const vector_PatternData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pattern {
    pub vptr: *const rt::Table,
    pub data: vector_PatternData,
}

pub static Pattern_VTABLE: rt::Const<(rt::VTable<Pattern_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Pattern_vtable {
        destroy: Pattern::dtor,
        delete: |p0| unsafe {
            Pattern::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Get: Pattern::Get,
    },
},));

impl Pattern {
    #[inline]
    pub unsafe fn ctor_3_2(this: *mut Self, d1: *const [i8; 3], d2: *const [i8; 2]) {
        (*this).vptr = &raw const Pattern_VTABLE.0.0.slots as *const rt::Table;
        CreateData_3_2(&raw mut (*this).data, d1, d2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Pattern_VTABLE.0.0.slots as *const rt::Table;
        vector_PatternData::__Cr_dtor_3829c(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const vector_PatternData { &raw const (*this).data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H11Trait {
    pub _empty: u8,
}

impl H11Trait {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        Pattern::ctor_3_2(
            allocated_ptr as *mut Pattern,
            c"KK".as_ptr() as *const [i8; 3],
            c"K".as_ptr() as *const [i8; 2],
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H12Trait {
    pub _empty: u8,
}

impl H12Trait {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        Pattern::ctor_3_2(
            allocated_ptr as *mut Pattern,
            c"hh".as_ptr() as *const [i8; 3],
            c"h".as_ptr() as *const [i8; 2],
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H23Trait {
    pub _empty: u8,
}

impl H23Trait {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        Pattern::ctor_3_2(
            allocated_ptr as *mut Pattern,
            c"HH".as_ptr() as *const [i8; 3],
            c"H".as_ptr() as *const [i8; 2],
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H24Trait {
    pub _empty: u8,
}

impl H24Trait {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        Pattern::ctor_3_2(
            allocated_ptr as *mut Pattern,
            c"kk".as_ptr() as *const [i8; 3],
            c"k".as_ptr() as *const [i8; 2],
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HDefaultTrait {
    pub _empty: u8,
}

impl HDefaultTrait {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        Pattern::ctor_3_2(
            allocated_ptr as *mut Pattern,
            c"jj".as_ptr() as *const [i8; 3],
            c"j".as_ptr() as *const [i8; 2],
        );
    }
}

pub unsafe fn GetPatternData(hour_cycle: JSDateTimeFormat_HourCycle) -> *const vector_PatternData {
    match hour_cycle {
        js_date_time_format_hour_cycle::kH11 => {
            let this_1 = LazyInstanceImpl_Pattern_09c6::base_Pointer_650c5(GetPatternData_h11.p()) as *const Pattern;
            Pattern::Get(this_1)
        }
        js_date_time_format_hour_cycle::kH12 => {
            let this_2 = LazyInstanceImpl_Pattern_931b::base_Pointer_5cd47(GetPatternData_h12.p()) as *const Pattern;
            Pattern::Get(this_2)
        }
        js_date_time_format_hour_cycle::kH23 => {
            let this_3 = LazyInstanceImpl_Pattern_6f6d::base_Pointer_c7e86(GetPatternData_h23.p()) as *const Pattern;
            Pattern::Get(this_3)
        }
        js_date_time_format_hour_cycle::kH24 => {
            let this_4 = LazyInstanceImpl_Pattern_37b9::base_Pointer_f460d(GetPatternData_h24.p()) as *const Pattern;
            Pattern::Get(this_4)
        }
        js_date_time_format_hour_cycle::kUndefined => {
            let this_5 =
                LazyInstanceImpl_Pattern_64a7::base_Pointer_d85ad(GetPatternData_hDefault.p()) as *const Pattern;
            Pattern::Get(this_5)
        }
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub static GetPatternData_h11: rt::Global<LazyInstanceImpl_Pattern_09c6> = rt::Global::zeroed();

pub static GetPatternData_h12: rt::Global<LazyInstanceImpl_Pattern_931b> = rt::Global::zeroed();

pub static GetPatternData_h23: rt::Global<LazyInstanceImpl_Pattern_6f6d> = rt::Global::zeroed();

pub static GetPatternData_h24: rt::Global<LazyInstanceImpl_Pattern_37b9> = rt::Global::zeroed();

pub static GetPatternData_hDefault: rt::Global<LazyInstanceImpl_Pattern_64a7> = rt::Global::zeroed();

pub unsafe fn GetGMTTzID(ret: *mut basic_string<i8>, input: *const basic_string<i8>) {
    rt::local!(ret_, basic_string<i8>);
    <basic_string<i8>>::ctor_0(ret_, c"Etc/GMT".as_ptr(), rt::zeroed!(allocator<i8>));
    let _ret = rt::guard(ret_);
    match <basic_string<i8>>::__Cr_length_const_f9999(input) {
        8 => {
            if *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 7) as u8 == b'0' {
                op_add_i8_char_traits_i8_allocator_i8(ret, ret_, b'0' as i8);
                return;
            }
        }
        9 => {
            if (*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 7) as u8 == b'+'
                || *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 7) as u8 == b'-')
                && base_IsInRange_T_T_T_20_32219(
                    *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 8),
                    b'0' as i8,
                    b'9' as i8,
                )
            {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_1.p(),
                        ret_,
                        *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 7),
                    );
                    op_add_i8_char_traits_i8_allocator_i8_3759(
                        ret,
                        t_1.live(),
                        *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 8),
                    );
                }
                return;
            }
        }
        10 => {
            if (*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 7) as u8 == b'+'
                || *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 7) as u8 == b'-')
                && *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 8) as u8 == b'1'
                && base_IsInRange_T_T_T_20_32219(
                    *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 9),
                    b'0' as i8,
                    b'4' as i8,
                )
            {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3759(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_3.p(),
                                ret_,
                                *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 7),
                            );
                            t_3.live()
                        },
                        *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 8),
                    );
                    op_add_i8_char_traits_i8_allocator_i8_3759(
                        ret,
                        t_2.live(),
                        *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(input, 9),
                    );
                }
                return;
            }
        }
        _ => {}
    }
    <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
}

/// Locale independenty version of isalpha for ascii range. This will return
/// false if the ch is alpha but not in ascii range.
pub unsafe fn IsAsciiAlpha(ch: i8) -> bool {
    base_IsInRange_T_T_T_20_32219(ch, b'A' as i8, b'Z' as i8)
        || base_IsInRange_T_T_T_20_32219(ch, b'a' as i8, b'z' as i8)
}

/// Locale independent toupper for ascii range. This will not return İ (dotted I)
/// for i under Turkish locale while std::toupper may.
pub unsafe fn LocaleIndependentAsciiToUpper(ch: i8) -> i8 {
    (if base_IsInRange_T_T_T_20_32219(ch, b'a' as i8, b'z' as i8) {
        (ch as i32).wrapping_sub(b'a' as i32).wrapping_add(b'A' as i32)
    } else {
        ch as i32
    }) as i8
}

/// Locale independent tolower for ascii range.
pub unsafe fn LocaleIndependentAsciiToLower(ch: i8) -> i8 {
    (if base_IsInRange_T_T_T_20_32219(ch, b'A' as i8, b'Z' as i8) {
        (ch as i32).wrapping_sub(b'A' as i32).wrapping_add(b'a' as i32)
    } else {
        ch as i32
    }) as i8
}

/// Returns titlecased location, bueNos_airES -> Buenos_Aires
/// or ho_cHi_minH -> Ho_Chi_Minh. It is locale-agnostic and only
/// deals with ASCII only characters.
/// 'of', 'au' and 'es' are special-cased and lowercased.
/// ICU's timezone parsing is case sensitive, but ECMAScript is case insensitive
pub unsafe fn ToTitleCaseTimezoneLocation(ret: *mut basic_string<i8>, input: *const basic_string<i8>) {
    rt::local!(title_cased, basic_string<i8>);
    <basic_string<i8>>::ctor(title_cased);
    let _title_cased = rt::guard(title_cased);
    let mut word_length: i32 = 0;
    for ch in rt::values(
        <basic_string<i8>>::__Cr_begin_const_a7072(input).__i_,
        <basic_string<i8>>::__Cr_end_const_83253(input).__i_,
    ) {
        // Convert first char to upper case, the rest to lower case
        if IsAsciiAlpha(ch) {
            <basic_string<i8>>::op_add_assign(
                title_cased,
                if word_length == 0 { LocaleIndependentAsciiToUpper(ch) } else { LocaleIndependentAsciiToLower(ch) },
            );
            word_length = word_length.wrapping_add(1);
        } else if ch as u8 == b'_' || ch as u8 == b'-' || ch as u8 == b'/' {
            // Special case Au/Es/Of to be lower case.
            if word_length == 2 {
                let pos = <basic_string<i8>>::__Cr_length_const_f9999(title_cased).wrapping_sub(2);
                let substr =
                    <basic_string<i8>>::to_string_view(title_cased).__Cr_substr_usize_usize_const_620df(pos, 2);
                if op_eq_i8_char_traits_i8_1(
                    substr,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Of".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                ) || op_eq_i8_char_traits_i8_1(
                    substr,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Es".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                ) || op_eq_i8_char_traits_i8_1(
                    substr,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Au".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    *<basic_string<i8>>::__Cr_op_index_usize_7901d(title_cased, pos) =
                        LocaleIndependentAsciiToLower(*<basic_string<i8>>::__Cr_op_index_usize_7901d(title_cased, pos));
                }
            }
            <basic_string<i8>>::op_add_assign(title_cased, ch);
            word_length = 0;
        } else {
            // Invalid input
            <basic_string<i8>>::ctor(ret);
            return;
        }
    }
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, title_cased);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialTimeZoneMap {
    pub map_: map_string_string,
}

impl SpecialTimeZoneMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_string_string::ctor(&raw mut (*this).map_);
        Self::Add(this, c"America/Argentina/ComodRivadavia".as_ptr());
        Self::Add(this, c"America/Knox_IN".as_ptr());
        Self::Add(this, c"Antarctica/DumontDUrville".as_ptr());
        Self::Add(this, c"Antarctica/McMurdo".as_ptr());
        Self::Add(this, c"Australia/ACT".as_ptr());
        Self::Add(this, c"Australia/LHI".as_ptr());
        Self::Add(this, c"Australia/NSW".as_ptr());
        Self::Add(this, c"Brazil/DeNoronha".as_ptr());
        Self::Add(this, c"Chile/EasterIsland".as_ptr());
        Self::Add(this, c"GB".as_ptr());
        Self::Add(this, c"GB-Eire".as_ptr());
        Self::Add(this, c"Mexico/BajaNorte".as_ptr());
        Self::Add(this, c"Mexico/BajaSur".as_ptr());
        Self::Add(this, c"NZ".as_ptr());
        Self::Add(this, c"NZ-CHAT".as_ptr());
        Self::Add(this, c"W-SU".as_ptr());
    }

    #[inline]
    pub unsafe fn Find(ret: *mut basic_string<i8>, this: *mut Self, id: *const basic_string<i8>) {
        let it = map_string_string::__Cr_find_string_ref_ad113(&raw mut (*this).map_, id);
        if __Cr_op_ne_T_T_c0603::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(
            it,
            map_string_string::end::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(&raw mut (*this).map_),
        ) {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                ret,
                &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            );
            return;
        }
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, mut id: *const i8) {
        rt::local!(upper, basic_string<i8>);
        <basic_string<i8>>::ctor_0(upper, id, rt::zeroed!(allocator<i8>));
        let _upper = rt::guard(upper);
        transform_6d81(
            <basic_string<i8>>::__Cr_begin_97e26(upper),
            <basic_string<i8>>::end(upper),
            <basic_string<i8>>::__Cr_begin_97e26(upper),
            Some(LocaleIndependentAsciiToUpper),
        );
        {
            rt::temp!(t_1, pair_const_string_const_string);
            pair_const_string_const_string::ctor_string_ref_i8_ptr_ref_0(t_1.p(), upper, &raw mut id);
            map_string_string::__Cr_insert_pair_const_string_string_ref_87da0(&raw mut (*this).map_, t_1.live());
        }
    }
}

impl JSDateTimeFormat {
    /// Return the time zone id which match ICU's expectation of title casing
    /// return empty string when error.
    pub unsafe fn CanonicalizeTimeZoneID(ret: *mut basic_string<i8>, input: *const basic_string<i8>) {
        rt::local!(upper, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(upper, input);
        let _upper = rt::guard(upper);
        transform_6d81(
            <basic_string<i8>>::__Cr_begin_97e26(upper),
            <basic_string<i8>>::end(upper),
            <basic_string<i8>>::__Cr_begin_97e26(upper),
            Some(LocaleIndependentAsciiToUpper),
        );
        if <basic_string<i8>>::__Cr_length_const_f9999(upper) == 3 {
            if op_eq_i8_char_traits_i8_allocator_i8(upper, c"GMT".as_ptr()) {
                <basic_string<i8>>::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            // For id such as "CET", return upper case.
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, upper);
            return;
        } else if <basic_string<i8>>::__Cr_length_const_f9999(upper) == 7
            && b'0' as i8 <= *<basic_string<i8>>::__Cr_op_index_usize_7901d(upper, 3)
            && *<basic_string<i8>>::__Cr_op_index_usize_7901d(upper, 3) <= b'9' as i8
        {
            // For id such as "CST6CDT", return upper case.
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, upper);
            return;
        } else if <basic_string<i8>>::__Cr_length_const_f9999(upper) > 3 {
            if rt::memcmp(
                <basic_string<i8>>::__Cr_c_str_const_e0295(upper) as *const rt::c_void,
                c"ETC".as_ptr() as *const rt::c_void,
                3usize,
            ) == 0
            {
                if op_eq_i8_char_traits_i8_allocator_i8(upper, c"ETC/UTC".as_ptr())
                    || op_eq_i8_char_traits_i8_allocator_i8(upper, c"ETC/GMT".as_ptr())
                    || op_eq_i8_char_traits_i8_allocator_i8(upper, c"ETC/UCT".as_ptr())
                {
                    <basic_string<i8>>::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                if strncmp(<basic_string<i8>>::__Cr_c_str_const_e0295(upper), c"ETC/GMT".as_ptr(), 7) == 0 {
                    GetGMTTzID(ret, input);
                    return;
                }
            } else if rt::memcmp(
                <basic_string<i8>>::__Cr_c_str_const_e0295(upper) as *const rt::c_void,
                c"GMT".as_ptr() as *const rt::c_void,
                3usize,
            ) == 0
            {
                if op_eq_i8_char_traits_i8_allocator_i8(upper, c"GMT0".as_ptr())
                    || op_eq_i8_char_traits_i8_allocator_i8(upper, c"GMT+0".as_ptr())
                    || op_eq_i8_char_traits_i8_allocator_i8(upper, c"GMT-0".as_ptr())
                {
                    <basic_string<i8>>::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
            } else if rt::memcmp(
                <basic_string<i8>>::__Cr_c_str_const_e0295(upper) as *const rt::c_void,
                c"US/".as_ptr() as *const rt::c_void,
                3usize,
            ) == 0
            {
                ToTitleCaseTimezoneLocation(ret, input);
                let _title = rt::guard(ret);
                if <basic_string<i8>>::__Cr_length_const_f9999(ret) >= 2 {
                    // Change "Us/" to "US/"
                    *<basic_string<i8>>::__Cr_op_index_usize_7901d(ret, 1) = b'S' as i8;
                }
                core::mem::forget(_title);
                return;
            } else if strncmp(<basic_string<i8>>::__Cr_c_str_const_e0295(upper), c"SYSTEMV/".as_ptr(), 8) == 0 {
                <basic_string<i8>>::replace(upper, 0, 8, c"SystemV/".as_ptr());
                <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, upper);
                return;
            }
        }
        // We expect only _, '-' and / beside ASCII letters.

        let mut special_case = rt::room!(basic_string<i8>);
        SpecialTimeZoneMap::Find(
            &raw mut special_case,
            LazyInstanceImpl_2e52::base_Pointer_63e87(
                JSDateTimeFormat_CanonicalizeTimeZoneID_special_time_zone_map.p(),
            ),
            upper,
        );
        let _special_case = rt::guard(&raw mut special_case);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const special_case) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, &raw mut special_case);
            return;
        }
        ToTitleCaseTimezoneLocation(ret, input);
    }
}

// We expect only _, '-' and / beside ASCII letters.

pub static JSDateTimeFormat_CanonicalizeTimeZoneID_special_time_zone_map: rt::Global<LazyInstanceImpl_2e52> =
    rt::Global::zeroed();

pub unsafe fn DateTimeStyleAsString(
    isolate: *mut Isolate,
    style: JSDateTimeFormat_DateTimeStyle,
) -> DirectHandle<String_> {
    match style {
        js_date_time_format_date_time_style::kFull => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_full_string_56d97(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_date_time_format_date_time_style::kLong => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_long_string_3756f(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_date_time_format_date_time_style::kMedium => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_medium_string_24834(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_date_time_format_date_time_style::kShort => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_short_string_8b845(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        js_date_time_format_date_time_style::kUndefined => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn FractionalSecondDigitsFromPattern(pattern: *const basic_string<i8>) -> i32 {
    let mut result: i32 = 0;
    let mut i: usize = 0;
    while i < <basic_string<i8>>::__Cr_length_const_f9999(pattern) && result < 3 {
        if *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(pattern, i) as u8 == b'S' {
            result = result.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    result
}

impl JSDateTimeFormat {
    pub unsafe fn TimeZoneId(isolate: *mut Isolate, tz: *const TimeZone) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        rt::local!(time_zone, UnicodeString);
        UnicodeString::ctor(time_zone);
        let _time_zone = rt::guard(time_zone);
        TimeZone::getID(tz, time_zone);
        rt::local!(canonical_time_zone, UnicodeString);
        UnicodeString::ctor(canonical_time_zone);
        let _canonical_time_zone = rt::guard(canonical_time_zone);
        if UnicodeString::op_eq_u16_array_void(
            time_zone,
            (const { &rt::utf16::<4>("GMT") }).as_ptr() as *const [u16; 4],
        ) {
            UnicodeString::op_assign_u16_array_void(
                canonical_time_zone,
                (const { &rt::utf16::<7>("+00:00") }).as_ptr() as *const [u16; 7],
            );
        } else {
            let mut status = U_ZERO_ERROR;
            getCanonicalID(time_zone, canonical_time_zone, &raw mut status);
            if U_FAILURE(status) != 0 {
                // When the time_zone is neither a known system time zone ID nor a
                // valid custom time zone ID, the status is a failure.
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                );
            }
        }
        let mut timezone_value = DirectHandle::<String_>::new();
        if !Intl::TimeZoneIdToString_Isolate_ptr(isolate, canonical_time_zone)
            .internal_To_T_const_85_50569(&raw mut timezone_value)
        {
            return DirectHandle::<Object>::new();
        }
        DirectHandle::<Object>::new_T_669::<String_>(timezone_value)
    }
}

pub unsafe fn GetCalendar(isolate: *mut Isolate, simple_date_format: *const SimpleDateFormat) -> DirectHandle<String_> {
    // getType() returns legacy calendar type name instead of LDML/BCP47 calendar
    // key values. intl.js maps them to BCP47 values for key "ca".
    // TODO(jshin): Consider doing it here, instead.
    rt::local!(calendar_str, basic_string<i8>);
    let this_1 = ((**(simple_date_format as *const *const DateFormat_vtable)).getCalendar)(
        simple_date_format as *const DateFormat,
    );
    <basic_string<i8>>::ctor_0(
        calendar_str,
        ((**(this_1 as *const *const Calendar_vtable)).getType)(this_1),
        rt::zeroed!(allocator<i8>),
    );
    let _calendar_str = rt::guard(calendar_str);
    // Maps ICU calendar names to LDML/BCP47 types for key 'ca'.
    // See typeMap section in third_party/icu/source/data/misc/keyTypeData.txt
    // and
    // http://www.unicode.org/repos/cldr/tags/latest/common/bcp47/calendar.xml
    if op_eq_i8_char_traits_i8_allocator_i8(calendar_str, c"gregorian".as_ptr()) {
        <basic_string<i8>>::op_assign_i8_ptr(calendar_str, c"gregory".as_ptr());
    } else if op_eq_i8_char_traits_i8_allocator_i8(calendar_str, c"ethiopic-amete-alem".as_ptr()) {
        <basic_string<i8>>::op_assign_i8_ptr(calendar_str, c"ethioaa".as_ptr());
    }
    DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            <basic_string<i8>>::__Cr_c_str_const_e0295(calendar_str),
            allocation_type::kYoung,
        ),
    )
}

pub unsafe fn GetTimeZone(isolate: *mut Isolate, simple_date_format: *const SimpleDateFormat) -> DirectHandle<Object> {
    JSDateTimeFormat::TimeZoneId(
        isolate,
        getTimeZone(((**(simple_date_format as *const *const DateFormat_vtable)).getCalendar)(
            simple_date_format as *const DateFormat,
        )),
    )
}

impl JSDateTimeFormat {
    pub unsafe fn Calendar(isolate: *mut Isolate, date_time_format: DirectHandle<Self>) -> DirectHandle<String_> {
        GetCalendar(
            isolate,
            Managed_Ptr::<SimpleDateFormat>::op_deref(
                &mut rt::scoped(Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
                    Self::icu_simple_date_format(
                        date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow(),
                ))
                .0,
            ),
        )
    }

    pub unsafe fn TimeZone(isolate: *mut Isolate, date_time_format: DirectHandle<Self>) -> DirectHandle<Object> {
        GetTimeZone(
            isolate,
            Managed_Ptr::<SimpleDateFormat>::op_deref(
                &mut rt::scoped(Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
                    Self::icu_simple_date_format(
                        date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow(),
                ))
                .0,
            ),
        )
    }

    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
    pub unsafe fn ResolvedOptions(
        isolate: *mut Isolate,
        date_time_format: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let options = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            Self::locale(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let mut icu_locale = Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
            Self::icu_locale(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _icu_locale = rt::guard(&raw mut icu_locale);
        let mut icu_simple_date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
            Self::icu_simple_date_format(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        );
        let _icu_simple_date_format = rt::guard(&raw mut icu_simple_date_format);
        let timezone = Self::TimeZone(isolate, date_time_format);
        // Ugly hack. ICU doesn't expose numbering system in any way, so we have
        // to assume that for given locale NumberingSystem constructor produces the
        // same digits as NumberFormat/Calendar would.
        // Tracked by https://unicode-org.atlassian.net/browse/ICU-13431
        rt::local!(numbering_system, basic_string<i8>);
        Intl::GetNumberingSystem(numbering_system, Managed_Ptr::<Locale>::op_deref(&raw mut icu_locale));
        let _numbering_system = rt::guard(numbering_system);
        rt::local!(pattern_unicode, UnicodeString);
        UnicodeString::ctor(pattern_unicode);
        let _pattern_unicode = rt::guard(pattern_unicode);
        let this_1 =
            Managed_Ptr::<SimpleDateFormat>::op_arrow(&raw mut icu_simple_date_format) as *const SimpleDateFormat;
        ((**(this_1 as *const *const SimpleDateFormat_vtable)).toPattern)(this_1, pattern_unicode);
        rt::local!(pattern, basic_string<i8>);
        <basic_string<i8>>::ctor(pattern);
        let _pattern = rt::guard(pattern);
        UnicodeString::toUTF8String_string(pattern_unicode, pattern);
        // 5. For each row of Table 6, except the header row, in table order, do
        // Table 6: Resolved Options of DateTimeFormat Instances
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
        JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_locale_string_a0be2(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(locale),
            v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
        );
        let calendar = Self::Calendar(isolate, date_time_format);
        JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_calendar_string_5021e(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(calendar),
            v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
        );
        if !<basic_string<i8>>::__Cr_empty_const_672c8(numbering_system) {
            JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_numberingSystem_string_b1c4d(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        factory as *mut FactoryBase<Factory>,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(numbering_system),
                        allocation_type::kYoung,
                    ),
                ),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            );
        }
        JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_timeZone_string_6e79c(factory as *mut FactoryBase<Factory>),
            ),
            timezone,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
        );
        // 5.b.i. Let hc be dtf.[[HourCycle]].
        let hc = Self::hour_cycle(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if hc != js_date_time_format_hour_cycle::kUndefined {
            JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_hourCycle_string_56e31(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Self::HourCycleAsString(
                    date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            );
            match hc {
                //  ii. If hc is "h11" or "h12", let v be true.
                js_date_time_format_hour_cycle::kH11 | js_date_time_format_hour_cycle::kH12 => {
                    JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                        isolate,
                        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_hour12_string_d3c1c(factory as *mut FactoryBase<Factory>),
                        ),
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<True>(
                            FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>),
                        ),
                        v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
                    );
                }
                // iii. Else if, hc is "h23" or "h24", let v be false.
                js_date_time_format_hour_cycle::kH23 | js_date_time_format_hour_cycle::kH24 => {
                    JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                        isolate,
                        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_hour12_string_d3c1c(factory as *mut FactoryBase<Factory>),
                        ),
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<False>(
                            FactoryBase::<Factory>::internal_false_value_4ebcb(factory as *mut FactoryBase<Factory>),
                        ),
                        v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
                    );
                }
                // iv. Else, let v be undefined.
                js_date_time_format_hour_cycle::kUndefined => {}
                _ => {}
            }
        }
        // If dateStyle and timeStyle are undefined, then internal slots
        // listed in "Table 1: Components of date and time formats" will be set
        // in Step 33.f.iii.1 of InitializeDateTimeFormat
        if Self::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == js_date_time_format_date_time_style::kUndefined
            && Self::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == js_date_time_format_date_time_style::kUndefined
        {
            let range_1 = GetPatternItems();
            for item in
                rt::each(vector_PatternItem::begin_const(range_1).__i_, vector_PatternItem::end_const(range_1).__i_)
            {
                // fractionalSecondsDigits need to be added before timeZoneName
                if (*item).property == date_time_property::kTimeZoneName {
                    let fsd = FractionalSecondDigitsFromPattern(pattern);
                    if fsd > 0 {
                        JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                            isolate,
                            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                                FactoryBase::<Factory>::internal_fractionalSecondDigits_string_d6a1e(
                                    factory as *mut FactoryBase<Factory>,
                                ),
                            ),
                            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                                FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, fsd),
                            ),
                            v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
                        );
                    }
                }
                for pair in rt::each(
                    vector_PatternMap::begin_const(&raw const (*item).pairs).__i_,
                    vector_PatternMap::end_const(&raw const (*item).pairs).__i_,
                ) {
                    if <basic_string<i8>>::find_i8_ptr_usize_const(pattern, (*pair).pattern, 0) != usize::MAX {
                        JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                            isolate,
                            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(GetPropertyString(
                                factory,
                                (*item).property,
                            )),
                            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                                    factory as *mut FactoryBase<Factory>,
                                    (*pair).value,
                                    allocation_type::kYoung,
                                ),
                            ),
                            v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
                        );
                        break;
                    }
                }
            }
        }
        // dateStyle
        if Self::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != js_date_time_format_date_time_style::kUndefined
        {
            JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_dateStyle_string_37316(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DateTimeStyleAsString(
                    isolate,
                    Self::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            );
        }
        // timeStyle
        if Self::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != js_date_time_format_date_time_style::kUndefined
        {
            JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_timeStyle_string_c998f(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(DateTimeStyleAsString(
                    isolate,
                    Self::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                )),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            );
        }
        MaybeDirectHandle::<JSObject>::new_T_259::<JSObject>(options)
    }
}

/// https://tc39.es/ecma262/#sec-temporal-istemporalobject
pub unsafe fn IsTemporalObject(value: DirectHandle<Object>) -> bool {
    // 1. If Type(value) is not Object, then
    if !IsJSReceiver(value.internal_op_deref_const_1a7e3()) {
        // a. Return false.
        return false;
    }
    // 2. If value does not have an [[InitializedTemporalDate]],
    // [[InitializedTemporalTime]], [[InitializedTemporalDateTime]],
    // [[InitializedTemporalZonedDateTime]], [[InitializedTemporalYearMonth]],
    // [[InitializedTemporalMonthDay]], or [[InitializedTemporalInstant]] internal
    // slot, then
    if !IsJSTemporalPlainDate(value.internal_op_deref_const_1a7e3())
        && !IsJSTemporalPlainTime(value.internal_op_deref_const_1a7e3())
        && !IsJSTemporalPlainDateTime(value.internal_op_deref_const_1a7e3())
        && !IsJSTemporalZonedDateTime(value.internal_op_deref_const_1a7e3())
        && !IsJSTemporalPlainYearMonth(value.internal_op_deref_const_1a7e3())
        && !IsJSTemporalPlainMonthDay(value.internal_op_deref_const_1a7e3())
        && !IsJSTemporalInstant(value.internal_op_deref_const_1a7e3())
    {
        // a. Return false.
        return false;
    }
    // 3. Return true.
    true
}

/// https://tc39.es/ecma262/#sec-temporal-sametemporaltype
pub unsafe fn SameTemporalType(x: DirectHandle<Object>, y: DirectHandle<Object>) -> bool {
    // 1. If either of ! IsTemporalObject(x) or ! IsTemporalObject(y) is false,
    // return false.
    if !IsTemporalObject(x) {
        return false;
    }
    if !IsTemporalObject(y) {
        return false;
    }
    // 2. If x has an [[InitializedTemporalDate]] internal slot and y does not,
    // return false.
    if IsJSTemporalPlainDate(x.internal_op_deref_const_1a7e3())
        && !IsJSTemporalPlainDate(y.internal_op_deref_const_1a7e3())
    {
        return false;
    }
    // 3. If x has an [[InitializedTemporalTime]] internal slot and y does not,
    // return false.
    if IsJSTemporalPlainTime(x.internal_op_deref_const_1a7e3())
        && !IsJSTemporalPlainTime(y.internal_op_deref_const_1a7e3())
    {
        return false;
    }
    // 4. If x has an [[InitializedTemporalDateTime]] internal slot and y does
    // not, return false.
    if IsJSTemporalPlainDateTime(x.internal_op_deref_const_1a7e3())
        && !IsJSTemporalPlainDateTime(y.internal_op_deref_const_1a7e3())
    {
        return false;
    }
    // 5. If x has an [[InitializedTemporalZonedDateTime]] internal slot and y
    // does not, return false.
    if IsJSTemporalZonedDateTime(x.internal_op_deref_const_1a7e3())
        && !IsJSTemporalZonedDateTime(y.internal_op_deref_const_1a7e3())
    {
        return false;
    }
    // 6. If x has an [[InitializedTemporalYearMonth]] internal slot and y does
    // not, return false.
    if IsJSTemporalPlainYearMonth(x.internal_op_deref_const_1a7e3())
        && !IsJSTemporalPlainYearMonth(y.internal_op_deref_const_1a7e3())
    {
        return false;
    }
    // 7. If x has an [[InitializedTemporalMonthDay]] internal slot and y does
    // not, return false.
    if IsJSTemporalPlainMonthDay(x.internal_op_deref_const_1a7e3())
        && !IsJSTemporalPlainMonthDay(y.internal_op_deref_const_1a7e3())
    {
        return false;
    }
    // 8. If x has an [[InitializedTemporalInstant]] internal slot and y does not,
    // return false.
    if IsJSTemporalInstant(x.internal_op_deref_const_1a7e3()) && !IsJSTemporalInstant(y.internal_op_deref_const_1a7e3())
    {
        return false;
    }
    // 9. Return true.
    true
}

pub type PatternKind = i32;
pub mod pattern_kind {
    pub const kDate: i32 = 0;
    pub const kPlainDate: i32 = 1;
    pub const kPlainDateTime: i32 = 2;
    pub const kPlainTime: i32 = 3;
    pub const kPlainYearMonth: i32 = 4;
    pub const kPlainMonthDay: i32 = 5;
    pub const kInstant: i32 = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeValueRecord {
    pub epoch_milliseconds: f64,
    pub kind: PatternKind,
    pub is_plain: bool,
}

pub unsafe fn CalendarEquals(kind: temporal_rs_AnyCalendarKind, date_time_format: *const SimpleDateFormat) -> bool {
    let this_1 =
        ((**(date_time_format as *const *const DateFormat_vtable)).getCalendar)(date_time_format as *const DateFormat);
    let other_kind = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(((**(this_1
        as *const *const Calendar_vtable))
        .getType)(this_1));
    // Note: some calendars have aliases, and "islamic" encompasses all Islamic
    // calendars
    //
    // We unfortuantely have to string match against ICU4C's values. We could
    // potentially get away with parsing AnyCalendarKind from string, however
    // ICU4C has slightly different calendar name behavior from ICU4X around
    // islamic calendars. This works for now, and perhaps temporal_rs can add
    // a match_icu4c_calendar function to move this logic out of V8.
    match kind.to_Value() {
        temporal_rs_AnyCalendarKind::Buddhist => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"buddhist".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::Chinese => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"chinese".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::Coptic => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"coptic".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::Dangi => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"dangi".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::Ethiopian => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ethiopic".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::EthiopianAmeteAlem => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ethiopic-amete-alem".as_ptr(),
                    __size_: 19,
                    _of: std::marker::PhantomData,
                },
            ) || op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ethioaa".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::Gregorian => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"gregorian".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::Hebrew => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"hebrew".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::Indian => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"indian".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::HijriTabularTypeIIFriday => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"islamic-civil".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
            ) || op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"islamicc".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            ) || op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"islamic".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::HijriTabularTypeIIThursday => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"islamic-tbla".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
            ) || op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"islamic".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::HijriUmmAlQura => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"islamic-umalqura".as_ptr(),
                    __size_: 16,
                    _of: std::marker::PhantomData,
                },
            ) || op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"islamic".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::Iso => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"iso8601".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::Japanese | temporal_rs_AnyCalendarKind::JapaneseExtended => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"japanese".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::Persian => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"persian".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            );
        }
        temporal_rs_AnyCalendarKind::Roc => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"roc".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
            );
        }
        _ => {}
    }
    // Exhaustive match
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalinstant
pub unsafe fn HandleDateTimeTemporalInstant(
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

    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let milliseconds = Instant::epoch_milliseconds(CppGCManaged::<Instant>::raw::<{ TypeIdForManaged_Instant::value }>(
        JSTemporalInstant::instant(instant.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        no_gc,
    )) as f64;
    v8_Just_T_148_b0ff5::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: milliseconds,
        kind: pattern_kind::kInstant,
        is_plain: false,
    })
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalyearmonth
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalmonthday
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldatetime
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldate
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaltime
pub unsafe fn HandleDateTimeTemporalGeneric_JSTemporalPlainDate(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<JSTemporalPlainDate>,
) -> Maybe<DateTimeValueRecord> {
    let mut icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Calendar::kind(PlainDate::calendar(CppGCManaged_Ptr::<PlainDate>::op_arrow(
        &mut rt::scoped(JSTemporalPlainDate::wrapped_rust(
            temporal.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ))
        .0,
    )));
    let mut throw_mismatch_calendar =
        !CalendarEquals(calendar_kind, Managed_Ptr::<SimpleDateFormat>::op_deref(&raw mut icu_date_format));
    throw_mismatch_calendar &= calendar_kind.to_Value() != temporal_rs_AnyCalendarKind::Iso;
    if throw_mismatch_calendar {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kMismatchedCalendars)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    let mut epoch_milliseconds: isize = 0;
    if !Maybe::<isize>::v8_To_T_const_78c1d(
        &JSTemporalPlainDate::GetEpochMillisecondsForUtc(
            temporal.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        ),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    v8_Just_T_148_b0ff5::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

pub unsafe fn HandleDateTimeTemporalGeneric_JSTemporalPlainDateTime(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<JSTemporalPlainDateTime>,
) -> Maybe<DateTimeValueRecord> {
    let mut icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Calendar::kind(PlainDateTime::calendar(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(
        &mut rt::scoped(JSTemporalPlainDateTime::wrapped_rust(
            temporal.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ))
        .0,
    )));
    let mut throw_mismatch_calendar =
        !CalendarEquals(calendar_kind, Managed_Ptr::<SimpleDateFormat>::op_deref(&raw mut icu_date_format));
    throw_mismatch_calendar &= calendar_kind.to_Value() != temporal_rs_AnyCalendarKind::Iso;
    if throw_mismatch_calendar {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kMismatchedCalendars)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    let mut epoch_milliseconds: isize = 0;
    if !Maybe::<isize>::v8_To_T_const_78c1d(
        &JSTemporalPlainDateTime::GetEpochMillisecondsForUtc(
            temporal.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        ),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    v8_Just_T_148_b0ff5::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

pub unsafe fn HandleDateTimeTemporalGeneric_JSTemporalPlainMonthDay(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<JSTemporalPlainMonthDay>,
) -> Maybe<DateTimeValueRecord> {
    let mut icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Calendar::kind(PlainMonthDay::calendar(CppGCManaged_Ptr::<PlainMonthDay>::op_arrow(
        &mut rt::scoped(JSTemporalPlainMonthDay::wrapped_rust(
            temporal.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ))
        .0,
    )));
    let throw_mismatch_calendar =
        !CalendarEquals(calendar_kind, Managed_Ptr::<SimpleDateFormat>::op_deref(&raw mut icu_date_format));
    if throw_mismatch_calendar {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kMismatchedCalendars)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    let mut epoch_milliseconds: isize = 0;
    if !Maybe::<isize>::v8_To_T_const_78c1d(
        &JSTemporalPlainMonthDay::GetEpochMillisecondsForUtc(
            temporal.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        ),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    v8_Just_T_148_b0ff5::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

pub unsafe fn HandleDateTimeTemporalGeneric_JSTemporalPlainTime(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<JSTemporalPlainTime>,
) -> Maybe<DateTimeValueRecord> {
    let mut icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // Onlt perform this check for calendared types (not Time)
    let mut epoch_milliseconds: isize = 0;
    if !Maybe::<isize>::v8_To_T_const_78c1d(
        &JSTemporalPlainTime::GetEpochMillisecondsForUtc(
            temporal.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        ),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    v8_Just_T_148_b0ff5::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

pub unsafe fn HandleDateTimeTemporalGeneric_JSTemporalPlainYearMonth(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<JSTemporalPlainYearMonth>,
) -> Maybe<DateTimeValueRecord> {
    let mut icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Calendar::kind(PlainYearMonth::calendar(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(
        &mut rt::scoped(JSTemporalPlainYearMonth::wrapped_rust(
            temporal.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ))
        .0,
    )));
    let throw_mismatch_calendar =
        !CalendarEquals(calendar_kind, Managed_Ptr::<SimpleDateFormat>::op_deref(&raw mut icu_date_format));
    if throw_mismatch_calendar {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kMismatchedCalendars)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    let mut epoch_milliseconds: isize = 0;
    if !Maybe::<isize>::v8_To_T_const_78c1d(
        &JSTemporalPlainYearMonth::GetEpochMillisecondsForUtc(
            temporal.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        ),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    v8_Just_T_148_b0ff5::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalyearmonth
pub unsafe fn HandleDateTimeTemporalYearMonth(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_year_month: DirectHandle<JSTemporalPlainYearMonth>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::v8_To_T_const_14235(
        &HandleDateTimeTemporalGeneric_JSTemporalPlainYearMonth(
            isolate,
            date_time_format,
            pattern_kind::kPlainYearMonth,
            temporal_year_month,
        ),
        &raw mut res,
    ) {
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainYearMonthFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainYearMonthFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if JSDateTimeFormat::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        == js_date_time_format_date_time_style::kUndefined
        && JSDateTimeFormat::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != js_date_time_format_date_time_style::kUndefined
    {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<JSTemporalPlainYearMonth>(
                    Isolate::factory(isolate),
                    message_template::kInvalidArgumentForTemporal,
                    temporal_year_month,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    v8_Just_T_140_d378b::<DateTimeValueRecord>(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalmonthday
pub unsafe fn HandleDateTimeTemporalMonthDay(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_month_day: DirectHandle<JSTemporalPlainMonthDay>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::v8_To_T_const_14235(
        &HandleDateTimeTemporalGeneric_JSTemporalPlainMonthDay(
            isolate,
            date_time_format,
            pattern_kind::kPlainMonthDay,
            temporal_month_day,
        ),
        &raw mut res,
    ) {
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainMonthDayFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainMonthDayFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if JSDateTimeFormat::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        == js_date_time_format_date_time_style::kUndefined
        && JSDateTimeFormat::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != js_date_time_format_date_time_style::kUndefined
    {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<JSTemporalPlainMonthDay>(
                    Isolate::factory(isolate),
                    message_template::kInvalidArgumentForTemporal,
                    temporal_month_day,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    v8_Just_T_140_d378b::<DateTimeValueRecord>(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldatetime
pub unsafe fn HandleDateTimeTemporalDateTime(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    date_time: DirectHandle<JSTemporalPlainDateTime>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    HandleDateTimeTemporalGeneric_JSTemporalPlainDateTime(
        isolate,
        date_time_format,
        pattern_kind::kPlainDateTime,
        date_time,
    )
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldate
pub unsafe fn HandleDateTimeTemporalDate(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_date: DirectHandle<JSTemporalPlainDate>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::v8_To_T_const_14235(
        &HandleDateTimeTemporalGeneric_JSTemporalPlainDate(
            isolate,
            date_time_format,
            pattern_kind::kPlainDate,
            temporal_date,
        ),
        &raw mut res,
    ) {
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainDateFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if JSDateTimeFormat::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        == js_date_time_format_date_time_style::kUndefined
        && JSDateTimeFormat::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != js_date_time_format_date_time_style::kUndefined
    {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<JSTemporalPlainDate>(
                    Isolate::factory(isolate),
                    message_template::kInvalidArgumentForTemporal,
                    temporal_date,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    v8_Just_T_140_d378b::<DateTimeValueRecord>(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaltime
pub unsafe fn HandleDateTimeTemporalTime(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_time: DirectHandle<JSTemporalPlainTime>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::v8_To_T_const_14235(
        &HandleDateTimeTemporalGeneric_JSTemporalPlainTime(
            isolate,
            date_time_format,
            pattern_kind::kPlainTime,
            temporal_time,
        ),
        &raw mut res,
    ) {
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainTimeFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainTimeFormat]] is null when timeStyle is undefined and
    // dateStyle is not undefined.
    if JSDateTimeFormat::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        != js_date_time_format_date_time_style::kUndefined
        && JSDateTimeFormat::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == js_date_time_format_date_time_style::kUndefined
    {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<JSTemporalPlainTime>(
                    Isolate::factory(isolate),
                    message_template::kInvalidArgumentForTemporal,
                    temporal_time,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    v8_Just_T_140_d378b::<DateTimeValueRecord>(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimeothers
pub unsafe fn HandleDateTimeOthers(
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
    if IsUndefined(x_obj.internal_op_deref_const_1a7e3()) {
        // a. Set x to ! Call(%Date.now%, undefined).
        x = JSDate::CurrentTimeValue(isolate) as f64;
        // 5. Else,
    } else {
        // a. Set x to ? ToNumber(x).
        if !Object::ToNumber_Object_DirectHandle(isolate, x_obj).internal_To_T_const_289_76f8d::<Object>(&raw mut x_obj)
        {
            return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
        }
        x = Object::NumberValue_Tagged_Object(x_obj.internal_op_deref_const_1a7e3());
    }
    // 6. Set x to TimeClip(x).
    // 7. If x is NaN, throw a RangeError exception.
    if !DateCache::TryTimeClip(&raw mut x) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidTimeValue)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 8. Let epochNanoseconds be ℤ(x) × 10^6ℤ.

    // 9. Return the Record { [[pattern]]: pattern, [[rangePatterns]]:
    // rangePatterns, [[epochNanoseconds]]: epochNanoseconds }.
    v8_Just_T_148_b0ff5::<DateTimeValueRecord>(DateTimeValueRecord {
        epoch_milliseconds: x,
        kind: pattern_kind::kDate,
        is_plain: false,
    })
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimevalue
/// We further transform the returned value in HandleDateTimeValue
pub unsafe fn HandleDateTimeValue(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    x: DirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<DateTimeValueRecord> {
    if IsTemporalObject(x) {
        // a. If x has an [[InitializedTemporalDate]] internal slot, then
        if IsJSTemporalPlainDate(x.internal_op_deref_const_1a7e3()) {
            // i. Return ? HandleDateTimeTemporalDate(dateTimeFormat, x).
            return HandleDateTimeTemporalDate(
                isolate,
                date_time_format,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainDate>(
                    x,
                    SourceLocation::CurrentIfDebug(),
                ),
                method_name,
            );
        }
        // b. If x has an [[InitializedTemporalYearMonth]] internal slot, then
        if IsJSTemporalPlainYearMonth(x.internal_op_deref_const_1a7e3()) {
            // i. Return ? HandleDateTimeTemporalYearMonth(dateTimeFormat, x).
            return HandleDateTimeTemporalYearMonth(
                isolate,
                date_time_format,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainYearMonth>(
                    x,
                    SourceLocation::CurrentIfDebug(),
                ),
                method_name,
            );
        }
        // c. If x has an [[InitializedTemporalMonthDay]] internal slot, then
        if IsJSTemporalPlainMonthDay(x.internal_op_deref_const_1a7e3()) {
            // i. Return ? HandleDateTimeTemporalMonthDay(dateTimeFormat, x).
            return HandleDateTimeTemporalMonthDay(
                isolate,
                date_time_format,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainMonthDay>(
                    x,
                    SourceLocation::CurrentIfDebug(),
                ),
                method_name,
            );
        }
        // d. If x has an [[InitializedTemporalTime]] internal slot, then
        if IsJSTemporalPlainTime(x.internal_op_deref_const_1a7e3()) {
            // i. Return ? HandleDateTimeTemporalTime(dateTimeFormat, x).
            return HandleDateTimeTemporalTime(
                isolate,
                date_time_format,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainTime>(
                    x,
                    SourceLocation::CurrentIfDebug(),
                ),
                method_name,
            );
        }
        // e. If x has an [[InitializedTemporalDateTime]] internal slot, then
        if IsJSTemporalPlainDateTime(x.internal_op_deref_const_1a7e3()) {
            // i. Return ? HandleDateTimeTemporalDateTime(dateTimeFormat, x).
            return HandleDateTimeTemporalDateTime(
                isolate,
                date_time_format,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainDateTime>(
                    x,
                    SourceLocation::CurrentIfDebug(),
                ),
                method_name,
            );
        }
        // f. If x has an [[InitializedTemporalInstant]] internal slot, then
        if IsJSTemporalInstant(x.internal_op_deref_const_1a7e3()) {
            // i. Return ? HandleDateTimeTemporalInstant(dateTimeFormat, x).
            return HandleDateTimeTemporalInstant(
                isolate,
                date_time_format,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalInstant>(
                    x,
                    SourceLocation::CurrentIfDebug(),
                ),
                method_name,
            );
        }
        // h. Throw a TypeError exception.
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate),
                    message_template::kInvalidArgumentForTemporal,
                    x,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<DateTimeValueRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 2. Return ? HandleDateTimeOthers(dateTimeFormat, x).
    HandleDateTimeOthers(isolate, date_time_format, x, method_name)
}

pub unsafe fn EquivalentSkeletonChar(in_: u16) -> u16 {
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
pub unsafe fn AdjustDateTimeStyleFormat(
    ret: *mut UnicodeString,
    input: *const UnicodeString,
    allowed_options: *const set_u16,
) {
    rt::local!(allowed, set_u16);
    set_u16::ctor_set_u16_ref(allowed, allowed_options);
    let _allowed = rt::guard(allowed);
    let mut begin_1 = set_u16::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<u16>>(allowed_options);
    let end_1 = set_u16::__Cr_end_const_3a711::<__Cr___tree_node_51565<u16>>(allowed_options);
    while __Cr_op_ne_T_T_76893::<u16, __Cr___tree_node_51565<u16>>(begin_1, end_1) {
        let ch = *__tree_const_iterator_u16_c121::__Cr_op_deref_const_d92db(&raw const begin_1) as i32;
        let mut also = EquivalentSkeletonChar(ch as u16);
        if also != 0 {
            set_u16::emplace_u16_ref(allowed, &raw mut also);
        }
        __tree_const_iterator_u16_c121::op_inc(&raw mut begin_1);
    }
    UnicodeString::ctor(ret);
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    while i < UnicodeString::length(input) {
        let ch = UnicodeString::charAt(input, i);
        if set_u16::count_u16_ref(allowed, &raw const ch) > 0 {
            UnicodeString::append(ret, ch);
        }
        i = i.wrapping_add(1);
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
pub type Inherit = u32;
pub const kAll: Inherit = 0;
pub const kRelevant: Inherit = 1;

pub type EraOp = u32;
pub const kCopyEra: EraOp = 0;
pub const kIgnoreEra: EraOp = 1;

pub type HourCycleOp = u32;
pub const kCopyHourCycle: HourCycleOp = 0;
pub const kIgnoreHourCycle: HourCycleOp = 1;

pub unsafe fn GetDateTimeFormat(
    ret: *mut UnicodeString,
    options: *const UnicodeString,
    explicit_components_in_options: i32,
    required_options: *const set_u16,
    defaults_options: *const set_u16,
    inherit: Inherit,
    era_op: EraOp,
    hour_cycle_op: HourCycleOp,
    defaults_is_zone_date_time: bool,
) {
    rt::local!(format_options, UnicodeString);
    UnicodeString::ctor(format_options);
    let _format_options = rt::guard(format_options);
    // 11. If inherit is all, then
    if inherit == kAll {
        // a. Let formatOptions be a copy of options.
        icu_78_op_assign_UnicodeString_ref_5ecf9(format_options, options);
    } else {
        //  a. Let formatOptions be a new Record.
        // b. If required is one of date, year-month, or any, then
        if era_op == kCopyEra {
            //    i. Set formatOptions.[[era]] to options.[[era]].
            let mut i: i32 = 0;
            while i < UnicodeString::length(options) {
                let ch = UnicodeString::charAt(options, i);
                if ch == b'G' as u16 {
                    UnicodeString::append(format_options, ch);
                }
                i = i.wrapping_add(1);
            }
        }
        // c. If required is time or any, then
        if hour_cycle_op == kCopyHourCycle {
            //    i. Set formatOptions.[[hourCycle]] to options.[[hourCycle]].
            let mut i: i32 = 0;
            while i < UnicodeString::length(options) {
                let ch = UnicodeString::charAt(options, i);
                if ch == b'h' as u16 || ch == b'H' as u16 || ch == b'k' as u16 || ch == b'K' as u16 {
                    UnicodeString::append(format_options, ch);
                }
                i = i.wrapping_add(1);
            }
        }
    }
    // 13. Let anyPresent be false.
    // 14. For each property name prop of « "weekday", "year", "month", "day",
    // dayPeriod", "hour", "minute", "second", "fractionalSecondDigits" »,
    // do
    //  a. If options.[[<prop>]] is not undefined, set anyPresent to true.
    let any_present = BitField_bool_3_1::base_decode_u32_37bc9::<{ BitField_bool_3_1::base_kMask_5ca20 }>(
        explicit_components_in_options as u32,
    ) || BitField_bool_1_1::base_decode_u32_37bc9::<{ BitField_bool_1_1::base_kMask_abb4b }>(
        explicit_components_in_options as u32,
    ) || BitField_bool_2_1::base_decode_u32_37bc9::<{ BitField_bool_2_1::base_kMask_79836 }>(
        explicit_components_in_options as u32,
    ) || BitField_bool_4_1::base_decode_u32_37bc9::<{ BitField_bool_4_1::base_kMask_3af7d }>(
        explicit_components_in_options as u32,
    ) || BitField_bool_5_1::base_decode_u32_37bc9::<{ BitField_bool_5_1::base_kMask_1b288 }>(
        explicit_components_in_options as u32,
    ) || BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>(
        explicit_components_in_options as u32,
    ) || BitField_bool_7_1::base_decode_u32_37bc9::<{ BitField_bool_7_1::base_kMask_b92b5 }>(
        explicit_components_in_options as u32,
    ) || BitField_bool_8_1::base_decode_u32_37bc9::<{ BitField_bool_8_1::base_kMask_60a10 }>(
        explicit_components_in_options as u32,
    ) || BitField_bool_10_1::base_decode_u32_37bc9::<{ BitField_bool_10_1::base_kMask_687a2 }>(
        explicit_components_in_options as u32,
    );
    rt::local!(result, UnicodeString);
    UnicodeString::ctor(result);
    let _result = rt::guard(result);
    // 15. Let needDefaults be true.
    let mut need_defaults = true;
    rt::local!(to_be_added, set_u16);
    set_u16::ctor_set_u16_ref(to_be_added, defaults_options);
    let _to_be_added = rt::guard(to_be_added);
    // 16. For each property name prop of requiredOptions, do
    //  a. Let value be options.[[<prop>]].
    //  b. If value is not undefined, then
    let mut last_ch: u16 = 0;
    let mut i: i32 = 0;
    while i < UnicodeString::length(options) {
        let ch = UnicodeString::charAt(options, i);
        if __Cr_op_ne_T_T_76893::<u16, __Cr___tree_node_51565<u16>>(
            set_u16::find_u16_ref_const(required_options, &raw const ch),
            set_u16::__Cr_end_const_3a711::<__Cr___tree_node_51565<u16>>(required_options),
        ) {
            set_u16::erase_u16_ref(to_be_added, &raw const ch);
            let also = EquivalentSkeletonChar(ch);
            if also != 0 {
                set_u16::erase_u16_ref(to_be_added, &raw const also);
            }
            //     i. Set formatOptions.[[<prop>]] to value.
            if last_ch != ch {
                let mut found: i32 = -1;
                while {
                    found = UnicodeString::indexOf_u16(format_options, ch);
                    found
                } >= 0
                {
                    UnicodeString::remove_i32(format_options, found, 1);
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
        i = i.wrapping_add(1);
    }
    // 17. If needDefaults is true, then
    if need_defaults {
        // a. If anyPresent is true and inherit is relevant, return null.
        if any_present && inherit == kRelevant {
            icu_78_ctor_i8_ptr_e511e(ret, rt::EMPTY.as_ptr());
            return;
        }
        // b. For each property name prop of defaultOptions, do
        // i. Set formatOptions.[[<prop>]] to "numeric".
        let mut it = set_u16::__Cr_begin_23251::<__Cr___tree_node_51565<u16>>(to_be_added);
        while __Cr_op_ne_T_T_76893::<u16, __Cr___tree_node_51565<u16>>(
            it,
            set_u16::__Cr_end_f4c17::<__Cr___tree_node_51565<u16>>(to_be_added),
        ) {
            UnicodeString::append(
                format_options,
                *__tree_const_iterator_u16_c121::__Cr_op_deref_const_d92db(&raw const it),
            );
            __tree_const_iterator_u16_c121::op_inc(&raw mut it);
        }
        // c. If defaults is zoned-date-time and formatOptions.[[timeZoneName]] is
        // undefined, then
        if defaults_is_zone_date_time
            && (UnicodeString::indexOf(format_options, b'z' as i32) < 0
                && UnicodeString::indexOf(format_options, b'O' as i32) < 0
                && UnicodeString::indexOf(format_options, b'v' as i32) < 0)
        {
            // i. Set formatOptions.[[timeZoneName]] to "short".
            append(format_options, b'z' as i32);
        }
    }
    icu_78_ctor_UnicodeString_ref_6bcf6(ret, format_options);
}

pub unsafe fn ExplicitComponentsSet(ret: *mut set_u16, components: i32) {
    set_u16::ctor(ret);
    let _result = rt::guard(ret);
    if BitField_bool_3_1::base_decode_u32_37bc9::<{ BitField_bool_3_1::base_kMask_5ca20 }>(components as u32) {
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'E' as u16));
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'c' as u16));
    }
    if BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>(components as u32) {
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'G' as u16));
    }
    if BitField_bool_1_1::base_decode_u32_37bc9::<{ BitField_bool_1_1::base_kMask_abb4b }>(components as u32) {
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'y' as u16));
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'r' as u16));
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'U' as u16));
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'G' as u16));
    }
    if BitField_bool_2_1::base_decode_u32_37bc9::<{ BitField_bool_2_1::base_kMask_79836 }>(components as u32) {
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'M' as u16));
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'L' as u16));
    }
    if BitField_bool_4_1::base_decode_u32_37bc9::<{ BitField_bool_4_1::base_kMask_3af7d }>(components as u32) {
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'd' as u16));
    }
    if BitField_bool_5_1::base_decode_u32_37bc9::<{ BitField_bool_5_1::base_kMask_1b288 }>(components as u32) {
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'B' as u16));
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'b' as u16));
    }
    if BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>(components as u32) {
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'H' as u16));
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'h' as u16));
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'K' as u16));
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'k' as u16));
    }
    if BitField_bool_7_1::base_decode_u32_37bc9::<{ BitField_bool_7_1::base_kMask_b92b5 }>(components as u32) {
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'm' as u16));
    }
    if BitField_bool_8_1::base_decode_u32_37bc9::<{ BitField_bool_8_1::base_kMask_60a10 }>(components as u32) {
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b's' as u16));
    }
    if BitField_bool_9_1::base_decode_u32_37bc9::<{ BitField_bool_9_1::base_kMask_fa0a0 }>(components as u32) {
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'z' as u16));
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'O' as u16));
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'v' as u16));
    }
    if BitField_bool_10_1::base_decode_u32_37bc9::<{ BitField_bool_10_1::base_kMask_687a2 }>(components as u32) {
        set_u16::__Cr_insert_u16_ref_ce376(ret, &mut (b'S' as u16));
    }
    core::mem::forget(_result);
}

pub unsafe fn OrigionalOptions(
    ret: *mut UnicodeString,
    best_format: *const UnicodeString,
    explicit_components_in_options: i32,
) {
    rt::local!(keep, set_u16);
    ExplicitComponentsSet(keep, explicit_components_in_options);
    let _keep = rt::guard(keep);
    UnicodeString::ctor(ret);
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    while i < UnicodeString::length(best_format) {
        let ch = UnicodeString::charAt(best_format, i);
        if __Cr_op_ne_T_T_76893::<u16, __Cr___tree_node_51565<u16>>(
            set_u16::find_u16_ref(keep, &raw const ch),
            set_u16::__Cr_end_f4c17::<__Cr___tree_node_51565<u16>>(keep),
        ) {
            UnicodeString::append(ret, ch);
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_result);
}

/// This function implement the logic in both
/// AdjustDateTimeStyleFormat
/// https://tc39.es/proposal-temporal/#sec-adjustdatetimestyleformat
/// and GetDateTimeFormat
/// https://tc39.es/proposal-temporal/#sec-getdatetimeformat
/// and step 45 and 46 of
/// https://tc39.es/proposal-temporal/#sec-createdatetimeformat
pub unsafe fn GetSkeletonForPatternKind(
    ret: *mut UnicodeString,
    best_format: *const UnicodeString,
    explicit_components_in_options: i32,
    kind: PatternKind,
    date_style: JSDateTimeFormat_DateTimeStyle,
    time_style: JSDateTimeFormat_DateTimeStyle,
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
    if kind == pattern_kind::kDate {
        icu_78_ctor_UnicodeString_ref_9c910(ret, best_format);
        return;
    }
    // 45. If dateStyle is not undefined or timeStyle is not undefined, then
    if date_style != js_date_time_format_date_time_style::kUndefined
        || time_style != js_date_time_format_date_time_style::kUndefined
    {
        // f. If dateStyle is not undefined, then
        if date_style != js_date_time_format_date_time_style::kUndefined {
            if kind == pattern_kind::kPlainDate {
                // i. Set dateTimeFormat.[[TemporalPlainDateFormat]] to
                // AdjustDateTimeStyleFormat(formats, bestFormat, formatMatcher, «
                // [[weekday]], [[era]], [[year]], [[month]], [[day]] »).
                // Allowed options:  [[weekday]], [[era]], [[year]], [[month]],
                // [[day]]
                {
                    let mut t_2 = rt::room!([u16; 9]);
                    rt::temp!(t_1, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_1.p(),
                        initializer_list::<u16> {
                            __begin_: {
                                t_2 = [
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
                                &raw const t_2
                            } as *const u16,
                            __size_: 9,
                        },
                        rt::zeroed!(__Cr_less_755af<u16>),
                    );
                    AdjustDateTimeStyleFormat(ret, best_format, t_1.live());
                }
                return;
            }
            // ii. Set dateTimeFormat.[[TemporalPlainYearMonthFormat]] to
            // AdjustDateTimeStyleFormat(formats, bestFormat, formatMatcher, «
            // [[era]], [[year]], [[month]] »).
            if kind == pattern_kind::kPlainYearMonth {
                // ii. Set dateTimeFormat.[[TemporalPlainYearMonthFormat]] to
                // AdjustDateTimeStyleFormat(formats, bestFormat, formatMatcher, «
                // [[era]], [[year]], [[month]] »).
                // Allowed options: [[year]], [[month]]
                {
                    let mut t_4 = rt::room!([u16; 6]);
                    rt::temp!(t_3, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_3.p(),
                        initializer_list::<u16> {
                            __begin_: {
                                t_4 = [b'G' as u16, b'y' as u16, b'r' as u16, b'U' as u16, b'M' as u16, b'L' as u16];
                                &raw const t_4
                            } as *const u16,
                            __size_: 6,
                        },
                        rt::zeroed!(__Cr_less_755af<u16>),
                    );
                    AdjustDateTimeStyleFormat(ret, best_format, t_3.live());
                }
                return;
            }
            if kind == pattern_kind::kPlainMonthDay {
                // iii. Set dateTimeFormat.[[TemporalPlainMonthDayFormat]] to
                // AdjustDateTimeStyleFormat(formats, bestFormat, formatMatcher, «
                // [[month]], [[day]] »).
                // Allowed options: [[month]] [[day]]
                {
                    let mut t_6 = rt::room!([u16; 3]);
                    rt::temp!(t_5, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_5.p(),
                        initializer_list::<u16> {
                            __begin_: {
                                t_6 = [b'M' as u16, b'L' as u16, b'd' as u16];
                                &raw const t_6
                            } as *const u16,
                            __size_: 3,
                        },
                        rt::zeroed!(__Cr_less_755af<u16>),
                    );
                    AdjustDateTimeStyleFormat(ret, best_format, t_5.live());
                }
                return;
            }
        }
        // h. If timeStyle is not undefined, then
        if time_style != js_date_time_format_date_time_style::kUndefined {
            if kind == pattern_kind::kPlainTime {
                // i. Set dateTimeFormat.[[TemporalPlainTimeFormat]] to
                // AdjustDateTimeStyleFormat(formats, bestFormat, formatMatcher, «
                // [[dayPeriod]], [[hour]], [[minute]], [[second]],
                // [[fractionalSecondDigits]] »).
                // Allowed options:
                // [[hour]], [[minute]], [[second]], [[dayPeriod]],
                // [[fractionalSecondDigits]]
                {
                    let mut t_8 = rt::room!([u16; 11]);
                    rt::temp!(t_7, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_7.p(),
                        initializer_list::<u16> {
                            __begin_: {
                                t_8 = [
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
                                &raw const t_8
                            } as *const u16,
                            __size_: 11,
                        },
                        rt::zeroed!(__Cr_less_755af<u16>),
                    );
                    AdjustDateTimeStyleFormat(ret, best_format, t_7.live());
                }
                return;
            }
        }
        match kind {
            pattern_kind::kPlainDateTime => {
                // j. Set dateTimeFormat.[[TemporalPlainDateTimeFormat]] to
                // AdjustDateTimeStyleFormat(formats, bestFormat, formatMatcher, «
                // [[weekday]], [[era]], [[year]], [[month]], [[day]], [[dayPeriod]],
                // [[hour]], [[minute]], [[second]], [[fractionalSecondDigits]] »).
                // Allowed options:
                // [[weekday]], [[era]], [[year]], [[month]],
                // [[day]], [[hour]], [[minute]], [[second]], [[dayPeriod]],
                // [[fractionalSecondDigits]]
                {
                    let mut t_10 = rt::room!([u16; 20]);
                    rt::temp!(t_9, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_9.p(),
                        initializer_list::<u16> {
                            __begin_: {
                                t_10 = [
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
                                &raw const t_10
                            } as *const u16,
                            __size_: 20,
                        },
                        rt::zeroed!(__Cr_less_755af<u16>),
                    );
                    AdjustDateTimeStyleFormat(ret, best_format, t_9.live());
                }
            }
            pattern_kind::kInstant => {
                // k. Set dateTimeFormat.[[TemporalInstantFormat]] to bestFormat.
                icu_78_ctor_UnicodeString_ref_9c910(ret, best_format);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable");
            }
        }
    } else {
        rt::local!(options, UnicodeString);
        OrigionalOptions(options, best_format, explicit_components_in_options);
        let _options = rt::guard(options);
        // 5. Else,
        //    a. Assert: required is any.
        //    b. Let requiredOptions be « "weekday", "year", "month", "day",
        //    "dayPeriod", "hour", "minute", "second", "fractionalSecondDigits" ».
        // 10. Else,
        //     a. Assert: defaults is zoned-date-time or all.
        //     b. Let defaultOptions be « "year", "month", "day", "hour", "minute",
        //     "second" ».
        match kind {
            pattern_kind::kPlainDate => {
                // 1. If required is date, then
                // a. Let requiredOptions be « "weekday", "year", "month", "day" ».
                // const std::set<char16_t> kRequireddate({{'E', 'c', 'G', 'y', 'M',
                // 'L', 'd'}});
                // 6. If defaults is date, then
                //   a. Let defaultOptions be « "year", "month", "day" ».
                // j. Set dateTimeFormat.[[TemporalPlainDateFormat]] to
                // GetDateTimeFormat(formats, formatMatcher, formatOptions, date, date,
                // relevant).
                {
                    rt::temp!(t_11, set_u16);
                    rt::temp!(t_12, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_11.p(),
                        *GetSkeletonForPatternKind_kRequiredDate.p(),
                        rt::zeroed!(__Cr_less_755af<u16>),
                    );
                    GetDateTimeFormat(
                        ret,
                        options,
                        explicit_components_in_options,
                        t_11.live(),
                        {
                            set_u16::ctor_initializer_list_u16(
                                t_12.p(),
                                *GetSkeletonForPatternKind_kDefaultsDate.p(),
                                rt::zeroed!(__Cr_less_755af<u16>),
                            );
                            t_12.live()
                        },
                        kRelevant,
                        kCopyEra,
                        kIgnoreHourCycle,
                        false,
                    );
                }
            }
            pattern_kind::kPlainYearMonth => {
                // 3. Else if required is year-month, then
                //    a. Let requiredOptions be « "year", "month" ».
                // 8. Else if defaults is year-month, then
                //    a. Let defaultOptions be « "year", "month" ».
                // k. Set dateTimeFormat.[[TemporalPlainYearMonthFormat]] to
                // GetDateTimeFormat(formats, formatMatcher, formatOptions, year-month,
                // year-month, relevant).
                {
                    rt::temp!(t_13, set_u16);
                    rt::temp!(t_14, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_13.p(),
                        *GetSkeletonForPatternKind_kRequiredYearMonth.p(),
                        rt::zeroed!(__Cr_less_755af<u16>),
                    );
                    GetDateTimeFormat(
                        ret,
                        options,
                        explicit_components_in_options,
                        t_13.live(),
                        {
                            set_u16::ctor_initializer_list_u16(
                                t_14.p(),
                                *GetSkeletonForPatternKind_kDefaultsYearMonth.p(),
                                rt::zeroed!(__Cr_less_755af<u16>),
                            );
                            t_14.live()
                        },
                        kRelevant,
                        kCopyEra,
                        kIgnoreHourCycle,
                        false,
                    );
                }
            }
            pattern_kind::kPlainMonthDay => {
                // 4. Else if required is month-day, then
                //    a. Let requiredOptions be « "month", "day" ».
                // 9. Else if defaults is month-day, then
                //    a. Let defaultOptions be « "month", "day" ».
                // l. Set dateTimeFormat.[[TemporalPlainMonthDayFormat]] to
                // GetDateTimeFormat(formats, formatMatcher, formatOptions, month-day,
                // month-day, relevant).
                {
                    rt::temp!(t_15, set_u16);
                    rt::temp!(t_16, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_15.p(),
                        *GetSkeletonForPatternKind_kRequiredMonthDay.p(),
                        rt::zeroed!(__Cr_less_755af<u16>),
                    );
                    GetDateTimeFormat(
                        ret,
                        options,
                        explicit_components_in_options,
                        t_15.live(),
                        {
                            set_u16::ctor_initializer_list_u16(
                                t_16.p(),
                                *GetSkeletonForPatternKind_kDefaultsMonthDay.p(),
                                rt::zeroed!(__Cr_less_755af<u16>),
                            );
                            t_16.live()
                        },
                        kRelevant,
                        kIgnoreEra,
                        kIgnoreHourCycle,
                        false,
                    );
                }
            }
            pattern_kind::kPlainTime => {
                // 2. Else if required is time, then
                // a. Let requiredOptions be « "dayPeriod", "hour", "minute", "second",
                // "fractionalSecondDigits" ».
                // 7. Else if defaults is time, then
                //    a. Let defaultOptions be « "hour", "minute", "second" ».
                // m. Set dateTimeFormat.[[TemporalPlainTimeFormat]] to
                // GetDateTimeFormat(formats, formatMatcher, formatOptions, time, time,
                // relevant).
                {
                    rt::temp!(t_17, set_u16);
                    rt::temp!(t_18, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_17.p(),
                        *GetSkeletonForPatternKind_kRequiredTime.p(),
                        rt::zeroed!(__Cr_less_755af<u16>),
                    );
                    GetDateTimeFormat(
                        ret,
                        options,
                        explicit_components_in_options,
                        t_17.live(),
                        {
                            set_u16::ctor_initializer_list_u16(
                                t_18.p(),
                                *GetSkeletonForPatternKind_kDefaultsTime.p(),
                                rt::zeroed!(__Cr_less_755af<u16>),
                            );
                            t_18.live()
                        },
                        kRelevant,
                        kIgnoreEra,
                        kCopyHourCycle,
                        false,
                    );
                }
            }
            pattern_kind::kPlainDateTime => {
                // n. Set dateTimeFormat.[[TemporalPlainDateTimeFormat]] to
                // GetDateTimeFormat(formats, formatMatcher, formatOptions, any, all,
                // relevant).
                {
                    rt::temp!(t_19, set_u16);
                    rt::temp!(t_20, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_19.p(),
                        *GetSkeletonForPatternKind_kRequiredAny.p(),
                        rt::zeroed!(__Cr_less_755af<u16>),
                    );
                    GetDateTimeFormat(
                        ret,
                        options,
                        explicit_components_in_options,
                        t_19.live(),
                        {
                            set_u16::ctor_initializer_list_u16(
                                t_20.p(),
                                *GetSkeletonForPatternKind_kDefaultsAll.p(),
                                rt::zeroed!(__Cr_less_755af<u16>),
                            );
                            t_20.live()
                        },
                        kRelevant,
                        kCopyEra,
                        kCopyHourCycle,
                        false,
                    );
                }
            }
            pattern_kind::kInstant => {
                //  o. If toLocaleStringTimeZone is present, then
                if has_to_locale_string_time_zone {
                    // i. Set dateTimeFormat.[[TemporalInstantFormat]] to
                    // GetDateTimeFormat(formats, formatMatcher, formatOptions, any,
                    // zoned-date-time, all).
                    {
                        rt::temp!(t_21, set_u16);
                        rt::temp!(t_22, set_u16);
                        set_u16::ctor_initializer_list_u16(
                            t_21.p(),
                            *GetSkeletonForPatternKind_kRequiredAny.p(),
                            rt::zeroed!(__Cr_less_755af<u16>),
                        );
                        GetDateTimeFormat(
                            ret,
                            options,
                            explicit_components_in_options,
                            t_21.live(),
                            {
                                set_u16::ctor_initializer_list_u16(
                                    t_22.p(),
                                    *GetSkeletonForPatternKind_kDefaultsAll.p(),
                                    rt::zeroed!(__Cr_less_755af<u16>),
                                );
                                t_22.live()
                            },
                            kAll,
                            kCopyEra,
                            kCopyHourCycle,
                            true,
                        );
                    }
                } else {
                    // i. Set dateTimeFormat.[[TemporalInstantFormat]] to
                    // GetDateTimeFormat(formats, formatMatcher, formatOptions, any, all,
                    // all).
                    {
                        rt::temp!(t_23, set_u16);
                        rt::temp!(t_24, set_u16);
                        set_u16::ctor_initializer_list_u16(
                            t_23.p(),
                            *GetSkeletonForPatternKind_kRequiredAny.p(),
                            rt::zeroed!(__Cr_less_755af<u16>),
                        );
                        GetDateTimeFormat(
                            ret,
                            options,
                            explicit_components_in_options,
                            t_23.live(),
                            {
                                set_u16::ctor_initializer_list_u16(
                                    t_24.p(),
                                    *GetSkeletonForPatternKind_kDefaultsAll.p(),
                                    rt::zeroed!(__Cr_less_755af<u16>),
                                );
                                t_24.live()
                            },
                            kAll,
                            kCopyEra,
                            kCopyHourCycle,
                            false,
                        );
                    }
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable");
            }
        }
    }
}

/// 5. Else,
///    a. Assert: required is any.
///    b. Let requiredOptions be « "weekday", "year", "month", "day",
///    "dayPeriod", "hour", "minute", "second", "fractionalSecondDigits" ».
pub static GetSkeletonForPatternKind_kRequiredAny: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> {
        __begin_: GetSkeletonForPatternKind_kRequiredAny_value.p() as *const u16,
        __size_: 20,
    });

pub static GetSkeletonForPatternKind_kRequiredAny_value: rt::Const<[u16; 20]> =
    rt::Const::new(rt::utf16("EcGyrUMLdhHkKjmsBbaS"));

/// 10. Else,
///     a. Assert: defaults is zoned-date-time or all.
///     b. Let defaultOptions be « "year", "month", "day", "hour", "minute",
///     "second" ».
pub static GetSkeletonForPatternKind_kDefaultsAll: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> {
        __begin_: GetSkeletonForPatternKind_kDefaultsAll_value.p() as *const u16,
        __size_: 6,
    });

pub static GetSkeletonForPatternKind_kDefaultsAll_value: rt::Const<[u16; 6]> = rt::Const::new(rt::utf16("yMdjms"));

/// 1. If required is date, then
/// a. Let requiredOptions be « "weekday", "year", "month", "day" ».
/// const std::set<char16_t> kRequireddate({{'E', 'c', 'G', 'y', 'M',
/// 'L', 'd'}});
pub static GetSkeletonForPatternKind_kRequiredDate: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> {
        __begin_: GetSkeletonForPatternKind_kRequiredDate_value.p() as *const u16,
        __size_: 9,
    });

pub static GetSkeletonForPatternKind_kRequiredDate_value: rt::Const<[u16; 9]> = rt::Const::new(rt::utf16("EcGyrUMLd"));

/// 6. If defaults is date, then
///   a. Let defaultOptions be « "year", "month", "day" ».
pub static GetSkeletonForPatternKind_kDefaultsDate: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> {
        __begin_: GetSkeletonForPatternKind_kDefaultsDate_value.p() as *const u16,
        __size_: 3,
    });

pub static GetSkeletonForPatternKind_kDefaultsDate_value: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("yMd"));

/// 3. Else if required is year-month, then
///    a. Let requiredOptions be « "year", "month" ».
pub static GetSkeletonForPatternKind_kRequiredYearMonth: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> {
        __begin_: GetSkeletonForPatternKind_kRequiredYearMonth_value.p() as *const u16,
        __size_: 6,
    });

pub static GetSkeletonForPatternKind_kRequiredYearMonth_value: rt::Const<[u16; 6]> =
    rt::Const::new(rt::utf16("GyrUML"));

/// 8. Else if defaults is year-month, then
///    a. Let defaultOptions be « "year", "month" ».
pub static GetSkeletonForPatternKind_kDefaultsYearMonth: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> {
        __begin_: GetSkeletonForPatternKind_kDefaultsYearMonth_value.p() as *const u16,
        __size_: 2,
    });

pub static GetSkeletonForPatternKind_kDefaultsYearMonth_value: rt::Const<[u16; 2]> = rt::Const::new(rt::utf16("yM"));

/// 4. Else if required is month-day, then
///    a. Let requiredOptions be « "month", "day" ».
pub static GetSkeletonForPatternKind_kRequiredMonthDay: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> {
        __begin_: GetSkeletonForPatternKind_kRequiredMonthDay_value.p() as *const u16,
        __size_: 3,
    });

pub static GetSkeletonForPatternKind_kRequiredMonthDay_value: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("MLd"));

/// 9. Else if defaults is month-day, then
///    a. Let defaultOptions be « "month", "day" ».
pub static GetSkeletonForPatternKind_kDefaultsMonthDay: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> {
        __begin_: GetSkeletonForPatternKind_kDefaultsMonthDay_value.p() as *const u16,
        __size_: 2,
    });

pub static GetSkeletonForPatternKind_kDefaultsMonthDay_value: rt::Const<[u16; 2]> = rt::Const::new(rt::utf16("Md"));

/// 2. Else if required is time, then
/// a. Let requiredOptions be « "dayPeriod", "hour", "minute", "second",
/// "fractionalSecondDigits" ».
pub static GetSkeletonForPatternKind_kRequiredTime: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> {
        __begin_: GetSkeletonForPatternKind_kRequiredTime_value.p() as *const u16,
        __size_: 11,
    });

pub static GetSkeletonForPatternKind_kRequiredTime_value: rt::Const<[u16; 11]> =
    rt::Const::new(rt::utf16("hHkKjmsBbaS"));

/// 7. Else if defaults is time, then
///    a. Let defaultOptions be « "hour", "minute", "second" ».
pub static GetSkeletonForPatternKind_kDefaultsTime: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16> {
        __begin_: GetSkeletonForPatternKind_kDefaultsTime_value.p() as *const u16,
        __size_: 3,
    });

pub static GetSkeletonForPatternKind_kDefaultsTime_value: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("jms"));

pub unsafe fn SkeletonFromDateFormat(ret: *mut UnicodeString, icu_date_format: *const SimpleDateFormat) {
    rt::local!(pattern, UnicodeString);
    UnicodeString::ctor(pattern);
    let _pattern = rt::guard(pattern);
    icu_78_op_assign_UnicodeString_ref_5ecf9(
        pattern,
        ((**(icu_date_format as *const *const SimpleDateFormat_vtable)).toPattern)(icu_date_format, pattern),
    );
    let mut status = U_ZERO_ERROR;
    staticGetSkeleton(ret, pattern, &raw mut status);
    let _skeleton = rt::guard(ret);
    core::mem::forget(_skeleton);
}

pub unsafe fn GetSimpleDateTimeForTemporal(
    date_format: *const SimpleDateFormat,
    explicit_components_in_options: i32,
    kind: PatternKind,
    date_style: JSDateTimeFormat_DateTimeStyle,
    time_style: JSDateTimeFormat_DateTimeStyle,
    has_to_locale_string_time_zone: bool,
) -> unique_ptr_SimpleDateFormat {
    rt::local!(original_skeleton, UnicodeString);
    SkeletonFromDateFormat(original_skeleton, date_format);
    let _original_skeleton = rt::guard(original_skeleton);
    rt::local!(skeleton, UnicodeString);
    GetSkeletonForPatternKind(
        skeleton,
        original_skeleton,
        explicit_components_in_options,
        kind,
        date_style,
        time_style,
        has_to_locale_string_time_zone,
    );
    let _skeleton = rt::guard(skeleton);
    if UnicodeString::length(skeleton) == 0 {
        return unique_ptr_SimpleDateFormat::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if UnicodeString::op_eq(skeleton, original_skeleton) {
        return unique_ptr_SimpleDateFormat::new_165(
            ((**(date_format as *const *const SimpleDateFormat_vtable)).clone)(date_format)
        );
    }
    let mut status = U_ZERO_ERROR;
    let mut result = unique_ptr_SimpleDateFormat::new_165(createInstanceForSkeleton(
        skeleton,
        getSmpFmtLocale(date_format),
        &raw mut status,
    ) as *mut SimpleDateFormat);
    let _result = rt::guard(&raw mut result);
    let this_1 = result.op_arrow() as *mut DateFormat;
    ((**(this_1 as *const *const DateFormat_vtable)).setTimeZone)(
        this_1,
        ((**(date_format as *const *const DateFormat_vtable)).getTimeZone)(date_format as *const DateFormat),
    );
    core::mem::forget(_result);
    result
}

pub unsafe fn ReplaceUnicodeSpaces(ret: *mut UnicodeString, string: *mut UnicodeString) {
    // Revert ICU 72 change that introduced U+202F instead of U+0020
    // to separate time from AM/PM. See https://crbug.com/1414292.
    //
    // Revert ICU 78 change that inroduced U+2009 instead of U+0020
    // to separate date and time in "zh" locales.
    {
        rt::temp!(t_1, UnicodeString);
        rt::temp!(t_2, UnicodeString);
        rt::temp!(t_3, UnicodeString);
        rt::temp!(t_4, UnicodeString);
        ctor_i32(t_1.p(), 0x202f);
        icu_78_ctor_UnicodeString_ref_9c910(
            ret,
            UnicodeString::findAndReplace(
                UnicodeString::findAndReplace(string, t_1.live(), {
                    ctor_i32(t_2.p(), 0x20);
                    t_2.live()
                }),
                {
                    ctor_i32(t_3.p(), 0x2009);
                    t_3.live()
                },
                {
                    ctor_i32(t_4.p(), 0x20);
                    t_4.live()
                },
            ),
        );
    }
}

pub unsafe fn CallICUFormat(
    ret: *mut __Cr_optional_695cf<UnicodeString, __optional_move_base_UnicodeString_0>,
    date_format: *const SimpleDateFormat,
    explicit_components_in_options: i32,
    kind: PatternKind,
    date_style: JSDateTimeFormat_DateTimeStyle,
    time_style: JSDateTimeFormat_DateTimeStyle,
    has_to_locale_string_time_zone: bool,
    is_plain: bool,
    time_in_milliseconds: f64,
    fp_iter: *mut FieldPositionIterator,
    status: *mut UErrorCode,
) {
    if U_FAILURE(*status) != 0 {
        *ret = __Cr_optional_695cf::<UnicodeString, __optional_move_base_UnicodeString_0>::__Cr_new_nullopt_t_77985(
            nullopt,
        );
        return;
    }
    rt::local!(result, UnicodeString);
    UnicodeString::ctor(result);
    let _result = rt::guard(result);
    // Use the date_format directly for Date value.
    if kind == pattern_kind::kDate {
        format_FieldPositionIterator_ptr(
            date_format as *const DateFormat,
            time_in_milliseconds,
            result,
            fp_iter,
            status,
        );
        if U_FAILURE(*status) != 0 {
            *ret = __Cr_optional_695cf::<UnicodeString, __optional_move_base_UnicodeString_0>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        {
            rt::temp!(t_1, UnicodeString);
            ReplaceUnicodeSpaces(t_1.p(), result);
            icu_78_op_assign_UnicodeString_ref_c40d1(result, t_1.live());
        }
        __Cr_optional_695cf::<UnicodeString, __optional_move_base_UnicodeString_0>::ctor_UnicodeString_0(ret, result);
        return;
    }
    // For other Temporal objects, lazy generate a SimpleDateFormat for the kind.
    let mut pattern = GetSimpleDateTimeForTemporal(
        date_format,
        explicit_components_in_options,
        kind,
        date_style,
        time_style,
        has_to_locale_string_time_zone,
    );
    let _pattern = rt::guard(&raw mut pattern);
    if op_eq::<SimpleDateFormat, __Cr_default_delete_b7b17<SimpleDateFormat>>(
        pattern,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        *ret = __Cr_optional_695cf::<UnicodeString, __optional_move_base_UnicodeString_0>::__Cr_new_nullopt_t_77985(
            nullopt,
        );
        return;
    }
    let this_2 = ((**(date_format as *const *const DateFormat_vtable)).getCalendar)(date_format as *const DateFormat);
    let mut datetime = unique_ptr_Calendar::new_165(((**(this_2 as *const *const Calendar_vtable)).clone)(this_2));
    let _datetime = rt::guard(&raw mut datetime);
    crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar::setTime(
        datetime.op_arrow(),
        time_in_milliseconds,
        status,
    );
    if is_plain {
        // 12. If isPlain is true, let timeZone be "+00:00"; else let timeZone be
        // dateTimeFormat.[[TimeZone]].

        setTimeZone(datetime.op_arrow(), getGMT());
    }
    let this_3 = pattern.op_arrow() as *const SimpleDateFormat;
    ((**(this_3 as *const *const SimpleDateFormat_vtable)).format_4)(
        this_3,
        datetime.op_deref(),
        result,
        fp_iter,
        status,
    );
    if U_FAILURE(*status) != 0 {
        *ret = __Cr_optional_695cf::<UnicodeString, __optional_move_base_UnicodeString_0>::__Cr_new_nullopt_t_77985(
            nullopt,
        );
        return;
    }
    {
        rt::temp!(t_4, UnicodeString);
        ReplaceUnicodeSpaces(t_4.p(), result);
        icu_78_op_assign_UnicodeString_ref_c40d1(result, t_4.live());
    }
    __Cr_optional_695cf::<UnicodeString, __optional_move_base_UnicodeString_0>::ctor_UnicodeString_0(ret, result);
}

/// https://tc39.es/ecma402/#sec-formatdatetime
/// FormatDateTime( dateTimeFormat, x )
pub unsafe fn FormatDateTime(
    isolate: *mut Isolate,
    date_format: *const SimpleDateFormat,
    mut x: f64,
) -> MaybeDirectHandle<String_> {
    if !DateCache::TryTimeClip(&raw mut x) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidTimeValue)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(result, UnicodeString);
    UnicodeString::ctor(result);
    let _result = rt::guard(result);
    format(date_format as *const DateFormat, x, result);
    if strcmp((*v8_flags.p()).icu_datetime_compat_lang.to_i8_ptr(), c"*".as_ptr()) == 0
        || strcmp((*v8_flags.p()).icu_datetime_compat_lang.to_i8_ptr(), getLanguage(getSmpFmtLocale(date_format))) == 0
    {
        // Revert ICU 72 change that introduced U+202F instead of U+0020
        // to separate time from AM/PM. See https://crbug.com/1414292.
        {
            rt::temp!(t_1, UnicodeString);
            ReplaceUnicodeSpaces(t_1.p(), result);
            icu_78_op_assign_UnicodeString_ref_c40d1(result, t_1.live());
        }
    }
    MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Intl::ToString(isolate, result))
}

pub unsafe fn FormatMillisecondsByKindToString(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    value: DirectHandle<Object>,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
) -> MaybeDirectHandle<String_> {
    let mut icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    let mut status = U_ZERO_ERROR;
    rt::local!(result, __Cr_optional_695cf<UnicodeString, __optional_move_base_UnicodeString_0>);
    CallICUFormat(
        result,
        Managed_Ptr::<SimpleDateFormat>::op_deref(&raw mut icu_date_format),
        JSDateTimeFormat::explicit_components_in_options(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
        kind,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
        is_plain,
        x,
        std::ptr::null_mut::<FieldPositionIterator>(),
        &raw mut status,
    );
    let _result = rt::guard(result);
    if U_FAILURE(status) != 0
        || !__optional_storage_base_UnicodeString::__Cr_has_value_const_c7ad7(
            result as *const __optional_storage_base_UnicodeString,
        )
    {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate),
                    message_template::kInvalidArgumentForTemporal,
                    value,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(result_unwrapped, UnicodeString);
    icu_78_ctor_UnicodeString_ref_6bcf6(
        result_unwrapped,
        __Cr_optional_695cf::<UnicodeString, __optional_move_base_UnicodeString_0>::__Cr_value_7decd(result),
    );
    let _result_unwrapped = rt::guard(result_unwrapped);
    MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Intl::ToString(isolate, result_unwrapped))
}

pub unsafe fn FormatDateTimeWithTemporalSupport(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    x: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<String_> {
    let mut record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::v8_To_T_const_14235(
        &HandleDateTimeValue(isolate, date_time_format, x, method_name),
        &raw mut record,
    ) {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    FormatMillisecondsByKindToString(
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
    pub unsafe fn DateTimeFormat(
        isolate: *mut Isolate,
        date_time_format: DirectHandle<Self>,
        mut date: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String_> {
        // 2. Assert: Type(dtf) is Object and dtf has an [[InitializedDateTimeFormat]]
        // internal slot.
        if (*v8_flags.p()).harmony_temporal.to_bool() {
            return FormatDateTimeWithTemporalSupport(isolate, date_time_format, date, method_name);
        }
        // 3. If date is not provided or is undefined, then
        let x: f64 = if IsUndefined(date.internal_op_deref_const_1a7e3()) {
            // 3.a Let x be Call(%Date_now%, undefined).
            JSDate::CurrentTimeValue(isolate) as f64
        } else {
            // 4. Else,
            //    a. Let x be ? ToNumber(date).
            if !Object::ToNumber_Object_DirectHandle(isolate, date)
                .internal_To_T_const_289_76f8d::<Object>(&raw mut date)
            {
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            Object::NumberValue_Tagged_Object(date.internal_op_deref_const_1a7e3())
        };
        // 5. Return FormatDateTime(dtf, x).
        let mut format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
            Self::icu_simple_date_format(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        );
        let _format = rt::guard(&raw mut format);
        FormatDateTime(isolate, Managed_Ptr::<SimpleDateFormat>::op_deref(&raw mut format), x)
    }
}

pub unsafe fn ConvertToCacheType(type_: JSDateTimeFormat_DefaultsOption) -> Isolate_ICUObjectCacheType {
    match type_ {
        js_date_time_format_defaults_option::kDate => {
            return isolate_icu_object_cache_type::kDefaultSimpleDateFormatForDate;
        }
        js_date_time_format_defaults_option::kTime => {
            return isolate_icu_object_cache_type::kDefaultSimpleDateFormatForTime;
        }
        js_date_time_format_defaults_option::kAll => return isolate_icu_object_cache_type::kDefaultSimpleDateFormat,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSDateTimeFormat {
    pub unsafe fn ToLocaleDateTime(
        isolate: *mut Isolate,
        date: DirectHandle<Object>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
        required: JSDateTimeFormat_RequiredOption,
        defaults: JSDateTimeFormat_DefaultsOption,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String_> {
        let cache_type = ConvertToCacheType(defaults);
        let factory = Isolate::factory(isolate);
        // 1. Let x be ? thisTimeValue(this value);
        if !IsJSDate(date.internal_op_deref_const_1a7e3()) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<InternalizedString>(
                        Isolate::factory(isolate),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase::<Factory>::internal_Date_string_04ab6(factory as *mut FactoryBase<Factory>),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let x = JSDate::value(
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSDate>(date, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        );
        // 2. If x is NaN, return "Invalid Date"
        if isnan_f64(x) {
            return MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
                FactoryBase::<Factory>::internal_Invalid_Date_string_ad282(factory as *mut FactoryBase<Factory>),
            );
        }
        // We only cache the instance when locales is a string/undefined and
        // options is undefined, as that is the only case when the specified
        // side-effects of examining those arguments are unobservable.
        let can_cache = (IsString(locales.internal_op_deref_const_1a7e3())
            || IsUndefined(locales.internal_op_deref_const_1a7e3()))
            && IsUndefined(options.internal_op_deref_const_1a7e3());
        if can_cache {
            // Both locales and options are undefined, check the cache.
            let mut cached_icu_simple_date_format = static_pointer_cast::<SimpleDateFormat>(
                &mut rt::scoped(Isolate::get_cached_icu_object(isolate, cache_type, locales)).0,
            );
            let _cached_icu_simple_date_format = rt::guard(&raw mut cached_icu_simple_date_format);
            if !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<SimpleDateFormat>(
                cached_icu_simple_date_format,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                return FormatDateTime(isolate, cached_icu_simple_date_format.op_deref(), x);
            }
        }
        // 4. Let dateFormat be ? Construct(%DateTimeFormat%, « locales, options »).
        let constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::intl_date_time_format_function(
                    Context::native_context(Isolate::context(isolate).op_arrow()).op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut map = DirectHandle::<Map>::new();
        if !JSFunction::GetDerivedMap(
            isolate,
            constructor,
            DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(constructor),
        )
        .internal_To_T_const_85_50569(&raw mut map)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let mut date_time_format = DirectHandle::<Self>::new();
        if !Self::CreateDateTimeFormat(
            isolate,
            map,
            locales,
            options,
            required,
            defaults,
            MaybeDirectHandle::<String_>::new(),
            method_name,
        )
        .internal_To_T_const_289_0bbc7(&raw mut date_time_format)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let mut format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
            Self::icu_simple_date_format(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        );
        let _format = rt::guard(&raw mut format);
        if can_cache {
            Isolate::set_icu_object_in_cache(
                isolate,
                cache_type,
                locales,
                <shared_ptr<UMemory>>::__Cr_new_T_418_2498b::<SimpleDateFormat>(
                    &mut rt::scoped(Managed_Ptr::<SimpleDateFormat>::as_shared_ptr(&raw mut format)).0,
                ),
            );
        }
        // 5. Return FormatDateTime(dateFormat, x).
        FormatDateTime(isolate, Managed_Ptr::<SimpleDateFormat>::op_deref(&raw mut format), x)
    }

    /// Function to support Temporal
    pub unsafe fn TemporalToLocaleString(
        isolate: *mut Isolate,
        x: DirectHandle<JSReceiver>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
        required: JSDateTimeFormat_RequiredOption,
        defaults: JSDateTimeFormat_DefaultsOption,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String_> {
        // For Instant and PlainDateTime:
        // 3. Let dateFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%, locales,
        // options, ANY, ALL).

        // For PlainDate, PlainMonthDay, and PlainYearMonth:
        // 3. Let dateFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%, locales,
        // options, DATE, DATE).

        // For PlainTime:
        // 3. Let dateFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%, locales,
        // options, TIME, TIME).
        let constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::intl_date_time_format_function(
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
        let mut date_time_format = DirectHandle::<Self>::new();
        if !Self::CreateDateTimeFormat(
            isolate,
            map,
            locales,
            options,
            required,
            defaults,
            MaybeDirectHandle::<String_>::new(),
            method_name,
        )
        .internal_To_T_const_289_0bbc7(&raw mut date_time_format)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 5. Return FormatDateTime(dateFormat, x).
        FormatDateTimeWithTemporalSupport(
            isolate,
            date_time_format,
            DirectHandle::<Object>::new_T_669::<JSReceiver>(x),
            method_name,
        )
    }

    pub unsafe fn TemporalZonedDateTimeToLocaleString(
        isolate: *mut Isolate,
        x: DirectHandle<JSReceiver>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String_> {
        let zdt = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSTemporalZonedDateTime>(
            x,
            SourceLocation::CurrentIfDebug(),
        );
        // 3. Let dateTimeFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%,
        // locales, options, ANY, ALL, zonedDateTime.[[TimeZone]]).
        let constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::intl_date_time_format_function(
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
        let mut time_zone = DirectHandle::<String_>::new();
        if !JSTemporalZonedDateTime::TimeZoneId(isolate, zdt).internal_To_T_const_289_0bbc7(&raw mut time_zone) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let mut date_time_format = DirectHandle::<Self>::new();
        if !Self::CreateDateTimeFormat(
            isolate,
            map,
            locales,
            options,
            js_date_time_format_required_option::kAny,
            js_date_time_format_defaults_option::kAll,
            MaybeDirectHandle::<String_>::new_T_259::<String_>(time_zone),
            method_name,
        )
        .internal_To_T_const_289_0bbc7(&raw mut date_time_format)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 4. If zonedDateTime.[[Calendar]] is not "iso8601" and
        // CalendarEquals(zonedDateTime.[[Calendar]], dateTimeFormat.[[Calendar]]) is
        // false, then
        let calendar_kind = Calendar::kind(ZonedDateTime::calendar(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(
            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                zdt.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
            .0,
        )));
        if calendar_kind.to_Value() != temporal_rs_AnyCalendarKind::Iso {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let equals = CalendarEquals(
                calendar_kind,
                Managed::<SimpleDateFormat>::raw::<{ kIcuSimpleDateFormatTag }>(
                    Self::icu_simple_date_format(
                        date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow(),
                    no_gc,
                ),
            );
            if !equals {
                // a. Throw a RangeError exception.
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(Isolate::factory(isolate), message_template::kMismatchedCalendars)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 5. Let instant be
        // ! CreateTemporalInstant(zonedDateTime.[[EpochNanoseconds]]).
        let mut instant = DirectHandle::<JSTemporalInstant>::new();
        if !JSTemporalZonedDateTime::ToInstant(isolate, zdt).internal_To_T_const_289_0bbc7(&raw mut instant) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 6. Return ? FormatDateTime(dateTimeFormat, instant).
        FormatDateTimeWithTemporalSupport(
            isolate,
            date_time_format,
            DirectHandle::<Object>::new_T_669::<JSTemporalInstant>(instant),
            method_name,
        )
    }

    /// https://tc39.es/ecma402/#sec-unwrapdatetimeformat
    pub unsafe fn UnwrapDateTimeFormat(
        isolate: *mut Isolate,
        format_holder: Handle<JSReceiver>,
    ) -> MaybeDirectHandle<Self> {
        let native_context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
            <internal_Tagged_c3d49<Context>>::internal_new_T_768_2b277::<NativeContext>(Context::native_context(
                Isolate::context(isolate).op_arrow(),
            )),
            isolate,
        );
        let constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::intl_date_time_format_function(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut dtf = DirectHandle::<Object>::new();
        if !Intl::LegacyUnwrapReceiver(
            isolate,
            DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(format_holder),
            constructor,
            IsJSDateTimeFormat_Tagged_HeapObject(format_holder.internal_op_deref_const_a21ff().base),
        )
        .internal_To_T_const_289_0bbc7(&raw mut dtf)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 2. If Type(dtf) is not Object or dtf does not have an
        //    [[InitializedDateTimeFormat]] internal slot, then
        if !IsJSDateTimeFormat(dtf.internal_op_deref_const_1a7e3()) {
            // a. Throw a TypeError exception.
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSReceiver>(
                        Isolate::factory(isolate),
                        message_template::kIncompatibleMethodReceiver,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"UnwrapDateTimeFormat".as_ptr(),
                            allocation_type::kYoung,
                        ),
                        format_holder,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 3. Return dtf.
        MaybeDirectHandle::<Self>::new_T_259::<Self>(internal_Cast_T_SourceLocation_520_cef79::<Object, Self>(
            dtf,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

/// Convert the input in the form of
/// [+-\u2212]hh:?mm  to the ID acceptable for SimpleTimeZone
/// GMT[+-]hh or GMT[+-]hh:mm or empty
pub unsafe fn GetOffsetTimeZone(
    ret: *mut optional_string,
    isolate: *mut Isolate,
    mut time_zone: DirectHandle<String_>,
) {
    time_zone = String_::Flatten_String__DirectHandle(isolate, time_zone, allocation_type::kYoung);
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(
        &raw mut flat,
        time_zone.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw const no_gc,
    );
    let len = String__FlatContent::length(&raw const flat) as i32;
    if len < 3 {
        // Error
        *ret = optional_string::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    rt::local!(tz, basic_string<i8>);
    <basic_string<i8>>::ctor_0(tz, c"GMT".as_ptr(), rt::zeroed!(allocator<i8>));
    let _tz = rt::guard(tz);
    match String__FlatContent::Get(&raw const flat, 0) {
        8722 | 45 /* '-' */ => {
            <basic_string<i8>>::op_add_assign(tz, b'-' as i8);
        }
        43 /* '+' */ => {
            <basic_string<i8>>::op_add_assign(tz, b'+' as i8);
        }
        _ => {
            // Error
            *ret = optional_string::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
    }
    // 00 - 23
    let h0 = String__FlatContent::Get(&raw const flat, 1);
    let h1 = String__FlatContent::Get(&raw const flat, 2);
    if (h0 >= b'0' as u16 && h0 <= b'1' as u16 && h1 >= b'0' as u16 && h1 <= b'9' as u16)
        || (h0 == b'2' as u16 && h1 >= b'0' as u16 && h1 <= b'3' as u16)
    {
        <basic_string<i8>>::op_add_assign(tz, h0 as i8);
        <basic_string<i8>>::op_add_assign(tz, h1 as i8);
    } else {
        // Error
        *ret = optional_string::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    if len == 3 {
        optional_string::__Cr_ctor_string_ref_389_f6363(ret, tz);
        return;
    }
    let mut p: i32 = 3;
    let mut m0 = String__FlatContent::Get(&raw const flat, p as u32);
    if m0 == b':' as u16 {
        // Ignore ':'
        p = p.wrapping_add(1);
        if len == p {
            // Error
            *ret = optional_string::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        m0 = String__FlatContent::Get(&raw const flat, p as u32);
    }
    if len.wrapping_sub(p) != 2 {
        // Error
        *ret = optional_string::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    let m1 = String__FlatContent::Get(&raw const flat, p.wrapping_add(1) as u32);
    if m0 >= b'0' as u16 && m0 <= b'5' as u16 && m1 >= b'0' as u16 && m1 <= b'9' as u16 {
        <basic_string<i8>>::op_add_assign(tz, m0 as i8);
        <basic_string<i8>>::op_add_assign(tz, m1 as i8);
        optional_string::__Cr_ctor_string_ref_389_f6363(ret, tz);
        return;
    }
    // Error
    *ret = optional_string::__Cr_new_nullopt_t_77985(nullopt);
}

impl JSDateTimeFormat {
    pub unsafe fn CreateTimeZone(
        isolate: *mut Isolate,
        time_zone_string: DirectHandle<String_>,
    ) -> unique_ptr_TimeZone {
        // Create time zone as specified by the user. We have to re-create time zone
        // since calendar takes ownership.
        rt::local!(offsetTimeZone, optional_string);
        GetOffsetTimeZone(offsetTimeZone, isolate, time_zone_string);
        let _offsetTimeZone = rt::guard(offsetTimeZone);
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(
            &raw const (*offsetTimeZone).base.base.base.base.base,
        ) {
            let mut tz: unique_ptr_TimeZone = {
                rt::temp!(t_1, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(
                    t_1.p(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(optional_string::__Cr_op_arrow_85e75(offsetTimeZone)),
                );
                unique_ptr_TimeZone::new_165(createTimeZone(t_1.live()))
            };
            let _tz = rt::guard(&raw mut tz);
            core::mem::forget(_tz);
            return tz;
        }
        rt::local!(time_zone, basic_string<i8>);
        String_::ToStdString(time_zone, time_zone_string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _time_zone = rt::guard(time_zone);
        rt::local!(canonicalized, basic_string<i8>);
        Self::CanonicalizeTimeZoneID(canonicalized, time_zone);
        let _canonicalized = rt::guard(canonicalized);
        if <basic_string<i8>>::__Cr_empty_const_672c8(canonicalized) {
            return unique_ptr_TimeZone::new_157();
        }
        let mut tz: unique_ptr_TimeZone = {
            rt::temp!(t_2, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_2.p(), <basic_string<i8>>::__Cr_c_str_const_e0295(canonicalized));
            unique_ptr_TimeZone::new_165(createTimeZone(t_2.live()))
        };
        let _tz_2 = rt::guard(&raw mut tz);
        // 18.b If the result of IsValidTimeZoneName(timeZone) is false, then
        // i. Throw a RangeError exception.
        if !Intl::IsValidTimeZoneName(tz.op_deref()) {
            return unique_ptr_TimeZone::new_157();
        }
        unique_ptr_TimeZone::new(&raw mut tz)
    }
}

pub const kMaxCacheSize: usize = 9;

pub unsafe fn ClearCacheIfFull_Calendar(map: *mut SmallMap_bc8d) {
    if SmallMap_bc8d::base_size_const_3e44b(map) >= kMaxCacheSize {
        SmallMap_bc8d::base_clear_46de7(map);
    }
}

pub unsafe fn ClearCacheIfFull_DateTimePatternGenerator(map: *mut SmallMap_abde) {
    if SmallMap_abde::base_size_const_3e44b(map) >= kMaxCacheSize {
        SmallMap_abde::base_clear_de15f(map);
    }
}

pub unsafe fn ClearCacheIfFull_SimpleDateFormat(map: *mut SmallMap_6129) {
    if SmallMap_6129::base_size_const_3e44b(map) >= kMaxCacheSize {
        SmallMap_6129::base_clear_ff1f9(map);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CalendarCache {
    pub map_: SmallMap_bc8d,
    pub mutex_: Mutex,
}

impl CalendarCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SmallMap_bc8d::ctor(&raw mut (*this).map_);
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn CreateCalendar(
        this: *mut Self,
        locale: *const Locale,
        tz: *mut TimeZone,
    ) -> *mut crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar {
        rt::local!(tz_id, UnicodeString);
        UnicodeString::ctor(tz_id);
        let _tz_id = rt::guard(tz_id);
        TimeZone::getID(tz, tz_id);
        rt::local!(key, basic_string<i8>);
        <basic_string<i8>>::ctor(key);
        let _key = rt::guard(key);
        UnicodeString::toUTF8String_string(tz_id, key);
        <basic_string<i8>>::op_add_assign(key, b':' as i8);
        <basic_string<i8>>::op_add_assign_i8_ptr(key, icu_78_getName_const_1aa0f(locale));
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = SmallMap_bc8d::find_string_ref(&raw mut (*this).map_, key);
        if !SmallMap_bc8d_iterator::base_op_eq_iterator_ref_const_965ef(
            &raw const it,
            SmallMap_bc8d::base_end_fbda3(&raw mut (*this).map_),
        ) {
            if !tz.is_null() {
                ((**(tz as *const *const TimeZone_vtable)).delete)(tz);
            }
            let this_1 = (*SmallMap_bc8d_iterator::base_op_arrow_const_945fd(&raw const it)).second.op_arrow()
                as *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
            return ((**(this_1 as *const *const Calendar_vtable)).clone)(this_1);
        }
        // Create a calendar using locale, and apply time zone to it.
        let mut status = U_ZERO_ERROR;
        let mut calendar = unique_ptr_Calendar::new_165(createInstance_TimeZone_ptr(tz, locale, &raw mut status));
        let _calendar = rt::guard(&raw mut calendar);
        let this_2 =
            calendar.op_arrow() as *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
        if ((**(this_2 as *const *const Calendar_vtable)).getDynamicClassID)(this_2) == icu_78_getStaticClassID_f355d()
            || strcmp(
                {
                    let this_3 = calendar.op_arrow()
                        as *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
                    ((**(this_3 as *const *const Calendar_vtable)).getType)(this_3)
                },
                c"iso8601".as_ptr(),
            ) == 0
        {
            let gc = calendar.get() as *mut GregorianCalendar;
            status = U_ZERO_ERROR;
            // The beginning of ECMAScript time, namely -(2**53)
            let start_of_time: f64 = -9007199254740992.0;
            setGregorianChange(gc, start_of_time, &raw mut status);
        }
        ClearCacheIfFull_Calendar(&raw mut (*this).map_);
        unique_ptr_Calendar::op_assign_unique_ptr_Calendar_ref(
            SmallMap_bc8d::base_op_index_string_ref_c56c9(&raw mut (*this).map_, key),
            &raw mut calendar,
        );
        let this_5 = (*SmallMap_bc8d::base_op_index_string_ref_c56c9(&raw mut (*this).map_, key)).op_arrow()
            as *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
        ((**(this_5 as *const *const Calendar_vtable)).clone)(this_5)
    }
}

pub unsafe fn CreateCalendar(
    isolate: *mut Isolate,
    icu_locale: *const Locale,
    tz: *mut TimeZone,
) -> *mut crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar {
    CalendarCache::CreateCalendar(
        LazyInstanceImpl_CalendarCache_b747::base_Pointer_b1bf0(CreateCalendar_calendar_cache.p()),
        icu_locale,
        tz,
    )
}

pub static CreateCalendar_calendar_cache: rt::Global<LazyInstanceImpl_CalendarCache_b747> = rt::Global::zeroed();

pub unsafe fn ReplaceHourCycleInPattern(
    ret: *mut UnicodeString,
    pattern: *mut UnicodeString,
    hc: JSDateTimeFormat_HourCycle,
) {
    let mut replacement: u16 = 0;
    match hc {
        js_date_time_format_hour_cycle::kUndefined => {
            icu_78_ctor_UnicodeString_ref_6bcf6(ret, pattern);
            return;
        }
        js_date_time_format_hour_cycle::kH11 => {
            replacement = b'K' as u16;
        }
        js_date_time_format_hour_cycle::kH12 => {
            replacement = b'h' as u16;
        }
        js_date_time_format_hour_cycle::kH23 => {
            replacement = b'H' as u16;
        }
        js_date_time_format_hour_cycle::kH24 => {
            replacement = b'k' as u16;
        }
        _ => {}
    }
    let mut replace = true;
    UnicodeString::ctor(ret);
    let _result = rt::guard(ret);
    let mut last: u16 = 0;
    let mut i: i32 = 0;
    while i < UnicodeString::length(pattern) {
        let ch = UnicodeString::charAt(pattern, i);
        match ch {
            39 /* '\'' */ => {
                replace = !replace;
                UnicodeString::append(ret, ch);
            }
            72 /* 'H' */ | 104 /* 'h' */ | 75 /* 'K' */ | 107 /* 'k' */ => {
                // If the previous field is a day, add a space before the hour.
                if replace && last == 100 {
                    append(ret, b' ' as i32);
                }
                UnicodeString::append(ret, if replace { replacement } else { ch });
            }
            _ => {
                UnicodeString::append(ret, ch);
            }
        }
        last = ch;
        i = i.wrapping_add(1);
    }
    core::mem::forget(_result);
}

pub unsafe fn CreateICUDateFormat(
    icu_locale: *const Locale,
    skeleton: *const UnicodeString,
    generator: *mut DateTimePatternGenerator,
    hc: JSDateTimeFormat_HourCycle,
) -> unique_ptr_SimpleDateFormat {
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
    rt::local!(pattern, UnicodeString);
    UnicodeString::ctor(pattern);
    let _pattern = rt::guard(pattern);
    let mut status = U_ZERO_ERROR;
    {
        rt::temp!(t_1, UnicodeString);
        getBestPattern(t_1.p(), generator, skeleton, UDATPG_MATCH_HOUR_FIELD_LENGTH, &raw mut status);
        icu_78_op_assign_UnicodeString_ref_c40d1(pattern, t_1.live());
    }
    {
        rt::temp!(t_3, UnicodeString);
        rt::temp!(t_2, UnicodeString);
        ReplaceHourCycleInPattern(
            t_2.p(),
            {
                icu_78_ctor_UnicodeString_ref_9c910(t_3.p(), pattern);
                t_3.live()
            },
            hc,
        );
        icu_78_op_assign_UnicodeString_ref_c40d1(pattern, t_2.live());
    }
    // Make formatter from skeleton. Calendar and numbering system are added
    // to the locale as Unicode extension (if they were specified at all).
    status = U_ZERO_ERROR;
    let p_4 = op_new(size_of::<SimpleDateFormat>()) as *mut SimpleDateFormat;
    if !p_4.is_null() {
        ctor_UnicodeString_ref_Locale_ref_UErrorCode_ref(p_4, pattern, icu_locale, &raw mut status);
    }
    let mut date_format = unique_ptr_SimpleDateFormat::new_165(p_4);
    let _date_format = rt::guard(&raw mut date_format);
    if U_FAILURE(status) != 0 {
        return unique_ptr_SimpleDateFormat::new_157();
    }
    unique_ptr_SimpleDateFormat::new(&raw mut date_format)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateFormatCache {
    pub map_: SmallMap_6129,
    pub mutex_: Mutex,
}

impl DateFormatCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SmallMap_6129::ctor(&raw mut (*this).map_);
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn Create(
        this: *mut Self,
        icu_locale: *const Locale,
        skeleton: *const UnicodeString,
        generator: *mut DateTimePatternGenerator,
        hc: JSDateTimeFormat_HourCycle,
    ) -> *mut SimpleDateFormat {
        rt::local!(key, basic_string<i8>);
        <basic_string<i8>>::ctor(key);
        let _key = rt::guard(key);
        UnicodeString::toUTF8String_string(skeleton, key);
        <basic_string<i8>>::op_add_assign(key, b':' as i8);
        <basic_string<i8>>::op_add_assign_i8_ptr(key, icu_78_getName_const_1aa0f(icu_locale));
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = SmallMap_6129::find_string_ref(&raw mut (*this).map_, key);
        if !SmallMap_6129_iterator::base_op_eq_iterator_ref_const_965ef(
            &raw const it,
            SmallMap_6129::base_end_fbda3(&raw mut (*this).map_),
        ) {
            let this_1 = (*SmallMap_6129_iterator::base_op_arrow_const_945fd(&raw const it)).second.op_arrow()
                as *const SimpleDateFormat;
            return ((**(this_1 as *const *const SimpleDateFormat_vtable)).clone)(this_1);
        }
        ClearCacheIfFull_SimpleDateFormat(&raw mut (*this).map_);
        let mut instance = CreateICUDateFormat(icu_locale, skeleton, generator, hc);
        let _instance = rt::guard(&raw mut instance);
        if op_eq::<SimpleDateFormat, __Cr_default_delete_b7b17<SimpleDateFormat>>(
            instance,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return std::ptr::null_mut::<SimpleDateFormat>();
        }
        unique_ptr_SimpleDateFormat::op_assign_unique_ptr_SimpleDateFormat_ref(
            SmallMap_6129::base_op_index_string_ref_af1d7(&raw mut (*this).map_, key),
            &raw mut instance,
        );
        let this_3 = (*SmallMap_6129::base_op_index_string_ref_af1d7(&raw mut (*this).map_, key)).op_arrow()
            as *const SimpleDateFormat;
        ((**(this_3 as *const *const SimpleDateFormat_vtable)).clone)(this_3)
    }
}

pub unsafe fn CreateICUDateFormatFromCache(
    icu_locale: *const Locale,
    skeleton: *const UnicodeString,
    generator: *mut DateTimePatternGenerator,
    hc: JSDateTimeFormat_HourCycle,
) -> unique_ptr_SimpleDateFormat {
    unique_ptr_SimpleDateFormat::new_165(DateFormatCache::Create(
        LazyInstanceImpl_DateFormatCache_9311::base_Pointer_9b4be(CreateICUDateFormatFromCache_cache.p()),
        icu_locale,
        skeleton,
        generator,
        hc,
    ))
}

pub static CreateICUDateFormatFromCache_cache: rt::Global<LazyInstanceImpl_DateFormatCache_9311> = rt::Global::zeroed();

/// We treat PatternKind::kDate different than other because most of the
/// pre-existing usage are using the formatter with Date() and Temporal is
/// new and not yet adopted by the web yet. We try to optimize the performance
/// and memory usage for the pre-existing code so we cache for it.
/// We may later consider caching Temporal one also if the usage increase.
/// Right now we want to avoid making the constructor more expensive and
/// increasing overhead in the object.
pub unsafe fn LazyCreateDateIntervalFormat(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    date_style: JSDateTimeFormat_DateTimeStyle,
    time_style: JSDateTimeFormat_DateTimeStyle,
    has_to_locale_string_time_zone: bool,
) -> unique_ptr_DateIntervalFormat {
    if kind == pattern_kind::kDate {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let icu_format = Managed::<DateIntervalFormat>::raw::<{ kIcuDateIntervalFormatTag }>(
            JSDateTimeFormat::icu_date_interval_format(
                date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .op_arrow(),
            no_gc,
        );
        if !icu_format.is_null() {
            return unique_ptr_DateIntervalFormat::new_165(((**(icu_format
                as *const *const DateIntervalFormat_vtable))
                .clone)(icu_format));
        }
    }
    let mut status = U_ZERO_ERROR;
    rt::local!(loc, Locale);
    icu_78_ctor_Locale_ref_4c688(
        loc,
        Managed_Ptr::<Locale>::op_deref(
            &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                JSDateTimeFormat::icu_locale(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow(),
            ))
            .0,
        ),
    );
    let _loc = rt::guard(loc);
    // We need to pass in the hc to DateIntervalFormat by using Unicode 'hc'
    // extension.
    rt::local!(hcString, basic_string<i8>);
    ToHourCycleString(
        hcString,
        JSDateTimeFormat::hour_cycle(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    let _hcString = rt::guard(hcString);
    if !<basic_string<i8>>::__Cr_empty_const_672c8(hcString) {
        setUnicodeKeywordValue(
            loc,
            {
                rt::local!(v_1, StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(v_1, c"hc".as_ptr());
                *v_1
            },
            StringPiece::new_string_ref(hcString),
            &raw mut status,
        );
    }
    let mut icu_simple_date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _icu_simple_date_format = rt::guard(&raw mut icu_simple_date_format);
    rt::local!(skeleton, UnicodeString);
    {
        rt::temp!(t_2, UnicodeString);
        SkeletonFromDateFormat(t_2.p(), Managed_Ptr::<SimpleDateFormat>::op_deref(&raw mut icu_simple_date_format));
        GetSkeletonForPatternKind(
            skeleton,
            t_2.live(),
            JSDateTimeFormat::explicit_components_in_options(
                date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            kind,
            date_style,
            time_style,
            has_to_locale_string_time_zone,
        );
    }
    let _skeleton = rt::guard(skeleton);
    let mut date_interval_format =
        unique_ptr_DateIntervalFormat::new_165(createInstance_UnicodeString_ref(skeleton, loc, &raw mut status));
    let _date_interval_format = rt::guard(&raw mut date_interval_format);
    let this_3 = date_interval_format.op_arrow();
    ((**(this_3 as *const *const DateIntervalFormat_vtable)).setTimeZone)(this_3, {
        let this_4 = Managed_Ptr::<SimpleDateFormat>::op_arrow(&raw mut icu_simple_date_format) as *const DateFormat;
        ((**(this_4 as *const *const DateFormat_vtable)).getTimeZone)(this_4)
    });
    if kind != pattern_kind::kDate {
        return unique_ptr_DateIntervalFormat::new(&raw mut date_interval_format);
    }
    let managed_interval_format = Managed::<DateIntervalFormat>::From_shared_ptr_DateIntervalFormat(
        isolate,
        0,
        <shared_ptr<DateIntervalFormat>>::new_abef(&raw mut date_interval_format),
        allocation_type::kYoung,
    );
    JSDateTimeFormat::set_icu_date_interval_format(
        date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        managed_interval_format.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let this_5 = Managed::<DateIntervalFormat>::raw::<{ kIcuDateIntervalFormatTag }>(
        managed_interval_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        no_gc,
    ) as *const DateIntervalFormat;
    unique_ptr_DateIntervalFormat::new_165(((**(this_5 as *const *const DateIntervalFormat_vtable)).clone)(this_5))
}

pub unsafe fn HourCycleFromPattern(pattern: *mut UnicodeString) -> JSDateTimeFormat_HourCycle {
    let mut in_quote = false;
    for i in 0..UnicodeString::length(pattern) {
        let ch = UnicodeString::op_index(pattern, i);
        match ch {
            39 /* '\'' */ => {
                in_quote = !in_quote;
            }
            75 /* 'K' */ => {
                if !in_quote {
                    return js_date_time_format_hour_cycle::kH11;
                }
            }
            104 /* 'h' */ => {
                if !in_quote {
                    return js_date_time_format_hour_cycle::kH12;
                }
            }
            72 /* 'H' */ => {
                if !in_quote {
                    return js_date_time_format_hour_cycle::kH23;
                }
            }
            107 /* 'k' */ => {
                if !in_quote {
                    return js_date_time_format_hour_cycle::kH24;
                }
            }
            _ => {}
        }
    }
    js_date_time_format_hour_cycle::kUndefined
}

pub unsafe fn DateTimeStyleToEStyle(style: JSDateTimeFormat_DateTimeStyle) -> DateFormat_EStyle {
    match style {
        js_date_time_format_date_time_style::kFull => return DateFormat::kFull,
        js_date_time_format_date_time_style::kLong => return DateFormat::kLong,
        js_date_time_format_date_time_style::kMedium => return DateFormat::kMedium,
        js_date_time_format_date_time_style::kShort => return DateFormat::kShort,
        js_date_time_format_date_time_style::kUndefined => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ReplaceSkeleton(ret: *mut UnicodeString, input: *mut UnicodeString, hc: JSDateTimeFormat_HourCycle) {
    UnicodeString::ctor(ret);
    let _result = rt::guard(ret);
    let mut to: u16 = 0;
    match hc {
        js_date_time_format_hour_cycle::kH11 => {
            to = b'K' as u16;
        }
        js_date_time_format_hour_cycle::kH12 => {
            to = b'h' as u16;
        }
        js_date_time_format_hour_cycle::kH23 => {
            to = b'H' as u16;
        }
        js_date_time_format_hour_cycle::kH24 => {
            to = b'k' as u16;
        }
        js_date_time_format_hour_cycle::kUndefined => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    let mut i: i32 = 0;
    while i < UnicodeString::length(input) {
        match UnicodeString::op_index(input, i) {
            // We need to skip 'a', 'b', 'B' here due to
            // https://unicode-org.atlassian.net/browse/ICU-20437
            97 /* 'a' */ | 98 /* 'b' */ | 66 /* 'B' */ => {
                // ignore
            }
            104 /* 'h' */ | 72 /* 'H' */ | 75 /* 'K' */ | 107 /* 'k' */ => {
                UnicodeString::op_add_assign_u16(ret, to);
            }
            _ => {
                UnicodeString::op_add_assign_u16(ret, UnicodeString::op_index(input, i));
            }
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_result);
}

pub unsafe fn DateTimeStylePattern(
    date_style: JSDateTimeFormat_DateTimeStyle,
    time_style: JSDateTimeFormat_DateTimeStyle,
    icu_locale: *mut Locale,
    hc: JSDateTimeFormat_HourCycle,
    generator: *mut DateTimePatternGenerator,
) -> unique_ptr_SimpleDateFormat {
    let mut result = unique_ptr_SimpleDateFormat::new_157();
    let _result = rt::guard(&raw mut result);
    if date_style != js_date_time_format_date_time_style::kUndefined {
        if time_style != js_date_time_format_date_time_style::kUndefined {
            unique_ptr_SimpleDateFormat::reset_SimpleDateFormat_ptr(
                &raw mut result,
                createDateTimeInstance(DateTimeStyleToEStyle(date_style), DateTimeStyleToEStyle(time_style), icu_locale)
                    as *mut SimpleDateFormat,
            );
        } else {
            unique_ptr_SimpleDateFormat::reset_SimpleDateFormat_ptr(
                &raw mut result,
                createDateInstance(DateTimeStyleToEStyle(date_style), icu_locale) as *mut SimpleDateFormat,
            );
            // For instance without time, we do not need to worry about the hour cycle
            // impact so we can return directly.
            if !op_eq::<SimpleDateFormat, __Cr_default_delete_b7b17<SimpleDateFormat>>(
                result,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                return unique_ptr_SimpleDateFormat::new(&raw mut result);
            }
        }
    } else if time_style != js_date_time_format_date_time_style::kUndefined {
        unique_ptr_SimpleDateFormat::reset_SimpleDateFormat_ptr(
            &raw mut result,
            createTimeInstance(DateTimeStyleToEStyle(time_style), icu_locale) as *mut SimpleDateFormat,
        );
    } else {
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    let mut status = U_ZERO_ERROR;
    // Somehow we fail to create the instance.
    if result.get().is_null() {
        // Fallback to the locale without "nu".
        if {
            rt::temp!(t_1, basic_string<i8>);
            Locale::getUnicodeKeywordValue_string(
                t_1.p(),
                icu_locale,
                {
                    rt::local!(v_2, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_2, c"nu".as_ptr());
                    *v_2
                },
                &raw mut status,
            );
            !<basic_string<i8>>::__Cr_empty_const_672c8(t_1.live())
        } {
            status = U_ZERO_ERROR;
            setUnicodeKeywordValue(
                icu_locale,
                {
                    rt::local!(v_3, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_3, c"nu".as_ptr());
                    *v_3
                },
                StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                &raw mut status,
            );
            return DateTimeStylePattern(date_style, time_style, icu_locale, hc, generator);
        }
        status = U_ZERO_ERROR;
        // Fallback to the locale without "hc".
        if {
            rt::temp!(t_4, basic_string<i8>);
            Locale::getUnicodeKeywordValue_string(
                t_4.p(),
                icu_locale,
                {
                    rt::local!(v_5, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_5, c"hc".as_ptr());
                    *v_5
                },
                &raw mut status,
            );
            !<basic_string<i8>>::__Cr_empty_const_672c8(t_4.live())
        } {
            status = U_ZERO_ERROR;
            setUnicodeKeywordValue(
                icu_locale,
                {
                    rt::local!(v_6, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_6, c"hc".as_ptr());
                    *v_6
                },
                StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                &raw mut status,
            );
            return DateTimeStylePattern(date_style, time_style, icu_locale, hc, generator);
        }
        status = U_ZERO_ERROR;
        // Fallback to the locale without "ca".
        if {
            rt::temp!(t_7, basic_string<i8>);
            Locale::getUnicodeKeywordValue_string(
                t_7.p(),
                icu_locale,
                {
                    rt::local!(v_8, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_8, c"ca".as_ptr());
                    *v_8
                },
                &raw mut status,
            );
            !<basic_string<i8>>::__Cr_empty_const_672c8(t_7.live())
        } {
            status = U_ZERO_ERROR;
            setUnicodeKeywordValue(
                icu_locale,
                {
                    rt::local!(v_9, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_9, c"ca".as_ptr());
                    *v_9
                },
                StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                &raw mut status,
            );
            return DateTimeStylePattern(date_style, time_style, icu_locale, hc, generator);
        }
        return unique_ptr_SimpleDateFormat::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    rt::local!(pattern, UnicodeString);
    UnicodeString::ctor(pattern);
    let _pattern = rt::guard(pattern);
    let this_10 = result.op_arrow() as *const SimpleDateFormat;
    icu_78_op_assign_UnicodeString_ref_5ecf9(
        pattern,
        ((**(this_10 as *const *const SimpleDateFormat_vtable)).toPattern)(this_10, pattern),
    );
    status = U_ZERO_ERROR;
    rt::local!(skeleton, UnicodeString);
    staticGetSkeleton(skeleton, pattern, &raw mut status);
    let _skeleton = rt::guard(skeleton);
    // If the skeleton match the HourCycle, we just return it.
    if {
        rt::temp!(t_11, UnicodeString);
        icu_78_ctor_UnicodeString_ref_9c910(t_11.p(), pattern);
        hc == HourCycleFromPattern(t_11.live())
    } {
        return unique_ptr_SimpleDateFormat::new(&raw mut result);
    }
    {
        rt::temp!(t_13, UnicodeString);
        rt::temp!(t_12, UnicodeString);
        ReplaceSkeleton(
            t_12.p(),
            {
                icu_78_ctor_UnicodeString_ref_9c910(t_13.p(), skeleton);
                t_13.live()
            },
            hc,
        );
        CreateICUDateFormatFromCache(icu_locale, t_12.live(), generator, hc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimePatternGeneratorCache {
    pub map_: SmallMap_abde,
    pub mutex_: Mutex,
}

impl DateTimePatternGeneratorCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SmallMap_abde::ctor(&raw mut (*this).map_);
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    /// Return a clone copy that the caller have to free.
    #[inline]
    pub unsafe fn CreateGenerator(
        this: *mut Self,
        isolate: *mut Isolate,
        locale: *const Locale,
    ) -> *mut DateTimePatternGenerator {
        rt::local!(key, basic_string<i8>);
        <basic_string<i8>>::ctor_0(key, icu_78_getName_const_1aa0f(locale), rt::zeroed!(allocator<i8>));
        let _key = rt::guard(key);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = SmallMap_abde::find_string_ref(&raw mut (*this).map_, key);
        let mut orig: *mut DateTimePatternGenerator;
        if !SmallMap_abde_iterator::base_op_eq_iterator_ref_const_965ef(
            &raw const it,
            SmallMap_abde::base_end_fbda3(&raw mut (*this).map_),
        ) {
            orig = (*SmallMap_abde_iterator::base_op_arrow_const_945fd(&raw const it)).second.get();
        } else {
            let mut status = U_ZERO_ERROR;
            orig = icu_78_createInstance_Locale_ref_UErrorCode_ref_b0f42(locale, &raw mut status);
            // It may not be an U_MEMORY_ALLOCATION_ERROR.
            // Fallback to use "root".
            if U_FAILURE(status) != 0 {
                status = U_ZERO_ERROR;
                {
                    rt::temp!(t_1, Locale);
                    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                        t_1.p(),
                        c"root".as_ptr(),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                    );
                    orig = icu_78_createInstance_Locale_ref_UErrorCode_ref_b0f42(t_1.live(), &raw mut status);
                }
            }
            if U_SUCCESS(status) != 0 && !orig.is_null() {
                if (*v8_flags.p()).intl_date_time_pattern_generator_cache_eviction.to_bool() {
                    ClearCacheIfFull_DateTimePatternGenerator(&raw mut (*this).map_);
                }
                unique_ptr_DateTimePatternGenerator::reset_DateTimePatternGenerator_ptr(
                    SmallMap_abde::base_op_index_string_ref_8d712(&raw mut (*this).map_, key),
                    orig,
                );
            } else {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"DateTimePatternGeneratorCache::CreateGenerator".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
        }
        let clone: *mut DateTimePatternGenerator = if !orig.is_null() {
            icu_78_clone_const_6ddd9(orig)
        } else {
            std::ptr::null_mut::<DateTimePatternGenerator>()
        };
        if clone.is_null() {
            V8::FatalProcessOutOfMemory(
                isolate,
                c"DateTimePatternGeneratorCache::CreateGenerator".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        clone
    }
}

pub type FormatMatcherOption = u32;
pub const kBestFit: FormatMatcherOption = 0;
pub const kBasic: FormatMatcherOption = 1;

impl JSDateTimeFormat {
    /// https://tc39.es/ecma402/#sec-initializedatetimeformat
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        Self::CreateDateTimeFormat(
            isolate,
            map,
            locales,
            input_options,
            js_date_time_format_required_option::kAny,
            js_date_time_format_defaults_option::kDate,
            MaybeDirectHandle::<String_>::new(),
            service,
        )
    }

    pub unsafe fn CreateDateTimeFormat(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        required: JSDateTimeFormat_RequiredOption,
        defaults: JSDateTimeFormat_DefaultsOption,
        toLocaleStringTimeZone: MaybeDirectHandle<String_>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::local!(maybe_requested_locales, Maybe<vector_string>);
        Intl::CanonicalizeLocaleList(maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(maybe_requested_locales);
        if Maybe::<vector_string>::v8_IsEmpty_const_0dcf9(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::new();
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe::<vector_string>::v8_FromJust_const_754ca(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Let options be ? CoerceOptionsToObject(_options_).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !CoerceOptionsToObject(isolate, input_options, service).internal_To_T_const_289_0bbc7(&raw mut options) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 5. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let locale_matcher = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_locale_matcher);
        let mut calendar_str = DirectHandle::<String_>::new();
        rt::local!(numbering_system_str, basic_string<i8>);
        <basic_string<i8>>::ctor(numbering_system_str);
        let _numbering_system_str = rt::guard(numbering_system_str);
        // 6. Let calendar be ? GetOption(options, "calendar",
        //    "string", undefined, undefined).
        let maybe_calendar = GetStringOption(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_calendar_string_5021e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            &raw mut calendar_str,
        );
        if maybe_calendar.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        // Unfortunately needs to be a std::string because of Intl::IsValidCalendar
        rt::local!(calendar_stdstr, basic_string<i8>);
        <basic_string<i8>>::ctor(calendar_stdstr);
        let _calendar_stdstr = rt::guard(calendar_stdstr);
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_calendar) {
            {
                rt::temp!(t_1, basic_string<i8>);
                String_::ToStdString(t_1.p(), calendar_str.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(calendar_stdstr, t_1.live());
            }
            rt::local!(default_locale, Locale);
            icu_78_ctor_d8abf(default_locale);
            let _default_locale = rt::guard(default_locale);
            if !Intl::IsWellFormedCalendar(<basic_string<i8>>::to_string_view(calendar_stdstr)) {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_MessageTemplate_T_T_1090::<InternalizedString, String_>(
                            Isolate::factory(isolate),
                            message_template::kInvalid,
                            FactoryBase::<Factory>::internal_calendar_string_5021e(
                                factory as *mut FactoryBase<Factory>,
                            ),
                            calendar_str,
                        )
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
        // 8. Let numberingSystem be ? GetOption(options, "numberingSystem",
        //    "string", undefined, undefined).
        let maybe_numberingSystem =
            Intl::GetNumberingSystem_Isolate_ptr(isolate, options, service, numbering_system_str);
        if maybe_numberingSystem.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        // 6. Let hour12 be ? GetOption(options, "hour12", "boolean", undefined,
        // undefined).
        let mut hour12 = false;
        let maybe_get_hour12 = GetBoolOption(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_hour12_string_d3c1c(factory as *mut FactoryBase<Factory>),
            ),
            service,
            &raw mut hour12,
        );
        if maybe_get_hour12.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        // 7. Let hourCycle be ? GetOption(options, "hourCycle", "string", « "h11",
        // "h12", "h23", "h24" », undefined).
        let maybe_hour_cycle = GetHourCycle(isolate, options, service);
        if maybe_hour_cycle.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let mut hour_cycle = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_hour_cycle);
        // 8. If hour12 is not undefined, then
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_get_hour12) {
            // a. Let hourCycle be null.
            hour_cycle = js_date_time_format_hour_cycle::kUndefined;
        }
        // 9. Set opt.[[hc]] to hourCycle.

        // https://tc39.es/ecma402/#sec-intl.datetimeformat-internal-slots
        // The value of the [[RelevantExtensionKeys]] internal slot is
        // « "ca", "nu", "hc" ».

        // 10. Let localeData be %DateTimeFormat%.[[LocaleData]].
        // 11. Let r be ResolveLocale( %DateTimeFormat%.[[AvailableLocales]],
        //     requestedLocales, opt, %DateTimeFormat%.[[RelevantExtensionKeys]],
        //     localeData).
        //
        rt::local!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_4, [basic_string<i8>; 3]);
            rt::temp!(t_3, set_string);
            rt::temp!(t_2, Maybe<Intl_ResolvedLocale>);
            Intl::ResolveLocale(
                t_2.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                locale_matcher,
                {
                    set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                        t_3.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_5 = t_4.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_5, c"nu".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(a_5.add(1), c"ca".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(a_5.add(2), c"hc".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_4.live()
                            } as *const basic_string<i8>,
                            __size_: 3,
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
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        let mut status = U_ZERO_ERROR;
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_calendar) {
            let ca_extension_it =
                map_string_string::find_i8_array_ref::<3>(&raw mut (*r).extensions, c"ca".as_ptr() as *const [i8; 3]);
            if __Cr_op_ne_T_T_c0603::<
                basic_string<i8>,
                basic_string<i8>,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(
                ca_extension_it,
                map_string_string::end::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(&raw mut (*r).extensions),
            ) && !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_arrow_const_f7497(
                    &raw const ca_extension_it,
                ))
                .second,
                calendar_stdstr,
            ) && Intl::IsValidCalendar(icu_locale, calendar_stdstr)
            {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        rt::local!(v_6, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_6, c"ca".as_ptr());
                        *v_6
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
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
                        rt::local!(v_7, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_7, c"nu".as_ptr());
                        *v_7
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        // Need to keep a copy of icu_locale which not changing "ca", "nu", "hc"
        // by option.
        rt::local!(resolved_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(resolved_locale, icu_locale);
        let _resolved_locale = rt::guard(resolved_locale);
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_calendar)
            && Intl::IsValidCalendar(icu_locale, calendar_stdstr)
        {
            setUnicodeKeywordValue(
                icu_locale,
                {
                    rt::local!(v_8, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_8, c"ca".as_ptr());
                    *v_8
                },
                StringPiece::new_string_ref(calendar_stdstr),
                &raw mut status,
            );
        }
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_numberingSystem)
            && Intl::IsValidNumberingSystem(numbering_system_str)
        {
            setUnicodeKeywordValue(
                icu_locale,
                {
                    rt::local!(v_9, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_9, c"nu".as_ptr());
                    *v_9
                },
                StringPiece::new_string_ref(numbering_system_str),
                &raw mut status,
            );
        }
        let mut generator =
            unique_ptr_DateTimePatternGenerator::new_165(DateTimePatternGeneratorCache::CreateGenerator(
                LazyInstanceImpl_3948::base_Pointer_6e111(JSDateTimeFormat_CreateDateTimeFormat_generator_cache.p()),
                isolate,
                icu_locale,
            ));
        let _generator = rt::guard(&raw mut generator);
        // 15.Let hcDefault be dataLocaleData.[[hourCycle]].
        let hc_default = ToHourCycle_UDateFormatHourCycle(getDefaultHourCycle(generator.op_arrow(), &raw mut status));
        // 16.Let hc be r.[[hc]].
        let mut hc = js_date_time_format_hour_cycle::kUndefined;
        if hour_cycle == js_date_time_format_hour_cycle::kUndefined {
            let hc_extension_it =
                map_string_string::find_i8_array_ref::<3>(&raw mut (*r).extensions, c"hc".as_ptr() as *const [i8; 3]);
            if __Cr_op_ne_T_T_c0603::<
                basic_string<i8>,
                basic_string<i8>,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(
                hc_extension_it,
                map_string_string::end::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(&raw mut (*r).extensions),
            ) {
                hc = ToHourCycle(
                    &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_arrow_const_f7497(
                        &raw const hc_extension_it,
                    ))
                    .second,
                );
            }
        } else {
            hc = hour_cycle;
        }
        // 25. If hour12 is true, then
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_get_hour12) {
            if hour12 {
                // a. Let hc be dataLocaleData.[[hourCycle12]].
                hc = DefaultHourCycle12(icu_locale, hc_default);
                // 26. Else if hour12 is false, then
            } else {
                // a. Let hc be dataLocaleData.[[hourCycle24]].
                hc = DefaultHourCycle24(icu_locale, hc_default);
            }
        } else {
            // 27. Else,
            // a. Assert: hour12 is undefined.
            // b. Let hc be r.[[hc]].
            // c. If hc is null, set hc to dataLocaleData.[[hourCycle]].
            if hc == js_date_time_format_hour_cycle::kUndefined {
                hc = hc_default;
            }
        }
        // 17. Let timeZone be ? Get(options, "timeZone").
        let mut time_zone_obj = DirectHandle::<Object>::new();
        if !Object::GetPropertyOrElement_DirectHandle_Name(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(options),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_timeZone_string_6e79c(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_To_T_const_85_50569(&raw mut time_zone_obj)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let mut tz = unique_ptr_TimeZone::new_157();
        let _tz = rt::guard(&raw mut tz);
        // 28. If timeZone is undefined, then
        if IsUndefined(time_zone_obj.internal_op_deref_const_1a7e3()) {
            // a. If toLocaleStringTimeZone is present, then
            if !toLocaleStringTimeZone.IsEmpty() {
                //    i. Set timeZone to toLocaleStringTimeZone.
                unique_ptr_TimeZone::op_assign_unique_ptr_TimeZone_ref(
                    &raw mut tz,
                    &mut rt::scoped(Self::CreateTimeZone(isolate, toLocaleStringTimeZone.ToHandleChecked())).0,
                );
                // b. Else
            } else {
                //    i. Set timeZone to SystemTimeZoneIdentifier().
                unique_ptr_TimeZone::reset_TimeZone_ptr(&raw mut tz, createDefault());
            }
        } else {
            // a. If toLocaleStringTimeZone is present, throw a TypeError exception.
            if !toLocaleStringTimeZone.IsEmpty() {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                            Isolate::factory(isolate),
                            message_template::kInvalidTimeZone,
                            toLocaleStringTimeZone.ToHandleChecked(),
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
            // b. Set timeZone to ? ToString(timeZone).
            let mut time_zone = DirectHandle::<String_>::new();
            if !Object::ToString_Object_DirectHandle(isolate, time_zone_obj)
                .internal_To_T_const_289_0bbc7(&raw mut time_zone)
            {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
            unique_ptr_TimeZone::op_assign_unique_ptr_TimeZone_ref(
                &raw mut tz,
                &mut rt::scoped(Self::CreateTimeZone(isolate, time_zone)).0,
            );
        }
        if tz.get().is_null() {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_DirectHandle_Object(
                        Isolate::factory(isolate),
                        message_template::kInvalidTimeZone,
                        time_zone_obj,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let mut calendar = unique_ptr_Calendar::new_165(CreateCalendar(
            isolate,
            icu_locale,
            unique_ptr_TimeZone::release(&raw mut tz),
        ));
        let _calendar = rt::guard(&raw mut calendar);
        // 18.b If the result of IsValidTimeZoneName(timeZone) is false, then
        // i. Throw a RangeError exception.
        if calendar.get().is_null() {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_DirectHandle_Object(
                        Isolate::factory(isolate),
                        message_template::kInvalidTimeZone,
                        time_zone_obj,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let mut icu_date_format = unique_ptr_SimpleDateFormat::new_157();
        let _icu_date_format = rt::guard(&raw mut icu_date_format);
        // 35. Let hasExplicitFormatComponents be false.
        let mut explicit_format_components: i32 = 0; // The fields which are not undefined.
        // 36. For each row of Table 1, except the header row, do
        let mut has_hour_option = false;
        rt::local!(skeleton, basic_string<i8>);
        <basic_string<i8>>::ctor(skeleton);
        let _skeleton = rt::guard(skeleton);
        let range_1 = GetPatternData(hc);
        for item in rt::each(vector_PatternData::begin_const(range_1).__i_, vector_PatternData::end_const(range_1).__i_)
        {
            // Need to read fractionalSecondDigits before reading the timeZoneName
            if (*item).property == date_time_property::kTimeZoneName {
                // Let _value_ be ? GetNumberOption(options, "fractionalSecondDigits", 1,
                // 3, *undefined*). The *undefined* is represented by value 0 here.
                let mut fsd: i32 = 0;
                if !Maybe::<i32>::v8_To_T_const_78c1d(
                    &GetNumberOption(
                        isolate,
                        options,
                        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_fractionalSecondDigits_string_d6a1e(
                                factory as *mut FactoryBase<Factory>,
                            ),
                        ),
                        1,
                        3,
                        0,
                    ),
                    &raw mut fsd,
                ) {
                    return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
                }
                if fsd > 0 {
                    explicit_format_components = BitField_bool_10_1::update_u32_bool::<
                        { BitField_bool_10_1::base_kMask_687a2 },
                        { base_kShift_f0bc7 },
                    >(explicit_format_components as u32, true) as i32;
                }
                // Convert fractionalSecondDigits to skeleton.
                let mut i: i32 = 0;
                while i < fsd {
                    <basic_string<i8>>::op_add_assign(skeleton, b'S' as i8);
                    i = i.wrapping_add(1);
                }
            }
            // i. Let prop be the name given in the Property column of the row.
            // ii. Let value be ? GetOption(options, prop, "string", « the strings
            // given in the Values column of the row », undefined).
            //
            // We use the empty string as a sentinel for "undefined" since it won't
            // match anything in the map anyway.
            let mut found_value = basic_string_view::<i8, char_traits_i8>::new();
            if !Maybe_string_view::v8_To_T_const_14235(
                &GetStringOption_string_view(
                    isolate,
                    options,
                    DirectHandle::<String_>::internal_new_T_674_f08ef(GetPropertyString(factory, (*item).property)),
                    service,
                    (*item).allowed_values,
                    (*item).allowed_values,
                    optional_string_view::__Cr_new_T_389_124fd(basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    }),
                ),
                &raw mut found_value,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
            if !found_value.empty() {
                // Record which fields are not undefined into explicit_format_components.
                if (*item).property == date_time_property::kHour {
                    has_hour_option = true;
                }
                // iii. Set opt.[[<prop>]] to value.
                <basic_string<i8>>::op_add_assign_string_ref(
                    skeleton,
                    &raw const (*__map_const_iterator::<__tree_const_iterator_717c>::__Cr_op_arrow_const_d574b(
                        &map_const_string_const_string_less::find_string_view_ref_const_1404(
                            &raw const (*item).map,
                            &raw const found_value,
                        ),
                    ))
                    .second,
                );
                // e. If value is not undefined, then
                // i. Set hasExplicitFormatComponents to true.
                explicit_format_components |= 1i32.wrapping_shl((*item).bitShift as u32);
            }
        }
        // 29. Let matcher be ? GetOption(options, "formatMatcher", "string", «
        // "basic", "best fit" », "best fit").
        // We implement only best fit algorithm, but still need to check
        // if the formatMatcher values are in range.
        // c. Let matcher be ? GetOption(options, "formatMatcher", "string",
        //     «  "basic", "best fit" », "best fit").
        let maybe_format_matcher = GetStringOption_FormatMatcherOption(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_formatMatcher_string_1c51d(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"best fit".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"basic".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<u32, *const u32>::new_T_461::<2>(&__Cr_array_b7f31::<u32, 2> {
                __elems_: [kBestFit, kBasic],
            }),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(kBestFit),
        );
        if maybe_format_matcher.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        // TODO(ftang): uncomment the following line and handle format_matcher.
        // FormatMatcherOption format_matcher = maybe_format_matcher.FromJust();

        // 32. Let dateStyle be ? GetOption(options, "dateStyle", "string", «
        // "full", "long", "medium", "short" », undefined).
        let maybe_date_style = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_dateStyle_string_37316(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"full".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"long".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"medium".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"short".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<4>(&__Cr_array_b7f31::<i32, 4> {
                __elems_: [
                    js_date_time_format_date_time_style::kFull,
                    js_date_time_format_date_time_style::kLong,
                    js_date_time_format_date_time_style::kMedium,
                    js_date_time_format_date_time_style::kShort,
                ],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_date_time_format_date_time_style::kUndefined),
        );
        if maybe_date_style.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        // 33. Set dateTimeFormat.[[DateStyle]] to dateStyle.
        let date_style = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_date_style);
        // 34. Let timeStyle be ? GetOption(options, "timeStyle", "string", «
        // "full", "long", "medium", "short" »).
        let maybe_time_style = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_timeStyle_string_c998f(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"full".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"long".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"medium".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"short".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<4>(&__Cr_array_b7f31::<i32, 4> {
                __elems_: [
                    js_date_time_format_date_time_style::kFull,
                    js_date_time_format_date_time_style::kLong,
                    js_date_time_format_date_time_style::kMedium,
                    js_date_time_format_date_time_style::kShort,
                ],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_date_time_format_date_time_style::kUndefined),
        );
        if maybe_time_style.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        // 35. Set dateTimeFormat.[[TimeStyle]] to timeStyle.
        let time_style = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_time_style);
        // 36. If timeStyle is not undefined, then
        let mut dateTimeFormatHourCycle = js_date_time_format_hour_cycle::kUndefined;
        if time_style != js_date_time_format_date_time_style::kUndefined {
            // a. Set dateTimeFormat.[[HourCycle]] to hc.
            dateTimeFormatHourCycle = hc;
        }
        // 37. If dateStyle or timeStyle are not undefined, then
        if date_style != js_date_time_format_date_time_style::kUndefined
            || time_style != js_date_time_format_date_time_style::kUndefined
        {
            // a. If hasExplicitFormatComponents is true, then
            if explicit_format_components != 0 {
                // i. Throw a TypeError exception.
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, String_>(
                            Isolate::factory(isolate),
                            message_template::kInvalid,
                            Factory::NewStringFromStaticChars::<7>(
                                factory,
                                c"option".as_ptr() as *const [i8; 7],
                                allocation_type::kYoung,
                            ),
                            Factory::NewStringFromStaticChars::<7>(
                                factory,
                                c"option".as_ptr() as *const [i8; 7],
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
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
            // b. If required is ~date~ and timeStyle is not *undefined*, then
            if required == js_date_time_format_required_option::kDate
                && time_style != js_date_time_format_date_time_style::kUndefined
            {
                // i. Throw a *TypeError* exception.
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                            Isolate::factory(isolate),
                            message_template::kInvalid,
                            Factory::NewStringFromStaticChars::<7>(
                                factory,
                                c"option".as_ptr() as *const [i8; 7],
                                allocation_type::kYoung,
                            ),
                            FactoryBase::<Factory>::internal_timeStyle_string_c998f(
                                factory as *mut FactoryBase<Factory>,
                            ),
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
            // c. If required is ~time~ and dateStyle is not *undefined*, then
            if required == js_date_time_format_required_option::kTime
                && date_style != js_date_time_format_date_time_style::kUndefined
            {
                // i. Throw a *TypeError* exception.
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                            Isolate::factory(isolate),
                            message_template::kInvalid,
                            Factory::NewStringFromStaticChars::<7>(
                                factory,
                                c"option".as_ptr() as *const [i8; 7],
                                allocation_type::kYoung,
                            ),
                            FactoryBase::<Factory>::internal_dateStyle_string_37316(
                                factory as *mut FactoryBase<Factory>,
                            ),
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
            // b. Let pattern be DateTimeStylePattern(dateStyle, timeStyle,
            // dataLocaleData, hc).
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDateTimeFormatDateTimeStyle);
            unique_ptr_SimpleDateFormat::op_assign_unique_ptr_SimpleDateFormat_ref(
                &raw mut icu_date_format,
                &mut rt::scoped(DateTimeStylePattern(
                    date_style,
                    time_style,
                    icu_locale,
                    dateTimeFormatHourCycle,
                    generator.get(),
                ))
                .0,
            );
            if icu_date_format.get().is_null() {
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
        } else {
            // a. Let needDefaults be *true*.
            let mut needDefaults = true;
            // b. If required is ~date~ or ~any~, then
            if required == js_date_time_format_required_option::kDate
                || required == js_date_time_format_required_option::kAny
            {
                // 1. For each property name prop of << *"weekday"*, *"year"*, *"month"*,
                // *"day"* >>, do
                //    1. Let value be formatOptions.[[<prop>]].
                //    1. If value is not *undefined*, let needDefaults be *false*.

                needDefaults &= !BitField_bool_3_1::base_decode_u32_37bc9::<{ BitField_bool_3_1::base_kMask_5ca20 }>(
                    explicit_format_components as u32,
                );
                needDefaults &= !BitField_bool_1_1::base_decode_u32_37bc9::<{ BitField_bool_1_1::base_kMask_abb4b }>(
                    explicit_format_components as u32,
                );
                needDefaults &= !BitField_bool_2_1::base_decode_u32_37bc9::<{ BitField_bool_2_1::base_kMask_79836 }>(
                    explicit_format_components as u32,
                );
                needDefaults &= !BitField_bool_4_1::base_decode_u32_37bc9::<{ BitField_bool_4_1::base_kMask_3af7d }>(
                    explicit_format_components as u32,
                );
            }
            // c. If required is ~time~ or ~any~, then
            if required == js_date_time_format_required_option::kTime
                || required == js_date_time_format_required_option::kAny
            {
                // 1. For each property name prop of &laquo; *"dayPeriod"*, *"hour"*,
                // *"minute"*, *"second"*, *"fractionalSecondDigits"* &raquo;, do
                //    1. Let value be formatOptions.[[&lt;_prop_&gt;]].
                //    1. If value is not *undefined*, let _needDefaults_ be *false*.
                needDefaults &= !BitField_bool_5_1::base_decode_u32_37bc9::<{ BitField_bool_5_1::base_kMask_1b288 }>(
                    explicit_format_components as u32,
                );
                needDefaults &= !BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>(
                    explicit_format_components as u32,
                );
                needDefaults &= !BitField_bool_7_1::base_decode_u32_37bc9::<{ BitField_bool_7_1::base_kMask_b92b5 }>(
                    explicit_format_components as u32,
                );
                needDefaults &= !BitField_bool_8_1::base_decode_u32_37bc9::<{ BitField_bool_8_1::base_kMask_60a10 }>(
                    explicit_format_components as u32,
                );
                needDefaults &= !BitField_bool_10_1::base_decode_u32_37bc9::<{ BitField_bool_10_1::base_kMask_687a2 }>(
                    explicit_format_components as u32,
                );
            }
            // 1. If needDefaults is *true* and _defaults_ is either ~date~ or ~all~,
            // then
            if needDefaults
                && (js_date_time_format_defaults_option::kDate == defaults
                    || js_date_time_format_defaults_option::kAll == defaults)
            {
                // 1. For each property name prop of <<*"year"*, *"month"*, *"day"* >>, do
                // 1. Set formatOptions.[[<<prop>>]] to *"numeric"*.
                <basic_string<i8>>::op_add_assign_i8_ptr(skeleton, c"yMd".as_ptr());
            }
            // 1. If _needDefaults_ is *true* and defaults is either ~time~ or ~all~,
            // then
            if needDefaults
                && (js_date_time_format_defaults_option::kTime == defaults
                    || js_date_time_format_defaults_option::kAll == defaults)
            {
                // 1. For each property name prop of << *"hour"*, *"minute"*, *"second"*
                // >>, do
                // 1. Set _formatOptions_.[[<<prop>>]] to *"numeric"*.
                // See
                // https://unicode.org/reports/tr35/tr35.html#UnicodeHourCycleIdentifier
                match hc {
                    js_date_time_format_hour_cycle::kH12 => {
                        <basic_string<i8>>::op_add_assign_i8_ptr(skeleton, c"hms".as_ptr());
                    }
                    js_date_time_format_hour_cycle::kH23 | js_date_time_format_hour_cycle::kUndefined => {
                        <basic_string<i8>>::op_add_assign_i8_ptr(skeleton, c"Hms".as_ptr());
                    }
                    js_date_time_format_hour_cycle::kH11 => {
                        <basic_string<i8>>::op_add_assign_i8_ptr(skeleton, c"Kms".as_ptr());
                    }
                    js_date_time_format_hour_cycle::kH24 => {
                        <basic_string<i8>>::op_add_assign_i8_ptr(skeleton, c"kms".as_ptr());
                    }
                    _ => {}
                }
            }
            // e. If dateTimeFormat.[[Hour]] is not undefined, then
            if has_hour_option {
                // v. Set dateTimeFormat.[[HourCycle]] to hc.
                dateTimeFormatHourCycle = hc;
            } else {
                // f. Else,
                // Set dateTimeFormat.[[HourCycle]] to undefined.
                dateTimeFormatHourCycle = js_date_time_format_hour_cycle::kUndefined;
            }
            rt::local!(skeleton_ustr, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(skeleton_ustr, <basic_string<i8>>::__Cr_c_str_const_e0295(skeleton));
            let _skeleton_ustr = rt::guard(skeleton_ustr);
            unique_ptr_SimpleDateFormat::op_assign_unique_ptr_SimpleDateFormat_ref(
                &raw mut icu_date_format,
                &mut rt::scoped(CreateICUDateFormatFromCache(
                    icu_locale,
                    skeleton_ustr,
                    generator.get(),
                    dateTimeFormatHourCycle,
                ))
                .0,
            );
            if icu_date_format.get().is_null() {
                // Remove extensions and try again.
                {
                    rt::temp!(t_10, Locale);
                    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                        t_10.p(),
                        getBaseName(icu_locale),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                    );
                    icu_78_op_assign_Locale_ref_b9a73(icu_locale, t_10.live());
                }
                unique_ptr_SimpleDateFormat::op_assign_unique_ptr_SimpleDateFormat_ref(
                    &raw mut icu_date_format,
                    &mut rt::scoped(CreateICUDateFormatFromCache(
                        icu_locale,
                        skeleton_ustr,
                        generator.get(),
                        dateTimeFormatHourCycle,
                    ))
                    .0,
                );
                if icu_date_format.get().is_null() {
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
        }
        // The creation of Calendar depends on timeZone so we have to put 13 after 17.
        // Also icu_date_format is not created until here.
        // 13. Set dateTimeFormat.[[Calendar]] to r.[[ca]].
        let this_11 = icu_date_format.op_arrow();
        ((**(this_11 as *const *const SimpleDateFormat_vtable)).adoptCalendar)(
            this_11,
            unique_ptr_Calendar::release(&raw mut calendar),
        );
        // 12.1.1 InitializeDateTimeFormat ( dateTimeFormat, locales, options )
        //
        // Steps 8-9 set opt.[[hc]] to value *other than undefined*
        // if "hour12" is set or "hourCycle" is set in the option.
        //
        // 9.2.6 ResolveLocale (... )
        // Step 8.h / 8.i and 8.k
        //
        // An hour12 option always overrides an hourCycle option.
        // Additionally hour12 and hourCycle both clear out any existing Unicode
        // extension key in the input locale.
        //
        // See details in https://github.com/tc39/test262/pull/2035
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_get_hour12)
            || Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_hour_cycle)
                != js_date_time_format_hour_cycle::kUndefined
        {
            let hc_extension_it =
                map_string_string::find_i8_array_ref::<3>(&raw mut (*r).extensions, c"hc".as_ptr() as *const [i8; 3]);
            if __Cr_op_ne_T_T_c0603::<
                basic_string<i8>,
                basic_string<i8>,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(
                hc_extension_it,
                map_string_string::end::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(&raw mut (*r).extensions),
            ) {
                if {
                    rt::temp!(t_12, basic_string<i8>);
                    dateTimeFormatHourCycle
                        != ToHourCycle({
                            <basic_string<i8>>::ctor_0(
                                t_12.p(),
                                <basic_string<i8>>::__Cr_c_str_const_e0295(
                                    &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_arrow_const_f7497(
                                        &raw const hc_extension_it,
                                    ))
                                    .second,
                                ),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_12.live()
                        })
                } {
                    // Remove -hc- if it does not agree with what we used.
                    status = U_ZERO_ERROR;
                    setUnicodeKeywordValue(
                        resolved_locale,
                        {
                            rt::local!(v_13, StringPiece);
                            icu_78_ctor_i8_ptr_0e3bd(v_13, c"hc".as_ptr());
                            *v_13
                        },
                        StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                        &raw mut status,
                    );
                }
            }
        }
        rt::local!(maybe_locale_str, Maybe<basic_string<i8>>);
        Intl::ToLanguageTag(maybe_locale_str, resolved_locale);
        let _maybe_locale_str = rt::guard(maybe_locale_str);
        if Maybe::<basic_string<i8>>::v8_IsEmpty_const_0dcf9(maybe_locale_str) {
            return MaybeDirectHandle::<Self>::new();
        }
        let locale_str: DirectHandle<String_> = {
            rt::temp!(t_14, basic_string<i8>);
            DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        Maybe::<basic_string<i8>>::v8_FromJust_const_731d2(t_14.p(), maybe_locale_str);
                        t_14.live()
                    }),
                    allocation_type::kYoung,
                ),
            )
        };
        let managed_locale = Managed::<Locale>::From(
            isolate,
            0,
            <shared_ptr<Locale>>::new_Locale_0(icu_78_clone_const_19204(icu_locale)),
            allocation_type::kYoung,
        );
        let managed_format = Managed::<SimpleDateFormat>::From_shared_ptr_SimpleDateFormat(
            isolate,
            0,
            <shared_ptr<SimpleDateFormat>>::new_SimpleDateFormat_9da7(&raw mut icu_date_format),
            allocation_type::kYoung,
        );
        let managed_interval_format = Managed::<DateIntervalFormat>::From_shared_ptr_DateIntervalFormat(
            isolate,
            0,
            <shared_ptr<DateIntervalFormat>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>()),
            allocation_type::kYoung,
        );
        // Now all properties are ready, so we can allocate the result object.
        let date_time_format =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_flags(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            JSDateTimeFormat_Flags::new(0),
        );
        if date_style != js_date_time_format_date_time_style::kUndefined {
            Self::set_date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(), date_style);
        }
        if time_style != js_date_time_format_date_time_style::kUndefined {
            Self::set_time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(), time_style);
        }
        Self::set_hour_cycle(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            dateTimeFormatHourCycle,
        );
        Self::set_has_to_locale_string_time_zone(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            !toLocaleStringTimeZone.IsEmpty(),
        );
        Self::set_explicit_components_in_options(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            explicit_format_components,
        );
        Self::set_locale(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            locale_str.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_locale(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_locale.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_format.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_date_interval_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_interval_format.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::<Self>::new_T_259::<Self>(date_time_format)
    }
}

pub static JSDateTimeFormat_CreateDateTimeFormat_generator_cache: rt::Global<LazyInstanceImpl_3948> =
    rt::Global::zeroed();

/// The list comes from third_party/icu/source/i18n/unicode/udat.h.
/// They're mapped to DateTimeFormat components listed at
/// https://tc39.es/ecma402/#sec-datetimeformat-abstracts .
pub unsafe fn IcuDateFieldIdToDateType(field_id: i32, isolate: *mut Isolate) -> DirectHandle<String_> {
    match field_id as UDateFormatField {
        4294967295 => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_literal_string_b2953(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        UDAT_YEAR_FIELD | UDAT_EXTENDED_YEAR_FIELD | UDAT_YEAR_WOY_FIELD => {
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_year_string_1c3df(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        }
        UDAT_YEAR_NAME_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_yearName_string_a20f8(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        UDAT_MONTH_FIELD | UDAT_STANDALONE_MONTH_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<
            InternalizedString,
        >(
            FactoryBase::<Factory>::internal_month_string_0cbf7(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_DATE_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_day_string_54940(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_HOUR_OF_DAY1_FIELD | UDAT_HOUR_OF_DAY0_FIELD | UDAT_HOUR1_FIELD | UDAT_HOUR0_FIELD => {
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_hour_string_6be09(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        }
        UDAT_MINUTE_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_minute_string_4bf42(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_SECOND_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_second_string_a125c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_DAY_OF_WEEK_FIELD | UDAT_DOW_LOCAL_FIELD | UDAT_STANDALONE_DAY_FIELD => {
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_weekday_string_6de1e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        }
        UDAT_AM_PM_FIELD | UDAT_AM_PM_MIDNIGHT_NOON_FIELD | UDAT_FLEXIBLE_DAY_PERIOD_FIELD => {
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_dayPeriod_string_074bf(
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
        | UDAT_TIMEZONE_ISO_LOCAL_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_timeZoneName_string_dd3a8(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        UDAT_ERA_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_era_string_cc8dc(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        UDAT_FRACTIONAL_SECOND_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_fractionalSecond_string_e347c(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        UDAT_RELATED_YEAR_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_relatedYear_string_804db(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        _ => {
            // Other UDAT_*_FIELD's cannot show up because there is no way to specify
            // them via options of Intl.DateTimeFormat.
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }
}

pub unsafe fn FormatMillisecondsByKindToArray(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    value: DirectHandle<Object>,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    rt::local!(fp_iter, FieldPositionIterator);
    icu_78_ctor_c9646(fp_iter);
    let _fp_iter = rt::guard(fp_iter);
    let mut status = U_ZERO_ERROR;
    let mut icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    rt::local!(formatted, __Cr_optional_695cf<UnicodeString, __optional_move_base_UnicodeString_0>);
    CallICUFormat(
        formatted,
        Managed_Ptr::<SimpleDateFormat>::op_deref(&raw mut icu_date_format),
        JSDateTimeFormat::explicit_components_in_options(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
        kind,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
        is_plain,
        x,
        fp_iter,
        &raw mut status,
    );
    let _formatted = rt::guard(formatted);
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
    if !__optional_storage_base_UnicodeString::__Cr_has_value_const_c7ad7(
        formatted as *const __optional_storage_base_UnicodeString,
    ) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate),
                    message_template::kInvalidArgumentForTemporal,
                    value,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    {
        rt::temp!(t_1, FieldPositionIterator);
        FieldPositionIteratorToArray(
            isolate,
            __Cr_optional_695cf::<UnicodeString, __optional_move_base_UnicodeString_0>::__Cr_value_cbd4b(formatted),
            {
                ctor_FieldPositionIterator_ref(t_1.p(), fp_iter);
                t_1.live()
            },
            output_source,
        )
    }
}

pub unsafe fn FormatMillisecondsByKindToArrayOutputSource(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    value: DirectHandle<Object>,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
) -> MaybeDirectHandle<JSArray> {
    FormatMillisecondsByKindToArray(isolate, date_time_format, value, kind, is_plain, x, true)
}

pub unsafe fn FormatToPartsWithTemporalSupport(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    x: DirectHandle<Object>,
    output_source: bool,
    method_name: *const i8,
) -> MaybeDirectHandle<JSArray> {
    // 1. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::v8_To_T_const_14235(
        &HandleDateTimeValue(isolate, date_time_format, x, method_name),
        &raw mut x_record,
    ) {
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    FormatMillisecondsByKindToArray(
        isolate,
        date_time_format,
        x,
        x_record.kind,
        x_record.is_plain,
        x_record.epoch_milliseconds,
        output_source,
    )
}

pub unsafe fn FormatMillisecondsToArray(
    isolate: *mut Isolate,
    format: *const SimpleDateFormat,
    value: f64,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    rt::local!(formatted, UnicodeString);
    UnicodeString::ctor(formatted);
    let _formatted = rt::guard(formatted);
    rt::local!(fp_iter, FieldPositionIterator);
    icu_78_ctor_c9646(fp_iter);
    let _fp_iter = rt::guard(fp_iter);
    let mut status = U_ZERO_ERROR;
    format_FieldPositionIterator_ptr(format as *const DateFormat, value, formatted, fp_iter, &raw mut status);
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
    {
        rt::temp!(t_1, FieldPositionIterator);
        ctor_FieldPositionIterator_ref(t_1.p(), fp_iter);
        FieldPositionIteratorToArray(isolate, formatted, t_1.live(), output_source)
    }
}

pub unsafe fn FormatMillisecondsToArrayOutputSource(
    isolate: *mut Isolate,
    format: *const SimpleDateFormat,
    value: f64,
) -> MaybeDirectHandle<JSArray> {
    FormatMillisecondsToArray(isolate, format, value, true)
}

impl JSDateTimeFormat {
    /// https://tc39.es/ecma402/#sec-Intl.DateTimeFormat.prototype.formatToParts
    pub unsafe fn FormatToParts(
        isolate: *mut Isolate,
        date_time_format: DirectHandle<Self>,
        mut x: DirectHandle<Object>,
        output_source: bool,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSArray> {
        let factory = Isolate::factory(isolate);
        if (*v8_flags.p()).harmony_temporal.to_bool() {
            return FormatToPartsWithTemporalSupport(isolate, date_time_format, x, output_source, method_name);
        }
        if IsUndefined(x.internal_op_deref_const_1a7e3()) {
            x = DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumberFromInt64_0(
                    factory as *mut FactoryBase<Factory>,
                    JSDate::CurrentTimeValue(isolate),
                ),
            );
        } else if !Object::ToNumber_Object_DirectHandle(isolate, x).internal_To_T_const_289_76f8d::<Object>(&raw mut x)
        {
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
        let mut date_value = Object::NumberValue_Tagged_Object(x.internal_op_deref_const_1a7e3());
        if !DateCache::TryTimeClip(&raw mut date_value) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidTimeValue)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
        FormatMillisecondsToArray(
            isolate,
            Managed_Ptr::<SimpleDateFormat>::op_deref(
                &mut rt::scoped(Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
                    Self::icu_simple_date_format(
                        date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow(),
                ))
                .0,
            ),
            date_value,
            output_source,
        )
    }
}

pub unsafe fn FieldPositionIteratorToArray(
    isolate: *mut Isolate,
    formatted: *const UnicodeString,
    fp_iter: *mut FieldPositionIterator,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let mut fp = FieldPosition::new();
    let _fp = rt::guard(&raw mut fp);
    let result = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray(
        factory,
        0,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    let length = UnicodeString::length(formatted);
    if length == 0 {
        return MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(result);
    }
    let mut index: i32 = 0;
    let mut previous_end_pos: i32 = 0;
    let mut substring = DirectHandle::<String_>::new();
    while next_FieldPosition_ref(fp_iter, &raw mut fp) != 0 {
        let begin_pos = FieldPosition::getBeginIndex(&raw const fp);
        let end_pos = FieldPosition::getEndIndex(&raw const fp);
        if previous_end_pos < begin_pos {
            if !Intl::ToString_i32(isolate, formatted, previous_end_pos, begin_pos)
                .internal_To_T_const_289_0bbc7(&raw mut substring)
            {
                return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
            }
            if output_source {
                Intl::AddElement_DirectHandle_String_(
                    isolate,
                    result,
                    index as u32,
                    IcuDateFieldIdToDateType(-1, isolate),
                    substring,
                    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_source_string_897fb(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_shared_string_aab38(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                );
            } else {
                Intl::AddElement(isolate, result, index as u32, IcuDateFieldIdToDateType(-1, isolate), substring);
            }
            index = index.wrapping_add(1);
        }
        if !Intl::ToString_i32(isolate, formatted, begin_pos, end_pos).internal_To_T_const_289_0bbc7(&raw mut substring)
        {
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
        if output_source {
            Intl::AddElement_DirectHandle_String_(
                isolate,
                result,
                index as u32,
                IcuDateFieldIdToDateType(FieldPosition::getField(&raw const fp), isolate),
                substring,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_source_string_897fb(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_shared_string_aab38(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            );
        } else {
            Intl::AddElement(
                isolate,
                result,
                index as u32,
                IcuDateFieldIdToDateType(FieldPosition::getField(&raw const fp), isolate),
                substring,
            );
        }
        previous_end_pos = end_pos;
        index = index.wrapping_add(1);
    }
    if previous_end_pos < length {
        if !Intl::ToString_i32(isolate, formatted, previous_end_pos, length)
            .internal_To_T_const_289_0bbc7(&raw mut substring)
        {
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
        if output_source {
            Intl::AddElement_DirectHandle_String_(
                isolate,
                result,
                index as u32,
                IcuDateFieldIdToDateType(-1, isolate),
                substring,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_source_string_897fb(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_shared_string_aab38(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            );
        } else {
            Intl::AddElement(isolate, result, index as u32, IcuDateFieldIdToDateType(-1, isolate), substring);
        }
    }
    JSObject::ValidateElements(
        isolate,
        <internal_Tagged_c3d49<JSObject>>::internal_new_T_768_2b277::<JSArray>(result.internal_op_deref_const_6bcd5()),
    );
    MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(result)
}

impl JSDateTimeFormat {
    pub unsafe fn GetAvailableLocales() -> *const set_string { Intl::GetAvailableLocalesForDateFormat() }

    pub unsafe fn HourCycleAsString(this: *const Self, isolate: *mut Isolate) -> Handle<String_> {
        match Self::hour_cycle(this) {
            js_date_time_format_hour_cycle::kUndefined => Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_undefined_string_21d3e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            js_date_time_format_hour_cycle::kH11 => {
                Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_h11_string_46b94(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            }
            js_date_time_format_hour_cycle::kH12 => {
                Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_h12_string_f20c4(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            }
            js_date_time_format_hour_cycle::kH23 => {
                Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_h23_string_1f92c(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            }
            js_date_time_format_hour_cycle::kH24 => {
                Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_h24_string_78921(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

pub unsafe fn AddPartForFormatRange(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    string: *const UnicodeString,
    index: i32,
    field: i32,
    start: i32,
    end: i32,
    tracker: *const Intl_FormatRangeSourceTracker,
) -> Maybe<bool> {
    let mut substring = DirectHandle::<String_>::new();
    if !Intl::ToString_i32(isolate, string, start, end).internal_To_T_const_289_0bbc7(&raw mut substring) {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    Intl::AddElement_DirectHandle_String_(
        isolate,
        array,
        index as u32,
        IcuDateFieldIdToDateType(field, isolate),
        substring,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_source_string_897fb(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        Intl::SourceString(isolate, Intl_FormatRangeSourceTracker::GetSource(tracker, start, end)),
    );
    v8_Just_T_148_b0ff5::<bool>(true)
}

/// If this function return a value, it could be a throw of TypeError, or normal
/// formatted string. If it return a nullopt the caller should call the fallback
/// function.
pub unsafe fn FormattedToString(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
) -> __Cr_optional_15d95<MaybeDirectHandle<String_>> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((**(formatted as *const *const FormattedValue_vtable)).toString)(result, formatted, &raw mut status);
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
        return __Cr_optional_15d95::<MaybeDirectHandle<String_>>::new_NullMaybeType_ref(kNullMaybe);
    }
    rt::local!(cfpos, ConstrainedFieldPosition);
    icu_78_ctor_c9fb0(cfpos);
    let _cfpos = rt::guard(cfpos);
    while ((**(formatted as *const *const FormattedValue_vtable)).nextPosition)(formatted, cfpos, &raw mut status) != 0
    {
        if ConstrainedFieldPosition::getCategory(cfpos) == UFIELD_CATEGORY_DATE_INTERVAL_SPAN as i32 {
            return {
                rt::temp!(t_1, UnicodeString);
                ReplaceUnicodeSpaces(t_1.p(), result);
                __Cr_optional_15d95::<MaybeDirectHandle<String_>>::new_MaybeHandle_String__0(Intl::ToString(
                    isolate,
                    t_1.live(),
                ))
            };
        }
    }
    __Cr_optional_15d95::<MaybeDirectHandle<String_>>::__Cr_new_nullopt_t_7c9c5(nullopt)
}

/// A helper function to convert the FormattedDateInterval to a
/// MaybeHandle<JSArray> for the implementation of formatRangeToParts.
/// If this function return a value, it could be a throw of TypeError, or normal
/// formatted parts in JSArray. If it return a nullopt the caller should call
/// the fallback function.
pub unsafe fn FormattedDateIntervalToJSArray(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
) -> __Cr_optional_15d95<MaybeDirectHandle<JSArray>> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((**(formatted as *const *const FormattedValue_vtable)).toString)(result, formatted, &raw mut status);
    let _result = rt::guard(result);
    {
        rt::temp!(t_1, UnicodeString);
        ReplaceUnicodeSpaces(t_1.p(), result);
        icu_78_op_assign_UnicodeString_ref_c40d1(result, t_1.live());
    }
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
    let mut index: i32 = 0;
    let mut previous_end_pos: i32 = 0;
    rt::local!(tracker, Intl_FormatRangeSourceTracker);
    Intl_FormatRangeSourceTracker::ctor(tracker);
    let mut output_range = false;
    while ((**(formatted as *const *const FormattedValue_vtable)).nextPosition)(formatted, cfpos, &raw mut status) != 0
    {
        let category = ConstrainedFieldPosition::getCategory(cfpos);
        let field = ConstrainedFieldPosition::getField(cfpos);
        let start = ConstrainedFieldPosition::getStart(cfpos);
        let limit = ConstrainedFieldPosition::getLimit(cfpos);
        if category == UFIELD_CATEGORY_DATE_INTERVAL_SPAN as i32 {
            output_range = true;
            Intl_FormatRangeSourceTracker::Add(tracker, field, start, limit);
        } else {
            if start > previous_end_pos {
                // Add "literal" from the previous end position to the start if
                // necessary.
                let maybe_added =
                    AddPartForFormatRange(isolate, array, result, index, -1, previous_end_pos, start, tracker);
                if maybe_added.v8_IsEmpty_const_ccf13() {
                    return __Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::new_Handle_JSArray_0(
                        Handle::<JSArray>::new(),
                    );
                }
                previous_end_pos = start;
                index = index.wrapping_add(1);
            }
            let maybe_added = AddPartForFormatRange(isolate, array, result, index, field, start, limit, tracker);
            if maybe_added.v8_IsEmpty_const_ccf13() {
                return __Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::new_Handle_JSArray_0(
                    Handle::<JSArray>::new(),
                );
            }
            previous_end_pos = limit;
            index = index.wrapping_add(1);
        }
    }
    let end = UnicodeString::length(result);
    // Add "literal" in the end if necessary.
    if end > previous_end_pos {
        let maybe_added = AddPartForFormatRange(isolate, array, result, index, -1, previous_end_pos, end, tracker);
        if maybe_added.v8_IsEmpty_const_ccf13() {
            return __Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::new_Handle_JSArray_0(Handle::<JSArray>::new());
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
        return __Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::new_NullMaybeType_ref(kNullMaybe);
    }
    JSObject::ValidateElements(
        isolate,
        <internal_Tagged_c3d49<JSObject>>::internal_new_T_768_2b277::<JSArray>(array.internal_op_deref_const_6bcd5()),
    );
    if output_range {
        return __Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::new_DirectHandle_JSArray_0(array);
    }
    __Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::__Cr_new_nullopt_t_7c9c5(nullopt)
}

/// https://tc39.es/ecma262/#sec-partitiondatetimerangepattern
pub unsafe fn PartitionDateTimeRangePattern_JSArray_f8da(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x: f64,
    mut y: f64,
    method_name: *const i8,
) -> __Cr_optional_15d95<MaybeDirectHandle<JSArray>> {
    // 1. Let x be TimeClip(x).
    // 2. If x is NaN, throw a RangeError exception.
    if !DateCache::TryTimeClip(&raw mut x) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidTimeValue)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return __Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::new_NullMaybeType_ref(kNullMaybe);
    }
    // 3. Let y be TimeClip(y).
    // 4. If y is NaN, throw a RangeError exception.
    if !DateCache::TryTimeClip(&raw mut y) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidTimeValue)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return __Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::new_NullMaybeType_ref(kNullMaybe);
    }
    let mut format = LazyCreateDateIntervalFormat(
        isolate,
        date_time_format,
        pattern_kind::kDate,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
    );
    let _format = rt::guard(&raw mut format);
    if format.get().is_null() {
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
        return __Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::new_NullMaybeType_ref(kNullMaybe);
    }
    let mut date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _date_format = rt::guard(&raw mut date_format);
    let this_1 = Managed_Ptr::<SimpleDateFormat>::op_arrow(&raw mut date_format) as *const DateFormat;
    let calendar: *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar =
        ((**(this_1 as *const *const DateFormat_vtable)).getCalendar)(this_1);
    // is_plain is false since this is a non-Temporal codepath
    CallICUFormatRange_JSArray_5fbf(isolate, date_time_format, format.get(), calendar, /* is_plain */ false, x, y)
}

pub unsafe fn PartitionDateTimeRangePattern_String__FormattedToString(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x: f64,
    mut y: f64,
    method_name: *const i8,
) -> __Cr_optional_15d95<MaybeDirectHandle<String_>> {
    // 1. Let x be TimeClip(x).
    // 2. If x is NaN, throw a RangeError exception.
    if !DateCache::TryTimeClip(&raw mut x) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidTimeValue)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return __Cr_optional_15d95::<MaybeDirectHandle<String_>>::new_NullMaybeType_ref(kNullMaybe);
    }
    // 3. Let y be TimeClip(y).
    // 4. If y is NaN, throw a RangeError exception.
    if !DateCache::TryTimeClip(&raw mut y) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidTimeValue)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return __Cr_optional_15d95::<MaybeDirectHandle<String_>>::new_NullMaybeType_ref(kNullMaybe);
    }
    let mut format = LazyCreateDateIntervalFormat(
        isolate,
        date_time_format,
        pattern_kind::kDate,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
    );
    let _format = rt::guard(&raw mut format);
    if format.get().is_null() {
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
        return __Cr_optional_15d95::<MaybeDirectHandle<String_>>::new_NullMaybeType_ref(kNullMaybe);
    }
    let mut date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _date_format = rt::guard(&raw mut date_format);
    let this_1 = Managed_Ptr::<SimpleDateFormat>::op_arrow(&raw mut date_format) as *const DateFormat;
    let calendar: *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar =
        ((**(this_1 as *const *const DateFormat_vtable)).getCalendar)(this_1);
    // is_plain is false since this is a non-Temporal codepath
    CallICUFormatRange_String__FormattedToString(
        isolate,
        date_time_format,
        format.get(),
        calendar,
        /* is_plain */ false,
        x,
        y,
    )
}

/// The shared code between formatRange and formatRangeToParts
pub unsafe fn CallICUFormatRange_JSArray_5fbf(
    isolate: *mut Isolate,
    date_time_Format: DirectHandle<JSDateTimeFormat>,
    format: *const DateIntervalFormat,
    calendar: *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar,
    is_plain: bool,
    x: f64,
    y: f64,
) -> __Cr_optional_15d95<MaybeDirectHandle<JSArray>> {
    let mut status = U_ZERO_ERROR;
    let mut c1 = unique_ptr_Calendar::new_165(((**(calendar as *const *const Calendar_vtable)).clone)(calendar));
    let _c1 = rt::guard(&raw mut c1);
    let mut c2 = unique_ptr_Calendar::new_165(((**(calendar as *const *const Calendar_vtable)).clone)(calendar));
    let _c2 = rt::guard(&raw mut c2);
    crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar::setTime(c1.op_arrow(), x, &raw mut status);
    crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar::setTime(c2.op_arrow(), y, &raw mut status);
    if is_plain {
        // 12. If isPlain is true, let timeZone be "+00:00"; else let timeZone be
        // dateTimeFormat.[[TimeZone]].

        setTimeZone(c1.op_arrow(), getGMT());
        setTimeZone(c2.op_arrow(), getGMT());
    }
    // We need to format by Calendar because we need the Gregorian change
    // adjustment already in the SimpleDateFormat to set the correct value of date
    // older than Oct 15, 1582.
    rt::local!(formatted, FormattedDateInterval);
    formatToValue(formatted, format, c1.op_deref(), c2.op_deref(), &raw mut status);
    let _formatted = rt::guard(formatted);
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
        return __Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::new_NullMaybeType_ref(kNullMaybe);
    }
    FormattedDateIntervalToJSArray(isolate, formatted as *const FormattedValue)
}

pub unsafe fn CallICUFormatRange_String__FormattedToString(
    isolate: *mut Isolate,
    date_time_Format: DirectHandle<JSDateTimeFormat>,
    format: *const DateIntervalFormat,
    calendar: *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar,
    is_plain: bool,
    x: f64,
    y: f64,
) -> __Cr_optional_15d95<MaybeDirectHandle<String_>> {
    let mut status = U_ZERO_ERROR;
    let mut c1 = unique_ptr_Calendar::new_165(((**(calendar as *const *const Calendar_vtable)).clone)(calendar));
    let _c1 = rt::guard(&raw mut c1);
    let mut c2 = unique_ptr_Calendar::new_165(((**(calendar as *const *const Calendar_vtable)).clone)(calendar));
    let _c2 = rt::guard(&raw mut c2);
    crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar::setTime(c1.op_arrow(), x, &raw mut status);
    crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar::setTime(c2.op_arrow(), y, &raw mut status);
    if is_plain {
        // 12. If isPlain is true, let timeZone be "+00:00"; else let timeZone be
        // dateTimeFormat.[[TimeZone]].

        setTimeZone(c1.op_arrow(), getGMT());
        setTimeZone(c2.op_arrow(), getGMT());
    }
    // We need to format by Calendar because we need the Gregorian change
    // adjustment already in the SimpleDateFormat to set the correct value of date
    // older than Oct 15, 1582.
    rt::local!(formatted, FormattedDateInterval);
    formatToValue(formatted, format, c1.op_deref(), c2.op_deref(), &raw mut status);
    let _formatted = rt::guard(formatted);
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
        return __Cr_optional_15d95::<MaybeDirectHandle<String_>>::new_NullMaybeType_ref(kNullMaybe);
    }
    FormattedToString(isolate, formatted as *const FormattedValue)
}

pub unsafe fn FormatRangeCommonWithTemporalSupport_JSArray_be47(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object>,
    mut y_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSArray> {
    let x_is_temporal = IsTemporalObject(x_obj);
    let y_is_temporal = IsTemporalObject(y_obj);
    // These steps come from formatRange/formatRangeToParts

    // 4. Let x be ?ToDateTimeFormattable(startDate).
    if !x_is_temporal {
        if !Object::ToNumber_Object_DirectHandle(isolate, x_obj).internal_To_T_const_289_76f8d::<Object>(&raw mut x_obj)
        {
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
    }
    // 4. Let y be ?ToDateTimeFormattable(startDate).
    if !y_is_temporal {
        if !Object::ToNumber_Object_DirectHandle(isolate, y_obj).internal_To_T_const_289_76f8d::<Object>(&raw mut y_obj)
        {
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
    }
    // 5. If either of ! IsTemporalObject(x) or ! IsTemporalObject(y) is true,
    // then
    if x_is_temporal || y_is_temporal {
        // a. If ! SameTemporalType(x, y) is false, throw a TypeError exception.
        if !SameTemporalType(x_obj, y_obj) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                        Isolate::factory(isolate),
                        message_template::kInvalidArgumentForTemporal,
                        y_obj,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
    }
    // 6. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::v8_To_T_const_14235(
        &HandleDateTimeValue(isolate, date_time_format, x_obj, method_name),
        &raw mut x_record,
    ) {
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    // 7. Let y be ? HandleDateTimeValue(dateTimeFormat, y).
    let mut y_record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::v8_To_T_const_14235(
        &HandleDateTimeValue(isolate, date_time_format, y_obj, method_name),
        &raw mut y_record,
    ) {
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    let mut format = LazyCreateDateIntervalFormat(
        isolate,
        date_time_format,
        x_record.kind,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
    );
    let _format = rt::guard(&raw mut format);
    if format.get().is_null() {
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
    let mut icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // 17. Assert: xFormatRecord.[[IsPlain]] = yFormatRecord.[[IsPlain]].
    let mut result = CallICUFormatRange_JSArray_5fbf(
        isolate,
        date_time_format,
        format.get(),
        {
            let this_1 = Managed_Ptr::<SimpleDateFormat>::op_arrow(&raw mut icu_date_format) as *const DateFormat;
            ((**(this_1 as *const *const DateFormat_vtable)).getCalendar)(this_1)
        },
        x_record.is_plain,
        x_record.epoch_milliseconds,
        y_record.epoch_milliseconds,
    );
    if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::__Cr_op_deref_67575(&raw mut result);
    }
    FormatMillisecondsByKindToArrayOutputSource(
        isolate,
        date_time_format,
        x_obj,
        x_record.kind,
        x_record.is_plain,
        x_record.epoch_milliseconds,
    )
}

pub unsafe fn FormatRangeCommonWithTemporalSupport_String__0754(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object>,
    mut y_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<String_> {
    let x_is_temporal = IsTemporalObject(x_obj);
    let y_is_temporal = IsTemporalObject(y_obj);
    // These steps come from formatRange/formatRangeToParts

    // 4. Let x be ?ToDateTimeFormattable(startDate).
    if !x_is_temporal {
        if !Object::ToNumber_Object_DirectHandle(isolate, x_obj).internal_To_T_const_289_76f8d::<Object>(&raw mut x_obj)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
    }
    // 4. Let y be ?ToDateTimeFormattable(startDate).
    if !y_is_temporal {
        if !Object::ToNumber_Object_DirectHandle(isolate, y_obj).internal_To_T_const_289_76f8d::<Object>(&raw mut y_obj)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
    }
    // 5. If either of ! IsTemporalObject(x) or ! IsTemporalObject(y) is true,
    // then
    if x_is_temporal || y_is_temporal {
        // a. If ! SameTemporalType(x, y) is false, throw a TypeError exception.
        if !SameTemporalType(x_obj, y_obj) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                        Isolate::factory(isolate),
                        message_template::kInvalidArgumentForTemporal,
                        y_obj,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
    }
    // 6. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::v8_To_T_const_14235(
        &HandleDateTimeValue(isolate, date_time_format, x_obj, method_name),
        &raw mut x_record,
    ) {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    // 7. Let y be ? HandleDateTimeValue(dateTimeFormat, y).
    let mut y_record = rt::room!(DateTimeValueRecord);
    if !Maybe::<DateTimeValueRecord>::v8_To_T_const_14235(
        &HandleDateTimeValue(isolate, date_time_format, y_obj, method_name),
        &raw mut y_record,
    ) {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let mut format = LazyCreateDateIntervalFormat(
        isolate,
        date_time_format,
        x_record.kind,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
    );
    let _format = rt::guard(&raw mut format);
    if format.get().is_null() {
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
    let mut icu_date_format = Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
        JSDateTimeFormat::icu_simple_date_format(
            date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        .op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // 17. Assert: xFormatRecord.[[IsPlain]] = yFormatRecord.[[IsPlain]].
    let mut result = CallICUFormatRange_String__FormattedToString(
        isolate,
        date_time_format,
        format.get(),
        {
            let this_1 = Managed_Ptr::<SimpleDateFormat>::op_arrow(&raw mut icu_date_format) as *const DateFormat;
            ((**(this_1 as *const *const DateFormat_vtable)).getCalendar)(this_1)
        },
        x_record.is_plain,
        x_record.epoch_milliseconds,
        y_record.epoch_milliseconds,
    );
    if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<MaybeDirectHandle<String_>>::__Cr_op_deref_67575(&raw mut result);
    }
    FormatMillisecondsByKindToString(
        isolate,
        date_time_format,
        x_obj,
        x_record.kind,
        x_record.is_plain,
        x_record.epoch_milliseconds,
    )
}

pub unsafe fn FormatRangeCommon_JSArray_16c8(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object>,
    mut y_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSArray> {
    // 4. Let x be ? ToNumber(startDate).
    if !Object::ToNumber_Object_DirectHandle(isolate, x_obj).internal_To_T_const_289_76f8d::<Object>(&raw mut x_obj) {
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    let x = Object::NumberValue_Tagged_Object(x_obj.internal_op_deref_const_1a7e3());
    // 5. Let y be ? ToNumber(endDate).
    if !Object::ToNumber_Object_DirectHandle(isolate, y_obj).internal_To_T_const_289_76f8d::<Object>(&raw mut y_obj) {
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    let y = Object::NumberValue_Tagged_Object(y_obj.internal_op_deref_const_1a7e3());
    let mut result = PartitionDateTimeRangePattern_JSArray_f8da(isolate, date_time_format, x, y, method_name);
    if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<MaybeDirectHandle<JSArray>>::__Cr_op_deref_67575(&raw mut result);
    }
    FormatMillisecondsToArrayOutputSource(
        isolate,
        Managed_Ptr::<SimpleDateFormat>::op_deref(
            &mut rt::scoped(Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
                JSDateTimeFormat::icu_simple_date_format(
                    date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .op_arrow(),
            ))
            .0,
        ),
        x,
    )
}

pub unsafe fn FormatRangeCommon_String__e8a5(
    isolate: *mut Isolate,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object>,
    mut y_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<String_> {
    // 4. Let x be ? ToNumber(startDate).
    if !Object::ToNumber_Object_DirectHandle(isolate, x_obj).internal_To_T_const_289_76f8d::<Object>(&raw mut x_obj) {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let x = Object::NumberValue_Tagged_Object(x_obj.internal_op_deref_const_1a7e3());
    // 5. Let y be ? ToNumber(endDate).
    if !Object::ToNumber_Object_DirectHandle(isolate, y_obj).internal_To_T_const_289_76f8d::<Object>(&raw mut y_obj) {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let y = Object::NumberValue_Tagged_Object(y_obj.internal_op_deref_const_1a7e3());
    let mut result =
        PartitionDateTimeRangePattern_String__FormattedToString(isolate, date_time_format, x, y, method_name);
    if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<MaybeDirectHandle<String_>>::__Cr_op_deref_67575(&raw mut result);
    }
    FormatDateTime(
        isolate,
        Managed_Ptr::<SimpleDateFormat>::op_deref(
            &mut rt::scoped(Managed::<SimpleDateFormat>::ptr::<{ kIcuSimpleDateFormatTag }>(
                JSDateTimeFormat::icu_simple_date_format(
                    date_time_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .op_arrow(),
            ))
            .0,
        ),
        x,
    )
}

impl JSDateTimeFormat {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatRange
    pub unsafe fn FormatRange(
        isolate: *mut Isolate,
        date_time_format: DirectHandle<Self>,
        x: DirectHandle<Object>,
        y: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String_> {
        // Track newer feature formatRange and formatRangeToParts.
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDateTimeFormatRange);
        if (*v8_flags.p()).harmony_temporal.to_bool() {
            // For Temporal enable support.
            return FormatRangeCommonWithTemporalSupport_String__0754(isolate, date_time_format, x, y, method_name);
        }
        // Pre Temporal implementation.
        FormatRangeCommon_String__e8a5(isolate, date_time_format, x, y, method_name)
    }

    /// https://tc39.es/ecma402/sec-Intl.DateTimeFormat.prototype.formatRangeToParts
    pub unsafe fn FormatRangeToParts(
        isolate: *mut Isolate,
        date_time_format: DirectHandle<Self>,
        x: DirectHandle<Object>,
        y: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSArray> {
        // Track newer feature formatRange and formatRangeToParts.
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDateTimeFormatRange);
        if (*v8_flags.p()).harmony_temporal.to_bool() {
            // For Temporal enable support.
            return FormatRangeCommonWithTemporalSupport_JSArray_be47(isolate, date_time_format, x, y, method_name);
        }
        // Pre Temporal implementation.
        FormatRangeCommon_JSArray_16c8(isolate, date_time_format, x, y, method_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDateTimeFormat {
    pub base: JSObject,
    pub locale_: TaggedMember<String_>,
    pub icu_locale_: TaggedMember<Foreign>,
    pub icu_simple_date_format_: TaggedMember<Foreign>,
    pub icu_date_interval_format_: TaggedMember<Foreign>,
    pub bound_format_: TaggedMember_Union_JSFunction_Undefined,
    pub flags_: SmiBitFieldMember<JSDateTimeFormat_Flags>,
}

/// ecma-402/#sec-todatetimeoptions
pub type JSDateTimeFormat_RequiredOption = i32;
pub mod js_date_time_format_required_option {
    pub const kDate: i32 = 0;
    pub const kTime: i32 = 1;
    pub const kAny: i32 = 2;
}

pub type JSDateTimeFormat_DefaultsOption = i32;
pub mod js_date_time_format_defaults_option {
    pub const kDate: i32 = 0;
    pub const kTime: i32 = 1;
    pub const kAll: i32 = 2;
}

/// ecma-402/#sec-properties-of-intl-datetimeformat-instances
pub type JSDateTimeFormat_DateTimeStyle = i32;
pub mod js_date_time_format_date_time_style {
    pub const kUndefined: i32 = 0;
    pub const kFull: i32 = 1;
    pub const kLong: i32 = 2;
    pub const kMedium: i32 = 3;
    pub const kShort: i32 = 4;
}

/// enum for "hourCycle" option.
pub type JSDateTimeFormat_HourCycle = i32;
pub mod js_date_time_format_hour_cycle {
    pub const kUndefined: i32 = 0;
    pub const kH11: i32 = 1;
    pub const kH12: i32 = 2;
    pub const kH23: i32 = 3;
    pub const kH24: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDateTimeFormat_Flags {
    pub base: BitFieldGroup<JSDateTimeFormat_Flags, u32>,
}

impl JSDateTimeFormat_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn hour_cycle(self) -> JSDateTimeFormat_HourCycle {
        self.base
            .internal_get_const_64_83e79::<0, 3, { BitField_HourCycle_0_3::base_kMask_8aceb }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_hour_cycle(self, value: JSDateTimeFormat_HourCycle) -> Self {
        self.base
            .internal_with_T_const_70_086a7::<0, { BitField_HourCycle_0_3::base_kMask_8aceb }, { base_kShift_185f4 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn date_style(self) -> JSDateTimeFormat_DateTimeStyle {
        self.base.internal_get_const_64_83e79::<3, 3, { BitField_DateTimeStyle_3_3::base_kMask_f2c9f }, { base_kShift_26d4c }>()
    }

    #[inline]
    pub unsafe fn with_date_style(self, value: JSDateTimeFormat_DateTimeStyle) -> Self {
        self.base.internal_with_T_const_70_086a7::<3, { BitField_DateTimeStyle_3_3::base_kMask_f2c9f }, { base_kShift_26d4c }>(value)
    }

    #[inline]
    pub unsafe fn time_style(self) -> JSDateTimeFormat_DateTimeStyle {
        self.base.internal_get_const_64_83e79::<6, 3, { BitField_DateTimeStyle_6_3::base_kMask_c1608 }, { base_kShift_1b599 }>()
    }

    #[inline]
    pub unsafe fn with_time_style(self, value: JSDateTimeFormat_DateTimeStyle) -> Self {
        self.base.internal_with_T_const_70_086a7::<6, { BitField_DateTimeStyle_6_3::base_kMask_c1608 }, { base_kShift_1b599 }>(value)
    }

    #[inline]
    pub unsafe fn explicit_components_in_options(self) -> i32 {
        self.base
            .internal_get_const_64_83e79::<10, 11, { BitField_i32_10_11::base_kMask_6b0aa }, { base_kShift_f0bc7 }>()
    }

    #[inline]
    pub unsafe fn with_explicit_components_in_options(self, value: i32) -> Self {
        self.base.with_BitField_i32_10_11(value)
    }
}

impl JSDateTimeFormat {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
