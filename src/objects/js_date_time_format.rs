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
use crate::include::v8_maybe::{
    Just_DateTimeValueRecord, Just_DateTimeValueRecord_148, Just_ShouldThrow_148, Just_bool_148, Maybe_DateTimeStyle,
    Maybe_DateTimeValueRecord, Maybe_HourCycle, Maybe_MatcherOption, Maybe_ResolvedLocale, Maybe_bool, Maybe_i32,
    Maybe_isize, Maybe_string, Maybe_string_view, Maybe_vector_string, kNullMaybe,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::operations::less_string;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{
    op_eq_SimpleDateFormat, shared_ptr_DateIntervalFormat, shared_ptr_Locale, shared_ptr_SimpleDateFormat,
    shared_ptr_UMemory, static_pointer_cast_SimpleDateFormat_UMemory,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__optional_storage_base_string, optional_string};
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::map::{__map_iterator_5ad6, map_string_string};
use crate::lib::set::set_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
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
    UDAT_HOUR_CYCLE_11, UDAT_HOUR_CYCLE_12, UDAT_HOUR_CYCLE_23, UDAT_HOUR_CYCLE_24, UDateFormatHourCycle,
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
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_10_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1,
    BitField_bool_5_1, BitField_bool_6_1, BitField_bool_7_1, BitField_bool_8_1, BitField_bool_9_1,
};
use crate::src::base::bounds::IsInRange_i8_i8;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::small_map::{
    SmallMap_6129, SmallMap_6129_iterator, SmallMap_abde, SmallMap_abde_iterator, SmallMap_bc8d, SmallMap_bc8d_iterator,
};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::lazy_instance::{
    LazyInstanceImpl_2e52, LazyInstanceImpl_3948, LazyInstanceImpl_CalendarCache_b747,
    LazyInstanceImpl_DateFormatCache_9311, LazyInstanceImpl_PatternItems_025c, LazyInstanceImpl_Pattern_09c6,
    LazyInstanceImpl_Pattern_37b9, LazyInstanceImpl_Pattern_64a7, LazyInstanceImpl_Pattern_6f6d,
    LazyInstanceImpl_Pattern_931b,
};
use crate::src::copies::lib::__algorithm::transform::transform_6d81;
use crate::src::copies::lib::__functional::operations::less_u16;
use crate::src::copies::lib::__memory::unique_ptr::{
    op_eq_SimpleDateFormat_2231, unique_ptr_Calendar, unique_ptr_DateIntervalFormat,
    unique_ptr_DateTimePatternGenerator, unique_ptr_SimpleDateFormat, unique_ptr_TimeZone,
};
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_UnicodeString, optional_DateTimeStyle, optional_FormatMatcherOption, optional_HourCycle,
    optional_MaybeDirectHandle_JSArray, optional_MaybeDirectHandle_String_, optional_UnicodeString,
    optional_string_view,
};
use crate::src::copies::lib::__tree::{__tree_const_iterator_u16_c121, op_ne___tree_const_iterator_u16_c121_ref};
use crate::src::copies::lib::__utility::pair::__Cr_make_pair_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_525_ed5fe;
use crate::src::copies::lib::__vector::vector::{vector_PatternData, vector_PatternItem, vector_PatternMap};
use crate::src::copies::lib::array::{
    array_DateTimeStyle_4, array_FormatMatcherOption_2, array_HourCycle_4, array_string_view_2, array_string_view_3,
    array_string_view_5, array_string_view_6, to_array_const_string_view_2, to_array_const_string_view_4,
};
use crate::src::copies::lib::initializer_list::{
    initializer_list_PatternItem, initializer_list_PatternMap, initializer_list_u16,
};
use crate::src::copies::lib::map::{
    __map_const_iterator_2ba0, map_const_string_const_string_less, op_ne___map_iterator_5ad6_ref,
};
use crate::src::copies::lib::set::set_u16;
use crate::src::copies::lib::span::{
    span_const_DateTimeStyle, span_const_FormatMatcherOption, span_const_HourCycle, span_const_string_view,
};
use crate::src::copies::lib::string::{op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3759};
use crate::src::date::date::DateCache;
use crate::src::execution::isolate::{Isolate, Isolate_ICUObjectCacheType, isolate_icu_object_cache_type};
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_Context, DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSDateTimeFormat,
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_JSTemporalInstant,
    DirectHandle_JSTemporalPlainDate, DirectHandle_JSTemporalPlainDateTime, DirectHandle_JSTemporalPlainMonthDay,
    DirectHandle_JSTemporalPlainTime, DirectHandle_JSTemporalPlainYearMonth, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_Object, DirectHandle_String_, Handle_JSArray, Handle_JSReceiver, Handle_String_,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSArray, MaybeDirectHandle_JSDateTimeFormat, MaybeDirectHandle_JSObject,
    MaybeDirectHandle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_76aba;
use crate::src::objects::casting::{
    Cast_05e8, Cast_08e6, Cast_5015, Cast_5932, Cast_6522, Cast_69df, Cast_7898, Cast_JSDateTimeFormat_2f6a,
    Cast_JSDateTimeFormat_JSObject_Handle, Cast_JSDate_Object_DirectHandle, Cast_JSFunction_JSFunction_Tagged,
    Cast_Managed_Locale_Foreign_Tagged, Cast_ae1d, Cast_fc90,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::heap_object::{
    IsJSDate, IsJSDateTimeFormat, IsJSDateTimeFormat_Tagged_HeapObject, IsJSReceiver, IsJSTemporalInstant,
    IsJSTemporalPlainDate, IsJSTemporalPlainDateTime, IsJSTemporalPlainMonthDay, IsJSTemporalPlainTime,
    IsJSTemporalPlainYearMonth, IsJSTemporalZonedDateTime, IsString,
};
use crate::src::objects::intl_objects::{Intl, Intl_FormatRangeSourceTracker, Intl_ResolvedLocale};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSDate, JSObject, JSReceiver};
use crate::src::objects::js_temporal_objects::{
    JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainDateTime, JSTemporalPlainMonthDay, JSTemporalPlainTime,
    JSTemporalPlainYearMonth, JSTemporalZonedDateTime,
};
use crate::src::objects::managed::{
    CppGCManaged_Instant, CppGCManaged_PlainDateTime_Ptr, CppGCManaged_PlainDate_Ptr, CppGCManaged_PlainMonthDay_Ptr,
    CppGCManaged_PlainYearMonth_Ptr, CppGCManaged_ZonedDateTime_Ptr, Managed_DateIntervalFormat, Managed_Locale,
    Managed_Locale_Ptr, Managed_SimpleDateFormat, Managed_SimpleDateFormat_Ptr,
};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::option_utils::{
    CoerceOptionsToObject, GetBoolOption, GetNumberOption, GetStringOption, GetStringOption_DateTimeStyle,
    GetStringOption_FormatMatcherOption, GetStringOption_HourCycle, GetStringOption_string_view,
};
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::objects::tagged::{
    Tagged_Context, Tagged_Foreign, Tagged_JSObject, Tagged_Managed_DateIntervalFormat, Tagged_Managed_Locale,
    Tagged_Managed_SimpleDateFormat, Tagged_Object, Tagged_String_, Tagged_Union_JSFunction_Undefined,
};
use crate::src::objects::tagged_field::{
    TaggedMember_Foreign, TaggedMember_String_, TaggedMember_Union_JSFunction_Undefined,
    internal_SmiBitFieldMember_Flags_a80bf,
};

impl JSDateTimeFormat {
    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged_String_ { (*this).locale_.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).locale_, &raw mut (*this).base.base.base, value, mode);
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
    pub unsafe fn icu_simple_date_format(this: *const Self) -> Tagged_Managed_SimpleDateFormat {
        Cast_5015((*this).icu_simple_date_format_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_simple_date_format(
        this: *mut Self,
        value: Tagged_Managed_SimpleDateFormat,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Foreign::store(
            &raw mut (*this).icu_simple_date_format_,
            &raw mut (*this).base.base.base,
            Tagged_Foreign::new_Managed_SimpleDateFormat(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn icu_date_interval_format(this: *const Self) -> Tagged_Managed_DateIntervalFormat {
        Cast_69df((*this).icu_date_interval_format_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_date_interval_format(
        this: *mut Self,
        value: Tagged_Managed_DateIntervalFormat,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Foreign::store(
            &raw mut (*this).icu_date_interval_format_,
            &raw mut (*this).base.base.base,
            Tagged_Foreign::new_Managed_DateIntervalFormat(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_format(this: *const Self) -> Tagged_Union_JSFunction_Undefined { (*this).bound_format_.load() }

    #[inline]
    pub unsafe fn set_bound_format(this: *mut Self, value: Tagged_Union_JSFunction_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_JSFunction_Undefined::store(
            &raw mut (*this).bound_format_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSDateTimeFormat_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSDateTimeFormat_Flags) {
        internal_SmiBitFieldMember_Flags_a80bf::store(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn has_to_locale_string_time_zone(this: *const Self) -> bool {
        Self::flags(this).base.get_BitField_bool_9_1()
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

pub unsafe fn ToHourCycleString(ret: *mut string, hc: JSDateTimeFormat_HourCycle) {
    match hc {
        js_date_time_format_hour_cycle::kH11 => {
            string::ctor_0(ret, c"h11".as_ptr(), rt::zeroed!(allocator_i8));
        }
        js_date_time_format_hour_cycle::kH12 => {
            string::ctor_0(ret, c"h12".as_ptr(), rt::zeroed!(allocator_i8));
        }
        js_date_time_format_hour_cycle::kH23 => {
            string::ctor_0(ret, c"h23".as_ptr(), rt::zeroed!(allocator_i8));
        }
        js_date_time_format_hour_cycle::kH24 => {
            string::ctor_0(ret, c"h24".as_ptr(), rt::zeroed!(allocator_i8));
        }
        js_date_time_format_hour_cycle::kUndefined => {
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

pub unsafe fn ToHourCycle(hc: *const string) -> JSDateTimeFormat_HourCycle {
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

// The following two functions are hack until we add necessary API to ICU
// to get default hour cycle for 12 hours system (h11 or h12) or 24 hours system
// (h23 or h24).
// From timeData in third_party/icu/source/data/misc/supplementalData.txt
// we know the preferred values are either h or H.
// And all allowed values are also h or H except in JP K (h11) is listed before
// h (h12).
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
    options: DirectHandle_JSReceiver,
    method_name: *const i8,
) -> Maybe_HourCycle {
    GetStringOption_HourCycle(
        isolate,
        options,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::hourCycle_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        method_name,
        span_const_string_view::new_string_view_4(&to_array_const_string_view_4(&[
            string_view { __data_: c"h11".as_ptr(), __size_: 3 },
            string_view { __data_: c"h12".as_ptr(), __size_: 3 },
            string_view { __data_: c"h23".as_ptr(), __size_: 3 },
            string_view { __data_: c"h24".as_ptr(), __size_: 3 },
        ])),
        span_const_HourCycle::new_HourCycle_4(&array_HourCycle_4 {
            __elems_: [
                js_date_time_format_hour_cycle::kH11,
                js_date_time_format_hour_cycle::kH12,
                js_date_time_format_hour_cycle::kH23,
                js_date_time_format_hour_cycle::kH24,
            ],
        }),
        optional_HourCycle::new_HourCycle_0(js_date_time_format_hour_cycle::kUndefined),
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
    pub unsafe fn new_2_12(pattern: *const [i8; 2], value: *const [i8; 12]) -> Self {
        Self {
            vptr: &raw const PatternMap_VTABLE.0.0.slots as *const rt::Table,
            pattern: pattern as *const i8,
            value: value as *const i8,
        }
    }

    #[inline]
    pub unsafe fn new_2_13(pattern: *const [i8; 2], value: *const [i8; 13]) -> Self {
        Self {
            vptr: &raw const PatternMap_VTABLE.0.0.slots as *const rt::Table,
            pattern: pattern as *const i8,
            value: value as *const i8,
        }
    }

    #[inline]
    pub unsafe fn new_2_6(pattern: *const [i8; 2], value: *const [i8; 6]) -> Self {
        Self {
            vptr: &raw const PatternMap_VTABLE.0.0.slots as *const rt::Table,
            pattern: pattern as *const i8,
            value: value as *const i8,
        }
    }

    #[inline]
    pub unsafe fn new_2_8(pattern: *const [i8; 2], value: *const [i8; 8]) -> Self {
        Self {
            vptr: &raw const PatternMap_VTABLE.0.0.slots as *const rt::Table,
            pattern: pattern as *const i8,
            value: value as *const i8,
        }
    }

    #[inline]
    pub unsafe fn new_3_8(pattern: *const [i8; 3], value: *const [i8; 8]) -> Self {
        Self {
            vptr: &raw const PatternMap_VTABLE.0.0.slots as *const rt::Table,
            pattern: pattern as *const i8,
            value: value as *const i8,
        }
    }

    #[inline]
    pub unsafe fn new_4_6(pattern: *const [i8; 4], value: *const [i8; 6]) -> Self {
        Self {
            vptr: &raw const PatternMap_VTABLE.0.0.slots as *const rt::Table,
            pattern: pattern as *const i8,
            value: value as *const i8,
        }
    }

    #[inline]
    pub unsafe fn new_5_11(pattern: *const [i8; 5], value: *const [i8; 11]) -> Self {
        Self {
            vptr: &raw const PatternMap_VTABLE.0.0.slots as *const rt::Table,
            pattern: pattern as *const i8,
            value: value as *const i8,
        }
    }

    #[inline]
    pub unsafe fn new_5_12(pattern: *const [i8; 5], value: *const [i8; 12]) -> Self {
        Self {
            vptr: &raw const PatternMap_VTABLE.0.0.slots as *const rt::Table,
            pattern: pattern as *const i8,
            value: value as *const i8,
        }
    }

    #[inline]
    pub unsafe fn new_5_5(pattern: *const [i8; 5], value: *const [i8; 5]) -> Self {
        Self {
            vptr: &raw const PatternMap_VTABLE.0.0.slots as *const rt::Table,
            pattern: pattern as *const i8,
            value: value as *const i8,
        }
    }

    #[inline]
    pub unsafe fn new_6_7(pattern: *const [i8; 6], value: *const [i8; 7]) -> Self {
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
    // It is important for the pattern in the pairs from longer one to shorter one
    // if the longer one contains substring of an shorter one.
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
        vector_PatternMap::ctor(&raw mut (*this).pairs, &raw const (*p1).pairs);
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
            pairs: vector_PatternMap::new(pairs),
            allowed_values,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const PatternItem_VTABLE.0.0.slots as *const rt::Table;
        vector_PatternMap::dtor(&raw mut (*this).pairs);
    }
}

pub static k2DigitNumeric: rt::Const<array_string_view_2> = rt::Const::new(array_string_view_2 {
    __elems_: [
        string_view { __data_: c"2-digit".as_ptr(), __size_: 7 },
        string_view { __data_: c"numeric".as_ptr(), __size_: 7 },
    ],
});

pub unsafe fn BuildPatternItems(ret: *mut vector_PatternItem) {
    {
        rt::large_temp!(t_4, [PatternMap; 6]);
        rt::temp!(t_3, vector_PatternMap);
        rt::temp!(t_8, [PatternMap; 3]);
        rt::temp!(t_6, vector_PatternMap);
        rt::temp!(t_9, [PatternMap; 4]);
        rt::temp!(t_7, vector_PatternMap);
        rt::large_temp!(t_1, [PatternItem; 3]);
        let a_2 = t_1.p() as *mut PatternItem;
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_3.p(),
            initializer_list_PatternMap {
                __begin_: {
                    let a_5 = t_4.p() as *mut PatternMap;
                    *a_5 =
                        PatternMap::new_6_7(c"EEEEE".as_ptr() as *const [i8; 6], c"narrow".as_ptr() as *const [i8; 7]);
                    *a_5.add(1) =
                        PatternMap::new_5_5(c"EEEE".as_ptr() as *const [i8; 5], c"long".as_ptr() as *const [i8; 5]);
                    *a_5.add(2) =
                        PatternMap::new_4_6(c"EEE".as_ptr() as *const [i8; 4], c"short".as_ptr() as *const [i8; 6]);
                    *a_5.add(3) =
                        PatternMap::new_6_7(c"ccccc".as_ptr() as *const [i8; 6], c"narrow".as_ptr() as *const [i8; 7]);
                    *a_5.add(4) =
                        PatternMap::new_5_5(c"cccc".as_ptr() as *const [i8; 5], c"long".as_ptr() as *const [i8; 5]);
                    *a_5.add(5) =
                        PatternMap::new_4_6(c"ccc".as_ptr() as *const [i8; 4], c"short".as_ptr() as *const [i8; 6]);
                    t_4.live()
                } as *const PatternMap,
                __size_: 6,
            },
        );
        *a_2 = PatternItem::new(
            BitField_bool_3_1::kShift,
            date_time_property::kWeekday,
            t_3.live(),
            span_const_string_view::new_string_view_3(BuildPatternItems_kNarrowLongShort.p()),
        );
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_6.p(),
            initializer_list_PatternMap {
                __begin_: {
                    *t_8.p() = [
                        PatternMap::new_6_7(c"GGGGG".as_ptr() as *const [i8; 6], c"narrow".as_ptr() as *const [i8; 7]),
                        PatternMap::new_5_5(c"GGGG".as_ptr() as *const [i8; 5], c"long".as_ptr() as *const [i8; 5]),
                        PatternMap::new_4_6(c"GGG".as_ptr() as *const [i8; 4], c"short".as_ptr() as *const [i8; 6]),
                    ];
                    t_8.live()
                } as *const [PatternMap; 3] as *const PatternMap,
                __size_: 3,
            },
        );
        *a_2.add(1) = PatternItem::new(
            BitField_bool_0_1::kShift,
            date_time_property::kEra,
            t_6.live(),
            span_const_string_view::new_string_view_3(BuildPatternItems_kNarrowLongShort.p()),
        );
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_7.p(),
            initializer_list_PatternMap {
                __begin_: {
                    *t_9.p() = [
                        PatternMap::new_3_8(c"yy".as_ptr() as *const [i8; 3], c"2-digit".as_ptr() as *const [i8; 8]),
                        PatternMap::new_2_8(c"y".as_ptr() as *const [i8; 2], c"numeric".as_ptr() as *const [i8; 8]),
                        PatternMap::new_3_8(c"YY".as_ptr() as *const [i8; 3], c"2-digit".as_ptr() as *const [i8; 8]),
                        PatternMap::new_2_8(c"Y".as_ptr() as *const [i8; 2], c"numeric".as_ptr() as *const [i8; 8]),
                    ];
                    t_9.live()
                } as *const [PatternMap; 4] as *const PatternMap,
                __size_: 4,
            },
        );
        *a_2.add(2) = PatternItem::new(
            BitField_bool_1_1::kShift,
            date_time_property::kYear,
            t_7.live(),
            span_const_string_view::new_string_view_2(k2DigitNumeric.p()),
        );
        vector_PatternItem::ctor(
            ret,
            initializer_list_PatternItem { __begin_: t_1.live() as *const PatternItem, __size_: 3 },
        );
    }
    let _items = rt::guard(ret);
    // Sometimes we get L instead of M for month - standalone name.
    {
        rt::large_temp!(t_11, [PatternMap; 10]);
        rt::temp!(t_10, vector_PatternMap);
        rt::temp!(t_13, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_10.p(),
            initializer_list_PatternMap {
                __begin_: {
                    let a_12 = t_11.p() as *mut PatternMap;
                    *a_12 =
                        PatternMap::new_6_7(c"MMMMM".as_ptr() as *const [i8; 6], c"narrow".as_ptr() as *const [i8; 7]);
                    *a_12.add(1) =
                        PatternMap::new_5_5(c"MMMM".as_ptr() as *const [i8; 5], c"long".as_ptr() as *const [i8; 5]);
                    *a_12.add(2) =
                        PatternMap::new_4_6(c"MMM".as_ptr() as *const [i8; 4], c"short".as_ptr() as *const [i8; 6]);
                    *a_12.add(3) =
                        PatternMap::new_3_8(c"MM".as_ptr() as *const [i8; 3], c"2-digit".as_ptr() as *const [i8; 8]);
                    *a_12.add(4) =
                        PatternMap::new_2_8(c"M".as_ptr() as *const [i8; 2], c"numeric".as_ptr() as *const [i8; 8]);
                    *a_12.add(5) =
                        PatternMap::new_6_7(c"LLLLL".as_ptr() as *const [i8; 6], c"narrow".as_ptr() as *const [i8; 7]);
                    *a_12.add(6) =
                        PatternMap::new_5_5(c"LLLL".as_ptr() as *const [i8; 5], c"long".as_ptr() as *const [i8; 5]);
                    *a_12.add(7) =
                        PatternMap::new_4_6(c"LLL".as_ptr() as *const [i8; 4], c"short".as_ptr() as *const [i8; 6]);
                    *a_12.add(8) =
                        PatternMap::new_3_8(c"LL".as_ptr() as *const [i8; 3], c"2-digit".as_ptr() as *const [i8; 8]);
                    *a_12.add(9) =
                        PatternMap::new_2_8(c"L".as_ptr() as *const [i8; 2], c"numeric".as_ptr() as *const [i8; 8]);
                    t_11.live()
                } as *const PatternMap,
                __size_: 10,
            },
        );
        *t_13.p() = PatternItem::new(
            BitField_bool_2_1::kShift,
            date_time_property::kMonth,
            t_10.live(),
            span_const_string_view::new_string_view_5(BuildPatternItems_kNarrowLongShort2DigitNumeric.p()),
        );
        vector_PatternItem::push_back(ret, t_13.live());
    }
    {
        rt::temp!(t_15, [PatternMap; 2]);
        rt::temp!(t_14, vector_PatternMap);
        rt::temp!(t_16, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_14.p(),
            initializer_list_PatternMap {
                __begin_: {
                    *t_15.p() = [
                        PatternMap::new_3_8(c"dd".as_ptr() as *const [i8; 3], c"2-digit".as_ptr() as *const [i8; 8]),
                        PatternMap::new_2_8(c"d".as_ptr() as *const [i8; 2], c"numeric".as_ptr() as *const [i8; 8]),
                    ];
                    t_15.live()
                } as *const [PatternMap; 2] as *const PatternMap,
                __size_: 2,
            },
        );
        *t_16.p() = PatternItem::new(
            BitField_bool_4_1::kShift,
            date_time_property::kDay,
            t_14.live(),
            span_const_string_view::new_string_view_2(k2DigitNumeric.p()),
        );
        vector_PatternItem::push_back(ret, t_16.live());
    }
    {
        rt::large_temp!(t_18, [PatternMap; 6]);
        rt::temp!(t_17, vector_PatternMap);
        rt::temp!(t_20, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_17.p(),
            initializer_list_PatternMap {
                __begin_: {
                    let a_19 = t_18.p() as *mut PatternMap;
                    *a_19 =
                        PatternMap::new_6_7(c"BBBBB".as_ptr() as *const [i8; 6], c"narrow".as_ptr() as *const [i8; 7]);
                    *a_19.add(1) =
                        PatternMap::new_6_7(c"bbbbb".as_ptr() as *const [i8; 6], c"narrow".as_ptr() as *const [i8; 7]);
                    *a_19.add(2) =
                        PatternMap::new_5_5(c"BBBB".as_ptr() as *const [i8; 5], c"long".as_ptr() as *const [i8; 5]);
                    *a_19.add(3) =
                        PatternMap::new_5_5(c"bbbb".as_ptr() as *const [i8; 5], c"long".as_ptr() as *const [i8; 5]);
                    *a_19.add(4) =
                        PatternMap::new_2_6(c"B".as_ptr() as *const [i8; 2], c"short".as_ptr() as *const [i8; 6]);
                    *a_19.add(5) =
                        PatternMap::new_2_6(c"b".as_ptr() as *const [i8; 2], c"short".as_ptr() as *const [i8; 6]);
                    t_18.live()
                } as *const PatternMap,
                __size_: 6,
            },
        );
        *t_20.p() = PatternItem::new(
            BitField_bool_5_1::kShift,
            date_time_property::kDayPeriod,
            t_17.live(),
            span_const_string_view::new_string_view_3(BuildPatternItems_kNarrowLongShort.p()),
        );
        vector_PatternItem::push_back(ret, t_20.live());
    }
    {
        rt::large_temp!(t_22, [PatternMap; 8]);
        rt::temp!(t_21, vector_PatternMap);
        rt::temp!(t_24, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_21.p(),
            initializer_list_PatternMap {
                __begin_: {
                    let a_23 = t_22.p() as *mut PatternMap;
                    *a_23 =
                        PatternMap::new_3_8(c"HH".as_ptr() as *const [i8; 3], c"2-digit".as_ptr() as *const [i8; 8]);
                    *a_23.add(1) =
                        PatternMap::new_2_8(c"H".as_ptr() as *const [i8; 2], c"numeric".as_ptr() as *const [i8; 8]);
                    *a_23.add(2) =
                        PatternMap::new_3_8(c"hh".as_ptr() as *const [i8; 3], c"2-digit".as_ptr() as *const [i8; 8]);
                    *a_23.add(3) =
                        PatternMap::new_2_8(c"h".as_ptr() as *const [i8; 2], c"numeric".as_ptr() as *const [i8; 8]);
                    *a_23.add(4) =
                        PatternMap::new_3_8(c"kk".as_ptr() as *const [i8; 3], c"2-digit".as_ptr() as *const [i8; 8]);
                    *a_23.add(5) =
                        PatternMap::new_2_8(c"k".as_ptr() as *const [i8; 2], c"numeric".as_ptr() as *const [i8; 8]);
                    *a_23.add(6) =
                        PatternMap::new_3_8(c"KK".as_ptr() as *const [i8; 3], c"2-digit".as_ptr() as *const [i8; 8]);
                    *a_23.add(7) =
                        PatternMap::new_2_8(c"K".as_ptr() as *const [i8; 2], c"numeric".as_ptr() as *const [i8; 8]);
                    t_22.live()
                } as *const PatternMap,
                __size_: 8,
            },
        );
        *t_24.p() = PatternItem::new(
            BitField_bool_6_1::kShift,
            date_time_property::kHour,
            t_21.live(),
            span_const_string_view::new_string_view_2(k2DigitNumeric.p()),
        );
        vector_PatternItem::push_back(ret, t_24.live());
    }
    {
        rt::temp!(t_26, [PatternMap; 2]);
        rt::temp!(t_25, vector_PatternMap);
        rt::temp!(t_27, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_25.p(),
            initializer_list_PatternMap {
                __begin_: {
                    *t_26.p() = [
                        PatternMap::new_3_8(c"mm".as_ptr() as *const [i8; 3], c"2-digit".as_ptr() as *const [i8; 8]),
                        PatternMap::new_2_8(c"m".as_ptr() as *const [i8; 2], c"numeric".as_ptr() as *const [i8; 8]),
                    ];
                    t_26.live()
                } as *const [PatternMap; 2] as *const PatternMap,
                __size_: 2,
            },
        );
        *t_27.p() = PatternItem::new(
            BitField_bool_7_1::kShift,
            date_time_property::kMinute,
            t_25.live(),
            span_const_string_view::new_string_view_2(k2DigitNumeric.p()),
        );
        vector_PatternItem::push_back(ret, t_27.live());
    }
    {
        rt::temp!(t_29, [PatternMap; 2]);
        rt::temp!(t_28, vector_PatternMap);
        rt::temp!(t_30, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_28.p(),
            initializer_list_PatternMap {
                __begin_: {
                    *t_29.p() = [
                        PatternMap::new_3_8(c"ss".as_ptr() as *const [i8; 3], c"2-digit".as_ptr() as *const [i8; 8]),
                        PatternMap::new_2_8(c"s".as_ptr() as *const [i8; 2], c"numeric".as_ptr() as *const [i8; 8]),
                    ];
                    t_29.live()
                } as *const [PatternMap; 2] as *const PatternMap,
                __size_: 2,
            },
        );
        *t_30.p() = PatternItem::new(
            BitField_bool_8_1::kShift,
            date_time_property::kSecond,
            t_28.live(),
            span_const_string_view::new_string_view_2(k2DigitNumeric.p()),
        );
        vector_PatternItem::push_back(ret, t_30.live());
    }
    {
        rt::large_temp!(t_32, [PatternMap; 6]);
        rt::temp!(t_31, vector_PatternMap);
        rt::temp!(t_34, PatternItem);
        vector_PatternMap::ctor_initializer_list_PatternMap(
            t_31.p(),
            initializer_list_PatternMap {
                __begin_: {
                    let a_33 = t_32.p() as *mut PatternMap;
                    *a_33 = PatternMap::new_5_5(c"zzzz".as_ptr() as *const [i8; 5], c"long".as_ptr() as *const [i8; 5]);
                    *a_33.add(1) =
                        PatternMap::new_2_6(c"z".as_ptr() as *const [i8; 2], c"short".as_ptr() as *const [i8; 6]);
                    *a_33.add(2) = PatternMap::new_5_11(
                        c"OOOO".as_ptr() as *const [i8; 5],
                        c"longOffset".as_ptr() as *const [i8; 11],
                    );
                    *a_33.add(3) = PatternMap::new_2_12(
                        c"O".as_ptr() as *const [i8; 2],
                        c"shortOffset".as_ptr() as *const [i8; 12],
                    );
                    *a_33.add(4) = PatternMap::new_5_12(
                        c"vvvv".as_ptr() as *const [i8; 5],
                        c"longGeneric".as_ptr() as *const [i8; 12],
                    );
                    *a_33.add(5) = PatternMap::new_2_13(
                        c"v".as_ptr() as *const [i8; 2],
                        c"shortGeneric".as_ptr() as *const [i8; 13],
                    );
                    t_32.live()
                } as *const PatternMap,
                __size_: 6,
            },
        );
        *t_34.p() = PatternItem::new(
            BitField_bool_9_1::kShift,
            date_time_property::kTimeZoneName,
            t_31.live(),
            span_const_string_view::new_string_view_6(BuildPatternItems_kTimezone.p()),
        );
        vector_PatternItem::push_back(ret, t_34.live());
    }
    _items.forget();
}

pub static BuildPatternItems_kNarrowLongShort: rt::Const<array_string_view_3> = rt::Const::new(array_string_view_3 {
    __elems_: [
        string_view { __data_: c"narrow".as_ptr(), __size_: 6 },
        string_view { __data_: c"long".as_ptr(), __size_: 4 },
        string_view { __data_: c"short".as_ptr(), __size_: 5 },
    ],
});

pub static BuildPatternItems_kNarrowLongShort2DigitNumeric: rt::Const<array_string_view_5> =
    rt::Const::new(array_string_view_5 {
        __elems_: [
            string_view { __data_: c"narrow".as_ptr(), __size_: 6 },
            string_view { __data_: c"long".as_ptr(), __size_: 4 },
            string_view { __data_: c"short".as_ptr(), __size_: 5 },
            string_view { __data_: c"2-digit".as_ptr(), __size_: 7 },
            string_view { __data_: c"numeric".as_ptr(), __size_: 7 },
        ],
    });

pub static BuildPatternItems_kTimezone: rt::Const<array_string_view_6> = rt::Const::new(array_string_view_6 {
    __elems_: [
        string_view { __data_: c"long".as_ptr(), __size_: 4 },
        string_view { __data_: c"short".as_ptr(), __size_: 5 },
        string_view { __data_: c"longOffset".as_ptr(), __size_: 10 },
        string_view { __data_: c"shortOffset".as_ptr(), __size_: 11 },
        string_view { __data_: c"longGeneric".as_ptr(), __size_: 11 },
        string_view { __data_: c"shortGeneric".as_ptr(), __size_: 12 },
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
        vector_PatternItem::dtor(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const vector_PatternItem { &raw const (*this).data }
}

pub unsafe fn GetPatternItems() -> *const vector_PatternItem {
    PatternItems::Get(LazyInstanceImpl_PatternItems_025c::Pointer(GetPatternItems_items.p()))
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
    // std::less<> is a transparent comparator which allows us to compare
    // against std::string_views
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
                &mut __Cr_make_pair_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_525_ed5fe(
                    (*pair).value,
                    (*pair).pattern,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const PatternData_VTABLE.0.0.slots as *const rt::Table;
        map_const_string_const_string_less::dtor(&raw mut (*this).map);
    }
}

pub unsafe fn GetPropertyString(factory: *mut Factory, property: DateTimeProperty) -> Handle_String_ {
    match property {
        date_time_property::kWeekday => {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::weekday_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        date_time_property::kEra => {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::era_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        date_time_property::kYear => {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::year_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        date_time_property::kMonth => {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::month_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        date_time_property::kDay => {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::day_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        date_time_property::kDayPeriod => {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::dayPeriod_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        date_time_property::kHour => {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::hour_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        date_time_property::kMinute => {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::minute_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        date_time_property::kSecond => {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::second_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        date_time_property::kTimeZoneName => {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::timeZoneName_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn CreateCommonData(ret: *mut vector_PatternData, hour_data: *const PatternData) {
    *ret = vector_PatternData::new();
    let _build = rt::guard(ret);
    let range_1: *const vector_PatternItem = GetPatternItems();
    for item in rt::each(vector_PatternItem::begin(range_1).__i_, vector_PatternItem::end_const(range_1).__i_) {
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
                        vector_PatternMap::ctor(t_2.p(), &raw const (*item).pairs);
                        t_2.live()
                    },
                    (*item).allowed_values,
                );
                vector_PatternData::__Cr_push_back_PatternData_ref_750df(ret, t_1.live());
            }
        }
    }
    _build.forget();
}

pub unsafe fn CreateData_3_2(ret: *mut vector_PatternData, digit2: *const [i8; 3], numeric: *const [i8; 2]) {
    {
        rt::temp!(t_3, [PatternMap; 2]);
        rt::temp!(t_2, vector_PatternMap);
        rt::temp!(t_1, PatternData);
        PatternData::ctor_i32(
            t_1.p(),
            BitField_bool_6_1::kShift,
            date_time_property::kHour,
            {
                vector_PatternMap::ctor_initializer_list_PatternMap(
                    t_2.p(),
                    initializer_list_PatternMap {
                        __begin_: {
                            *t_3.p() = [
                                PatternMap::new_3_8(digit2, c"2-digit".as_ptr() as *const [i8; 8]),
                                PatternMap::new_2_8(numeric, c"numeric".as_ptr() as *const [i8; 8]),
                            ];
                            t_3.live()
                        } as *const [PatternMap; 2] as *const PatternMap,
                        __size_: 2,
                    },
                );
                t_2.live()
            },
            span_const_string_view::new_string_view_2(k2DigitNumeric.p()),
        );
        CreateCommonData(ret, t_1.live());
    }
}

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
        vector_PatternData::dtor(&raw mut (*this).data);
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
        let p_1 = allocated_ptr as *mut Pattern;
        Pattern::ctor_3_2(p_1, c"KK".as_ptr() as *const [i8; 3], c"K".as_ptr() as *const [i8; 2]);
        p_1;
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
        let p_1 = allocated_ptr as *mut Pattern;
        Pattern::ctor_3_2(p_1, c"hh".as_ptr() as *const [i8; 3], c"h".as_ptr() as *const [i8; 2]);
        p_1;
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
        let p_1 = allocated_ptr as *mut Pattern;
        Pattern::ctor_3_2(p_1, c"HH".as_ptr() as *const [i8; 3], c"H".as_ptr() as *const [i8; 2]);
        p_1;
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
        let p_1 = allocated_ptr as *mut Pattern;
        Pattern::ctor_3_2(p_1, c"kk".as_ptr() as *const [i8; 3], c"k".as_ptr() as *const [i8; 2]);
        p_1;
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
        let p_1 = allocated_ptr as *mut Pattern;
        Pattern::ctor_3_2(p_1, c"jj".as_ptr() as *const [i8; 3], c"j".as_ptr() as *const [i8; 2]);
        p_1;
    }
}

pub unsafe fn GetPatternData(hour_cycle: JSDateTimeFormat_HourCycle) -> *const vector_PatternData {
    match hour_cycle {
        js_date_time_format_hour_cycle::kH11 => {
            let this_1 = LazyInstanceImpl_Pattern_09c6::Pointer(GetPatternData_h11.p()) as *const Pattern;
            Pattern::Get(this_1)
        }
        js_date_time_format_hour_cycle::kH12 => {
            let this_2 = LazyInstanceImpl_Pattern_931b::Pointer(GetPatternData_h12.p()) as *const Pattern;
            Pattern::Get(this_2)
        }
        js_date_time_format_hour_cycle::kH23 => {
            let this_3 = LazyInstanceImpl_Pattern_6f6d::Pointer(GetPatternData_h23.p()) as *const Pattern;
            Pattern::Get(this_3)
        }
        js_date_time_format_hour_cycle::kH24 => {
            let this_4 = LazyInstanceImpl_Pattern_37b9::Pointer(GetPatternData_h24.p()) as *const Pattern;
            Pattern::Get(this_4)
        }
        js_date_time_format_hour_cycle::kUndefined => {
            let this_5 = LazyInstanceImpl_Pattern_64a7::Pointer(GetPatternData_hDefault.p()) as *const Pattern;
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

pub unsafe fn GetGMTTzID(ret: *mut string, input: *const string) {
    let mut ret_ = rt::room!(string);
    string::ctor_0(&raw mut ret_, c"Etc/GMT".as_ptr(), rt::zeroed!(allocator_i8));
    let _ret = rt::guard(&raw mut ret_);
    match string::length(input) {
        8 => {
            if *string::op_index_const(input, 7) as u8 == b'0' {
                op_add_i8_char_traits_i8_allocator_i8(ret, &raw const ret_, b'0' as i8);
                return;
            }
        }
        9 => {
            if (*string::op_index_const(input, 7) as u8 == b'+' || *string::op_index_const(input, 7) as u8 == b'-')
                && IsInRange_i8_i8(*string::op_index_const(input, 8), b'0' as i8, b'9' as i8)
            {
                {
                    rt::temp!(t_1, string);
                    op_add_i8_char_traits_i8_allocator_i8(t_1.p(), &raw const ret_, *string::op_index_const(input, 7));
                    op_add_i8_char_traits_i8_allocator_i8_3759(ret, t_1.live(), *string::op_index_const(input, 8));
                }
                return;
            }
        }
        10 => {
            if (*string::op_index_const(input, 7) as u8 == b'+' || *string::op_index_const(input, 7) as u8 == b'-')
                && *string::op_index_const(input, 8) as u8 == b'1'
                && IsInRange_i8_i8(*string::op_index_const(input, 9), b'0' as i8, b'4' as i8)
            {
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    op_add_i8_char_traits_i8_allocator_i8_3759(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_3.p(),
                                &raw const ret_,
                                *string::op_index_const(input, 7),
                            );
                            t_3.live()
                        },
                        *string::op_index_const(input, 8),
                    );
                    op_add_i8_char_traits_i8_allocator_i8_3759(ret, t_2.live(), *string::op_index_const(input, 9));
                }
                return;
            }
        }
        _ => {}
    }
    string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
}

// Locale independenty version of isalpha for ascii range. This will return
// false if the ch is alpha but not in ascii range.
pub unsafe fn IsAsciiAlpha(ch: i8) -> bool {
    IsInRange_i8_i8(ch, b'A' as i8, b'Z' as i8) || IsInRange_i8_i8(ch, b'a' as i8, b'z' as i8)
}

// Locale independent toupper for ascii range. This will not return İ (dotted I)
// for i under Turkish locale while std::toupper may.
pub unsafe fn LocaleIndependentAsciiToUpper(ch: i8) -> i8 {
    (if IsInRange_i8_i8(ch, b'a' as i8, b'z' as i8) {
        (ch as i32).wrapping_sub(b'a' as i32).wrapping_add(b'A' as i32)
    } else {
        ch as i32
    }) as i8
}

// Locale independent tolower for ascii range.
pub unsafe fn LocaleIndependentAsciiToLower(ch: i8) -> i8 {
    (if IsInRange_i8_i8(ch, b'A' as i8, b'Z' as i8) {
        (ch as i32).wrapping_sub(b'A' as i32).wrapping_add(b'a' as i32)
    } else {
        ch as i32
    }) as i8
}

// Returns titlecased location, bueNos_airES -> Buenos_Aires
// or ho_cHi_minH -> Ho_Chi_Minh. It is locale-agnostic and only
// deals with ASCII only characters.
// 'of', 'au' and 'es' are special-cased and lowercased.
// ICU's timezone parsing is case sensitive, but ECMAScript is case insensitive
pub unsafe fn ToTitleCaseTimezoneLocation(ret: *mut string, input: *const string) {
    let mut title_cased = rt::room!(string);
    string::ctor(&raw mut title_cased);
    let _title_cased = rt::guard(&raw mut title_cased);
    let mut word_length: i32 = 0;
    for ch in rt::values(string::begin_const(input).__i_, string::end_const(input).__i_) {
        // Convert first char to upper case, the rest to lower case
        if IsAsciiAlpha(ch) {
            string::op_add_assign(
                &raw mut title_cased,
                if word_length == 0 { LocaleIndependentAsciiToUpper(ch) } else { LocaleIndependentAsciiToLower(ch) },
            );
            word_length = word_length.wrapping_add(1);
        } else if ch as u8 == b'_' || ch as u8 == b'-' || ch as u8 == b'/' {
            // Special case Au/Es/Of to be lower case.
            if word_length == 2 {
                let pos: usize = string::length(&raw const title_cased).wrapping_sub(2);
                let substr: string_view =
                    string::to_string_view(&raw const title_cased).__Cr_substr_usize_usize_const_620df(pos, 2);
                if op_eq_i8_char_traits_i8_1(substr, string_view { __data_: c"Of".as_ptr(), __size_: 2 })
                    || op_eq_i8_char_traits_i8_1(substr, string_view { __data_: c"Es".as_ptr(), __size_: 2 })
                    || op_eq_i8_char_traits_i8_1(substr, string_view { __data_: c"Au".as_ptr(), __size_: 2 })
                {
                    *string::op_index(&raw mut title_cased, pos) =
                        LocaleIndependentAsciiToLower(*string::op_index(&raw mut title_cased, pos));
                }
            }
            string::op_add_assign(&raw mut title_cased, ch);
            word_length = 0;
        } else {
            // Invalid input
            string::ctor(ret);
            return;
        }
    }
    string::__Cr_ctor_string_ref_c350e(ret, &raw mut title_cased);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialTimeZoneMap {
    pub map_: map_string_string,
}

impl SpecialTimeZoneMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_string_string::__Cr_ctor_fa1d5(&raw mut (*this).map_);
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
    pub unsafe fn Find(ret: *mut string, this: *mut Self, id: *const string) {
        let it = map_string_string::find(&raw mut (*this).map_, id);
        if op_ne___map_iterator_5ad6_ref(it, map_string_string::__Cr_end_b1892(&raw mut (*this).map_)) {
            string::__Cr_ctor_string_ref_366d5(
                ret,
                &raw const (*__map_iterator_5ad6::__Cr_op_arrow_const_aad06(&raw const it)).second,
            );
            return;
        }
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, mut id: *const i8) {
        let mut upper = rt::room!(string);
        string::ctor_0(&raw mut upper, id, rt::zeroed!(allocator_i8));
        let _upper = rt::guard(&raw mut upper);
        transform_6d81(
            string::begin(&raw mut upper),
            string::end(&raw mut upper),
            string::begin(&raw mut upper),
            Some(LocaleIndependentAsciiToUpper),
        );
        {
            rt::temp!(t_1, pair_const_string_string);
            pair_const_string_string::ctor_string_ref_i8_ptr_ref_0(t_1.p(), &raw mut upper, &raw mut id);
            map_string_string::__Cr_insert_pair_const_string_string_ref_87da0(&raw mut (*this).map_, t_1.live())
        };
    }
}

impl JSDateTimeFormat {
    // Return the time zone id which match ICU's expectation of title casing
    // return empty string when error.
    pub unsafe fn CanonicalizeTimeZoneID(ret: *mut string, input: *const string) {
        let mut upper = rt::room!(string);
        string::__Cr_ctor_string_ref_366d5(&raw mut upper, input);
        let _upper = rt::guard(&raw mut upper);
        transform_6d81(
            string::begin(&raw mut upper),
            string::end(&raw mut upper),
            string::begin(&raw mut upper),
            Some(LocaleIndependentAsciiToUpper),
        );
        if string::length(&raw const upper) == 3 {
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const upper, c"GMT".as_ptr()) {
                string::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator_i8));
                return;
            }
            // For id such as "CET", return upper case.
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut upper);
            return;
        } else if string::length(&raw const upper) == 7
            && b'0' as i8 <= *string::op_index(&raw mut upper, 3)
            && *string::op_index(&raw mut upper, 3) <= b'9' as i8
        {
            // For id such as "CST6CDT", return upper case.
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut upper);
            return;
        } else if string::length(&raw const upper) > 3 {
            if rt::memcmp(
                string::c_str(&raw const upper) as *const rt::c_void,
                c"ETC".as_ptr() as *const rt::c_void,
                3usize,
            ) == 0
            {
                if op_eq_i8_char_traits_i8_allocator_i8(&raw const upper, c"ETC/UTC".as_ptr())
                    || op_eq_i8_char_traits_i8_allocator_i8(&raw const upper, c"ETC/GMT".as_ptr())
                    || op_eq_i8_char_traits_i8_allocator_i8(&raw const upper, c"ETC/UCT".as_ptr())
                {
                    string::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator_i8));
                    return;
                }
                if strncmp(string::c_str(&raw const upper), c"ETC/GMT".as_ptr(), 7) == 0 {
                    GetGMTTzID(ret, input);
                    return;
                }
            } else if rt::memcmp(
                string::c_str(&raw const upper) as *const rt::c_void,
                c"GMT".as_ptr() as *const rt::c_void,
                3usize,
            ) == 0
            {
                if op_eq_i8_char_traits_i8_allocator_i8(&raw const upper, c"GMT0".as_ptr())
                    || op_eq_i8_char_traits_i8_allocator_i8(&raw const upper, c"GMT+0".as_ptr())
                    || op_eq_i8_char_traits_i8_allocator_i8(&raw const upper, c"GMT-0".as_ptr())
                {
                    string::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator_i8));
                    return;
                }
            } else if rt::memcmp(
                string::c_str(&raw const upper) as *const rt::c_void,
                c"US/".as_ptr() as *const rt::c_void,
                3usize,
            ) == 0
            {
                ToTitleCaseTimezoneLocation(ret, input);
                let _title = rt::guard(ret);
                if string::length(ret) >= 2 {
                    // Change "Us/" to "US/"
                    *string::op_index(ret, 1) = b'S' as i8;
                }
                _title.forget();
                return;
            } else if strncmp(string::c_str(&raw const upper), c"SYSTEMV/".as_ptr(), 8) == 0 {
                string::replace(&raw mut upper, 0, 8, c"SystemV/".as_ptr());
                string::__Cr_ctor_string_ref_c350e(ret, &raw mut upper);
                return;
            }
        }
        let mut special_case = rt::room!(string);
        SpecialTimeZoneMap::Find(
            &raw mut special_case,
            LazyInstanceImpl_2e52::Pointer(JSDateTimeFormat_CanonicalizeTimeZoneID_special_time_zone_map.p()),
            &raw const upper,
        );
        let _special_case = rt::guard(&raw mut special_case);
        if !string::empty(&raw const special_case) {
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut special_case);
            return;
        }
        ToTitleCaseTimezoneLocation(ret, input);
    }
}

pub static JSDateTimeFormat_CanonicalizeTimeZoneID_special_time_zone_map: rt::Global<LazyInstanceImpl_2e52> =
    rt::Global::zeroed();

pub unsafe fn DateTimeStyleAsString(
    isolate: *mut Isolate,
    style: JSDateTimeFormat_DateTimeStyle,
) -> DirectHandle_String_ {
    match style {
        js_date_time_format_date_time_style::kFull => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::full_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_date_time_format_date_time_style::kLong => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::long_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_date_time_format_date_time_style::kMedium => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::medium_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_date_time_format_date_time_style::kShort => {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::short_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        js_date_time_format_date_time_style::kUndefined => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn FractionalSecondDigitsFromPattern(pattern: *const string) -> i32 {
    let mut result: i32 = 0;
    let mut i: usize = 0;
    while i < string::length(pattern) && result < 3 {
        if *string::op_index_const(pattern, i) as u8 == b'S' {
            result = result.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    result
}

impl JSDateTimeFormat {
    pub unsafe fn TimeZoneId(isolate: *mut Isolate, tz: *const TimeZone) -> DirectHandle_Object {
        let factory = Isolate::factory(isolate);
        rt::large!(time_zone, UnicodeString);
        UnicodeString::ctor(time_zone);
        let _time_zone = rt::guard(time_zone);
        TimeZone::getID(tz, time_zone);
        rt::large!(canonical_time_zone, UnicodeString);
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
            let mut status: UErrorCode = U_ZERO_ERROR;
            getCanonicalID(time_zone, canonical_time_zone, &raw mut status);
            if U_FAILURE(status) != 0 {
                // When the time_zone is neither a known system time zone ID nor a
                // valid custom time zone ID, the status is a failure.
                return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    factory as *mut FactoryBase_Factory,
                ));
            }
        }
        let mut timezone_value = DirectHandle_String_::new();
        if !Intl::TimeZoneIdToString_Isolate_ptr(isolate, canonical_time_zone)
            .To_String__DirectHandle_String__ptr(&raw mut timezone_value)
        {
            return DirectHandle_Object::new();
        }
        DirectHandle_Object::new_String__DirectHandle_String_(timezone_value)
    }
}

pub unsafe fn GetCalendar(isolate: *mut Isolate, simple_date_format: *const SimpleDateFormat) -> DirectHandle_String_ {
    // getType() returns legacy calendar type name instead of LDML/BCP47 calendar
    // key values. intl.js maps them to BCP47 values for key "ca".
    // TODO(jshin): Consider doing it here, instead.
    let mut calendar_str = rt::room!(string);
    let this_1 = ((**(simple_date_format as *const *const DateFormat_vtable)).getCalendar)(
        simple_date_format as *const DateFormat,
    );
    string::ctor_0(
        &raw mut calendar_str,
        ((**(this_1 as *const *const Calendar_vtable)).getType)(this_1),
        rt::zeroed!(allocator_i8),
    );
    let _calendar_str = rt::guard(&raw mut calendar_str);
    // Maps ICU calendar names to LDML/BCP47 types for key 'ca'.
    // See typeMap section in third_party/icu/source/data/misc/keyTypeData.txt
    // and
    // http://www.unicode.org/repos/cldr/tags/latest/common/bcp47/calendar.xml
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const calendar_str, c"gregorian".as_ptr()) {
        string::op_assign_i8_ptr(&raw mut calendar_str, c"gregory".as_ptr());
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const calendar_str, c"ethiopic-amete-alem".as_ptr()) {
        string::op_assign_i8_ptr(&raw mut calendar_str, c"ethioaa".as_ptr());
    }
    DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        string::c_str(&raw const calendar_str),
        allocation_type::kYoung,
    ))
}

pub unsafe fn GetTimeZone(isolate: *mut Isolate, simple_date_format: *const SimpleDateFormat) -> DirectHandle_Object {
    JSDateTimeFormat::TimeZoneId(
        isolate,
        getTimeZone(((**(simple_date_format as *const *const DateFormat_vtable)).getCalendar)(
            simple_date_format as *const DateFormat,
        )),
    )
}

impl JSDateTimeFormat {
    pub unsafe fn Calendar(
        isolate: *mut Isolate,
        date_time_format: DirectHandle_JSDateTimeFormat,
    ) -> DirectHandle_String_ {
        GetCalendar(
            isolate,
            Managed_SimpleDateFormat_Ptr::op_deref(
                &mut rt::scoped(Managed_SimpleDateFormat::ptr(
                    Self::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        )
    }

    pub unsafe fn TimeZone(
        isolate: *mut Isolate,
        date_time_format: DirectHandle_JSDateTimeFormat,
    ) -> DirectHandle_Object {
        GetTimeZone(
            isolate,
            Managed_SimpleDateFormat_Ptr::op_deref(
                &mut rt::scoped(Managed_SimpleDateFormat::ptr(
                    Self::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        )
    }

    // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
    pub unsafe fn ResolvedOptions(
        isolate: *mut Isolate,
        date_time_format: DirectHandle_JSDateTimeFormat,
    ) -> MaybeDirectHandle_JSObject {
        let factory = Isolate::factory(isolate);
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let options = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Self::locale(date_time_format.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let mut icu_locale =
            Managed_Locale::ptr(Self::icu_locale(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow());
        let _icu_locale = rt::guard(&raw mut icu_locale);
        let mut icu_simple_date_format = Managed_SimpleDateFormat::ptr(
            Self::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _icu_simple_date_format = rt::guard(&raw mut icu_simple_date_format);
        let timezone = Self::TimeZone(isolate, date_time_format);
        // Ugly hack. ICU doesn't expose numbering system in any way, so we have
        // to assume that for given locale NumberingSystem constructor produces the
        // same digits as NumberFormat/Calendar would.
        // Tracked by https://unicode-org.atlassian.net/browse/ICU-13431
        let mut numbering_system = rt::room!(string);
        Intl::GetNumberingSystem(&raw mut numbering_system, Managed_Locale_Ptr::op_deref(&raw mut icu_locale));
        let _numbering_system = rt::guard(&raw mut numbering_system);
        rt::large!(pattern_unicode, UnicodeString);
        UnicodeString::ctor(pattern_unicode);
        let _pattern_unicode = rt::guard(pattern_unicode);
        let this_1 = Managed_SimpleDateFormat_Ptr::op_arrow(&raw mut icu_simple_date_format) as *const SimpleDateFormat;
        ((**(this_1 as *const *const SimpleDateFormat_vtable)).toPattern)(this_1, pattern_unicode);
        let mut pattern = rt::room!(string);
        string::ctor(&raw mut pattern);
        let _pattern = rt::guard(&raw mut pattern);
        UnicodeString::toUTF8String_string(pattern_unicode, &raw mut pattern);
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
        let maybe_create_locale = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::locale_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(locale),
            Just_ShouldThrow_148(kDontThrow),
        );
        let calendar = Self::Calendar(isolate, date_time_format);
        let maybe_create_calendar = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::calendar_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(calendar),
            Just_ShouldThrow_148(kDontThrow),
        );
        if !string::empty(&raw const numbering_system) {
            let maybe_create_numbering_system =
                JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                    isolate,
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::numberingSystem_string(
                        factory as *mut FactoryBase_Factory,
                    )),
                    DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                        factory as *mut FactoryBase_Factory,
                        string::c_str(&raw const numbering_system),
                        allocation_type::kYoung,
                    )),
                    Just_ShouldThrow_148(kDontThrow),
                );
        }
        let maybe_create_time_zone = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::timeZone_string(
                factory as *mut FactoryBase_Factory,
            )),
            timezone,
            Just_ShouldThrow_148(kDontThrow),
        );
        // 5.b.i. Let hc be dtf.[[HourCycle]].
        let hc = Self::hour_cycle(date_time_format.op_arrow().op_arrow().op_arrow());
        if hc != js_date_time_format_hour_cycle::kUndefined {
            let maybe_create_hour_cycle =
                JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                    isolate,
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::hourCycle_string(
                        factory as *mut FactoryBase_Factory,
                    )),
                    DirectHandle_Object::new_String_(Self::HourCycleAsString(
                        date_time_format.op_arrow().op_arrow().op_arrow(),
                        isolate,
                    )),
                    Just_ShouldThrow_148(kDontThrow),
                );
            match hc {
                js_date_time_format_hour_cycle::kH11 | js_date_time_format_hour_cycle::kH12 => {
                    let maybe_create_hour12 =
                        JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                            isolate,
                            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::hour12_string(
                                factory as *mut FactoryBase_Factory,
                            )),
                            DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
                                factory as *mut FactoryBase_Factory,
                            )),
                            Just_ShouldThrow_148(kDontThrow),
                        );
                }
                js_date_time_format_hour_cycle::kH23 | js_date_time_format_hour_cycle::kH24 => {
                    let maybe_create_hour12 =
                        JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                            isolate,
                            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::hour12_string(
                                factory as *mut FactoryBase_Factory,
                            )),
                            DirectHandle_Object::new_False(FactoryBase_Factory::false_value(
                                factory as *mut FactoryBase_Factory,
                            )),
                            Just_ShouldThrow_148(kDontThrow),
                        );
                }
                js_date_time_format_hour_cycle::kUndefined => {}
                _ => {}
            }
        }
        // If dateStyle and timeStyle are undefined, then internal slots
        // listed in "Table 1: Components of date and time formats" will be set
        // in Step 33.f.iii.1 of InitializeDateTimeFormat
        if Self::date_style(date_time_format.op_arrow().op_arrow().op_arrow())
            == js_date_time_format_date_time_style::kUndefined
            && Self::time_style(date_time_format.op_arrow().op_arrow().op_arrow())
                == js_date_time_format_date_time_style::kUndefined
        {
            let range_1: *const vector_PatternItem = GetPatternItems();
            for item in rt::each(vector_PatternItem::begin(range_1).__i_, vector_PatternItem::end_const(range_1).__i_) {
                // fractionalSecondsDigits need to be added before timeZoneName
                if (*item).property == date_time_property::kTimeZoneName {
                    let fsd = FractionalSecondDigitsFromPattern(&raw const pattern);
                    if fsd > 0 {
                        let maybe_create_fractional_seconds_digits =
                            JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                                isolate,
                                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                                DirectHandle_Name::new_InternalizedString(
                                    FactoryBase_Factory::fractionalSecondDigits_string(
                                        factory as *mut FactoryBase_Factory,
                                    ),
                                ),
                                DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
                                    factory as *mut FactoryBase_Factory,
                                    fsd,
                                )),
                                Just_ShouldThrow_148(kDontThrow),
                            );
                    }
                }
                for pair in rt::each(
                    vector_PatternMap::begin_const(&raw const (*item).pairs).__i_,
                    vector_PatternMap::end_const(&raw const (*item).pairs).__i_,
                ) {
                    if string::find_i8_ptr_usize_const(&raw const pattern, (*pair).pattern, 0) != usize::MAX {
                        let maybe_create_property =
                            JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                                isolate,
                                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                                DirectHandle_Name::new_String_(GetPropertyString(factory, (*item).property)),
                                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                                    factory as *mut FactoryBase_Factory,
                                    (*pair).value,
                                    allocation_type::kYoung,
                                )),
                                Just_ShouldThrow_148(kDontThrow),
                            );
                        break;
                    }
                }
            }
        }
        // dateStyle
        if Self::date_style(date_time_format.op_arrow().op_arrow().op_arrow())
            != js_date_time_format_date_time_style::kUndefined
        {
            let maybe_create_date_style =
                JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                    isolate,
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::dateStyle_string(
                        factory as *mut FactoryBase_Factory,
                    )),
                    DirectHandle_Object::new_String__DirectHandle_String_(DateTimeStyleAsString(
                        isolate,
                        Self::date_style(date_time_format.op_arrow().op_arrow().op_arrow()),
                    )),
                    Just_ShouldThrow_148(kDontThrow),
                );
        }
        // timeStyle
        if Self::time_style(date_time_format.op_arrow().op_arrow().op_arrow())
            != js_date_time_format_date_time_style::kUndefined
        {
            let maybe_create_time_style =
                JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                    isolate,
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::timeStyle_string(
                        factory as *mut FactoryBase_Factory,
                    )),
                    DirectHandle_Object::new_String__DirectHandle_String_(DateTimeStyleAsString(
                        isolate,
                        Self::time_style(date_time_format.op_arrow().op_arrow().op_arrow()),
                    )),
                    Just_ShouldThrow_148(kDontThrow),
                );
        }
        MaybeDirectHandle_JSObject::new_JSObject_DirectHandle_JSObject(options)
    }
}

// https://tc39.es/ecma262/#sec-temporal-istemporalobject
pub unsafe fn IsTemporalObject(value: DirectHandle_Object) -> bool {
    // 1. If Type(value) is not Object, then
    if !IsJSReceiver(value.op_deref()) {
        // a. Return false.
        return false;
    }
    // 2. If value does not have an [[InitializedTemporalDate]],
    // [[InitializedTemporalTime]], [[InitializedTemporalDateTime]],
    // [[InitializedTemporalZonedDateTime]], [[InitializedTemporalYearMonth]],
    // [[InitializedTemporalMonthDay]], or [[InitializedTemporalInstant]] internal
    // slot, then
    if !IsJSTemporalPlainDate(value.op_deref())
        && !IsJSTemporalPlainTime(value.op_deref())
        && !IsJSTemporalPlainDateTime(value.op_deref())
        && !IsJSTemporalZonedDateTime(value.op_deref())
        && !IsJSTemporalPlainYearMonth(value.op_deref())
        && !IsJSTemporalPlainMonthDay(value.op_deref())
        && !IsJSTemporalInstant(value.op_deref())
    {
        // a. Return false.
        return false;
    }
    // 3. Return true.
    true
}

// https://tc39.es/ecma262/#sec-temporal-sametemporaltype
pub unsafe fn SameTemporalType(x: DirectHandle_Object, y: DirectHandle_Object) -> bool {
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
    if IsJSTemporalPlainDate(x.op_deref()) && !IsJSTemporalPlainDate(y.op_deref()) {
        return false;
    }
    // 3. If x has an [[InitializedTemporalTime]] internal slot and y does not,
    // return false.
    if IsJSTemporalPlainTime(x.op_deref()) && !IsJSTemporalPlainTime(y.op_deref()) {
        return false;
    }
    // 4. If x has an [[InitializedTemporalDateTime]] internal slot and y does
    // not, return false.
    if IsJSTemporalPlainDateTime(x.op_deref()) && !IsJSTemporalPlainDateTime(y.op_deref()) {
        return false;
    }
    // 5. If x has an [[InitializedTemporalZonedDateTime]] internal slot and y
    // does not, return false.
    if IsJSTemporalZonedDateTime(x.op_deref()) && !IsJSTemporalZonedDateTime(y.op_deref()) {
        return false;
    }
    // 6. If x has an [[InitializedTemporalYearMonth]] internal slot and y does
    // not, return false.
    if IsJSTemporalPlainYearMonth(x.op_deref()) && !IsJSTemporalPlainYearMonth(y.op_deref()) {
        return false;
    }
    // 7. If x has an [[InitializedTemporalMonthDay]] internal slot and y does
    // not, return false.
    if IsJSTemporalPlainMonthDay(x.op_deref()) && !IsJSTemporalPlainMonthDay(y.op_deref()) {
        return false;
    }
    // 8. If x has an [[InitializedTemporalInstant]] internal slot and y does not,
    // return false.
    if IsJSTemporalInstant(x.op_deref()) && !IsJSTemporalInstant(y.op_deref()) {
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
    let other_kind =
        string_view::__Cr_new_i8_ptr_1bb49(((**(this_1 as *const *const Calendar_vtable)).getType)(this_1));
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
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"buddhist".as_ptr(), __size_: 8 });
        }
        temporal_rs_AnyCalendarKind::Chinese => {
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"chinese".as_ptr(), __size_: 7 });
        }
        temporal_rs_AnyCalendarKind::Coptic => {
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"coptic".as_ptr(), __size_: 6 });
        }
        temporal_rs_AnyCalendarKind::Dangi => {
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"dangi".as_ptr(), __size_: 5 });
        }
        temporal_rs_AnyCalendarKind::Ethiopian => {
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"ethiopic".as_ptr(), __size_: 8 });
        }
        temporal_rs_AnyCalendarKind::EthiopianAmeteAlem => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                string_view { __data_: c"ethiopic-amete-alem".as_ptr(), __size_: 19 },
            ) || op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"ethioaa".as_ptr(), __size_: 7 });
        }
        temporal_rs_AnyCalendarKind::Gregorian => {
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"gregorian".as_ptr(), __size_: 9 });
        }
        temporal_rs_AnyCalendarKind::Hebrew => {
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"hebrew".as_ptr(), __size_: 6 });
        }
        temporal_rs_AnyCalendarKind::Indian => {
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"indian".as_ptr(), __size_: 6 });
        }
        temporal_rs_AnyCalendarKind::HijriTabularTypeIIFriday => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                string_view { __data_: c"islamic-civil".as_ptr(), __size_: 13 },
            ) || op_eq_i8_char_traits_i8_1(
                other_kind,
                string_view { __data_: c"islamicc".as_ptr(), __size_: 8 },
            ) || op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"islamic".as_ptr(), __size_: 7 });
        }
        temporal_rs_AnyCalendarKind::HijriTabularTypeIIThursday => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                string_view { __data_: c"islamic-tbla".as_ptr(), __size_: 12 },
            ) || op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"islamic".as_ptr(), __size_: 7 });
        }
        temporal_rs_AnyCalendarKind::HijriUmmAlQura => {
            return op_eq_i8_char_traits_i8_1(
                other_kind,
                string_view { __data_: c"islamic-umalqura".as_ptr(), __size_: 16 },
            ) || op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"islamic".as_ptr(), __size_: 7 });
        }
        temporal_rs_AnyCalendarKind::Iso => {
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"iso8601".as_ptr(), __size_: 7 });
        }
        temporal_rs_AnyCalendarKind::Japanese | temporal_rs_AnyCalendarKind::JapaneseExtended => {
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"japanese".as_ptr(), __size_: 8 });
        }
        temporal_rs_AnyCalendarKind::Persian => {
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"persian".as_ptr(), __size_: 7 });
        }
        temporal_rs_AnyCalendarKind::Roc => {
            return op_eq_i8_char_traits_i8_1(other_kind, string_view { __data_: c"roc".as_ptr(), __size_: 3 });
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalinstant
pub unsafe fn HandleDateTimeTemporalInstant(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    instant: DirectHandle_JSTemporalInstant,
    method_name: *const i8,
) -> Maybe_DateTimeValueRecord {
    let no_gc = DisallowGarbageCollection::new();
    let milliseconds = Instant::epoch_milliseconds(CppGCManaged_Instant::raw(
        JSTemporalInstant::instant(instant.op_arrow().op_arrow().op_arrow()).op_arrow(),
        no_gc,
    )) as f64;
    Just_DateTimeValueRecord_148(DateTimeValueRecord {
        epoch_milliseconds: milliseconds,
        kind: pattern_kind::kInstant,
        is_plain: false,
    })
}

// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalyearmonth
// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalmonthday
// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldatetime
// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldate
// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaltime
pub unsafe fn HandleDateTimeTemporalGeneric_JSTemporalPlainDate(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    kind: PatternKind,
    temporal: DirectHandle_JSTemporalPlainDate,
) -> Maybe_DateTimeValueRecord {
    let mut icu_date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Calendar::kind(PlainDate::calendar(CppGCManaged_PlainDate_Ptr::op_arrow(
        &mut rt::scoped(JSTemporalPlainDate::wrapped_rust(temporal.op_arrow().op_arrow().op_arrow())).0,
    )));
    let mut throw_mismatch_calendar: bool =
        !CalendarEquals(calendar_kind, Managed_SimpleDateFormat_Ptr::op_deref(&raw mut icu_date_format));
    throw_mismatch_calendar &= calendar_kind.to_Value() as i32 != temporal_rs_AnyCalendarKind::Iso as i32;
    if throw_mismatch_calendar {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kMismatchedCalendars)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    let mut epoch_milliseconds: isize = 0;
    if !Maybe_isize::To(
        &JSTemporalPlainDate::GetEpochMillisecondsForUtc(temporal.op_arrow().op_arrow().op_arrow(), isolate),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    Just_DateTimeValueRecord_148(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

pub unsafe fn HandleDateTimeTemporalGeneric_JSTemporalPlainDateTime(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    kind: PatternKind,
    temporal: DirectHandle_JSTemporalPlainDateTime,
) -> Maybe_DateTimeValueRecord {
    let mut icu_date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Calendar::kind(PlainDateTime::calendar(CppGCManaged_PlainDateTime_Ptr::op_arrow(
        &mut rt::scoped(JSTemporalPlainDateTime::wrapped_rust(temporal.op_arrow().op_arrow().op_arrow())).0,
    )));
    let mut throw_mismatch_calendar: bool =
        !CalendarEquals(calendar_kind, Managed_SimpleDateFormat_Ptr::op_deref(&raw mut icu_date_format));
    throw_mismatch_calendar &= calendar_kind.to_Value() as i32 != temporal_rs_AnyCalendarKind::Iso as i32;
    if throw_mismatch_calendar {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kMismatchedCalendars)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    let mut epoch_milliseconds: isize = 0;
    if !Maybe_isize::To(
        &JSTemporalPlainDateTime::GetEpochMillisecondsForUtc(temporal.op_arrow().op_arrow().op_arrow(), isolate),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    Just_DateTimeValueRecord_148(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

pub unsafe fn HandleDateTimeTemporalGeneric_JSTemporalPlainMonthDay(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    kind: PatternKind,
    temporal: DirectHandle_JSTemporalPlainMonthDay,
) -> Maybe_DateTimeValueRecord {
    let mut icu_date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Calendar::kind(PlainMonthDay::calendar(CppGCManaged_PlainMonthDay_Ptr::op_arrow(
        &mut rt::scoped(JSTemporalPlainMonthDay::wrapped_rust(temporal.op_arrow().op_arrow().op_arrow())).0,
    )));
    let throw_mismatch_calendar: bool =
        !CalendarEquals(calendar_kind, Managed_SimpleDateFormat_Ptr::op_deref(&raw mut icu_date_format));
    if throw_mismatch_calendar {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kMismatchedCalendars)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    let mut epoch_milliseconds: isize = 0;
    if !Maybe_isize::To(
        &JSTemporalPlainMonthDay::GetEpochMillisecondsForUtc(temporal.op_arrow().op_arrow().op_arrow(), isolate),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    Just_DateTimeValueRecord_148(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

pub unsafe fn HandleDateTimeTemporalGeneric_JSTemporalPlainTime(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    kind: PatternKind,
    temporal: DirectHandle_JSTemporalPlainTime,
) -> Maybe_DateTimeValueRecord {
    let mut icu_date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // Onlt perform this check for calendared types (not Time)
    let mut epoch_milliseconds: isize = 0;
    if !Maybe_isize::To(
        &JSTemporalPlainTime::GetEpochMillisecondsForUtc(temporal.op_arrow().op_arrow().op_arrow(), isolate),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    Just_DateTimeValueRecord_148(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

pub unsafe fn HandleDateTimeTemporalGeneric_JSTemporalPlainYearMonth(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    kind: PatternKind,
    temporal: DirectHandle_JSTemporalPlainYearMonth,
) -> Maybe_DateTimeValueRecord {
    let mut icu_date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Calendar::kind(PlainYearMonth::calendar(CppGCManaged_PlainYearMonth_Ptr::op_arrow(
        &mut rt::scoped(JSTemporalPlainYearMonth::wrapped_rust(temporal.op_arrow().op_arrow().op_arrow())).0,
    )));
    let throw_mismatch_calendar: bool =
        !CalendarEquals(calendar_kind, Managed_SimpleDateFormat_Ptr::op_deref(&raw mut icu_date_format));
    if throw_mismatch_calendar {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kMismatchedCalendars)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    let mut epoch_milliseconds: isize = 0;
    if !Maybe_isize::To(
        &JSTemporalPlainYearMonth::GetEpochMillisecondsForUtc(temporal.op_arrow().op_arrow().op_arrow(), isolate),
        &raw mut epoch_milliseconds,
    ) {
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    Just_DateTimeValueRecord_148(DateTimeValueRecord {
        epoch_milliseconds: epoch_milliseconds as f64,
        kind,
        is_plain: true,
    })
}

// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalyearmonth
pub unsafe fn HandleDateTimeTemporalYearMonth(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    temporal_year_month: DirectHandle_JSTemporalPlainYearMonth,
    method_name: *const i8,
) -> Maybe_DateTimeValueRecord {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe_DateTimeValueRecord::To(
        &HandleDateTimeTemporalGeneric_JSTemporalPlainYearMonth(
            isolate,
            date_time_format,
            pattern_kind::kPlainYearMonth,
            temporal_year_month,
        ),
        &raw mut res,
    ) {
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainYearMonthFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainYearMonthFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if JSDateTimeFormat::date_style(date_time_format.op_arrow().op_arrow().op_arrow())
        == js_date_time_format_date_time_style::kUndefined
        && JSDateTimeFormat::time_style(date_time_format.op_arrow().op_arrow().op_arrow())
            != js_date_time_format_date_time_style::kUndefined
    {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_3a99(
                    Isolate::factory(isolate__),
                    message_template::kInvalidArgumentForTemporal,
                    temporal_year_month,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    Just_DateTimeValueRecord(res)
}

// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalmonthday
pub unsafe fn HandleDateTimeTemporalMonthDay(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    temporal_month_day: DirectHandle_JSTemporalPlainMonthDay,
    method_name: *const i8,
) -> Maybe_DateTimeValueRecord {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe_DateTimeValueRecord::To(
        &HandleDateTimeTemporalGeneric_JSTemporalPlainMonthDay(
            isolate,
            date_time_format,
            pattern_kind::kPlainMonthDay,
            temporal_month_day,
        ),
        &raw mut res,
    ) {
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainMonthDayFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainMonthDayFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if JSDateTimeFormat::date_style(date_time_format.op_arrow().op_arrow().op_arrow())
        == js_date_time_format_date_time_style::kUndefined
        && JSDateTimeFormat::time_style(date_time_format.op_arrow().op_arrow().op_arrow())
            != js_date_time_format_date_time_style::kUndefined
    {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_2125(
                    Isolate::factory(isolate__),
                    message_template::kInvalidArgumentForTemporal,
                    temporal_month_day,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    Just_DateTimeValueRecord(res)
}

// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldatetime
pub unsafe fn HandleDateTimeTemporalDateTime(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    date_time: DirectHandle_JSTemporalPlainDateTime,
    method_name: *const i8,
) -> Maybe_DateTimeValueRecord {
    HandleDateTimeTemporalGeneric_JSTemporalPlainDateTime(
        isolate,
        date_time_format,
        pattern_kind::kPlainDateTime,
        date_time,
    )
}

// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldate
pub unsafe fn HandleDateTimeTemporalDate(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    temporal_date: DirectHandle_JSTemporalPlainDate,
    method_name: *const i8,
) -> Maybe_DateTimeValueRecord {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe_DateTimeValueRecord::To(
        &HandleDateTimeTemporalGeneric_JSTemporalPlainDate(
            isolate,
            date_time_format,
            pattern_kind::kPlainDate,
            temporal_date,
        ),
        &raw mut res,
    ) {
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainDateFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if JSDateTimeFormat::date_style(date_time_format.op_arrow().op_arrow().op_arrow())
        == js_date_time_format_date_time_style::kUndefined
        && JSDateTimeFormat::time_style(date_time_format.op_arrow().op_arrow().op_arrow())
            != js_date_time_format_date_time_style::kUndefined
    {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_JSTemporalPlainDate(
                    Isolate::factory(isolate__),
                    message_template::kInvalidArgumentForTemporal,
                    temporal_date,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    Just_DateTimeValueRecord(res)
}

// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaltime
pub unsafe fn HandleDateTimeTemporalTime(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    temporal_time: DirectHandle_JSTemporalPlainTime,
    method_name: *const i8,
) -> Maybe_DateTimeValueRecord {
    let mut res = rt::room!(DateTimeValueRecord);
    if !Maybe_DateTimeValueRecord::To(
        &HandleDateTimeTemporalGeneric_JSTemporalPlainTime(
            isolate,
            date_time_format,
            pattern_kind::kPlainTime,
            temporal_time,
        ),
        &raw mut res,
    ) {
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainTimeFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainTimeFormat]] is null when timeStyle is undefined and
    // dateStyle is not undefined.
    if JSDateTimeFormat::date_style(date_time_format.op_arrow().op_arrow().op_arrow())
        != js_date_time_format_date_time_style::kUndefined
        && JSDateTimeFormat::time_style(date_time_format.op_arrow().op_arrow().op_arrow())
            == js_date_time_format_date_time_style::kUndefined
    {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_JSTemporalPlainTime(
                    Isolate::factory(isolate__),
                    message_template::kInvalidArgumentForTemporal,
                    temporal_time,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    Just_DateTimeValueRecord(res)
}

// https://tc39.es/ecma262/#sec-temporal-handledatetimeothers
pub unsafe fn HandleDateTimeOthers(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    mut x_obj: DirectHandle_Object,
    method_name: *const i8,
) -> Maybe_DateTimeValueRecord {
    // 4. If x is undefined, then
    let mut x = 0.0f64;
    if IsUndefined(x_obj.op_deref()) {
        // a. Set x to ! Call(%Date.now%, undefined).
        x = JSDate::CurrentTimeValue(isolate) as f64;
    } else {
        if !Object::ToNumber_Object_DirectHandle(isolate, x_obj).To_Object(&raw mut x_obj) {
            return Maybe_DateTimeValueRecord::new(kNullMaybe);
        }
        x = Object::NumberValue_Tagged_Object(x_obj.op_deref());
    }
    // 6. Set x to TimeClip(x).
    // 7. If x is NaN, throw a RangeError exception.
    if !DateCache::TryTimeClip(&raw mut x) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidTimeValue)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
    }
    // 9. Return the Record { [[pattern]]: pattern, [[rangePatterns]]:
    // rangePatterns, [[epochNanoseconds]]: epochNanoseconds }.
    Just_DateTimeValueRecord_148(DateTimeValueRecord {
        epoch_milliseconds: x,
        kind: pattern_kind::kDate,
        is_plain: false,
    })
}

// https://tc39.es/ecma262/#sec-temporal-handledatetimevalue
// We further transform the returned value in HandleDateTimeValue
pub unsafe fn HandleDateTimeValue(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    x: DirectHandle_Object,
    method_name: *const i8,
) -> Maybe_DateTimeValueRecord {
    if IsTemporalObject(x) {
        // a. If x has an [[InitializedTemporalDate]] internal slot, then
        if IsJSTemporalPlainDate(x.op_deref()) {
            // i. Return ? HandleDateTimeTemporalDate(dateTimeFormat, x).
            return HandleDateTimeTemporalDate(
                isolate,
                date_time_format,
                Cast_7898(x, SourceLocation::CurrentIfDebug()),
                method_name,
            );
        }
        // b. If x has an [[InitializedTemporalYearMonth]] internal slot, then
        if IsJSTemporalPlainYearMonth(x.op_deref()) {
            // i. Return ? HandleDateTimeTemporalYearMonth(dateTimeFormat, x).
            return HandleDateTimeTemporalYearMonth(
                isolate,
                date_time_format,
                Cast_fc90(x, SourceLocation::CurrentIfDebug()),
                method_name,
            );
        }
        // c. If x has an [[InitializedTemporalMonthDay]] internal slot, then
        if IsJSTemporalPlainMonthDay(x.op_deref()) {
            // i. Return ? HandleDateTimeTemporalMonthDay(dateTimeFormat, x).
            return HandleDateTimeTemporalMonthDay(
                isolate,
                date_time_format,
                Cast_6522(x, SourceLocation::CurrentIfDebug()),
                method_name,
            );
        }
        // d. If x has an [[InitializedTemporalTime]] internal slot, then
        if IsJSTemporalPlainTime(x.op_deref()) {
            // i. Return ? HandleDateTimeTemporalTime(dateTimeFormat, x).
            return HandleDateTimeTemporalTime(
                isolate,
                date_time_format,
                Cast_08e6(x, SourceLocation::CurrentIfDebug()),
                method_name,
            );
        }
        // e. If x has an [[InitializedTemporalDateTime]] internal slot, then
        if IsJSTemporalPlainDateTime(x.op_deref()) {
            // i. Return ? HandleDateTimeTemporalDateTime(dateTimeFormat, x).
            return HandleDateTimeTemporalDateTime(
                isolate,
                date_time_format,
                Cast_ae1d(x, SourceLocation::CurrentIfDebug()),
                method_name,
            );
        }
        // f. If x has an [[InitializedTemporalInstant]] internal slot, then
        if IsJSTemporalInstant(x.op_deref()) {
            // i. Return ? HandleDateTimeTemporalInstant(dateTimeFormat, x).
            return HandleDateTimeTemporalInstant(
                isolate,
                date_time_format,
                Cast_05e8(x, SourceLocation::CurrentIfDebug()),
                method_name,
            );
        }
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate__),
                    message_template::kInvalidArgumentForTemporal,
                    x,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_DateTimeValueRecord::new(kNullMaybe);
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

// https://tc39.es/proposal-temporal/#sec-adjustdatetimestyleformat
pub unsafe fn AdjustDateTimeStyleFormat(
    ret: *mut UnicodeString,
    input: *const UnicodeString,
    allowed_options: *const set_u16,
) {
    let mut allowed = rt::room!(set_u16);
    set_u16::ctor_set_u16_ref(&raw mut allowed, allowed_options);
    let _allowed = rt::guard(&raw mut allowed);
    let mut begin_1 = set_u16::begin_const(allowed_options);
    let end_1 = set_u16::end_const(allowed_options);
    while op_ne___tree_const_iterator_u16_c121_ref(begin_1, end_1) {
        let ch = *__tree_const_iterator_u16_c121::op_deref(&raw const begin_1) as i32;
        let mut also = EquivalentSkeletonChar(ch as u16);
        if also != 0 {
            set_u16::emplace_u16_ref(&raw mut allowed, &raw mut also);
        }
        __tree_const_iterator_u16_c121::op_inc(&raw mut begin_1);
    }
    UnicodeString::ctor(ret);
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    while i < UnicodeString::length(input) {
        let ch = UnicodeString::charAt(input, i);
        if set_u16::count(&raw const allowed, &raw const ch) > 0 {
            UnicodeString::append(ret, ch);
        }
        i = i.wrapping_add(1);
    }
    _result.forget();
}

// This helper function handles Supported fields and Default fields in Table 16
// ( #table-temporal-patterns ).  It remove all the fields not stated in keep
// from input, and add the fields in add_default if a skeleton in the same
// category is in the input, with considering the equivalent.
// For example, if input is "yyyyMMhm", keep is {y,M,d} and add_default is
// {y,M,d}, the output will be "yyyyMMd". For example, if input is
// "yyyyMMhmOOOO", keep is {h,m,s,z,O,v} and add_default is {h,m,s}, then the
// output will be "hmOOOOs". The meaning of the skeleton letters is stated in
// UTS35
// https://www.unicode.org/reports/tr35/tr35-dates.html#table-date-field-symbol-table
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
    rt::large!(format_options, UnicodeString);
    UnicodeString::ctor(format_options);
    let _format_options = rt::guard(format_options);
    // 11. If inherit is all, then
    if inherit as i32 == kAll as i32 {
        // a. Let formatOptions be a copy of options.
        icu_78_op_assign_UnicodeString_ref_5ecf9(format_options, options);
    } else {
        //  a. Let formatOptions be a new Record.
        // b. If required is one of date, year-month, or any, then
        if era_op as i32 == kCopyEra as i32 {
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
        if hour_cycle_op as i32 == kCopyHourCycle as i32 {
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
    let any_present: bool = BitField_bool_3_1::decode(explicit_components_in_options as u32)
        || BitField_bool_1_1::decode(explicit_components_in_options as u32)
        || BitField_bool_2_1::decode(explicit_components_in_options as u32)
        || BitField_bool_4_1::decode(explicit_components_in_options as u32)
        || BitField_bool_5_1::decode(explicit_components_in_options as u32)
        || BitField_bool_6_1::decode(explicit_components_in_options as u32)
        || BitField_bool_7_1::decode(explicit_components_in_options as u32)
        || BitField_bool_8_1::decode(explicit_components_in_options as u32)
        || BitField_bool_10_1::decode(explicit_components_in_options as u32);
    rt::large!(result, UnicodeString);
    UnicodeString::ctor(result);
    let _result = rt::guard(result);
    // 15. Let needDefaults be true.
    let mut need_defaults: bool = true;
    let mut to_be_added = rt::room!(set_u16);
    set_u16::ctor_set_u16_ref(&raw mut to_be_added, defaults_options);
    let _to_be_added = rt::guard(&raw mut to_be_added);
    // 16. For each property name prop of requiredOptions, do
    //  a. Let value be options.[[<prop>]].
    //  b. If value is not undefined, then
    let mut last_ch: u16 = 0;
    let mut i: i32 = 0;
    while i < UnicodeString::length(options) {
        let ch = UnicodeString::charAt(options, i);
        if op_ne___tree_const_iterator_u16_c121_ref(
            set_u16::find_const(required_options, &raw const ch),
            set_u16::end_const(required_options),
        ) {
            set_u16::erase(&raw mut to_be_added, &raw const ch);
            let also = EquivalentSkeletonChar(ch);
            if also != 0 {
                set_u16::erase(&raw mut to_be_added, &raw const also);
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
        if any_present && inherit as i32 == kRelevant as i32 {
            icu_78_ctor_i8_ptr_e511e(ret, rt::EMPTY.as_ptr());
            return;
        }
        // b. For each property name prop of defaultOptions, do
        // i. Set formatOptions.[[<prop>]] to "numeric".
        let mut it = set_u16::begin(&raw mut to_be_added);
        while op_ne___tree_const_iterator_u16_c121_ref(it, set_u16::end(&raw mut to_be_added)) {
            UnicodeString::append(format_options, *__tree_const_iterator_u16_c121::op_deref(&raw const it));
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
    if BitField_bool_3_1::decode(components as u32) {
        set_u16::insert(ret, &mut (b'E' as u16));
        set_u16::insert(ret, &mut (b'c' as u16));
    }
    if BitField_bool_0_1::decode(components as u32) {
        set_u16::insert(ret, &mut (b'G' as u16));
    }
    if BitField_bool_1_1::decode(components as u32) {
        set_u16::insert(ret, &mut (b'y' as u16));
        set_u16::insert(ret, &mut (b'r' as u16));
        set_u16::insert(ret, &mut (b'U' as u16));
        set_u16::insert(ret, &mut (b'G' as u16));
    }
    if BitField_bool_2_1::decode(components as u32) {
        set_u16::insert(ret, &mut (b'M' as u16));
        set_u16::insert(ret, &mut (b'L' as u16));
    }
    if BitField_bool_4_1::decode(components as u32) {
        set_u16::insert(ret, &mut (b'd' as u16));
    }
    if BitField_bool_5_1::decode(components as u32) {
        set_u16::insert(ret, &mut (b'B' as u16));
        set_u16::insert(ret, &mut (b'b' as u16));
    }
    if BitField_bool_6_1::decode(components as u32) {
        set_u16::insert(ret, &mut (b'H' as u16));
        set_u16::insert(ret, &mut (b'h' as u16));
        set_u16::insert(ret, &mut (b'K' as u16));
        set_u16::insert(ret, &mut (b'k' as u16));
    }
    if BitField_bool_7_1::decode(components as u32) {
        set_u16::insert(ret, &mut (b'm' as u16));
    }
    if BitField_bool_8_1::decode(components as u32) {
        set_u16::insert(ret, &mut (b's' as u16));
    }
    if BitField_bool_9_1::decode(components as u32) {
        set_u16::insert(ret, &mut (b'z' as u16));
        set_u16::insert(ret, &mut (b'O' as u16));
        set_u16::insert(ret, &mut (b'v' as u16));
    }
    if BitField_bool_10_1::decode(components as u32) {
        set_u16::insert(ret, &mut (b'S' as u16));
    }
    _result.forget();
}

pub unsafe fn OrigionalOptions(
    ret: *mut UnicodeString,
    best_format: *const UnicodeString,
    explicit_components_in_options: i32,
) {
    let mut keep = rt::room!(set_u16);
    ExplicitComponentsSet(&raw mut keep, explicit_components_in_options);
    let _keep = rt::guard(&raw mut keep);
    UnicodeString::ctor(ret);
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    while i < UnicodeString::length(best_format) {
        let ch = UnicodeString::charAt(best_format, i);
        if op_ne___tree_const_iterator_u16_c121_ref(
            set_u16::find(&raw mut keep, &raw const ch),
            set_u16::end(&raw mut keep),
        ) {
            UnicodeString::append(ret, ch);
        }
        i = i.wrapping_add(1);
    }
    _result.forget();
}

// This function implement the logic in both
// AdjustDateTimeStyleFormat
// https://tc39.es/proposal-temporal/#sec-adjustdatetimestyleformat
// and GetDateTimeFormat
// https://tc39.es/proposal-temporal/#sec-getdatetimeformat
// and step 45 and 46 of
// https://tc39.es/proposal-temporal/#sec-createdatetimeformat
pub unsafe fn GetSkeletonForPatternKind(
    ret: *mut UnicodeString,
    best_format: *const UnicodeString,
    explicit_components_in_options: i32,
    kind: PatternKind,
    date_style: JSDateTimeFormat_DateTimeStyle,
    time_style: JSDateTimeFormat_DateTimeStyle,
    has_to_locale_string_time_zone: bool,
) {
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
                {
                    let mut t_2 = rt::room!([u16; 9]);
                    rt::temp!(t_1, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_1.p(),
                        initializer_list_u16 {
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
                        rt::zeroed!(less_u16),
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
                {
                    let mut t_4 = rt::room!([u16; 6]);
                    rt::temp!(t_3, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_3.p(),
                        initializer_list_u16 {
                            __begin_: {
                                t_4 = [b'G' as u16, b'y' as u16, b'r' as u16, b'U' as u16, b'M' as u16, b'L' as u16];
                                &raw const t_4
                            } as *const u16,
                            __size_: 6,
                        },
                        rt::zeroed!(less_u16),
                    );
                    AdjustDateTimeStyleFormat(ret, best_format, t_3.live());
                }
                return;
            }
            if kind == pattern_kind::kPlainMonthDay {
                // iii. Set dateTimeFormat.[[TemporalPlainMonthDayFormat]] to
                // AdjustDateTimeStyleFormat(formats, bestFormat, formatMatcher, «
                // [[month]], [[day]] »).
                {
                    let mut t_6 = rt::room!([u16; 3]);
                    rt::temp!(t_5, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_5.p(),
                        initializer_list_u16 {
                            __begin_: {
                                t_6 = [b'M' as u16, b'L' as u16, b'd' as u16];
                                &raw const t_6
                            } as *const u16,
                            __size_: 3,
                        },
                        rt::zeroed!(less_u16),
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
                {
                    let mut t_8 = rt::room!([u16; 11]);
                    rt::temp!(t_7, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_7.p(),
                        initializer_list_u16 {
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
                        rt::zeroed!(less_u16),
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
                {
                    let mut t_10 = rt::room!([u16; 20]);
                    rt::temp!(t_9, set_u16);
                    set_u16::ctor_initializer_list_u16(
                        t_9.p(),
                        initializer_list_u16 {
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
                        rt::zeroed!(less_u16),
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
        rt::large!(options, UnicodeString);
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
                        rt::zeroed!(less_u16),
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
                                rt::zeroed!(less_u16),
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
                        rt::zeroed!(less_u16),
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
                                rt::zeroed!(less_u16),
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
                        rt::zeroed!(less_u16),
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
                                rt::zeroed!(less_u16),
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
                        rt::zeroed!(less_u16),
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
                                rt::zeroed!(less_u16),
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
                        rt::zeroed!(less_u16),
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
                                rt::zeroed!(less_u16),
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
                            rt::zeroed!(less_u16),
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
                                    rt::zeroed!(less_u16),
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
                            rt::zeroed!(less_u16),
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
                                    rt::zeroed!(less_u16),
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

// 5. Else,
//    a. Assert: required is any.
//    b. Let requiredOptions be « "weekday", "year", "month", "day",
//    "dayPeriod", "hour", "minute", "second", "fractionalSecondDigits" ».
pub static GetSkeletonForPatternKind_kRequiredAny: rt::Const<initializer_list_u16> =
    rt::Const::new(initializer_list_u16 {
        __begin_: GetSkeletonForPatternKind_kRequiredAny_value.p() as *const u16,
        __size_: 20,
    });

pub static GetSkeletonForPatternKind_kRequiredAny_value: rt::Const<[u16; 20]> =
    rt::Const::new(rt::utf16("EcGyrUMLdhHkKjmsBbaS"));

// 10. Else,
//     a. Assert: defaults is zoned-date-time or all.
//     b. Let defaultOptions be « "year", "month", "day", "hour", "minute",
//     "second" ».
pub static GetSkeletonForPatternKind_kDefaultsAll: rt::Const<initializer_list_u16> =
    rt::Const::new(initializer_list_u16 {
        __begin_: GetSkeletonForPatternKind_kDefaultsAll_value.p() as *const u16,
        __size_: 6,
    });

pub static GetSkeletonForPatternKind_kDefaultsAll_value: rt::Const<[u16; 6]> = rt::Const::new(rt::utf16("yMdjms"));

// 1. If required is date, then
// a. Let requiredOptions be « "weekday", "year", "month", "day" ».
// const std::set<char16_t> kRequireddate({{'E', 'c', 'G', 'y', 'M',
// 'L', 'd'}});
pub static GetSkeletonForPatternKind_kRequiredDate: rt::Const<initializer_list_u16> =
    rt::Const::new(initializer_list_u16 {
        __begin_: GetSkeletonForPatternKind_kRequiredDate_value.p() as *const u16,
        __size_: 9,
    });

pub static GetSkeletonForPatternKind_kRequiredDate_value: rt::Const<[u16; 9]> = rt::Const::new(rt::utf16("EcGyrUMLd"));

// 6. If defaults is date, then
//   a. Let defaultOptions be « "year", "month", "day" ».
pub static GetSkeletonForPatternKind_kDefaultsDate: rt::Const<initializer_list_u16> =
    rt::Const::new(initializer_list_u16 {
        __begin_: GetSkeletonForPatternKind_kDefaultsDate_value.p() as *const u16,
        __size_: 3,
    });

pub static GetSkeletonForPatternKind_kDefaultsDate_value: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("yMd"));

// 3. Else if required is year-month, then
//    a. Let requiredOptions be « "year", "month" ».
pub static GetSkeletonForPatternKind_kRequiredYearMonth: rt::Const<initializer_list_u16> =
    rt::Const::new(initializer_list_u16 {
        __begin_: GetSkeletonForPatternKind_kRequiredYearMonth_value.p() as *const u16,
        __size_: 6,
    });

pub static GetSkeletonForPatternKind_kRequiredYearMonth_value: rt::Const<[u16; 6]> =
    rt::Const::new(rt::utf16("GyrUML"));

// 8. Else if defaults is year-month, then
//    a. Let defaultOptions be « "year", "month" ».
pub static GetSkeletonForPatternKind_kDefaultsYearMonth: rt::Const<initializer_list_u16> =
    rt::Const::new(initializer_list_u16 {
        __begin_: GetSkeletonForPatternKind_kDefaultsYearMonth_value.p() as *const u16,
        __size_: 2,
    });

pub static GetSkeletonForPatternKind_kDefaultsYearMonth_value: rt::Const<[u16; 2]> = rt::Const::new(rt::utf16("yM"));

// 4. Else if required is month-day, then
//    a. Let requiredOptions be « "month", "day" ».
pub static GetSkeletonForPatternKind_kRequiredMonthDay: rt::Const<initializer_list_u16> =
    rt::Const::new(initializer_list_u16 {
        __begin_: GetSkeletonForPatternKind_kRequiredMonthDay_value.p() as *const u16,
        __size_: 3,
    });

pub static GetSkeletonForPatternKind_kRequiredMonthDay_value: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("MLd"));

// 9. Else if defaults is month-day, then
//    a. Let defaultOptions be « "month", "day" ».
pub static GetSkeletonForPatternKind_kDefaultsMonthDay: rt::Const<initializer_list_u16> =
    rt::Const::new(initializer_list_u16 {
        __begin_: GetSkeletonForPatternKind_kDefaultsMonthDay_value.p() as *const u16,
        __size_: 2,
    });

pub static GetSkeletonForPatternKind_kDefaultsMonthDay_value: rt::Const<[u16; 2]> = rt::Const::new(rt::utf16("Md"));

// 2. Else if required is time, then
// a. Let requiredOptions be « "dayPeriod", "hour", "minute", "second",
// "fractionalSecondDigits" ».
pub static GetSkeletonForPatternKind_kRequiredTime: rt::Const<initializer_list_u16> =
    rt::Const::new(initializer_list_u16 {
        __begin_: GetSkeletonForPatternKind_kRequiredTime_value.p() as *const u16,
        __size_: 11,
    });

pub static GetSkeletonForPatternKind_kRequiredTime_value: rt::Const<[u16; 11]> =
    rt::Const::new(rt::utf16("hHkKjmsBbaS"));

// 7. Else if defaults is time, then
//    a. Let defaultOptions be « "hour", "minute", "second" ».
pub static GetSkeletonForPatternKind_kDefaultsTime: rt::Const<initializer_list_u16> =
    rt::Const::new(initializer_list_u16 {
        __begin_: GetSkeletonForPatternKind_kDefaultsTime_value.p() as *const u16,
        __size_: 3,
    });

pub static GetSkeletonForPatternKind_kDefaultsTime_value: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("jms"));

pub unsafe fn SkeletonFromDateFormat(ret: *mut UnicodeString, icu_date_format: *const SimpleDateFormat) {
    rt::large!(pattern, UnicodeString);
    UnicodeString::ctor(pattern);
    let _pattern = rt::guard(pattern);
    icu_78_op_assign_UnicodeString_ref_5ecf9(
        pattern,
        ((**(icu_date_format as *const *const SimpleDateFormat_vtable)).toPattern)(icu_date_format, pattern),
    );
    let mut status: UErrorCode = U_ZERO_ERROR;
    staticGetSkeleton(ret, pattern, &raw mut status);
    let _skeleton = rt::guard(ret);
    _skeleton.forget();
}

pub unsafe fn GetSimpleDateTimeForTemporal(
    date_format: *const SimpleDateFormat,
    explicit_components_in_options: i32,
    kind: PatternKind,
    date_style: JSDateTimeFormat_DateTimeStyle,
    time_style: JSDateTimeFormat_DateTimeStyle,
    has_to_locale_string_time_zone: bool,
) -> unique_ptr_SimpleDateFormat {
    rt::large!(original_skeleton, UnicodeString);
    SkeletonFromDateFormat(original_skeleton, date_format);
    let _original_skeleton = rt::guard(original_skeleton);
    rt::large!(skeleton, UnicodeString);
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
        return unique_ptr_SimpleDateFormat::new_ccf4(std::ptr::null_mut::<rt::c_void>());
    }
    if UnicodeString::op_eq(skeleton, original_skeleton) {
        return unique_ptr_SimpleDateFormat::new_eaaf(
            ((**(date_format as *const *const SimpleDateFormat_vtable)).clone)(date_format)
        );
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut result = unique_ptr_SimpleDateFormat::new_eaaf(createInstanceForSkeleton(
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
    _result.forget();
    result
}

pub unsafe fn ReplaceUnicodeSpaces(ret: *mut UnicodeString, string: *mut UnicodeString) {
    // Revert ICU 72 change that introduced U+202F instead of U+0020
    // to separate time from AM/PM. See https://crbug.com/1414292.
    //
    // Revert ICU 78 change that inroduced U+2009 instead of U+0020
    // to separate date and time in "zh" locales.
    {
        rt::large_temp!(t_1, UnicodeString);
        rt::large_temp!(t_2, UnicodeString);
        rt::large_temp!(t_3, UnicodeString);
        rt::large_temp!(t_4, UnicodeString);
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
    ret: *mut optional_UnicodeString,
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
        *ret = optional_UnicodeString::new(nullopt);
        return;
    }
    rt::large!(result, UnicodeString);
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
            *ret = optional_UnicodeString::new(nullopt);
            return;
        }
        {
            rt::large_temp!(t_1, UnicodeString);
            ReplaceUnicodeSpaces(t_1.p(), result);
            icu_78_op_assign_UnicodeString_ref_c40d1(result, t_1.live())
        };
        optional_UnicodeString::ctor_UnicodeString_0(ret, result);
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
    if op_eq_SimpleDateFormat_2231(pattern, std::ptr::null_mut::<rt::c_void>()) {
        *ret = optional_UnicodeString::new(nullopt);
        return;
    }
    let this_2 = ((**(date_format as *const *const DateFormat_vtable)).getCalendar)(date_format as *const DateFormat);
    let mut datetime = unique_ptr_Calendar::new_default_delete_Calendar_0_Calendar_ptr(((**(this_2
        as *const *const Calendar_vtable))
        .clone)(this_2));
    let _datetime = rt::guard(&raw mut datetime);
    crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar::setTime(
        datetime.op_arrow(),
        time_in_milliseconds,
        status,
    );
    if is_plain {
        setTimeZone(datetime.op_arrow(), getGMT());
    }
    let this_3 = pattern.op_arrow() as *const SimpleDateFormat;
    ((**(this_3 as *const *const SimpleDateFormat_vtable)).format_4)(
        this_3,
        datetime.op_deref_Calendar_ptr_0(),
        result,
        fp_iter,
        status,
    );
    if U_FAILURE(*status) != 0 {
        *ret = optional_UnicodeString::new(nullopt);
        return;
    }
    {
        rt::large_temp!(t_4, UnicodeString);
        ReplaceUnicodeSpaces(t_4.p(), result);
        icu_78_op_assign_UnicodeString_ref_c40d1(result, t_4.live())
    };
    optional_UnicodeString::ctor_UnicodeString_0(ret, result);
}

// https://tc39.es/ecma402/#sec-formatdatetime
// FormatDateTime( dateTimeFormat, x )
pub unsafe fn FormatDateTime(
    isolate: *mut Isolate,
    date_format: *const SimpleDateFormat,
    mut x: f64,
) -> MaybeDirectHandle_String_ {
    if !DateCache::TryTimeClip(&raw mut x) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidTimeValue)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    rt::large!(result, UnicodeString);
    UnicodeString::ctor(result);
    let _result = rt::guard(result);
    format(date_format as *const DateFormat, x, result);
    if strcmp((*v8_flags.p()).icu_datetime_compat_lang.to_i8_ptr(), c"*".as_ptr()) == 0
        || strcmp((*v8_flags.p()).icu_datetime_compat_lang.to_i8_ptr(), getLanguage(getSmpFmtLocale(date_format))) == 0
    {
        // Revert ICU 72 change that introduced U+202F instead of U+0020
        // to separate time from AM/PM. See https://crbug.com/1414292.
        {
            rt::large_temp!(t_1, UnicodeString);
            ReplaceUnicodeSpaces(t_1.p(), result);
            icu_78_op_assign_UnicodeString_ref_c40d1(result, t_1.live())
        };
    }
    MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Intl::ToString(isolate, result))
}

pub unsafe fn FormatMillisecondsByKindToString(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    value: DirectHandle_Object,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
) -> MaybeDirectHandle_String_ {
    let mut icu_date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(result, optional_UnicodeString);
    CallICUFormat(
        result,
        Managed_SimpleDateFormat_Ptr::op_deref(&raw mut icu_date_format),
        JSDateTimeFormat::explicit_components_in_options(date_time_format.op_arrow().op_arrow().op_arrow()),
        kind,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.op_arrow().op_arrow().op_arrow()),
        is_plain,
        x,
        std::ptr::null_mut::<FieldPositionIterator>(),
        &raw mut status,
    );
    let _result = rt::guard(result);
    if U_FAILURE(status) != 0
        || !__optional_storage_base_UnicodeString::has_value(result as *const __optional_storage_base_UnicodeString)
    {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate__),
                    message_template::kInvalidArgumentForTemporal,
                    value,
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
    rt::large!(result_unwrapped, UnicodeString);
    icu_78_ctor_UnicodeString_ref_6bcf6(result_unwrapped, optional_UnicodeString::__Cr_value_7decd(result));
    let _result_unwrapped = rt::guard(result_unwrapped);
    MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Intl::ToString(isolate, result_unwrapped))
}

pub unsafe fn FormatDateTimeWithTemporalSupport(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    x: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_String_ {
    let mut record = rt::room!(DateTimeValueRecord);
    if !Maybe_DateTimeValueRecord::To(&HandleDateTimeValue(isolate, date_time_format, x, method_name), &raw mut record)
    {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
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
    // https://tc39.es/ecma402/#sec-datetime-format-functions
    // DateTime Format Functions
    pub unsafe fn DateTimeFormat(
        isolate: *mut Isolate,
        date_time_format: DirectHandle_JSDateTimeFormat,
        mut date: DirectHandle_Object,
        method_name: *const i8,
    ) -> MaybeDirectHandle_String_ {
        // 2. Assert: Type(dtf) is Object and dtf has an [[InitializedDateTimeFormat]]
        // internal slot.
        if (*v8_flags.p()).harmony_temporal.to_bool() {
            return FormatDateTimeWithTemporalSupport(isolate, date_time_format, date, method_name);
        }
        // 3. If date is not provided or is undefined, then
        let mut x = 0.0f64;
        if IsUndefined(date.op_deref()) {
            // 3.a Let x be Call(%Date_now%, undefined).
            x = JSDate::CurrentTimeValue(isolate) as f64;
        } else {
            if !Object::ToNumber_Object_DirectHandle(isolate, date).To_Object(&raw mut date) {
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            x = Object::NumberValue_Tagged_Object(date.op_deref());
        }
        // 5. Return FormatDateTime(dtf, x).
        let mut format = Managed_SimpleDateFormat::ptr(
            Self::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _format = rt::guard(&raw mut format);
        FormatDateTime(isolate, Managed_SimpleDateFormat_Ptr::op_deref(&raw mut format), x)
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
        date: DirectHandle_Object,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
        required: JSDateTimeFormat_RequiredOption,
        defaults: JSDateTimeFormat_DefaultsOption,
        method_name: *const i8,
    ) -> MaybeDirectHandle_String_ {
        let cache_type = ConvertToCacheType(defaults);
        let factory = Isolate::factory(isolate);
        // 1. Let x be ? thisTimeValue(this value);
        if !IsJSDate(date.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_InternalizedString(
                        Isolate::factory(isolate__),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase_Factory::Date_string(factory as *mut FactoryBase_Factory),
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
        let x = JSDate::value(
            Cast_JSDate_Object_DirectHandle(date, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
        );
        // 2. If x is NaN, return "Invalid Date"
        if isnan_f64(x) {
            return MaybeDirectHandle_String_::new_InternalizedString(FactoryBase_Factory::Invalid_Date_string(
                factory as *mut FactoryBase_Factory,
            ));
        }
        // We only cache the instance when locales is a string/undefined and
        // options is undefined, as that is the only case when the specified
        // side-effects of examining those arguments are unobservable.
        let can_cache: bool =
            (IsString(locales.op_deref()) || IsUndefined(locales.op_deref())) && IsUndefined(options.op_deref());
        if can_cache {
            // Both locales and options are undefined, check the cache.
            let mut cached_icu_simple_date_format = static_pointer_cast_SimpleDateFormat_UMemory(
                &mut rt::scoped(Isolate::get_cached_icu_object(isolate, cache_type, locales)).0,
            );
            let _cached_icu_simple_date_format = rt::guard(&raw mut cached_icu_simple_date_format);
            if !op_eq_SimpleDateFormat(cached_icu_simple_date_format, std::ptr::null_mut::<rt::c_void>()) {
                return FormatDateTime(isolate, cached_icu_simple_date_format.op_deref(), x);
            }
        }
        // 4. Let dateFormat be ? Construct(%DateTimeFormat%, « locales, options »).
        let constructor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::intl_date_time_format_function(
                    Context::native_context(Isolate::context(isolate).op_arrow()).op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut map = DirectHandle_Map::new();
        if !JSFunction::GetDerivedMap(
            isolate,
            constructor,
            DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(constructor),
        )
        .To_Map_DirectHandle_Map_ptr(&raw mut map)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut date_time_format = DirectHandle_JSDateTimeFormat::new();
        if !Self::CreateDateTimeFormat(
            isolate,
            map,
            locales,
            options,
            required,
            defaults,
            MaybeDirectHandle_String_::new(),
            method_name,
        )
        .To_JSDateTimeFormat(&raw mut date_time_format)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut format = Managed_SimpleDateFormat::ptr(
            Self::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _format = rt::guard(&raw mut format);
        if can_cache {
            Isolate::set_icu_object_in_cache(
                isolate,
                cache_type,
                locales,
                shared_ptr_UMemory::new_SimpleDateFormat_0(
                    &mut rt::scoped(Managed_SimpleDateFormat_Ptr::as_shared_ptr(&raw mut format)).0,
                ),
            );
        }
        // 5. Return FormatDateTime(dateFormat, x).
        FormatDateTime(isolate, Managed_SimpleDateFormat_Ptr::op_deref(&raw mut format), x)
    }

    pub unsafe fn TemporalToLocaleString(
        isolate: *mut Isolate,
        x: DirectHandle_JSReceiver,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
        required: JSDateTimeFormat_RequiredOption,
        defaults: JSDateTimeFormat_DefaultsOption,
        method_name: *const i8,
    ) -> MaybeDirectHandle_String_ {
        // For PlainTime:
        // 3. Let dateFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%, locales,
        // options, TIME, TIME).
        let constructor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::intl_date_time_format_function(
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
        let mut date_time_format = DirectHandle_JSDateTimeFormat::new();
        if !Self::CreateDateTimeFormat(
            isolate,
            map,
            locales,
            options,
            required,
            defaults,
            MaybeDirectHandle_String_::new(),
            method_name,
        )
        .To_JSDateTimeFormat(&raw mut date_time_format)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 5. Return FormatDateTime(dateFormat, x).
        FormatDateTimeWithTemporalSupport(
            isolate,
            date_time_format,
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(x),
            method_name,
        )
    }

    pub unsafe fn TemporalZonedDateTimeToLocaleString(
        isolate: *mut Isolate,
        x: DirectHandle_JSReceiver,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
        method_name: *const i8,
    ) -> MaybeDirectHandle_String_ {
        let zdt = Cast_5932(x, SourceLocation::CurrentIfDebug());
        // 3. Let dateTimeFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%,
        // locales, options, ANY, ALL, zonedDateTime.[[TimeZone]]).
        let constructor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::intl_date_time_format_function(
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
        let mut time_zone = DirectHandle_String_::new();
        if !JSTemporalZonedDateTime::TimeZoneId(isolate, zdt).To_String_(&raw mut time_zone) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut date_time_format = DirectHandle_JSDateTimeFormat::new();
        if !Self::CreateDateTimeFormat(
            isolate,
            map,
            locales,
            options,
            js_date_time_format_required_option::kAny,
            js_date_time_format_defaults_option::kAll,
            MaybeDirectHandle_String_::new_String__DirectHandle_String_(time_zone),
            method_name,
        )
        .To_JSDateTimeFormat(&raw mut date_time_format)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 4. If zonedDateTime.[[Calendar]] is not "iso8601" and
        // CalendarEquals(zonedDateTime.[[Calendar]], dateTimeFormat.[[Calendar]]) is
        // false, then
        let calendar_kind = Calendar::kind(ZonedDateTime::calendar(CppGCManaged_ZonedDateTime_Ptr::op_arrow(
            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(zdt.op_arrow().op_arrow().op_arrow())).0,
        )));
        if calendar_kind.to_Value() as i32 != temporal_rs_AnyCalendarKind::Iso as i32 {
            let no_gc = DisallowGarbageCollection::new();
            let equals: bool = CalendarEquals(
                calendar_kind,
                Managed_SimpleDateFormat::raw(
                    Self::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    no_gc,
                ),
            );
            if !equals {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(Isolate::factory(isolate__), message_template::kMismatchedCalendars)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
        }
        // 5. Let instant be
        // ! CreateTemporalInstant(zonedDateTime.[[EpochNanoseconds]]).
        let mut instant = DirectHandle_JSTemporalInstant::new();
        if !JSTemporalZonedDateTime::ToInstant(isolate, zdt).To_JSTemporalInstant(&raw mut instant) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 6. Return ? FormatDateTime(dateTimeFormat, instant).
        FormatDateTimeWithTemporalSupport(
            isolate,
            date_time_format,
            DirectHandle_Object::new_JSTemporalInstant(instant),
            method_name,
        )
    }

    pub unsafe fn UnwrapDateTimeFormat(
        isolate: *mut Isolate,
        format_holder: Handle_JSReceiver,
    ) -> MaybeDirectHandle_JSDateTimeFormat {
        let native_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
            Tagged_Context::new_NativeContext(Context::native_context(Isolate::context(isolate).op_arrow())),
            isolate,
        );
        let constructor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::intl_date_time_format_function(native_context.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut dtf = DirectHandle_Object::new();
        if !Intl::LegacyUnwrapReceiver(
            isolate,
            DirectHandle_JSReceiver::new_JSReceiver(format_holder),
            constructor,
            IsJSDateTimeFormat_Tagged_HeapObject(format_holder.op_deref().base),
        )
        .To_Object(&raw mut dtf)
        {
            return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
        }
        // 2. If Type(dtf) is not Object or dtf does not have an
        //    [[InitializedDateTimeFormat]] internal slot, then
        if !IsJSDateTimeFormat(dtf.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String__Handle_JSReceiver(
                        Isolate::factory(isolate__),
                        message_template::kIncompatibleMethodReceiver,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"UnwrapDateTimeFormat".as_ptr(),
                            allocation_type::kYoung,
                        ),
                        format_holder,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
        }
        // 3. Return dtf.
        MaybeDirectHandle_JSDateTimeFormat::new_JSDateTimeFormat(Cast_JSDateTimeFormat_2f6a(
            dtf,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

// Convert the input in the form of
// [+-\u2212]hh:?mm  to the ID acceptable for SimpleTimeZone
// GMT[+-]hh or GMT[+-]hh:mm or empty
pub unsafe fn GetOffsetTimeZone(ret: *mut optional_string, isolate: *mut Isolate, mut time_zone: DirectHandle_String_) {
    time_zone = String_::Flatten_String__DirectHandle(isolate, time_zone, allocation_type::kYoung);
    let no_gc = DisallowGarbageCollection::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, time_zone.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    let len = String__FlatContent::length(&raw const flat) as i32;
    if len < 3 {
        // Error
        *ret = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
        return;
    }
    let mut tz = rt::room!(string);
    string::ctor_0(&raw mut tz, c"GMT".as_ptr(), rt::zeroed!(allocator_i8));
    let _tz = rt::guard(&raw mut tz);
    match String__FlatContent::Get(&raw const flat, 0) {
        8722 | 45 /* '-' */ => {
            string::op_add_assign(&raw mut tz, b'-' as i8);
        }
        43 /* '+' */ => {
            string::op_add_assign(&raw mut tz, b'+' as i8);
        }
        _ => {
            // Error
            *ret = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
            return;
        }
    }
    // 00 - 23
    let h0 = String__FlatContent::Get(&raw const flat, 1);
    let h1 = String__FlatContent::Get(&raw const flat, 2);
    if (h0 >= b'0' as u16 && h0 <= b'1' as u16 && h1 >= b'0' as u16 && h1 <= b'9' as u16)
        || (h0 == b'2' as u16 && h1 >= b'0' as u16 && h1 <= b'3' as u16)
    {
        string::op_add_assign(&raw mut tz, h0 as i8);
        string::op_add_assign(&raw mut tz, h1 as i8);
    } else {
        // Error
        *ret = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
        return;
    }
    if len == 3 {
        optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(ret, &raw mut tz);
        return;
    }
    let mut p: i32 = 3;
    let mut m0 = String__FlatContent::Get(&raw const flat, p as u32);
    if m0 == b':' as u16 {
        // Ignore ':'
        p = p.wrapping_add(1);
        if len == p {
            // Error
            *ret = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
            return;
        }
        m0 = String__FlatContent::Get(&raw const flat, p as u32);
    }
    if len.wrapping_sub(p) != 2 {
        // Error
        *ret = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
        return;
    }
    let m1 = String__FlatContent::Get(&raw const flat, p.wrapping_add(1) as u32);
    if m0 >= b'0' as u16 && m0 <= b'5' as u16 && m1 >= b'0' as u16 && m1 <= b'9' as u16 {
        string::op_add_assign(&raw mut tz, m0 as i8);
        string::op_add_assign(&raw mut tz, m1 as i8);
        optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(ret, &raw mut tz);
        return;
    }
    // Error
    *ret = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
}

impl JSDateTimeFormat {
    pub unsafe fn CreateTimeZone(isolate: *mut Isolate, time_zone_string: DirectHandle_String_) -> unique_ptr_TimeZone {
        // Create time zone as specified by the user. We have to re-create time zone
        // since calendar takes ownership.
        let mut offsetTimeZone = rt::room!(optional_string);
        GetOffsetTimeZone(&raw mut offsetTimeZone, isolate, time_zone_string);
        let _offsetTimeZone = rt::guard(&raw mut offsetTimeZone);
        if __optional_storage_base_string::__Cr_has_value_const_df46b(
            &raw const offsetTimeZone.base.base.base.base.base,
        ) {
            let mut tz: unique_ptr_TimeZone = {
                rt::large_temp!(t_1, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(t_1.p(), string::c_str(optional_string::op_arrow(&raw mut offsetTimeZone)));
                unique_ptr_TimeZone::new_default_delete_TimeZone_0_TimeZone_ptr(createTimeZone(t_1.live()))
            };
            let _tz = rt::guard(&raw mut tz);
            _tz.forget();
            return tz;
        }
        let mut time_zone = rt::room!(string);
        String_::ToStdString(&raw mut time_zone, time_zone_string.op_arrow().op_arrow().op_arrow());
        let _time_zone = rt::guard(&raw mut time_zone);
        let mut canonicalized = rt::room!(string);
        Self::CanonicalizeTimeZoneID(&raw mut canonicalized, &raw const time_zone);
        let _canonicalized = rt::guard(&raw mut canonicalized);
        if string::empty(&raw const canonicalized) {
            return unique_ptr_TimeZone::new_default_delete_TimeZone_0();
        }
        let mut tz: unique_ptr_TimeZone = {
            rt::large_temp!(t_2, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_2.p(), string::c_str(&raw const canonicalized));
            unique_ptr_TimeZone::new_default_delete_TimeZone_0_TimeZone_ptr(createTimeZone(t_2.live()))
        };
        let _tz_2 = rt::guard(&raw mut tz);
        // 18.b If the result of IsValidTimeZoneName(timeZone) is false, then
        // i. Throw a RangeError exception.
        if !Intl::IsValidTimeZoneName(tz.op_deref_TimeZone_ptr_0()) {
            return unique_ptr_TimeZone::new_default_delete_TimeZone_0();
        }
        unique_ptr_TimeZone::new(&raw mut tz)
    }
}

pub const kMaxCacheSize: usize = 9;

pub unsafe fn ClearCacheIfFull_Calendar(map: *mut SmallMap_bc8d) {
    if SmallMap_bc8d::size(map) >= kMaxCacheSize {
        SmallMap_bc8d::clear(map);
    }
}

pub unsafe fn ClearCacheIfFull_DateTimePatternGenerator(map: *mut SmallMap_abde) {
    if SmallMap_abde::size(map) >= kMaxCacheSize {
        SmallMap_abde::clear(map);
    }
}

pub unsafe fn ClearCacheIfFull_SimpleDateFormat(map: *mut SmallMap_6129) {
    if SmallMap_6129::size(map) >= kMaxCacheSize {
        SmallMap_6129::clear(map);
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
        rt::large!(tz_id, UnicodeString);
        UnicodeString::ctor(tz_id);
        let _tz_id = rt::guard(tz_id);
        TimeZone::getID(tz, tz_id);
        let mut key = rt::room!(string);
        string::ctor(&raw mut key);
        let _key = rt::guard(&raw mut key);
        UnicodeString::toUTF8String_string(tz_id, &raw mut key);
        string::op_add_assign(&raw mut key, b':' as i8);
        string::op_add_assign_i8_ptr(&raw mut key, icu_78_getName_const_1aa0f(locale));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let it = SmallMap_bc8d::find(&raw mut (*this).map_, &raw const key);
        if !SmallMap_bc8d_iterator::op_eq(&raw const it, SmallMap_bc8d::end(&raw mut (*this).map_)) {
            if !tz.is_null() {
                ((**(tz as *const *const TimeZone_vtable)).delete)(tz);
            }
            let this_1 = (*SmallMap_bc8d_iterator::op_arrow(&raw const it)).second.op_arrow()
                as *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
            return ((**(this_1 as *const *const Calendar_vtable)).clone)(this_1);
        }
        // Create a calendar using locale, and apply time zone to it.
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut calendar = unique_ptr_Calendar::new_default_delete_Calendar_0_Calendar_ptr(
            createInstance_TimeZone_ptr(tz, locale, &raw mut status),
        );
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
        unique_ptr_Calendar::op_assign(
            SmallMap_bc8d::op_index(&raw mut (*this).map_, &raw const key),
            &raw mut calendar,
        );
        let this_5 = (*SmallMap_bc8d::op_index(&raw mut (*this).map_, &raw const key)).op_arrow()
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
        LazyInstanceImpl_CalendarCache_b747::Pointer(CreateCalendar_calendar_cache.p()),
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
    let mut replace: bool = true;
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
    _result.forget();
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
    rt::large!(pattern, UnicodeString);
    UnicodeString::ctor(pattern);
    let _pattern = rt::guard(pattern);
    let mut status: UErrorCode = U_ZERO_ERROR;
    {
        rt::large_temp!(t_1, UnicodeString);
        getBestPattern(t_1.p(), generator, skeleton, UDATPG_MATCH_HOUR_FIELD_LENGTH, &raw mut status);
        icu_78_op_assign_UnicodeString_ref_c40d1(pattern, t_1.live())
    };
    {
        rt::large_temp!(t_3, UnicodeString);
        rt::large_temp!(t_2, UnicodeString);
        ReplaceHourCycleInPattern(
            t_2.p(),
            {
                icu_78_ctor_UnicodeString_ref_9c910(t_3.p(), pattern);
                t_3.live()
            },
            hc,
        );
        icu_78_op_assign_UnicodeString_ref_c40d1(pattern, t_2.live())
    };
    // Make formatter from skeleton. Calendar and numbering system are added
    // to the locale as Unicode extension (if they were specified at all).
    status = U_ZERO_ERROR;
    let p_4 = op_new(size_of::<SimpleDateFormat>()) as *mut SimpleDateFormat;
    if !p_4.is_null() {
        ctor_UnicodeString_ref_Locale_ref_UErrorCode_ref(p_4, pattern, icu_locale, &raw mut status);
    }
    let mut date_format = unique_ptr_SimpleDateFormat::new_eaaf(p_4);
    let _date_format = rt::guard(&raw mut date_format);
    if U_FAILURE(status) != 0 {
        return unique_ptr_SimpleDateFormat::new_de28();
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
        let mut key = rt::room!(string);
        string::ctor(&raw mut key);
        let _key = rt::guard(&raw mut key);
        UnicodeString::toUTF8String_string(skeleton, &raw mut key);
        string::op_add_assign(&raw mut key, b':' as i8);
        string::op_add_assign_i8_ptr(&raw mut key, icu_78_getName_const_1aa0f(icu_locale));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let it = SmallMap_6129::find(&raw mut (*this).map_, &raw const key);
        if !SmallMap_6129_iterator::op_eq(&raw const it, SmallMap_6129::end(&raw mut (*this).map_)) {
            let this_1 =
                (*SmallMap_6129_iterator::op_arrow(&raw const it)).second.op_arrow() as *const SimpleDateFormat;
            return ((**(this_1 as *const *const SimpleDateFormat_vtable)).clone)(this_1);
        }
        ClearCacheIfFull_SimpleDateFormat(&raw mut (*this).map_);
        let mut instance = CreateICUDateFormat(icu_locale, skeleton, generator, hc);
        let _instance = rt::guard(&raw mut instance);
        if op_eq_SimpleDateFormat_2231(instance, std::ptr::null_mut::<rt::c_void>()) {
            return std::ptr::null_mut::<SimpleDateFormat>();
        }
        unique_ptr_SimpleDateFormat::op_assign(
            SmallMap_6129::op_index(&raw mut (*this).map_, &raw const key),
            &raw mut instance,
        );
        let this_3 =
            (*SmallMap_6129::op_index(&raw mut (*this).map_, &raw const key)).op_arrow() as *const SimpleDateFormat;
        ((**(this_3 as *const *const SimpleDateFormat_vtable)).clone)(this_3)
    }
}

pub unsafe fn CreateICUDateFormatFromCache(
    icu_locale: *const Locale,
    skeleton: *const UnicodeString,
    generator: *mut DateTimePatternGenerator,
    hc: JSDateTimeFormat_HourCycle,
) -> unique_ptr_SimpleDateFormat {
    unique_ptr_SimpleDateFormat::new_eaaf(DateFormatCache::Create(
        LazyInstanceImpl_DateFormatCache_9311::Pointer(CreateICUDateFormatFromCache_cache.p()),
        icu_locale,
        skeleton,
        generator,
        hc,
    ))
}

pub static CreateICUDateFormatFromCache_cache: rt::Global<LazyInstanceImpl_DateFormatCache_9311> = rt::Global::zeroed();

// We treat PatternKind::kDate different than other because most of the
// pre-existing usage are using the formatter with Date() and Temporal is
// new and not yet adopted by the web yet. We try to optimize the performance
// and memory usage for the pre-existing code so we cache for it.
// We may later consider caching Temporal one also if the usage increase.
// Right now we want to avoid making the constructor more expensive and
// increasing overhead in the object.
pub unsafe fn LazyCreateDateIntervalFormat(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    kind: PatternKind,
    date_style: JSDateTimeFormat_DateTimeStyle,
    time_style: JSDateTimeFormat_DateTimeStyle,
    has_to_locale_string_time_zone: bool,
) -> unique_ptr_DateIntervalFormat {
    if kind == pattern_kind::kDate {
        let no_gc = DisallowGarbageCollection::new();
        let icu_format = Managed_DateIntervalFormat::raw(
            JSDateTimeFormat::icu_date_interval_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
            no_gc,
        );
        if !icu_format.is_null() {
            return unique_ptr_DateIntervalFormat::new_a531(((**(icu_format
                as *const *const DateIntervalFormat_vtable))
                .clone)(icu_format));
        }
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(loc, Locale);
    icu_78_ctor_Locale_ref_4c688(
        loc,
        Managed_Locale_Ptr::op_deref(
            &mut rt::scoped(Managed_Locale::ptr(
                JSDateTimeFormat::icu_locale(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ))
            .0,
        ),
    );
    let _loc = rt::guard(loc);
    // We need to pass in the hc to DateIntervalFormat by using Unicode 'hc'
    // extension.
    let mut hcString = rt::room!(string);
    ToHourCycleString(
        &raw mut hcString,
        JSDateTimeFormat::hour_cycle(date_time_format.op_arrow().op_arrow().op_arrow()),
    );
    let _hcString = rt::guard(&raw mut hcString);
    if !string::empty(&raw const hcString) {
        setUnicodeKeywordValue(
            loc,
            {
                let mut v_1 = rt::room!(StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(&raw mut v_1, c"hc".as_ptr());
                v_1
            },
            StringPiece::new_string_ref(&raw const hcString),
            &raw mut status,
        );
    }
    let mut icu_simple_date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _icu_simple_date_format = rt::guard(&raw mut icu_simple_date_format);
    rt::large!(skeleton, UnicodeString);
    {
        rt::large_temp!(t_2, UnicodeString);
        SkeletonFromDateFormat(t_2.p(), Managed_SimpleDateFormat_Ptr::op_deref(&raw mut icu_simple_date_format));
        GetSkeletonForPatternKind(
            skeleton,
            t_2.live(),
            JSDateTimeFormat::explicit_components_in_options(date_time_format.op_arrow().op_arrow().op_arrow()),
            kind,
            date_style,
            time_style,
            has_to_locale_string_time_zone,
        );
    }
    let _skeleton = rt::guard(skeleton);
    let mut date_interval_format =
        unique_ptr_DateIntervalFormat::new_a531(createInstance_UnicodeString_ref(skeleton, loc, &raw mut status));
    let _date_interval_format = rt::guard(&raw mut date_interval_format);
    let this_3 = date_interval_format.op_arrow();
    ((**(this_3 as *const *const DateIntervalFormat_vtable)).setTimeZone)(this_3, {
        let this_4 = Managed_SimpleDateFormat_Ptr::op_arrow(&raw mut icu_simple_date_format) as *const DateFormat;
        ((**(this_4 as *const *const DateFormat_vtable)).getTimeZone)(this_4)
    });
    if kind != pattern_kind::kDate {
        return unique_ptr_DateIntervalFormat::new(&raw mut date_interval_format);
    }
    let managed_interval_format = Managed_DateIntervalFormat::From(
        isolate,
        0,
        shared_ptr_DateIntervalFormat::new_abef(&raw mut date_interval_format),
        allocation_type::kYoung,
    );
    JSDateTimeFormat::set_icu_date_interval_format(
        date_time_format.op_arrow().op_arrow().op_arrow(),
        managed_interval_format.op_deref(),
        UPDATE_WRITE_BARRIER,
    );
    let no_gc = DisallowGarbageCollection::new();
    let this_5 = Managed_DateIntervalFormat::raw(managed_interval_format.op_arrow().op_arrow().op_arrow(), no_gc)
        as *const DateIntervalFormat;
    unique_ptr_DateIntervalFormat::new_a531(((**(this_5 as *const *const DateIntervalFormat_vtable)).clone)(this_5))
}

pub unsafe fn HourCycleFromPattern(pattern: *mut UnicodeString) -> JSDateTimeFormat_HourCycle {
    let mut in_quote: bool = false;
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
    _result.forget();
}

pub unsafe fn DateTimeStylePattern(
    date_style: JSDateTimeFormat_DateTimeStyle,
    time_style: JSDateTimeFormat_DateTimeStyle,
    icu_locale: *mut Locale,
    hc: JSDateTimeFormat_HourCycle,
    generator: *mut DateTimePatternGenerator,
) -> unique_ptr_SimpleDateFormat {
    let mut result = unique_ptr_SimpleDateFormat::new_de28();
    let _result = rt::guard(&raw mut result);
    if date_style != js_date_time_format_date_time_style::kUndefined {
        if time_style != js_date_time_format_date_time_style::kUndefined {
            unique_ptr_SimpleDateFormat::reset(
                &raw mut result,
                createDateTimeInstance(DateTimeStyleToEStyle(date_style), DateTimeStyleToEStyle(time_style), icu_locale)
                    as *mut SimpleDateFormat,
            );
        } else {
            unique_ptr_SimpleDateFormat::reset(
                &raw mut result,
                createDateInstance(DateTimeStyleToEStyle(date_style), icu_locale) as *mut SimpleDateFormat,
            );
            // For instance without time, we do not need to worry about the hour cycle
            // impact so we can return directly.
            if !op_eq_SimpleDateFormat_2231(result, std::ptr::null_mut::<rt::c_void>()) {
                return unique_ptr_SimpleDateFormat::new(&raw mut result);
            }
        }
    } else if time_style != js_date_time_format_date_time_style::kUndefined {
        unique_ptr_SimpleDateFormat::reset(
            &raw mut result,
            createTimeInstance(DateTimeStyleToEStyle(time_style), icu_locale) as *mut SimpleDateFormat,
        );
    } else {
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    // Somehow we fail to create the instance.
    if result.get().is_null() {
        // Fallback to the locale without "nu".
        if {
            rt::temp!(t_1, string);
            Locale::getUnicodeKeywordValue_string(
                t_1.p(),
                icu_locale,
                {
                    let mut v_2 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_2, c"nu".as_ptr());
                    v_2
                },
                &raw mut status,
            );
            !string::empty(t_1.live())
        } {
            status = U_ZERO_ERROR;
            setUnicodeKeywordValue(
                icu_locale,
                {
                    let mut v_3 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_3, c"nu".as_ptr());
                    v_3
                },
                StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                &raw mut status,
            );
            return DateTimeStylePattern(date_style, time_style, icu_locale, hc, generator);
        }
        status = U_ZERO_ERROR;
        // Fallback to the locale without "hc".
        if {
            rt::temp!(t_4, string);
            Locale::getUnicodeKeywordValue_string(
                t_4.p(),
                icu_locale,
                {
                    let mut v_5 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_5, c"hc".as_ptr());
                    v_5
                },
                &raw mut status,
            );
            !string::empty(t_4.live())
        } {
            status = U_ZERO_ERROR;
            setUnicodeKeywordValue(
                icu_locale,
                {
                    let mut v_6 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_6, c"hc".as_ptr());
                    v_6
                },
                StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                &raw mut status,
            );
            return DateTimeStylePattern(date_style, time_style, icu_locale, hc, generator);
        }
        status = U_ZERO_ERROR;
        // Fallback to the locale without "ca".
        if {
            rt::temp!(t_7, string);
            Locale::getUnicodeKeywordValue_string(
                t_7.p(),
                icu_locale,
                {
                    let mut v_8 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_8, c"ca".as_ptr());
                    v_8
                },
                &raw mut status,
            );
            !string::empty(t_7.live())
        } {
            status = U_ZERO_ERROR;
            setUnicodeKeywordValue(
                icu_locale,
                {
                    let mut v_9 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_9, c"ca".as_ptr());
                    v_9
                },
                StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                &raw mut status,
            );
            return DateTimeStylePattern(date_style, time_style, icu_locale, hc, generator);
        }
        return unique_ptr_SimpleDateFormat::new_ccf4(std::ptr::null_mut::<rt::c_void>());
    }
    rt::large!(pattern, UnicodeString);
    UnicodeString::ctor(pattern);
    let _pattern = rt::guard(pattern);
    let this_10 = result.op_arrow() as *const SimpleDateFormat;
    icu_78_op_assign_UnicodeString_ref_5ecf9(
        pattern,
        ((**(this_10 as *const *const SimpleDateFormat_vtable)).toPattern)(this_10, pattern),
    );
    status = U_ZERO_ERROR;
    rt::large!(skeleton, UnicodeString);
    staticGetSkeleton(skeleton, pattern, &raw mut status);
    let _skeleton = rt::guard(skeleton);
    // If the skeleton match the HourCycle, we just return it.
    if {
        rt::large_temp!(t_11, UnicodeString);
        icu_78_ctor_UnicodeString_ref_9c910(t_11.p(), pattern);
        hc == HourCycleFromPattern(t_11.live())
    } {
        return unique_ptr_SimpleDateFormat::new(&raw mut result);
    }
    {
        rt::large_temp!(t_13, UnicodeString);
        rt::large_temp!(t_12, UnicodeString);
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

    // Return a clone copy that the caller have to free.
    #[inline]
    pub unsafe fn CreateGenerator(
        this: *mut Self,
        isolate: *mut Isolate,
        locale: *const Locale,
    ) -> *mut DateTimePatternGenerator {
        let mut key = rt::room!(string);
        string::ctor_0(&raw mut key, icu_78_getName_const_1aa0f(locale), rt::zeroed!(allocator_i8));
        let _key = rt::guard(&raw mut key);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let it = SmallMap_abde::find(&raw mut (*this).map_, &raw const key);
        let mut orig = std::ptr::null_mut::<DateTimePatternGenerator>();
        if !SmallMap_abde_iterator::op_eq(&raw const it, SmallMap_abde::end(&raw mut (*this).map_)) {
            orig = (*SmallMap_abde_iterator::op_arrow(&raw const it)).second.get();
        } else {
            let mut status: UErrorCode = U_ZERO_ERROR;
            orig = icu_78_createInstance_Locale_ref_UErrorCode_ref_b0f42(locale, &raw mut status);
            // It may not be an U_MEMORY_ALLOCATION_ERROR.
            // Fallback to use "root".
            if U_FAILURE(status) != 0 {
                status = U_ZERO_ERROR;
                {
                    rt::large_temp!(t_1, Locale);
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
                unique_ptr_DateTimePatternGenerator::reset(
                    SmallMap_abde::op_index(&raw mut (*this).map_, &raw const key),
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
    // https://tc39.es/ecma402/#sec-initializedatetimeformat
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        locales: DirectHandle_Object,
        input_options: DirectHandle_Object,
        service: *const i8,
    ) -> MaybeDirectHandle_JSDateTimeFormat {
        Self::CreateDateTimeFormat(
            isolate,
            map,
            locales,
            input_options,
            js_date_time_format_required_option::kAny,
            js_date_time_format_defaults_option::kDate,
            MaybeDirectHandle_String_::new(),
            service,
        )
    }

    pub unsafe fn CreateDateTimeFormat(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        locales: DirectHandle_Object,
        input_options: DirectHandle_Object,
        required: JSDateTimeFormat_RequiredOption,
        defaults: JSDateTimeFormat_DefaultsOption,
        toLocaleStringTimeZone: MaybeDirectHandle_String_,
        service: *const i8,
    ) -> MaybeDirectHandle_JSDateTimeFormat {
        let factory = Isolate::factory(isolate);
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        let mut maybe_requested_locales = rt::room!(Maybe_vector_string);
        Intl::CanonicalizeLocaleList(&raw mut maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(&raw mut maybe_requested_locales);
        if Maybe_vector_string::IsEmpty(&raw const maybe_requested_locales) {
            return MaybeDirectHandle_JSDateTimeFormat::new();
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe_vector_string::FromJust(&raw mut requested_locales, &raw const maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Let options be ? CoerceOptionsToObject(_options_).
        let mut options = DirectHandle_JSReceiver::new();
        if !CoerceOptionsToObject(isolate, input_options, service).To_JSReceiver(&raw mut options) {
            return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 5. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.IsEmpty() {
            return MaybeDirectHandle_JSDateTimeFormat::new();
        }
        let locale_matcher = Maybe_MatcherOption::FromJust(&raw const maybe_locale_matcher);
        let mut calendar_str = DirectHandle_String_::new();
        let mut numbering_system_str = rt::room!(string);
        string::ctor(&raw mut numbering_system_str);
        let _numbering_system_str = rt::guard(&raw mut numbering_system_str);
        // 6. Let calendar be ? GetOption(options, "calendar",
        //    "string", undefined, undefined).
        let maybe_calendar = GetStringOption(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::calendar_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            service,
            &raw mut calendar_str,
        );
        if maybe_calendar.IsEmpty() {
            return MaybeDirectHandle_JSDateTimeFormat::new();
        }
        // Unfortunately needs to be a std::string because of Intl::IsValidCalendar
        let mut calendar_stdstr = rt::room!(string);
        string::ctor(&raw mut calendar_stdstr);
        let _calendar_stdstr = rt::guard(&raw mut calendar_stdstr);
        if Maybe_bool::FromJust_const(&raw const maybe_calendar) {
            {
                rt::temp!(t_1, string);
                String_::ToStdString(t_1.p(), calendar_str.op_arrow().op_arrow().op_arrow());
                string::__Cr_op_assign_string_ref_7549b(&raw mut calendar_stdstr, t_1.live())
            };
            rt::large!(default_locale, Locale);
            icu_78_ctor_d8abf(default_locale);
            let _default_locale = rt::guard(default_locale);
            if !Intl::IsWellFormedCalendar(string::to_string_view(&raw const calendar_stdstr)) {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_b341(
                            Isolate::factory(isolate__),
                            message_template::kInvalid,
                            FactoryBase_Factory::calendar_string(factory as *mut FactoryBase_Factory),
                            calendar_str,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
            }
        }
        // 8. Let numberingSystem be ? GetOption(options, "numberingSystem",
        //    "string", undefined, undefined).
        let maybe_numberingSystem =
            Intl::GetNumberingSystem_Isolate_ptr(isolate, options, service, &raw mut numbering_system_str);
        if maybe_numberingSystem.IsEmpty() {
            return MaybeDirectHandle_JSDateTimeFormat::new();
        }
        // 6. Let hour12 be ? GetOption(options, "hour12", "boolean", undefined,
        // undefined).
        let mut hour12 = false;
        let maybe_get_hour12 = GetBoolOption(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::hour12_string(
                factory as *mut FactoryBase_Factory,
            )),
            service,
            &raw mut hour12,
        );
        if maybe_get_hour12.IsEmpty() {
            return MaybeDirectHandle_JSDateTimeFormat::new();
        }
        // 7. Let hourCycle be ? GetOption(options, "hourCycle", "string", « "h11",
        // "h12", "h23", "h24" », undefined).
        let maybe_hour_cycle = GetHourCycle(isolate, options, service);
        if maybe_hour_cycle.IsEmpty() {
            return MaybeDirectHandle_JSDateTimeFormat::new();
        }
        let mut hour_cycle = Maybe_HourCycle::FromJust(&raw const maybe_hour_cycle);
        // 8. If hour12 is not undefined, then
        if Maybe_bool::FromJust_const(&raw const maybe_get_hour12) {
            // a. Let hourCycle be null.
            hour_cycle = js_date_time_format_hour_cycle::kUndefined;
        }
        // 10. Let localeData be %DateTimeFormat%.[[LocaleData]].
        // 11. Let r be ResolveLocale( %DateTimeFormat%.[[AvailableLocales]],
        //     requestedLocales, opt, %DateTimeFormat%.[[RelevantExtensionKeys]],
        //     localeData).
        //
        rt::large!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_4, [string; 3]);
            rt::temp!(t_3, set_string);
            rt::large_temp!(t_2, Maybe_ResolvedLocale);
            Intl::ResolveLocale(
                t_2.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                locale_matcher,
                {
                    set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                        t_3.p(),
                        initializer_list_string {
                            __begin_: {
                                let a_5 = t_4.p() as *mut string;
                                string::ctor_0(a_5, c"nu".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_5.add(1), c"ca".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_5.add(2), c"hc".as_ptr(), rt::zeroed!(allocator_i8));
                                t_4.live()
                            } as *const string,
                            __size_: 3,
                        },
                        rt::zeroed!(less_string),
                    );
                    t_3.live()
                },
            );
            !Maybe_ResolvedLocale::To(t_2.live(), r)
        } {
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
            return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
        }
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        let mut status: UErrorCode = U_ZERO_ERROR;
        if Maybe_bool::FromJust_const(&raw const maybe_calendar) {
            let ca_extension_it = map_string_string::find_i8_array_less_string_0(
                &raw mut (*r).extensions,
                c"ca".as_ptr() as *const [i8; 3],
            );
            if op_ne___map_iterator_5ad6_ref(
                ca_extension_it,
                map_string_string::__Cr_end_b1892(&raw mut (*r).extensions),
            ) && !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*__map_iterator_5ad6::__Cr_op_arrow_const_aad06(&raw const ca_extension_it)).second,
                &raw const calendar_stdstr,
            ) && Intl::IsValidCalendar(icu_locale, &raw const calendar_stdstr)
            {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        let mut v_6 = rt::room!(StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_6, c"ca".as_ptr());
                        v_6
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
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
                        let mut v_7 = rt::room!(StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_7, c"nu".as_ptr());
                        v_7
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        // Need to keep a copy of icu_locale which not changing "ca", "nu", "hc"
        // by option.
        rt::large!(resolved_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(resolved_locale, icu_locale);
        let _resolved_locale = rt::guard(resolved_locale);
        if Maybe_bool::FromJust_const(&raw const maybe_calendar)
            && Intl::IsValidCalendar(icu_locale, &raw const calendar_stdstr)
        {
            setUnicodeKeywordValue(
                icu_locale,
                {
                    let mut v_8 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_8, c"ca".as_ptr());
                    v_8
                },
                StringPiece::new_string_ref(&raw const calendar_stdstr),
                &raw mut status,
            );
        }
        if Maybe_bool::FromJust_const(&raw const maybe_numberingSystem)
            && Intl::IsValidNumberingSystem(&raw const numbering_system_str)
        {
            setUnicodeKeywordValue(
                icu_locale,
                {
                    let mut v_9 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_9, c"nu".as_ptr());
                    v_9
                },
                StringPiece::new_string_ref(&raw const numbering_system_str),
                &raw mut status,
            );
        }
        let mut generator =
            unique_ptr_DateTimePatternGenerator::new_f872(DateTimePatternGeneratorCache::CreateGenerator(
                LazyInstanceImpl_3948::Pointer(JSDateTimeFormat_CreateDateTimeFormat_generator_cache.p()),
                isolate,
                icu_locale,
            ));
        let _generator = rt::guard(&raw mut generator);
        // 15.Let hcDefault be dataLocaleData.[[hourCycle]].
        let hc_default = ToHourCycle_UDateFormatHourCycle(getDefaultHourCycle(generator.op_arrow(), &raw mut status));
        // 16.Let hc be r.[[hc]].
        let mut hc: JSDateTimeFormat_HourCycle = js_date_time_format_hour_cycle::kUndefined;
        if hour_cycle == js_date_time_format_hour_cycle::kUndefined {
            let hc_extension_it = map_string_string::find_i8_array_less_string_0(
                &raw mut (*r).extensions,
                c"hc".as_ptr() as *const [i8; 3],
            );
            if op_ne___map_iterator_5ad6_ref(
                hc_extension_it,
                map_string_string::__Cr_end_b1892(&raw mut (*r).extensions),
            ) {
                hc = ToHourCycle(
                    &raw const (*__map_iterator_5ad6::__Cr_op_arrow_const_aad06(&raw const hc_extension_it)).second,
                );
            }
        } else {
            hc = hour_cycle;
        }
        // 25. If hour12 is true, then
        if Maybe_bool::FromJust_const(&raw const maybe_get_hour12) {
            if hour12 {
                // a. Let hc be dataLocaleData.[[hourCycle12]].
                hc = DefaultHourCycle12(icu_locale, hc_default);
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
        let mut time_zone_obj = DirectHandle_Object::new();
        if !Object::GetPropertyOrElement_DirectHandle_Name(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(options),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::timeZone_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut time_zone_obj)
        {
            return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
        }
        let mut tz = unique_ptr_TimeZone::new_default_delete_TimeZone_0();
        let _tz = rt::guard(&raw mut tz);
        // 28. If timeZone is undefined, then
        if IsUndefined(time_zone_obj.op_deref()) {
            // a. If toLocaleStringTimeZone is present, then
            if !toLocaleStringTimeZone.IsEmpty() {
                //    i. Set timeZone to toLocaleStringTimeZone.
                unique_ptr_TimeZone::op_assign(
                    &raw mut tz,
                    &mut rt::scoped(Self::CreateTimeZone(isolate, toLocaleStringTimeZone.ToHandleChecked())).0,
                );
            } else {
                //    i. Set timeZone to SystemTimeZoneIdentifier().
                unique_ptr_TimeZone::reset(&raw mut tz, createDefault());
            }
        } else {
            // a. If toLocaleStringTimeZone is present, throw a TypeError exception.
            if !toLocaleStringTimeZone.IsEmpty() {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_DirectHandle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kInvalidTimeZone,
                            toLocaleStringTimeZone.ToHandleChecked(),
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
            }
            // b. Set timeZone to ? ToString(timeZone).
            let mut time_zone = DirectHandle_String_::new();
            if !Object::ToString_Object_DirectHandle(isolate, time_zone_obj).To_String_(&raw mut time_zone) {
                return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
            }
            unique_ptr_TimeZone::op_assign(&raw mut tz, &mut rt::scoped(Self::CreateTimeZone(isolate, time_zone)).0);
        }
        if tz.get().is_null() {
            let isolate___4 = isolate;
            Isolate::Throw(
                isolate___4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_DirectHandle_Object(
                        Isolate::factory(isolate___4),
                        message_template::kInvalidTimeZone,
                        time_zone_obj,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
        }
        let mut calendar = unique_ptr_Calendar::new_default_delete_Calendar_0_Calendar_ptr(CreateCalendar(
            isolate,
            icu_locale,
            unique_ptr_TimeZone::release(&raw mut tz),
        ));
        let _calendar = rt::guard(&raw mut calendar);
        // 18.b If the result of IsValidTimeZoneName(timeZone) is false, then
        // i. Throw a RangeError exception.
        if calendar.get().is_null() {
            let isolate___5 = isolate;
            Isolate::Throw(
                isolate___5,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_DirectHandle_Object(
                        Isolate::factory(isolate___5),
                        message_template::kInvalidTimeZone,
                        time_zone_obj,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
        }
        let mut date_style: JSDateTimeFormat_DateTimeStyle = js_date_time_format_date_time_style::kUndefined;
        let mut time_style: JSDateTimeFormat_DateTimeStyle = js_date_time_format_date_time_style::kUndefined;
        let mut icu_date_format = unique_ptr_SimpleDateFormat::new_de28();
        let _icu_date_format = rt::guard(&raw mut icu_date_format);
        // 35. Let hasExplicitFormatComponents be false.
        let mut explicit_format_components: i32 = 0;
        // 36. For each row of Table 1, except the header row, do
        let mut has_hour_option: bool = false;
        let mut skeleton = rt::room!(string);
        string::ctor(&raw mut skeleton);
        let _skeleton = rt::guard(&raw mut skeleton);
        let range_1: *const vector_PatternData = GetPatternData(hc);
        for item in rt::each(vector_PatternData::begin(range_1).__i_, vector_PatternData::end_const(range_1).__i_) {
            // Need to read fractionalSecondDigits before reading the timeZoneName
            if (*item).property == date_time_property::kTimeZoneName {
                // Let _value_ be ? GetNumberOption(options, "fractionalSecondDigits", 1,
                // 3, *undefined*). The *undefined* is represented by value 0 here.
                let mut fsd: i32 = 0;
                if !Maybe_i32::To(
                    &GetNumberOption(
                        isolate,
                        options,
                        DirectHandle_String_::new_InternalizedString(
                            FactoryBase_Factory::fractionalSecondDigits_string(factory as *mut FactoryBase_Factory),
                        ),
                        1,
                        3,
                        0,
                    ),
                    &raw mut fsd,
                ) {
                    return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
                }
                if fsd > 0 {
                    explicit_format_components =
                        BitField_bool_10_1::update(explicit_format_components as u32, true) as i32;
                }
                // Convert fractionalSecondDigits to skeleton.
                let mut i: i32 = 0;
                while i < fsd {
                    string::op_add_assign(&raw mut skeleton, b'S' as i8);
                    i = i.wrapping_add(1);
                }
            }
            // i. Let prop be the name given in the Property column of the row.
            // ii. Let value be ? GetOption(options, prop, "string", « the strings
            // given in the Values column of the row », undefined).
            //
            // We use the empty string as a sentinel for "undefined" since it won't
            // match anything in the map anyway.
            let mut found_value = string_view::__Cr_new_41bb1();
            if !Maybe_string_view::To(
                &GetStringOption_string_view(
                    isolate,
                    options,
                    DirectHandle_String_::new_String_(GetPropertyString(factory, (*item).property)),
                    service,
                    (*item).allowed_values,
                    (*item).allowed_values,
                    optional_string_view::new_string_view_0(string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 }),
                ),
                &raw mut found_value,
            ) {
                return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
            }
            if !found_value.__Cr_empty_const_13357() {
                // Record which fields are not undefined into explicit_format_components.
                if (*item).property == date_time_property::kHour {
                    has_hour_option = true;
                }
                // iii. Set opt.[[<prop>]] to value.
                string::op_add_assign_string_ref(
                    &raw mut skeleton,
                    &raw const (*__map_const_iterator_2ba0::op_arrow(
                        &map_const_string_const_string_less::find_string_view_less_0(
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
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::formatMatcher_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            service,
            span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
                string_view { __data_: c"best fit".as_ptr(), __size_: 8 },
                string_view { __data_: c"basic".as_ptr(), __size_: 5 },
            ])),
            span_const_FormatMatcherOption::new_FormatMatcherOption_2(&array_FormatMatcherOption_2 {
                __elems_: [kBestFit, kBasic],
            }),
            optional_FormatMatcherOption::new_FormatMatcherOption_0(kBestFit),
        );
        if maybe_format_matcher.IsEmpty() {
            return MaybeDirectHandle_JSDateTimeFormat::new();
        }
        // 32. Let dateStyle be ? GetOption(options, "dateStyle", "string", «
        // "full", "long", "medium", "short" », undefined).
        let maybe_date_style = GetStringOption_DateTimeStyle(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::dateStyle_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            service,
            span_const_string_view::new_string_view_4(&to_array_const_string_view_4(&[
                string_view { __data_: c"full".as_ptr(), __size_: 4 },
                string_view { __data_: c"long".as_ptr(), __size_: 4 },
                string_view { __data_: c"medium".as_ptr(), __size_: 6 },
                string_view { __data_: c"short".as_ptr(), __size_: 5 },
            ])),
            span_const_DateTimeStyle::new_DateTimeStyle_4(&array_DateTimeStyle_4 {
                __elems_: [
                    js_date_time_format_date_time_style::kFull,
                    js_date_time_format_date_time_style::kLong,
                    js_date_time_format_date_time_style::kMedium,
                    js_date_time_format_date_time_style::kShort,
                ],
            }),
            optional_DateTimeStyle::new_DateTimeStyle_0(js_date_time_format_date_time_style::kUndefined),
        );
        if maybe_date_style.IsEmpty() {
            return MaybeDirectHandle_JSDateTimeFormat::new();
        }
        // 33. Set dateTimeFormat.[[DateStyle]] to dateStyle.
        date_style = Maybe_DateTimeStyle::FromJust(&raw const maybe_date_style);
        // 34. Let timeStyle be ? GetOption(options, "timeStyle", "string", «
        // "full", "long", "medium", "short" »).
        let maybe_time_style = GetStringOption_DateTimeStyle(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::timeStyle_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            service,
            span_const_string_view::new_string_view_4(&to_array_const_string_view_4(&[
                string_view { __data_: c"full".as_ptr(), __size_: 4 },
                string_view { __data_: c"long".as_ptr(), __size_: 4 },
                string_view { __data_: c"medium".as_ptr(), __size_: 6 },
                string_view { __data_: c"short".as_ptr(), __size_: 5 },
            ])),
            span_const_DateTimeStyle::new_DateTimeStyle_4(&array_DateTimeStyle_4 {
                __elems_: [
                    js_date_time_format_date_time_style::kFull,
                    js_date_time_format_date_time_style::kLong,
                    js_date_time_format_date_time_style::kMedium,
                    js_date_time_format_date_time_style::kShort,
                ],
            }),
            optional_DateTimeStyle::new_DateTimeStyle_0(js_date_time_format_date_time_style::kUndefined),
        );
        if maybe_time_style.IsEmpty() {
            return MaybeDirectHandle_JSDateTimeFormat::new();
        }
        // 35. Set dateTimeFormat.[[TimeStyle]] to timeStyle.
        time_style = Maybe_DateTimeStyle::FromJust(&raw const maybe_time_style);
        // 36. If timeStyle is not undefined, then
        let mut dateTimeFormatHourCycle: JSDateTimeFormat_HourCycle = js_date_time_format_hour_cycle::kUndefined;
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
                let isolate___6 = isolate;
                Isolate::Throw(
                    isolate___6,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___6),
                            message_template::kInvalid,
                            Factory::NewStringFromStaticChars_7(
                                factory,
                                c"option".as_ptr() as *const [i8; 7],
                                allocation_type::kYoung,
                            ),
                            Factory::NewStringFromStaticChars_7(
                                factory,
                                c"option".as_ptr() as *const [i8; 7],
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
                return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
            }
            // b. If required is ~date~ and timeStyle is not *undefined*, then
            if required == js_date_time_format_required_option::kDate
                && time_style != js_date_time_format_date_time_style::kUndefined
            {
                let isolate___7 = isolate;
                Isolate::Throw(
                    isolate___7,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String__6550(
                            Isolate::factory(isolate___7),
                            message_template::kInvalid,
                            Factory::NewStringFromStaticChars_7(
                                factory,
                                c"option".as_ptr() as *const [i8; 7],
                                allocation_type::kYoung,
                            ),
                            FactoryBase_Factory::timeStyle_string(factory as *mut FactoryBase_Factory),
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
            }
            // c. If required is ~time~ and dateStyle is not *undefined*, then
            if required == js_date_time_format_required_option::kTime
                && date_style != js_date_time_format_date_time_style::kUndefined
            {
                let isolate___8 = isolate;
                Isolate::Throw(
                    isolate___8,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String__6550(
                            Isolate::factory(isolate___8),
                            message_template::kInvalid,
                            Factory::NewStringFromStaticChars_7(
                                factory,
                                c"option".as_ptr() as *const [i8; 7],
                                allocation_type::kYoung,
                            ),
                            FactoryBase_Factory::dateStyle_string(factory as *mut FactoryBase_Factory),
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
            }
            // b. Let pattern be DateTimeStylePattern(dateStyle, timeStyle,
            // dataLocaleData, hc).
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDateTimeFormatDateTimeStyle);
            unique_ptr_SimpleDateFormat::op_assign(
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
                let isolate___9 = isolate;
                Isolate::Throw(
                    isolate___9,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(Isolate::factory(isolate___9), message_template::kIcuError)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
            }
        } else {
            // a. Let needDefaults be *true*.
            let mut needDefaults: bool = true;
            // b. If required is ~date~ or ~any~, then
            if required == js_date_time_format_required_option::kDate
                || required == js_date_time_format_required_option::kAny
            {
                needDefaults &= !BitField_bool_3_1::decode(explicit_format_components as u32);
                needDefaults &= !BitField_bool_1_1::decode(explicit_format_components as u32);
                needDefaults &= !BitField_bool_2_1::decode(explicit_format_components as u32);
                needDefaults &= !BitField_bool_4_1::decode(explicit_format_components as u32);
            }
            // c. If required is ~time~ or ~any~, then
            if required == js_date_time_format_required_option::kTime
                || required == js_date_time_format_required_option::kAny
            {
                // 1. For each property name prop of &laquo; *"dayPeriod"*, *"hour"*,
                // *"minute"*, *"second"*, *"fractionalSecondDigits"* &raquo;, do
                //    1. Let value be formatOptions.[[&lt;_prop_&gt;]].
                //    1. If value is not *undefined*, let _needDefaults_ be *false*.
                needDefaults &= !BitField_bool_5_1::decode(explicit_format_components as u32);
                needDefaults &= !BitField_bool_6_1::decode(explicit_format_components as u32);
                needDefaults &= !BitField_bool_7_1::decode(explicit_format_components as u32);
                needDefaults &= !BitField_bool_8_1::decode(explicit_format_components as u32);
                needDefaults &= !BitField_bool_10_1::decode(explicit_format_components as u32);
            }
            // 1. If needDefaults is *true* and _defaults_ is either ~date~ or ~all~,
            // then
            if needDefaults
                && (js_date_time_format_defaults_option::kDate == defaults
                    || js_date_time_format_defaults_option::kAll == defaults)
            {
                // 1. For each property name prop of <<*"year"*, *"month"*, *"day"* >>, do
                // 1. Set formatOptions.[[<<prop>>]] to *"numeric"*.
                string::op_add_assign_i8_ptr(&raw mut skeleton, c"yMd".as_ptr());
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
                        string::op_add_assign_i8_ptr(&raw mut skeleton, c"hms".as_ptr());
                    }
                    js_date_time_format_hour_cycle::kH23 | js_date_time_format_hour_cycle::kUndefined => {
                        string::op_add_assign_i8_ptr(&raw mut skeleton, c"Hms".as_ptr());
                    }
                    js_date_time_format_hour_cycle::kH11 => {
                        string::op_add_assign_i8_ptr(&raw mut skeleton, c"Kms".as_ptr());
                    }
                    js_date_time_format_hour_cycle::kH24 => {
                        string::op_add_assign_i8_ptr(&raw mut skeleton, c"kms".as_ptr());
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
            rt::large!(skeleton_ustr, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(skeleton_ustr, string::c_str(&raw const skeleton));
            let _skeleton_ustr = rt::guard(skeleton_ustr);
            unique_ptr_SimpleDateFormat::op_assign(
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
                    rt::large_temp!(t_10, Locale);
                    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                        t_10.p(),
                        getBaseName(icu_locale),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                    );
                    icu_78_op_assign_Locale_ref_b9a73(icu_locale, t_10.live())
                };
                unique_ptr_SimpleDateFormat::op_assign(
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
                    let isolate___10 = isolate;
                    Isolate::Throw(
                        isolate___10,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewRangeError(Isolate::factory(isolate___10), message_template::kIcuError)
                                .op_deref()
                                .base
                                .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle_JSDateTimeFormat::new_NullMaybeType(kNullMaybe);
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
        if Maybe_bool::FromJust_const(&raw const maybe_get_hour12)
            || Maybe_HourCycle::FromJust(&raw const maybe_hour_cycle) != js_date_time_format_hour_cycle::kUndefined
        {
            let hc_extension_it = map_string_string::find_i8_array_less_string_0(
                &raw mut (*r).extensions,
                c"hc".as_ptr() as *const [i8; 3],
            );
            if op_ne___map_iterator_5ad6_ref(
                hc_extension_it,
                map_string_string::__Cr_end_b1892(&raw mut (*r).extensions),
            ) {
                if {
                    rt::temp!(t_12, string);
                    dateTimeFormatHourCycle
                        != ToHourCycle({
                            string::ctor_0(
                                t_12.p(),
                                string::c_str(
                                    &raw const (*__map_iterator_5ad6::__Cr_op_arrow_const_aad06(
                                        &raw const hc_extension_it,
                                    ))
                                    .second,
                                ),
                                rt::zeroed!(allocator_i8),
                            );
                            t_12.live()
                        })
                } {
                    // Remove -hc- if it does not agree with what we used.
                    status = U_ZERO_ERROR;
                    setUnicodeKeywordValue(
                        resolved_locale,
                        {
                            let mut v_13 = rt::room!(StringPiece);
                            icu_78_ctor_i8_ptr_0e3bd(&raw mut v_13, c"hc".as_ptr());
                            v_13
                        },
                        StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                        &raw mut status,
                    );
                }
            }
        }
        let mut maybe_locale_str = rt::room!(Maybe_string);
        Intl::ToLanguageTag(&raw mut maybe_locale_str, resolved_locale);
        let _maybe_locale_str = rt::guard(&raw mut maybe_locale_str);
        if Maybe_string::IsEmpty(&raw const maybe_locale_str) {
            return MaybeDirectHandle_JSDateTimeFormat::new();
        }
        let locale_str: DirectHandle_String_ = {
            rt::temp!(t_14, string);
            DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                string::c_str({
                    Maybe_string::FromJust_const(t_14.p(), &raw const maybe_locale_str);
                    t_14.live()
                }),
                allocation_type::kYoung,
            ))
        };
        let managed_locale = Managed_Locale::From(
            isolate,
            0,
            shared_ptr_Locale::new_Locale_0(icu_78_clone_const_19204(icu_locale)),
            allocation_type::kYoung,
        );
        let managed_format = Managed_SimpleDateFormat::From(
            isolate,
            0,
            shared_ptr_SimpleDateFormat::new_SimpleDateFormat_9da7(&raw mut icu_date_format),
            allocation_type::kYoung,
        );
        let managed_interval_format = Managed_DateIntervalFormat::From(
            isolate,
            0,
            shared_ptr_DateIntervalFormat::new(std::ptr::null_mut::<rt::c_void>()),
            allocation_type::kYoung,
        );
        // Now all properties are ready, so we can allocate the result object.
        let date_time_format =
            DirectHandle_JSDateTimeFormat::new_JSDateTimeFormat(Cast_JSDateTimeFormat_JSObject_Handle(
                Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_flags(date_time_format.op_arrow().op_arrow().op_arrow(), JSDateTimeFormat_Flags::new(0));
        if date_style != js_date_time_format_date_time_style::kUndefined {
            Self::set_date_style(date_time_format.op_arrow().op_arrow().op_arrow(), date_style);
        }
        if time_style != js_date_time_format_date_time_style::kUndefined {
            Self::set_time_style(date_time_format.op_arrow().op_arrow().op_arrow(), time_style);
        }
        Self::set_hour_cycle(date_time_format.op_arrow().op_arrow().op_arrow(), dateTimeFormatHourCycle);
        Self::set_has_to_locale_string_time_zone(
            date_time_format.op_arrow().op_arrow().op_arrow(),
            !toLocaleStringTimeZone.IsEmpty(),
        );
        Self::set_explicit_components_in_options(
            date_time_format.op_arrow().op_arrow().op_arrow(),
            explicit_format_components,
        );
        Self::set_locale(
            date_time_format.op_arrow().op_arrow().op_arrow(),
            locale_str.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_locale(
            date_time_format.op_arrow().op_arrow().op_arrow(),
            managed_locale.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_simple_date_format(
            date_time_format.op_arrow().op_arrow().op_arrow(),
            managed_format.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_date_interval_format(
            date_time_format.op_arrow().op_arrow().op_arrow(),
            managed_interval_format.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle_JSDateTimeFormat::new_JSDateTimeFormat(date_time_format)
    }
}

pub static JSDateTimeFormat_CreateDateTimeFormat_generator_cache: rt::Global<LazyInstanceImpl_3948> =
    rt::Global::zeroed();

// The list comes from third_party/icu/source/i18n/unicode/udat.h.
// They're mapped to DateTimeFormat components listed at
// https://tc39.es/ecma402/#sec-datetimeformat-abstracts .
pub unsafe fn IcuDateFieldIdToDateType(field_id: i32, isolate: *mut Isolate) -> DirectHandle_String_ {
    match field_id {
        -1 => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::literal_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        1 /* UDAT_YEAR_FIELD */ | 20 /* UDAT_EXTENDED_YEAR_FIELD */ | 18 /* UDAT_YEAR_WOY_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::year_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        30 /* UDAT_YEAR_NAME_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::yearName_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        2 /* UDAT_MONTH_FIELD */ | 26 /* UDAT_STANDALONE_MONTH_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::month_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        3 /* UDAT_DATE_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::day_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        4 /* UDAT_HOUR_OF_DAY1_FIELD */ | 5 /* UDAT_HOUR_OF_DAY0_FIELD */ | 15 /* UDAT_HOUR1_FIELD */ | 16 /* UDAT_HOUR0_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::hour_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        6 /* UDAT_MINUTE_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::minute_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        7 /* UDAT_SECOND_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::second_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        9 /* UDAT_DAY_OF_WEEK_FIELD */ | 19 /* UDAT_DOW_LOCAL_FIELD */ | 25 /* UDAT_STANDALONE_DAY_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::weekday_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        14 /* UDAT_AM_PM_FIELD */ | 35 /* UDAT_AM_PM_MIDNIGHT_NOON_FIELD */ | 36 /* UDAT_FLEXIBLE_DAY_PERIOD_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::dayPeriod_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        17 /* UDAT_TIMEZONE_FIELD */ | 23 /* UDAT_TIMEZONE_RFC_FIELD */ | 24 /* UDAT_TIMEZONE_GENERIC_FIELD */ | 29 /* UDAT_TIMEZONE_SPECIAL_FIELD */ | 31 /* UDAT_TIMEZONE_LOCALIZED_GMT_OFFSET_FIELD */ | 32 /* UDAT_TIMEZONE_ISO_FIELD */ | 33 /* UDAT_TIMEZONE_ISO_LOCAL_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::timeZoneName_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        0 /* UDAT_ERA_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::era_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        8 /* UDAT_FRACTIONAL_SECOND_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::fractionalSecond_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        34 /* UDAT_RELATED_YEAR_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::relatedYear_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn FormatMillisecondsByKindToArray(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    value: DirectHandle_Object,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
    output_source: bool,
) -> MaybeDirectHandle_JSArray {
    let mut fp_iter = rt::room!(FieldPositionIterator);
    icu_78_ctor_c9646(&raw mut fp_iter);
    let _fp_iter = rt::guard(&raw mut fp_iter);
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut icu_date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    rt::large!(formatted, optional_UnicodeString);
    CallICUFormat(
        formatted,
        Managed_SimpleDateFormat_Ptr::op_deref(&raw mut icu_date_format),
        JSDateTimeFormat::explicit_components_in_options(date_time_format.op_arrow().op_arrow().op_arrow()),
        kind,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.op_arrow().op_arrow().op_arrow()),
        is_plain,
        x,
        &raw mut fp_iter,
        &raw mut status,
    );
    let _formatted = rt::guard(formatted);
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
    if !__optional_storage_base_UnicodeString::has_value(formatted as *const __optional_storage_base_UnicodeString) {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate___2),
                    message_template::kInvalidArgumentForTemporal,
                    value,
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
    {
        rt::temp!(t_1, FieldPositionIterator);
        FieldPositionIteratorToArray(
            isolate,
            optional_UnicodeString::__Cr_value_89267(formatted),
            {
                ctor_FieldPositionIterator_ref(t_1.p(), &raw const fp_iter);
                t_1.live()
            },
            output_source,
        )
    }
}

pub unsafe fn FormatMillisecondsByKindToArrayOutputSource(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    value: DirectHandle_Object,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
) -> MaybeDirectHandle_JSArray {
    FormatMillisecondsByKindToArray(isolate, date_time_format, value, kind, is_plain, x, true)
}

pub unsafe fn FormatToPartsWithTemporalSupport(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    x: DirectHandle_Object,
    output_source: bool,
    method_name: *const i8,
) -> MaybeDirectHandle_JSArray {
    // 1. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    if !Maybe_DateTimeValueRecord::To(
        &HandleDateTimeValue(isolate, date_time_format, x, method_name),
        &raw mut x_record,
    ) {
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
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
) -> MaybeDirectHandle_JSArray {
    rt::large!(formatted, UnicodeString);
    UnicodeString::ctor(formatted);
    let _formatted = rt::guard(formatted);
    let mut fp_iter = rt::room!(FieldPositionIterator);
    icu_78_ctor_c9646(&raw mut fp_iter);
    let _fp_iter = rt::guard(&raw mut fp_iter);
    let mut status: UErrorCode = U_ZERO_ERROR;
    format_FieldPositionIterator_ptr(format as *const DateFormat, value, formatted, &raw mut fp_iter, &raw mut status);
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
    {
        rt::temp!(t_1, FieldPositionIterator);
        ctor_FieldPositionIterator_ref(t_1.p(), &raw const fp_iter);
        FieldPositionIteratorToArray(isolate, formatted, t_1.live(), output_source)
    }
}

pub unsafe fn FormatMillisecondsToArrayOutputSource(
    isolate: *mut Isolate,
    format: *const SimpleDateFormat,
    value: f64,
) -> MaybeDirectHandle_JSArray {
    FormatMillisecondsToArray(isolate, format, value, true)
}

impl JSDateTimeFormat {
    pub unsafe fn FormatToParts(
        isolate: *mut Isolate,
        date_time_format: DirectHandle_JSDateTimeFormat,
        mut x: DirectHandle_Object,
        output_source: bool,
        method_name: *const i8,
    ) -> MaybeDirectHandle_JSArray {
        let factory = Isolate::factory(isolate);
        if (*v8_flags.p()).harmony_temporal.to_bool() {
            return FormatToPartsWithTemporalSupport(isolate, date_time_format, x, output_source, method_name);
        }
        if IsUndefined(x.op_deref()) {
            x = DirectHandle_Object::new_Number_DirectHandle_Number(FactoryBase_Factory::NewNumberFromInt64_0(
                factory as *mut FactoryBase_Factory,
                JSDate::CurrentTimeValue(isolate),
            ));
        } else if !Object::ToNumber_Object_DirectHandle(isolate, x).To_Object(&raw mut x) {
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
        let mut date_value = Object::NumberValue_Tagged_Object(x.op_deref());
        if !DateCache::TryTimeClip(&raw mut date_value) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidTimeValue)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
        FormatMillisecondsToArray(
            isolate,
            Managed_SimpleDateFormat_Ptr::op_deref(
                &mut rt::scoped(Managed_SimpleDateFormat::ptr(
                    Self::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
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
) -> MaybeDirectHandle_JSArray {
    let factory = Isolate::factory(isolate);
    let mut fp = FieldPosition::new();
    let _fp = rt::guard(&raw mut fp);
    let result = DirectHandle_JSArray::new_JSArray(Factory::NewJSArray(
        factory,
        0,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    let length = UnicodeString::length(formatted);
    if length == 0 {
        return MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(result);
    }
    let mut index: i32 = 0;
    let mut previous_end_pos: i32 = 0;
    let mut substring = DirectHandle_String_::new();
    while next_FieldPosition_ref(fp_iter, &raw mut fp) != 0 {
        let begin_pos = FieldPosition::getBeginIndex(&raw const fp);
        let end_pos = FieldPosition::getEndIndex(&raw const fp);
        if previous_end_pos < begin_pos {
            if !Intl::ToString_i32(isolate, formatted, previous_end_pos, begin_pos).To_String_(&raw mut substring) {
                return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
            }
            if output_source {
                Intl::AddElement_DirectHandle_String_(
                    isolate,
                    result,
                    index as u32,
                    IcuDateFieldIdToDateType(-1, isolate),
                    substring,
                    DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::source_string(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase_Factory)),
                    DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::shared_string(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase_Factory)),
                );
            } else {
                Intl::AddElement(isolate, result, index as u32, IcuDateFieldIdToDateType(-1, isolate), substring);
            }
            index = index.wrapping_add(1);
        }
        if !Intl::ToString_i32(isolate, formatted, begin_pos, end_pos).To_String_(&raw mut substring) {
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
        if output_source {
            Intl::AddElement_DirectHandle_String_(
                isolate,
                result,
                index as u32,
                IcuDateFieldIdToDateType(FieldPosition::getField(&raw const fp), isolate),
                substring,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::source_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::shared_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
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
        if !Intl::ToString_i32(isolate, formatted, previous_end_pos, length).To_String_(&raw mut substring) {
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
        if output_source {
            Intl::AddElement_DirectHandle_String_(
                isolate,
                result,
                index as u32,
                IcuDateFieldIdToDateType(-1, isolate),
                substring,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::source_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::shared_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
            );
        } else {
            Intl::AddElement(isolate, result, index as u32, IcuDateFieldIdToDateType(-1, isolate), substring);
        }
    }
    JSObject::ValidateElements(isolate, Tagged_JSObject::new_JSArray(result.op_deref()));
    MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(result)
}

impl JSDateTimeFormat {
    pub unsafe fn GetAvailableLocales() -> *const set_string { Intl::GetAvailableLocalesForDateFormat() }

    pub unsafe fn HourCycleAsString(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        match Self::hour_cycle(this) {
            js_date_time_format_hour_cycle::kUndefined => Handle_String_::new_InternalizedString(
                FactoryBase_Factory::undefined_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            js_date_time_format_hour_cycle::kH11 => Handle_String_::new_InternalizedString(
                FactoryBase_Factory::h11_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            js_date_time_format_hour_cycle::kH12 => Handle_String_::new_InternalizedString(
                FactoryBase_Factory::h12_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            js_date_time_format_hour_cycle::kH23 => Handle_String_::new_InternalizedString(
                FactoryBase_Factory::h23_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            js_date_time_format_hour_cycle::kH24 => Handle_String_::new_InternalizedString(
                FactoryBase_Factory::h24_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

pub unsafe fn AddPartForFormatRange(
    isolate: *mut Isolate,
    array: DirectHandle_JSArray,
    string: *const UnicodeString,
    index: i32,
    field: i32,
    start: i32,
    end: i32,
    tracker: *const Intl_FormatRangeSourceTracker,
) -> Maybe_bool {
    let mut substring = DirectHandle_String_::new();
    if !Intl::ToString_i32(isolate, string, start, end).To_String_(&raw mut substring) {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    Intl::AddElement_DirectHandle_String_(
        isolate,
        array,
        index as u32,
        IcuDateFieldIdToDateType(field, isolate),
        substring,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::source_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        Intl::SourceString(isolate, Intl_FormatRangeSourceTracker::GetSource(tracker, start, end)),
    );
    Just_bool_148(true)
}

// If this function return a value, it could be a throw of TypeError, or normal
// formatted string. If it return a nullopt the caller should call the fallback
// function.
pub unsafe fn FormattedToString(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
) -> optional_MaybeDirectHandle_String_ {
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(result, UnicodeString);
    ((**(formatted as *const *const FormattedValue_vtable)).toString)(result, formatted, &raw mut status);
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
        return optional_MaybeDirectHandle_String_::new_NullMaybeType_ref_0(kNullMaybe);
    }
    let mut cfpos = rt::room!(ConstrainedFieldPosition);
    icu_78_ctor_c9fb0(&raw mut cfpos);
    let _cfpos = rt::guard(&raw mut cfpos);
    while ((**(formatted as *const *const FormattedValue_vtable)).nextPosition)(
        formatted,
        &raw mut cfpos,
        &raw mut status,
    ) != 0
    {
        if ConstrainedFieldPosition::getCategory(&raw const cfpos) == UFIELD_CATEGORY_DATE_INTERVAL_SPAN as i32 {
            return {
                rt::large_temp!(t_1, UnicodeString);
                ReplaceUnicodeSpaces(t_1.p(), result);
                optional_MaybeDirectHandle_String_::new_MaybeHandle_String__0(Intl::ToString(isolate, t_1.live()))
            };
        }
    }
    optional_MaybeDirectHandle_String_::new(nullopt)
}

// A helper function to convert the FormattedDateInterval to a
// MaybeHandle<JSArray> for the implementation of formatRangeToParts.
// If this function return a value, it could be a throw of TypeError, or normal
// formatted parts in JSArray. If it return a nullopt the caller should call
// the fallback function.
pub unsafe fn FormattedDateIntervalToJSArray(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
) -> optional_MaybeDirectHandle_JSArray {
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(result, UnicodeString);
    ((**(formatted as *const *const FormattedValue_vtable)).toString)(result, formatted, &raw mut status);
    let _result = rt::guard(result);
    {
        rt::large_temp!(t_1, UnicodeString);
        ReplaceUnicodeSpaces(t_1.p(), result);
        icu_78_op_assign_UnicodeString_ref_c40d1(result, t_1.live())
    };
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
    let mut index: i32 = 0;
    let mut previous_end_pos: i32 = 0;
    let mut tracker = rt::room!(Intl_FormatRangeSourceTracker);
    Intl_FormatRangeSourceTracker::ctor(&raw mut tracker);
    let mut output_range: bool = false;
    while ((**(formatted as *const *const FormattedValue_vtable)).nextPosition)(
        formatted,
        &raw mut cfpos,
        &raw mut status,
    ) != 0
    {
        let category = ConstrainedFieldPosition::getCategory(&raw const cfpos);
        let field = ConstrainedFieldPosition::getField(&raw const cfpos);
        let start = ConstrainedFieldPosition::getStart(&raw const cfpos);
        let limit = ConstrainedFieldPosition::getLimit(&raw const cfpos);
        if category == UFIELD_CATEGORY_DATE_INTERVAL_SPAN as i32 {
            output_range = true;
            Intl_FormatRangeSourceTracker::Add(&raw mut tracker, field, start, limit);
        } else {
            if start > previous_end_pos {
                // Add "literal" from the previous end position to the start if
                // necessary.
                let maybe_added = AddPartForFormatRange(
                    isolate,
                    array,
                    result,
                    index,
                    -1,
                    previous_end_pos,
                    start,
                    &raw const tracker,
                );
                if maybe_added.IsEmpty() {
                    return optional_MaybeDirectHandle_JSArray::new_Handle_JSArray_0(Handle_JSArray::new());
                }
                previous_end_pos = start;
                index = index.wrapping_add(1);
            }
            let maybe_added =
                AddPartForFormatRange(isolate, array, result, index, field, start, limit, &raw const tracker);
            if maybe_added.IsEmpty() {
                return optional_MaybeDirectHandle_JSArray::new_Handle_JSArray_0(Handle_JSArray::new());
            }
            previous_end_pos = limit;
            index = index.wrapping_add(1);
        }
    }
    let end = UnicodeString::length(result);
    // Add "literal" in the end if necessary.
    if end > previous_end_pos {
        let maybe_added =
            AddPartForFormatRange(isolate, array, result, index, -1, previous_end_pos, end, &raw const tracker);
        if maybe_added.IsEmpty() {
            return optional_MaybeDirectHandle_JSArray::new_Handle_JSArray_0(Handle_JSArray::new());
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
        return optional_MaybeDirectHandle_JSArray::new_NullMaybeType_ref_0(kNullMaybe);
    }
    JSObject::ValidateElements(isolate, Tagged_JSObject::new_JSArray(array.op_deref()));
    if output_range {
        return optional_MaybeDirectHandle_JSArray::new_DirectHandle_JSArray_0(array);
    }
    optional_MaybeDirectHandle_JSArray::new(nullopt)
}

// https://tc39.es/ecma262/#sec-partitiondatetimerangepattern
pub unsafe fn PartitionDateTimeRangePattern_JSArray_f8da(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    mut x: f64,
    mut y: f64,
    method_name: *const i8,
) -> optional_MaybeDirectHandle_JSArray {
    // 1. Let x be TimeClip(x).
    // 2. If x is NaN, throw a RangeError exception.
    if !DateCache::TryTimeClip(&raw mut x) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidTimeValue)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional_MaybeDirectHandle_JSArray::new_NullMaybeType_ref_0(kNullMaybe);
    }
    // 3. Let y be TimeClip(y).
    // 4. If y is NaN, throw a RangeError exception.
    if !DateCache::TryTimeClip(&raw mut y) {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate___2), message_template::kInvalidTimeValue)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional_MaybeDirectHandle_JSArray::new_NullMaybeType_ref_0(kNullMaybe);
    }
    let mut format = LazyCreateDateIntervalFormat(
        isolate,
        date_time_format,
        pattern_kind::kDate,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.op_arrow().op_arrow().op_arrow()),
    );
    let _format = rt::guard(&raw mut format);
    if format.get().is_null() {
        let isolate___3 = isolate;
        Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___3), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional_MaybeDirectHandle_JSArray::new_NullMaybeType_ref_0(kNullMaybe);
    }
    let mut date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _date_format = rt::guard(&raw mut date_format);
    let this_1 = Managed_SimpleDateFormat_Ptr::op_arrow(&raw mut date_format) as *const DateFormat;
    let calendar: *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar =
        ((**(this_1 as *const *const DateFormat_vtable)).getCalendar)(this_1);
    // is_plain is false since this is a non-Temporal codepath
    CallICUFormatRange_JSArray_5fbf(isolate, date_time_format, format.get(), calendar, false, x, y)
}

pub unsafe fn PartitionDateTimeRangePattern_String__FormattedToString(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    mut x: f64,
    mut y: f64,
    method_name: *const i8,
) -> optional_MaybeDirectHandle_String_ {
    // 1. Let x be TimeClip(x).
    // 2. If x is NaN, throw a RangeError exception.
    if !DateCache::TryTimeClip(&raw mut x) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidTimeValue)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional_MaybeDirectHandle_String_::new_NullMaybeType_ref_0(kNullMaybe);
    }
    // 3. Let y be TimeClip(y).
    // 4. If y is NaN, throw a RangeError exception.
    if !DateCache::TryTimeClip(&raw mut y) {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate___2), message_template::kInvalidTimeValue)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional_MaybeDirectHandle_String_::new_NullMaybeType_ref_0(kNullMaybe);
    }
    let mut format = LazyCreateDateIntervalFormat(
        isolate,
        date_time_format,
        pattern_kind::kDate,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.op_arrow().op_arrow().op_arrow()),
    );
    let _format = rt::guard(&raw mut format);
    if format.get().is_null() {
        let isolate___3 = isolate;
        Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___3), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return optional_MaybeDirectHandle_String_::new_NullMaybeType_ref_0(kNullMaybe);
    }
    let mut date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _date_format = rt::guard(&raw mut date_format);
    let this_1 = Managed_SimpleDateFormat_Ptr::op_arrow(&raw mut date_format) as *const DateFormat;
    let calendar: *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar =
        ((**(this_1 as *const *const DateFormat_vtable)).getCalendar)(this_1);
    // is_plain is false since this is a non-Temporal codepath
    CallICUFormatRange_String__FormattedToString(isolate, date_time_format, format.get(), calendar, false, x, y)
}

pub unsafe fn CallICUFormatRange_JSArray_5fbf(
    isolate: *mut Isolate,
    date_time_Format: DirectHandle_JSDateTimeFormat,
    format: *const DateIntervalFormat,
    calendar: *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar,
    is_plain: bool,
    x: f64,
    y: f64,
) -> optional_MaybeDirectHandle_JSArray {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut c1 = unique_ptr_Calendar::new_default_delete_Calendar_0_Calendar_ptr(((**(calendar
        as *const *const Calendar_vtable))
        .clone)(calendar));
    let _c1 = rt::guard(&raw mut c1);
    let mut c2 = unique_ptr_Calendar::new_default_delete_Calendar_0_Calendar_ptr(((**(calendar
        as *const *const Calendar_vtable))
        .clone)(calendar));
    let _c2 = rt::guard(&raw mut c2);
    crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar::setTime(c1.op_arrow(), x, &raw mut status);
    crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar::setTime(c2.op_arrow(), y, &raw mut status);
    if is_plain {
        setTimeZone(c1.op_arrow(), getGMT());
        setTimeZone(c2.op_arrow(), getGMT());
    }
    // We need to format by Calendar because we need the Gregorian change
    // adjustment already in the SimpleDateFormat to set the correct value of date
    // older than Oct 15, 1582.
    let mut formatted = rt::room!(FormattedDateInterval);
    formatToValue(
        &raw mut formatted,
        format,
        c1.op_deref_Calendar_ptr_0(),
        c2.op_deref_Calendar_ptr_0(),
        &raw mut status,
    );
    let _formatted = rt::guard(&raw mut formatted);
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
        return optional_MaybeDirectHandle_JSArray::new_NullMaybeType_ref_0(kNullMaybe);
    }
    FormattedDateIntervalToJSArray(isolate, &raw const formatted.base)
}

pub unsafe fn CallICUFormatRange_String__FormattedToString(
    isolate: *mut Isolate,
    date_time_Format: DirectHandle_JSDateTimeFormat,
    format: *const DateIntervalFormat,
    calendar: *const crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar,
    is_plain: bool,
    x: f64,
    y: f64,
) -> optional_MaybeDirectHandle_String_ {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut c1 = unique_ptr_Calendar::new_default_delete_Calendar_0_Calendar_ptr(((**(calendar
        as *const *const Calendar_vtable))
        .clone)(calendar));
    let _c1 = rt::guard(&raw mut c1);
    let mut c2 = unique_ptr_Calendar::new_default_delete_Calendar_0_Calendar_ptr(((**(calendar
        as *const *const Calendar_vtable))
        .clone)(calendar));
    let _c2 = rt::guard(&raw mut c2);
    crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar::setTime(c1.op_arrow(), x, &raw mut status);
    crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar::setTime(c2.op_arrow(), y, &raw mut status);
    if is_plain {
        setTimeZone(c1.op_arrow(), getGMT());
        setTimeZone(c2.op_arrow(), getGMT());
    }
    // We need to format by Calendar because we need the Gregorian change
    // adjustment already in the SimpleDateFormat to set the correct value of date
    // older than Oct 15, 1582.
    let mut formatted = rt::room!(FormattedDateInterval);
    formatToValue(
        &raw mut formatted,
        format,
        c1.op_deref_Calendar_ptr_0(),
        c2.op_deref_Calendar_ptr_0(),
        &raw mut status,
    );
    let _formatted = rt::guard(&raw mut formatted);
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
        return optional_MaybeDirectHandle_String_::new_NullMaybeType_ref_0(kNullMaybe);
    }
    FormattedToString(isolate, &raw const formatted.base)
}

pub unsafe fn FormatRangeCommonWithTemporalSupport_JSArray_be47(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    mut x_obj: DirectHandle_Object,
    mut y_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSArray {
    let x_is_temporal = IsTemporalObject(x_obj);
    let y_is_temporal = IsTemporalObject(y_obj);
    // 4. Let x be ?ToDateTimeFormattable(startDate).
    if !x_is_temporal {
        if !Object::ToNumber_Object_DirectHandle(isolate, x_obj).To_Object(&raw mut x_obj) {
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
    }
    // 4. Let y be ?ToDateTimeFormattable(startDate).
    if !y_is_temporal {
        if !Object::ToNumber_Object_DirectHandle(isolate, y_obj).To_Object(&raw mut y_obj) {
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
    }
    // 5. If either of ! IsTemporalObject(x) or ! IsTemporalObject(y) is true,
    // then
    if x_is_temporal || y_is_temporal {
        // a. If ! SameTemporalType(x, y) is false, throw a TypeError exception.
        if !SameTemporalType(x_obj, y_obj) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_Object(
                        Isolate::factory(isolate__),
                        message_template::kInvalidArgumentForTemporal,
                        y_obj,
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
    }
    // 6. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    if !Maybe_DateTimeValueRecord::To(
        &HandleDateTimeValue(isolate, date_time_format, x_obj, method_name),
        &raw mut x_record,
    ) {
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    // 7. Let y be ? HandleDateTimeValue(dateTimeFormat, y).
    let mut y_record = rt::room!(DateTimeValueRecord);
    if !Maybe_DateTimeValueRecord::To(
        &HandleDateTimeValue(isolate, date_time_format, y_obj, method_name),
        &raw mut y_record,
    ) {
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    let mut format = LazyCreateDateIntervalFormat(
        isolate,
        date_time_format,
        x_record.kind,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.op_arrow().op_arrow().op_arrow()),
    );
    let _format = rt::guard(&raw mut format);
    if format.get().is_null() {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___2), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    let mut icu_date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    let mut result = CallICUFormatRange_JSArray_5fbf(
        isolate,
        date_time_format,
        format.get(),
        {
            let this_1 = Managed_SimpleDateFormat_Ptr::op_arrow(&raw mut icu_date_format) as *const DateFormat;
            ((**(this_1 as *const *const DateFormat_vtable)).getCalendar)(this_1)
        },
        x_record.is_plain,
        x_record.epoch_milliseconds,
        y_record.epoch_milliseconds,
    );
    if result.base.base.base.base.base.has_value() {
        return *optional_MaybeDirectHandle_JSArray::op_deref(&raw mut result);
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
    date_time_format: DirectHandle_JSDateTimeFormat,
    mut x_obj: DirectHandle_Object,
    mut y_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_String_ {
    let x_is_temporal = IsTemporalObject(x_obj);
    let y_is_temporal = IsTemporalObject(y_obj);
    // 4. Let x be ?ToDateTimeFormattable(startDate).
    if !x_is_temporal {
        if !Object::ToNumber_Object_DirectHandle(isolate, x_obj).To_Object(&raw mut x_obj) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
    }
    // 4. Let y be ?ToDateTimeFormattable(startDate).
    if !y_is_temporal {
        if !Object::ToNumber_Object_DirectHandle(isolate, y_obj).To_Object(&raw mut y_obj) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
    }
    // 5. If either of ! IsTemporalObject(x) or ! IsTemporalObject(y) is true,
    // then
    if x_is_temporal || y_is_temporal {
        // a. If ! SameTemporalType(x, y) is false, throw a TypeError exception.
        if !SameTemporalType(x_obj, y_obj) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_Object(
                        Isolate::factory(isolate__),
                        message_template::kInvalidArgumentForTemporal,
                        y_obj,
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
    }
    // 6. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    if !Maybe_DateTimeValueRecord::To(
        &HandleDateTimeValue(isolate, date_time_format, x_obj, method_name),
        &raw mut x_record,
    ) {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    // 7. Let y be ? HandleDateTimeValue(dateTimeFormat, y).
    let mut y_record = rt::room!(DateTimeValueRecord);
    if !Maybe_DateTimeValueRecord::To(
        &HandleDateTimeValue(isolate, date_time_format, y_obj, method_name),
        &raw mut y_record,
    ) {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut format = LazyCreateDateIntervalFormat(
        isolate,
        date_time_format,
        x_record.kind,
        JSDateTimeFormat::date_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::time_style(date_time_format.op_arrow().op_arrow().op_arrow()),
        JSDateTimeFormat::has_to_locale_string_time_zone(date_time_format.op_arrow().op_arrow().op_arrow()),
    );
    let _format = rt::guard(&raw mut format);
    if format.get().is_null() {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___2), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut icu_date_format = Managed_SimpleDateFormat::ptr(
        JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
    );
    let _icu_date_format = rt::guard(&raw mut icu_date_format);
    let mut result = CallICUFormatRange_String__FormattedToString(
        isolate,
        date_time_format,
        format.get(),
        {
            let this_1 = Managed_SimpleDateFormat_Ptr::op_arrow(&raw mut icu_date_format) as *const DateFormat;
            ((**(this_1 as *const *const DateFormat_vtable)).getCalendar)(this_1)
        },
        x_record.is_plain,
        x_record.epoch_milliseconds,
        y_record.epoch_milliseconds,
    );
    if result.base.base.base.base.base.has_value() {
        return *optional_MaybeDirectHandle_String_::op_deref(&raw mut result);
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
    date_time_format: DirectHandle_JSDateTimeFormat,
    mut x_obj: DirectHandle_Object,
    mut y_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSArray {
    if !Object::ToNumber_Object_DirectHandle(isolate, x_obj).To_Object(&raw mut x_obj) {
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    let x = Object::NumberValue_Tagged_Object(x_obj.op_deref());
    if !Object::ToNumber_Object_DirectHandle(isolate, y_obj).To_Object(&raw mut y_obj) {
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    let y = Object::NumberValue_Tagged_Object(y_obj.op_deref());
    let mut result = PartitionDateTimeRangePattern_JSArray_f8da(isolate, date_time_format, x, y, method_name);
    if result.base.base.base.base.base.has_value() {
        return *optional_MaybeDirectHandle_JSArray::op_deref(&raw mut result);
    }
    FormatMillisecondsToArrayOutputSource(
        isolate,
        Managed_SimpleDateFormat_Ptr::op_deref(
            &mut rt::scoped(Managed_SimpleDateFormat::ptr(
                JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ))
            .0,
        ),
        x,
    )
}

pub unsafe fn FormatRangeCommon_String__e8a5(
    isolate: *mut Isolate,
    date_time_format: DirectHandle_JSDateTimeFormat,
    mut x_obj: DirectHandle_Object,
    mut y_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_String_ {
    if !Object::ToNumber_Object_DirectHandle(isolate, x_obj).To_Object(&raw mut x_obj) {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let x = Object::NumberValue_Tagged_Object(x_obj.op_deref());
    if !Object::ToNumber_Object_DirectHandle(isolate, y_obj).To_Object(&raw mut y_obj) {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let y = Object::NumberValue_Tagged_Object(y_obj.op_deref());
    let mut result =
        PartitionDateTimeRangePattern_String__FormattedToString(isolate, date_time_format, x, y, method_name);
    if result.base.base.base.base.base.has_value() {
        return *optional_MaybeDirectHandle_String_::op_deref(&raw mut result);
    }
    FormatDateTime(
        isolate,
        Managed_SimpleDateFormat_Ptr::op_deref(
            &mut rt::scoped(Managed_SimpleDateFormat::ptr(
                JSDateTimeFormat::icu_simple_date_format(date_time_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ))
            .0,
        ),
        x,
    )
}

impl JSDateTimeFormat {
    pub unsafe fn FormatRange(
        isolate: *mut Isolate,
        date_time_format: DirectHandle_JSDateTimeFormat,
        x: DirectHandle_Object,
        y: DirectHandle_Object,
        method_name: *const i8,
    ) -> MaybeDirectHandle_String_ {
        // Track newer feature formatRange and formatRangeToParts.
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDateTimeFormatRange);
        if (*v8_flags.p()).harmony_temporal.to_bool() {
            // For Temporal enable support.
            return FormatRangeCommonWithTemporalSupport_String__0754(isolate, date_time_format, x, y, method_name);
        }
        // Pre Temporal implementation.
        FormatRangeCommon_String__e8a5(isolate, date_time_format, x, y, method_name)
    }

    pub unsafe fn FormatRangeToParts(
        isolate: *mut Isolate,
        date_time_format: DirectHandle_JSDateTimeFormat,
        x: DirectHandle_Object,
        y: DirectHandle_Object,
        method_name: *const i8,
    ) -> MaybeDirectHandle_JSArray {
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
    pub locale_: TaggedMember_String_,
    pub icu_locale_: TaggedMember_Foreign,
    pub icu_simple_date_format_: TaggedMember_Foreign,
    pub icu_date_interval_format_: TaggedMember_Foreign,
    pub bound_format_: TaggedMember_Union_JSFunction_Undefined,
    pub flags_: internal_SmiBitFieldMember_Flags_a80bf,
}

// ecma-402/#sec-todatetimeoptions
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

// ecma-402/#sec-properties-of-intl-datetimeformat-instances
pub type JSDateTimeFormat_DateTimeStyle = i32;
pub mod js_date_time_format_date_time_style {
    pub const kUndefined: i32 = 0;
    pub const kFull: i32 = 1;
    pub const kLong: i32 = 2;
    pub const kMedium: i32 = 3;
    pub const kShort: i32 = 4;
}

// enum for "hourCycle" option.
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
    pub base: internal_BitFieldGroup_Flags_u32_76aba,
}

impl JSDateTimeFormat_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_76aba::new(p1) } }

    #[inline]
    pub unsafe fn hour_cycle(self) -> JSDateTimeFormat_HourCycle { self.base.get_BitField_HourCycle_0_3() }

    #[inline]
    pub unsafe fn with_hour_cycle(self, value: JSDateTimeFormat_HourCycle) -> Self {
        self.base.with_BitField_HourCycle_0_3(value)
    }

    #[inline]
    pub unsafe fn date_style(self) -> JSDateTimeFormat_DateTimeStyle { self.base.get_BitField_DateTimeStyle_3_3() }

    #[inline]
    pub unsafe fn with_date_style(self, value: JSDateTimeFormat_DateTimeStyle) -> Self {
        self.base.with_BitField_DateTimeStyle_3_3(value)
    }

    #[inline]
    pub unsafe fn time_style(self) -> JSDateTimeFormat_DateTimeStyle { self.base.get_BitField_DateTimeStyle_6_3() }

    #[inline]
    pub unsafe fn with_time_style(self, value: JSDateTimeFormat_DateTimeStyle) -> Self {
        self.base.with_BitField_DateTimeStyle_6_3(value)
    }

    #[inline]
    pub unsafe fn explicit_components_in_options(self) -> i32 { self.base.get_BitField_i32_10_11() }

    #[inline]
    pub unsafe fn with_explicit_components_in_options(self, value: i32) -> Self {
        self.base.with_BitField_i32_10_11(value)
    }
}

impl JSDateTimeFormat {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
