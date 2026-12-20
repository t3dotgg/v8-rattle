// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-temporal-objects-inl.h, src/objects/js-temporal-objects.cc, src/objects/js-temporal-objects.h

use crate::include::v8_internal::{ManagedTypeId, managed_type_id};
use crate::include::v8_maybe::{
    JustVoid, Just_AnyCalendarKind, Just_AnyCalendarKind_148, Just_ArithmeticOverflow_148, Just_CombinedRecord,
    Just_DifferenceSettings, Just_Disambiguation_148, Just_DurationRecord_148, Just_I128Nanoseconds,
    Just_OffsetDisambiguation, Just_OwnedRelativeTo, Just_PartialDate, Just_PartialDateTime, Just_PartialDuration,
    Just_PartialTime, Just_PartialZonedDateTime, Just_Precision, Just_Precision_148, Just_Ptr, Just_RelativeTo,
    Just_ShouldThrow_148, Just_TimeRecord, Just_TimeZone, Just_TransitionDirection, Just_ZDTOptions, Just_bool_148,
    Just_f64, Just_f64_148, Just_i32_148, Just_i8, Just_isize, Just_optional_Unit, Just_optional_f64,
    Just_optional_isize, Just_string, Just_string_148, Just_u32_148, Just_u8_148, Just_unique_ptr_Duration,
    Just_unique_ptr_Instant, Just_unique_ptr_ParsedDate, Just_unique_ptr_ParsedDateTime,
    Just_unique_ptr_ParsedZonedDateTime, Just_unique_ptr_PlainDate, Just_unique_ptr_PlainDateTime,
    Just_unique_ptr_PlainMonthDay, Just_unique_ptr_PlainTime, Just_unique_ptr_PlainYearMonth,
    Just_unique_ptr_ZonedDateTime, Maybe_AnyCalendarKind, Maybe_ArithmeticOverflow, Maybe_CombinedRecord,
    Maybe_DifferenceSettings, Maybe_Disambiguation, Maybe_DisplayCalendar, Maybe_DisplayOffset, Maybe_DisplayTimeZone,
    Maybe_DurationRecord, Maybe_I128Nanoseconds, Maybe_OffsetDisambiguation, Maybe_OwnedRelativeTo, Maybe_PartialDate,
    Maybe_PartialDateTime, Maybe_PartialDuration, Maybe_PartialTime, Maybe_PartialZonedDateTime, Maybe_Precision,
    Maybe_Ptr, Maybe_RelativeTo, Maybe_TimeRecord, Maybe_TimeZone, Maybe_TransitionDirection, Maybe_ZDTOptions,
    Maybe_bool, Maybe_f64, Maybe_i32, Maybe_i8, Maybe_isize, Maybe_optional_Unit, Maybe_optional_Value,
    Maybe_optional_f64, Maybe_optional_isize, Maybe_string, Maybe_u32, Maybe_u8, Maybe_unique_ptr_Duration,
    Maybe_unique_ptr_Instant, Maybe_unique_ptr_ParsedDate, Maybe_unique_ptr_ParsedDateTime,
    Maybe_unique_ptr_ParsedZonedDateTime, Maybe_unique_ptr_PlainDate, Maybe_unique_ptr_PlainDateTime,
    Maybe_unique_ptr_PlainMonthDay, Maybe_unique_ptr_PlainTime, Maybe_unique_ptr_PlainYearMonth,
    Maybe_unique_ptr_ZonedDateTime, Maybe_void, kNullMaybe, v8_Maybe_RoundingMode_cbc18,
};
use crate::include::v8_platform::Platform;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::reference_wrapper::{ref__Provider, reference_wrapper_Provider};
use crate::lib::__math::traits::{isfinite_f64, isinf_f64, isnan_f64};
use crate::lib::__memory::shared_ptr::{
    shared_ptr_Duration, shared_ptr_Instant, shared_ptr_PlainDate, shared_ptr_PlainDateTime, shared_ptr_PlainMonthDay,
    shared_ptr_PlainTime, shared_ptr_PlainYearMonth, shared_ptr_ZonedDateTime, shared_ptr_const_PlainDate,
    shared_ptr_const_ZonedDateTime,
};
use crate::lib::__optional::make_optional::make_optional_optional_Unit_0;
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__optional::optional::{
    __optional_copy_assign_base_i32_1, __optional_copy_base_i32_1, __optional_destruct_base_i32_1,
    __optional_move_assign_base_i32_1, __optional_move_base_i32_1, __optional_storage_base_i32,
    __optional_storage_base_string, optional_i32, optional_string,
};
use crate::lib::ctype::tolower;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{Uint128High64, Uint128Low64, int128, uint128};
use crate::lib::third_party::abseil_cpp::absl::numeric::int128_have_intrinsic::op_mul;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::temporal_rs_AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow_Value,
temporal_rs_ArithmeticOverflow};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::temporal_rs_DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::temporal_rs_Disambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::{DisplayCalendar_Value,
temporal_rs_DisplayCalendar};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::{DisplayOffset_Value,
temporal_rs_DisplayOffset};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::{DisplayTimeZone_Value,
temporal_rs_DisplayTimeZone};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ErrorKind::temporal_rs_ErrorKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::I128Nanoseconds::temporal_rs_I128Nanoseconds;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::temporal_rs_OffsetDisambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::ParsedDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDateTime::ParsedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedZonedDateTime::ParsedZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::temporal_rs_PartialDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDateTime::temporal_rs_PartialDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDuration::temporal_rs_PartialDuration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::temporal_rs_PartialTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialZonedDateTime::temporal_rs_PartialZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Precision::temporal_rs_Precision;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RelativeTo::temporal_rs_RelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::temporal_rs_RoundingMode;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::temporal_rs_RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Sign::temporal_rs_Sign;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::temporal_rs_ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::temporal_rs_TransitionDirection;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::temporal_rs_Unit;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{result_03af,
    result_6482, result_OwnedRelativeTo_TemporalError, result_TimeZone_TemporalError, result_a136, result_a482, result_a930, result_ad16,
    result_bool_TemporalError, result_c981, result_c9b7, result_d01c, result_ed68, result_f64_TemporalError, result_i8_TemporalError,
result_isize_TemporalError, result_string_TemporalError, result_unique_ptr_Instant_TemporalError};
use crate::src::api::api::{ToCData_fn_80, Utils};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_i32_f64, IsValueInRangeForNumericType_isize_f64, IsValueInRangeForNumericType_u8_f64,
};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{allocation_type, kThrowOnError, to_primitive_hint};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::flags::{
    CalendarFieldsFlags, op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag,
    op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag,
};
use crate::src::copies::lib::__algorithm::transform::transform_3898;
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_0a004, __Cr_function_fn_2711a, __Cr_function_fn_56624, __Cr_function_fn_6c840,
    __Cr_function_fn_775db, __Cr_function_fn_86e41, __Cr_function_fn_a0937, __Cr_function_fn_a7b04,
    __Cr_function_fn_b016a, __Cr_function_fn_beb4f, __Cr_function_fn_c0bde, __Cr_function_fn_d40d8,
    __Cr_function_fn_d9d6f, __Cr_function_fn_edfd8,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate, unique_ptr_ParsedDateTime,
    unique_ptr_ParsedZonedDateTime, unique_ptr_PlainDate, unique_ptr_PlainDateTime, unique_ptr_PlainMonthDay,
    unique_ptr_PlainTime, unique_ptr_PlainYearMonth, unique_ptr_ZonedDateTime,
};
use crate::src::copies::lib::__optional::comparison::{op_eq_Unit_Unit_0, op_eq_Unit_Value_0};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_RoundingMode_e512e, __optional_copy_assign_base_TimeZone_1, __optional_copy_assign_base_Value_1,
    __optional_copy_assign_base_string_view_1, __optional_copy_assign_base_u16_1, __optional_copy_assign_base_u8_1,
    __optional_copy_base_TimeZone_1, __optional_copy_base_Value_1, __optional_copy_base_string_view_1,
    __optional_copy_base_u16_1, __optional_copy_base_u8_1, __optional_destruct_base_TimeZone_1,
    __optional_destruct_base_Value_1, __optional_destruct_base_string_view_1, __optional_destruct_base_u16_1,
    __optional_destruct_base_u8_1, __optional_move_assign_base_TimeZone_1, __optional_move_assign_base_Value_1,
    __optional_move_assign_base_string_view_1, __optional_move_assign_base_u16_1, __optional_move_assign_base_u8_1,
    __optional_move_base_TimeZone_1, __optional_move_base_Value_1, __optional_move_base_string_view_1,
    __optional_move_base_u16_1, __optional_move_base_u8_1, __optional_storage_base_TimeZone,
    __optional_storage_base_Value, __optional_storage_base_string_view, __optional_storage_base_u16,
    __optional_storage_base_u8, optional_AnyCalendarKind, optional_ArithmeticOverflow, optional_Disambiguation,
    optional_DisplayCalendar, optional_DisplayOffset, optional_DisplayTimeZone, optional_OffsetDisambiguation,
    optional_OwnedRelativeTo, optional_PartialDate, optional_TemporalError, optional_TimeZone,
    optional_TransitionDirection, optional_Unit, optional_Value, optional_bool, optional_f64, optional_i8,
    optional_isize, optional_optional_Unit, optional_optional_Value, optional_string_view, optional_u16, optional_u32,
    optional_u8, optional_unique_ptr_Duration, optional_unique_ptr_Instant, optional_unique_ptr_ParsedDate,
    optional_unique_ptr_ParsedDateTime, optional_unique_ptr_ParsedZonedDateTime, optional_unique_ptr_PlainDate,
    optional_unique_ptr_PlainDateTime, optional_unique_ptr_PlainMonthDay, optional_unique_ptr_PlainTime,
    optional_unique_ptr_PlainYearMonth, optional_unique_ptr_ZonedDateTime,
};
use crate::src::copies::lib::array::{
    __Cr_array_RoundingMode_9_0aeab, array_DisplayOffset_2, array_DisplayTimeZone_3, array_optional_Value_21,
    array_string_view_21, to_array_ArithmeticOverflow_2, to_array_Disambiguation_4, to_array_DisplayCalendar_4,
    to_array_OffsetDisambiguation_4, to_array_TransitionDirection_2, to_array_const_string_view_2,
    to_array_const_string_view_3, to_array_const_string_view_4, to_array_const_string_view_9,
};
use crate::src::copies::lib::span::{
    __Cr_span_const_RoundingMode_86801, span_const_ArithmeticOverflow, span_const_Disambiguation,
    span_const_DisplayCalendar, span_const_DisplayOffset, span_const_DisplayTimeZone, span_const_OffsetDisambiguation,
    span_const_TransitionDirection, span_const_optional_Value, span_const_string_view,
};
use crate::src::copies::lib::string_view::u16string_view;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_BigInt, DirectHandle_CppGCManaged_Duration, DirectHandle_CppGCManaged_Instant,
    DirectHandle_CppGCManaged_PlainDate, DirectHandle_CppGCManaged_PlainDateTime,
    DirectHandle_CppGCManaged_PlainMonthDay, DirectHandle_CppGCManaged_PlainTime,
    DirectHandle_CppGCManaged_PlainYearMonth, DirectHandle_CppGCManaged_ZonedDateTime, DirectHandle_HeapObject,
    DirectHandle_JSFunction, DirectHandle_JSReceiver, DirectHandle_JSTemporalDuration, DirectHandle_JSTemporalInstant,
    DirectHandle_JSTemporalPlainDate, DirectHandle_JSTemporalPlainDateTime, DirectHandle_JSTemporalPlainMonthDay,
    DirectHandle_JSTemporalPlainTime, DirectHandle_JSTemporalPlainYearMonth, DirectHandle_JSTemporalZonedDateTime,
    DirectHandle_Map, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Number, DirectHandle_Object,
    DirectHandle_String_, Handle_String_, direct_handle_Smi,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_BigInt, MaybeDirectHandle_JSTemporalDuration, MaybeDirectHandle_JSTemporalInstant,
    MaybeDirectHandle_JSTemporalPlainDate, MaybeDirectHandle_JSTemporalPlainDateTime,
    MaybeDirectHandle_JSTemporalPlainMonthDay, MaybeDirectHandle_JSTemporalPlainTime,
    MaybeDirectHandle_JSTemporalPlainYearMonth, MaybeDirectHandle_JSTemporalZonedDateTime, MaybeDirectHandle_Number,
    MaybeDirectHandle_Object, MaybeDirectHandle_Oddball, MaybeDirectHandle_Smi, MaybeDirectHandle_String_,
    MaybeDirectHandle_cb1e, kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::init::v8::V8;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_05e8, Cast_08e6, Cast_1c6c, Cast_2fa2, Cast_4282, Cast_4d27, Cast_4eef, Cast_5164, Cast_6522, Cast_6f86,
    Cast_7768, Cast_7898, Cast_8fc5, Cast_9537, Cast_HeapObject_JSReceiver_Tagged, Cast_HeapObject_Object_Tagged,
    Cast_JSFunction_JSFunction_Tagged, Cast_JSReceiver_1f51, Cast_JSReceiver_335f, Cast_JSReceiver_Object_DirectHandle,
    Cast_Number_Object_Tagged, Cast_String__Object_DirectHandle, Cast_String__Object_Tagged, Cast_ae1d, Cast_bb4e,
    Cast_caf9, Cast_cd0f, Cast_ce6d, Cast_f3a0, Cast_fc90,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::{
    HeapObject, IsJSReceiver, IsJSTemporalDuration, IsJSTemporalInstant, IsJSTemporalZonedDateTime, IsString,
};
use crate::src::objects::instance_type::{
    IsJSReceiver_InstanceType, IsJSTemporalPlainDateTime_InstanceType, IsJSTemporalPlainDate_InstanceType,
    IsJSTemporalPlainMonthDay_InstanceType, IsJSTemporalPlainTime_InstanceType,
    IsJSTemporalPlainYearMonth_InstanceType, IsJSTemporalZonedDateTime_InstanceType, IsString_InstanceType,
};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_date_time_format::{
    JSDateTimeFormat, js_date_time_format_defaults_option, js_date_time_format_required_option,
};
use crate::src::objects::js_duration_format::JSDurationFormat;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_temporal_helpers::{DurationRecord, TimeDurationRecord};
use crate::src::objects::js_temporal_zoneinfo64::ZoneInfo64Provider;
use crate::src::objects::managed::{
    CppGCManaged_Duration, CppGCManaged_Duration_Ptr, CppGCManaged_Instant, CppGCManaged_Instant_Ptr,
    CppGCManaged_PlainDate, CppGCManaged_PlainDateTime, CppGCManaged_PlainDateTime_Ptr, CppGCManaged_PlainDate_Ptr,
    CppGCManaged_PlainMonthDay, CppGCManaged_PlainMonthDay_Ptr, CppGCManaged_PlainTime, CppGCManaged_PlainTime_Ptr,
    CppGCManaged_PlainYearMonth, CppGCManaged_PlainYearMonth_Ptr, CppGCManaged_ZonedDateTime,
    CppGCManaged_ZonedDateTime_Ptr,
};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::{IsHeapObject, IsHeapObject_Tagged_HeapObject, IsNumber};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::option_utils::{
    GetOptionsObject, GetStringOption_ArithmeticOverflow, GetStringOption_Disambiguation,
    GetStringOption_DisplayCalendar, GetStringOption_DisplayOffset, GetStringOption_DisplayTimeZone,
    GetStringOption_OffsetDisambiguation, GetStringOption_TransitionDirection, GetStringOption_optional_Value,
    internal_GetStringOption_RoundingMode_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_a7e95,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::objects::tagged::{
    Tagged_CppGCManaged_Duration, Tagged_CppGCManaged_Instant, Tagged_CppGCManaged_PlainDate,
    Tagged_CppGCManaged_PlainDateTime, Tagged_CppGCManaged_PlainMonthDay, Tagged_CppGCManaged_PlainTime,
    Tagged_CppGCManaged_PlainYearMonth, Tagged_CppGCManaged_ZonedDateTime, Tagged_HeapObject, Tagged_Object,
};
use crate::src::objects::tagged_field::{
    TaggedMember_CppGCManaged_Duration, TaggedMember_CppGCManaged_Instant, TaggedMember_CppGCManaged_PlainDate,
    TaggedMember_CppGCManaged_PlainDateTime, TaggedMember_CppGCManaged_PlainMonthDay,
    TaggedMember_CppGCManaged_PlainTime, TaggedMember_CppGCManaged_PlainYearMonth,
    TaggedMember_CppGCManaged_ZonedDateTime,
};
use crate::src::strings::string_builder::IncrementalStringBuilder;

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn instant(this: *const Self) -> Tagged_CppGCManaged_Instant { (*this).instant_.load() }

    #[inline]
    pub unsafe fn set_instant(this: *mut Self, value: Tagged_CppGCManaged_Instant, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_Instant::store(
            &raw mut (*this).instant_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn duration(this: *const Self) -> Tagged_CppGCManaged_Duration { (*this).duration_.load() }

    #[inline]
    pub unsafe fn set_duration(this: *mut Self, value: Tagged_CppGCManaged_Duration, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_Duration::store(
            &raw mut (*this).duration_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn date(this: *const Self) -> Tagged_CppGCManaged_PlainDate { (*this).date_.load() }

    #[inline]
    pub unsafe fn set_date(this: *mut Self, value: Tagged_CppGCManaged_PlainDate, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_PlainDate::store(
            &raw mut (*this).date_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn date_time(this: *const Self) -> Tagged_CppGCManaged_PlainDateTime { (*this).date_time_.load() }

    #[inline]
    pub unsafe fn set_date_time(this: *mut Self, value: Tagged_CppGCManaged_PlainDateTime, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_PlainDateTime::store(
            &raw mut (*this).date_time_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn month_day(this: *const Self) -> Tagged_CppGCManaged_PlainMonthDay { (*this).month_day_.load() }

    #[inline]
    pub unsafe fn set_month_day(this: *mut Self, value: Tagged_CppGCManaged_PlainMonthDay, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_PlainMonthDay::store(
            &raw mut (*this).month_day_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalPlainTime {
    #[inline]
    pub unsafe fn set_time(this: *mut Self, value: Tagged_CppGCManaged_PlainTime, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_PlainTime::store(
            &raw mut (*this).time_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn time(this: *const Self) -> Tagged_CppGCManaged_PlainTime { (*this).time_.load() }
}

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn set_year_month(this: *mut Self, value: Tagged_CppGCManaged_PlainYearMonth, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_PlainYearMonth::store(
            &raw mut (*this).year_month_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn year_month(this: *const Self) -> Tagged_CppGCManaged_PlainYearMonth { (*this).year_month_.load() }
}

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn set_zoned_date_time(
        this: *mut Self,
        value: Tagged_CppGCManaged_ZonedDateTime,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_CppGCManaged_ZonedDateTime::store(
            &raw mut (*this).zoned_date_time_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn zoned_date_time(this: *const Self) -> Tagged_CppGCManaged_ZonedDateTime {
        (*this).zoned_date_time_.load()
    }
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::temporal_duration_function(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::temporal_instant_function(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::temporal_plain_date_function(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::temporal_plain_date_time_function(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::temporal_plain_month_day_function(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalPlainTime {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::temporal_plain_time_function(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::temporal_plain_year_month_function(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::temporal_zoned_date_time_function(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_Instant) {
        Self::set_instant(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_Instant_Ptr {
        CppGCManaged_Instant::ptr(Self::instant(this).op_arrow())
    }
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_Duration) {
        Self::set_duration(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_Duration_Ptr {
        CppGCManaged_Duration::ptr(Self::duration(this).op_arrow())
    }
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_PlainDate) {
        Self::set_date(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_PlainDate_Ptr {
        CppGCManaged_PlainDate::ptr(Self::date(this).op_arrow())
    }
}

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_PlainDateTime) {
        Self::set_date_time(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_PlainDateTime_Ptr {
        CppGCManaged_PlainDateTime::ptr(Self::date_time(this).op_arrow())
    }
}

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_PlainMonthDay) {
        Self::set_month_day(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_PlainMonthDay_Ptr {
        CppGCManaged_PlainMonthDay::ptr(Self::month_day(this).op_arrow())
    }
}

impl JSTemporalPlainTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_PlainTime) {
        Self::set_time(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_PlainTime_Ptr {
        CppGCManaged_PlainTime::ptr(Self::time(this).op_arrow())
    }
}

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_PlainYearMonth) {
        Self::set_year_month(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_PlainYearMonth_Ptr {
        CppGCManaged_PlainYearMonth::ptr(Self::year_month(this).op_arrow())
    }
}

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_ZonedDateTime) {
        Self::set_zoned_date_time(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_ZonedDateTime_Ptr {
        CppGCManaged_ZonedDateTime::ptr(Self::zoned_date_time(this).op_arrow())
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-GetTemporalUnit
pub type UnitGroup = i32;
pub mod unit_group {
    pub const kDate: i32 = 0;
    pub const kTime: i32 = 1;
    pub const kDateTime: i32 = 2;
}

// Default value as used by GetTemporalUnitValuedOption
pub type DefaultValue = i32;
pub mod default_value {
    pub const kUnset: i32 = 0;
    pub const kRequired: i32 = 1;
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporaltimerecord
pub type Completeness = u32;
pub const kComplete: Completeness = 0;
pub const kPartial: Completeness = 1;

// Convenience method for getting the timezone provider
pub unsafe fn TimeZoneProvider() -> *mut Provider { ZoneInfo64Provider::Provider(ZoneInfo64Provider::Singleton()) }

// Common error strings
pub static kInvalidIsoDate: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"Invalid ISO date."));

pub static kInvalidTime: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"Invalid time"));

pub static kFiniteInteger: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"Expected finite integer."));

pub static kIntegerOutOfRange: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"Integer out of range."));

pub static kOptionMustBeObject: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"Option must be object:"));

pub static kCalendarMustBeString: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"Calendar must be string."));

pub static kRoundToMissing: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"Must specify a roundTo parameter."));

pub static kRoundToMustBeObject: rt::Const<[i8; 27]> = rt::Const::new(rt::chars(b"roundTo must be an object."));

pub static kYearMustBeObject: rt::Const<[i8; 33]> = rt::Const::new(rt::chars(b"year argument must be an object."));

pub static kTimeZoneMissing: rt::Const<[i8; 24]> = rt::Const::new(rt::chars(b"Must specify time zone."));

pub static kWithNoPartial: rt::Const<[i8; 55]> =
    rt::Const::new(rt::chars(b"Argument to with() must contain some date/time fields."));

// Helper function to split the string into its two constituent encodings
// and call two different functions depending on the encoding
pub unsafe fn HandleStringEncodings_c514(
    ret: *mut result_c981,
    isolate: *mut Isolate,
    mut string: DirectHandle_String_,
    utf8_fn: *mut __Cr_function_fn_0a004,
    utf16_fn: *mut __Cr_function_fn_2711a,
) {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let no_gc = DisallowGarbageCollection::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if String__FlatContent::IsOneByte(&raw const flat) {
        let content = String__FlatContent::ToOneByteVector(&raw const flat);
        // reinterpret_cast since std string types accept signed chars
        let view = string_view::new_i8_ptr_usize(content.data() as *const i8, content.size());
        __Cr_function_fn_0a004::call(ret, utf8_fn, view);
    } else {
        let content = String__FlatContent::ToUC16Vector(&raw const flat);
        let view = u16string_view::new_usize(content.data(), content.size());
        __Cr_function_fn_2711a::call(ret, utf16_fn, view);
    }
}

pub unsafe fn HandleStringEncodings_2ddc(
    ret: *mut result_unique_ptr_Instant_TemporalError,
    isolate: *mut Isolate,
    mut string: DirectHandle_String_,
    utf8_fn: *mut __Cr_function_fn_775db,
    utf16_fn: *mut __Cr_function_fn_6c840,
) {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let no_gc = DisallowGarbageCollection::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if String__FlatContent::IsOneByte(&raw const flat) {
        let content = String__FlatContent::ToOneByteVector(&raw const flat);
        // reinterpret_cast since std string types accept signed chars
        let view = string_view::new_i8_ptr_usize(content.data() as *const i8, content.size());
        __Cr_function_fn_775db::call(ret, utf8_fn, view);
    } else {
        let content = String__FlatContent::ToUC16Vector(&raw const flat);
        let view = u16string_view::new_usize(content.data(), content.size());
        __Cr_function_fn_6c840::call(ret, utf16_fn, view);
    }
}

pub unsafe fn HandleStringEncodings_5484(
    ret: *mut result_d01c,
    isolate: *mut Isolate,
    mut string: DirectHandle_String_,
    utf8_fn: *mut __Cr_function_fn_56624,
    utf16_fn: *mut __Cr_function_fn_beb4f,
) {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let no_gc = DisallowGarbageCollection::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if String__FlatContent::IsOneByte(&raw const flat) {
        let content = String__FlatContent::ToOneByteVector(&raw const flat);
        // reinterpret_cast since std string types accept signed chars
        let view = string_view::new_i8_ptr_usize(content.data() as *const i8, content.size());
        __Cr_function_fn_56624::call(ret, utf8_fn, view);
    } else {
        let content = String__FlatContent::ToUC16Vector(&raw const flat);
        let view = u16string_view::new_usize(content.data(), content.size());
        __Cr_function_fn_beb4f::call(ret, utf16_fn, view);
    }
}

pub unsafe fn HandleStringEncodings_7b76(
    ret: *mut result_a482,
    isolate: *mut Isolate,
    mut string: DirectHandle_String_,
    utf8_fn: *mut __Cr_function_fn_edfd8,
    utf16_fn: *mut __Cr_function_fn_a0937,
) {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let no_gc = DisallowGarbageCollection::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if String__FlatContent::IsOneByte(&raw const flat) {
        let content = String__FlatContent::ToOneByteVector(&raw const flat);
        // reinterpret_cast since std string types accept signed chars
        let view = string_view::new_i8_ptr_usize(content.data() as *const i8, content.size());
        __Cr_function_fn_edfd8::call(ret, utf8_fn, view);
    } else {
        let content = String__FlatContent::ToUC16Vector(&raw const flat);
        let view = u16string_view::new_usize(content.data(), content.size());
        __Cr_function_fn_a0937::call(ret, utf16_fn, view);
    }
}

pub unsafe fn HandleStringEncodings_96c5(
    ret: *mut result_03af,
    isolate: *mut Isolate,
    mut string: DirectHandle_String_,
    utf8_fn: *mut __Cr_function_fn_d9d6f,
    utf16_fn: *mut __Cr_function_fn_d40d8,
) {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let no_gc = DisallowGarbageCollection::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if String__FlatContent::IsOneByte(&raw const flat) {
        let content = String__FlatContent::ToOneByteVector(&raw const flat);
        // reinterpret_cast since std string types accept signed chars
        let view = string_view::new_i8_ptr_usize(content.data() as *const i8, content.size());
        __Cr_function_fn_d9d6f::call(ret, utf8_fn, view);
    } else {
        let content = String__FlatContent::ToUC16Vector(&raw const flat);
        let view = u16string_view::new_usize(content.data(), content.size());
        __Cr_function_fn_d40d8::call(ret, utf16_fn, view);
    }
}

pub unsafe fn HandleStringEncodings_817b(
    ret: *mut result_a136,
    isolate: *mut Isolate,
    mut string: DirectHandle_String_,
    utf8_fn: *mut __Cr_function_fn_a7b04,
    utf16_fn: *mut __Cr_function_fn_86e41,
) {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let no_gc = DisallowGarbageCollection::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if String__FlatContent::IsOneByte(&raw const flat) {
        let content = String__FlatContent::ToOneByteVector(&raw const flat);
        // reinterpret_cast since std string types accept signed chars
        let view = string_view::new_i8_ptr_usize(content.data() as *const i8, content.size());
        __Cr_function_fn_a7b04::call(ret, utf8_fn, view);
    } else {
        let content = String__FlatContent::ToUC16Vector(&raw const flat);
        let view = u16string_view::new_usize(content.data(), content.size());
        __Cr_function_fn_86e41::call(ret, utf16_fn, view);
    }
}

pub unsafe fn HandleStringEncodings_cc9d(
    ret: *mut result_OwnedRelativeTo_TemporalError,
    isolate: *mut Isolate,
    mut string: DirectHandle_String_,
    utf8_fn: *mut __Cr_function_fn_b016a,
    utf16_fn: *mut __Cr_function_fn_c0bde,
) {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let no_gc = DisallowGarbageCollection::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if String__FlatContent::IsOneByte(&raw const flat) {
        let content = String__FlatContent::ToOneByteVector(&raw const flat);
        // reinterpret_cast since std string types accept signed chars
        let view = string_view::new_i8_ptr_usize(content.data() as *const i8, content.size());
        __Cr_function_fn_b016a::call(ret, utf8_fn, view);
    } else {
        let content = String__FlatContent::ToUC16Vector(&raw const flat);
        let view = u16string_view::new_usize(content.data(), content.size());
        __Cr_function_fn_c0bde::call(ret, utf16_fn, view);
    }
}

// Take a Rust Result and turn it into a Maybe, suitable for use
// with error handling macros.
//
// Note that a lot of the types returned by Rust code prefer
// move semantics, try using MOVE_RETURN_ON_EXCEPTION
pub unsafe fn ExtractRustResult_bool(isolate: *mut Isolate, rust_result: *mut result_bool_TemporalError) -> Maybe_bool {
    if result_bool_TemporalError::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_bool_TemporalError::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_bool::new_NullMaybeType(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_bool::new_NullMaybeType(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_bool::new_NullMaybeType(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_bool::new_NullMaybeType(kNullMaybe);
            }
        }
    }
    Just_bool_148(*optional_bool::__Cr_value_24c4f(&mut result_bool_TemporalError::ok_bool(rust_result)))
}

pub unsafe fn ExtractRustResult_f64(isolate: *mut Isolate, rust_result: *mut result_f64_TemporalError) -> Maybe_f64 {
    if result_f64_TemporalError::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_f64_TemporalError::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_f64::new_NullMaybeType(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_f64::new_NullMaybeType(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_f64::new_NullMaybeType(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_f64::new_NullMaybeType(kNullMaybe);
            }
        }
    }
    Just_f64_148(*optional_f64::__Cr_value_7baf8(&mut result_f64_TemporalError::ok_f64(rust_result)))
}

pub unsafe fn ExtractRustResult_isize(
    isolate: *mut Isolate,
    rust_result: *mut result_isize_TemporalError,
) -> Maybe_isize {
    if result_isize_TemporalError::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_isize_TemporalError::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_isize::new_NullMaybeType(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_isize::new_NullMaybeType(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_isize::new_NullMaybeType(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_isize::new_NullMaybeType(kNullMaybe);
            }
        }
    }
    Just_isize(*optional_isize::__Cr_value_86fb4(&mut result_isize_TemporalError::ok_isize(rust_result)))
}

pub unsafe fn ExtractRustResult_i8(isolate: *mut Isolate, rust_result: *mut result_i8_TemporalError) -> Maybe_i8 {
    if result_i8_TemporalError::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_i8_TemporalError::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_i8::new_NullMaybeType(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_i8::new_NullMaybeType(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_i8::new_NullMaybeType(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_i8::new_NullMaybeType(kNullMaybe);
            }
        }
    }
    Just_i8(*optional_i8::value(&mut result_i8_TemporalError::ok_i8(rust_result)))
}

pub unsafe fn ExtractRustResult_string(
    ret: *mut Maybe_string,
    isolate: *mut Isolate,
    rust_result: *mut result_string_TemporalError,
) {
    if result_string_TemporalError::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_string_TemporalError::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
                return;
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
                return;
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
                return;
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
                return;
            }
        }
    }
    {
        rt::temp!(t_1, optional_string);
        result_string_TemporalError::ok_string(t_1.p(), rust_result);
        Just_string_148(ret, optional_string::__Cr_value_0e6c9(t_1.live()));
    }
}

pub unsafe fn ExtractRustResult_unique_ptr_Duration(
    isolate: *mut Isolate,
    rust_result: *mut result_c981,
) -> Maybe_unique_ptr_Duration {
    if result_c981::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_c981::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_Duration::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_Duration::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_Duration::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_Duration::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_unique_ptr_Duration);
        result_c981::ok_unique_ptr_Duration(t_1.p(), rust_result);
        Just_unique_ptr_Duration(optional_unique_ptr_Duration::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_unique_ptr_Instant(
    isolate: *mut Isolate,
    rust_result: *mut result_unique_ptr_Instant_TemporalError,
) -> Maybe_unique_ptr_Instant {
    if result_unique_ptr_Instant_TemporalError::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_unique_ptr_Instant_TemporalError::err_TemporalError(
            rust_result,
        ));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_Instant::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_Instant::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_Instant::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_Instant::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_unique_ptr_Instant);
        result_unique_ptr_Instant_TemporalError::ok_unique_ptr_Instant(t_1.p(), rust_result);
        Just_unique_ptr_Instant(optional_unique_ptr_Instant::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_unique_ptr_ParsedDate(
    isolate: *mut Isolate,
    rust_result: *mut result_d01c,
) -> Maybe_unique_ptr_ParsedDate {
    if result_d01c::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_d01c::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedDate::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedDate::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedDate::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedDate::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_unique_ptr_ParsedDate);
        result_d01c::ok_unique_ptr_ParsedDate(t_1.p(), rust_result);
        Just_unique_ptr_ParsedDate(optional_unique_ptr_ParsedDate::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_unique_ptr_ParsedDateTime(
    isolate: *mut Isolate,
    rust_result: *mut result_a482,
) -> Maybe_unique_ptr_ParsedDateTime {
    if result_a482::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_a482::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedDateTime::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedDateTime::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedDateTime::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedDateTime::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_unique_ptr_ParsedDateTime);
        result_a482::ok_unique_ptr_ParsedDateTime(t_1.p(), rust_result);
        Just_unique_ptr_ParsedDateTime(optional_unique_ptr_ParsedDateTime::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_unique_ptr_ParsedZonedDateTime(
    isolate: *mut Isolate,
    rust_result: *mut result_03af,
) -> Maybe_unique_ptr_ParsedZonedDateTime {
    if result_03af::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_03af::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedZonedDateTime::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedZonedDateTime::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedZonedDateTime::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ParsedZonedDateTime::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_unique_ptr_ParsedZonedDateTime);
        result_03af::ok_unique_ptr_ParsedZonedDateTime(t_1.p(), rust_result);
        Just_unique_ptr_ParsedZonedDateTime(optional_unique_ptr_ParsedZonedDateTime::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_unique_ptr_PlainDate(
    isolate: *mut Isolate,
    rust_result: *mut result_ad16,
) -> Maybe_unique_ptr_PlainDate {
    if result_ad16::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_ad16::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainDate::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainDate::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainDate::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainDate::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_unique_ptr_PlainDate);
        result_ad16::ok_unique_ptr_PlainDate(t_1.p(), rust_result);
        Just_unique_ptr_PlainDate(optional_unique_ptr_PlainDate::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_unique_ptr_PlainDateTime(
    isolate: *mut Isolate,
    rust_result: *mut result_a930,
) -> Maybe_unique_ptr_PlainDateTime {
    if result_a930::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_a930::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainDateTime::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainDateTime::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainDateTime::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainDateTime::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_unique_ptr_PlainDateTime);
        result_a930::ok_unique_ptr_PlainDateTime(t_1.p(), rust_result);
        Just_unique_ptr_PlainDateTime(optional_unique_ptr_PlainDateTime::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_unique_ptr_PlainMonthDay(
    isolate: *mut Isolate,
    rust_result: *mut result_ed68,
) -> Maybe_unique_ptr_PlainMonthDay {
    if result_ed68::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_ed68::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainMonthDay::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainMonthDay::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainMonthDay::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainMonthDay::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_unique_ptr_PlainMonthDay);
        result_ed68::ok_unique_ptr_PlainMonthDay(t_1.p(), rust_result);
        Just_unique_ptr_PlainMonthDay(optional_unique_ptr_PlainMonthDay::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_unique_ptr_PlainTime(
    isolate: *mut Isolate,
    rust_result: *mut result_a136,
) -> Maybe_unique_ptr_PlainTime {
    if result_a136::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_a136::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainTime::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainTime::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainTime::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainTime::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_unique_ptr_PlainTime);
        result_a136::ok_unique_ptr_PlainTime(t_1.p(), rust_result);
        Just_unique_ptr_PlainTime(optional_unique_ptr_PlainTime::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_unique_ptr_PlainYearMonth(
    isolate: *mut Isolate,
    rust_result: *mut result_6482,
) -> Maybe_unique_ptr_PlainYearMonth {
    if result_6482::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_6482::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainYearMonth::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainYearMonth::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainYearMonth::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_PlainYearMonth::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_unique_ptr_PlainYearMonth);
        result_6482::ok_unique_ptr_PlainYearMonth(t_1.p(), rust_result);
        Just_unique_ptr_PlainYearMonth(optional_unique_ptr_PlainYearMonth::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_unique_ptr_ZonedDateTime(
    isolate: *mut Isolate,
    rust_result: *mut result_c9b7,
) -> Maybe_unique_ptr_ZonedDateTime {
    if result_c9b7::is_err(rust_result) {
        let mut err = *optional_TemporalError::value(&mut result_c9b7::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ZonedDateTime::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ZonedDateTime::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ZonedDateTime::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_unique_ptr_ZonedDateTime::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_unique_ptr_ZonedDateTime);
        result_c9b7::ok_unique_ptr_ZonedDateTime(t_1.p(), rust_result);
        Just_unique_ptr_ZonedDateTime(optional_unique_ptr_ZonedDateTime::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_OwnedRelativeTo(
    isolate: *mut Isolate,
    rust_result: *mut result_OwnedRelativeTo_TemporalError,
) -> Maybe_OwnedRelativeTo {
    if result_OwnedRelativeTo_TemporalError::is_err(rust_result) {
        let mut err =
            *optional_TemporalError::value(&mut result_OwnedRelativeTo_TemporalError::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_OwnedRelativeTo::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_OwnedRelativeTo::new(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_OwnedRelativeTo::new(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_OwnedRelativeTo::new(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, optional_OwnedRelativeTo);
        result_OwnedRelativeTo_TemporalError::ok_OwnedRelativeTo(t_1.p(), rust_result);
        Just_OwnedRelativeTo(optional_OwnedRelativeTo::value(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_TimeZone(
    isolate: *mut Isolate,
    rust_result: *mut result_TimeZone_TemporalError,
) -> Maybe_TimeZone {
    if result_TimeZone_TemporalError::is_err(rust_result) {
        let mut err =
            *optional_TemporalError::value(&mut result_TimeZone_TemporalError::err_TemporalError(rust_result));
        let mut msg = Handle_String_::new();
        if __optional_storage_base_string_view::has_value(&raw const err.msg.base.base.base.base.base) {
            let success: bool = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::value(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .ToHandle_String_(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars_13(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars_19(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_TimeZone::new_NullMaybeType(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_TimeZone::new_NullMaybeType(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_TimeZone::new_NullMaybeType(kNullMaybe);
            }
            _ => {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars_16(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_TimeZone::new_NullMaybeType(kNullMaybe);
            }
        }
    }
    Just_TimeZone(optional_TimeZone::__Cr_value_bce9f(&mut result_TimeZone_TemporalError::ok_TimeZone(rust_result)))
}

// Helper function to construct a JSType that wraps a RustType (infallible)
pub unsafe fn local_ConstructRustWrappingType_JSTemporalDuration_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c0e3d(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_value: *mut unique_ptr_Duration,
) -> MaybeDirectHandle_JSTemporalDuration {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr_Duration::new_Duration_87e5(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle_CppGCManaged_Duration::new_CppGCManaged_Duration(CppGCManaged_Duration::Create(
        isolate,
        0,
        shared_ptr_Duration::__Cr_new_shared_ptr_Duration_ref_135ca(rust_shared),
        allocation_type::kYoung,
    ));
    let new_target_receiver = Cast_JSReceiver_1f51(new_target, SourceLocation::CurrentIfDebug());
    let mut map = DirectHandle_Map::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let object = DirectHandle_JSTemporalDuration::new_JSTemporalDuration(Cast_4d27(
        Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
        SourceLocation::CurrentIfDebug(),
    ));
    JSTemporalDuration::initialize_with_wrapped_rust_value(object.op_arrow().op_arrow().op_arrow(), managed.op_deref());
    MaybeDirectHandle_JSTemporalDuration::new_JSTemporalDuration(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalInstant_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_e2643(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_value: *mut unique_ptr_Instant,
) -> MaybeDirectHandle_JSTemporalInstant {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr_Instant::new_Instant_default_delete_Instant_0(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle_CppGCManaged_Instant::new_CppGCManaged_Instant(CppGCManaged_Instant::Create(
        isolate,
        0,
        shared_ptr_Instant::__Cr_new_shared_ptr_Instant_ref_18603(rust_shared),
        allocation_type::kYoung,
    ));
    let new_target_receiver = Cast_JSReceiver_1f51(new_target, SourceLocation::CurrentIfDebug());
    let mut map = DirectHandle_Map::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
    }
    let object = DirectHandle_JSTemporalInstant::new_JSTemporalInstant(Cast_4282(
        Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
        SourceLocation::CurrentIfDebug(),
    ));
    JSTemporalInstant::initialize_with_wrapped_rust_value(object.op_arrow().op_arrow().op_arrow(), managed.op_deref());
    MaybeDirectHandle_JSTemporalInstant::new_JSTemporalInstant(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainDate_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_5c003(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_value: *mut unique_ptr_PlainDate,
) -> MaybeDirectHandle_JSTemporalPlainDate {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr_PlainDate::new_PlainDate_3eba(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle_CppGCManaged_PlainDate::new_CppGCManaged_PlainDate(CppGCManaged_PlainDate::Create(
        isolate,
        0,
        shared_ptr_PlainDate::__Cr_new_shared_ptr_PlainDate_ref_9d90f(rust_shared),
        allocation_type::kYoung,
    ));
    let new_target_receiver = Cast_JSReceiver_1f51(new_target, SourceLocation::CurrentIfDebug());
    let mut map = DirectHandle_Map::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
    }
    let object = DirectHandle_JSTemporalPlainDate::new_JSTemporalPlainDate(Cast_1c6c(
        Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
        SourceLocation::CurrentIfDebug(),
    ));
    JSTemporalPlainDate::initialize_with_wrapped_rust_value(
        object.op_arrow().op_arrow().op_arrow(),
        managed.op_deref(),
    );
    MaybeDirectHandle_JSTemporalPlainDate::new_JSTemporalPlainDate(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c35ff(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_value: *mut unique_ptr_PlainDateTime,
) -> MaybeDirectHandle_JSTemporalPlainDateTime {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr_PlainDateTime::new_PlainDateTime_54bc(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed =
        DirectHandle_CppGCManaged_PlainDateTime::new_CppGCManaged_PlainDateTime(CppGCManaged_PlainDateTime::Create(
            isolate,
            0,
            shared_ptr_PlainDateTime::__Cr_new_shared_ptr_PlainDateTime_ref_0a10b(rust_shared),
            allocation_type::kYoung,
        ));
    let new_target_receiver = Cast_JSReceiver_1f51(new_target, SourceLocation::CurrentIfDebug());
    let mut map = DirectHandle_Map::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
    }
    let object = DirectHandle_JSTemporalPlainDateTime::new_JSTemporalPlainDateTime(Cast_2fa2(
        Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
        SourceLocation::CurrentIfDebug(),
    ));
    JSTemporalPlainDateTime::initialize_with_wrapped_rust_value(
        object.op_arrow().op_arrow().op_arrow(),
        managed.op_deref(),
    );
    MaybeDirectHandle_JSTemporalPlainDateTime::new_JSTemporalPlainDateTime(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainMonthDay_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_7332a(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_value: *mut unique_ptr_PlainMonthDay,
) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr_PlainMonthDay::new_PlainMonthDay_1a24(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed =
        DirectHandle_CppGCManaged_PlainMonthDay::new_CppGCManaged_PlainMonthDay(CppGCManaged_PlainMonthDay::Create(
            isolate,
            0,
            shared_ptr_PlainMonthDay::__Cr_new_shared_ptr_PlainMonthDay_ref_7d027(rust_shared),
            allocation_type::kYoung,
        ));
    let new_target_receiver = Cast_JSReceiver_1f51(new_target, SourceLocation::CurrentIfDebug());
    let mut map = DirectHandle_Map::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
    }
    let object = DirectHandle_JSTemporalPlainMonthDay::new_JSTemporalPlainMonthDay(Cast_caf9(
        Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
        SourceLocation::CurrentIfDebug(),
    ));
    JSTemporalPlainMonthDay::initialize_with_wrapped_rust_value(
        object.op_arrow().op_arrow().op_arrow(),
        managed.op_deref(),
    );
    MaybeDirectHandle_JSTemporalPlainMonthDay::new_JSTemporalPlainMonthDay(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_9231a(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_value: *mut unique_ptr_PlainTime,
) -> MaybeDirectHandle_JSTemporalPlainTime {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr_PlainTime::new_PlainTime_31b3(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle_CppGCManaged_PlainTime::new_CppGCManaged_PlainTime(CppGCManaged_PlainTime::Create(
        isolate,
        0,
        shared_ptr_PlainTime::__Cr_new_shared_ptr_PlainTime_ref_88bfb(rust_shared),
        allocation_type::kYoung,
    ));
    let new_target_receiver = Cast_JSReceiver_1f51(new_target, SourceLocation::CurrentIfDebug());
    let mut map = DirectHandle_Map::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
    }
    let object = DirectHandle_JSTemporalPlainTime::new_JSTemporalPlainTime(Cast_f3a0(
        Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
        SourceLocation::CurrentIfDebug(),
    ));
    JSTemporalPlainTime::initialize_with_wrapped_rust_value(
        object.op_arrow().op_arrow().op_arrow(),
        managed.op_deref(),
    );
    MaybeDirectHandle_JSTemporalPlainTime::new_JSTemporalPlainTime(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainYearMonth_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_2678d(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_value: *mut unique_ptr_PlainYearMonth,
) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr_PlainYearMonth::new_PlainYearMonth_eaf8(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed =
        DirectHandle_CppGCManaged_PlainYearMonth::new_CppGCManaged_PlainYearMonth(CppGCManaged_PlainYearMonth::Create(
            isolate,
            0,
            shared_ptr_PlainYearMonth::__Cr_new_shared_ptr_PlainYearMonth_ref_9e3a9(rust_shared),
            allocation_type::kYoung,
        ));
    let new_target_receiver = Cast_JSReceiver_1f51(new_target, SourceLocation::CurrentIfDebug());
    let mut map = DirectHandle_Map::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
    }
    let object = DirectHandle_JSTemporalPlainYearMonth::new_JSTemporalPlainYearMonth(Cast_4eef(
        Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
        SourceLocation::CurrentIfDebug(),
    ));
    JSTemporalPlainYearMonth::initialize_with_wrapped_rust_value(
        object.op_arrow().op_arrow().op_arrow(),
        managed.op_deref(),
    );
    MaybeDirectHandle_JSTemporalPlainYearMonth::new_JSTemporalPlainYearMonth(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalZonedDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_6431a(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_value: *mut unique_ptr_ZonedDateTime,
) -> MaybeDirectHandle_JSTemporalZonedDateTime {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr_ZonedDateTime::new_ZonedDateTime_c8de(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed =
        DirectHandle_CppGCManaged_ZonedDateTime::new_CppGCManaged_ZonedDateTime(CppGCManaged_ZonedDateTime::Create(
            isolate,
            0,
            shared_ptr_ZonedDateTime::__Cr_new_shared_ptr_ZonedDateTime_ref_c8224(rust_shared),
            allocation_type::kYoung,
        ));
    let new_target_receiver = Cast_JSReceiver_1f51(new_target, SourceLocation::CurrentIfDebug());
    let mut map = DirectHandle_Map::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    let object = DirectHandle_JSTemporalZonedDateTime::new_JSTemporalZonedDateTime(Cast_ce6d(
        Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
        SourceLocation::CurrentIfDebug(),
    ));
    JSTemporalZonedDateTime::initialize_with_wrapped_rust_value(
        object.op_arrow().op_arrow().op_arrow(),
        managed.op_deref(),
    );
    MaybeDirectHandle_JSTemporalZonedDateTime::new_JSTemporalZonedDateTime(object)
}

// Helper function to construct a JSType that wraps a RustType (fallible)
pub unsafe fn local_ConstructRustWrappingType_JSTemporalDuration_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_62a87(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_result: *mut result_c981,
) -> MaybeDirectHandle_JSTemporalDuration {
    let mut rust_value =
        unique_ptr_Duration::new_default_delete_Duration_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe_unique_ptr_Duration::MoveTo(
        &mut rt::scoped(ExtractRustResult_unique_ptr_Duration(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    local_ConstructRustWrappingType_JSTemporalDuration_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c0e3d(
        isolate,
        target,
        new_target,
        &raw mut rust_value,
    )
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalInstant_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_36f82(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_result: *mut result_unique_ptr_Instant_TemporalError,
) -> MaybeDirectHandle_JSTemporalInstant {
    let mut rust_value =
        unique_ptr_Instant::new_default_delete_Instant_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe_unique_ptr_Instant::MoveTo(
        &mut rt::scoped(ExtractRustResult_unique_ptr_Instant(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
    }
    local_ConstructRustWrappingType_JSTemporalInstant_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_e2643(
        isolate,
        target,
        new_target,
        &raw mut rust_value,
    )
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainDate_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c118a(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_result: *mut result_ad16,
) -> MaybeDirectHandle_JSTemporalPlainDate {
    let mut rust_value =
        unique_ptr_PlainDate::new_default_delete_PlainDate_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe_unique_ptr_PlainDate::MoveTo(
        &mut rt::scoped(ExtractRustResult_unique_ptr_PlainDate(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
    }
    local_ConstructRustWrappingType_JSTemporalPlainDate_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_5c003(
        isolate,
        target,
        new_target,
        &raw mut rust_value,
    )
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_44312(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_result: *mut result_a930,
) -> MaybeDirectHandle_JSTemporalPlainDateTime {
    let mut rust_value =
        unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe_unique_ptr_PlainDateTime::MoveTo(
        &mut rt::scoped(ExtractRustResult_unique_ptr_PlainDateTime(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
    }
    local_ConstructRustWrappingType_JSTemporalPlainDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c35ff(
        isolate,
        target,
        new_target,
        &raw mut rust_value,
    )
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainMonthDay_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_553f9(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_result: *mut result_ed68,
) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
    let mut rust_value =
        unique_ptr_PlainMonthDay::new_default_delete_PlainMonthDay_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe_unique_ptr_PlainMonthDay::MoveTo(
        &mut rt::scoped(ExtractRustResult_unique_ptr_PlainMonthDay(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
    }
    local_ConstructRustWrappingType_JSTemporalPlainMonthDay_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_7332a(
        isolate,
        target,
        new_target,
        &raw mut rust_value,
    )
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_5c2ab(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_result: *mut result_a136,
) -> MaybeDirectHandle_JSTemporalPlainTime {
    let mut rust_value =
        unique_ptr_PlainTime::new_default_delete_PlainTime_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe_unique_ptr_PlainTime::MoveTo(
        &mut rt::scoped(ExtractRustResult_unique_ptr_PlainTime(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
    }
    local_ConstructRustWrappingType_JSTemporalPlainTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_9231a(
        isolate,
        target,
        new_target,
        &raw mut rust_value,
    )
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainYearMonth_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_480bf(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_result: *mut result_6482,
) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
    let mut rust_value =
        unique_ptr_PlainYearMonth::new_default_delete_PlainYearMonth_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe_unique_ptr_PlainYearMonth::MoveTo(
        &mut rt::scoped(ExtractRustResult_unique_ptr_PlainYearMonth(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
    }
    local_ConstructRustWrappingType_JSTemporalPlainYearMonth_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_2678d(
        isolate,
        target,
        new_target,
        &raw mut rust_value,
    )
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalZonedDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_4787d(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    rust_result: *mut result_c9b7,
) -> MaybeDirectHandle_JSTemporalZonedDateTime {
    let mut rust_value =
        unique_ptr_ZonedDateTime::new_default_delete_ZonedDateTime_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe_unique_ptr_ZonedDateTime::MoveTo(
        &mut rt::scoped(ExtractRustResult_unique_ptr_ZonedDateTime(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    local_ConstructRustWrappingType_JSTemporalZonedDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_6431a(
        isolate,
        target,
        new_target,
        &raw mut rust_value,
    )
}

// Most of the time you just need JSType's constructor as the target,
// these helpers let you skip passing the argument
pub unsafe fn ConstructRustWrappingType_JSTemporalDuration_unique_ptr_Duration_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_Duration,
) -> MaybeDirectHandle_JSTemporalDuration {
    let ctor = JSTemporalDuration::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalDuration_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c0e3d(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalInstant(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_Instant,
) -> MaybeDirectHandle_JSTemporalInstant {
    let ctor = JSTemporalInstant::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalInstant_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_e2643(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_PlainDate,
) -> MaybeDirectHandle_JSTemporalPlainDate {
    let ctor = JSTemporalPlainDate::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainDate_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_5c003(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainDateTime_unique_ptr_PlainDateTime_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_PlainDateTime,
) -> MaybeDirectHandle_JSTemporalPlainDateTime {
    let ctor = JSTemporalPlainDateTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c35ff(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainMonthDay_unique_ptr_PlainMonthDay_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_PlainMonthDay,
) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
    let ctor = JSTemporalPlainMonthDay::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainMonthDay_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_7332a(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainTime_unique_ptr_PlainTime_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_PlainTime,
) -> MaybeDirectHandle_JSTemporalPlainTime {
    let ctor = JSTemporalPlainTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_9231a(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainYearMonth_unique_ptr_PlainYearMonth_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_PlainYearMonth,
) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
    let ctor = JSTemporalPlainYearMonth::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainYearMonth_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_2678d(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalZonedDateTime_unique_ptr_ZonedDateTime_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_ZonedDateTime,
) -> MaybeDirectHandle_JSTemporalZonedDateTime {
    let ctor = JSTemporalZonedDateTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalZonedDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_6431a(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalDuration(
    isolate: *mut Isolate,
    rust_result: *mut result_c981,
) -> MaybeDirectHandle_JSTemporalDuration {
    let ctor = JSTemporalDuration::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalDuration_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_62a87(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(
    isolate: *mut Isolate,
    rust_result: *mut result_unique_ptr_Instant_TemporalError,
) -> MaybeDirectHandle_JSTemporalInstant {
    let ctor = JSTemporalInstant::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalInstant_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_36f82(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainDate(
    isolate: *mut Isolate,
    rust_result: *mut result_ad16,
) -> MaybeDirectHandle_JSTemporalPlainDate {
    let ctor = JSTemporalPlainDate::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainDate_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c118a(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainDateTime(
    isolate: *mut Isolate,
    rust_result: *mut result_a930,
) -> MaybeDirectHandle_JSTemporalPlainDateTime {
    let ctor = JSTemporalPlainDateTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_44312(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainMonthDay(
    isolate: *mut Isolate,
    rust_result: *mut result_ed68,
) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
    let ctor = JSTemporalPlainMonthDay::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainMonthDay_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_553f9(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainTime(
    isolate: *mut Isolate,
    rust_result: *mut result_a136,
) -> MaybeDirectHandle_JSTemporalPlainTime {
    let ctor = JSTemporalPlainTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_5c2ab(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainYearMonth(
    isolate: *mut Isolate,
    rust_result: *mut result_6482,
) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
    let ctor = JSTemporalPlainYearMonth::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainYearMonth_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_480bf(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalZonedDateTime(
    isolate: *mut Isolate,
    rust_result: *mut result_c9b7,
) -> MaybeDirectHandle_JSTemporalZonedDateTime {
    let ctor = JSTemporalZonedDateTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalZonedDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_4787d(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        rust_result,
    )
}

// Note: All of these IntegralDouble functions MUST
// be given an integral number, typically obtained via
// ToIntegerIfIntegral or ToIntegerWithTruncation.
pub unsafe fn CastIntegralDouble_i32(d: f64) -> i32 { rt::f64_to_i32(d) }

pub unsafe fn CastIntegralDouble_i8(d: f64) -> i8 { rt::f64_to_i8(d) }

pub unsafe fn CastIntegralDouble_u8(d: f64) -> u8 { rt::f64_to_u8(d) }

pub unsafe fn CastIntegralDouble_u16(d: f64) -> u16 { rt::f64_to_u16(d) }

pub unsafe fn ClampIntegralDouble_i32(d: f64, min: i32, max: i32) -> i32 {
    let clamped: f64 = rt::clamp(d, min as f64, max as f64);
    CastIntegralDouble_i32(clamped)
}

pub unsafe fn ClampIntegralDouble_i8(d: f64, min: i8, max: i8) -> i8 {
    let clamped: f64 = rt::clamp(d, min as f64, max as f64);
    CastIntegralDouble_i8(clamped)
}

pub unsafe fn ClampIntegralDouble_u8(d: f64, min: u8, max: u8) -> u8 {
    let clamped: f64 = rt::clamp(d, min as f64, max as f64);
    CastIntegralDouble_u8(clamped)
}

pub unsafe fn ClampIntegralDouble_u16(d: f64, min: u16, max: u16) -> u16 {
    let clamped: f64 = rt::clamp(d, min as f64, max as f64);
    CastIntegralDouble_u16(clamped)
}

pub unsafe fn ClampIntegralDoubleToRange_i32(d: f64) -> i32 { ClampIntegralDouble_i32(d, i32::MIN, i32::MAX) }

pub unsafe fn ClampIntegralDoubleToRange_i8(d: f64) -> i8 { ClampIntegralDouble_i8(d, i8::MIN, i8::MAX) }

pub unsafe fn CheckDoubleInRange_i32(isolate: *mut Isolate, d: f64) -> Maybe_i32 {
    if !IsValueInRangeForNumericType_i32_f64(d) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_22(
                        Isolate::factory(isolate),
                        kIntegerOutOfRange.p(),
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
        return Maybe_i32::new_NullMaybeType(kNullMaybe);
    }
    Just_i32_148(CastIntegralDouble_i32(d))
}

pub unsafe fn CheckDoubleInRange_u8(isolate: *mut Isolate, d: f64) -> Maybe_u8 {
    if !IsValueInRangeForNumericType_u8_f64(d) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_22(
                        Isolate::factory(isolate),
                        kIntegerOutOfRange.p(),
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
        return Maybe_u8::new_NullMaybeType(kNullMaybe);
    }
    Just_u8_148(CastIntegralDouble_u8(d))
}

// https://tc39.es/proposal-temporal/#sec-temporal-tointegerifintegral
pub unsafe fn ToIntegerIfIntegral(isolate: *mut Isolate, argument: DirectHandle_Object) -> Maybe_f64 {
    // 1. Let number be ? ToNumber(argument).
    let mut number = DirectHandle_Number::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, argument).To_Number(&raw mut number) {
        return Maybe_f64::new_NullMaybeType(kNullMaybe);
    }
    let number_double = Object::NumberValue_Tagged_Number(number.op_deref());
    // 2. If number is not an integral Number, throw a RangeError exception.
    if !isfinite_f64(number_double) || rt::math::nearbyint(number_double) != number_double {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_25(
                        Isolate::factory(isolate),
                        kFiniteInteger.p(),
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
        return Maybe_f64::new_NullMaybeType(kNullMaybe);
    }
    // 3. Return ℝ(number).
    Just_f64(number_double)
}

// temporal_rs currently accepts integer types in cases where
// the spec uses a double (and bounds-checks later). This helper
// allows safely converting objects to some known integer type.
//
// TODO(manishearth) This helper should be removed when it is unnecessary.
// Tracked in https://github.com/boa-dev/temporal/issues/334
pub unsafe fn ToIntegerTypeIfIntegral_isize(isolate: *mut Isolate, argument: DirectHandle_Object) -> Maybe_isize {
    let mut d = 0.0f64;
    if !Maybe_f64::To(&ToIntegerIfIntegral(isolate, argument), &raw mut d) {
        return Maybe_isize::new_NullMaybeType(kNullMaybe);
    }
    if !IsValueInRangeForNumericType_isize_f64(d) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_22(
                        Isolate::factory(isolate),
                        kIntegerOutOfRange.p(),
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
        return Maybe_isize::new_NullMaybeType(kNullMaybe);
    }
    Just_isize(rt::f64_to_isize(d))
}

// https://tc39.es/proposal-temporal/#sec-temporal-tointegerwithtruncation
pub unsafe fn ToIntegerWithTruncation(isolate: *mut Isolate, argument: DirectHandle_Object) -> Maybe_f64 {
    // 1. Let number be ? ToNumber(argument).
    let mut number = DirectHandle_Number::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, argument).To_Number(&raw mut number) {
        return Maybe_f64::new_NullMaybeType(kNullMaybe);
    }
    let number_double = Object::NumberValue_Tagged_Number(number.op_deref());
    // 2. If number is NaN, +∞𝔽 or -∞𝔽, throw a RangeError exception.
    if !isfinite_f64(number_double) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_25(
                        Isolate::factory(isolate),
                        kFiniteInteger.p(),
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
        return Maybe_f64::new_NullMaybeType(kNullMaybe);
    }
    // 3. Return truncate(number).
    Just_f64_148(rt::math::trunc(number_double))
}

pub unsafe fn ToIntegerWithTruncation_plain(p0: *mut Isolate, p1: usize) -> Maybe_f64 {
    ToIntegerWithTruncation(p0, rt::same_bytes(p1))
}

// Same as ToIntegerWithTruncation, but returns 0 when undefined
pub unsafe fn ToIntegerWithTruncationOrZero(isolate: *mut Isolate, argument: DirectHandle_Object) -> Maybe_f64 {
    if IsUndefined(argument.op_deref()) {
        return Just_f64_148(0.0);
    }
    ToIntegerWithTruncation(isolate, argument)
}

// https://tc39.es/proposal-temporal/#sec-temporal-topositiveintegerwithtruncation
pub unsafe fn ToPositiveIntegerWithTruncation(isolate: *mut Isolate, argument: DirectHandle_Object) -> Maybe_f64 {
    // 1. Let integer be ?ToIntegerWithTruncation(argument).
    let mut integer = 0.0f64;
    if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, argument), &raw mut integer) {
        return Maybe_f64::new_NullMaybeType(kNullMaybe);
    }
    // 2. If integer is ≤ 0, throw a RangeError exception
    if integer <= 0.0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_27(
                        Isolate::factory(isolate),
                        c"Expected positive integer.".as_ptr() as *const [i8; 27],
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
        return Maybe_f64::new_NullMaybeType(kNullMaybe);
    }
    // 3. Return integer.
    Just_f64(integer)
}

pub unsafe fn ToPositiveIntegerWithTruncation_plain(p0: *mut Isolate, p1: usize) -> Maybe_f64 {
    ToPositiveIntegerWithTruncation(p0, rt::same_bytes(p1))
}

pub const kU64HighBitMask: usize = 1 << 63;

// Throws RangeErrors for out-of-range BigInts, checking IsValidEpochNanoseconds
pub unsafe fn GetI128FromBigInt(isolate: *mut Isolate, bigint: DirectHandle_BigInt) -> Maybe_I128Nanoseconds {
    if BigInt::Words64Count(bigint.op_arrow().op_arrow().op_arrow()) > 2 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_26(
                        Isolate::factory(isolate),
                        GetI128FromBigInt_kNSOutOfRange.p(),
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
        return Maybe_I128Nanoseconds::new(kNullMaybe);
    }
    let mut words: [usize; 2] = [0, 0];
    let mut word_count: u32 = 2;
    let mut sign_bit: i32 = 0;
    BigInt::ToWordsArray64(
        bigint.op_arrow().op_arrow().op_arrow(),
        &raw mut sign_bit,
        &raw mut word_count,
        &raw mut words as *mut usize,
    );
    if (words[1] & kU64HighBitMask) != 0 {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_26(
                        Isolate::factory(isolate),
                        GetI128FromBigInt_kNSOutOfRange.p(),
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
        return Maybe_I128Nanoseconds::new(kNullMaybe);
    }
    let mut high: usize = words[1];
    if sign_bit == 1 {
        high |= kU64HighBitMask;
    }
    let mut ns = rt::room!(temporal_rs_I128Nanoseconds);
    ns.high = high;
    ns.low = words[0];
    if !ns.is_valid() {
        let isolate___3 = isolate;
        Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___3),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_26(
                        Isolate::factory(isolate),
                        GetI128FromBigInt_kNSOutOfRange.p(),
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
        return Maybe_I128Nanoseconds::new(kNullMaybe);
    }
    Just_I128Nanoseconds(ns)
}

pub static GetI128FromBigInt_kNSOutOfRange: rt::Const<[i8; 26]> =
    rt::Const::new(rt::chars(b"Nanoseconds out of range."));

pub unsafe fn I128ToBigInt(isolate: *mut Isolate, ns: temporal_rs_I128Nanoseconds) -> MaybeDirectHandle_BigInt {
    let mut words = rt::room!([usize; 2]);
    let mut sign_bit = false;
    if (ns.high & kU64HighBitMask) != 0 {
        sign_bit = true;
        words[1] = ns.high & !kU64HighBitMask;
    } else {
        sign_bit = false;
        words[1] = ns.high;
    }
    words[0] = ns.low;
    BigInt::FromWords64(isolate, sign_bit as i32, 2, &raw mut words as *const usize)
}

pub unsafe fn IsValidTime(
    hour: f64,
    minute: f64,
    second: f64,
    millisecond: f64,
    microsecond: f64,
    nanosecond: f64,
) -> bool {
    // 1. If hour < 0 or hour > 23, then
    // a. Return false.
    if hour < 0.0 || hour > 23.0 {
        return false;
    }
    // 2. If minute < 0 or minute > 59, then
    // a. Return false.
    if minute < 0.0 || minute > 59.0 {
        return false;
    }
    // 3. If second < 0 or second > 59, then
    // a. Return false.
    if second < 0.0 || second > 59.0 {
        return false;
    }
    if millisecond < 0.0 || millisecond > 999.0 {
        return false;
    }
    // 5. If microsecond < 0 or microsecond > 999, then
    // a. Return false.
    if microsecond < 0.0 || microsecond > 999.0 {
        return false;
    }
    // 6. If nanosecond < 0 or nanosecond > 999, then
    // a. Return false.
    if nanosecond < 0.0 || nanosecond > 999.0 {
        return false;
    }
    // 7. Return true.
    true
}

// https://tc39.es/proposal-temporal/#sec-temporal-isodaysinmonth
pub unsafe fn ISODaysInMonth(year: i32, month: u8) -> i8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        2 => {
            if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-isvalidisodate
pub unsafe fn IsValidIsoDate(year: f64, month: f64, day: f64) -> bool {
    // 1. If month < 1 or month > 12, then
    if month < 1.0 || month > 12.0 {
        // a. Return false.
        return false;
    }
    // This check is technically needed later when we check if things are in the
    // Temporal range, but we do it now to ensure we can safely cast to int32_t
    // before passing to Rust See https://github.com/boa-dev/temporal/issues/334.
    if !IsValueInRangeForNumericType_i32_f64(year) {
        return false;
    }
    // IsValidIsoDate does not care about years that are "out of Temporal range",
    // that gets handled later.
    let year_int: i32 = rt::f64_to_i32(year);
    let month_int: u8 = rt::f64_to_u8(month);
    // 2. Let daysInMonth be ISODaysInMonth(year, month).
    // 3. If day < 1 or day > daysInMonth, then
    if day < 1.0 || day > ISODaysInMonth(year_int, month_int) as i32 as f64 {
        // a. Return false.
        return false;
    }
    // 4. Return true.
    true
}

pub unsafe fn ToMonthCode_plain(p0: *mut Maybe_string, p1: *mut Isolate, p2: usize) {
    ToMonthCode(p0, p1, rt::same_bytes(p2))
}

// https://tc39.es/proposal-temporal/#sec-temporal-tomonthcode
pub unsafe fn ToMonthCode(ret: *mut Maybe_string, isolate: *mut Isolate, argument: DirectHandle_Object) {
    // 1. Let monthCode be ?ToPrimitive(argument, string).
    let mut mc_prim = DirectHandle_Object::new();
    if IsJSReceiver(argument.op_deref()) {
        if !JSReceiver::ToPrimitive_DirectHandle(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(argument, SourceLocation::CurrentIfDebug()),
            to_primitive_hint::kString,
        )
        .To_Object(&raw mut mc_prim)
        {
            Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
            return;
        }
    } else {
        mc_prim = argument;
    }
    // 2. If monthCode is not a String, throw a TypeError exception.
    if !IsString(mc_prim.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_25(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
        return;
    }
    let mut month_code = rt::room!(string);
    String_::ToStdString(
        &raw mut month_code,
        Cast_String__Object_Tagged(mc_prim.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
    );
    let _month_code = rt::guard(&raw mut month_code);
    // 3. If the length of monthCode is not 3 or 4, throw a RangeError exception.
    if string::size(&raw const month_code) != 3 && string::size(&raw const month_code) != 4 {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_25(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
        return;
    }
    // 4. If the first code unit of monthCode is not 0x004D (LATIN CAPITAL LETTER
    // M), throw a RangeError exception.
    if *string::op_index(&raw mut month_code, 0) as u8 != b'M' {
        let isolate___3 = isolate;
        Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___3),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_25(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
        return;
    }
    // 5. If the second code unit of monthCode is not in the inclusive interval
    // from 0x0030 (DIGIT ZERO) to 0x0039 (DIGIT NINE), throw a RangeError
    // exception.
    if *string::op_index(&raw mut month_code, 1) < b'0' as i8 || *string::op_index(&raw mut month_code, 1) > b'9' as i8
    {
        let isolate___4 = isolate;
        Isolate::Throw(
            isolate___4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___4),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_25(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
        return;
    }
    // 6. If the third code unit of monthCode is not in the inclusive interval
    // from 0x0030 (DIGIT ZERO) to 0x0039 (DIGIT NINE), throw a RangeError
    // exception.
    if *string::op_index(&raw mut month_code, 2) < b'0' as i8 || *string::op_index(&raw mut month_code, 2) > b'9' as i8
    {
        let isolate___5 = isolate;
        Isolate::Throw(
            isolate___5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___5),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_25(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
        return;
    }
    // 7. If the length of monthCode is 4 and the fourth code unit of monthCode is
    // not 0x004C (LATIN CAPITAL LETTER L), throw a RangeError exception.
    if string::size(&raw const month_code) == 4 && *string::op_index(&raw mut month_code, 3) as u8 != b'L' {
        let isolate___6 = isolate;
        Isolate::Throw(
            isolate___6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___6),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_25(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
        return;
    }
    // 8. Let monthCodeDigits be the substring of monthCode from 1 to 3.
    // 9. Let monthCodeInteger be ℝ(StringToNumber(monthCodeDigits)).
    // 10. If monthCodeInteger is 0 and the length of monthCode is not 4, throw a
    // RangeError exception.
    if *string::op_index(&raw mut month_code, 1) as u8 == b'0'
        && *string::op_index(&raw mut month_code, 2) as u8 == b'0'
        && string::size(&raw const month_code) != 4
    {
        let isolate___7 = isolate;
        Isolate::Throw(
            isolate___7,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___7),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_25(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
        return;
    }
    // 11. Return monthCode.
    Just_string(ret, &raw const month_code);
}

pub static ToMonthCode_kMonthCodeOutOfRange: rt::Const<[i8; 25]> =
    rt::Const::new(rt::chars(b"Month code out of range."));

// https://tc39.es/proposal-temporal/#sec-temporal-totemporaloverflow
// Also handles the undefined check from GetOptionsObject
pub unsafe fn ToTemporalOverflowHandleUndefined(
    isolate: *mut Isolate,
    maybe_options: MaybeDirectHandle_Object,
    method_name: *const i8,
) -> Maybe_ArithmeticOverflow {
    let mut options = DirectHandle_Object::new();
    // Default is "constrain"
    if !maybe_options.ToHandle_Object(&raw mut options) || IsUndefined(options.op_deref()) {
        return Just_ArithmeticOverflow_148(temporal_rs_ArithmeticOverflow::new_Value(
            temporal_rs_ArithmeticOverflow::Constrain,
        ));
    }
    let overflow_ident = FactoryBase_Factory::overflow_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
    if !IsJSReceiver(options.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__6550(
                    Isolate::factory(isolate__),
                    message_template::kTemporalWithArg,
                    Factory::NewStringFromStaticChars_23(
                        Isolate::factory(isolate),
                        kOptionMustBeObject.p(),
                        allocation_type::kYoung,
                    ),
                    overflow_ident,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_ArithmeticOverflow::new_NullMaybeType(kNullMaybe);
    }
    // 2. Return ? GetOption(options, "overflow", « String », « "constrain",
    // "reject" », "constrain").
    GetStringOption_ArithmeticOverflow(
        isolate,
        Cast_JSReceiver_Object_DirectHandle(options, SourceLocation::CurrentIfDebug()),
        DirectHandle_String_::new_InternalizedString(overflow_ident),
        method_name,
        span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
            string_view { __data_: c"constrain".as_ptr(), __size_: 9 },
            string_view { __data_: c"reject".as_ptr(), __size_: 6 },
        ])),
        span_const_ArithmeticOverflow::new_ArithmeticOverflow_2(&to_array_ArithmeticOverflow_2(&mut [
            temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Constrain),
            temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Reject),
        ])),
        optional_ArithmeticOverflow::new_Value_0(temporal_rs_ArithmeticOverflow::Constrain),
    )
}

pub unsafe fn GetDirectionOption(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    method_name: *const i8,
) -> Maybe_TransitionDirection {
    // 1. Let stringValue be ? GetOption(options, "direction", string, « "next",
    // "previous" », required).
    let mut dir = temporal_rs_TransitionDirection::new();
    if !Maybe_TransitionDirection::To(
        &GetStringOption_TransitionDirection(
            isolate,
            Cast_JSReceiver_335f(options, SourceLocation::CurrentIfDebug()),
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::direction_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            method_name,
            span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
                string_view { __data_: c"next".as_ptr(), __size_: 4 },
                string_view { __data_: c"previous".as_ptr(), __size_: 8 },
            ])),
            span_const_TransitionDirection::new_TransitionDirection_2(&to_array_TransitionDirection_2(&mut [
                temporal_rs_TransitionDirection::new_Value(temporal_rs_TransitionDirection::Next),
                temporal_rs_TransitionDirection::new_Value(temporal_rs_TransitionDirection::Previous),
            ])),
            optional_TransitionDirection::new(nullopt),
        ),
        &raw mut dir,
    ) {
        return Maybe_TransitionDirection::new_NullMaybeType(kNullMaybe);
    }
    Just_TransitionDirection(dir)
}

// https://tc39.es/proposal-temporal/#sec-temporal-gettemporaldisambiguationoption
// Also handles the undefined check from GetOptionsObject
pub unsafe fn GetTemporalDisambiguationOptionHandleUndefined(
    isolate: *mut Isolate,
    options: DirectHandle_Object,
    method_name: *const i8,
) -> Maybe_Disambiguation {
    // Default is "compatible"
    if IsUndefined(options.op_deref()) {
        return Just_Disambiguation_148(temporal_rs_Disambiguation::new_Value(temporal_rs_Disambiguation::Compatible));
    }
    let disambiguation_ident =
        FactoryBase_Factory::disambiguation_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
    if !IsJSReceiver(options.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__6550(
                    Isolate::factory(isolate__),
                    message_template::kTemporalWithArg,
                    Factory::NewStringFromStaticChars_23(
                        Isolate::factory(isolate),
                        kOptionMustBeObject.p(),
                        allocation_type::kYoung,
                    ),
                    disambiguation_ident,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_Disambiguation::new_NullMaybeType(kNullMaybe);
    }
    // 1. Let stringValue be ?GetOption(options, "disambiguation", string, «
    // "compatible", "earlier", "later", "reject" », "compatible").
    GetStringOption_Disambiguation(
        isolate,
        Cast_JSReceiver_Object_DirectHandle(options, SourceLocation::CurrentIfDebug()),
        DirectHandle_String_::new_InternalizedString(disambiguation_ident),
        method_name,
        span_const_string_view::new_string_view_4(&to_array_const_string_view_4(&[
            string_view { __data_: c"compatible".as_ptr(), __size_: 10 },
            string_view { __data_: c"earlier".as_ptr(), __size_: 7 },
            string_view { __data_: c"later".as_ptr(), __size_: 5 },
            string_view { __data_: c"reject".as_ptr(), __size_: 6 },
        ])),
        span_const_Disambiguation::new_Disambiguation_4(&to_array_Disambiguation_4(&mut [
            temporal_rs_Disambiguation::new_Value(temporal_rs_Disambiguation::Compatible),
            temporal_rs_Disambiguation::new_Value(temporal_rs_Disambiguation::Earlier),
            temporal_rs_Disambiguation::new_Value(temporal_rs_Disambiguation::Later),
            temporal_rs_Disambiguation::new_Value(temporal_rs_Disambiguation::Reject),
        ])),
        optional_Disambiguation::new_Value_0(temporal_rs_Disambiguation::Compatible),
    )
}

// https://tc39.es/proposal-temporal/#sec-temporal-gettemporaloffsetoption
// Also handles the undefined check from GetOptionsObject
pub unsafe fn GetTemporalOffsetOptionHandleUndefined(
    isolate: *mut Isolate,
    options: DirectHandle_Object,
    fallback: temporal_rs_OffsetDisambiguation,
    method_name: *const i8,
) -> Maybe_OffsetDisambiguation {
    // Default is fallback
    if IsUndefined(options.op_deref()) {
        return Just_OffsetDisambiguation(fallback);
    }
    let offset_ident = FactoryBase_Factory::offset_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
    if !IsJSReceiver(options.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__6550(
                    Isolate::factory(isolate__),
                    message_template::kTemporalWithArg,
                    Factory::NewStringFromStaticChars_23(
                        Isolate::factory(isolate),
                        kOptionMustBeObject.p(),
                        allocation_type::kYoung,
                    ),
                    offset_ident,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_OffsetDisambiguation::new_NullMaybeType(kNullMaybe);
    }
    // 5. Let stringValue be ? GetOption(options, "offset", string, « "prefer",
    // "use", "ignore", "reject" », stringFallback).
    GetStringOption_OffsetDisambiguation(
        isolate,
        Cast_JSReceiver_Object_DirectHandle(options, SourceLocation::CurrentIfDebug()),
        DirectHandle_String_::new_InternalizedString(offset_ident),
        method_name,
        span_const_string_view::new_string_view_4(&to_array_const_string_view_4(&[
            string_view { __data_: c"prefer".as_ptr(), __size_: 6 },
            string_view { __data_: c"use".as_ptr(), __size_: 3 },
            string_view { __data_: c"ignore".as_ptr(), __size_: 6 },
            string_view { __data_: c"reject".as_ptr(), __size_: 6 },
        ])),
        span_const_OffsetDisambiguation::new_OffsetDisambiguation_4(&to_array_OffsetDisambiguation_4(&mut [
            temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Prefer),
            temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Use),
            temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Ignore),
            temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Reject),
        ])),
        optional_OffsetDisambiguation::new_OffsetDisambiguation_ref_0(fallback),
    )
}

// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalfractionalseconddigitsoption
pub unsafe fn GetTemporalFractionalSecondDigitsOption(
    isolate: *mut Isolate,
    normalized_options: DirectHandle_JSReceiver,
    method_name: *const i8,
) -> Maybe_Precision {
    let auto_val = temporal_rs_Precision { is_minute: false, precision: optional_u8::new_nullopt_t(nullopt) };
    let factory = Isolate::factory(isolate);
    // 1. Let digitsValue be ?Get(options, "fractionalSecondDigits").
    let mut digits_val = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        normalized_options,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::fractionalSecondDigits_string(
            factory as *mut FactoryBase_Factory,
        )),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut digits_val)
    {
        return Maybe_Precision::new(kNullMaybe);
    }
    // 2. If digitsValue is undefined, return auto.
    if IsUndefined(digits_val.op_deref()) {
        return Just_Precision(auto_val);
    }
    // 3. If digitsValue is not a Number, then
    if !IsNumber(digits_val.op_deref()) {
        let mut string = DirectHandle_String_::new();
        if !Object::ToString_Object_DirectHandle(isolate, digits_val).To_String_(&raw mut string) {
            return Maybe_Precision::new(kNullMaybe);
        }
        //  a. If ? ToString(digitsValue) is not "auto", throw a RangeError
        //  exception.
        if !String_::Equals_Isolate_ptr(
            isolate,
            string,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::auto_string(
                factory as *mut FactoryBase_Factory,
            )),
        ) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_InternalizedString(
                        Isolate::factory(isolate__),
                        message_template::kPropertyValueOutOfRange,
                        FactoryBase_Factory::fractionalSecondDigits_string(factory as *mut FactoryBase_Factory),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe_Precision::new(kNullMaybe);
        }
        //  b. Return auto.
        return Just_Precision(auto_val);
    }
    // 4. If digitsValue is NaN, +∞𝔽, or -∞𝔽, throw a RangeError exception.
    let digits_num = Cast_Number_Object_Tagged(digits_val.op_deref(), SourceLocation::CurrentIfDebug());
    let digits_float = Object::NumberValue_Tagged_Number(digits_num);
    if isnan_f64(digits_float) || isinf_f64(digits_float) {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_InternalizedString(
                    Isolate::factory(isolate___2),
                    message_template::kPropertyValueOutOfRange,
                    FactoryBase_Factory::fractionalSecondDigits_string(factory as *mut FactoryBase_Factory),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_Precision::new(kNullMaybe);
    }
    // 5. Let digitCount be floor(ℝ(digitsValue)).
    let digit_count: f64 = rt::math::floor(digits_float);
    // 6. If digitCount < 0 or digitCount > 9, throw a RangeError exception.
    if digit_count < 0.0 || digit_count > 9.0 {
        let isolate___3 = isolate;
        Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_InternalizedString(
                    Isolate::factory(isolate___3),
                    message_template::kPropertyValueOutOfRange,
                    FactoryBase_Factory::fractionalSecondDigits_string(factory as *mut FactoryBase_Factory),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_Precision::new(kNullMaybe);
    }
    let clamped = CastIntegralDouble_u8(digit_count);
    Just_Precision_148(temporal_rs_Precision {
        is_minute: false,
        precision: optional_u8::__Cr_new_u8_ref_0_u8_ref_389_f5e4b(clamped),
    })
}

// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalunitvaluedoption
pub unsafe fn GetTemporalUnitValuedOption(
    isolate: *mut Isolate,
    normalized_options: DirectHandle_JSReceiver,
    key: DirectHandle_String_,
    default_value: DefaultValue,
    method_name: *const i8,
) -> Maybe_optional_Unit {
    let mut wrapped_default = optional_optional_Unit::new(nullopt);
    if default_value == default_value::kUnset {
        // GetStringOption treats a null default as REQUIRED
        // however, we also wish to handle undefined/UNSET here, which we
        // represent as a None value in the inner optional
        wrapped_default = make_optional_optional_Unit_0(optional_Unit::new_nullopt_t(nullopt));
    }
    let mut value = optional_Value::new();
    if !Maybe_optional_Value::To(
        &GetStringOption_optional_Value(
            isolate,
            normalized_options,
            key,
            method_name,
            span_const_string_view::new_string_view_21(GetTemporalUnitValuedOption_strs.p()),
            span_const_optional_Value::new_optional_Value_21(GetTemporalUnitValuedOption_enums.p()),
            {
                let mut v_1 = rt::room!(optional_optional_Value);
                optional_optional_Value::ctor_optional_Unit_0(&raw mut v_1, &raw const wrapped_default);
                v_1
            },
        ),
        &raw mut value,
    ) {
        return Maybe_optional_Unit::new(kNullMaybe);
    }
    // 7. If value is undefined, return unset.
    // 8. If value is "auto", return auto.
    // 9. Return the value in the "Value" column of Table 21 corresponding to the
    // row with value in its "Singular property name" or "Plural property name"
    // column.
    if value.base.base.base.base.base.has_value() {
        Just_optional_Unit(optional_Unit::new_Unit_0(temporal_rs_Unit::new(*optional_Value::value(&raw mut value))))
    } else {
        Just_optional_Unit(optional_Unit::new_nullopt_t(nullopt))
    }
}

pub static GetTemporalUnitValuedOption_strs: rt::Const<array_string_view_21> = rt::Const::new(array_string_view_21 {
    __elems_: [
        string_view { __data_: c"year".as_ptr(), __size_: 4 },
        string_view { __data_: c"month".as_ptr(), __size_: 5 },
        string_view { __data_: c"week".as_ptr(), __size_: 4 },
        string_view { __data_: c"day".as_ptr(), __size_: 3 },
        string_view { __data_: c"hour".as_ptr(), __size_: 4 },
        string_view { __data_: c"minute".as_ptr(), __size_: 6 },
        string_view { __data_: c"second".as_ptr(), __size_: 6 },
        string_view { __data_: c"millisecond".as_ptr(), __size_: 11 },
        string_view { __data_: c"microsecond".as_ptr(), __size_: 11 },
        string_view { __data_: c"nanosecond".as_ptr(), __size_: 10 },
        string_view { __data_: c"auto".as_ptr(), __size_: 4 },
        string_view { __data_: c"years".as_ptr(), __size_: 5 },
        string_view { __data_: c"months".as_ptr(), __size_: 6 },
        string_view { __data_: c"weeks".as_ptr(), __size_: 5 },
        string_view { __data_: c"days".as_ptr(), __size_: 4 },
        string_view { __data_: c"hours".as_ptr(), __size_: 5 },
        string_view { __data_: c"minutes".as_ptr(), __size_: 7 },
        string_view { __data_: c"seconds".as_ptr(), __size_: 7 },
        string_view { __data_: c"milliseconds".as_ptr(), __size_: 12 },
        string_view { __data_: c"microseconds".as_ptr(), __size_: 12 },
        string_view { __data_: c"nanoseconds".as_ptr(), __size_: 11 },
    ],
});

pub static GetTemporalUnitValuedOption_enums: rt::Const<array_optional_Value_21> =
    rt::Const::new(array_optional_Value_21 {
        __elems_: [
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Year,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Month,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Week,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Day,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Hour,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Minute,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Second,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Millisecond,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Microsecond,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Nanosecond,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Auto,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Year,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Month,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Week,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Day,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Hour,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Minute,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Second,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Millisecond,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Microsecond,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
            optional_Value {
                base: __optional_move_assign_base_Value_1 {
                    base: __optional_copy_assign_base_Value_1 {
                        base: __optional_move_base_Value_1 {
                            base: __optional_copy_base_Value_1 {
                                base: __optional_storage_base_Value {
                                    base: __optional_destruct_base_Value_1 {
                                        __val_: temporal_rs_Unit::Nanosecond,
                                        __engaged_: true,
                                    },
                                },
                            },
                        },
                    },
                },
            },
        ],
    });

pub unsafe fn ValidateTemporalUnitValue(
    isolate: *mut Isolate,
    mut value_or_unset: optional_Unit,
    unit_group: UnitGroup,
    extra_values: optional_Unit,
) -> Maybe_void {
    // 1. If value is unset, return unused.
    if !value_or_unset.base.base.base.base.base.has_value() {
        return JustVoid();
    }
    let value = *optional_Unit::value(&raw mut value_or_unset);
    // 2. If extraValues is present and extraValues contains value, return unused.
    if op_eq_Unit_Unit_0(&raw const extra_values, &raw const value) {
        return JustVoid();
    }
    // 3. Let category be the value in the “Category” column of the row of Table
    // 21 whose “Value” column contains value. If there is no such row, throw a
    // RangeError exception.
    // 4. If category is date and unitGroup is date or datetime, return unused.
    // 5. If category is time and unitGroup is time or datetime, return unused.
    match value.to_Value() {
        temporal_rs_Unit::Auto => {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_27(
                            Isolate::factory(isolate),
                            c"Auto unit not allowed here".as_ptr() as *const [i8; 27],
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
            Maybe_void::new_NullMaybeType(kNullMaybe)
        }
        temporal_rs_Unit::Year | temporal_rs_Unit::Month | temporal_rs_Unit::Week | temporal_rs_Unit::Day => {
            if unit_group == unit_group::kDate || unit_group == unit_group::kDateTime {
                JustVoid()
            } else {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_34(
                                Isolate::factory(isolate),
                                c"Found date unit, expect time unit".as_ptr() as *const [i8; 34],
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
                Maybe_void::new_NullMaybeType(kNullMaybe)
            }
        }
        _ => {
            if unit_group == unit_group::kTime || unit_group == unit_group::kDateTime {
                return JustVoid();
            }
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_34(
                            Isolate::factory(isolate),
                            c"Found date unit, expect time unit".as_ptr() as *const [i8; 34],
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
            Maybe_void::new_NullMaybeType(kNullMaybe)
        }
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-canonicalizecalendar
pub unsafe fn CanonicalizeCalendar(isolate: *mut Isolate, calendar: DirectHandle_String_) -> Maybe_AnyCalendarKind {
    let mut s = rt::room!(string);
    String_::ToStdString(&raw mut s, calendar.op_arrow().op_arrow().op_arrow());
    let _s = rt::guard(&raw mut s);
    // 2. If calendars does not contain the ASCII-lowercase of id, throw a
    // RangeError exception.
    transform_3898(string::begin(&raw mut s), string::end(&raw mut s), string::begin(&raw mut s), Some(tolower));
    let mut cal = temporal_rs_AnyCalendarKind::get_for_str(string::to_string_view(&raw const s));
    if !cal.base.base.base.base.base.has_value() {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String__3742(
                    Isolate::factory(isolate__),
                    message_template::kTemporalWithArg,
                    Factory::NewStringFromStaticChars_22(
                        Isolate::factory(isolate),
                        c"Unknown calendar type".as_ptr() as *const [i8; 22],
                        allocation_type::kYoung,
                    ),
                    calendar,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_AnyCalendarKind::new(kNullMaybe);
    }
    // Other steps unnecessary, we're not storing these as -u- values but rather
    // as enums.
    Just_AnyCalendarKind(*optional_AnyCalendarKind::value(&raw mut cal))
}

// https://tc39.es/proposal-temporal/#sec-temporal-getroundingincrementoption
pub unsafe fn GetRoundingIncrementOption(
    isolate: *mut Isolate,
    normalized_options: DirectHandle_JSReceiver,
) -> Maybe_u32 {
    let mut value = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        normalized_options,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::roundingIncrement_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory)),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return Maybe_u32::new_NullMaybeType(kNullMaybe);
    }
    // 2. If value is undefined, return 1𝔽.
    if IsUndefined(value.op_deref()) {
        return Just_u32_148(1);
    }
    // 3. Let integerIncrement be ? ToIntegerWithTruncation(value).
    let mut integer_increment = 0.0f64;
    if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, value), &raw mut integer_increment) {
        return Maybe_u32::new_NullMaybeType(kNullMaybe);
    }
    // 4. If integerIncrement < 1 or integerIncrement > 10**9, throw a RangeError
    // exception.
    if integer_increment < 1.0 || integer_increment > 1e9 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_22(
                        Isolate::factory(isolate),
                        kIntegerOutOfRange.p(),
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
        return Maybe_u32::new_NullMaybeType(kNullMaybe);
    }
    Just_u32_148(rt::f64_to_u32(integer_increment))
}

// sec-temporal-getroundingmodeoption
pub unsafe fn GetRoundingModeOption(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    fallback: temporal_rs_RoundingMode,
    method_name: *const i8,
) -> v8_Maybe_RoundingMode_cbc18 {
    internal_GetStringOption_RoundingMode_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_a7e95(
        isolate,
        options,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::roundingMode_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        )),
        method_name,
        span_const_string_view::new_string_view_9(&to_array_const_string_view_9(&[
            string_view { __data_: c"ceil".as_ptr(), __size_: 4 },
            string_view { __data_: c"floor".as_ptr(), __size_: 5 },
            string_view { __data_: c"expand".as_ptr(), __size_: 6 },
            string_view { __data_: c"trunc".as_ptr(), __size_: 5 },
            string_view { __data_: c"halfCeil".as_ptr(), __size_: 8 },
            string_view { __data_: c"halfFloor".as_ptr(), __size_: 9 },
            string_view { __data_: c"halfExpand".as_ptr(), __size_: 10 },
            string_view { __data_: c"halfTrunc".as_ptr(), __size_: 9 },
            string_view { __data_: c"halfEven".as_ptr(), __size_: 8 },
        ])),
        __Cr_span_const_RoundingMode_86801::new_RoundingMode_9(GetRoundingModeOption_values.p()),
        __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(fallback),
    )
}

pub static GetRoundingModeOption_values: rt::Const<__Cr_array_RoundingMode_9_0aeab> =
    rt::Const::new(__Cr_array_RoundingMode_9_0aeab {
        __elems_: [
            temporal_rs_RoundingMode { value: temporal_rs_RoundingMode::Ceil },
            temporal_rs_RoundingMode { value: temporal_rs_RoundingMode::Floor },
            temporal_rs_RoundingMode { value: temporal_rs_RoundingMode::Expand },
            temporal_rs_RoundingMode { value: temporal_rs_RoundingMode::Trunc },
            temporal_rs_RoundingMode { value: temporal_rs_RoundingMode::HalfCeil },
            temporal_rs_RoundingMode { value: temporal_rs_RoundingMode::HalfFloor },
            temporal_rs_RoundingMode { value: temporal_rs_RoundingMode::HalfExpand },
            temporal_rs_RoundingMode { value: temporal_rs_RoundingMode::HalfTrunc },
            temporal_rs_RoundingMode { value: temporal_rs_RoundingMode::HalfEven },
        ],
    });

// https://tc39.es/proposal-temporal/#sec-temporal-getshowoffsetoption
pub unsafe fn GetTemporalShowOffsetOption(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    method_name: *const i8,
) -> Maybe_DisplayOffset {
    // 1. Let stringValue be ?GetOption(options, "offset", string, « "auto",
    // "never" », "auto").
    // 2. If stringValue is "never", return never.
    // 3. Return auto.
    GetStringOption_DisplayOffset(
        isolate,
        options,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::offset_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        method_name,
        span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
            string_view { __data_: c"auto".as_ptr(), __size_: 4 },
            string_view { __data_: c"never".as_ptr(), __size_: 5 },
        ])),
        span_const_DisplayOffset::new_DisplayOffset_2(GetTemporalShowOffsetOption_values.p()),
        optional_DisplayOffset::new_Value_0(temporal_rs_DisplayOffset::Auto),
    )
}

// 1. Let stringValue be ?GetOption(options, "offset", string, « "auto",
// "never" », "auto").
// 2. If stringValue is "never", return never.
// 3. Return auto.
pub static GetTemporalShowOffsetOption_values: rt::Const<array_DisplayOffset_2> =
    rt::Const::new(array_DisplayOffset_2 {
        __elems_: [
            temporal_rs_DisplayOffset { value: temporal_rs_DisplayOffset::Auto },
            temporal_rs_DisplayOffset { value: temporal_rs_DisplayOffset::Never },
        ],
    });

// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalshowtimezonenameoption
pub unsafe fn GetTemporalShowTimeZoneNameOption(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    method_name: *const i8,
) -> Maybe_DisplayTimeZone {
    // 1. Let stringValue be ? GetOption(options, "timeZoneName", string, «
    // "auto", "never", "critical" », "auto").
    // 2. If stringValue is "never", return never.
    // 3. If stringValue is "critical", return critical.
    GetStringOption_DisplayTimeZone(
        isolate,
        options,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::timeZoneName_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        )),
        method_name,
        span_const_string_view::new_string_view_3(&to_array_const_string_view_3(&[
            string_view { __data_: c"auto".as_ptr(), __size_: 4 },
            string_view { __data_: c"never".as_ptr(), __size_: 5 },
            string_view { __data_: c"critical".as_ptr(), __size_: 8 },
        ])),
        span_const_DisplayTimeZone::new_DisplayTimeZone_3(GetTemporalShowTimeZoneNameOption_values.p()),
        optional_DisplayTimeZone::new_Value_0(temporal_rs_DisplayTimeZone::Auto),
    )
}

// 1. Let stringValue be ? GetOption(options, "timeZoneName", string, «
// "auto", "never", "critical" », "auto").
// 2. If stringValue is "never", return never.
// 3. If stringValue is "critical", return critical.
pub static GetTemporalShowTimeZoneNameOption_values: rt::Const<array_DisplayTimeZone_3> =
    rt::Const::new(array_DisplayTimeZone_3 {
        __elems_: [
            temporal_rs_DisplayTimeZone { value: temporal_rs_DisplayTimeZone::Auto },
            temporal_rs_DisplayTimeZone { value: temporal_rs_DisplayTimeZone::Never },
            temporal_rs_DisplayTimeZone { value: temporal_rs_DisplayTimeZone::Critical },
        ],
    });

// https://tc39.es/proposal-temporal/#sec-temporal-getdifferencesettings
//
// This does not perform any validity checks, it only does the minimum needed
// to construct a DifferenceSettings object. temporal_rs handles the rest
pub unsafe fn GetDifferenceSettingsWithoutChecks(
    isolate: *mut Isolate,
    options_obj: DirectHandle_Object,
    unit_group: UnitGroup,
    fallback_smallest_unit: optional_Unit,
    method_name: *const i8,
) -> Maybe_DifferenceSettings {
    let mut options = DirectHandle_JSReceiver::new();
    if !GetOptionsObject(isolate, options_obj, method_name).To_JSReceiver(&raw mut options) {
        return Maybe_DifferenceSettings::new(kNullMaybe);
    }
    // 2. Let largestUnit be ? GetTemporalUnitValuedOption(options, "largestUnit",
    // unset).
    let mut largest_unit = optional_Unit::new();
    if !Maybe_optional_Unit::To(
        &GetTemporalUnitValuedOption(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::largestUnit_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            default_value::kUnset,
            method_name,
        ),
        &raw mut largest_unit,
    ) {
        return Maybe_DifferenceSettings::new(kNullMaybe);
    }
    // 4. Let roundingIncrement be ?GetRoundingIncrementOption(options).
    let mut rounding_increment: u32 = 0;
    if !Maybe_u32::To(&GetRoundingIncrementOption(isolate, options), &raw mut rounding_increment) {
        return Maybe_DifferenceSettings::new(kNullMaybe);
    }
    // 5. Let roundingMode be ?GetRoundingModeOption(options, trunc).
    let mut rounding_mode = temporal_rs_RoundingMode::new();
    if !v8_Maybe_RoundingMode_cbc18::To(
        &GetRoundingModeOption(
            isolate,
            options,
            temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
            method_name,
        ),
        &raw mut rounding_mode,
    ) {
        return Maybe_DifferenceSettings::new(kNullMaybe);
    }
    // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(options,
    // "smallestUnit", unset).
    let mut smallest_unit = optional_Unit::new();
    if !Maybe_optional_Unit::To(
        &GetTemporalUnitValuedOption(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            default_value::kUnset,
            method_name,
        ),
        &raw mut smallest_unit,
    ) {
        return Maybe_DifferenceSettings::new(kNullMaybe);
    }
    Just_DifferenceSettings(&mut temporal_rs_DifferenceSettings {
        largest_unit,
        smallest_unit,
        rounding_mode: __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(rounding_mode),
        increment: optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(rounding_increment),
    })
}

// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalshowcalendarnameoption
pub unsafe fn GetTemporalShowCalendarNameOption(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    method_name: *const i8,
) -> Maybe_DisplayCalendar {
    // 1. Return ? GetOption(normalizedOptions, "calendarName", « String », «
    // "auto", "always", "never" », "auto").
    GetStringOption_DisplayCalendar(
        isolate,
        options,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::calendarName_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        )),
        method_name,
        span_const_string_view::new_string_view_4(&to_array_const_string_view_4(&[
            string_view { __data_: c"auto".as_ptr(), __size_: 4 },
            string_view { __data_: c"always".as_ptr(), __size_: 6 },
            string_view { __data_: c"never".as_ptr(), __size_: 5 },
            string_view { __data_: c"critical".as_ptr(), __size_: 8 },
        ])),
        span_const_DisplayCalendar::new_DisplayCalendar_4(&to_array_DisplayCalendar_4(&mut [
            temporal_rs_DisplayCalendar::new_Value(temporal_rs_DisplayCalendar::Auto),
            temporal_rs_DisplayCalendar::new_Value(temporal_rs_DisplayCalendar::Always),
            temporal_rs_DisplayCalendar::new_Value(temporal_rs_DisplayCalendar::Never),
            temporal_rs_DisplayCalendar::new_Value(temporal_rs_DisplayCalendar::Critical),
        ])),
        optional_DisplayCalendar::new_Value_0(temporal_rs_DisplayCalendar::Auto),
    )
}

// convenience method for getting the "calendar" field off of a Temporal object
pub unsafe fn ExtractCalendarFrom(isolate: *mut Isolate, calendar_like: Tagged_HeapObject) -> optional_AnyCalendarKind {
    let instance_type = Map::instance_type(HeapObject::map(calendar_like.op_arrow()).op_arrow());
    // a. If temporalCalendarLike has an [[InitializedTemporalDate]],
    // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
    // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    //
    // i. Return temporalCalendarLike.[[Calendar]].
    if IsJSTemporalPlainDate_InstanceType(instance_type) {
        return optional_AnyCalendarKind::new_AnyCalendarKind_0(Calendar::kind(PlainDate::calendar(
            CppGCManaged_PlainDate_Ptr::op_arrow(
                &mut rt::scoped(JSTemporalPlainDate::wrapped_rust(
                    Cast_bb4e(calendar_like, SourceLocation::CurrentIfDebug()).op_arrow(),
                ))
                .0,
            ),
        )));
    } else if IsJSTemporalPlainDateTime_InstanceType(instance_type) {
        return optional_AnyCalendarKind::new_AnyCalendarKind_0(Calendar::kind(PlainDateTime::calendar(
            CppGCManaged_PlainDateTime_Ptr::op_arrow(
                &mut rt::scoped(JSTemporalPlainDateTime::wrapped_rust(
                    Cast_9537(calendar_like, SourceLocation::CurrentIfDebug()).op_arrow(),
                ))
                .0,
            ),
        )));
    } else if IsJSTemporalPlainMonthDay_InstanceType(instance_type) {
        return optional_AnyCalendarKind::new_AnyCalendarKind_0(Calendar::kind(PlainMonthDay::calendar(
            CppGCManaged_PlainMonthDay_Ptr::op_arrow(
                &mut rt::scoped(JSTemporalPlainMonthDay::wrapped_rust(
                    Cast_5164(calendar_like, SourceLocation::CurrentIfDebug()).op_arrow(),
                ))
                .0,
            ),
        )));
    } else if IsJSTemporalPlainYearMonth_InstanceType(instance_type) {
        return optional_AnyCalendarKind::new_AnyCalendarKind_0(Calendar::kind(PlainYearMonth::calendar(
            CppGCManaged_PlainYearMonth_Ptr::op_arrow(
                &mut rt::scoped(JSTemporalPlainYearMonth::wrapped_rust(
                    Cast_6f86(calendar_like, SourceLocation::CurrentIfDebug()).op_arrow(),
                ))
                .0,
            ),
        )));
    } else if IsJSTemporalZonedDateTime_InstanceType(instance_type) {
        return optional_AnyCalendarKind::new_AnyCalendarKind_0(Calendar::kind(ZonedDateTime::calendar(
            CppGCManaged_ZonedDateTime_Ptr::op_arrow(
                &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                    Cast_cd0f(calendar_like, SourceLocation::CurrentIfDebug()).op_arrow(),
                ))
                .0,
            ),
        )));
    }
    optional_AnyCalendarKind::new(nullopt)
}

// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalcalendarslotvaluewithisodefault
pub unsafe fn ToTemporalCalendarIdentifier(
    isolate: *mut Isolate,
    calendar_like: DirectHandle_Object,
) -> Maybe_AnyCalendarKind {
    // 1. If temporalCalendarLike is an Object, then
    if IsHeapObject(calendar_like.op_deref()) {
        // a. If temporalCalendarLike has an [[InitializedTemporalDate]],
        // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
        // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
        // internal slot, then
        //
        //  i. Return temporalCalendarLike.[[Calendar]].
        let mut cal_field = ExtractCalendarFrom(
            isolate,
            Cast_HeapObject_Object_Tagged(calendar_like.op_deref(), SourceLocation::CurrentIfDebug()),
        );
        if cal_field.base.base.base.base.base.has_value() {
            return Just_AnyCalendarKind(*optional_AnyCalendarKind::value(&raw mut cal_field));
        }
    }
    // 2. If temporalCalendarLike is not a String, throw a TypeError exception.
    if !IsString(calendar_like.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_55(
                        Isolate::factory(isolate),
                        c"Calendar must be string or calendared Temporal object.".as_ptr() as *const [i8; 55],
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
        return Maybe_AnyCalendarKind::new(kNullMaybe);
    }
    let mut stdstr = rt::room!(string);
    String_::ToStdString(
        &raw mut stdstr,
        Cast_String__Object_DirectHandle(calendar_like, SourceLocation::CurrentIfDebug())
            .op_arrow()
            .op_arrow()
            .op_arrow(),
    );
    let _stdstr = rt::guard(&raw mut stdstr);
    // 3. Let identifier be ?ParseTemporalCalendarString(temporalCalendarLike).
    // 4. Return ?CanonicalizeCalendar(identifier).
    let mut kind =
        temporal_rs_AnyCalendarKind::parse_temporal_calendar_string(string::to_string_view(&raw const stdstr));
    if kind.base.base.base.base.base.has_value() {
        Just_AnyCalendarKind(*optional_AnyCalendarKind::value(&raw mut kind))
    } else {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_24(
                        Isolate::factory(isolate),
                        c"Invalid calendar string".as_ptr() as *const [i8; 24],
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
        Maybe_AnyCalendarKind::new(kNullMaybe)
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalcalendarslotvaluewithisodefault
pub unsafe fn GetTemporalCalendarIdentifierWithISODefault(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
) -> Maybe_AnyCalendarKind {
    // 1. If item has an [[InitializedTemporalDate]],
    // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
    // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    //
    // a. Return item.[[Calendar]].
    if IsHeapObject_Tagged_HeapObject(options.op_deref().base) {
        let mut cal_field = ExtractCalendarFrom(
            isolate,
            Cast_HeapObject_JSReceiver_Tagged(options.op_deref(), SourceLocation::CurrentIfDebug()),
        );
        if cal_field.base.base.base.base.base.has_value() {
            return Just_AnyCalendarKind(*optional_AnyCalendarKind::value(&raw mut cal_field));
        }
    }
    // 2. Let calendarLike be ?Get(item, "calendar").
    let mut calendar = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        options,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::calendar_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut calendar)
    {
        return Maybe_AnyCalendarKind::new(kNullMaybe);
    }
    // 3. If calendarLike is undefined, then
    if IsUndefined(calendar.op_deref()) {
        // a. Return "iso8601".
        return Just_AnyCalendarKind_148(temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso));
    }
    ToTemporalCalendarIdentifier(isolate, calendar)
}

pub static kToStringAuto: rt::Const<temporal_rs_ToStringRoundingOptions> = rt::Const::new(rt::zeroed());

// Generic code for calling to_string()
//
// It has two varargs since there may be some implicit conversions between
// the args passed to this method and the args expected by Rust.
//
// https://tc39.es/proposal-temporal/#sec-temporal-temporaldurationtostring
// https://tc39.es/proposal-temporal/#sec-temporal-temporalinstanttostring
// https://tc39.es/proposal-temporal/#sec-temporal-temporalplaindatetostring
// https://tc39.es/proposal-temporal/#sec-temporal-temporaltimerecordtostring
// https://tc39.es/proposal-temporal/#sec-temporal-temporalisodatetimetostring
// https://tc39.es/proposal-temporal/#sec-temporal-temporalplainyearmonthtostring
// https://tc39.es/proposal-temporal/#sec-temporal-temporalplainmonthdaytostring
// https://tc39.es/proposal-temporal/#sec-temporal-temporalplainzoneddatetimetostring
pub unsafe fn GenericTemporalToString_1fc9(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainDate,
    method: rt::MemberFn,
    args: temporal_rs_DisplayCalendar,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalPlainDate::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_PlainDate_Ptr::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainDate, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(args),
    );
    let _output = rt::guard(&raw mut output);
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_8343(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainDate,
    method: rt::MemberFn,
    args: DisplayCalendar_Value,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalPlainDate::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_PlainDate_Ptr::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainDate, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(temporal_rs_DisplayCalendar::new_Value(args)),
    );
    let _output = rt::guard(&raw mut output);
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_2edc(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainMonthDay,
    method: rt::MemberFn,
    args: temporal_rs_DisplayCalendar,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalPlainMonthDay::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_PlainMonthDay_Ptr::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainMonthDay, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(args),
    );
    let _output = rt::guard(&raw mut output);
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_6644(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainMonthDay,
    method: rt::MemberFn,
    args: DisplayCalendar_Value,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalPlainMonthDay::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_PlainMonthDay_Ptr::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainMonthDay, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(temporal_rs_DisplayCalendar::new_Value(args)),
    );
    let _output = rt::guard(&raw mut output);
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_5ad2(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainYearMonth,
    method: rt::MemberFn,
    args: temporal_rs_DisplayCalendar,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalPlainYearMonth::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_PlainYearMonth_Ptr::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainYearMonth, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(args),
    );
    let _output = rt::guard(&raw mut output);
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_60c8(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainYearMonth,
    method: rt::MemberFn,
    args: DisplayCalendar_Value,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalPlainYearMonth::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_PlainYearMonth_Ptr::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainYearMonth, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(temporal_rs_DisplayCalendar::new_Value(args)),
    );
    let _output = rt::guard(&raw mut output);
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

// Same as the above, but bubbles out Rust errors
pub unsafe fn GenericTemporalToString_1aa5(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalDuration,
    method: rt::MemberFn,
    args: temporal_rs_ToStringRoundingOptions,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalDuration::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    let mut output = rt::room!(string);
    string::ctor(&raw mut output);
    let _output = rt::guard(&raw mut output);
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe_string);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_Duration_Ptr::raw(&raw mut rust_object);
            method.get::<unsafe fn(*mut result_string_TemporalError, *const Duration, temporal_rs_ToStringRoundingOptions), _>(this_3)(t_2.p(), method.adjust(this_3), args);
            t_2.live()
        });
        !Maybe_string::MoveTo(t_1.live(), &raw mut output)
    } {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_095c(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalInstant,
    method: rt::MemberFn,
    args: nullopt_t,
    args_5: temporal_rs_ToStringRoundingOptions,
    args_6: reference_wrapper_Provider,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalInstant::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    let mut output = rt::room!(string);
    string::ctor(&raw mut output);
    let _output = rt::guard(&raw mut output);
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe_string);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_Instant_Ptr::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut result_string_TemporalError,
                *const Instant,
                optional_TimeZone,
                temporal_rs_ToStringRoundingOptions,
                *const Provider,
            ), _>(this_3)(
                t_2.p(),
                method.adjust(this_3),
                optional_TimeZone::new_nullopt_t(args),
                args_5,
                args_6.to_Provider_ref(),
            );
            t_2.live()
        });
        !Maybe_string::MoveTo(t_1.live(), &raw mut output)
    } {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_409c(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalInstant,
    method: rt::MemberFn,
    args: optional_TimeZone,
    args_5: temporal_rs_ToStringRoundingOptions,
    args_6: reference_wrapper_Provider,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalInstant::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    let mut output = rt::room!(string);
    string::ctor(&raw mut output);
    let _output = rt::guard(&raw mut output);
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe_string);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_Instant_Ptr::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut result_string_TemporalError,
                *const Instant,
                optional_TimeZone,
                temporal_rs_ToStringRoundingOptions,
                *const Provider,
            ), _>(this_3)(t_2.p(), method.adjust(this_3), args, args_5, args_6.to_Provider_ref());
            t_2.live()
        });
        !Maybe_string::MoveTo(t_1.live(), &raw mut output)
    } {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_3319(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainDateTime,
    method: rt::MemberFn,
    args: temporal_rs_ToStringRoundingOptions,
    args_5: temporal_rs_DisplayCalendar,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalPlainDateTime::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    let mut output = rt::room!(string);
    string::ctor(&raw mut output);
    let _output = rt::guard(&raw mut output);
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe_string);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_PlainDateTime_Ptr::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut result_string_TemporalError,
                *const PlainDateTime,
                temporal_rs_ToStringRoundingOptions,
                u32,
            ), _>(this_3)(t_2.p(), method.adjust(this_3), args, rt::same_bytes(args_5));
            t_2.live()
        });
        !Maybe_string::MoveTo(t_1.live(), &raw mut output)
    } {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_64f6(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainDateTime,
    method: rt::MemberFn,
    args: temporal_rs_ToStringRoundingOptions,
    args_5: DisplayCalendar_Value,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalPlainDateTime::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    let mut output = rt::room!(string);
    string::ctor(&raw mut output);
    let _output = rt::guard(&raw mut output);
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe_string);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_PlainDateTime_Ptr::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut result_string_TemporalError,
                *const PlainDateTime,
                temporal_rs_ToStringRoundingOptions,
                u32,
            ), _>(this_3)(
                t_2.p(),
                method.adjust(this_3),
                args,
                rt::same_bytes(temporal_rs_DisplayCalendar::new_Value(args_5)),
            );
            t_2.live()
        });
        !Maybe_string::MoveTo(t_1.live(), &raw mut output)
    } {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_4620(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainTime,
    method: rt::MemberFn,
    args: temporal_rs_ToStringRoundingOptions,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalPlainTime::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    let mut output = rt::room!(string);
    string::ctor(&raw mut output);
    let _output = rt::guard(&raw mut output);
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe_string);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_PlainTime_Ptr::raw(&raw mut rust_object);
            method.get::<unsafe fn(*mut result_string_TemporalError, *const PlainTime, temporal_rs_ToStringRoundingOptions), _>(this_3)(t_2.p(), method.adjust(this_3), args);
            t_2.live()
        });
        !Maybe_string::MoveTo(t_1.live(), &raw mut output)
    } {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_88e3(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalZonedDateTime,
    method: rt::MemberFn,
    args: temporal_rs_DisplayOffset,
    args_5: temporal_rs_DisplayTimeZone,
    args_6: temporal_rs_DisplayCalendar,
    args_7: temporal_rs_ToStringRoundingOptions,
    args_8: reference_wrapper_Provider,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    let mut output = rt::room!(string);
    string::ctor(&raw mut output);
    let _output = rt::guard(&raw mut output);
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe_string);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_ZonedDateTime_Ptr::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut result_string_TemporalError,
                *const ZonedDateTime,
                u32,
                u32,
                u32,
                temporal_rs_ToStringRoundingOptions,
                *const Provider,
            ), _>(this_3)(
                t_2.p(),
                method.adjust(this_3),
                rt::same_bytes(args),
                rt::same_bytes(args_5),
                rt::same_bytes(args_6),
                args_7,
                args_8.to_Provider_ref(),
            );
            t_2.live()
        });
        !Maybe_string::MoveTo(t_1.live(), &raw mut output)
    } {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_e001(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalZonedDateTime,
    method: rt::MemberFn,
    args: DisplayOffset_Value,
    args_5: DisplayTimeZone_Value,
    args_6: DisplayCalendar_Value,
    args_7: temporal_rs_ToStringRoundingOptions,
    args_8: reference_wrapper_Provider,
) -> MaybeDirectHandle_String_ {
    let mut rust_object = JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    let mut output = rt::room!(string);
    string::ctor(&raw mut output);
    let _output = rt::guard(&raw mut output);
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe_string);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_ZonedDateTime_Ptr::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut result_string_TemporalError,
                *const ZonedDateTime,
                u32,
                u32,
                u32,
                temporal_rs_ToStringRoundingOptions,
                *const Provider,
            ), _>(this_3)(
                t_2.p(),
                method.adjust(this_3),
                rt::same_bytes(temporal_rs_DisplayOffset::new_Value(args)),
                rt::same_bytes(temporal_rs_DisplayTimeZone::new_Value(args_5)),
                rt::same_bytes(temporal_rs_DisplayCalendar::new_Value(args_6)),
                args_7,
                args_8.to_Provider_ref(),
            );
            t_2.live()
        });
        !Maybe_string::MoveTo(t_1.live(), &raw mut output)
    } {
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const output));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

pub static kNullPartialDate: rt::Const<temporal_rs_PartialDate> = rt::Const::new(temporal_rs_PartialDate {
    year: optional_i32 {
        base: __optional_move_assign_base_i32_1 {
            base: __optional_copy_assign_base_i32_1 {
                base: __optional_move_base_i32_1 {
                    base: __optional_copy_base_i32_1 {
                        base: __optional_storage_base_i32 {
                            base: __optional_destruct_base_i32_1 { __val_: 0, __engaged_: false },
                        },
                    },
                },
            },
        },
    },
    month: optional_u8 {
        base: __optional_move_assign_base_u8_1 {
            base: __optional_copy_assign_base_u8_1 {
                base: __optional_move_base_u8_1 {
                    base: __optional_copy_base_u8_1 {
                        base: __optional_storage_base_u8 {
                            base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                        },
                    },
                },
            },
        },
    },
    month_code: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
    day: optional_u8 {
        base: __optional_move_assign_base_u8_1 {
            base: __optional_copy_assign_base_u8_1 {
                base: __optional_move_base_u8_1 {
                    base: __optional_copy_base_u8_1 {
                        base: __optional_storage_base_u8 {
                            base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                        },
                    },
                },
            },
        },
    },
    era: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
    era_year: optional_i32 {
        base: __optional_move_assign_base_i32_1 {
            base: __optional_copy_assign_base_i32_1 {
                base: __optional_move_base_i32_1 {
                    base: __optional_copy_base_i32_1 {
                        base: __optional_storage_base_i32 {
                            base: __optional_destruct_base_i32_1 { __val_: 0, __engaged_: false },
                        },
                    },
                },
            },
        },
    },
    calendar: temporal_rs_AnyCalendarKind { value: temporal_rs_AnyCalendarKind::Iso },
});

pub static kNullPartialTime: rt::Const<temporal_rs_PartialTime> = rt::Const::new(rt::zeroed());

pub static kNullPartialZonedDateTime: rt::Const<temporal_rs_PartialZonedDateTime> =
    rt::Const::new(temporal_rs_PartialZonedDateTime {
        date: temporal_rs_PartialDate {
            year: optional_i32 {
                base: __optional_move_assign_base_i32_1 {
                    base: __optional_copy_assign_base_i32_1 {
                        base: __optional_move_base_i32_1 {
                            base: __optional_copy_base_i32_1 {
                                base: __optional_storage_base_i32 {
                                    base: __optional_destruct_base_i32_1 { __val_: 0, __engaged_: false },
                                },
                            },
                        },
                    },
                },
            },
            month: optional_u8 {
                base: __optional_move_assign_base_u8_1 {
                    base: __optional_copy_assign_base_u8_1 {
                        base: __optional_move_base_u8_1 {
                            base: __optional_copy_base_u8_1 {
                                base: __optional_storage_base_u8 {
                                    base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                                },
                            },
                        },
                    },
                },
            },
            month_code: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
            day: optional_u8 {
                base: __optional_move_assign_base_u8_1 {
                    base: __optional_copy_assign_base_u8_1 {
                        base: __optional_move_base_u8_1 {
                            base: __optional_copy_base_u8_1 {
                                base: __optional_storage_base_u8 {
                                    base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                                },
                            },
                        },
                    },
                },
            },
            era: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
            era_year: optional_i32 {
                base: __optional_move_assign_base_i32_1 {
                    base: __optional_copy_assign_base_i32_1 {
                        base: __optional_move_base_i32_1 {
                            base: __optional_copy_base_i32_1 {
                                base: __optional_storage_base_i32 {
                                    base: __optional_destruct_base_i32_1 { __val_: 0, __engaged_: false },
                                },
                            },
                        },
                    },
                },
            },
            calendar: temporal_rs_AnyCalendarKind { value: temporal_rs_AnyCalendarKind::Iso },
        },
        time: temporal_rs_PartialTime {
            hour: optional_u8 {
                base: __optional_move_assign_base_u8_1 {
                    base: __optional_copy_assign_base_u8_1 {
                        base: __optional_move_base_u8_1 {
                            base: __optional_copy_base_u8_1 {
                                base: __optional_storage_base_u8 {
                                    base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                                },
                            },
                        },
                    },
                },
            },
            minute: optional_u8 {
                base: __optional_move_assign_base_u8_1 {
                    base: __optional_copy_assign_base_u8_1 {
                        base: __optional_move_base_u8_1 {
                            base: __optional_copy_base_u8_1 {
                                base: __optional_storage_base_u8 {
                                    base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                                },
                            },
                        },
                    },
                },
            },
            second: optional_u8 {
                base: __optional_move_assign_base_u8_1 {
                    base: __optional_copy_assign_base_u8_1 {
                        base: __optional_move_base_u8_1 {
                            base: __optional_copy_base_u8_1 {
                                base: __optional_storage_base_u8 {
                                    base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                                },
                            },
                        },
                    },
                },
            },
            millisecond: optional_u16 {
                base: __optional_move_assign_base_u16_1 {
                    base: __optional_copy_assign_base_u16_1 {
                        base: __optional_move_base_u16_1 {
                            base: __optional_copy_base_u16_1 {
                                base: __optional_storage_base_u16 {
                                    base: __optional_destruct_base_u16_1 { __val_: 0, __engaged_: false },
                                },
                            },
                        },
                    },
                },
            },
            microsecond: optional_u16 {
                base: __optional_move_assign_base_u16_1 {
                    base: __optional_copy_assign_base_u16_1 {
                        base: __optional_move_base_u16_1 {
                            base: __optional_copy_base_u16_1 {
                                base: __optional_storage_base_u16 {
                                    base: __optional_destruct_base_u16_1 { __val_: 0, __engaged_: false },
                                },
                            },
                        },
                    },
                },
            },
            nanosecond: optional_u16 {
                base: __optional_move_assign_base_u16_1 {
                    base: __optional_copy_assign_base_u16_1 {
                        base: __optional_move_base_u16_1 {
                            base: __optional_copy_base_u16_1 {
                                base: __optional_storage_base_u16 {
                                    base: __optional_destruct_base_u16_1 { __val_: 0, __engaged_: false },
                                },
                            },
                        },
                    },
                },
            },
        },
        offset: optional_string_view {
            base: __optional_move_assign_base_string_view_1 {
                base: __optional_copy_assign_base_string_view_1 {
                    base: __optional_move_base_string_view_1 {
                        base: __optional_copy_base_string_view_1 {
                            base: __optional_storage_base_string_view {
                                base: __optional_destruct_base_string_view_1 {
                                    __val_: string_view { __data_: std::ptr::null::<i8>(), __size_: 0 },
                                    __engaged_: false,
                                },
                            },
                        },
                    },
                },
            },
        },
        timezone: optional_TimeZone {
            base: __optional_move_assign_base_TimeZone_1 {
                base: __optional_copy_assign_base_TimeZone_1 {
                    base: __optional_move_base_TimeZone_1 {
                        base: __optional_copy_base_TimeZone_1 {
                            base: __optional_storage_base_TimeZone {
                                base: __optional_destruct_base_TimeZone_1 {
                                    __val_: temporal_rs_TimeZone {
                                        offset_minutes: 0,
                                        resolved_id: 0,
                                        normalized_id: 0,
                                        is_iana_id: false,
                                    },
                                    __engaged_: false,
                                },
                            },
                        },
                    },
                },
            },
        },
    });

pub static kNullPartialDateTime: rt::Const<temporal_rs_PartialDateTime> = rt::Const::new(temporal_rs_PartialDateTime {
    date: temporal_rs_PartialDate {
        year: optional_i32 {
            base: __optional_move_assign_base_i32_1 {
                base: __optional_copy_assign_base_i32_1 {
                    base: __optional_move_base_i32_1 {
                        base: __optional_copy_base_i32_1 {
                            base: __optional_storage_base_i32 {
                                base: __optional_destruct_base_i32_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        },
        month: optional_u8 {
            base: __optional_move_assign_base_u8_1 {
                base: __optional_copy_assign_base_u8_1 {
                    base: __optional_move_base_u8_1 {
                        base: __optional_copy_base_u8_1 {
                            base: __optional_storage_base_u8 {
                                base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        },
        month_code: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        day: optional_u8 {
            base: __optional_move_assign_base_u8_1 {
                base: __optional_copy_assign_base_u8_1 {
                    base: __optional_move_base_u8_1 {
                        base: __optional_copy_base_u8_1 {
                            base: __optional_storage_base_u8 {
                                base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        },
        era: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        era_year: optional_i32 {
            base: __optional_move_assign_base_i32_1 {
                base: __optional_copy_assign_base_i32_1 {
                    base: __optional_move_base_i32_1 {
                        base: __optional_copy_base_i32_1 {
                            base: __optional_storage_base_i32 {
                                base: __optional_destruct_base_i32_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        },
        calendar: temporal_rs_AnyCalendarKind { value: temporal_rs_AnyCalendarKind::Iso },
    },
    time: temporal_rs_PartialTime {
        hour: optional_u8 {
            base: __optional_move_assign_base_u8_1 {
                base: __optional_copy_assign_base_u8_1 {
                    base: __optional_move_base_u8_1 {
                        base: __optional_copy_base_u8_1 {
                            base: __optional_storage_base_u8 {
                                base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        },
        minute: optional_u8 {
            base: __optional_move_assign_base_u8_1 {
                base: __optional_copy_assign_base_u8_1 {
                    base: __optional_move_base_u8_1 {
                        base: __optional_copy_base_u8_1 {
                            base: __optional_storage_base_u8 {
                                base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        },
        second: optional_u8 {
            base: __optional_move_assign_base_u8_1 {
                base: __optional_copy_assign_base_u8_1 {
                    base: __optional_move_base_u8_1 {
                        base: __optional_copy_base_u8_1 {
                            base: __optional_storage_base_u8 {
                                base: __optional_destruct_base_u8_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        },
        millisecond: optional_u16 {
            base: __optional_move_assign_base_u16_1 {
                base: __optional_copy_assign_base_u16_1 {
                    base: __optional_move_base_u16_1 {
                        base: __optional_copy_base_u16_1 {
                            base: __optional_storage_base_u16 {
                                base: __optional_destruct_base_u16_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        },
        microsecond: optional_u16 {
            base: __optional_move_assign_base_u16_1 {
                base: __optional_copy_assign_base_u16_1 {
                    base: __optional_move_base_u16_1 {
                        base: __optional_copy_base_u16_1 {
                            base: __optional_storage_base_u16 {
                                base: __optional_destruct_base_u16_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        },
        nanosecond: optional_u16 {
            base: __optional_move_assign_base_u16_1 {
                base: __optional_copy_assign_base_u16_1 {
                    base: __optional_move_base_u16_1 {
                        base: __optional_copy_base_u16_1 {
                            base: __optional_storage_base_u16 {
                                base: __optional_destruct_base_u16_1 { __val_: 0, __engaged_: false },
                            },
                        },
                    },
                },
            },
        },
    },
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeRecord {
    pub hour: optional_f64,
    pub minute: optional_f64,
    pub second: optional_f64,
    pub millisecond: optional_f64,
    pub microsecond: optional_f64,
    pub nanosecond: optional_f64,
}

impl TimeRecord {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hour: optional_f64::new_nullopt_t(nullopt),
            minute: optional_f64::new_nullopt_t(nullopt),
            second: optional_f64::new_nullopt_t(nullopt),
            millisecond: optional_f64::new_nullopt_t(nullopt),
            microsecond: optional_f64::new_nullopt_t(nullopt),
            nanosecond: optional_f64::new_nullopt_t(nullopt),
        }
    }

    // https://tc39.es/proposal-temporal/#sec-temporal-regulatetime
    //
    // N.B. The spec implicitly assumes all fields are set; however
    // we plan to call this in contexts where they are not (e.g. during
    // .with(). Fortunately, )
    pub unsafe fn Regulate(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe_PartialTime {
        let mut partial = *kNullPartialTime.p();
        // 1. If overflow is constrain, then
        if overflow.to_Value() as i32 == temporal_rs_ArithmeticOverflow::Constrain as i32 {
            // a. Set hour to the result of clamping hour between 0 and 23.
            if (*this).hour.base.base.base.base.base.has_value() {
                partial.hour = optional_u8::new_u8_0(ClampIntegralDouble_u8(
                    *optional_f64::__Cr_value_e1b60(&raw mut (*this).hour),
                    0,
                    23,
                ));
            }
            // b. Set minute to the result of clamping minute between 0 and 59.
            if (*this).minute.base.base.base.base.base.has_value() {
                partial.minute = optional_u8::new_u8_0(ClampIntegralDouble_u8(
                    *optional_f64::__Cr_value_e1b60(&raw mut (*this).minute),
                    0,
                    59,
                ));
            }
            // c. Set second to the result of clamping second between 0 and 59.
            if (*this).second.base.base.base.base.base.has_value() {
                partial.second = optional_u8::new_u8_0(ClampIntegralDouble_u8(
                    *optional_f64::__Cr_value_e1b60(&raw mut (*this).second),
                    0,
                    59,
                ));
            }
            // d. Set millisecond to the result of clamping millisecond between 0 and
            // 999.
            if (*this).millisecond.base.base.base.base.base.has_value() {
                partial.millisecond = optional_u16::new_u16_0(ClampIntegralDouble_u16(
                    *optional_f64::__Cr_value_e1b60(&raw mut (*this).millisecond),
                    0,
                    999,
                ));
            }
            // e. Set microsecond to the result of clamping microsecond between 0 and
            // 999.
            if (*this).microsecond.base.base.base.base.base.has_value() {
                partial.microsecond = optional_u16::new_u16_0(ClampIntegralDouble_u16(
                    *optional_f64::__Cr_value_e1b60(&raw mut (*this).microsecond),
                    0,
                    999,
                ));
            }
            // f. Set nanosecond to the result of clamping nanosecond between 0 and 999.
            if (*this).nanosecond.base.base.base.base.base.has_value() {
                partial.nanosecond = optional_u16::new_u16_0(ClampIntegralDouble_u16(
                    *optional_f64::__Cr_value_e1b60(&raw mut (*this).nanosecond),
                    0,
                    999,
                ));
            }
        } else {
            // b. If IsValidTime(hour, minute, second, millisecond, microsecond,
            // nanosecond) is false, throw a RangeError exception.
            if !IsValidTime(
                optional_f64::value_or_i32_const(&raw const (*this).hour, &mut 0),
                optional_f64::value_or_i32_const(&raw const (*this).minute, &mut 0),
                optional_f64::value_or_i32_const(&raw const (*this).second, &mut 0),
                optional_f64::value_or_i32_const(&raw const (*this).millisecond, &mut 0),
                optional_f64::value_or_i32_const(&raw const (*this).microsecond, &mut 0),
                optional_f64::value_or_i32_const(&raw const (*this).nanosecond, &mut 0),
            ) {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_Handle_String_(
                            Isolate::factory(isolate__),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_22(
                                Isolate::factory(isolate),
                                c"Invalid time provided".as_ptr() as *const [i8; 22],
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
                return Maybe_PartialTime::new(kNullMaybe);
            }
            if (*this).hour.base.base.base.base.base.has_value() {
                partial.hour = optional_u8::new_u8_0(CastIntegralDouble_u8(*optional_f64::__Cr_value_e1b60(
                    &raw mut (*this).hour,
                )));
            }
            if (*this).minute.base.base.base.base.base.has_value() {
                partial.minute = optional_u8::new_u8_0(CastIntegralDouble_u8(*optional_f64::__Cr_value_e1b60(
                    &raw mut (*this).minute,
                )));
            }
            if (*this).second.base.base.base.base.base.has_value() {
                partial.second = optional_u8::new_u8_0(CastIntegralDouble_u8(*optional_f64::__Cr_value_e1b60(
                    &raw mut (*this).second,
                )));
            }
            if (*this).millisecond.base.base.base.base.base.has_value() {
                partial.millisecond = optional_u16::new_u16_0(CastIntegralDouble_u16(*optional_f64::__Cr_value_e1b60(
                    &raw mut (*this).millisecond,
                )));
            }
            if (*this).microsecond.base.base.base.base.base.has_value() {
                partial.microsecond = optional_u16::new_u16_0(CastIntegralDouble_u16(*optional_f64::__Cr_value_e1b60(
                    &raw mut (*this).microsecond,
                )));
            }
            if (*this).nanosecond.base.base.base.base.base.has_value() {
                partial.nanosecond = optional_u16::new_u16_0(CastIntegralDouble_u16(*optional_f64::__Cr_value_e1b60(
                    &raw mut (*this).nanosecond,
                )));
            }
        }
        Just_PartialTime(&raw const partial)
    }
}

pub unsafe fn temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_c8fd7(
    rust_object: *mut CppGCManaged_PlainDateTime_Ptr,
) -> temporal_rs_PartialTime {
    temporal_rs_PartialTime {
        hour: optional_u8::new_u8_0(PlainDateTime::hour(CppGCManaged_PlainDateTime_Ptr::op_arrow(rust_object))),
        minute: optional_u8::new_u8_0(PlainDateTime::minute(CppGCManaged_PlainDateTime_Ptr::op_arrow(rust_object))),
        second: optional_u8::new_u8_0(PlainDateTime::second(CppGCManaged_PlainDateTime_Ptr::op_arrow(rust_object))),
        millisecond: optional_u16::new_u16_0(PlainDateTime::millisecond(CppGCManaged_PlainDateTime_Ptr::op_arrow(
            rust_object,
        ))),
        microsecond: optional_u16::new_u16_0(PlainDateTime::microsecond(CppGCManaged_PlainDateTime_Ptr::op_arrow(
            rust_object,
        ))),
        nanosecond: optional_u16::new_u16_0(PlainDateTime::nanosecond(CppGCManaged_PlainDateTime_Ptr::op_arrow(
            rust_object,
        ))),
    }
}

pub unsafe fn temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_fc14e(
    rust_object: *mut CppGCManaged_PlainTime_Ptr,
) -> temporal_rs_PartialTime {
    temporal_rs_PartialTime {
        hour: optional_u8::new_u8_0(PlainTime::hour(CppGCManaged_PlainTime_Ptr::op_arrow(rust_object))),
        minute: optional_u8::new_u8_0(PlainTime::minute(CppGCManaged_PlainTime_Ptr::op_arrow(rust_object))),
        second: optional_u8::new_u8_0(PlainTime::second(CppGCManaged_PlainTime_Ptr::op_arrow(rust_object))),
        millisecond: optional_u16::new_u16_0(PlainTime::millisecond(CppGCManaged_PlainTime_Ptr::op_arrow(rust_object))),
        microsecond: optional_u16::new_u16_0(PlainTime::microsecond(CppGCManaged_PlainTime_Ptr::op_arrow(rust_object))),
        nanosecond: optional_u16::new_u16_0(PlainTime::nanosecond(CppGCManaged_PlainTime_Ptr::op_arrow(rust_object))),
    }
}

pub unsafe fn temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_d3ec0(
    rust_object: *mut CppGCManaged_ZonedDateTime_Ptr,
) -> temporal_rs_PartialTime {
    temporal_rs_PartialTime {
        hour: optional_u8::new_u8_0(ZonedDateTime::hour(CppGCManaged_ZonedDateTime_Ptr::op_arrow(rust_object))),
        minute: optional_u8::new_u8_0(ZonedDateTime::minute(CppGCManaged_ZonedDateTime_Ptr::op_arrow(rust_object))),
        second: optional_u8::new_u8_0(ZonedDateTime::second(CppGCManaged_ZonedDateTime_Ptr::op_arrow(rust_object))),
        millisecond: optional_u16::new_u16_0(ZonedDateTime::millisecond(CppGCManaged_ZonedDateTime_Ptr::op_arrow(
            rust_object,
        ))),
        microsecond: optional_u16::new_u16_0(ZonedDateTime::microsecond(CppGCManaged_ZonedDateTime_Ptr::op_arrow(
            rust_object,
        ))),
        nanosecond: optional_u16::new_u16_0(ZonedDateTime::nanosecond(CppGCManaged_ZonedDateTime_Ptr::op_arrow(
            rust_object,
        ))),
    }
}

// These can eventually be replaced with methods upstream
pub unsafe fn GetPartialTime(plain_time: DirectHandle_JSTemporalPlainTime) -> temporal_rs_PartialTime {
    let mut rust_object = JSTemporalPlainTime::wrapped_rust(plain_time.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_fc14e(&raw mut rust_object)
}

pub unsafe fn GetPartialTime_DirectHandle_JSTemporalPlainDateTime(
    date_time: DirectHandle_JSTemporalPlainDateTime,
) -> temporal_rs_PartialTime {
    let mut rust_object = JSTemporalPlainDateTime::wrapped_rust(date_time.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_c8fd7(&raw mut rust_object)
}

pub unsafe fn GetPartialTime_DirectHandle_JSTemporalZonedDateTime(
    zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
) -> temporal_rs_PartialTime {
    let mut rust_object = JSTemporalZonedDateTime::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_d3ec0(&raw mut rust_object)
}

pub unsafe fn temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_e99a9(
    rust_object: *mut CppGCManaged_PlainDate_Ptr,
) -> temporal_rs_PartialDate {
    temporal_rs_PartialDate {
        year: optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(PlainDate::year(CppGCManaged_PlainDate_Ptr::op_arrow(
            rust_object,
        ))),
        month: optional_u8::new_u8_0(PlainDate::month(CppGCManaged_PlainDate_Ptr::op_arrow(rust_object))),
        month_code: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        day: optional_u8::new_u8_0(PlainDate::day(CppGCManaged_PlainDate_Ptr::op_arrow(rust_object))),
        era: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        era_year: optional_i32::__Cr_new_nullopt_t_c84d6(nullopt),
        calendar: Calendar::kind(PlainDate::calendar(CppGCManaged_PlainDate_Ptr::op_arrow(rust_object))),
    }
}

pub unsafe fn temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_59eb2(
    rust_object: *mut CppGCManaged_PlainDateTime_Ptr,
) -> temporal_rs_PartialDate {
    temporal_rs_PartialDate {
        year: optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(PlainDateTime::year(
            CppGCManaged_PlainDateTime_Ptr::op_arrow(rust_object),
        )),
        month: optional_u8::new_u8_0(PlainDateTime::month(CppGCManaged_PlainDateTime_Ptr::op_arrow(rust_object))),
        month_code: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        day: optional_u8::new_u8_0(PlainDateTime::day(CppGCManaged_PlainDateTime_Ptr::op_arrow(rust_object))),
        era: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        era_year: optional_i32::__Cr_new_nullopt_t_c84d6(nullopt),
        calendar: Calendar::kind(PlainDateTime::calendar(CppGCManaged_PlainDateTime_Ptr::op_arrow(rust_object))),
    }
}

pub unsafe fn temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_a45db(
    rust_object: *mut CppGCManaged_ZonedDateTime_Ptr,
) -> temporal_rs_PartialDate {
    temporal_rs_PartialDate {
        year: optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(ZonedDateTime::year(
            CppGCManaged_ZonedDateTime_Ptr::op_arrow(rust_object),
        )),
        month: optional_u8::new_u8_0(ZonedDateTime::month(CppGCManaged_ZonedDateTime_Ptr::op_arrow(rust_object))),
        month_code: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        day: optional_u8::new_u8_0(ZonedDateTime::day(CppGCManaged_ZonedDateTime_Ptr::op_arrow(rust_object))),
        era: string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        era_year: optional_i32::__Cr_new_nullopt_t_c84d6(nullopt),
        calendar: Calendar::kind(ZonedDateTime::calendar(CppGCManaged_ZonedDateTime_Ptr::op_arrow(rust_object))),
    }
}

pub unsafe fn GetPartialDate(plain_date: DirectHandle_JSTemporalPlainDate) -> temporal_rs_PartialDate {
    let mut rust_object = JSTemporalPlainDate::wrapped_rust(plain_date.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_e99a9(&raw mut rust_object)
}

pub unsafe fn GetPartialDate_DirectHandle_JSTemporalPlainDateTime(
    date_time: DirectHandle_JSTemporalPlainDateTime,
) -> temporal_rs_PartialDate {
    let mut rust_object = JSTemporalPlainDateTime::wrapped_rust(date_time.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_59eb2(&raw mut rust_object)
}

pub unsafe fn GetPartialDate_DirectHandle_JSTemporalZonedDateTime(
    zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
) -> temporal_rs_PartialDate {
    let mut rust_object = JSTemporalZonedDateTime::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_a45db(&raw mut rust_object)
}

pub unsafe fn GetPartialDateTime(plain_date: DirectHandle_JSTemporalPlainDate) -> temporal_rs_PartialDateTime {
    let mut rust_object = JSTemporalPlainDate::wrapped_rust(plain_date.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_rs_PartialDateTime {
        date: temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_e99a9(&raw mut rust_object),
        time: *kNullPartialTime.p(),
    }
}

pub unsafe fn GetPartialDateTime_DirectHandle_JSTemporalPlainDateTime(
    date_time: DirectHandle_JSTemporalPlainDateTime,
) -> temporal_rs_PartialDateTime {
    let mut rust_object = JSTemporalPlainDateTime::wrapped_rust(date_time.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_rs_PartialDateTime {
        date: temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_59eb2(&raw mut rust_object),
        time: temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_c8fd7(&raw mut rust_object),
    }
}

pub unsafe fn GetPartialDateTime_DirectHandle_JSTemporalZonedDateTime(
    zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
) -> temporal_rs_PartialDateTime {
    let mut rust_object = JSTemporalZonedDateTime::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_rs_PartialDateTime {
        date: temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_a45db(&raw mut rust_object),
        time: temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_d3ec0(&raw mut rust_object),
    }
}

// Helper for ToTemporalPartialDurationRecord
// Maybe<std::optional> since the Maybe handles errors and the optional handles
// missing fields
pub unsafe fn GetSingleDurationField(
    isolate: *mut Isolate,
    duration_like: DirectHandle_JSReceiver,
    field_name: DirectHandle_String_,
) -> Maybe_optional_f64 {
    let mut val = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        duration_like,
        DirectHandle_Name::new_String__DirectHandle_String_(field_name),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut val)
    {
        return Maybe_optional_f64::new(kNullMaybe);
    }
    // c. If val is not undefined, then
    if IsUndefined(val.op_deref()) {
        Just_optional_f64(optional_f64::new_nullopt_t(nullopt))
    } else {
        let mut field = 0.0f64;
        if !Maybe_f64::To(&ToIntegerIfIntegral(isolate, val), &raw mut field) {
            return Maybe_optional_f64::new(kNullMaybe);
        }
        Just_optional_f64(optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(field))
    }
}

// GetSingleDurationField, but also casts into an integer, erroring if out of
// range.
//
// Can be removed once https://github.com/boa-dev/temporal/issues/189 has been
// fixed.
pub unsafe fn GetSingleDurationFieldInteger(
    isolate: *mut Isolate,
    duration_like: DirectHandle_JSReceiver,
    field_name: DirectHandle_String_,
) -> Maybe_optional_isize {
    let mut ret_opt = optional_f64::new();
    if !Maybe_optional_f64::To(&GetSingleDurationField(isolate, duration_like, field_name), &raw mut ret_opt) {
        return Maybe_optional_isize::new(kNullMaybe);
    }
    if ret_opt.base.base.base.base.base.has_value() {
        let ret_ = *optional_f64::__Cr_value_e1b60(&raw mut ret_opt);
        if !IsValueInRangeForNumericType_isize_f64(ret_) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_29(
                            Isolate::factory(isolate),
                            c"Duration field out of range.".as_ptr() as *const [i8; 29],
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
            return Maybe_optional_isize::new(kNullMaybe);
        }
        Just_optional_isize(optional_isize::new_isize_0(rt::f64_to_isize(ret_)))
    } else {
        Just_optional_isize(optional_isize::new_nullopt_t(nullopt))
    }
}

pub unsafe fn ToOffsetString_plain(p0: *mut Maybe_string, p1: *mut Isolate, p2: usize) {
    ToOffsetString(p0, p1, rt::same_bytes(p2))
}

// https://tc39.es/proposal-temporal/#sec-temporal-tooffsetstring
pub unsafe fn ToOffsetString(ret: *mut Maybe_string, isolate: *mut Isolate, argument: DirectHandle_Object) {
    // 1. Let offset be ?ToPrimitive(argument, string).
    let mut offset_prim = DirectHandle_Object::new();
    if IsJSReceiver(argument.op_deref()) {
        if !JSReceiver::ToPrimitive_DirectHandle(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(argument, SourceLocation::CurrentIfDebug()),
            to_primitive_hint::kString,
        )
        .To_Object(&raw mut offset_prim)
        {
            Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
            return;
        }
    } else {
        offset_prim = argument;
    }
    // 2. If offset is not a String, throw a TypeError exception.
    if !IsString(offset_prim.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_23(
                        Isolate::factory(isolate),
                        c"Offset must be string.".as_ptr() as *const [i8; 23],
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
        Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
        return;
    }
    // 3. Perform ?ParseDateTimeUTCOffset(offset).
    let offset_str = Cast_String__Object_DirectHandle(offset_prim, SourceLocation::CurrentIfDebug());
    let mut offset = rt::room!(string);
    String_::ToStdString(&raw mut offset, offset_str.op_arrow().op_arrow().op_arrow());
    let _offset = rt::guard(&raw mut offset);
    if Maybe_TimeZone::IsEmpty(&ExtractRustResult_TimeZone(
        isolate,
        &mut temporal_rs_TimeZone::try_from_offset_str(string::to_string_view(&raw const offset)),
    )) {
        Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
        return;
    }
    Just_string_148(ret, &raw mut offset);
}

pub unsafe fn ToTemporalTimeZoneIdentifier(isolate: *mut Isolate, tz_like: DirectHandle_Object) -> Maybe_TimeZone {
    // 1. If temporalTimeZoneLike is an Object, then
    // a. If temporalTimeZoneLike has an [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    if IsJSTemporalZonedDateTime(tz_like.op_deref()) {
        // i. Return temporalTimeZoneLike.[[TimeZone]].
        return Just_TimeZone(&mut ZonedDateTime::timezone(CppGCManaged_ZonedDateTime_Ptr::op_arrow(
            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                Cast_7768(tz_like, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            ))
            .0,
        )));
    }
    // 2. If temporalTimeZoneLike is not a String, throw a TypeError exception.
    if !IsString(tz_like.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_50(
                        Isolate::factory(isolate),
                        c"Time zone must be string or ZonedDateTime object.".as_ptr() as *const [i8; 50],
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
        return Maybe_TimeZone::new_NullMaybeType(kNullMaybe);
    }
    let str_ = Cast_String__Object_DirectHandle(tz_like, SourceLocation::CurrentIfDebug());
    let mut std_str = rt::room!(string);
    String_::ToStdString(&raw mut std_str, str_.op_arrow().op_arrow().op_arrow());
    let _std_str = rt::guard(&raw mut std_str);
    ExtractRustResult_TimeZone(
        isolate,
        &mut temporal_rs_TimeZone::try_from_str_with_provider(
            string::to_string_view(&raw const std_str),
            TimeZoneProvider(),
        ),
    )
}

pub unsafe fn ToTemporalTimeZoneIdentifier_plain(p0: *mut Isolate, p1: usize) -> Maybe_TimeZone {
    ToTemporalTimeZoneIdentifier(p0, rt::same_bytes(p1))
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporalpartialdurationrecord
pub unsafe fn ToTemporalPartialDurationRecord(
    isolate: *mut Isolate,
    duration_like_obj: DirectHandle_Object,
) -> Maybe_PartialDuration {
    let factory = Isolate::factory(isolate);
    // 1. If temporalDurationLike is not an Object, then
    if !IsJSReceiver(duration_like_obj.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_25(
                        Isolate::factory(isolate),
                        c"Must provide a duration.".as_ptr() as *const [i8; 25],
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
        return {
            rt::large!(v_1, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_1, kNullMaybe);
            *v_1
        };
    }
    let duration_like = Cast_JSReceiver_Object_DirectHandle(duration_like_obj, SourceLocation::CurrentIfDebug());
    // 2. Let result be a new partial Duration Record with each field set to
    // undefined.
    let mut result = temporal_rs_PartialDuration {
        years: optional_isize::new_nullopt_t(nullopt),
        months: optional_isize::new_nullopt_t(nullopt),
        weeks: optional_isize::new_nullopt_t(nullopt),
        days: optional_isize::new_nullopt_t(nullopt),
        hours: optional_isize::new_nullopt_t(nullopt),
        minutes: optional_isize::new_nullopt_t(nullopt),
        seconds: optional_isize::new_nullopt_t(nullopt),
        milliseconds: optional_isize::new_nullopt_t(nullopt),
        microseconds: optional_f64::new_nullopt_t(nullopt),
        nanoseconds: optional_f64::new_nullopt_t(nullopt),
    };
    if !Maybe_optional_isize::To(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::days_string(
                factory as *mut FactoryBase_Factory,
            )),
        ),
        &raw mut result.days,
    ) {
        return {
            rt::large!(v_2, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_2, kNullMaybe);
            *v_2
        };
    }
    if !Maybe_optional_isize::To(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::hours_string(
                factory as *mut FactoryBase_Factory,
            )),
        ),
        &raw mut result.hours,
    ) {
        return {
            rt::large!(v_3, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_3, kNullMaybe);
            *v_3
        };
    }
    if !Maybe_optional_f64::To(
        &GetSingleDurationField(
            isolate,
            duration_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::microseconds_string(
                factory as *mut FactoryBase_Factory,
            )),
        ),
        &raw mut result.microseconds,
    ) {
        return {
            rt::large!(v_4, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_4, kNullMaybe);
            *v_4
        };
    }
    if !Maybe_optional_isize::To(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::milliseconds_string(
                factory as *mut FactoryBase_Factory,
            )),
        ),
        &raw mut result.milliseconds,
    ) {
        return {
            rt::large!(v_5, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_5, kNullMaybe);
            *v_5
        };
    }
    if !Maybe_optional_isize::To(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::minutes_string(
                factory as *mut FactoryBase_Factory,
            )),
        ),
        &raw mut result.minutes,
    ) {
        return {
            rt::large!(v_6, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_6, kNullMaybe);
            *v_6
        };
    }
    if !Maybe_optional_isize::To(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::months_string(
                factory as *mut FactoryBase_Factory,
            )),
        ),
        &raw mut result.months,
    ) {
        return {
            rt::large!(v_7, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_7, kNullMaybe);
            *v_7
        };
    }
    if !Maybe_optional_f64::To(
        &GetSingleDurationField(
            isolate,
            duration_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::nanoseconds_string(
                factory as *mut FactoryBase_Factory,
            )),
        ),
        &raw mut result.nanoseconds,
    ) {
        return {
            rt::large!(v_8, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_8, kNullMaybe);
            *v_8
        };
    }
    if !Maybe_optional_isize::To(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::seconds_string(
                factory as *mut FactoryBase_Factory,
            )),
        ),
        &raw mut result.seconds,
    ) {
        return {
            rt::large!(v_9, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_9, kNullMaybe);
            *v_9
        };
    }
    if !Maybe_optional_isize::To(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::weeks_string(
                factory as *mut FactoryBase_Factory,
            )),
        ),
        &raw mut result.weeks,
    ) {
        return {
            rt::large!(v_10, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_10, kNullMaybe);
            *v_10
        };
    }
    if !Maybe_optional_isize::To(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::years_string(
                factory as *mut FactoryBase_Factory,
            )),
        ),
        &raw mut result.years,
    ) {
        return {
            rt::large!(v_11, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_11, kNullMaybe);
            *v_11
        };
    }
    if !result.years.base.base.base.base.base.has_value()
        && !result.months.base.base.base.base.base.has_value()
        && !result.weeks.base.base.base.base.base.has_value()
        && !result.days.base.base.base.base.base.has_value()
        && !result.hours.base.base.base.base.base.has_value()
        && !result.minutes.base.base.base.base.base.has_value()
        && !result.seconds.base.base.base.base.base.has_value()
        && !result.milliseconds.base.base.base.base.base.has_value()
        && !result.microseconds.base.base.base.base.base.has_value()
        && !result.nanoseconds.base.base.base.base.base.has_value()
    {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_43(
                        Isolate::factory(isolate),
                        c"Did not provide any valid Duration fields.".as_ptr() as *const [i8; 43],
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
        return {
            rt::large!(v_12, Maybe_PartialDuration);
            Maybe_PartialDuration::ctor(v_12, kNullMaybe);
            *v_12
        };
    }
    Just_PartialDuration(&raw const result)
}

// Helper for ToTemporalTimeRecord
// Maybe<std::optional> since the Maybe handles errors and the optional handles
// missing fields
pub unsafe fn GetSingleTimeRecordField(
    isolate: *mut Isolate,
    time_like: DirectHandle_JSReceiver,
    field_name: DirectHandle_String_,
    any: *mut bool,
) -> Maybe_optional_f64 {
    let mut val = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        time_like,
        DirectHandle_Name::new_String__DirectHandle_String_(field_name),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut val)
    {
        return Maybe_optional_f64::new(kNullMaybe);
    }
    // If val is not undefined, then
    if !IsUndefined(val.op_deref()) {
        let mut field = 0.0f64;
        if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, val), &raw mut field) {
            return Maybe_optional_f64::new(kNullMaybe);
        }
        // b. Set any to true.
        *any = true;
        Just_optional_f64(optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(field))
    } else {
        Just_optional_f64(optional_f64::new_nullopt_t(nullopt))
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-ispartialtemporalobject
pub unsafe fn IsPartialTemporalObject(isolate: *mut Isolate, value: DirectHandle_Object) -> Maybe_bool {
    // 1. If value is not an Object, return false.
    if !IsHeapObject(value.op_deref()) {
        return Just_bool_148(false);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(Cast_HeapObject_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow())
            .op_arrow(),
    );
    if !IsJSReceiver_InstanceType(instance_type) {
        return Just_bool_148(false);
    }
    let value_recvr = Cast_JSReceiver_Object_DirectHandle(value, SourceLocation::CurrentIfDebug());
    // 2. If value has an [[InitializedTemporalDate]],
    // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
    // [[InitializedTemporalTime]], [[InitializedTemporalYearMonth]], or
    // [[InitializedTemporalZonedDateTime]] internal slot, return false.
    if IsJSTemporalPlainDate_InstanceType(instance_type)
        || IsJSTemporalPlainDateTime_InstanceType(instance_type)
        || IsJSTemporalPlainMonthDay_InstanceType(instance_type)
        || IsJSTemporalPlainTime_InstanceType(instance_type)
        || IsJSTemporalPlainYearMonth_InstanceType(instance_type)
        || IsJSTemporalZonedDateTime_InstanceType(instance_type)
    {
        return Just_bool_148(false);
    }
    // 3. Let calendarProperty be ? Get(value, "calendar").
    let mut cal = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        value_recvr,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::calendar_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut cal)
    {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    // 4. If calendarProperty is not undefined, return false.
    if !IsUndefined(cal.op_deref()) {
        return Just_bool_148(false);
    }
    // 5. Let timeZoneProperty be ? Get(value, "timeZone").
    let mut tz = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        value_recvr,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::timeZone_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut tz)
    {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    // 6. If timeZoneProperty is not undefined, return false.
    if !IsUndefined(tz.op_deref()) {
        return Just_bool_148(false);
    }
    // 7. return true
    Just_bool_148(true)
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporaltimerecord
pub unsafe fn ToTemporalTimeRecord(
    isolate: *mut Isolate,
    time_like: DirectHandle_JSReceiver,
    method_name: *const i8,
    completeness: Completeness,
) -> Maybe_TimeRecord {
    let factory = Isolate::factory(isolate);
    // 2. If completeness is complete, then
    // a. Let result be a new TemporalTimeLike Record with each field set to 0.
    // 3. Else,
    // a. Let result be a new TemporalTimeLike Record with each field set to
    // unset.
    let mut result: TimeRecord = if completeness as i32 == kPartial as i32 {
        TimeRecord {
            hour: optional_f64::new_nullopt_t(nullopt),
            minute: optional_f64::new_nullopt_t(nullopt),
            second: optional_f64::new_nullopt_t(nullopt),
            millisecond: optional_f64::new_nullopt_t(nullopt),
            microsecond: optional_f64::new_nullopt_t(nullopt),
            nanosecond: optional_f64::new_nullopt_t(nullopt),
        }
    } else {
        TimeRecord {
            hour: optional_f64::new_i32_0(0),
            minute: optional_f64::new_i32_0(0),
            second: optional_f64::new_i32_0(0),
            millisecond: optional_f64::new_i32_0(0),
            microsecond: optional_f64::new_i32_0(0),
            nanosecond: optional_f64::new_i32_0(0),
        }
    };
    let mut any: bool = false;
    if !Maybe_optional_f64::To(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::hour_string(
                factory as *mut FactoryBase_Factory,
            )),
            &raw mut any,
        ),
        &raw mut result.hour,
    ) {
        return Maybe_TimeRecord::new(kNullMaybe);
    }
    if !Maybe_optional_f64::To(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::microsecond_string(
                factory as *mut FactoryBase_Factory,
            )),
            &raw mut any,
        ),
        &raw mut result.microsecond,
    ) {
        return Maybe_TimeRecord::new(kNullMaybe);
    }
    if !Maybe_optional_f64::To(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::millisecond_string(
                factory as *mut FactoryBase_Factory,
            )),
            &raw mut any,
        ),
        &raw mut result.millisecond,
    ) {
        return Maybe_TimeRecord::new(kNullMaybe);
    }
    if !Maybe_optional_f64::To(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::minute_string(
                factory as *mut FactoryBase_Factory,
            )),
            &raw mut any,
        ),
        &raw mut result.minute,
    ) {
        return Maybe_TimeRecord::new(kNullMaybe);
    }
    if !Maybe_optional_f64::To(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::nanosecond_string(
                factory as *mut FactoryBase_Factory,
            )),
            &raw mut any,
        ),
        &raw mut result.nanosecond,
    ) {
        return Maybe_TimeRecord::new(kNullMaybe);
    }
    if !Maybe_optional_f64::To(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::second_string(
                factory as *mut FactoryBase_Factory,
            )),
            &raw mut any,
        ),
        &raw mut result.second,
    ) {
        return Maybe_TimeRecord::new(kNullMaybe);
    }
    if !any {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_38(
                        Isolate::factory(isolate),
                        c"Must specify at least one time field.".as_ptr() as *const [i8; 38],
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
        return Maybe_TimeRecord::new(kNullMaybe);
    }
    Just_TimeRecord(&raw const result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateRecord {
    pub year: optional_f64,
    pub month: optional_f64,
    pub month_code: optional_string,
    pub day: optional_f64,
    pub era: optional_string,
    pub era_year: optional_f64,
    pub calendar: temporal_rs_AnyCalendarKind,
}

impl DateRecord {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).year = optional_f64::new();
        (*this).month = optional_f64::new();
        (*this).month_code = optional_string::__Cr_new_8fc27();
        (*this).day = optional_f64::new();
        (*this).era = optional_string::__Cr_new_8fc27();
        (*this).era_year = optional_f64::new();
        (*this).calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
    }

    #[inline]
    pub unsafe fn ctor_DateRecord_ref(this: *mut Self, p1: *mut Self) {
        (*this).year = (*p1).year;
        (*this).month = (*p1).month;
        optional_string::__Cr_ctor_optional_string_ref_861b4(&raw mut (*this).month_code, &raw mut (*p1).month_code);
        (*this).day = (*p1).day;
        optional_string::__Cr_ctor_optional_string_ref_861b4(&raw mut (*this).era, &raw mut (*p1).era);
        (*this).era_year = (*p1).era_year;
        (*this).calendar = (*p1).calendar;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).year = (*p1).year;
        (*this).month = (*p1).month;
        optional_string::__Cr_op_assign_optional_string_ref_da719(
            &raw mut (*this).month_code,
            &raw mut (*p1).month_code,
        );
        (*this).day = (*p1).day;
        optional_string::__Cr_op_assign_optional_string_ref_da719(&raw mut (*this).era, &raw mut (*p1).era);
        (*this).era_year = (*p1).era_year;
        (*this).calendar = (*p1).calendar;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_string::dtor(&raw mut (*this).era);
        optional_string::dtor(&raw mut (*this).month_code);
    }

    // https://tc39.es/proposal-temporal/#sec-temporal-regulatetime
    //
    // N.B. The spec implicitly assumes all fields are set; however
    // we plan to call this in contexts where they are not (e.g. during
    // .with(). Fortunately, )
    pub unsafe fn Regulate(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe_PartialDate {
        let mut partial = *kNullPartialDate.p();
        if __optional_storage_base_string::__Cr_has_value_const_df46b(
            &raw const (*this).month_code.base.base.base.base.base,
        ) {
            partial.month_code = string::to_string_view(optional_string::__Cr_value_60a4f(&raw mut (*this).month_code));
        }
        if __optional_storage_base_string::__Cr_has_value_const_df46b(&raw const (*this).era.base.base.base.base.base) {
            partial.era = string::to_string_view(optional_string::__Cr_value_60a4f(&raw mut (*this).era));
        }
        partial.calendar = (*this).calendar;
        // 1. If overflow is constrain, then
        if overflow.to_Value() as i32 == temporal_rs_ArithmeticOverflow::Constrain as i32 {
            if (*this).year.base.base.base.base.base.has_value() {
                partial.year = optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(ClampIntegralDoubleToRange_i32(
                    *optional_f64::__Cr_value_e1b60(&raw mut (*this).year),
                ));
            }
            if (*this).month.base.base.base.base.base.has_value() {
                optional_u8::op_assign_i8_0(
                    &raw mut partial.month,
                    ClampIntegralDoubleToRange_i8(*optional_f64::__Cr_value_e1b60(&raw mut (*this).month)),
                );
            }
            if (*this).day.base.base.base.base.base.has_value() {
                optional_u8::op_assign_i8_0(
                    &raw mut partial.day,
                    ClampIntegralDoubleToRange_i8(*optional_f64::__Cr_value_e1b60(&raw mut (*this).day)),
                );
            }
            if (*this).era_year.base.base.base.base.base.has_value() {
                partial.era_year = optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(ClampIntegralDoubleToRange_i32(
                    *optional_f64::__Cr_value_e1b60(&raw mut (*this).era_year),
                ));
            }
        } else {
            if (*this).year.base.base.base.base.base.has_value() {
                let mut result: i32 = 0;
                if !Maybe_i32::To(
                    &CheckDoubleInRange_i32(isolate, *optional_f64::__Cr_value_e1b60(&raw mut (*this).year)),
                    &raw mut result,
                ) {
                    return Maybe_PartialDate::new(kNullMaybe);
                }
                partial.year = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(result);
            }
            if (*this).month.base.base.base.base.base.has_value() {
                let mut result: u8 = 0;
                if !Maybe_u8::To(
                    &CheckDoubleInRange_u8(isolate, *optional_f64::__Cr_value_e1b60(&raw mut (*this).month)),
                    &raw mut result,
                ) {
                    return Maybe_PartialDate::new(kNullMaybe);
                }
                partial.month = optional_u8::__Cr_new_u8_ref_0_u8_ref_389_f5e4b(result);
            }
            if (*this).day.base.base.base.base.base.has_value() {
                let mut result: u8 = 0;
                if !Maybe_u8::To(
                    &CheckDoubleInRange_u8(isolate, *optional_f64::__Cr_value_e1b60(&raw mut (*this).day)),
                    &raw mut result,
                ) {
                    return Maybe_PartialDate::new(kNullMaybe);
                }
                partial.day = optional_u8::__Cr_new_u8_ref_0_u8_ref_389_f5e4b(result);
            }
            if (*this).era_year.base.base.base.base.base.has_value() {
                let mut result: i32 = 0;
                if !Maybe_i32::To(
                    &CheckDoubleInRange_i32(isolate, *optional_f64::__Cr_value_e1b60(&raw mut (*this).era_year)),
                    &raw mut result,
                ) {
                    return Maybe_PartialDate::new(kNullMaybe);
                }
                partial.era_year = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(result);
            }
        }
        Just_PartialDate(&raw const partial)
    }
}

// Returned by PrepareCalendarFields
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombinedRecord {
    pub date: DateRecord,
    pub time: TimeRecord,
    pub offset: optional_string,
    pub time_zone: optional_TimeZone,
}

impl rt::Destroy for CombinedRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut CombinedRecord) { CombinedRecord::dtor(this) }
}

impl CombinedRecord {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DateRecord::ctor(&raw mut (*this).date);
        (*this).time = TimeRecord::new();
        (*this).offset = optional_string::__Cr_new_8fc27();
        (*this).time_zone = optional_TimeZone::new();
    }

    #[inline]
    pub unsafe fn ctor_CombinedRecord_ref(this: *mut Self, p1: *mut Self) {
        DateRecord::ctor_DateRecord_ref(&raw mut (*this).date, &raw mut (*p1).date);
        (*this).time = (*p1).time;
        optional_string::__Cr_ctor_optional_string_ref_861b4(&raw mut (*this).offset, &raw mut (*p1).offset);
        (*this).time_zone = (*p1).time_zone;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        DateRecord::op_assign(&raw mut (*this).date, &raw mut (*p1).date);
        (*this).time = (*p1).time;
        optional_string::__Cr_op_assign_optional_string_ref_da719(&raw mut (*this).offset, &raw mut (*p1).offset);
        (*this).time_zone = (*p1).time_zone;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_string::dtor(&raw mut (*this).offset);
        DateRecord::dtor(&raw mut (*this).date);
    }

    pub unsafe fn Regulate_PartialDate(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe_PartialDate {
        DateRecord::Regulate(&raw mut (*this).date, isolate, overflow)
    }

    pub unsafe fn Regulate_PartialTime(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe_PartialTime {
        TimeRecord::Regulate(&raw mut (*this).time, isolate, overflow)
    }

    pub unsafe fn Regulate_PartialDateTime(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe_PartialDateTime {
        let mut regulated_date = *kNullPartialDate.p();
        if !Maybe_PartialDate::To(
            &DateRecord::Regulate(&raw mut (*this).date, isolate, overflow),
            &raw mut regulated_date,
        ) {
            return Maybe_PartialDateTime::new(kNullMaybe);
        }
        let mut regulated_time = *kNullPartialTime.p();
        if !Maybe_PartialTime::To(
            &TimeRecord::Regulate(&raw mut (*this).time, isolate, overflow),
            &raw mut regulated_time,
        ) {
            return Maybe_PartialDateTime::new(kNullMaybe);
        }
        Just_PartialDateTime(&mut temporal_rs_PartialDateTime { date: regulated_date, time: regulated_time })
    }

    pub unsafe fn Regulate_PartialZonedDateTime(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe_PartialZonedDateTime {
        let mut regulated_date = *kNullPartialDate.p();
        if !Maybe_PartialDate::To(
            &DateRecord::Regulate(&raw mut (*this).date, isolate, overflow),
            &raw mut regulated_date,
        ) {
            return {
                rt::large!(v_1, Maybe_PartialZonedDateTime);
                Maybe_PartialZonedDateTime::ctor(v_1, kNullMaybe);
                *v_1
            };
        }
        let mut regulated_time = *kNullPartialTime.p();
        if !Maybe_PartialTime::To(
            &TimeRecord::Regulate(&raw mut (*this).time, isolate, overflow),
            &raw mut regulated_time,
        ) {
            return {
                rt::large!(v_2, Maybe_PartialZonedDateTime);
                Maybe_PartialZonedDateTime::ctor(v_2, kNullMaybe);
                *v_2
            };
        }
        let mut record = temporal_rs_PartialZonedDateTime {
            date: regulated_date,
            time: regulated_time,
            offset: optional_string_view::new_nullopt_t(nullopt),
            timezone: optional_TimeZone::new_nullopt_t(nullopt),
        };
        if __optional_storage_base_TimeZone::has_value(&raw const (*this).time_zone.base.base.base.base.base) {
            optional_TimeZone::op_assign_TimeZone_ref_0(
                &raw mut record.timezone,
                optional_TimeZone::__Cr_value_16fcb(&raw mut (*this).time_zone),
            );
        }
        if __optional_storage_base_string::__Cr_has_value_const_df46b(
            &raw const (*this).offset.base.base.base.base.base,
        ) {
            optional_string_view::__Cr_op_assign_string_ref_0_string_ref_444_5effc(
                &raw mut record.offset,
                optional_string::__Cr_value_60a4f(&raw mut (*this).offset),
            );
        }
        Just_PartialZonedDateTime(&raw const record)
    }
}

pub type CalendarFieldsFlag = u8;
pub mod calendar_fields_flag {
    pub const kDay: u8 = 1 << 0;
    pub const kMonthFields: u8 = 1 << 1;
    pub const kYearFields: u8 = 1 << 2;
    pub const kTimeFields: u8 = 1 << 3;
    pub const kOffset: u8 = 1 << 4;
    pub const kTimeZone: u8 = 1 << 5;
}

#[inline]
pub unsafe fn op_or(lhs: CalendarFieldsFlag, rhs: CalendarFieldsFlag) -> CalendarFieldsFlags {
    op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(CalendarFieldsFlags::new_CalendarFieldsFlag(lhs), rhs)
}

pub const kAllDateFlags: CalendarFieldsFlags = CalendarFieldsFlags { mask_: 7 };

pub type RequiredFields = i32;
pub mod required_fields {
    pub const kNone: i32 = 0;
    pub const kPartial: i32 = 1;
    pub const kTimeZone: i32 = 2;
}

// A single run of the PrepareCalendarFields iteration (Step 9, substeps a-c,
// NOT d) Returns whether or not the field was found. Does not handle the case
// when the field is not found.
pub unsafe fn GetSingleCalendarField_f64(
    isolate: *mut Isolate,
    fields: DirectHandle_JSReceiver,
    field_name: DirectHandle_String_,
    any: *mut bool,
    output: *mut f64,
    conversion_func: Option<unsafe fn(*mut Isolate, usize) -> Maybe_f64>,
) -> Maybe_bool {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        fields,
        DirectHandle_Name::new_String__DirectHandle_String_(field_name),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    // c. If value is not undefined, then
    if !IsUndefined(value.op_deref()) {
        // i. Set any to true.
        *any = true;
        if !Maybe_f64::MoveTo(&mut rt::known(conversion_func)(isolate, rt::same_bytes(value)), output) {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        return Just_bool_148(true);
    }
    Just_bool_148(false)
}

pub unsafe fn GetSingleCalendarField_string(
    isolate: *mut Isolate,
    fields: DirectHandle_JSReceiver,
    field_name: DirectHandle_String_,
    any: *mut bool,
    output: *mut string,
    conversion_func: Option<unsafe fn(*mut Maybe_string, *mut Isolate, usize)>,
) -> Maybe_bool {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        fields,
        DirectHandle_Name::new_String__DirectHandle_String_(field_name),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    // c. If value is not undefined, then
    if !IsUndefined(value.op_deref()) {
        // i. Set any to true.
        *any = true;
        if {
            rt::temp!(t_1, Maybe_string);
            rt::known(conversion_func)(t_1.p(), isolate, rt::same_bytes(value));
            !Maybe_string::MoveTo(t_1.live(), output)
        } {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        return Just_bool_148(true);
    }
    Just_bool_148(false)
}

pub unsafe fn GetSingleCalendarField_TimeZone(
    isolate: *mut Isolate,
    fields: DirectHandle_JSReceiver,
    field_name: DirectHandle_String_,
    any: *mut bool,
    output: *mut temporal_rs_TimeZone,
    conversion_func: Option<unsafe fn(*mut Isolate, usize) -> Maybe_TimeZone>,
) -> Maybe_bool {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        fields,
        DirectHandle_Name::new_String__DirectHandle_String_(field_name),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    // c. If value is not undefined, then
    if !IsUndefined(value.op_deref()) {
        // i. Set any to true.
        *any = true;
        if !Maybe_TimeZone::MoveTo(&mut rt::known(conversion_func)(isolate, rt::same_bytes(value)), output) {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        return Just_bool_148(true);
    }
    Just_bool_148(false)
}

// Same as above but for DirectHandles
pub unsafe fn GetSingleCalendarField_String_(
    isolate: *mut Isolate,
    fields: DirectHandle_JSReceiver,
    field_name: DirectHandle_String_,
    any: *mut bool,
    output: *mut DirectHandle_String_,
    conversion_func: Option<unsafe fn(*mut Isolate, usize) -> MaybeDirectHandle_String_>,
) -> Maybe_bool {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        fields,
        DirectHandle_Name::new_String__DirectHandle_String_(field_name),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    // c. If value is not undefined, then
    if !IsUndefined(value.op_deref()) {
        // i. Set any to true.
        *any = true;
        if !rt::known(conversion_func)(isolate, rt::same_bytes(value)).To_String_(output) {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        return Just_bool_148(true);
    }
    Just_bool_148(false)
}

// https://tc39.es/proposal-temporal/#sec-temporal-preparecalendarfields
pub unsafe fn PrepareCalendarFields(
    ret: *mut Maybe_CombinedRecord,
    isolate: *mut Isolate,
    kind: temporal_rs_AnyCalendarKind,
    fields: DirectHandle_JSReceiver,
    which_fields: CalendarFieldsFlags,
    required_fields: RequiredFields,
) {
    // Currently all calendars except for iso, chinese, and dangi support eras.
    // This may change, but is unlikely to.
    //
    // https://tc39.es/proposal-intl-era-monthcode/#sec-temporal-calendarsupportsera
    let calendarUsesEras: bool = kind.to_Value() as i32 != temporal_rs_AnyCalendarKind::Iso as i32
        && kind.to_Value() as i32 != temporal_rs_AnyCalendarKind::Chinese as i32
        && kind.to_Value() as i32 != temporal_rs_AnyCalendarKind::Dangi as i32;
    // 6. Let result be a Calendar Fields Record with all fields equal to unset.
    rt::large!(result, CombinedRecord);
    CombinedRecord::ctor(result);
    let _result = rt::guard(result);
    // This is not explicitly specced, but CombinedRecord contains the calendar
    // kind unlike the spec, and no caller of PrepareCalendarFields does anything
    // other than pair `fields` with `calendar` when passing to subsequent
    // algorithms.
    (*result).date.calendar = kind;
    // 7. Let any be false.
    let mut any: bool = false;
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kDay).to_u8() != 0 {
        let mut day = 0.0f64;
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::day_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                &raw mut any,
                &raw mut day,
                Some(ToPositiveIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).date.day = optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(day);
        }
    }
    if calendarUsesEras
        && op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kYearFields).to_u8()
            != 0
    {
        let mut era = DirectHandle_String_::new();
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_String_(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::era_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                &raw mut any,
                &raw mut era,
                Some(Object::ToString_Object_DirectHandle_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            {
                rt::temp!(t_1, string);
                String_::ToStdString(t_1.p(), era.op_arrow().op_arrow().op_arrow());
                optional_string::__Cr_op_assign_string_0_string_ref_444_a15a3(&raw mut (*result).date.era, t_1.live())
            };
        }
    }
    if calendarUsesEras
        && op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kYearFields).to_u8()
            != 0
    {
        let mut eraYear = 0.0f64;
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::eraYear_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                &raw mut any,
                &raw mut eraYear,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).date.era_year = optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(eraYear);
        }
    }
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kTimeFields).to_u8() != 0 {
        let mut hour = 0.0f64;
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::hour_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                &raw mut any,
                &raw mut hour,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.hour = optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(hour);
        }
    }
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kTimeFields).to_u8() != 0 {
        let mut microsecond = 0.0f64;
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::microsecond_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                &raw mut any,
                &raw mut microsecond,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.microsecond = optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(microsecond);
        }
    }
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kTimeFields).to_u8() != 0 {
        let mut millisecond = 0.0f64;
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::millisecond_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                &raw mut any,
                &raw mut millisecond,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.millisecond = optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(millisecond);
        }
    }
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kTimeFields).to_u8() != 0 {
        let mut minute = 0.0f64;
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::minute_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                &raw mut any,
                &raw mut minute,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.minute = optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(minute);
        }
    }
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kMonthFields).to_u8() != 0
    {
        let mut month = 0.0f64;
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::month_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                &raw mut any,
                &raw mut month,
                Some(ToPositiveIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).date.month = optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(month);
        }
    }
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kMonthFields).to_u8() != 0
    {
        let mut monthCode = rt::room!(string);
        string::ctor(&raw mut monthCode);
        let _monthCode = rt::guard(&raw mut monthCode);
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_string(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::monthCode_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                &raw mut any,
                &raw mut monthCode,
                Some(ToMonthCode_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            optional_string::__Cr_op_assign_string_0_string_ref_444_a15a3(
                &raw mut (*result).date.month_code,
                &raw mut monthCode,
            );
        }
    }
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kTimeFields).to_u8() != 0 {
        let mut nanosecond = 0.0f64;
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::nanosecond_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                &raw mut any,
                &raw mut nanosecond,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.nanosecond = optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(nanosecond);
        }
    }
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kOffset).to_u8() != 0 {
        let mut offset = rt::room!(string);
        string::ctor(&raw mut offset);
        let _offset = rt::guard(&raw mut offset);
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_string(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::offset_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                &raw mut any,
                &raw mut offset,
                Some(ToOffsetString_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            optional_string::__Cr_op_assign_string_0_string_ref_444_a15a3(&raw mut (*result).offset, &raw mut offset);
        }
    }
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kTimeFields).to_u8() != 0 {
        let mut second = 0.0f64;
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::second_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                &raw mut any,
                &raw mut second,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.second = optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(second);
        }
    }
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kTimeZone).to_u8() != 0 {
        let mut timeZone = rt::room!(temporal_rs_TimeZone);
        let mut found: bool = false;
        if !Maybe_bool::MoveTo(
            &mut GetSingleCalendarField_TimeZone(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::timeZone_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                &raw mut any,
                &raw mut timeZone,
                Some(ToTemporalTimeZoneIdentifier_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            optional_TimeZone::op_assign_TimeZone_0(&raw mut (*result).time_zone, &raw mut timeZone);
        }
        if !found && required_fields == required_fields::kTimeZone {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_24(
                            Isolate::factory(isolate),
                            kTimeZoneMissing.p(),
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
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
    }
    if op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(which_fields, calendar_fields_flag::kYearFields).to_u8() != 0 {
        let mut year = 0.0f64;
        let mut found: bool = false;
        if !Maybe_bool::To(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::year_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                &raw mut any,
                &raw mut year,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe_CombinedRecord::ctor(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).date.year = optional_f64::__Cr_new_f64_ref_0_f64_ref_389_b4053(year);
        }
    }
    // 10. If requiredFieldNames is partial and any is false, then
    if required_fields == required_fields::kPartial && !any {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_42(
                        Isolate::factory(isolate),
                        c"Must specify at least one calendar field.".as_ptr() as *const [i8; 42],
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
        Maybe_CombinedRecord::ctor(ret, kNullMaybe);
        return;
    }
    Just_CombinedRecord(ret, result);
}

// https://tc39.es/proposal-temporal/#sec-systemtimezoneidentifier
pub unsafe fn UTCTimeZoneInner() -> temporal_rs_TimeZone {
    let mut result = temporal_rs_TimeZone::utc_with_provider(TimeZoneProvider());
    if result_TimeZone_TemporalError::is_ok(&raw const result) {
        return *optional_TimeZone::__Cr_value_bce9f(&mut result_TimeZone_TemporalError::ok_TimeZone(&raw mut result));
    }
    // TODO(Manishearth) use https://github.com/boa-dev/temporal/pull/554 instead
    // when we can
    temporal_rs_TimeZone::zero()
}

// https://tc39.es/proposal-temporal/#sec-systemtimezoneidentifier
pub unsafe fn UTCTimeZone() -> temporal_rs_TimeZone {
    if UTCTimeZone_UTC_TZ_guard.begin() {
        *UTCTimeZone_UTC_TZ.p() = UTCTimeZoneInner();
        UTCTimeZone_UTC_TZ_guard.end();
    }
    *UTCTimeZone_UTC_TZ.p()
}

pub static UTCTimeZone_UTC_TZ: rt::Global<temporal_rs_TimeZone> = rt::Global::zeroed();

pub static UTCTimeZone_UTC_TZ_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn SystemTimeZoneIdentifier() -> temporal_rs_TimeZone {
    let mut tz_str = rt::room!(string);
    Intl::DefaultTimeZone(&raw mut tz_str);
    let _tz_str = rt::guard(&raw mut tz_str);
    let mut tz =
        result_TimeZone_TemporalError::ok_TimeZone(&mut temporal_rs_TimeZone::try_from_identifier_str_with_provider(
            string::to_string_view(&raw const tz_str),
            TimeZoneProvider(),
        ));
    if __optional_storage_base_TimeZone::has_value(&raw const tz.base.base.base.base.base) {
        return *optional_TimeZone::__Cr_value_bce9f(&raw mut tz);
    }
    UTCTimeZone()
}

// https://tc39.es/proposal-temporal/#sec-temporal-systemutcepochnanoseconds
pub unsafe fn SystemUTCEpochNanoseconds(isolate: *mut Isolate) -> temporal_rs_I128Nanoseconds {
    let context = DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate));
    if !IsUndefined(Context::temporal_get_epoch_nanoseconds_callback(
        context.op_arrow().op_arrow().op_arrow() as *const Context
    )) {
        let callback = ToCData_fn_80(
            isolate,
            Context::temporal_get_epoch_nanoseconds_callback(context.op_arrow().op_arrow().op_arrow() as *const Context),
        );
        let api_context = Utils::ToLocal_DirectHandle_NativeContext(context);
        let ns_int: isize = rt::known(callback)(rt::same_bytes(api_context));
        let mut ns = int128::new_isize(ns_int);
        return temporal_rs_I128Nanoseconds {
            high: Uint128High64(uint128::new_int128(ns)),
            low: Uint128Low64(uint128::new_int128(ns)),
        };
    }
    let this_1 = V8::GetCurrentPlatform();
    let ms: f64 = Platform::CurrentClockTimeMillisecondsHighResolution(this_1);
    let mut intPart = 0.0f64;
    let fracPart: f64 = rt::math::modf(ms, &raw mut intPart);
    let mut ns = op_mul(int128::new_isize(rt::f64_to_isize(intPart)), int128::new(1_000_000));
    int128::op_add_assign(&raw mut ns, int128::new_isize(rt::f64_to_isize(rt::math::round(fracPart * 1e06))));
    temporal_rs_I128Nanoseconds {
        high: Uint128High64(uint128::new_int128(ns)),
        low: Uint128Low64(uint128::new_int128(ns)),
    }
}

// Gets a ZonedDateTime in the ISO calendar representing system time, using
// either a passed in timezone or the system timezone.
//
// Primarily patterned off of Now.zonedDateTimeISO(), all other callers can
// convert to specific types.
//
// https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
// https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
pub unsafe fn GenericTemporalNowISO(
    isolate: *mut Isolate,
    temporal_time_zone_like: DirectHandle_Object,
) -> Maybe_unique_ptr_ZonedDateTime {
    let mut time_zone = rt::room!(temporal_rs_TimeZone);
    // 1. If temporalTimeZoneLike is undefined, then
    if IsUndefined(temporal_time_zone_like.op_deref()) {
        // a. Let timeZone be SystemTimeZoneIdentifier().
        time_zone = SystemTimeZoneIdentifier();
    } else if !Maybe_TimeZone::MoveTo(
        &mut ToTemporalTimeZoneIdentifier(isolate, temporal_time_zone_like),
        &raw mut time_zone,
    ) {
        return Maybe_unique_ptr_ZonedDateTime::new(kNullMaybe);
    }
    // 3. Let ns be SystemUTCEpochNanoseconds().
    let ns = SystemUTCEpochNanoseconds(isolate);
    // 4. Return ! CreateTemporalZonedDateTime(ns, timeZone, "iso8601").
    // TODO(manishearth) we can avoid the multiple layers of allocation here
    // once https://github.com/boa-dev/temporal/pull/359 lands.
    let mut instant = unique_ptr_Instant::new_default_delete_Instant_0();
    let _instant = rt::guard(&raw mut instant);
    if {
        rt::temp!(t_1, result_unique_ptr_Instant_TemporalError);
        rt::temp!(t_2, Maybe_unique_ptr_Instant);
        Instant::try_new(t_1.p(), ns);
        *t_2.p() = ExtractRustResult_unique_ptr_Instant(isolate, t_1.live());
        !Maybe_unique_ptr_Instant::MoveTo(t_2.live(), &raw mut instant)
    } {
        return Maybe_unique_ptr_ZonedDateTime::new(kNullMaybe);
    }
    let mut zdt = unique_ptr_ZonedDateTime::new_default_delete_ZonedDateTime_0();
    let _zdt = rt::guard(&raw mut zdt);
    if {
        rt::temp!(t_3, result_c9b7);
        rt::temp!(t_4, Maybe_unique_ptr_ZonedDateTime);
        Instant::to_zoned_date_time_iso_with_provider(t_3.p(), instant.op_arrow(), time_zone, TimeZoneProvider());
        *t_4.p() = ExtractRustResult_unique_ptr_ZonedDateTime(isolate, t_3.live());
        !Maybe_unique_ptr_ZonedDateTime::MoveTo(t_4.live(), &raw mut zdt)
    } {
        return Maybe_unique_ptr_ZonedDateTime::new(kNullMaybe);
    }
    Just_unique_ptr_ZonedDateTime(&raw mut zdt)
}

// Implementing val.toFoo() for different Temporal types Foo
// (this is distinct from the ToTemporalFoo abstract operations below)
pub unsafe fn GenericToTemporalMethod_b938(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainDate,
    method: rt::MemberFn,
) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
    rt::temp!(t_3, CppGCManaged_PlainDate_Ptr);
    rt::temp!(t_1, result_ed68);
    *t_3.p() = JSTemporalPlainDate::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let this_2 = CppGCManaged_PlainDate_Ptr::raw(t_3.live());
    method.get::<unsafe fn(*mut result_ed68, *const PlainDate), _>(this_2)(t_1.p(), method.adjust(this_2));
    ConstructRustWrappingType_JSTemporalPlainMonthDay(isolate, t_1.live())
}

pub unsafe fn GenericToTemporalMethod_b01c(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainDate,
    method: rt::MemberFn,
) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
    rt::temp!(t_3, CppGCManaged_PlainDate_Ptr);
    rt::temp!(t_1, result_6482);
    *t_3.p() = JSTemporalPlainDate::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let this_2 = CppGCManaged_PlainDate_Ptr::raw(t_3.live());
    method.get::<unsafe fn(*mut result_6482, *const PlainDate), _>(this_2)(t_1.p(), method.adjust(this_2));
    ConstructRustWrappingType_JSTemporalPlainYearMonth(isolate, t_1.live())
}

// Same as above, but for infallible conversions
pub unsafe fn GenericToTemporalMethod_c36d(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalZonedDateTime,
    method: rt::MemberFn,
) -> MaybeDirectHandle_JSTemporalInstant {
    rt::temp!(t_2, CppGCManaged_ZonedDateTime_Ptr);
    rt::temp!(t_3, unique_ptr_Instant);
    *t_2.p() = JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let this_1 = CppGCManaged_ZonedDateTime_Ptr::raw(t_2.live());
    *t_3.p() = method.get::<unsafe fn(*const ZonedDateTime) -> unique_ptr_Instant, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalInstant(isolate, t_3.live())
}

pub unsafe fn GenericToTemporalMethod_9b0b(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainDateTime,
    method: rt::MemberFn,
) -> MaybeDirectHandle_JSTemporalPlainDate {
    rt::temp!(t_2, CppGCManaged_PlainDateTime_Ptr);
    rt::temp!(t_3, unique_ptr_PlainDate);
    *t_2.p() = JSTemporalPlainDateTime::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let this_1 = CppGCManaged_PlainDateTime_Ptr::raw(t_2.live());
    *t_3.p() = method.get::<unsafe fn(*const PlainDateTime) -> unique_ptr_PlainDate, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(isolate, t_3.live())
}

pub unsafe fn GenericToTemporalMethod_091d(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalZonedDateTime,
    method: rt::MemberFn,
) -> MaybeDirectHandle_JSTemporalPlainDate {
    rt::temp!(t_2, CppGCManaged_ZonedDateTime_Ptr);
    rt::temp!(t_3, unique_ptr_PlainDate);
    *t_2.p() = JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let this_1 = CppGCManaged_ZonedDateTime_Ptr::raw(t_2.live());
    *t_3.p() = method.get::<unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainDate, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(isolate, t_3.live())
}

pub unsafe fn GenericToTemporalMethod_5d70(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalZonedDateTime,
    method: rt::MemberFn,
) -> MaybeDirectHandle_JSTemporalPlainDateTime {
    rt::temp!(t_2, CppGCManaged_ZonedDateTime_Ptr);
    rt::temp!(t_3, unique_ptr_PlainDateTime);
    *t_2.p() = JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let this_1 = CppGCManaged_ZonedDateTime_Ptr::raw(t_2.live());
    *t_3.p() =
        method.get::<unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainDateTime, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalPlainDateTime_unique_ptr_PlainDateTime_ref(isolate, t_3.live())
}

pub unsafe fn GenericToTemporalMethod_1af7(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalPlainDateTime,
    method: rt::MemberFn,
) -> MaybeDirectHandle_JSTemporalPlainTime {
    rt::temp!(t_2, CppGCManaged_PlainDateTime_Ptr);
    rt::temp!(t_3, unique_ptr_PlainTime);
    *t_2.p() = JSTemporalPlainDateTime::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let this_1 = CppGCManaged_PlainDateTime_Ptr::raw(t_2.live());
    *t_3.p() = method.get::<unsafe fn(*const PlainDateTime) -> unique_ptr_PlainTime, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalPlainTime_unique_ptr_PlainTime_ref(isolate, t_3.live())
}

pub unsafe fn GenericToTemporalMethod_bcbd(
    isolate: *mut Isolate,
    val: DirectHandle_JSTemporalZonedDateTime,
    method: rt::MemberFn,
) -> MaybeDirectHandle_JSTemporalPlainTime {
    rt::temp!(t_2, CppGCManaged_ZonedDateTime_Ptr);
    rt::temp!(t_3, unique_ptr_PlainTime);
    *t_2.p() = JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().op_arrow().op_arrow());
    let this_1 = CppGCManaged_ZonedDateTime_Ptr::raw(t_2.live());
    *t_3.p() = method.get::<unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainTime, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalPlainTime_unique_ptr_PlainTime_ref(isolate, t_3.live())
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
//
// We split this out since Temporal is lazy-initialized; so we do not wish
// to call ConstructRustWrappingType in a context where Temporal has not yet
// been initialized (e.g. DurationFormat)
pub unsafe fn ToTemporalDurationRust(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    method_name: *const i8,
) -> Maybe_unique_ptr_Duration {
    // 1. If item is an Object and item has an [[InitializedTemporalDuration]]
    // internal slot, then a. a. Return ! CreateTemporalDuration(item.[[Years]],
    // item.[[Months]], item.[[Weeks]], item.[[Days]], item.[[Hours]],
    // item.[[Minutes]], item.[[Seconds]], item.[[Milliseconds]],
    // item.[[Microseconds]], item.[[Nanoseconds]]).
    if IsJSTemporalDuration(item.op_deref()) {
        let duration = Cast_8fc5(item, SourceLocation::CurrentIfDebug());
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return Just_unique_ptr_Duration(
            &mut rt::scoped(Duration::clone(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            )))
            .0,
        );
    }
    // 2. If item is not an Object, then
    if !IsJSReceiver(item.op_deref()) {
        // a. If item is not a String, throw a TypeError exception.
        if !IsString(item.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_46(
                            Isolate::factory(isolate),
                            c"Duration argument must be Duration or string.".as_ptr() as *const [i8; 46],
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
            return Maybe_unique_ptr_Duration::new(kNullMaybe);
        }
        let str_ = Cast_String__Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
        // b. Let result be ? ParseTemporalDurationString(string).
        let mut rust_result = rt::room!(result_c981);
        {
            rt::large_temp!(t_1, __Cr_function_fn_0a004);
            rt::large_temp!(t_2, __Cr_function_fn_2711a);
            __Cr_function_fn_0a004::ctor_Lambda_void(t_1.p(), ToTemporalDurationRust_Lambda_2305 { _empty: 0 });
            HandleStringEncodings_c514(&raw mut rust_result, isolate, str_, t_1.live(), {
                __Cr_function_fn_2711a::ctor_Lambda_void(t_2.p(), ToTemporalDurationRust_Lambda_2309 { _empty: 0 });
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        return ExtractRustResult_unique_ptr_Duration(isolate, &raw mut rust_result);
    }
    rt::large!(partial, temporal_rs_PartialDuration);
    temporal_rs_PartialDuration::ctor(partial);
    if !Maybe_PartialDuration::To(&ToTemporalPartialDurationRecord(isolate, item), partial) {
        return Maybe_unique_ptr_Duration::new(kNullMaybe);
    }
    {
        rt::temp!(t_3, result_c981);
        Duration::from_partial_duration(t_3.p(), *partial);
        ExtractRustResult_unique_ptr_Duration(isolate, t_3.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDurationRust_Lambda_2305 {
    pub _empty: u8,
}

impl ToTemporalDurationRust_Lambda_2305 {
    #[inline]
    pub unsafe fn call(ret: *mut result_c981, this: *const Self, view: string_view) { Duration::from_utf8(ret, view); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDurationRust_Lambda_2309 {
    pub _empty: u8,
}

impl ToTemporalDurationRust_Lambda_2309 {
    #[inline]
    pub unsafe fn call(ret: *mut result_c981, this: *const Self, view: u16string_view) {
        Duration::from_utf16(ret, view);
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
pub unsafe fn ToTemporalDuration(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalDuration {
    let mut duration = unique_ptr_Duration::new_default_delete_Duration_0();
    let _duration = rt::guard(&raw mut duration);
    if !Maybe_unique_ptr_Duration::MoveTo(
        &mut rt::scoped(ToTemporalDurationRust(isolate, item, method_name)).0,
        &raw mut duration,
    ) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    ConstructRustWrappingType_JSTemporalDuration_unique_ptr_Duration_ref(isolate, &raw mut duration)
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
//
// Used by DurationFormat
pub unsafe fn ToTemporalDurationAsRecord(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    method_name: *const i8,
) -> Maybe_DurationRecord {
    let mut duration = unique_ptr_Duration::new_default_delete_Duration_0();
    let _duration = rt::guard(&raw mut duration);
    if !Maybe_unique_ptr_Duration::MoveTo(
        &mut rt::scoped(ToTemporalDurationRust(isolate, item, method_name)).0,
        &raw mut duration,
    ) {
        return Maybe_DurationRecord::new(kNullMaybe);
    }
    Just_DurationRecord_148(&mut DurationRecord {
        years: Duration::years(duration.op_arrow()) as f64,
        months: Duration::months(duration.op_arrow()) as f64,
        weeks: Duration::weeks(duration.op_arrow()) as f64,
        time_duration: TimeDurationRecord {
            days: Duration::days(duration.op_arrow()) as f64,
            hours: Duration::hours(duration.op_arrow()) as f64,
            minutes: Duration::minutes(duration.op_arrow()) as f64,
            seconds: Duration::seconds(duration.op_arrow()) as f64,
            milliseconds: Duration::milliseconds(duration.op_arrow()) as f64,
            microseconds: Duration::microseconds(duration.op_arrow()),
            nanoseconds: Duration::nanoseconds(duration.op_arrow()),
        },
    })
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporalinstant
pub unsafe fn ToTemporalInstant(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalInstant {
    // 1. If item is an Object, then
    // a. If item has an [[InitializedTemporalInstant]] or
    //    [[InitializedTemporalZonedDateTime]] internal slot, then
    if IsJSTemporalInstant(item.op_deref()) {
        let instant = Cast_05e8(item, SourceLocation::CurrentIfDebug());
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return ConstructRustWrappingType_JSTemporalInstant(
            isolate,
            &mut rt::scoped(Instant::clone(CppGCManaged_Instant_Ptr::op_arrow(
                &mut rt::scoped(JSTemporalInstant::wrapped_rust(instant.op_arrow().op_arrow().op_arrow())).0,
            )))
            .0,
        );
    } else if IsJSTemporalZonedDateTime(item.op_deref()) {
        let zdt = Cast_7768(item, SourceLocation::CurrentIfDebug());
        let ns = ZonedDateTime::epoch_nanoseconds(CppGCManaged_ZonedDateTime_Ptr::op_arrow(
            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(zdt.op_arrow().op_arrow().op_arrow())).0,
        ));
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return {
            rt::temp!(t_1, result_unique_ptr_Instant_TemporalError);
            Instant::try_new(t_1.p(), ns);
            ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(isolate, t_1.live())
        };
    }
    // c. Set item to ?ToPrimitive(item, STRING).
    let mut item_prim = DirectHandle_Object::new();
    if IsJSReceiver(item.op_deref()) {
        if !JSReceiver::ToPrimitive_DirectHandle(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(item, SourceLocation::CurrentIfDebug()),
            to_primitive_hint::kString,
        )
        .To_Object(&raw mut item_prim)
        {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
    } else {
        item_prim = item;
    }
    if !IsString(item_prim.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_44(
                        Isolate::factory(isolate),
                        c"Instant argument must be Instant or string.".as_ptr() as *const [i8; 44],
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
        return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
    }
    let item_string = Cast_String__Object_DirectHandle(item_prim, SourceLocation::CurrentIfDebug());
    let mut rust_result = rt::room!(result_unique_ptr_Instant_TemporalError);
    {
        rt::large_temp!(t_2, __Cr_function_fn_775db);
        rt::large_temp!(t_3, __Cr_function_fn_6c840);
        __Cr_function_fn_775db::ctor_Lambda_void(t_2.p(), ToTemporalInstant_Lambda_2402 { _empty: 0 });
        HandleStringEncodings_2ddc(&raw mut rust_result, isolate, item_string, t_2.live(), {
            __Cr_function_fn_6c840::ctor_Lambda_void(t_3.p(), ToTemporalInstant_Lambda_2406 { _empty: 0 });
            t_3.live()
        });
    }
    let _rust_result = rt::guard(&raw mut rust_result);
    ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(
        isolate,
        &raw mut rust_result,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalInstant_Lambda_2402 {
    pub _empty: u8,
}

impl ToTemporalInstant_Lambda_2402 {
    #[inline]
    pub unsafe fn call(ret: *mut result_unique_ptr_Instant_TemporalError, this: *const Self, view: string_view) {
        Instant::from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalInstant_Lambda_2406 {
    pub _empty: u8,
}

impl ToTemporalInstant_Lambda_2406 {
    #[inline]
    pub unsafe fn call(ret: *mut result_unique_ptr_Instant_TemporalError, this: *const Self, view: u16string_view) {
        Instant::from_utf16(ret, view);
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporaltime
pub unsafe fn ToTemporalTime(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    options_obj: MaybeDirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainTime {
    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_44(
                        Isolate::factory(isolate),
                        c"Time-like argument must be object or string".as_ptr() as *const [i8; 44],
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
        return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(Cast_HeapObject_Object_Tagged(item.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow())
            .op_arrow(),
    );
    // 2. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        let mut partial = *kNullPartialTime.p();
        // a. If item has an [[InitializedTemporalTime]] internal slot, then
        if IsJSTemporalPlainTime_InstanceType(instance_type) {
            let cast = Cast_08e6(item, SourceLocation::CurrentIfDebug());
            if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).IsEmpty() {
                return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
            }
            // iii. Return !CreateTemporalTime(item.[[Time]]).
            return ConstructRustWrappingType_JSTemporalPlainTime_unique_ptr_PlainTime_ref(
                isolate,
                &mut rt::scoped(PlainTime::clone(CppGCManaged_PlainTime_Ptr::op_arrow(
                    &mut rt::scoped(JSTemporalPlainTime::wrapped_rust(cast.op_arrow().op_arrow().op_arrow())).0,
                )))
                .0,
            );
        } else if IsJSTemporalPlainDateTime_InstanceType(instance_type) {
            // iii. Return ! CreateTemporalTime(item.[[ISODateTime]].[[Time]]).
            partial =
                GetPartialTime_DirectHandle_JSTemporalPlainDateTime(Cast_ae1d(item, SourceLocation::CurrentIfDebug()));
        } else if IsJSTemporalZonedDateTime_InstanceType(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[EpochNanoseconds]]).
            partial =
                GetPartialTime_DirectHandle_JSTemporalZonedDateTime(Cast_7768(item, SourceLocation::CurrentIfDebug()));
        } else {
            // d. Let result be ?ToTemporalTimeRecord(item).
            let item_recvr = Cast_JSReceiver_Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
            let mut record = TimeRecord::new();
            if !Maybe_TimeRecord::To(
                &ToTemporalTimeRecord(isolate, item_recvr, method_name, kComplete),
                &raw mut record,
            ) {
                return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
            }
            // e. Let resolvedOptions be ? GetOptionsObject(options).
            // f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            let mut overflow = temporal_rs_ArithmeticOverflow::new();
            if !Maybe_ArithmeticOverflow::To(
                &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
            }
            if !Maybe_PartialTime::To(&TimeRecord::Regulate(&raw mut record, isolate, overflow), &raw mut partial) {
                return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
            }
            return {
                rt::temp!(t_1, result_a136);
                PlainTime::from_partial(
                    t_1.p(),
                    partial,
                    optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
                );
                ConstructRustWrappingType_JSTemporalPlainTime(isolate, t_1.live())
            };
        }
        // (found in each branch above)
        let mut overflow = temporal_rs_ArithmeticOverflow::new();
        if !Maybe_ArithmeticOverflow::To(
            &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
            &raw mut overflow,
        ) {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        {
            rt::temp!(t_2, result_a136);
            PlainTime::from_partial(
                t_2.p(),
                partial,
                optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
            );
            ConstructRustWrappingType_JSTemporalPlainTime(isolate, t_2.live())
        }
    } else {
        // a. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_44(
                            Isolate::factory(isolate),
                            c"Time-like argument must be object or string".as_ptr() as *const [i8; 44],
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
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        let str_ = Cast_String__Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
        let mut rust_result = rt::room!(result_a136);
        {
            rt::large_temp!(t_3, __Cr_function_fn_a7b04);
            rt::large_temp!(t_4, __Cr_function_fn_86e41);
            __Cr_function_fn_a7b04::ctor_Lambda_void(t_3.p(), ToTemporalTime_Lambda_2508 { _empty: 0 });
            HandleStringEncodings_817b(&raw mut rust_result, isolate, str_, t_3.live(), {
                __Cr_function_fn_86e41::ctor_Lambda_void(t_4.p(), ToTemporalTime_Lambda_2512 { _empty: 0 });
                t_4.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        let mut time = unique_ptr_PlainTime::new_default_delete_PlainTime_0();
        let _time = rt::guard(&raw mut time);
        if !Maybe_unique_ptr_PlainTime::MoveTo(
            &mut rt::scoped(ExtractRustResult_unique_ptr_PlainTime(isolate, &raw mut rust_result)).0,
            &raw mut time,
        ) {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).IsEmpty() {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        ConstructRustWrappingType_JSTemporalPlainTime_unique_ptr_PlainTime_ref(isolate, &raw mut time)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalTime_Lambda_2508 {
    pub _empty: u8,
}

impl ToTemporalTime_Lambda_2508 {
    #[inline]
    pub unsafe fn call(ret: *mut result_a136, this: *const Self, view: string_view) { PlainTime::from_utf8(ret, view); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalTime_Lambda_2512 {
    pub _empty: u8,
}

impl ToTemporalTime_Lambda_2512 {
    #[inline]
    pub unsafe fn call(ret: *mut result_a136, this: *const Self, view: u16string_view) {
        PlainTime::from_utf16(ret, view);
    }
}

// Instead of returning Midnight, just returns null, since temporal_rs
// handles the midnight-setting
//
// https://tc39.es/proposal-temporal/#sec-temporal-totimerecordormidnight
pub unsafe fn ToTimeRecordOrMidnight(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    output_time: *mut DirectHandle_JSTemporalPlainTime,
    method_name: *const i8,
) -> Maybe_Ptr {
    // 1. If item is undefined, return MidnightTimeRecord().
    if IsUndefined(item.op_deref()) {
        return Just_Ptr(&mut rt::scoped(CppGCManaged_PlainTime_Ptr::new()).0);
    }
    if !ToTemporalTime(isolate, item, MaybeDirectHandle_Object::new(), method_name).To_JSTemporalPlainTime(output_time)
    {
        return Maybe_Ptr::new_NullMaybeType(kNullMaybe);
    }
    // 3. Return plainTime.[[Time]].
    let mut empty = JSTemporalPlainTime::wrapped_rust((*output_time).op_arrow().op_arrow().op_arrow());
    let _empty = rt::guard(&raw mut empty);
    Just_Ptr(&raw mut empty)
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporaldate
pub unsafe fn ToTemporalDate(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    options_obj: MaybeDirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainDate {
    // This error is eventually thrown by step 3a; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_40(
                        Isolate::factory(isolate),
                        c"Date argument must be object or string.".as_ptr() as *const [i8; 40],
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
        return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(Cast_HeapObject_Object_Tagged(item.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow())
            .op_arrow(),
    );
    // 2. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        let mut partial = *kNullPartialDate.p();
        // a. If item has an [[InitializedTemporalDate]] internal slot, then
        if IsJSTemporalPlainDate_InstanceType(instance_type) {
            let cast = Cast_7898(item, SourceLocation::CurrentIfDebug());
            if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).IsEmpty() {
                return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
            }
            // iii. Return !CreateTemporalDate(item.[[Date]], item.[[Calendar]]).
            return ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(
                isolate,
                &mut rt::scoped(PlainDate::clone(CppGCManaged_PlainDate_Ptr::op_arrow(
                    &mut rt::scoped(JSTemporalPlainDate::wrapped_rust(cast.op_arrow().op_arrow().op_arrow())).0,
                )))
                .0,
            );
        } else if IsJSTemporalZonedDateTime_InstanceType(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[EpochNanoseconds]]).
            //
            // iv. Return !CreateTemporalDate(isoDateTime.[[ISODate]],
            // item.[[Calendar]]).
            partial =
                GetPartialDate_DirectHandle_JSTemporalZonedDateTime(Cast_7768(item, SourceLocation::CurrentIfDebug()));
        } else if IsJSTemporalPlainDateTime_InstanceType(instance_type) {
            // iii. Return !CreateTemporalDate(item.[[ISODateTime]].[[ISODate]],
            // item.[[Calendar]]).
            partial =
                GetPartialDate_DirectHandle_JSTemporalPlainDateTime(Cast_ae1d(item, SourceLocation::CurrentIfDebug()));
        } else {
            // d. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
            let item_recvr = Cast_JSReceiver_Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
            if !Maybe_AnyCalendarKind::To(
                &GetTemporalCalendarIdentifierWithISODefault(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
            }
            // e. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», «», «»).
            rt::large!(fields, CombinedRecord);
            CombinedRecord::ctor(fields);
            let _fields = rt::guard(fields);
            if {
                rt::large_temp!(t_1, Maybe_CombinedRecord);
                PrepareCalendarFields(t_1.p(), isolate, kind, item_recvr, kAllDateFlags, required_fields::kNone);
                !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
            } {
                return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
            }
            let mut overflow = temporal_rs_ArithmeticOverflow::new();
            if !Maybe_ArithmeticOverflow::To(
                &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
            }
            if !Maybe_PartialDate::To(
                &CombinedRecord::Regulate_PartialDate(fields, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
            }
            return {
                rt::temp!(t_2, result_ad16);
                PlainDate::from_partial(
                    t_2.p(),
                    partial,
                    optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
                );
                ConstructRustWrappingType_JSTemporalPlainDate(isolate, t_2.live())
            };
        }
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).IsEmpty() {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        {
            rt::temp!(t_3, result_ad16);
            PlainDate::from_partial(t_3.p(), partial, optional_ArithmeticOverflow::new(nullopt));
            ConstructRustWrappingType_JSTemporalPlainDate(isolate, t_3.live())
        }
    } else {
        // a. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_40(
                            Isolate::factory(isolate),
                            c"Date argument must be object or string.".as_ptr() as *const [i8; 40],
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
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        let str_ = Cast_String__Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
        let mut date = unique_ptr_ParsedDate::new_default_delete_ParsedDate_0();
        let _date = rt::guard(&raw mut date);
        let mut rust_result = rt::room!(result_d01c);
        {
            rt::large_temp!(t_4, __Cr_function_fn_56624);
            rt::large_temp!(t_5, __Cr_function_fn_beb4f);
            __Cr_function_fn_56624::__Cr_ctor_Lambda_void_Lambda_647_3483d(
                t_4.p(),
                ToTemporalDate_Lambda_2640 { _empty: 0 },
            );
            HandleStringEncodings_5484(&raw mut rust_result, isolate, str_, t_4.live(), {
                __Cr_function_fn_beb4f::__Cr_ctor_Lambda_void_Lambda_647_70ad9(
                    t_5.p(),
                    ToTemporalDate_Lambda_2644 { _empty: 0 },
                );
                t_5.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe_unique_ptr_ParsedDate::MoveTo(
            &mut rt::scoped(ExtractRustResult_unique_ptr_ParsedDate(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).IsEmpty() {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        {
            rt::temp!(t_6, result_ad16);
            PlainDate::from_parsed(t_6.p(), date.op_deref_ParsedDate_ptr_0());
            ConstructRustWrappingType_JSTemporalPlainDate(isolate, t_6.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDate_Lambda_2640 {
    pub _empty: u8,
}

impl ToTemporalDate_Lambda_2640 {
    #[inline]
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: string_view) {
        ParsedDate::from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDate_Lambda_2644 {
    pub _empty: u8,
}

impl ToTemporalDate_Lambda_2644 {
    #[inline]
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: u16string_view) {
        ParsedDate::from_utf16(ret, view);
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporaldatetime
pub unsafe fn ToTemporalDateTime(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    options_obj: MaybeDirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainDateTime {
    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_44(
                        Isolate::factory(isolate),
                        c"DateTime argument must be object or string.".as_ptr() as *const [i8; 44],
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
        return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(Cast_HeapObject_Object_Tagged(item.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow())
            .op_arrow(),
    );
    // 2. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        let mut partial = *kNullPartialDateTime.p();
        // a. If item has an [[InitializedTemporalDateTime]] internal slot, then
        if IsJSTemporalPlainDateTime_InstanceType(instance_type) {
            let cast = Cast_ae1d(item, SourceLocation::CurrentIfDebug());
            if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).IsEmpty() {
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
            // iii. Return !CreateTemporalDate(item.[[Date]], item.[[Calendar]]).
            return ConstructRustWrappingType_JSTemporalPlainDateTime_unique_ptr_PlainDateTime_ref(
                isolate,
                &mut rt::scoped(PlainDateTime::clone(CppGCManaged_PlainDateTime_Ptr::op_arrow(
                    &mut rt::scoped(JSTemporalPlainDateTime::wrapped_rust(cast.op_arrow().op_arrow().op_arrow())).0,
                )))
                .0,
            );
        } else if IsJSTemporalZonedDateTime_InstanceType(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[EpochNanoseconds]]).
            //
            // iv. Return !CreateTemporalDateTime(isoDateTime, item.[[Calendar]]).
            partial = GetPartialDateTime_DirectHandle_JSTemporalZonedDateTime(Cast_7768(
                item,
                SourceLocation::CurrentIfDebug(),
            ));
        } else if IsJSTemporalPlainDate_InstanceType(instance_type) {
            // iii. Return !CreateTemporalDate(item.[[ISODateTime]].[[ISODate]],
            // item.[[Calendar]]).
            partial = GetPartialDateTime(Cast_7898(item, SourceLocation::CurrentIfDebug()));
        } else {
            // d. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
            let item_recvr = Cast_JSReceiver_Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
            if !Maybe_AnyCalendarKind::To(
                &GetTemporalCalendarIdentifierWithISODefault(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
            // e. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», « hour, minute, second, millisecond, microsecond,
            // nanosecond», «»).
            rt::large!(fields, CombinedRecord);
            CombinedRecord::ctor(fields);
            let _fields = rt::guard(fields);
            if {
                rt::large_temp!(t_1, Maybe_CombinedRecord);
                PrepareCalendarFields(
                    t_1.p(),
                    isolate,
                    kind,
                    item_recvr,
                    op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(kAllDateFlags, calendar_fields_flag::kTimeFields),
                    required_fields::kNone,
                );
                !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
            } {
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
            let mut overflow = temporal_rs_ArithmeticOverflow::new();
            if !Maybe_ArithmeticOverflow::To(
                &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
            if !Maybe_PartialDateTime::To(
                &CombinedRecord::Regulate_PartialDateTime(fields, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
            return {
                rt::temp!(t_2, result_a930);
                PlainDateTime::from_partial(
                    t_2.p(),
                    partial,
                    optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
                );
                ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, t_2.live())
            };
        }
        let mut overflow = temporal_rs_ArithmeticOverflow::new();
        if !Maybe_ArithmeticOverflow::To(
            &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
            &raw mut overflow,
        ) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        {
            rt::temp!(t_3, result_a930);
            PlainDateTime::from_partial(
                t_3.p(),
                partial,
                optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
            );
            ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, t_3.live())
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_44(
                            Isolate::factory(isolate),
                            c"DateTime argument must be object or string.".as_ptr() as *const [i8; 44],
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
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        let str_ = Cast_String__Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
        let mut date = unique_ptr_ParsedDateTime::new_default_delete_ParsedDateTime_0();
        let _date = rt::guard(&raw mut date);
        let mut rust_result = rt::room!(result_a482);
        {
            rt::large_temp!(t_4, __Cr_function_fn_edfd8);
            rt::large_temp!(t_5, __Cr_function_fn_a0937);
            __Cr_function_fn_edfd8::ctor_Lambda_void(t_4.p(), ToTemporalDateTime_Lambda_2760 { _empty: 0 });
            HandleStringEncodings_7b76(&raw mut rust_result, isolate, str_, t_4.live(), {
                __Cr_function_fn_a0937::ctor_Lambda_void(t_5.p(), ToTemporalDateTime_Lambda_2764 { _empty: 0 });
                t_5.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe_unique_ptr_ParsedDateTime::MoveTo(
            &mut rt::scoped(ExtractRustResult_unique_ptr_ParsedDateTime(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).IsEmpty() {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        {
            rt::temp!(t_6, result_a930);
            PlainDateTime::from_parsed(t_6.p(), date.op_deref_ParsedDateTime_ptr_0());
            ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, t_6.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDateTime_Lambda_2760 {
    pub _empty: u8,
}

impl ToTemporalDateTime_Lambda_2760 {
    #[inline]
    pub unsafe fn call(ret: *mut result_a482, this: *const Self, view: string_view) {
        ParsedDateTime::from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDateTime_Lambda_2764 {
    pub _empty: u8,
}

impl ToTemporalDateTime_Lambda_2764 {
    #[inline]
    pub unsafe fn call(ret: *mut result_a482, this: *const Self, view: u16string_view) {
        ParsedDateTime::from_utf16(ret, view);
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporalyearmonth
pub unsafe fn ToTemporalYearMonth(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    options_obj: MaybeDirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_45(
                        Isolate::factory(isolate),
                        c"YearMonth argument must be object or string.".as_ptr() as *const [i8; 45],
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
        return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(Cast_HeapObject_Object_Tagged(item.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow())
            .op_arrow(),
    );
    // 2. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        // a. If item has an [[InitializedTemporalYearMonth]] internal slot, then
        if IsJSTemporalPlainYearMonth_InstanceType(instance_type) {
            let cast = Cast_fc90(item, SourceLocation::CurrentIfDebug());
            if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).IsEmpty() {
                return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
            }
            // iii. Return ! CreateTemporalYearMonth(item.[[ISODate]],
            // item.[[Calendar]]).
            ConstructRustWrappingType_JSTemporalPlainYearMonth_unique_ptr_PlainYearMonth_ref(
                isolate,
                &mut rt::scoped(PlainYearMonth::clone(CppGCManaged_PlainYearMonth_Ptr::op_arrow(
                    &mut rt::scoped(JSTemporalPlainYearMonth::wrapped_rust(cast.op_arrow().op_arrow().op_arrow())).0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let item_recvr = Cast_JSReceiver_Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
            let mut kind = temporal_rs_AnyCalendarKind::new();
            if !Maybe_AnyCalendarKind::To(
                &GetTemporalCalendarIdentifierWithISODefault(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
            }
            // c. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code», «», «»).
            rt::large!(fields, CombinedRecord);
            CombinedRecord::ctor(fields);
            let _fields = rt::guard(fields);
            if {
                rt::large_temp!(t_1, Maybe_CombinedRecord);
                PrepareCalendarFields(
                    t_1.p(),
                    isolate,
                    kind,
                    item_recvr,
                    op_or(calendar_fields_flag::kYearFields, calendar_fields_flag::kMonthFields),
                    required_fields::kNone,
                );
                !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
            } {
                return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
            }
            let mut overflow = temporal_rs_ArithmeticOverflow::new();
            if !Maybe_ArithmeticOverflow::To(
                &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
            }
            let mut partial = *kNullPartialDate.p();
            if !Maybe_PartialDate::To(
                &CombinedRecord::Regulate_PartialDate(fields, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
            }
            // f. Let isoDate be ? CalendarYearMonthFromFields(calendar, fields,
            // overflow).
            //
            // g. Return !CreateTemporalYearMonth(isoDate, calendar).
            {
                rt::temp!(t_2, result_6482);
                PlainYearMonth::from_partial(
                    t_2.p(),
                    partial,
                    optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
                );
                ConstructRustWrappingType_JSTemporalPlainYearMonth(isolate, t_2.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_45(
                            Isolate::factory(isolate),
                            c"YearMonth argument must be object or string.".as_ptr() as *const [i8; 45],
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
            return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
        }
        let str_ = Cast_String__Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
        let mut date = unique_ptr_ParsedDate::new_default_delete_ParsedDate_0();
        let _date = rt::guard(&raw mut date);
        let mut rust_result = rt::room!(result_d01c);
        {
            rt::large_temp!(t_3, __Cr_function_fn_56624);
            rt::large_temp!(t_4, __Cr_function_fn_beb4f);
            __Cr_function_fn_56624::__Cr_ctor_Lambda_void_Lambda_647_a5718(
                t_3.p(),
                ToTemporalYearMonth_Lambda_2861 { _empty: 0 },
            );
            HandleStringEncodings_5484(&raw mut rust_result, isolate, str_, t_3.live(), {
                __Cr_function_fn_beb4f::__Cr_ctor_Lambda_void_Lambda_647_f5f2c(
                    t_4.p(),
                    ToTemporalYearMonth_Lambda_2865 { _empty: 0 },
                );
                t_4.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe_unique_ptr_ParsedDate::MoveTo(
            &mut rt::scoped(ExtractRustResult_unique_ptr_ParsedDate(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
        }
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).IsEmpty() {
            return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
        }
        {
            rt::temp!(t_5, result_6482);
            PlainYearMonth::from_parsed(t_5.p(), date.op_deref_ParsedDate_ptr_0());
            ConstructRustWrappingType_JSTemporalPlainYearMonth(isolate, t_5.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalYearMonth_Lambda_2861 {
    pub _empty: u8,
}

impl ToTemporalYearMonth_Lambda_2861 {
    #[inline]
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: string_view) {
        ParsedDate::year_month_from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalYearMonth_Lambda_2865 {
    pub _empty: u8,
}

impl ToTemporalYearMonth_Lambda_2865 {
    #[inline]
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: u16string_view) {
        ParsedDate::year_month_from_utf16(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZDTOptions {
    pub disambiguation: temporal_rs_Disambiguation,
    pub offset_option: temporal_rs_OffsetDisambiguation,
    pub overflow: temporal_rs_ArithmeticOverflow,
}

impl ZDTOptions {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            disambiguation: temporal_rs_Disambiguation::new(),
            offset_option: temporal_rs_OffsetDisambiguation::new(),
            overflow: temporal_rs_ArithmeticOverflow::new(),
        }
    }
}

pub unsafe fn GetZDTOptions(
    isolate: *mut Isolate,
    maybe_options_obj: MaybeDirectHandle_Object,
    method_name: *const i8,
) -> Maybe_ZDTOptions {
    let mut options = ZDTOptions {
        disambiguation: temporal_rs_Disambiguation::new_Value(temporal_rs_Disambiguation::Compatible),
        offset_option: temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Reject),
        overflow: temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Constrain),
    };
    let mut options_obj = DirectHandle_Object::new();
    if !maybe_options_obj.ToHandle_Object(&raw mut options_obj) {
        return Just_ZDTOptions(options);
    }
    if !Maybe_Disambiguation::To(
        &GetTemporalDisambiguationOptionHandleUndefined(isolate, options_obj, method_name),
        &raw mut options.disambiguation,
    ) {
        return Maybe_ZDTOptions::new(kNullMaybe);
    }
    if !Maybe_OffsetDisambiguation::To(
        &GetTemporalOffsetOptionHandleUndefined(
            isolate,
            options_obj,
            temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Reject),
            method_name,
        ),
        &raw mut options.offset_option,
    ) {
        return Maybe_ZDTOptions::new(kNullMaybe);
    }
    if !Maybe_ArithmeticOverflow::To(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            method_name,
        ),
        &raw mut options.overflow,
    ) {
        return Maybe_ZDTOptions::new(kNullMaybe);
    }
    Just_ZDTOptions(options)
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporalzoneddatetime
// Note this skips the options-parsing steps and instead asks the caller to pass
// it in
pub unsafe fn ToTemporalZonedDateTime(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    options_obj: MaybeDirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalZonedDateTime {
    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_49(
                        Isolate::factory(isolate),
                        c"ZonedDateTime argument must be object or string.".as_ptr() as *const [i8; 49],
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
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(Cast_HeapObject_Object_Tagged(item.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow())
            .op_arrow(),
    );
    // 4. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        // a. If item has an [[InitializedTemporalZonedDateTime]] internal slot,
        // then
        if IsJSTemporalZonedDateTime_InstanceType(instance_type) {
            let cast = Cast_7768(item, SourceLocation::CurrentIfDebug());
            // iii. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
            // iv. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
            // v. Perform ? GetTemporalOverflowOption(resolvedOptions).
            let mut options = ZDTOptions::new();
            if !Maybe_ZDTOptions::To(&GetZDTOptions(isolate, options_obj, method_name), &raw mut options) {
                return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
            }
            // vi. Return !CreateTemporalZonedDateTime(item.[[EpochNanoseconds]],
            // item.[[TimeZone]], item.[[Calendar]]).
            ConstructRustWrappingType_JSTemporalZonedDateTime_unique_ptr_ZonedDateTime_ref(
                isolate,
                &mut rt::scoped(ZonedDateTime::clone(CppGCManaged_ZonedDateTime_Ptr::op_arrow(
                    &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(cast.op_arrow().op_arrow().op_arrow())).0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
            let item_recvr = Cast_JSReceiver_Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
            if !Maybe_AnyCalendarKind::To(
                &GetTemporalCalendarIdentifierWithISODefault(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
            }
            // c. Let fields be ? PrepareCalendarFields(calendar, item, « year,
            // month, month-code, day», « hour, minute, second, millisecond,
            // microsecond, nanosecond, offset, time-zone», « time-zone»).
            rt::large!(fields, CombinedRecord);
            CombinedRecord::ctor(fields);
            let _fields = rt::guard(fields);
            if {
                rt::large_temp!(t_1, Maybe_CombinedRecord);
                PrepareCalendarFields(
                    t_1.p(),
                    isolate,
                    kind,
                    item_recvr,
                    op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(
                        op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(
                            op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(
                                kAllDateFlags,
                                calendar_fields_flag::kTimeFields,
                            ),
                            calendar_fields_flag::kOffset,
                        ),
                        calendar_fields_flag::kTimeZone,
                    ),
                    required_fields::kTimeZone,
                );
                !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
            } {
                return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
            }
            // h. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
            // i. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
            // j. Perform ? GetTemporalOverflowOption(resolvedOptions).
            let mut options = ZDTOptions::new();
            if !Maybe_ZDTOptions::To(&GetZDTOptions(isolate, options_obj, method_name), &raw mut options) {
                return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
            }
            let mut partial = *kNullPartialZonedDateTime.p();
            if !Maybe_PartialZonedDateTime::To(
                &CombinedRecord::Regulate_PartialZonedDateTime(fields, isolate, options.overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
            }
            {
                rt::temp!(t_2, result_c9b7);
                ZonedDateTime::from_partial_with_provider(
                    t_2.p(),
                    partial,
                    optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(options.overflow),
                    optional_Disambiguation::new_Disambiguation_ref_0(options.disambiguation),
                    optional_OffsetDisambiguation::new_OffsetDisambiguation_ref_0(options.offset_option),
                    TimeZoneProvider(),
                );
                ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_2.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_49(
                            Isolate::factory(isolate),
                            c"ZonedDateTime argument must be object or string.".as_ptr() as *const [i8; 49],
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
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        let str_ = Cast_String__Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
        // b. Let result be ? ParseISODateTime(item, «
        // TemporalDateTimeString[+Zoned] »).
        //
        // Steps b-l handled in Rust
        let mut parsed = unique_ptr_ParsedZonedDateTime::new_b343();
        let _parsed = rt::guard(&raw mut parsed);
        let mut rust_result = rt::room!(result_03af);
        {
            rt::large_temp!(t_3, __Cr_function_fn_d9d6f);
            rt::large_temp!(t_4, __Cr_function_fn_d40d8);
            __Cr_function_fn_d9d6f::ctor_Lambda_void(t_3.p(), ToTemporalZonedDateTime_Lambda_3024 { _empty: 0 });
            HandleStringEncodings_96c5(&raw mut rust_result, isolate, str_, t_3.live(), {
                __Cr_function_fn_d40d8::ctor_Lambda_void(t_4.p(), ToTemporalZonedDateTime_Lambda_3029 { _empty: 0 });
                t_4.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe_unique_ptr_ParsedZonedDateTime::MoveTo(
            &mut rt::scoped(ExtractRustResult_unique_ptr_ParsedZonedDateTime(isolate, &raw mut rust_result)).0,
            &raw mut parsed,
        ) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        // o. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
        // p. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
        // q. Perform ? GetTemporalOverflowOption(resolvedOptions).
        let mut options = ZDTOptions::new();
        if !Maybe_ZDTOptions::To(&GetZDTOptions(isolate, options_obj, method_name), &raw mut options) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        {
            rt::temp!(t_5, result_c9b7);
            ZonedDateTime::from_parsed_with_provider(
                t_5.p(),
                parsed.op_deref_ParsedZonedDateTime_ptr_0(),
                options.disambiguation,
                options.offset_option,
                TimeZoneProvider(),
            );
            ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_5.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalZonedDateTime_Lambda_3024 {
    pub _empty: u8,
}

impl ToTemporalZonedDateTime_Lambda_3024 {
    #[inline]
    pub unsafe fn call(ret: *mut result_03af, this: *const Self, view: string_view) {
        ParsedZonedDateTime::from_utf8_with_provider(ret, view, TimeZoneProvider());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalZonedDateTime_Lambda_3029 {
    pub _empty: u8,
}

impl ToTemporalZonedDateTime_Lambda_3029 {
    #[inline]
    pub unsafe fn call(ret: *mut result_03af, this: *const Self, view: u16string_view) {
        ParsedZonedDateTime::from_utf16_with_provider(ret, view, TimeZoneProvider());
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-totemporalmonthday
pub unsafe fn ToTemporalMonthDay(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    options_obj: MaybeDirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_44(
                        Isolate::factory(isolate),
                        c"MonthDay argument must be object or string.".as_ptr() as *const [i8; 44],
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
        return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(Cast_HeapObject_Object_Tagged(item.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow())
            .op_arrow(),
    );
    // 2. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        // a. If item has an [[InitializedTemporalMonthDay]] internal slot, then
        if IsJSTemporalPlainMonthDay_InstanceType(instance_type) {
            let cast = Cast_6522(item, SourceLocation::CurrentIfDebug());
            if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).IsEmpty() {
                return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
            }
            // iii. Return ! CreateTemporalMonthDay(item.[[ISODate]],
            // item.[[Calendar]]).
            ConstructRustWrappingType_JSTemporalPlainMonthDay_unique_ptr_PlainMonthDay_ref(
                isolate,
                &mut rt::scoped(PlainMonthDay::clone(CppGCManaged_PlainMonthDay_Ptr::op_arrow(
                    &mut rt::scoped(JSTemporalPlainMonthDay::wrapped_rust(cast.op_arrow().op_arrow().op_arrow())).0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let item_recvr = Cast_JSReceiver_Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
            let mut kind = temporal_rs_AnyCalendarKind::new();
            if !Maybe_AnyCalendarKind::To(
                &GetTemporalCalendarIdentifierWithISODefault(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
            }
            // c. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», «», «»).
            rt::large!(fields, CombinedRecord);
            CombinedRecord::ctor(fields);
            let _fields = rt::guard(fields);
            if {
                rt::large_temp!(t_1, Maybe_CombinedRecord);
                PrepareCalendarFields(
                    t_1.p(),
                    isolate,
                    kind,
                    item_recvr,
                    op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(
                        op_or(calendar_fields_flag::kYearFields, calendar_fields_flag::kMonthFields),
                        calendar_fields_flag::kDay,
                    ),
                    required_fields::kNone,
                );
                !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
            } {
                return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
            }
            let mut overflow = temporal_rs_ArithmeticOverflow::new();
            if !Maybe_ArithmeticOverflow::To(
                &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
            }
            // f. Let isoDate be ? CalendarMonthDayFromFields(calendar, fields,
            //    overflow).
            //
            // g. Return ! CreateTemporalMonthDay(isoDate, calendar).
            let mut partial = *kNullPartialDate.p();
            if !Maybe_PartialDate::To(
                &CombinedRecord::Regulate_PartialDate(fields, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
            }
            {
                rt::temp!(t_2, result_ed68);
                PlainMonthDay::from_partial(
                    t_2.p(),
                    partial,
                    optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
                );
                ConstructRustWrappingType_JSTemporalPlainMonthDay(isolate, t_2.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_44(
                            Isolate::factory(isolate),
                            c"MonthDay argument must be object or string.".as_ptr() as *const [i8; 44],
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
            return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
        }
        let str_ = Cast_String__Object_DirectHandle(item, SourceLocation::CurrentIfDebug());
        let mut date = unique_ptr_ParsedDate::new_default_delete_ParsedDate_0();
        let _date = rt::guard(&raw mut date);
        let mut rust_result = rt::room!(result_d01c);
        {
            rt::large_temp!(t_3, __Cr_function_fn_56624);
            rt::large_temp!(t_4, __Cr_function_fn_beb4f);
            __Cr_function_fn_56624::__Cr_ctor_Lambda_void_Lambda_647_6c4af(
                t_3.p(),
                ToTemporalMonthDay_Lambda_3138 { _empty: 0 },
            );
            HandleStringEncodings_5484(&raw mut rust_result, isolate, str_, t_3.live(), {
                __Cr_function_fn_beb4f::__Cr_ctor_Lambda_void_Lambda_647_244b7(
                    t_4.p(),
                    ToTemporalMonthDay_Lambda_3142 { _empty: 0 },
                );
                t_4.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe_unique_ptr_ParsedDate::MoveTo(
            &mut rt::scoped(ExtractRustResult_unique_ptr_ParsedDate(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
        }
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).IsEmpty() {
            return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
        }
        {
            rt::temp!(t_5, result_ed68);
            PlainMonthDay::from_parsed(t_5.p(), date.op_deref_ParsedDate_ptr_0());
            ConstructRustWrappingType_JSTemporalPlainMonthDay(isolate, t_5.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalMonthDay_Lambda_3138 {
    pub _empty: u8,
}

impl ToTemporalMonthDay_Lambda_3138 {
    #[inline]
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: string_view) {
        ParsedDate::month_day_from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalMonthDay_Lambda_3142 {
    pub _empty: u8,
}

impl ToTemporalMonthDay_Lambda_3142 {
    #[inline]
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: u16string_view) {
        ParsedDate::month_day_from_utf16(ret, view);
    }
}

pub unsafe fn ToTemporalGeneric_JSTemporalPlainTime(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainTime {
    ToTemporalTime(isolate, item, MaybeDirectHandle_Object::new(), method_name)
}

pub unsafe fn ToTemporalGeneric_JSTemporalPlainDate(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainDate {
    ToTemporalDate(isolate, item, MaybeDirectHandle_Object::new(), method_name)
}

pub unsafe fn ToTemporalGeneric_JSTemporalPlainDateTime(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainDateTime {
    ToTemporalDateTime(isolate, item, MaybeDirectHandle_Object::new(), method_name)
}

pub unsafe fn ToTemporalGeneric_JSTemporalPlainYearMonth(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
    ToTemporalYearMonth(isolate, item, MaybeDirectHandle_Object::new(), method_name)
}

pub unsafe fn ToTemporalGeneric_JSTemporalPlainMonthDay(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
    ToTemporalMonthDay(isolate, item, MaybeDirectHandle_Object::new(), method_name)
}

// These two have a different number of arguments
pub unsafe fn ToTemporalGeneric_JSTemporalInstant(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalInstant {
    ToTemporalInstant(isolate, item, method_name)
}

pub unsafe fn ToTemporalGeneric_JSTemporalZonedDateTime(
    isolate: *mut Isolate,
    item: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalZonedDateTime {
    ToTemporalZonedDateTime(isolate, item, MaybeDirectHandle_Object::new(), method_name)
}

// A class that wraps a PlainDate or a ZonedDateTime that allows
// them to be either owned in a unique_ptr or borrowed.
//
// Setters should only be called once (this is not a safety
// invariant, but the spec should not be setting things multiple
// times)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelativeTo {
    pub date_: shared_ptr_const_PlainDate,
    pub zoned_: shared_ptr_const_ZonedDateTime,
}

impl rt::Destroy for RelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut RelativeTo) { RelativeTo::dtor(this) }
}

impl RelativeTo {
    #[inline]
    pub unsafe fn new_RelativeTo_ref(p1: *mut Self) -> Self {
        Self {
            date_: shared_ptr_const_PlainDate::new_shared_ptr_const_PlainDate_ref(&raw mut (*p1).date_),
            zoned_: shared_ptr_const_ZonedDateTime::new_shared_ptr_const_ZonedDateTime_ref(&raw mut (*p1).zoned_),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        shared_ptr_const_PlainDate::op_assign(&raw mut (*this).date_, &raw mut (*p1).date_);
        shared_ptr_const_ZonedDateTime::op_assign(&raw mut (*this).zoned_, &raw mut (*p1).zoned_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr_const_ZonedDateTime::dtor(&raw mut (*this).zoned_);
        shared_ptr_const_PlainDate::dtor(&raw mut (*this).date_);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { date_: shared_ptr_const_PlainDate::new(), zoned_: shared_ptr_const_ZonedDateTime::new() }
    }

    #[inline]
    pub unsafe fn new_shared_ptr_const_PlainDate(mut val: shared_ptr_const_PlainDate) -> Self {
        let _val = rt::guard(&raw mut val);
        Self {
            date_: shared_ptr_const_PlainDate::new_shared_ptr_const_PlainDate_ref(&raw mut val),
            zoned_: shared_ptr_const_ZonedDateTime::new(),
        }
    }

    #[inline]
    pub unsafe fn new_shared_ptr_const_ZonedDateTime(mut val: shared_ptr_const_ZonedDateTime) -> Self {
        let _val = rt::guard(&raw mut val);
        Self {
            date_: shared_ptr_const_PlainDate::new(),
            zoned_: shared_ptr_const_ZonedDateTime::new_shared_ptr_const_ZonedDateTime_ref(&raw mut val),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, owned: *mut temporal_rs_OwnedRelativeTo) {
        (*this).date_ = shared_ptr_const_PlainDate::new();
        (*this).zoned_ = shared_ptr_const_ZonedDateTime::new();
        shared_ptr_const_PlainDate::op_assign_PlainDate_39d3(&raw mut (*this).date_, &raw mut (*owned).date);
        shared_ptr_const_ZonedDateTime::op_assign_ZonedDateTime_f263(&raw mut (*this).zoned_, &raw mut (*owned).zoned);
    }

    #[inline]
    pub unsafe fn ToRust(this: *const Self) -> temporal_rs_RelativeTo {
        temporal_rs_RelativeTo { date: (*this).date_.get(), zoned: (*this).zoned_.get() }
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalrelativetooption
// Also handles the undefined case from GetOptionsObject
pub unsafe fn GetTemporalRelativeToOptionHandleUndefined(
    isolate: *mut Isolate,
    options: DirectHandle_Object,
) -> Maybe_RelativeTo {
    let _ret_ = rt::scoped(RelativeTo::new());
    // Default is empty
    if IsUndefined(options.op_deref()) {
        return Just_RelativeTo(&mut rt::scoped(RelativeTo::new()).0);
    }
    let relativeto_ident =
        FactoryBase_Factory::relativeTo_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
    if !IsJSReceiver(options.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__6550(
                    Isolate::factory(isolate__),
                    message_template::kTemporalWithArg,
                    Factory::NewStringFromStaticChars_23(
                        Isolate::factory(isolate),
                        kOptionMustBeObject.p(),
                        allocation_type::kYoung,
                    ),
                    relativeto_ident,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_RelativeTo::new(kNullMaybe);
    }
    // 1. Let value be ?Get(options, "relativeTo").
    let mut value = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        Cast_JSReceiver_Object_DirectHandle(options, SourceLocation::CurrentIfDebug()),
        DirectHandle_Name::new_InternalizedString(relativeto_ident),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return Maybe_RelativeTo::new(kNullMaybe);
    }
    // 2. If value is undefined, return the Record { [[PlainRelativeTo]]:
    // undefined, [[ZonedRelativeTo]]: undefined }.
    if IsUndefined(value.op_deref()) {
        return Just_RelativeTo(&mut rt::scoped(RelativeTo::new()).0);
    }
    // This error is eventually thrown by step 6a; we perform a check early
    // so that we can optimize with InstanceType. Step 5-6 are unobservable
    // in this case.
    if !IsHeapObject(value.op_deref()) {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_37(
                        Isolate::factory(isolate),
                        c"relativeTo must be object or string.".as_ptr() as *const [i8; 37],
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
        return Maybe_RelativeTo::new(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(Cast_HeapObject_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow())
            .op_arrow(),
    );
    // 5. If value is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        // a. If value has an [[InitializedTemporalZonedDateTime]] internal slot,
        // then
        if IsJSTemporalZonedDateTime_InstanceType(instance_type) {
            // i. Return the Record { [[PlainRelativeTo]]: undefined,
            // [[ZonedRelativeTo]]: value }.
            return Just_RelativeTo(
                &mut rt::scoped(RelativeTo::new_shared_ptr_const_ZonedDateTime(
                    shared_ptr_const_ZonedDateTime::new_ZonedDateTime_0(
                        &mut rt::scoped(CppGCManaged_ZonedDateTime_Ptr::as_shared_ptr(
                            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                                Cast_7768(value, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
                            ))
                            .0,
                        ))
                        .0,
                    ),
                ))
                .0,
            );
        }
        // b. If value has an [[InitializedTemporalDate]] internal slot, then
        if IsJSTemporalPlainDate_InstanceType(instance_type) {
            // i. Return the Record { [[PlainRelativeTo]]: value, [[ZonedRelativeTo]]:
            // undefined }.
            return Just_RelativeTo(
                &mut rt::scoped(RelativeTo::new_shared_ptr_const_PlainDate(
                    shared_ptr_const_PlainDate::new_PlainDate_0(
                        &mut rt::scoped(CppGCManaged_PlainDate_Ptr::as_shared_ptr(
                            &mut rt::scoped(JSTemporalPlainDate::wrapped_rust(
                                Cast_7898(value, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
                            ))
                            .0,
                        ))
                        .0,
                    ),
                ))
                .0,
            );
        }
        // c. If value has an [[InitializedTemporalDateTime]] internal slot, then
        if IsJSTemporalPlainDateTime_InstanceType(instance_type) {
            // i. Let plainDate be
            // !CreateTemporalDate(value.[[ISODateTime]].[[ISODate]],
            // value.[[Calendar]]).
            let date_record =
                GetPartialDate_DirectHandle_JSTemporalPlainDateTime(Cast_ae1d(value, SourceLocation::CurrentIfDebug()));
            let mut plain_date =
                unique_ptr_PlainDate::new_default_delete_PlainDate_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            let _plain_date = rt::guard(&raw mut plain_date);
            if {
                rt::temp!(t_1, result_ad16);
                rt::temp!(t_2, Maybe_unique_ptr_PlainDate);
                PlainDate::from_partial(t_1.p(), date_record, optional_ArithmeticOverflow::new(nullopt));
                *t_2.p() = ExtractRustResult_unique_ptr_PlainDate(isolate, t_1.live());
                !Maybe_unique_ptr_PlainDate::MoveTo(t_2.live(), &raw mut plain_date)
            } {
                return Maybe_RelativeTo::new(kNullMaybe);
            }
            // ii. Return the Record { [[PlainRelativeTo]]: plainDate,
            // [[ZonedRelativeTo]]: undefined }.
            return Just_RelativeTo(
                &mut rt::scoped(RelativeTo::new_shared_ptr_const_PlainDate(
                    shared_ptr_const_PlainDate::new_PlainDate_b078(&raw mut plain_date),
                ))
                .0,
            );
        }
        // d. Let calendar be ? GetTemporalCalendarIdentifierWithISODefault(value).
        let mut kind = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        let value_recvr = Cast_JSReceiver_Object_DirectHandle(value, SourceLocation::CurrentIfDebug());
        if !Maybe_AnyCalendarKind::To(&GetTemporalCalendarIdentifierWithISODefault(isolate, value_recvr), &raw mut kind)
        {
            return Maybe_RelativeTo::new(kNullMaybe);
        }
        // e. Let fields be ? PrepareCalendarFields(calendar, value, « year, month,
        // month-code, day », « hour, minute, second, millisecond, microsecond,
        // nanosecond, offset, time-zone », «»).
        rt::large!(fields, CombinedRecord);
        CombinedRecord::ctor(fields);
        let _fields = rt::guard(fields);
        if {
            rt::large_temp!(t_3, Maybe_CombinedRecord);
            PrepareCalendarFields(
                t_3.p(),
                isolate,
                kind,
                value_recvr,
                op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(
                    op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(
                        op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(
                            kAllDateFlags,
                            calendar_fields_flag::kTimeFields,
                        ),
                        calendar_fields_flag::kOffset,
                    ),
                    calendar_fields_flag::kTimeZone,
                ),
                required_fields::kNone,
            );
            !Maybe_CombinedRecord::MoveTo(t_3.live(), fields)
        } {
            return Maybe_RelativeTo::new(kNullMaybe);
        }
        let mut partial = *kNullPartialZonedDateTime.p();
        // f. Let result be ? InterpretTemporalDateTimeFields(calendar, fields,
        // constrain).
        // g. Let timeZone be fields.[[TimeZone]].
        // h. Let offsetString be fields.[[OffsetString]].
        // j. Let isoDate be result.[[ISODate]].
        // k. Let time be result.[[Time]].
        let overflow: ArithmeticOverflow_Value = temporal_rs_ArithmeticOverflow::Constrain;
        if !Maybe_PartialZonedDateTime::To(
            &CombinedRecord::Regulate_PartialZonedDateTime(
                fields,
                isolate,
                temporal_rs_ArithmeticOverflow::new_Value(overflow),
            ),
            &raw mut partial,
        ) {
            return Maybe_RelativeTo::new(kNullMaybe);
        }
        // 7. If timeZone is unset, then
        if !optional_TimeZone::to_bool(&raw const partial.timezone) {
            // a. Let plainDate be ? CreateTemporalDate(isoDate, calendar).
            let mut plain_relative_to = unique_ptr_PlainDate::new_default_delete_PlainDate_0();
            let _plain_relative_to = rt::guard(&raw mut plain_relative_to);
            if {
                rt::temp!(t_4, result_ad16);
                rt::temp!(t_5, Maybe_unique_ptr_PlainDate);
                PlainDate::from_partial(t_4.p(), partial.date, optional_ArithmeticOverflow::new_Value_ref_0(overflow));
                *t_5.p() = ExtractRustResult_unique_ptr_PlainDate(isolate, t_4.live());
                !Maybe_unique_ptr_PlainDate::MoveTo(t_5.live(), &raw mut plain_relative_to)
            } {
                return Maybe_RelativeTo::new(kNullMaybe);
            }
            // b. Return the Record { [[PlainRelativeTo]]: plainDate,
            // [[ZonedRelativeTo]]: undefined }.
            return Just_RelativeTo(
                &mut rt::scoped(RelativeTo::new_shared_ptr_const_PlainDate(
                    shared_ptr_const_PlainDate::new_PlainDate_b078(&raw mut plain_relative_to),
                ))
                .0,
            );
        }
        let mut zoned_relative_to = unique_ptr_ZonedDateTime::new_default_delete_ZonedDateTime_0();
        let _zoned_relative_to = rt::guard(&raw mut zoned_relative_to);
        if {
            rt::temp!(t_6, result_c9b7);
            rt::temp!(t_7, Maybe_unique_ptr_ZonedDateTime);
            ZonedDateTime::from_partial_with_provider(
                t_6.p(),
                partial,
                optional_ArithmeticOverflow::new_Value_ref_0(overflow),
                optional_Disambiguation::new_Value_0(temporal_rs_Disambiguation::Compatible),
                optional_OffsetDisambiguation::new_Value_0(temporal_rs_OffsetDisambiguation::Reject),
                TimeZoneProvider(),
            );
            *t_7.p() = ExtractRustResult_unique_ptr_ZonedDateTime(isolate, t_6.live());
            !Maybe_unique_ptr_ZonedDateTime::MoveTo(t_7.live(), &raw mut zoned_relative_to)
        } {
            return Maybe_RelativeTo::new(kNullMaybe);
        }
        // 12. Return the Record { [[PlainRelativeTo]]: undefined,
        // [[ZonedRelativeTo]]: zonedRelativeTo }.
        Just_RelativeTo(
            &mut rt::scoped(RelativeTo::new_shared_ptr_const_ZonedDateTime(
                shared_ptr_const_ZonedDateTime::new_ZonedDateTime_39e0(&raw mut zoned_relative_to),
            ))
            .0,
        )
    } else {
        // a. If value is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_37(
                            Isolate::factory(isolate),
                            c"relativeTo must be object or string.".as_ptr() as *const [i8; 37],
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
            return Maybe_RelativeTo::new(kNullMaybe);
        }
        let str_ = Cast_String__Object_DirectHandle(value, SourceLocation::CurrentIfDebug());
        // b. Let result be ? ParseISODateTime(value, «
        // TemporalDateTimeString[+Zoned], TemporalDateTimeString[~Zoned] »). Rest
        // of the steps handled in Rust
        let mut relative_to = temporal_rs_OwnedRelativeTo::new();
        let _relative_to = rt::guard(&raw mut relative_to);
        let mut rust_result = rt::room!(result_OwnedRelativeTo_TemporalError);
        {
            rt::large_temp!(t_8, __Cr_function_fn_b016a);
            rt::large_temp!(t_9, __Cr_function_fn_c0bde);
            __Cr_function_fn_b016a::ctor_Lambda_void(
                t_8.p(),
                GetTemporalRelativeToOptionHandleUndefined_Lambda_3399 { _empty: 0 },
            );
            HandleStringEncodings_cc9d(&raw mut rust_result, isolate, str_, t_8.live(), {
                __Cr_function_fn_c0bde::ctor_Lambda_void(
                    t_9.p(),
                    GetTemporalRelativeToOptionHandleUndefined_Lambda_3404 { _empty: 0 },
                );
                t_9.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe_OwnedRelativeTo::MoveTo(
            &mut rt::scoped(ExtractRustResult_OwnedRelativeTo(isolate, &raw mut rust_result)).0,
            &raw mut relative_to,
        ) {
            return Maybe_RelativeTo::new(kNullMaybe);
        }
        // 12. Return the Record { [[PlainRelativeTo]]: undefined,
        // [[ZonedRelativeTo]]: zonedRelativeTo }.
        {
            rt::temp!(t_10, RelativeTo);
            RelativeTo::ctor(t_10.p(), &raw mut relative_to);
            Just_RelativeTo(t_10.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemporalRelativeToOptionHandleUndefined_Lambda_3399 {
    pub _empty: u8,
}

impl GetTemporalRelativeToOptionHandleUndefined_Lambda_3399 {
    #[inline]
    pub unsafe fn call(ret: *mut result_OwnedRelativeTo_TemporalError, this: *const Self, view: string_view) {
        temporal_rs_OwnedRelativeTo::from_utf8_with_provider(ret, view, TimeZoneProvider());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemporalRelativeToOptionHandleUndefined_Lambda_3404 {
    pub _empty: u8,
}

impl GetTemporalRelativeToOptionHandleUndefined_Lambda_3404 {
    #[inline]
    pub unsafe fn call(ret: *mut result_OwnedRelativeTo_TemporalError, this: *const Self, view: u16string_view) {
        temporal_rs_OwnedRelativeTo::from_utf16_with_provider(ret, view, TimeZoneProvider());
    }
}

// Generic function for all DifferenceTemporalFoo operations
//
// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalinstant
// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplaindate
// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplaindatetime
// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplainyearmonth
// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalzoneddatetime
pub unsafe fn GenericDifferenceTemporal_JSTemporalInstant(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: temporal_rs_Unit,
    handle: DirectHandle_JSTemporalInstant,
    other_obj: DirectHandle_Object,
    options: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalDuration {
    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle_JSTemporalInstant::new();
    if !ToTemporalGeneric_JSTemporalInstant(isolate, other_obj, method_name).To_JSTemporalInstant(&raw mut other) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: optional_Unit::new_nullopt_t(nullopt),
        smallest_unit: optional_Unit::new_nullopt_t(nullopt),
        rounding_mode: __Cr_optional_RoundingMode_e512e::new_nullopt_t(nullopt),
        increment: optional_u32::new_nullopt_t(nullopt),
    };
    let mut this_rust = JSTemporalInstant::wrapped_rust(handle.op_arrow().op_arrow().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust = JSTemporalInstant::wrapped_rust(other.op_arrow().op_arrow().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    if !Maybe_DifferenceSettings::To(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            optional_Unit::new_Unit_ref_0(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_Instant_Ptr::raw(&raw mut this_rust);
    operation
        .get::<unsafe fn(*mut result_c981, *const Instant, *const Instant, temporal_rs_DifferenceSettings), _>(this_1)(
        &raw mut diff,
        operation.adjust(this_1),
        CppGCManaged_Instant_Ptr::op_deref(&raw mut other_rust),
        settings,
    );
    let _diff = rt::guard(&raw mut diff);
    ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut diff)
}

pub unsafe fn GenericDifferenceTemporal_JSTemporalPlainDate(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: temporal_rs_Unit,
    handle: DirectHandle_JSTemporalPlainDate,
    other_obj: DirectHandle_Object,
    options: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalDuration {
    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle_JSTemporalPlainDate::new();
    if !ToTemporalGeneric_JSTemporalPlainDate(isolate, other_obj, method_name).To_JSTemporalPlainDate(&raw mut other) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: optional_Unit::new_nullopt_t(nullopt),
        smallest_unit: optional_Unit::new_nullopt_t(nullopt),
        rounding_mode: __Cr_optional_RoundingMode_e512e::new_nullopt_t(nullopt),
        increment: optional_u32::new_nullopt_t(nullopt),
    };
    let mut this_rust = JSTemporalPlainDate::wrapped_rust(handle.op_arrow().op_arrow().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust = JSTemporalPlainDate::wrapped_rust(other.op_arrow().op_arrow().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a RangeError exception.
    if Calendar::kind(PlainDate::calendar(CppGCManaged_PlainDate_Ptr::op_arrow(&raw mut this_rust))).to_Value() as i32
        != Calendar::kind(PlainDate::calendar(CppGCManaged_PlainDate_Ptr::op_arrow(&raw mut other_rust))).to_Value()
            as i32
    {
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
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    if !Maybe_DifferenceSettings::To(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            optional_Unit::new_Unit_ref_0(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_PlainDate_Ptr::raw(&raw mut this_rust);
    operation
        .get::<unsafe fn(*mut result_c981, *const PlainDate, *const PlainDate, temporal_rs_DifferenceSettings), _>(
            this_1,
        )(
        &raw mut diff, operation.adjust(this_1), CppGCManaged_PlainDate_Ptr::op_deref(&raw mut other_rust), settings
    );
    let _diff = rt::guard(&raw mut diff);
    ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut diff)
}

pub unsafe fn GenericDifferenceTemporal_JSTemporalPlainDateTime(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: temporal_rs_Unit,
    handle: DirectHandle_JSTemporalPlainDateTime,
    other_obj: DirectHandle_Object,
    options: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalDuration {
    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle_JSTemporalPlainDateTime::new();
    if !ToTemporalGeneric_JSTemporalPlainDateTime(isolate, other_obj, method_name)
        .To_JSTemporalPlainDateTime(&raw mut other)
    {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: optional_Unit::new_nullopt_t(nullopt),
        smallest_unit: optional_Unit::new_nullopt_t(nullopt),
        rounding_mode: __Cr_optional_RoundingMode_e512e::new_nullopt_t(nullopt),
        increment: optional_u32::new_nullopt_t(nullopt),
    };
    let mut this_rust = JSTemporalPlainDateTime::wrapped_rust(handle.op_arrow().op_arrow().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust = JSTemporalPlainDateTime::wrapped_rust(other.op_arrow().op_arrow().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a RangeError exception.
    if Calendar::kind(PlainDateTime::calendar(CppGCManaged_PlainDateTime_Ptr::op_arrow(&raw mut this_rust))).to_Value()
        as i32
        != Calendar::kind(PlainDateTime::calendar(CppGCManaged_PlainDateTime_Ptr::op_arrow(&raw mut other_rust)))
            .to_Value() as i32
    {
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
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    if !Maybe_DifferenceSettings::To(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            optional_Unit::new_Unit_ref_0(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_PlainDateTime_Ptr::raw(&raw mut this_rust);
    operation.get::<unsafe fn(*mut result_c981, *const PlainDateTime, *const PlainDateTime, temporal_rs_DifferenceSettings), _>(this_1)(&raw mut diff, operation.adjust(this_1), CppGCManaged_PlainDateTime_Ptr::op_deref(&raw mut other_rust), settings);
    let _diff = rt::guard(&raw mut diff);
    ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut diff)
}

pub unsafe fn GenericDifferenceTemporal_JSTemporalPlainTime(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: temporal_rs_Unit,
    handle: DirectHandle_JSTemporalPlainTime,
    other_obj: DirectHandle_Object,
    options: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalDuration {
    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle_JSTemporalPlainTime::new();
    if !ToTemporalGeneric_JSTemporalPlainTime(isolate, other_obj, method_name).To_JSTemporalPlainTime(&raw mut other) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: optional_Unit::new_nullopt_t(nullopt),
        smallest_unit: optional_Unit::new_nullopt_t(nullopt),
        rounding_mode: __Cr_optional_RoundingMode_e512e::new_nullopt_t(nullopt),
        increment: optional_u32::new_nullopt_t(nullopt),
    };
    let mut this_rust = JSTemporalPlainTime::wrapped_rust(handle.op_arrow().op_arrow().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust = JSTemporalPlainTime::wrapped_rust(other.op_arrow().op_arrow().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    if !Maybe_DifferenceSettings::To(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            optional_Unit::new_Unit_ref_0(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_PlainTime_Ptr::raw(&raw mut this_rust);
    operation
        .get::<unsafe fn(*mut result_c981, *const PlainTime, *const PlainTime, temporal_rs_DifferenceSettings), _>(
            this_1,
        )(
        &raw mut diff, operation.adjust(this_1), CppGCManaged_PlainTime_Ptr::op_deref(&raw mut other_rust), settings
    );
    let _diff = rt::guard(&raw mut diff);
    ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut diff)
}

pub unsafe fn GenericDifferenceTemporal_JSTemporalPlainYearMonth(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: temporal_rs_Unit,
    handle: DirectHandle_JSTemporalPlainYearMonth,
    other_obj: DirectHandle_Object,
    options: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalDuration {
    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle_JSTemporalPlainYearMonth::new();
    if !ToTemporalGeneric_JSTemporalPlainYearMonth(isolate, other_obj, method_name)
        .To_JSTemporalPlainYearMonth(&raw mut other)
    {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: optional_Unit::new_nullopt_t(nullopt),
        smallest_unit: optional_Unit::new_nullopt_t(nullopt),
        rounding_mode: __Cr_optional_RoundingMode_e512e::new_nullopt_t(nullopt),
        increment: optional_u32::new_nullopt_t(nullopt),
    };
    let mut this_rust = JSTemporalPlainYearMonth::wrapped_rust(handle.op_arrow().op_arrow().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust = JSTemporalPlainYearMonth::wrapped_rust(other.op_arrow().op_arrow().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a RangeError exception.
    if Calendar::kind(PlainYearMonth::calendar(CppGCManaged_PlainYearMonth_Ptr::op_arrow(&raw mut this_rust)))
        .to_Value() as i32
        != Calendar::kind(PlainYearMonth::calendar(CppGCManaged_PlainYearMonth_Ptr::op_arrow(&raw mut other_rust)))
            .to_Value() as i32
    {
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
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    if !Maybe_DifferenceSettings::To(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            optional_Unit::new_Unit_ref_0(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_PlainYearMonth_Ptr::raw(&raw mut this_rust);
    operation.get::<unsafe fn(*mut result_c981, *const PlainYearMonth, *const PlainYearMonth, temporal_rs_DifferenceSettings), _>(this_1)(&raw mut diff, operation.adjust(this_1), CppGCManaged_PlainYearMonth_Ptr::op_deref(&raw mut other_rust), settings);
    let _diff = rt::guard(&raw mut diff);
    ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut diff)
}

pub unsafe fn GenericDifferenceTemporal_JSTemporalZonedDateTime_Provider(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: temporal_rs_Unit,
    handle: DirectHandle_JSTemporalZonedDateTime,
    other_obj: DirectHandle_Object,
    options: DirectHandle_Object,
    method_name: *const i8,
    provider: *const Provider,
) -> MaybeDirectHandle_JSTemporalDuration {
    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle_JSTemporalZonedDateTime::new();
    if !ToTemporalGeneric_JSTemporalZonedDateTime(isolate, other_obj, method_name)
        .To_JSTemporalZonedDateTime(&raw mut other)
    {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: optional_Unit::new_nullopt_t(nullopt),
        smallest_unit: optional_Unit::new_nullopt_t(nullopt),
        rounding_mode: __Cr_optional_RoundingMode_e512e::new_nullopt_t(nullopt),
        increment: optional_u32::new_nullopt_t(nullopt),
    };
    let mut this_rust = JSTemporalZonedDateTime::wrapped_rust(handle.op_arrow().op_arrow().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust = JSTemporalZonedDateTime::wrapped_rust(other.op_arrow().op_arrow().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a RangeError exception.
    if Calendar::kind(ZonedDateTime::calendar(CppGCManaged_ZonedDateTime_Ptr::op_arrow(&raw mut this_rust))).to_Value()
        as i32
        != Calendar::kind(ZonedDateTime::calendar(CppGCManaged_ZonedDateTime_Ptr::op_arrow(&raw mut other_rust)))
            .to_Value() as i32
    {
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
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    if !Maybe_DifferenceSettings::To(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            optional_Unit::new_Unit_ref_0(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
    }
    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_ZonedDateTime_Ptr::raw(&raw mut this_rust);
    operation.get::<unsafe fn(
        *mut result_c981,
        *const ZonedDateTime,
        *const ZonedDateTime,
        temporal_rs_DifferenceSettings,
        *const Provider,
    ), _>(this_1)(
        &raw mut diff,
        operation.adjust(this_1),
        CppGCManaged_ZonedDateTime_Ptr::op_deref(&raw mut other_rust),
        settings,
        provider,
    );
    let _diff = rt::guard(&raw mut diff);
    ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut diff)
}

// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtodate
// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtodatetime
// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtoyearmonth
// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtozoneddatetime
pub unsafe fn AddDurationToGeneric_b092(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle_JSTemporalPlainDate,
    temporal_duration_like: DirectHandle_Object,
    options_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainDate {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = DirectHandle_JSTemporalDuration::new();
    if !ToTemporalDuration(isolate, temporal_duration_like, method_name).To_JSTemporalDuration(&raw mut other_duration)
    {
        return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe_ArithmeticOverflow::To(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
    }
    let mut rust_object = JSTemporalPlainDate::wrapped_rust(temporal_js_type.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // Remaining steps handled in Rust.
    let mut added = rt::room!(result_ad16);
    let this_1 = CppGCManaged_PlainDate_Ptr::raw(&raw mut rust_object);
    operation.get::<unsafe fn(*mut result_ad16, *const PlainDate, *const Duration, usize), _>(this_1)(
        &raw mut added,
        operation.adjust(this_1),
        CppGCManaged_Duration_Ptr::op_deref(
            &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.op_arrow().op_arrow().op_arrow())).0,
        ),
        rt::same_bytes(optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow)),
    );
    let _added = rt::guard(&raw mut added);
    ConstructRustWrappingType_JSTemporalPlainDate(isolate, &raw mut added)
}

pub unsafe fn AddDurationToGeneric_62c2(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle_JSTemporalPlainDateTime,
    temporal_duration_like: DirectHandle_Object,
    options_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainDateTime {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = DirectHandle_JSTemporalDuration::new();
    if !ToTemporalDuration(isolate, temporal_duration_like, method_name).To_JSTemporalDuration(&raw mut other_duration)
    {
        return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe_ArithmeticOverflow::To(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
    }
    let mut rust_object = JSTemporalPlainDateTime::wrapped_rust(temporal_js_type.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // Remaining steps handled in Rust.
    let mut added = rt::room!(result_a930);
    let this_1 = CppGCManaged_PlainDateTime_Ptr::raw(&raw mut rust_object);
    operation.get::<unsafe fn(*mut result_a930, *const PlainDateTime, *const Duration, usize), _>(this_1)(
        &raw mut added,
        operation.adjust(this_1),
        CppGCManaged_Duration_Ptr::op_deref(
            &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.op_arrow().op_arrow().op_arrow())).0,
        ),
        rt::same_bytes(optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow)),
    );
    let _added = rt::guard(&raw mut added);
    ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, &raw mut added)
}

pub unsafe fn AddDurationToGeneric_6877(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle_JSTemporalPlainYearMonth,
    temporal_duration_like: DirectHandle_Object,
    options_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = DirectHandle_JSTemporalDuration::new();
    if !ToTemporalDuration(isolate, temporal_duration_like, method_name).To_JSTemporalDuration(&raw mut other_duration)
    {
        return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe_ArithmeticOverflow::To(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
    }
    let mut rust_object = JSTemporalPlainYearMonth::wrapped_rust(temporal_js_type.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // Remaining steps handled in Rust.
    let mut added = rt::room!(result_6482);
    let this_1 = CppGCManaged_PlainYearMonth_Ptr::raw(&raw mut rust_object);
    operation.get::<unsafe fn(*mut result_6482, *const PlainYearMonth, *const Duration, u32), _>(this_1)(
        &raw mut added,
        operation.adjust(this_1),
        CppGCManaged_Duration_Ptr::op_deref(
            &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.op_arrow().op_arrow().op_arrow())).0,
        ),
        rt::same_bytes(overflow),
    );
    let _added = rt::guard(&raw mut added);
    ConstructRustWrappingType_JSTemporalPlainYearMonth(isolate, &raw mut added)
}

pub unsafe fn AddDurationToGeneric_40bc(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle_JSTemporalZonedDateTime,
    temporal_duration_like: DirectHandle_Object,
    options_obj: DirectHandle_Object,
    method_name: *const i8,
    provider: *const Provider,
) -> MaybeDirectHandle_JSTemporalZonedDateTime {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = DirectHandle_JSTemporalDuration::new();
    if !ToTemporalDuration(isolate, temporal_duration_like, method_name).To_JSTemporalDuration(&raw mut other_duration)
    {
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe_ArithmeticOverflow::To(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    let mut rust_object = JSTemporalZonedDateTime::wrapped_rust(temporal_js_type.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // Remaining steps handled in Rust.
    let mut added = rt::room!(result_c9b7);
    let this_1 = CppGCManaged_ZonedDateTime_Ptr::raw(&raw mut rust_object);
    operation
        .get::<unsafe fn(*mut result_c9b7, *const ZonedDateTime, *const Duration, usize, *const Provider), _>(this_1)(
        &raw mut added,
        operation.adjust(this_1),
        CppGCManaged_Duration_Ptr::op_deref(
            &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.op_arrow().op_arrow().op_arrow())).0,
        ),
        rt::same_bytes(optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow)),
        provider,
    );
    let _added = rt::guard(&raw mut added);
    ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, &raw mut added)
}

// Helper for GenericWith: extract relevant options from options_obj, call
// .with() on Rust type.
//
// Steps 8 and later from
// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
pub unsafe fn GenericWithHelper_JSTemporalPlainDate_PartialDate(
    isolate: *mut Isolate,
    rust_object: *const CppGCManaged_PlainDate_Ptr,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainDate {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe_ArithmeticOverflow::To(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
    }
    let mut partial = temporal_rs_PartialDate::new();
    if !Maybe_PartialDate::To(&CombinedRecord::Regulate_PartialDate(fields, isolate, overflow), &raw mut partial) {
        return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t_1, result_ad16);
        PlainDate::with(
            t_1.p(),
            (*rust_object).op_arrow_const(),
            partial,
            optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
        );
        ConstructRustWrappingType_JSTemporalPlainDate(isolate, t_1.live())
    }
}

pub unsafe fn GenericWithHelper_8dd1(
    isolate: *mut Isolate,
    rust_object: *const CppGCManaged_PlainDateTime_Ptr,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainDateTime {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe_ArithmeticOverflow::To(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
    }
    let mut partial = temporal_rs_PartialDateTime::new();
    if !Maybe_PartialDateTime::To(
        &CombinedRecord::Regulate_PartialDateTime(fields, isolate, overflow),
        &raw mut partial,
    ) {
        return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t_1, result_a930);
        PlainDateTime::with(
            t_1.p(),
            (*rust_object).op_arrow_const(),
            partial,
            optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
        );
        ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, t_1.live())
    }
}

pub unsafe fn GenericWithHelper_8f34(
    isolate: *mut Isolate,
    rust_object: *const CppGCManaged_PlainMonthDay_Ptr,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe_ArithmeticOverflow::To(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
    }
    let mut partial = temporal_rs_PartialDate::new();
    if !Maybe_PartialDate::To(&CombinedRecord::Regulate_PartialDate(fields, isolate, overflow), &raw mut partial) {
        return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t_1, result_ed68);
        PlainMonthDay::with(
            t_1.p(),
            (*rust_object).op_arrow_const(),
            partial,
            optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
        );
        ConstructRustWrappingType_JSTemporalPlainMonthDay(isolate, t_1.live())
    }
}

pub unsafe fn GenericWithHelper_7620(
    isolate: *mut Isolate,
    rust_object: *const CppGCManaged_PlainYearMonth_Ptr,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe_ArithmeticOverflow::To(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
    }
    let mut partial = temporal_rs_PartialDate::new();
    if !Maybe_PartialDate::To(&CombinedRecord::Regulate_PartialDate(fields, isolate, overflow), &raw mut partial) {
        return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t_1, result_6482);
        PlainYearMonth::with(
            t_1.p(),
            (*rust_object).op_arrow_const(),
            partial,
            optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
        );
        ConstructRustWrappingType_JSTemporalPlainYearMonth(isolate, t_1.live())
    }
}

// ZonedDateTime needs to extract extra options
//
// Steps 19 and later in
// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
pub unsafe fn GenericWithHelper_ccba(
    isolate: *mut Isolate,
    rust_object: *const CppGCManaged_ZonedDateTime_Ptr,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalZonedDateTime {
    let mut disambiguation = temporal_rs_Disambiguation::new();
    let mut offset_option = temporal_rs_OffsetDisambiguation::new();
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe_Disambiguation::To(
        &GetTemporalDisambiguationOptionHandleUndefined(isolate, options_obj, method_name),
        &raw mut disambiguation,
    ) {
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    if !Maybe_OffsetDisambiguation::To(
        &GetTemporalOffsetOptionHandleUndefined(
            isolate,
            options_obj,
            temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Prefer),
            method_name,
        ),
        &raw mut offset_option,
    ) {
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    if !Maybe_ArithmeticOverflow::To(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    let mut partial = *kNullPartialZonedDateTime.p();
    if !Maybe_PartialZonedDateTime::To(
        &CombinedRecord::Regulate_PartialZonedDateTime(fields, isolate, overflow),
        &raw mut partial,
    ) {
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t_1, result_c9b7);
        ZonedDateTime::with_with_provider(
            t_1.p(),
            (*rust_object).op_arrow_const(),
            partial,
            optional_Disambiguation::new_Disambiguation_ref_0(disambiguation),
            optional_OffsetDisambiguation::new_OffsetDisambiguation_ref_0(offset_option),
            optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
            TimeZoneProvider(),
        );
        ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
//
// The function has comments for PlainDate, but the non-Rust-side code for the
// others is identical.
pub unsafe fn GenericWith_JSTemporalPlainDate_PartialDate(
    isolate: *mut Isolate,
    this_obj: DirectHandle_JSTemporalPlainDate,
    temporal_like_obj: DirectHandle_Object,
    options_obj: DirectHandle_Object,
    flags: CalendarFieldsFlags,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainDate {
    let mut is_partial: bool = false;
    if !Maybe_bool::To(&IsPartialTemporalObject(isolate, temporal_like_obj), &raw mut is_partial) {
        return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
    }
    if !is_partial {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_55(
                        Isolate::factory(isolate),
                        kWithNoPartial.p(),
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
        return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
    }
    // IsPartialTemporalObject only returns true for valid JSReceivers.
    let options_recvr = Cast_JSReceiver_Object_DirectHandle(temporal_like_obj, SourceLocation::CurrentIfDebug());
    let mut rust_object = JSTemporalPlainDate::wrapped_rust(this_obj.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind = Calendar::kind(PlainDate::calendar(CppGCManaged_PlainDate_Ptr::op_arrow(&raw mut rust_object)));
    rt::large!(fields, CombinedRecord);
    CombinedRecord::ctor(fields);
    let _fields = rt::guard(fields);
    if {
        rt::large_temp!(t_1, Maybe_CombinedRecord);
        PrepareCalendarFields(t_1.p(), isolate, kind, options_recvr, flags, required_fields::kPartial);
        !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
    } {
        return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
    }
    GenericWithHelper_JSTemporalPlainDate_PartialDate(isolate, &raw const rust_object, fields, options_obj, method_name)
}

pub unsafe fn GenericWith_ede6(
    isolate: *mut Isolate,
    this_obj: DirectHandle_JSTemporalPlainDateTime,
    temporal_like_obj: DirectHandle_Object,
    options_obj: DirectHandle_Object,
    flags: CalendarFieldsFlags,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainDateTime {
    let mut is_partial: bool = false;
    if !Maybe_bool::To(&IsPartialTemporalObject(isolate, temporal_like_obj), &raw mut is_partial) {
        return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
    }
    if !is_partial {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_55(
                        Isolate::factory(isolate),
                        kWithNoPartial.p(),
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
        return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
    }
    // IsPartialTemporalObject only returns true for valid JSReceivers.
    let options_recvr = Cast_JSReceiver_Object_DirectHandle(temporal_like_obj, SourceLocation::CurrentIfDebug());
    let mut rust_object = JSTemporalPlainDateTime::wrapped_rust(this_obj.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind = Calendar::kind(PlainDateTime::calendar(CppGCManaged_PlainDateTime_Ptr::op_arrow(&raw mut rust_object)));
    rt::large!(fields, CombinedRecord);
    CombinedRecord::ctor(fields);
    let _fields = rt::guard(fields);
    if {
        rt::large_temp!(t_1, Maybe_CombinedRecord);
        PrepareCalendarFields(t_1.p(), isolate, kind, options_recvr, flags, required_fields::kPartial);
        !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
    } {
        return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
    }
    GenericWithHelper_8dd1(isolate, &raw const rust_object, fields, options_obj, method_name)
}

pub unsafe fn GenericWith_99f6(
    isolate: *mut Isolate,
    this_obj: DirectHandle_JSTemporalPlainMonthDay,
    temporal_like_obj: DirectHandle_Object,
    options_obj: DirectHandle_Object,
    flags: CalendarFieldsFlags,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
    let mut is_partial: bool = false;
    if !Maybe_bool::To(&IsPartialTemporalObject(isolate, temporal_like_obj), &raw mut is_partial) {
        return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
    }
    if !is_partial {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_55(
                        Isolate::factory(isolate),
                        kWithNoPartial.p(),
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
        return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
    }
    // IsPartialTemporalObject only returns true for valid JSReceivers.
    let options_recvr = Cast_JSReceiver_Object_DirectHandle(temporal_like_obj, SourceLocation::CurrentIfDebug());
    let mut rust_object = JSTemporalPlainMonthDay::wrapped_rust(this_obj.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind = Calendar::kind(PlainMonthDay::calendar(CppGCManaged_PlainMonthDay_Ptr::op_arrow(&raw mut rust_object)));
    rt::large!(fields, CombinedRecord);
    CombinedRecord::ctor(fields);
    let _fields = rt::guard(fields);
    if {
        rt::large_temp!(t_1, Maybe_CombinedRecord);
        PrepareCalendarFields(t_1.p(), isolate, kind, options_recvr, flags, required_fields::kPartial);
        !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
    } {
        return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
    }
    GenericWithHelper_8f34(isolate, &raw const rust_object, fields, options_obj, method_name)
}

pub unsafe fn GenericWith_54ce(
    isolate: *mut Isolate,
    this_obj: DirectHandle_JSTemporalPlainYearMonth,
    temporal_like_obj: DirectHandle_Object,
    options_obj: DirectHandle_Object,
    flags: CalendarFieldsFlags,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
    let mut is_partial: bool = false;
    if !Maybe_bool::To(&IsPartialTemporalObject(isolate, temporal_like_obj), &raw mut is_partial) {
        return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
    }
    if !is_partial {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_55(
                        Isolate::factory(isolate),
                        kWithNoPartial.p(),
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
        return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
    }
    // IsPartialTemporalObject only returns true for valid JSReceivers.
    let options_recvr = Cast_JSReceiver_Object_DirectHandle(temporal_like_obj, SourceLocation::CurrentIfDebug());
    let mut rust_object = JSTemporalPlainYearMonth::wrapped_rust(this_obj.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind =
        Calendar::kind(PlainYearMonth::calendar(CppGCManaged_PlainYearMonth_Ptr::op_arrow(&raw mut rust_object)));
    rt::large!(fields, CombinedRecord);
    CombinedRecord::ctor(fields);
    let _fields = rt::guard(fields);
    if {
        rt::large_temp!(t_1, Maybe_CombinedRecord);
        PrepareCalendarFields(t_1.p(), isolate, kind, options_recvr, flags, required_fields::kPartial);
        !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
    } {
        return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
    }
    GenericWithHelper_7620(isolate, &raw const rust_object, fields, options_obj, method_name)
}

pub unsafe fn GenericWith_e48c(
    isolate: *mut Isolate,
    this_obj: DirectHandle_JSTemporalZonedDateTime,
    temporal_like_obj: DirectHandle_Object,
    options_obj: DirectHandle_Object,
    flags: CalendarFieldsFlags,
    method_name: *const i8,
) -> MaybeDirectHandle_JSTemporalZonedDateTime {
    let mut is_partial: bool = false;
    if !Maybe_bool::To(&IsPartialTemporalObject(isolate, temporal_like_obj), &raw mut is_partial) {
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    if !is_partial {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_55(
                        Isolate::factory(isolate),
                        kWithNoPartial.p(),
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
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    // IsPartialTemporalObject only returns true for valid JSReceivers.
    let options_recvr = Cast_JSReceiver_Object_DirectHandle(temporal_like_obj, SourceLocation::CurrentIfDebug());
    let mut rust_object = JSTemporalZonedDateTime::wrapped_rust(this_obj.op_arrow().op_arrow().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind = Calendar::kind(ZonedDateTime::calendar(CppGCManaged_ZonedDateTime_Ptr::op_arrow(&raw mut rust_object)));
    rt::large!(fields, CombinedRecord);
    CombinedRecord::ctor(fields);
    let _fields = rt::guard(fields);
    if {
        rt::large_temp!(t_1, Maybe_CombinedRecord);
        PrepareCalendarFields(t_1.p(), isolate, kind, options_recvr, flags, required_fields::kPartial);
        !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
    } {
        return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
    }
    GenericWithHelper_ccba(isolate, &raw const rust_object, fields, options_obj, method_name)
}

pub unsafe fn ToRustTimeZone(isolate: *mut Isolate, tz: string_view) -> Maybe_TimeZone {
    ExtractRustResult_TimeZone(isolate, &mut temporal_rs_TimeZone::try_from_str_with_provider(tz, TimeZoneProvider()))
}

impl JSTemporalDuration {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle_JSFunction,
        new_target: DirectHandle_HeapObject,
        years: DirectHandle_Object,
        months: DirectHandle_Object,
        weeks: DirectHandle_Object,
        days: DirectHandle_Object,
        hours: DirectHandle_Object,
        minutes: DirectHandle_Object,
        seconds: DirectHandle_Object,
        milliseconds: DirectHandle_Object,
        microseconds: DirectHandle_Object,
        nanoseconds: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Temporal.Duration".as_ptr(),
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
            return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
        }
        // 2. If years is undefined, let y be 0; else let y be
        // ? ToIntegerIfIntegral(years).
        let mut y: isize = 0;
        if !IsUndefined(years.op_deref()) {
            if !Maybe_isize::To(&ToIntegerTypeIfIntegral_isize(isolate, years), &raw mut y) {
                return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
            }
        }
        // 3. If months is undefined, let mo be 0; else let mo be
        // ? ToIntegerIfIntegral(months).
        let mut mo: isize = 0;
        if !IsUndefined(months.op_deref()) {
            if !Maybe_isize::To(&ToIntegerTypeIfIntegral_isize(isolate, months), &raw mut mo) {
                return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
            }
        }
        // 4. If weeks is undefined, let w be 0; else let w be
        // ? ToIntegerIfIntegral(weeks).
        let mut w: isize = 0;
        if !IsUndefined(weeks.op_deref()) {
            if !Maybe_isize::To(&ToIntegerTypeIfIntegral_isize(isolate, weeks), &raw mut w) {
                return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
            }
        }
        // 5. If days is undefined, let d be 0; else let d be
        // ? ToIntegerIfIntegral(days).
        let mut d: isize = 0;
        if !IsUndefined(days.op_deref()) {
            if !Maybe_isize::To(&ToIntegerTypeIfIntegral_isize(isolate, days), &raw mut d) {
                return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
            }
        }
        // 6. If hours is undefined, let h be 0; else let h be
        // ? ToIntegerIfIntegral(hours).
        let mut h: isize = 0;
        if !IsUndefined(hours.op_deref()) {
            if !Maybe_isize::To(&ToIntegerTypeIfIntegral_isize(isolate, hours), &raw mut h) {
                return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
            }
        }
        // 7. If minutes is undefined, let m be 0; else let m be
        // ? ToIntegerIfIntegral(minutes).
        let mut m: isize = 0;
        if !IsUndefined(minutes.op_deref()) {
            if !Maybe_isize::To(&ToIntegerTypeIfIntegral_isize(isolate, minutes), &raw mut m) {
                return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
            }
        }
        // 8. If seconds is undefined, let s be 0; else let s be
        // ? ToIntegerIfIntegral(seconds).
        let mut s: isize = 0;
        if !IsUndefined(seconds.op_deref()) {
            if !Maybe_isize::To(&ToIntegerTypeIfIntegral_isize(isolate, seconds), &raw mut s) {
                return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
            }
        }
        // 9. If milliseconds is undefined, let ms be 0; else let ms be
        // ? ToIntegerIfIntegral(milliseconds).
        let mut ms: isize = 0;
        if !IsUndefined(milliseconds.op_deref()) {
            if !Maybe_isize::To(&ToIntegerTypeIfIntegral_isize(isolate, milliseconds), &raw mut ms) {
                return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
            }
        }
        // 10. If microseconds is undefined, let mis be 0; else let mis be
        // ? ToIntegerIfIntegral(microseconds).
        let mut mis: f64 = 0.0;
        if !IsUndefined(microseconds.op_deref()) {
            if !Maybe_f64::To(&ToIntegerIfIntegral(isolate, microseconds), &raw mut mis) {
                return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
            }
        }
        // 11. If nanoseconds is undefined, let ns be 0; else let ns be
        // ? ToIntegerIfIntegral(nanoseconds).
        let mut ns: f64 = 0.0;
        if !IsUndefined(nanoseconds.op_deref()) {
            if !Maybe_f64::To(&ToIntegerIfIntegral(isolate, nanoseconds), &raw mut ns) {
                return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
            }
        }
        // 12. Return ?CreateTemporalDuration(y, mo, w, d, h, m, s, ms, mis, ns,
        // NewTarget).
        {
            rt::temp!(t_1, result_c981);
            Duration::create(t_1.p(), y, mo, w, d, h, m, s, ms, mis, ns);
            local_ConstructRustWrappingType_JSTemporalDuration_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_62a87(
                isolate,
                target,
                new_target,
                t_1.live(),
            )
        }
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.duration.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle_Object,
        two_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Smi {
        let mut one = DirectHandle_JSTemporalDuration::new();
        if !ToTemporalDuration(isolate, one_obj, JSTemporalDuration_Compare_method_name.p() as *const i8)
            .To_JSTemporalDuration(&raw mut one)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        let mut two = DirectHandle_JSTemporalDuration::new();
        if !ToTemporalDuration(isolate, two_obj, JSTemporalDuration_Compare_method_name.p() as *const i8)
            .To_JSTemporalDuration(&raw mut two)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        let mut relative_to = RelativeTo::new();
        let _relative_to = rt::guard(&raw mut relative_to);
        if !Maybe_RelativeTo::MoveTo(
            &mut rt::scoped(GetTemporalRelativeToOptionHandleUndefined(isolate, options_obj)).0,
            &raw mut relative_to,
        ) {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        let mut comparison: i8 = 0;
        if !Maybe_i8::To(
            &ExtractRustResult_i8(
                isolate,
                &mut Duration::compare_with_provider(
                    CppGCManaged_Duration_Ptr::op_arrow(
                        &mut rt::scoped(Self::wrapped_rust(one.op_arrow().op_arrow().op_arrow())).0,
                    ),
                    CppGCManaged_Duration_Ptr::op_deref(
                        &mut rt::scoped(Self::wrapped_rust(two.op_arrow().op_arrow().op_arrow())).0,
                    ),
                    RelativeTo::ToRust(&raw const relative_to),
                    TimeZoneProvider(),
                ),
            ),
            &raw mut comparison,
        ) {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        MaybeDirectHandle_Smi::new_Smi(direct_handle_Smi(Smi::FromInt(comparison as i32), isolate))
    }
}

pub static JSTemporalDuration_Compare_method_name: rt::Const<[i8; 26]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.compare"));

impl JSTemporalDuration {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.from
    pub unsafe fn From(isolate: *mut Isolate, item: DirectHandle_Object) -> MaybeDirectHandle_JSTemporalDuration {
        ToTemporalDuration(isolate, item, JSTemporalDuration_From_method_name.p() as *const i8)
    }
}

pub static JSTemporalDuration_From_method_name: rt::Const<[i8; 23]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.from"));

impl JSTemporalDuration {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.round
    pub unsafe fn Round(
        isolate: *mut Isolate,
        duration: DirectHandle_JSTemporalDuration,
        round_to_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        // (handled by type system)
        // 3. If roundTo is undefined, then
        if IsUndefined(round_to_obj.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_34(
                            Isolate::factory(isolate),
                            kRoundToMissing.p(),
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
            return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
        }
        let mut round_to = DirectHandle_JSReceiver::new();
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        if IsString(round_to_obj.op_deref()) {
            // a. Let paramString be roundTo.
            let param_string = Cast_String__Object_DirectHandle(round_to_obj, SourceLocation::CurrentIfDebug());
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = DirectHandle_JSReceiver::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
            rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, round_to, DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(param_string), Just_ShouldThrow_148(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(round_to_obj.op_deref()) {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_27(
                                Isolate::factory(isolate),
                                kRoundToMustBeObject.p(),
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
                return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
            }
            round_to = Cast_JSReceiver_Object_DirectHandle(round_to_obj, SourceLocation::CurrentIfDebug());
        }
        // 9. Let largestUnit be ? GetTemporalUnitValuedOption(roundTo, "largestUnit",
        // unset).
        let mut largest_unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::largestUnit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                default_value::kUnset,
                JSTemporalDuration_Round_method_name.p() as *const i8,
            ),
            &raw mut largest_unit,
        ) {
            return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
        }
        let mut relative_to = RelativeTo::new();
        let _relative_to = rt::guard(&raw mut relative_to);
        if !Maybe_RelativeTo::MoveTo(
            &mut rt::scoped(GetTemporalRelativeToOptionHandleUndefined(
                isolate,
                DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(round_to),
            ))
            .0,
            &raw mut relative_to,
        ) {
            return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
        }
        let mut rounding_increment: u32 = 0;
        if !Maybe_u32::To(&GetRoundingIncrementOption(isolate, round_to), &raw mut rounding_increment) {
            return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
        }
        // 14. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !v8_Maybe_RoundingMode_cbc18::To(
            &GetRoundingModeOption(
                isolate,
                round_to,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::HalfExpand),
                JSTemporalDuration_Round_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
        }
        // 15. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", unset).
        let mut smallest_unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                default_value::kUnset,
                JSTemporalDuration_Round_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
        }
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kDateTime,
            optional_Unit::new_nullopt_t(nullopt),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
        }
        let options = temporal_rs_RoundingOptions {
            largest_unit,
            smallest_unit,
            rounding_mode: __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(rounding_mode),
            increment: optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(rounding_increment),
        };
        let mut rounded = rt::room!(result_c981);
        Duration::round_with_provider(
            &raw mut rounded,
            CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            ),
            options,
            RelativeTo::ToRust(&raw const relative_to),
            TimeZoneProvider(),
        );
        let _rounded = rt::guard(&raw mut rounded);
        ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut rounded)
    }
}

pub static JSTemporalDuration_Round_method_name: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.round"));

impl JSTemporalDuration {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    pub unsafe fn Total(
        isolate: *mut Isolate,
        duration: DirectHandle_JSTemporalDuration,
        total_of_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Number {
        // 3. If totalOf is undefined, throw a TypeError exception.
        if IsUndefined(total_of_obj.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_33(
                            Isolate::factory(isolate),
                            c"Must specify a totalOf parameter".as_ptr() as *const [i8; 33],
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
            return MaybeDirectHandle_Number::new(kNullMaybe);
        }
        let mut total_of = DirectHandle_JSReceiver::new();
        let factory = Isolate::factory(isolate);
        // 4. If totalOf is a String, then
        if IsString(total_of_obj.op_deref()) {
            // a. Let paramString be totalOf.
            let param_string = Cast_String__Object_DirectHandle(total_of_obj, SourceLocation::CurrentIfDebug());
            // b. Set totalOf to ! OrdinaryObjectCreate(null).
            total_of = DirectHandle_JSReceiver::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
            rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, total_of, DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::unit_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(param_string), Just_ShouldThrow_148(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, total_of, factory->unit_string(), param_string, Just(kThrowOnError)) .FromJust()");
        } else {
            // a. Set totalOf to ? GetOptionsObject(totalOf).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(total_of_obj.op_deref()) {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_27(
                                Isolate::factory(isolate),
                                c"totalOf must be an object.".as_ptr() as *const [i8; 27],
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
                return MaybeDirectHandle_Number::new(kNullMaybe);
            }
            total_of = Cast_JSReceiver_Object_DirectHandle(total_of_obj, SourceLocation::CurrentIfDebug());
        }
        let mut relative_to = RelativeTo::new();
        let _relative_to = rt::guard(&raw mut relative_to);
        if !Maybe_RelativeTo::MoveTo(
            &mut rt::scoped(GetTemporalRelativeToOptionHandleUndefined(
                isolate,
                DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(total_of),
            ))
            .0,
            &raw mut relative_to,
        ) {
            return MaybeDirectHandle_Number::new(kNullMaybe);
        }
        // 10. Let unit be ? GetTemporalUnitValuedOption(totalOf, "unit", required).
        let mut unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                total_of,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                default_value::kRequired,
                JSTemporalDuration_Total_method_name.p() as *const i8,
            ),
            &raw mut unit,
        ) {
            return MaybeDirectHandle_Number::new(kNullMaybe);
        }
        if ValidateTemporalUnitValue(isolate, unit, unit_group::kDateTime, optional_Unit::new_nullopt_t(nullopt))
            .IsEmpty()
        {
            return MaybeDirectHandle_Number::new(kNullMaybe);
        }
        // Remaining steps handled in Rust
        let mut ret_ = 0.0f64;
        if !Maybe_f64::To(
            &ExtractRustResult_f64(
                isolate,
                &mut Duration::total_with_provider(
                    CppGCManaged_Duration_Ptr::op_arrow(
                        &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
                    ),
                    *optional_Unit::value(&raw mut unit),
                    RelativeTo::ToRust(&raw const relative_to),
                    TimeZoneProvider(),
                ),
            ),
            &raw mut ret_,
        ) {
            return MaybeDirectHandle_Number::new(kNullMaybe);
        }
        MaybeDirectHandle_Number::new_Number(FactoryBase_Factory::NewNumber_0(
            factory as *mut FactoryBase_Factory,
            ret_,
        ))
    }
}

pub static JSTemporalDuration_Total_method_name: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.total"));

impl JSTemporalDuration {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        duration: DirectHandle_JSTemporalDuration,
        temporal_duration_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        rt::large!(partial, temporal_rs_PartialDuration);
        temporal_rs_PartialDuration::ctor(partial);
        if !Maybe_PartialDuration::To(&ToTemporalPartialDurationRecord(isolate, temporal_duration_like), partial) {
            return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
        }
        if !(*partial).years.base.base.base.base.base.has_value() {
            (*partial).years = optional_isize::new_isize_0(Duration::years(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            )));
        }
        if !(*partial).months.base.base.base.base.base.has_value() {
            (*partial).months = optional_isize::new_isize_0(Duration::months(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            )));
        }
        if !(*partial).months.base.base.base.base.base.has_value() {
            (*partial).months = optional_isize::new_isize_0(Duration::months(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            )));
        }
        if !(*partial).weeks.base.base.base.base.base.has_value() {
            (*partial).weeks = optional_isize::new_isize_0(Duration::weeks(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            )));
        }
        if !(*partial).days.base.base.base.base.base.has_value() {
            (*partial).days = optional_isize::new_isize_0(Duration::days(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            )));
        }
        if !(*partial).hours.base.base.base.base.base.has_value() {
            (*partial).hours = optional_isize::new_isize_0(Duration::hours(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            )));
        }
        if !(*partial).minutes.base.base.base.base.base.has_value() {
            (*partial).minutes = optional_isize::new_isize_0(Duration::minutes(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            )));
        }
        if !(*partial).seconds.base.base.base.base.base.has_value() {
            (*partial).seconds = optional_isize::new_isize_0(Duration::seconds(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            )));
        }
        if !(*partial).milliseconds.base.base.base.base.base.has_value() {
            (*partial).milliseconds =
                optional_isize::new_isize_0(Duration::milliseconds(CppGCManaged_Duration_Ptr::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
                )));
        }
        if !(*partial).microseconds.base.base.base.base.base.has_value() {
            (*partial).microseconds =
                optional_f64::new_f64_0(Duration::microseconds(CppGCManaged_Duration_Ptr::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
                )));
        }
        if !(*partial).nanoseconds.base.base.base.base.base.has_value() {
            (*partial).nanoseconds =
                optional_f64::new_f64_0(Duration::nanoseconds(CppGCManaged_Duration_Ptr::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
                )));
        }
        {
            rt::temp!(t_1, result_c981);
            Duration::from_partial_duration(t_1.p(), *partial);
            ConstructRustWrappingType_JSTemporalDuration(isolate, t_1.live())
        }
    }

    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.sign
    pub unsafe fn Sign(isolate: *mut Isolate, duration: DirectHandle_JSTemporalDuration) -> MaybeDirectHandle_Smi {
        let sign = Duration::sign(CppGCManaged_Duration_Ptr::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
        ));
        MaybeDirectHandle_Smi::new_Smi(direct_handle_Smi(Smi::FromInt(sign.to_Value()), isolate))
    }

    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.blank
    pub unsafe fn Blank(isolate: *mut Isolate, duration: DirectHandle_JSTemporalDuration) -> MaybeDirectHandle_Oddball {
        MaybeDirectHandle_Oddball::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Duration::sign(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            ))
            .to_Value()
                == temporal_rs_Sign::Zero,
        ))
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.negated
    pub unsafe fn Negated(
        isolate: *mut Isolate,
        duration: DirectHandle_JSTemporalDuration,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        ConstructRustWrappingType_JSTemporalDuration_unique_ptr_Duration_ref(
            isolate,
            &mut rt::scoped(Duration::negated(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            )))
            .0,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.abs
    pub unsafe fn Abs(
        isolate: *mut Isolate,
        duration: DirectHandle_JSTemporalDuration,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        ConstructRustWrappingType_JSTemporalDuration_unique_ptr_Duration_ref(
            isolate,
            &mut rt::scoped(Duration::abs(CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            )))
            .0,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        duration: DirectHandle_JSTemporalDuration,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        let mut other_duration = DirectHandle_JSTemporalDuration::new();
        if !ToTemporalDuration(isolate, other, JSTemporalDuration_Add_method_name.p() as *const i8)
            .To_JSTemporalDuration(&raw mut other_duration)
        {
            return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
        }
        let mut result = rt::room!(result_c981);
        Duration::add(
            &raw mut result,
            CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_Duration_Ptr::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other_duration.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        let _result = rt::guard(&raw mut result);
        ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut result)
    }
}

pub static JSTemporalDuration_Add_method_name: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.add"));

impl JSTemporalDuration {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        duration: DirectHandle_JSTemporalDuration,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        let mut other_duration = DirectHandle_JSTemporalDuration::new();
        if !ToTemporalDuration(isolate, other, JSTemporalDuration_Subtract_method_name.p() as *const i8)
            .To_JSTemporalDuration(&raw mut other_duration)
        {
            return MaybeDirectHandle_JSTemporalDuration::new(kNullMaybe);
        }
        let mut result = rt::room!(result_c981);
        Duration::subtract(
            &raw mut result,
            CppGCManaged_Duration_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_Duration_Ptr::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other_duration.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        let _result = rt::guard(&raw mut result);
        ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut result)
    }
}

pub static JSTemporalDuration_Subtract_method_name: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.subtract"));

impl JSTemporalDuration {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        duration: DirectHandle_JSTemporalDuration,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalDuration_ToString_method_name.p() as *const i8)
            .To_JSReceiver(&raw mut options)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut digits = temporal_rs_Precision::new();
        if !Maybe_Precision::To(
            &GetTemporalFractionalSecondDigitsOption(
                isolate,
                options,
                JSTemporalDuration_ToString_method_name.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !v8_Maybe_RoundingMode_cbc18::To(
            &GetRoundingModeOption(
                isolate,
                options,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
                JSTemporalDuration_ToString_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                options,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                default_value::kUnset,
                JSTemporalDuration_ToString_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        if ValidateTemporalUnitValue(isolate, smallest_unit, unit_group::kTime, optional_Unit::new_nullopt_t(nullopt))
            .IsEmpty()
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 8-17 performed by Rust
        let rust_options = temporal_rs_ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(rounding_mode),
        };
        GenericTemporalToString_1aa5(
            isolate,
            duration,
            rt::MemberFn::new(
                Duration::to_string
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const Duration,
                        temporal_rs_ToStringRoundingOptions,
                    ),
            ),
            rust_options,
        )
    }
}

pub static JSTemporalDuration_ToString_method_name: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.toString"));

impl JSTemporalDuration {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tojson
    pub unsafe fn ToJSON(
        isolate: *mut Isolate,
        duration: DirectHandle_JSTemporalDuration,
    ) -> MaybeDirectHandle_String_ {
        GenericTemporalToString_1aa5(
            isolate,
            duration,
            rt::MemberFn::new(
                Duration::to_string
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const Duration,
                        temporal_rs_ToStringRoundingOptions,
                    ),
            ),
            *kToStringAuto.p(),
        )
    }

    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        duration: DirectHandle_JSTemporalDuration,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // https://tc39.es/proposal-temporal/#sup-temporal.duration.prototype.tolocalestring
        JSDurationFormat::TemporalToLocaleString(
            isolate,
            DirectHandle_JSReceiver::new_JSTemporalDuration(duration),
            locales,
            options,
        )
    }
}

impl JSTemporalPlainDate {
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle_JSFunction,
        new_target: DirectHandle_HeapObject,
        iso_year_obj: DirectHandle_Object,
        iso_month_obj: DirectHandle_Object,
        iso_day_obj: DirectHandle_Object,
        calendar_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDate {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Temporal.PlainDate".as_ptr(),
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
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        // 2. Let y be ? ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, iso_year_obj), &raw mut y) {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        // 3. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        // 4. Let d be ? ToIntegerWithTruncation(isoDay).
        let mut d: f64 = 0.0;
        if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, iso_day_obj), &raw mut d) {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        if !IsUndefined(calendar_like.op_deref()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !IsString(calendar_like.op_deref()) {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_25(
                                Isolate::factory(isolate),
                                kCalendarMustBeString.p(),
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
                return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
            }
            if !Maybe_AnyCalendarKind::To(
                &CanonicalizeCalendar(
                    isolate,
                    Cast_String__Object_DirectHandle(calendar_like, SourceLocation::CurrentIfDebug()),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
            }
        }
        // 8. If IsValidISODate(y, m, d) is false, throw a RangeError exception.
        if !IsValidIsoDate(y, m, d) {
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_18(
                            Isolate::factory(isolate),
                            kInvalidIsoDate.p(),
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
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        // These static_casts are fine to perform since IsValid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        let mut rust_object = rt::room!(result_ad16);
        PlainDate::try_new(&raw mut rust_object, rt::f64_to_i32(y), rt::f64_to_u8(m), rt::f64_to_u8(d), calendar);
        let _rust_object = rt::guard(&raw mut rust_object);
        local_ConstructRustWrappingType_JSTemporalPlainDate_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c118a(
            isolate,
            target,
            new_target,
            &raw mut rust_object,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle_Object,
        two_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Smi {
        let mut one = DirectHandle_JSTemporalPlainDate::new();
        if !ToTemporalDate(
            isolate,
            one_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainDate_Compare_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainDate(&raw mut one)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        let mut two = DirectHandle_JSTemporalPlainDate::new();
        if !ToTemporalDate(
            isolate,
            two_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainDate_Compare_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainDate(&raw mut two)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        MaybeDirectHandle_Smi::new_Smi(direct_handle_Smi(
            Smi::FromInt(PlainDate::compare(
                CppGCManaged_PlainDate_Ptr::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().op_arrow().op_arrow())).0,
                ),
                CppGCManaged_PlainDate_Ptr::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().op_arrow().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalPlainDate_Compare_method_name: rt::Const<[i8; 27]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.compare"));

impl JSTemporalPlainDate {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
        other_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Oddball {
        let mut other = DirectHandle_JSTemporalPlainDate::new();
        if !ToTemporalDate(
            isolate,
            other_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainDate_Equals_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainDate(&raw mut other)
        {
            return MaybeDirectHandle_Oddball::new(kNullMaybe);
        }
        let equals = PlainDate::equals(
            CppGCManaged_PlainDate_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(temporal_date.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_PlainDate_Ptr::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        MaybeDirectHandle_Oddball::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            equals,
        ))
    }
}

pub static JSTemporalPlainDate_Equals_method_name: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.equals"));

impl JSTemporalPlainDate {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainyearmonth
    pub unsafe fn ToPlainYearMonth(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
    ) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
        GenericToTemporalMethod_b01c(
            isolate,
            temporal_date,
            rt::MemberFn::new(PlainDate::to_plain_year_month as unsafe fn(*mut result_6482, *const PlainDate)),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainmonthday
    pub unsafe fn ToPlainMonthDay(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
    ) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
        GenericToTemporalMethod_b938(
            isolate,
            temporal_date,
            rt::MemberFn::new(PlainDate::to_plain_month_day as unsafe fn(*mut result_ed68, *const PlainDate)),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplaindatetime
    pub unsafe fn ToPlainDateTime(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
        temporal_time_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDateTime {
        // 3. Let time be ? ToTimeRecordOrMidnight(temporalTime).
        let mut maybe_time = CppGCManaged_PlainTime_Ptr::new();
        let _maybe_time = rt::guard(&raw mut maybe_time);
        let mut time_output = DirectHandle_JSTemporalPlainTime::new();
        if !Maybe_Ptr::MoveTo(
            &mut rt::scoped(ToTimeRecordOrMidnight(
                isolate,
                temporal_time_obj,
                &raw mut time_output,
                JSTemporalPlainDate_ToPlainDateTime_method_name.p() as *const i8,
            ))
            .0,
            &raw mut maybe_time,
        ) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // Rest of the steps handled in Rust.
        {
            rt::temp!(t_2, CppGCManaged_PlainDate_Ptr);
            rt::temp!(t_1, result_a930);
            PlainDate::to_plain_date_time(
                t_1.p(),
                CppGCManaged_PlainDate_Ptr::op_arrow({
                    *t_2.p() = Self::wrapped_rust(temporal_date.op_arrow().op_arrow().op_arrow());
                    t_2.live()
                }),
                CppGCManaged_PlainTime_Ptr::raw(&raw mut maybe_time),
            );
            ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, t_1.live())
        }
    }
}

pub static JSTemporalPlainDate_ToPlainDateTime_method_name: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.toPlainDateTime"));

impl JSTemporalPlainDate {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
        temporal_date_like_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDate {
        GenericWith_JSTemporalPlainDate_PartialDate(
            isolate,
            temporal_date,
            temporal_date_like_obj,
            options_obj,
            kAllDateFlags,
            JSTemporalPlainDate_With_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDate_With_method_name: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.with"));

impl JSTemporalPlainDate {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.withcalendar
    pub unsafe fn WithCalendar(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
        calendar_id: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDate {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = temporal_rs_AnyCalendarKind::new();
        if !Maybe_AnyCalendarKind::To(&ToTemporalCalendarIdentifier(isolate, calendar_id), &raw mut calendar_kind) {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(
            isolate,
            &mut rt::scoped(PlainDate::with_calendar(
                CppGCManaged_PlainDate_Ptr::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(temporal_date.op_arrow().op_arrow().op_arrow())).0,
                ),
                calendar_kind,
            ))
            .0,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tozoneddatetime
    pub unsafe fn ToZonedDateTime(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
        item_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        let mut time_zone = rt::room!(temporal_rs_TimeZone);
        let mut temporal_time_obj = DirectHandle_Object::new();
        // 3. If item is an Object, then
        if IsJSReceiver(item_obj.op_deref()) {
            let item = Cast_JSReceiver_Object_DirectHandle(item_obj, SourceLocation::CurrentIfDebug());
            // a. Let timeZoneLike be ? Get(item, "timeZone").
            let mut time_zone_like = DirectHandle_Object::new();
            if !JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                item,
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::timeZone_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut time_zone_like)
            {
                return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
            }
            // b. If timeZoneLike is undefined, then
            if IsUndefined(time_zone_like.op_deref()) {
                if !Maybe_TimeZone::MoveTo(
                    &mut ToTemporalTimeZoneIdentifier(
                        isolate,
                        DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(item),
                    ),
                    &raw mut time_zone,
                ) {
                    return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
                }
            } else {
                if !Maybe_TimeZone::MoveTo(
                    &mut ToTemporalTimeZoneIdentifier(isolate, time_zone_like),
                    &raw mut time_zone,
                ) {
                    return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
                }
                if !JSReceiver::GetProperty_DirectHandle_Name(
                    isolate,
                    item,
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::plainTime_string(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase_Factory)),
                )
                .To_Object_DirectHandle_Object_ptr(&raw mut temporal_time_obj)
                {
                    return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
                }
            }
        } else if !Maybe_TimeZone::MoveTo(&mut ToTemporalTimeZoneIdentifier(isolate, item_obj), &raw mut time_zone) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        let mut temporal_time = DirectHandle_JSTemporalPlainTime::new();
        let mut temporal_time_rust = CppGCManaged_PlainTime_Ptr::new();
        let _temporal_time_rust = rt::guard(&raw mut temporal_time_rust);
        // 5. If temporalTime is undefined, then
        if !(temporal_time_obj.is_null() || IsUndefined(temporal_time_obj.op_deref())) {
            if !ToTemporalTime(
                isolate,
                temporal_time_obj,
                MaybeDirectHandle_Object::new(),
                JSTemporalPlainDate_ToZonedDateTime_method_name.p() as *const i8,
            )
            .To_JSTemporalPlainTime(&raw mut temporal_time)
            {
                return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
            }
            CppGCManaged_PlainTime_Ptr::op_assign(
                &raw mut temporal_time_rust,
                &mut rt::scoped(JSTemporalPlainTime::wrapped_rust(temporal_time.op_arrow().op_arrow().op_arrow())).0,
            );
        }
        {
            rt::temp!(t_2, CppGCManaged_PlainDate_Ptr);
            rt::temp!(t_1, result_c9b7);
            PlainDate::to_zoned_date_time_with_provider(
                t_1.p(),
                CppGCManaged_PlainDate_Ptr::op_arrow({
                    *t_2.p() = Self::wrapped_rust(temporal_date.op_arrow().op_arrow().op_arrow());
                    t_2.live()
                }),
                time_zone,
                CppGCManaged_PlainTime_Ptr::raw(&raw mut temporal_time_rust),
                TimeZoneProvider(),
            );
            ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
        }
    }
}

pub static JSTemporalPlainDate_ToZonedDateTime_method_name: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.toZonedDateTime"));

impl JSTemporalPlainDate {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
        temporal_duration_like: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDate {
        // 3. Return ? AddDurationToDate(add, temporalDate, temporalDurationLike,
        // options).
        AddDurationToGeneric_b092(
            isolate,
            rt::MemberFn::new(
                PlainDate::add_plain as unsafe fn(*mut result_ad16, *const PlainDate, *const Duration, usize),
            ),
            temporal_date,
            temporal_duration_like,
            options_obj,
            JSTemporalPlainDate_Add_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDate_Add_method_name: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.add"));

impl JSTemporalPlainDate {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
        temporal_duration_like: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDate {
        // 3. Return ? AddDurationToDate(subtract, temporalDate, temporalDurationLike,
        // options).
        AddDurationToGeneric_b092(
            isolate,
            rt::MemberFn::new(
                PlainDate::subtract_plain as unsafe fn(*mut result_ad16, *const PlainDate, *const Duration, usize),
            ),
            temporal_date,
            temporal_duration_like,
            options_obj,
            JSTemporalPlainDate_Subtract_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDate_Subtract_method_name: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.subtract"));

impl JSTemporalPlainDate {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalPlainDate,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        GenericDifferenceTemporal_JSTemporalPlainDate(
            isolate,
            rt::MemberFn::new(
                PlainDate::until
                    as unsafe fn(*mut result_c981, *const PlainDate, *const PlainDate, temporal_rs_DifferenceSettings),
            ),
            unit_group::kDate,
            temporal_rs_Unit::new(temporal_rs_Unit::Day),
            handle,
            other,
            options,
            JSTemporalPlainDate_Until_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDate_Until_method_name: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.until"));

impl JSTemporalPlainDate {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalPlainDate,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        GenericDifferenceTemporal_JSTemporalPlainDate(
            isolate,
            rt::MemberFn::new(
                PlainDate::since
                    as unsafe fn(*mut result_c981, *const PlainDate, *const PlainDate, temporal_rs_DifferenceSettings),
            ),
            unit_group::kDate,
            temporal_rs_Unit::new(temporal_rs_Unit::Day),
            handle,
            other,
            options,
            JSTemporalPlainDate_Since_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDate_Since_method_name: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.since"));

impl JSTemporalPlainDate {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
    pub unsafe fn NowISO(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDate {
        let mut zdt = unique_ptr_ZonedDateTime::new_default_delete_ZonedDateTime_0();
        let _zdt = rt::guard(&raw mut zdt);
        if !Maybe_unique_ptr_ZonedDateTime::MoveTo(
            &mut rt::scoped(GenericTemporalNowISO(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(
            isolate,
            &mut rt::scoped(ZonedDateTime::to_plain_date(zdt.op_arrow())).0,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDate {
        ToTemporalDate(
            isolate,
            item_obj,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            JSTemporalPlainDate_From_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDate_From_method_name: rt::Const<[i8; 24]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.from"));

impl JSTemporalPlainDate {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalPlainDate_ToString_method_name.p() as *const i8)
            .To_JSReceiver(&raw mut options)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = temporal_rs_DisplayCalendar::new();
        if !Maybe_DisplayCalendar::To(
            &GetTemporalShowCalendarNameOption(
                isolate,
                options,
                JSTemporalPlainDate_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 5. Return TemporalDateToString(temporalDate, showCalendar).
        GenericTemporalToString_1fc9(
            isolate,
            temporal_date,
            rt::MemberFn::new(PlainDate::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainDate, u32)),
            show_calendar,
        )
    }
}

pub static JSTemporalPlainDate_ToString_method_name: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.toString"));

impl JSTemporalPlainDate {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tojson
    pub unsafe fn ToJSON(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
    ) -> MaybeDirectHandle_String_ {
        GenericTemporalToString_8343(
            isolate,
            temporal_date,
            rt::MemberFn::new(PlainDate::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainDate, u32)),
            temporal_rs_DisplayCalendar::Auto,
        )
    }

    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDate,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaindate.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle_JSReceiver::new_JSTemporalPlainDate(temporal_date),
            locales,
            options,
            js_date_time_format_required_option::kDate,
            js_date_time_format_defaults_option::kDate,
            c"Temporal.PlainDate.prototype.toLocaleString".as_ptr(),
        )
    }

    pub unsafe fn GetEpochMillisecondsForUtc(this: *mut Self, isolate: *mut Isolate) -> Maybe_isize {
        ExtractRustResult_isize(
            isolate,
            &mut PlainDate::epoch_ms_for_utc(CppGCManaged_PlainDate_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal-createtemporaldatetime
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle_JSFunction,
        new_target: DirectHandle_HeapObject,
        iso_year_obj: DirectHandle_Object,
        iso_month_obj: DirectHandle_Object,
        iso_day_obj: DirectHandle_Object,
        hour_obj: DirectHandle_Object,
        minute_obj: DirectHandle_Object,
        second_obj: DirectHandle_Object,
        millisecond_obj: DirectHandle_Object,
        microsecond_obj: DirectHandle_Object,
        nanosecond_obj: DirectHandle_Object,
        calendar_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDateTime {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Temporal.PlainDateTime".as_ptr(),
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
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // 2. Set isoYear to ?ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, iso_year_obj), &raw mut y) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // 3. Set isoMonth to ?ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // 4. Set isoDay to ?ToIntegerWithTruncation(isoDay).
        let mut d: f64 = 0.0;
        if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, iso_day_obj), &raw mut d) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // 5. If hour is undefined, set hour to 0; else set hour to ?
        // ToIntegerWithTruncation(hour).
        let mut hour: f64 = 0.0;
        if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, hour_obj), &raw mut hour) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // 6. If minute is undefined, set minute to 0; else set minute to ?
        // ToIntegerWithTruncation(minute).
        let mut minute: f64 = 0.0;
        if !IsUndefined(minute_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, minute_obj), &raw mut minute) {
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
        }
        // 7. If second is undefined, set second to 0; else set second to ?
        // ToIntegerWithTruncation(second).
        let mut second: f64 = 0.0;
        if !IsUndefined(second_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, second_obj), &raw mut second) {
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
        }
        // 8. If millisecond is undefined, set millisecond to 0; else set millisecond
        // to ? ToIntegerWithTruncation(millisecond).
        let mut millisecond: f64 = 0.0;
        if !IsUndefined(millisecond_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, millisecond_obj), &raw mut millisecond) {
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
        }
        let mut microsecond: f64 = 0.0;
        if !IsUndefined(microsecond_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, microsecond_obj), &raw mut microsecond) {
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
        }
        // 10. If nanosecond is undefined, set nanosecond to 0; else set nanosecond to
        // ? ToIntegerWithTruncation(nanosecond).
        let mut nanosecond: f64 = 0.0;
        if !IsUndefined(nanosecond_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, nanosecond_obj), &raw mut nanosecond) {
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
        }
        // 11. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        if !IsUndefined(calendar_like.op_deref()) {
            // 12. If calendar is not a String, throw a TypeError exception.
            if !IsString(calendar_like.op_deref()) {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_25(
                                Isolate::factory(isolate),
                                kCalendarMustBeString.p(),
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
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
            if !Maybe_AnyCalendarKind::To(
                &CanonicalizeCalendar(
                    isolate,
                    Cast_String__Object_DirectHandle(calendar_like, SourceLocation::CurrentIfDebug()),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
        }
        // 14. If IsValidISODate(isoYear, isoMonth, isoDay) is false, throw a
        // RangeError exception.
        if !IsValidIsoDate(y, m, d) {
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_18(
                            Isolate::factory(isolate),
                            kInvalidIsoDate.p(),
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
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // 16. If IsValidTime(hour, minute, second, millisecond, microsecond,
        // nanosecond) is false, throw a RangeError exception.
        if !IsValidTime(hour, minute, second, millisecond, microsecond, nanosecond) {
            let isolate___4 = isolate;
            Isolate::Throw(
                isolate___4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___4),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_13(
                            Isolate::factory(isolate),
                            kInvalidTime.p(),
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
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // These static_casts are fine to perform since IsValid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        let mut rust_object = rt::room!(result_a930);
        PlainDateTime::try_new(
            &raw mut rust_object,
            rt::f64_to_i32(y),
            rt::f64_to_u8(m),
            rt::f64_to_u8(d),
            rt::f64_to_u8(hour),
            rt::f64_to_u8(minute),
            rt::f64_to_u8(second),
            rt::f64_to_u16(millisecond),
            rt::f64_to_u16(microsecond),
            rt::f64_to_u16(nanosecond),
            calendar,
        );
        let _rust_object = rt::guard(&raw mut rust_object);
        local_ConstructRustWrappingType_JSTemporalPlainDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_44312(
            isolate,
            target,
            new_target,
            &raw mut rust_object,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDateTime {
        ToTemporalDateTime(
            isolate,
            item_obj,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            JSTemporalPlainDateTime_From_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDateTime_From_method_name: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.from"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle_Object,
        two_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Smi {
        let mut one = DirectHandle_JSTemporalPlainDateTime::new();
        if !ToTemporalDateTime(
            isolate,
            one_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainDateTime_Compare_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainDateTime(&raw mut one)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        let mut two = DirectHandle_JSTemporalPlainDateTime::new();
        if !ToTemporalDateTime(
            isolate,
            two_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainDateTime_Compare_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainDateTime(&raw mut two)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        MaybeDirectHandle_Smi::new_Smi(direct_handle_Smi(
            Smi::FromInt(PlainDateTime::compare(
                CppGCManaged_PlainDateTime_Ptr::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().op_arrow().op_arrow())).0,
                ),
                CppGCManaged_PlainDateTime_Ptr::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().op_arrow().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalPlainDateTime_Compare_method_name: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.compare"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
        other_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Oddball {
        let mut other = DirectHandle_JSTemporalPlainDateTime::new();
        if !ToTemporalDateTime(
            isolate,
            other_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainDateTime_Equals_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainDateTime(&raw mut other)
        {
            return MaybeDirectHandle_Oddball::new(kNullMaybe);
        }
        let equals = PlainDateTime::equals(
            CppGCManaged_PlainDateTime_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(date_time.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_PlainDateTime_Ptr::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        MaybeDirectHandle_Oddball::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            equals,
        ))
    }
}

pub static JSTemporalPlainDateTime_Equals_method_name: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.equals"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
        temporal_date_time_like_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDateTime {
        GenericWith_ede6(
            isolate,
            date_time,
            temporal_date_time_like_obj,
            options_obj,
            op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(kAllDateFlags, calendar_fields_flag::kTimeFields),
            JSTemporalPlainDateTime_With_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDateTime_With_method_name: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.with"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withcalendar
    pub unsafe fn WithCalendar(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalPlainDateTime,
        calendar_id: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDateTime {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = temporal_rs_AnyCalendarKind::new();
        if !Maybe_AnyCalendarKind::To(&ToTemporalCalendarIdentifier(isolate, calendar_id), &raw mut calendar_kind) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        ConstructRustWrappingType_JSTemporalPlainDateTime_unique_ptr_PlainDateTime_ref(
            isolate,
            &mut rt::scoped(PlainDateTime::with_calendar(
                CppGCManaged_PlainDateTime_Ptr::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(temporal_date.op_arrow().op_arrow().op_arrow())).0,
                ),
                calendar_kind,
            ))
            .0,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withplaintime
    pub unsafe fn WithPlainTime(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
        plain_time_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDateTime {
        // 3. Let time be ? ToTimeRecordOrMidnight(plainTimeLike).
        let mut maybe_time = CppGCManaged_PlainTime_Ptr::new();
        let _maybe_time = rt::guard(&raw mut maybe_time);
        let mut time_output = DirectHandle_JSTemporalPlainTime::new();
        if !Maybe_Ptr::MoveTo(
            &mut rt::scoped(ToTimeRecordOrMidnight(
                isolate,
                plain_time_like,
                &raw mut time_output,
                JSTemporalPlainDateTime_WithPlainTime_method_name.p() as *const i8,
            ))
            .0,
            &raw mut maybe_time,
        ) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // Rest of the steps handled in Rust.
        {
            rt::temp!(t_2, CppGCManaged_PlainDateTime_Ptr);
            rt::temp!(t_1, result_a930);
            PlainDateTime::with_time(
                t_1.p(),
                CppGCManaged_PlainDateTime_Ptr::op_arrow({
                    *t_2.p() = Self::wrapped_rust(date_time.op_arrow().op_arrow().op_arrow());
                    t_2.live()
                }),
                CppGCManaged_PlainTime_Ptr::raw(&raw mut maybe_time),
            );
            ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, t_1.live())
        }
    }
}

pub static JSTemporalPlainDateTime_WithPlainTime_method_name: rt::Const<[i8; 47]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.withPlainTime"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tozoneddatetime
    pub unsafe fn ToZonedDateTime(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
        temporal_time_zone_like: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(temporalTimeZoneLike).
        let mut time_zone = rt::room!(temporal_rs_TimeZone);
        if !Maybe_TimeZone::MoveTo(
            &mut ToTemporalTimeZoneIdentifier(isolate, temporal_time_zone_like),
            &raw mut time_zone,
        ) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        let mut disambiguation = temporal_rs_Disambiguation::new();
        if !Maybe_Disambiguation::To(
            &GetTemporalDisambiguationOptionHandleUndefined(
                isolate,
                options_obj,
                JSTemporalPlainDateTime_ToZonedDateTime_method_name.p() as *const i8,
            ),
            &raw mut disambiguation,
        ) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        {
            rt::temp!(t_2, CppGCManaged_PlainDateTime_Ptr);
            rt::temp!(t_1, result_c9b7);
            PlainDateTime::to_zoned_date_time_with_provider(
                t_1.p(),
                CppGCManaged_PlainDateTime_Ptr::op_arrow({
                    *t_2.p() = Self::wrapped_rust(date_time.op_arrow().op_arrow().op_arrow());
                    t_2.live()
                }),
                time_zone,
                disambiguation,
                TimeZoneProvider(),
            );
            ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
        }
    }
}

pub static JSTemporalPlainDateTime_ToZonedDateTime_method_name: rt::Const<[i8; 49]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.toZonedDateTime"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalPlainDateTime_ToString_method_name.p() as *const i8)
            .To_JSReceiver(&raw mut options)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = temporal_rs_DisplayCalendar::new();
        if !Maybe_DisplayCalendar::To(
            &GetTemporalShowCalendarNameOption(
                isolate,
                options,
                JSTemporalPlainDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 6. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).
        let mut digits = temporal_rs_Precision::new();
        if !Maybe_Precision::To(
            &GetTemporalFractionalSecondDigitsOption(
                isolate,
                options,
                JSTemporalPlainDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !v8_Maybe_RoundingMode_cbc18::To(
            &GetRoundingModeOption(
                isolate,
                options,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
                JSTemporalPlainDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut smallest_unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                options,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                default_value::kUnset,
                JSTemporalPlainDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        if ValidateTemporalUnitValue(isolate, smallest_unit, unit_group::kTime, optional_Unit::new_nullopt_t(nullopt))
            .IsEmpty()
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        let rust_options = temporal_rs_ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(rounding_mode),
        };
        GenericTemporalToString_3319(
            isolate,
            date_time,
            rt::MemberFn::new(
                PlainDateTime::to_ixdtf_string_plain
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const PlainDateTime,
                        temporal_rs_ToStringRoundingOptions,
                        u32,
                    ),
            ),
            rust_options,
            show_calendar,
        )
    }
}

pub static JSTemporalPlainDateTime_ToString_method_name: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.DateTime.prototype.toString"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tojson
    pub unsafe fn ToJSON(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
    ) -> MaybeDirectHandle_String_ {
        GenericTemporalToString_64f6(
            isolate,
            date_time,
            rt::MemberFn::new(
                PlainDateTime::to_ixdtf_string_plain
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const PlainDateTime,
                        temporal_rs_ToStringRoundingOptions,
                        u32,
                    ),
            ),
            *kToStringAuto.p(),
            temporal_rs_DisplayCalendar::Auto,
        )
    }

    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaindatetime.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle_JSReceiver::new_JSTemporalPlainDateTime(date_time),
            locales,
            options,
            js_date_time_format_required_option::kAny,
            js_date_time_format_defaults_option::kAll,
            c"Temporal.PlainDateTime.prototype.toLocaleString".as_ptr(),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
    pub unsafe fn NowISO(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDateTime {
        let mut zdt = unique_ptr_ZonedDateTime::new_default_delete_ZonedDateTime_0();
        let _zdt = rt::guard(&raw mut zdt);
        if !Maybe_unique_ptr_ZonedDateTime::MoveTo(
            &mut rt::scoped(GenericTemporalNowISO(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        ConstructRustWrappingType_JSTemporalPlainDateTime_unique_ptr_PlainDateTime_ref(
            isolate,
            &mut rt::scoped(ZonedDateTime::to_plain_datetime(zdt.op_arrow())).0,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.round
    pub unsafe fn Round(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
        round_to_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDateTime {
        // 3. If roundTo is undefined, then
        if IsUndefined(round_to_obj.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_34(
                            Isolate::factory(isolate),
                            kRoundToMissing.p(),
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
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        let mut round_to = DirectHandle_JSReceiver::new();
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        if IsString(round_to_obj.op_deref()) {
            // a. Let paramString be roundTo.
            let param_string = Cast_String__Object_DirectHandle(round_to_obj, SourceLocation::CurrentIfDebug());
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = DirectHandle_JSReceiver::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
            rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, round_to, DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(param_string), Just_ShouldThrow_148(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(round_to_obj.op_deref()) {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_27(
                                Isolate::factory(isolate),
                                kRoundToMustBeObject.p(),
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
                return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
            }
            round_to = Cast_JSReceiver_Object_DirectHandle(round_to_obj, SourceLocation::CurrentIfDebug());
        }
        let mut rounding_increment: u32 = 0;
        if !Maybe_u32::To(&GetRoundingIncrementOption(isolate, round_to), &raw mut rounding_increment) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !v8_Maybe_RoundingMode_cbc18::To(
            &GetRoundingModeOption(
                isolate,
                round_to,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::HalfExpand),
                JSTemporalPlainDateTime_Round_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                default_value::kRequired,
                JSTemporalPlainDateTime_Round_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kTime,
            optional_Unit::new_Value_0(temporal_rs_Unit::Day),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_JSTemporalPlainDateTime::new(kNullMaybe);
        }
        let options = temporal_rs_RoundingOptions {
            largest_unit: optional_Unit::new_nullopt_t(nullopt),
            smallest_unit,
            rounding_mode: __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(rounding_mode),
            increment: optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(rounding_increment),
        };
        let mut rounded = rt::room!(result_a930);
        PlainDateTime::round(
            &raw mut rounded,
            CppGCManaged_PlainDateTime_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(date_time.op_arrow().op_arrow().op_arrow())).0,
            ),
            options,
        );
        let _rounded = rt::guard(&raw mut rounded);
        ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, &raw mut rounded)
    }
}

pub static JSTemporalPlainDateTime_Round_method_name: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.round"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
        temporal_duration_like: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDateTime {
        // 3. Return ? AddDurationToDateTime(add, temporalDate, temporalDurationLike,
        // options).
        AddDurationToGeneric_62c2(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::add_plain as unsafe fn(*mut result_a930, *const PlainDateTime, *const Duration, usize),
            ),
            date_time,
            temporal_duration_like,
            options,
            JSTemporalPlainDateTime_Add_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDateTime_Add_method_name: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.add"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
        temporal_duration_like: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDateTime {
        // 3. Return ? AddDurationToDateTime(subtract, temporalDate,
        // temporalDurationLike, options).
        AddDurationToGeneric_62c2(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::subtract_plain
                    as unsafe fn(*mut result_a930, *const PlainDateTime, *const Duration, usize),
            ),
            date_time,
            temporal_duration_like,
            options,
            JSTemporalPlainDateTime_Subtract_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDateTime_Subtract_method_name: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.subtract"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalPlainDateTime,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        GenericDifferenceTemporal_JSTemporalPlainDateTime(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::until
                    as unsafe fn(
                        *mut result_c981,
                        *const PlainDateTime,
                        *const PlainDateTime,
                        temporal_rs_DifferenceSettings,
                    ),
            ),
            unit_group::kDateTime,
            temporal_rs_Unit::new(temporal_rs_Unit::Nanosecond),
            handle,
            other,
            options,
            JSTemporalPlainDateTime_Until_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDateTime_Until_method_name: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.until"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalPlainDateTime,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        GenericDifferenceTemporal_JSTemporalPlainDateTime(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::since
                    as unsafe fn(
                        *mut result_c981,
                        *const PlainDateTime,
                        *const PlainDateTime,
                        temporal_rs_DifferenceSettings,
                    ),
            ),
            unit_group::kDateTime,
            temporal_rs_Unit::new(temporal_rs_Unit::Nanosecond),
            handle,
            other,
            options,
            JSTemporalPlainDateTime_Since_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDateTime_Since_method_name: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.since"));

impl JSTemporalPlainDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaindate
    pub unsafe fn ToPlainDate(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
    ) -> MaybeDirectHandle_JSTemporalPlainDate {
        GenericToTemporalMethod_9b0b(
            isolate,
            date_time,
            rt::MemberFn::new(PlainDateTime::to_plain_date as unsafe fn(*const PlainDateTime) -> unique_ptr_PlainDate),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaintime
    pub unsafe fn ToPlainTime(
        isolate: *mut Isolate,
        date_time: DirectHandle_JSTemporalPlainDateTime,
    ) -> MaybeDirectHandle_JSTemporalPlainTime {
        GenericToTemporalMethod_1af7(
            isolate,
            date_time,
            rt::MemberFn::new(PlainDateTime::to_plain_time as unsafe fn(*const PlainDateTime) -> unique_ptr_PlainTime),
        )
    }

    pub unsafe fn GetEpochMillisecondsForUtc(this: *mut Self, isolate: *mut Isolate) -> Maybe_isize {
        ExtractRustResult_isize(
            isolate,
            &mut PlainDateTime::epoch_ms_for_utc(CppGCManaged_PlainDateTime_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl JSTemporalPlainMonthDay {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle_JSFunction,
        new_target: DirectHandle_HeapObject,
        iso_month_obj: DirectHandle_Object,
        iso_day_obj: DirectHandle_Object,
        calendar_like: DirectHandle_Object,
        reference_iso_year_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Temporal.PlainYearMonth".as_ptr(),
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
            return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
        }
        // 2. If referenceISOYear is undefined, then
        // a. Set referenceISOYear to 1𝔽.
        let mut reference_iso_year: f64 = 1972.0;
        // 3. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
        }
        // 4. Let d be ? ToIntegerWithTruncation(isoYear).
        let mut d: f64 = 0.0;
        if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, iso_day_obj), &raw mut d) {
            return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
        }
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        if !IsUndefined(calendar_like.op_deref()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !IsString(calendar_like.op_deref()) {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_25(
                                Isolate::factory(isolate),
                                kCalendarMustBeString.p(),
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
                return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
            }
            if !Maybe_AnyCalendarKind::To(
                &CanonicalizeCalendar(
                    isolate,
                    Cast_String__Object_DirectHandle(calendar_like, SourceLocation::CurrentIfDebug()),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
            }
        }
        if !IsUndefined(reference_iso_year_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, reference_iso_year_obj), &raw mut reference_iso_year) {
                return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
            }
        }
        // 9. If IsValidISODate(ref, m, d) is false, throw a RangeError exception.
        if !IsValidIsoDate(reference_iso_year, m, d) {
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_18(
                            Isolate::factory(isolate),
                            kInvalidIsoDate.p(),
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
            return MaybeDirectHandle_JSTemporalPlainMonthDay::new(kNullMaybe);
        }
        // These static_casts are fine to perform since IsValid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        let mut rust_object = rt::room!(result_ed68);
        PlainMonthDay::try_new_with_overflow(
            &raw mut rust_object,
            rt::f64_to_u8(m),
            rt::f64_to_u8(d),
            calendar,
            temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Reject),
            optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(rt::f64_to_i32(reference_iso_year)),
        );
        let _rust_object = rt::guard(&raw mut rust_object);
        local_ConstructRustWrappingType_JSTemporalPlainMonthDay_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_553f9(
            isolate,
            target,
            new_target,
            &raw mut rust_object,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
        ToTemporalMonthDay(
            isolate,
            item_obj,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            JSTemporalPlainMonthDay_From_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainMonthDay_From_method_name: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.PlainMonthDay.from"));

impl JSTemporalPlainMonthDay {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        month_day: DirectHandle_JSTemporalPlainMonthDay,
        other_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Oddball {
        let mut other = DirectHandle_JSTemporalPlainMonthDay::new();
        if !ToTemporalMonthDay(
            isolate,
            other_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainMonthDay_Equals_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainMonthDay(&raw mut other)
        {
            return MaybeDirectHandle_Oddball::new(kNullMaybe);
        }
        let equals = PlainMonthDay::equals(
            CppGCManaged_PlainMonthDay_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(month_day.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_PlainMonthDay_Ptr::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        MaybeDirectHandle_Oddball::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            equals,
        ))
    }
}

pub static JSTemporalPlainMonthDay_Equals_method_name: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainMonthDay.prototype.equals"));

impl JSTemporalPlainMonthDay {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        temporal_month_day: DirectHandle_JSTemporalPlainMonthDay,
        temporal_month_day_like_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainMonthDay {
        // 6. Let partialMonthDay be ? PrepareCalendarFields(calendar,
        // temporalMonthDayLike, « year, month, month-code, day », « », partial).
        GenericWith_99f6(
            isolate,
            temporal_month_day,
            temporal_month_day_like_obj,
            options_obj,
            op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(
                op_or(calendar_fields_flag::kYearFields, calendar_fields_flag::kMonthFields),
                calendar_fields_flag::kDay,
            ),
            JSTemporalPlainMonthDay_With_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainMonthDay_With_method_name: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.with"));

impl JSTemporalPlainMonthDay {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.toplaindate
    pub unsafe fn ToPlainDate(
        isolate: *mut Isolate,
        month_day: DirectHandle_JSTemporalPlainMonthDay,
        item_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDate {
        // 3. If item is not an Object, then
        if !IsJSReceiver(item_obj.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_33(
                            Isolate::factory(isolate),
                            kYearMustBeObject.p(),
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
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        let item = Cast_JSReceiver_Object_DirectHandle(item_obj, SourceLocation::CurrentIfDebug());
        // 4. Let calendar be monthDay.[[Calendar]].
        let calendar = Calendar::kind(PlainMonthDay::calendar(CppGCManaged_PlainMonthDay_Ptr::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(month_day.op_arrow().op_arrow().op_arrow())).0,
        )));
        rt::large!(fields, CombinedRecord);
        CombinedRecord::ctor(fields);
        let _fields = rt::guard(fields);
        if {
            rt::large_temp!(t_1, Maybe_CombinedRecord);
            PrepareCalendarFields(
                t_1.p(),
                isolate,
                calendar,
                item,
                CalendarFieldsFlags::new_CalendarFieldsFlag(calendar_fields_flag::kYearFields),
                required_fields::kNone,
            );
            !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
        } {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        let mut partial_date = *kNullPartialDate.p();
        if !Maybe_PartialDate::To(
            &CombinedRecord::Regulate_PartialDate(
                fields,
                isolate,
                temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Constrain),
            ),
            &raw mut partial_date,
        ) {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        {
            rt::temp!(t_3, CppGCManaged_PlainMonthDay_Ptr);
            rt::temp!(t_2, result_ad16);
            PlainMonthDay::to_plain_date(
                t_2.p(),
                CppGCManaged_PlainMonthDay_Ptr::op_arrow({
                    *t_3.p() = Self::wrapped_rust(month_day.op_arrow().op_arrow().op_arrow());
                    t_3.live()
                }),
                optional_PartialDate::new_PartialDate_ref_0(&raw mut partial_date),
            );
            ConstructRustWrappingType_JSTemporalPlainDate(isolate, t_2.live())
        }
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        month_day: DirectHandle_JSTemporalPlainMonthDay,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalPlainMonthDay_ToString_method_name.p() as *const i8)
            .To_JSReceiver(&raw mut options)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = temporal_rs_DisplayCalendar::new();
        if !Maybe_DisplayCalendar::To(
            &GetTemporalShowCalendarNameOption(
                isolate,
                options,
                JSTemporalPlainMonthDay_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 5. Return TemporalYearMonthToString(monthDay, showCalendar).
        GenericTemporalToString_2edc(
            isolate,
            month_day,
            rt::MemberFn::new(
                PlainMonthDay::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainMonthDay, u32),
            ),
            show_calendar,
        )
    }
}

pub static JSTemporalPlainMonthDay_ToString_method_name: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"Temporal.PlainMonthDay.prototype.toString"));

impl JSTemporalPlainMonthDay {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tojson
    pub unsafe fn ToJSON(
        isolate: *mut Isolate,
        month_day: DirectHandle_JSTemporalPlainMonthDay,
    ) -> MaybeDirectHandle_String_ {
        GenericTemporalToString_6644(
            isolate,
            month_day,
            rt::MemberFn::new(
                PlainMonthDay::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainMonthDay, u32),
            ),
            temporal_rs_DisplayCalendar::Auto,
        )
    }

    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        month_day: DirectHandle_JSTemporalPlainMonthDay,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // https://tc39.es/proposal-temporal/#sup-temporal.plainmonthday.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle_JSReceiver::new_JSTemporalPlainMonthDay(month_day),
            locales,
            options,
            js_date_time_format_required_option::kDate,
            js_date_time_format_defaults_option::kDate,
            c"Temporal.PlainMonthDay.prototype.toLocaleString".as_ptr(),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporalmonthday
    pub unsafe fn GetEpochMillisecondsForUtc(this: *mut Self, isolate: *mut Isolate) -> Maybe_isize {
        ExtractRustResult_isize(
            isolate,
            &mut PlainMonthDay::epoch_ms_for_utc(CppGCManaged_PlainMonthDay_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl JSTemporalPlainYearMonth {
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle_JSFunction,
        new_target: DirectHandle_HeapObject,
        iso_year_obj: DirectHandle_Object,
        iso_month_obj: DirectHandle_Object,
        calendar_like: DirectHandle_Object,
        reference_iso_day_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Temporal.PlainYearMonth".as_ptr(),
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
            return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
        }
        // 2. If referenceISODay is undefined, then
        // a. Set referenceISODay to 1𝔽.
        let mut reference_iso_day: f64 = 1.0;
        // 3. Let y be ? ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, iso_year_obj), &raw mut y) {
            return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
        }
        // 4. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
        }
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        if !IsUndefined(calendar_like.op_deref()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !IsString(calendar_like.op_deref()) {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_25(
                                Isolate::factory(isolate),
                                kCalendarMustBeString.p(),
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
                return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
            }
            if !Maybe_AnyCalendarKind::To(
                &CanonicalizeCalendar(
                    isolate,
                    Cast_String__Object_DirectHandle(calendar_like, SourceLocation::CurrentIfDebug()),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
            }
        }
        if !IsUndefined(reference_iso_day_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncation(isolate, reference_iso_day_obj), &raw mut reference_iso_day) {
                return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
            }
        }
        // 9. If IsValidISODate(y, m, ref) is false, throw a RangeError exception.
        if !IsValidIsoDate(y, m, reference_iso_day) {
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_18(
                            Isolate::factory(isolate),
                            kInvalidIsoDate.p(),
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
            return MaybeDirectHandle_JSTemporalPlainYearMonth::new(kNullMaybe);
        }
        // These static_casts are fine to perform since IsValid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        let mut rust_object = rt::room!(result_6482);
        PlainYearMonth::try_new_with_overflow(
            &raw mut rust_object,
            rt::f64_to_i32(y),
            rt::f64_to_u8(m),
            optional_u8::new_u8_0(rt::f64_to_u8(reference_iso_day)),
            calendar,
            temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Reject),
        );
        let _rust_object = rt::guard(&raw mut rust_object);
        local_ConstructRustWrappingType_JSTemporalPlainYearMonth_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_480bf(
            isolate,
            target,
            new_target,
            &raw mut rust_object,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
        ToTemporalYearMonth(
            isolate,
            item_obj,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            JSTemporalPlainYearMonth_From_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainYearMonth_From_method_name: rt::Const<[i8; 29]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.from"));

impl JSTemporalPlainYearMonth {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle_Object,
        two_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Smi {
        let mut one = DirectHandle_JSTemporalPlainYearMonth::new();
        if !ToTemporalYearMonth(
            isolate,
            one_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainYearMonth_Compare_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainYearMonth(&raw mut one)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        let mut two = DirectHandle_JSTemporalPlainYearMonth::new();
        if !ToTemporalYearMonth(
            isolate,
            two_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainYearMonth_Compare_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainYearMonth(&raw mut two)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        MaybeDirectHandle_Smi::new_Smi(direct_handle_Smi(
            Smi::FromInt(PlainYearMonth::compare(
                CppGCManaged_PlainYearMonth_Ptr::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().op_arrow().op_arrow())).0,
                ),
                CppGCManaged_PlainYearMonth_Ptr::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().op_arrow().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalPlainYearMonth_Compare_method_name: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.compare"));

impl JSTemporalPlainYearMonth {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        year_month: DirectHandle_JSTemporalPlainYearMonth,
        other_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Oddball {
        let mut other = DirectHandle_JSTemporalPlainYearMonth::new();
        if !ToTemporalYearMonth(
            isolate,
            other_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainYearMonth_Equals_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainYearMonth(&raw mut other)
        {
            return MaybeDirectHandle_Oddball::new(kNullMaybe);
        }
        let equals = PlainYearMonth::equals(
            CppGCManaged_PlainYearMonth_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(year_month.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_PlainYearMonth_Ptr::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        MaybeDirectHandle_Oddball::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            equals,
        ))
    }
}

pub static JSTemporalPlainYearMonth_Equals_method_name: rt::Const<[i8; 41]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.equals"));

impl JSTemporalPlainYearMonth {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        year_month: DirectHandle_JSTemporalPlainYearMonth,
        temporal_duration_like: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
        // 3. Return ? AddDurationToYearMonth(add, temporalDate, temporalDurationLike,
        // options).
        AddDurationToGeneric_6877(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::add_plain as unsafe fn(*mut result_6482, *const PlainYearMonth, *const Duration, u32),
            ),
            year_month,
            temporal_duration_like,
            options,
            JSTemporalPlainYearMonth_Add_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainYearMonth_Add_method_name: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.add"));

impl JSTemporalPlainYearMonth {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        year_month: DirectHandle_JSTemporalPlainYearMonth,
        temporal_duration_like: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
        // 3. Return ? AddDurationToYearMonth(subtract, temporalDate,
        // temporalDurationLike, options).
        AddDurationToGeneric_6877(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::subtract_plain
                    as unsafe fn(*mut result_6482, *const PlainYearMonth, *const Duration, u32),
            ),
            year_month,
            temporal_duration_like,
            options,
            JSTemporalPlainYearMonth_Subtract_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainYearMonth_Subtract_method_name: rt::Const<[i8; 43]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.subtract"));

impl JSTemporalPlainYearMonth {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalPlainYearMonth,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        // Uplifted from step 5 of DifferenceTemporalPlainYearMonth
        //
        // (Differ..YearMonth) 5. Let settings be
        // ? GetDifferenceSettings(operation, resolvedOptions, date, « week, day »,
        // month, year).
        GenericDifferenceTemporal_JSTemporalPlainYearMonth(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::until
                    as unsafe fn(
                        *mut result_c981,
                        *const PlainYearMonth,
                        *const PlainYearMonth,
                        temporal_rs_DifferenceSettings,
                    ),
            ),
            unit_group::kDate,
            temporal_rs_Unit::new(temporal_rs_Unit::Month),
            handle,
            other,
            options,
            JSTemporalPlainYearMonth_Until_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainYearMonth_Until_method_name: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.until"));

impl JSTemporalPlainYearMonth {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalPlainYearMonth,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        // Uplifted from step 5 of DifferenceTemporalPlainYearMonth
        //
        // (Differ..YearMonth) 5. Let settings be
        // ? GetDifferenceSettings(operation, resolvedOptions, date, « week, day »,
        // month, year).
        GenericDifferenceTemporal_JSTemporalPlainYearMonth(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::since
                    as unsafe fn(
                        *mut result_c981,
                        *const PlainYearMonth,
                        *const PlainYearMonth,
                        temporal_rs_DifferenceSettings,
                    ),
            ),
            unit_group::kDate,
            temporal_rs_Unit::new(temporal_rs_Unit::Month),
            handle,
            other,
            options,
            JSTemporalPlainYearMonth_Since_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainYearMonth_Since_method_name: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.since"));

impl JSTemporalPlainYearMonth {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        temporal_year_month: DirectHandle_JSTemporalPlainYearMonth,
        temporal_year_month_like_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainYearMonth {
        GenericWith_54ce(
            isolate,
            temporal_year_month,
            temporal_year_month_like_obj,
            options_obj,
            op_or(calendar_fields_flag::kYearFields, calendar_fields_flag::kMonthFields),
            JSTemporalPlainYearMonth_With_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainYearMonth_With_method_name: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.with"));

impl JSTemporalPlainYearMonth {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.toplaindate
    pub unsafe fn ToPlainDate(
        isolate: *mut Isolate,
        year_month: DirectHandle_JSTemporalPlainYearMonth,
        item_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainDate {
        // 3. If item is not an Object, then
        if !IsJSReceiver(item_obj.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_33(
                            Isolate::factory(isolate),
                            kYearMustBeObject.p(),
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
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        let item = Cast_JSReceiver_Object_DirectHandle(item_obj, SourceLocation::CurrentIfDebug());
        // 4. Let calendar be yearMonth.[[Calendar]].
        let calendar = Calendar::kind(PlainYearMonth::calendar(CppGCManaged_PlainYearMonth_Ptr::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(year_month.op_arrow().op_arrow().op_arrow())).0,
        )));
        rt::large!(fields, CombinedRecord);
        CombinedRecord::ctor(fields);
        let _fields = rt::guard(fields);
        if {
            rt::large_temp!(t_1, Maybe_CombinedRecord);
            PrepareCalendarFields(
                t_1.p(),
                isolate,
                calendar,
                item,
                CalendarFieldsFlags::new_CalendarFieldsFlag(calendar_fields_flag::kDay),
                required_fields::kNone,
            );
            !Maybe_CombinedRecord::MoveTo(t_1.live(), fields)
        } {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        let mut partial_date = *kNullPartialDate.p();
        if !Maybe_PartialDate::To(
            &CombinedRecord::Regulate_PartialDate(
                fields,
                isolate,
                temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Constrain),
            ),
            &raw mut partial_date,
        ) {
            return MaybeDirectHandle_JSTemporalPlainDate::new(kNullMaybe);
        }
        {
            rt::temp!(t_3, CppGCManaged_PlainYearMonth_Ptr);
            rt::temp!(t_2, result_ad16);
            PlainYearMonth::to_plain_date(
                t_2.p(),
                CppGCManaged_PlainYearMonth_Ptr::op_arrow({
                    *t_3.p() = Self::wrapped_rust(year_month.op_arrow().op_arrow().op_arrow());
                    t_3.live()
                }),
                optional_PartialDate::new_PartialDate_ref_0(&raw mut partial_date),
            );
            ConstructRustWrappingType_JSTemporalPlainDate(isolate, t_2.live())
        }
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        year_month: DirectHandle_JSTemporalPlainYearMonth,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalPlainYearMonth_ToString_method_name.p() as *const i8)
            .To_JSReceiver(&raw mut options)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = temporal_rs_DisplayCalendar::new();
        if !Maybe_DisplayCalendar::To(
            &GetTemporalShowCalendarNameOption(
                isolate,
                options,
                JSTemporalPlainYearMonth_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 5. Return TemporalYearMonthToString(yearMonth, showCalendar).
        GenericTemporalToString_5ad2(
            isolate,
            year_month,
            rt::MemberFn::new(
                PlainYearMonth::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainYearMonth, u32),
            ),
            show_calendar,
        )
    }
}

pub static JSTemporalPlainYearMonth_ToString_method_name: rt::Const<[i8; 43]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.toString"));

impl JSTemporalPlainYearMonth {
    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        year_month: DirectHandle_JSTemporalPlainYearMonth,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // https://tc39.es/proposal-temporal/#sup-temporal.plainyearmonth.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle_JSReceiver::new_JSTemporalPlainYearMonth(year_month),
            locales,
            options,
            js_date_time_format_required_option::kDate,
            js_date_time_format_defaults_option::kDate,
            c"Temporal.PlainYearMonth.prototype.toLocaleString".as_ptr(),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporalyearmonth
    pub unsafe fn GetEpochMillisecondsForUtc(this: *mut Self, isolate: *mut Isolate) -> Maybe_isize {
        ExtractRustResult_isize(
            isolate,
            &mut PlainYearMonth::epoch_ms_for_utc(CppGCManaged_PlainYearMonth_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tojson
    pub unsafe fn ToJSON(
        isolate: *mut Isolate,
        year_month: DirectHandle_JSTemporalPlainYearMonth,
    ) -> MaybeDirectHandle_String_ {
        GenericTemporalToString_60c8(
            isolate,
            year_month,
            rt::MemberFn::new(
                PlainYearMonth::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainYearMonth, u32),
            ),
            temporal_rs_DisplayCalendar::Auto,
        )
    }
}

impl JSTemporalPlainTime {
    // https://tc39.es/proposal-temporal/#sec-temporal-plaintime-constructor
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle_JSFunction,
        new_target: DirectHandle_HeapObject,
        hour_obj: DirectHandle_Object,
        minute_obj: DirectHandle_Object,
        second_obj: DirectHandle_Object,
        millisecond_obj: DirectHandle_Object,
        microsecond_obj: DirectHandle_Object,
        nanosecond_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainTime {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Temporal.PlainTime".as_ptr(),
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
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        // 2. If hour is undefined, set hour to 0; else set hour to ?
        // ToIntegerWithTruncation(hour).
        let mut hour: f64 = 0.0;
        if !IsUndefined(hour_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, hour_obj), &raw mut hour) {
                return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
            }
        }
        // 3. If minute is undefined, set minute to 0; else set minute to ?
        // ToIntegerWithTruncation(minute).
        let mut minute: f64 = 0.0;
        if !IsUndefined(minute_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, minute_obj), &raw mut minute) {
                return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
            }
        }
        // 4. If second is undefined, set second to 0; else set second to ?
        // ToIntegerWithTruncation(second).
        let mut second: f64 = 0.0;
        if !IsUndefined(second_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, second_obj), &raw mut second) {
                return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
            }
        }
        // 5. If millisecond is undefined, set millisecond to 0; else set millisecond
        // to ? ToIntegerWithTruncation(millisecond).
        let mut millisecond: f64 = 0.0;
        if !IsUndefined(millisecond_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, millisecond_obj), &raw mut millisecond) {
                return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
            }
        }
        let mut microsecond: f64 = 0.0;
        if !IsUndefined(microsecond_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, microsecond_obj), &raw mut microsecond) {
                return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
            }
        }
        let mut nanosecond: f64 = 0.0;
        if !IsUndefined(nanosecond_obj.op_deref()) {
            if !Maybe_f64::To(&ToIntegerWithTruncationOrZero(isolate, nanosecond_obj), &raw mut nanosecond) {
                return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
            }
        }
        // 8. If IsValidTime(hour, minute, second, millisecond, microsecond,
        // nanosecond) is false, throw a RangeError exception.
        if !IsValidTime(hour, minute, second, millisecond, microsecond, nanosecond) {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_13(
                            Isolate::factory(isolate),
                            kInvalidTime.p(),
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
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        // These static_casts are fine to perform since IsValid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code
        let mut rust_object = rt::room!(result_a136);
        PlainTime::try_new(
            &raw mut rust_object,
            rt::f64_to_u8(hour),
            rt::f64_to_u8(minute),
            rt::f64_to_u8(second),
            rt::f64_to_u16(millisecond),
            rt::f64_to_u16(microsecond),
            rt::f64_to_u16(nanosecond),
        );
        let _rust_object = rt::guard(&raw mut rust_object);
        local_ConstructRustWrappingType_JSTemporalPlainTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_5c2ab(
            isolate,
            target,
            new_target,
            &raw mut rust_object,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle_Object,
        two_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Smi {
        let mut one = DirectHandle_JSTemporalPlainTime::new();
        if !ToTemporalTime(
            isolate,
            one_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainTime_Compare_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainTime(&raw mut one)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        let mut two = DirectHandle_JSTemporalPlainTime::new();
        if !ToTemporalTime(
            isolate,
            two_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainTime_Compare_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainTime(&raw mut two)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        MaybeDirectHandle_Smi::new_Smi(direct_handle_Smi(
            Smi::FromInt(PlainTime::compare(
                CppGCManaged_PlainTime_Ptr::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().op_arrow().op_arrow())).0,
                ),
                CppGCManaged_PlainTime_Ptr::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().op_arrow().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalPlainTime_Compare_method_name: rt::Const<[i8; 27]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.compare"));

impl JSTemporalPlainTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        temporal_time: DirectHandle_JSTemporalPlainTime,
        other_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Oddball {
        // 3. Set other to ? ToTemporalTime(other).
        let mut other = DirectHandle_JSTemporalPlainTime::new();
        if !ToTemporalTime(
            isolate,
            other_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalPlainTime_Equals_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainTime(&raw mut other)
        {
            return MaybeDirectHandle_Oddball::new(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        let equals = PlainTime::equals(
            CppGCManaged_PlainTime_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(temporal_time.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_PlainTime_Ptr::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        MaybeDirectHandle_Oddball::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            equals,
        ))
    }
}

pub static JSTemporalPlainTime_Equals_method_name: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.equals"));

impl JSTemporalPlainTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.round
    pub unsafe fn Round(
        isolate: *mut Isolate,
        temporal_time: DirectHandle_JSTemporalPlainTime,
        round_to_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainTime {
        // 3. If roundTo is undefined, then
        if IsUndefined(round_to_obj.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_34(
                            Isolate::factory(isolate),
                            kRoundToMissing.p(),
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
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        let mut round_to = DirectHandle_JSReceiver::new();
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        if IsString(round_to_obj.op_deref()) {
            // a. Let paramString be roundTo.
            let param_string = Cast_String__Object_DirectHandle(round_to_obj, SourceLocation::CurrentIfDebug());
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = DirectHandle_JSReceiver::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
            rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, round_to, DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(param_string), Just_ShouldThrow_148(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(round_to_obj.op_deref()) {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_27(
                                Isolate::factory(isolate),
                                kRoundToMustBeObject.p(),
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
                return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
            }
            round_to = Cast_JSReceiver_Object_DirectHandle(round_to_obj, SourceLocation::CurrentIfDebug());
        }
        let mut rounding_increment: u32 = 0;
        if !Maybe_u32::To(&GetRoundingIncrementOption(isolate, round_to), &raw mut rounding_increment) {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !v8_Maybe_RoundingMode_cbc18::To(
            &GetRoundingModeOption(
                isolate,
                round_to,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::HalfExpand),
                JSTemporalPlainTime_Round_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(
                    factory as *mut FactoryBase_Factory,
                )),
                default_value::kRequired,
                JSTemporalPlainTime_Round_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        if ValidateTemporalUnitValue(isolate, smallest_unit, unit_group::kTime, optional_Unit::new_nullopt_t(nullopt))
            .IsEmpty()
        {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        let options = temporal_rs_RoundingOptions {
            largest_unit: optional_Unit::new_nullopt_t(nullopt),
            smallest_unit,
            rounding_mode: __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(rounding_mode),
            increment: optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(rounding_increment),
        };
        let mut rounded = rt::room!(result_a136);
        PlainTime::round(
            &raw mut rounded,
            CppGCManaged_PlainTime_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(temporal_time.op_arrow().op_arrow().op_arrow())).0,
            ),
            options,
        );
        let _rounded = rt::guard(&raw mut rounded);
        ConstructRustWrappingType_JSTemporalPlainTime(isolate, &raw mut rounded)
    }
}

pub static JSTemporalPlainTime_Round_method_name: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.round"));

impl JSTemporalPlainTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        temporal_time: DirectHandle_JSTemporalPlainTime,
        temporal_time_like_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainTime {
        // 3. If ? IsPartialTemporalObject(temporalTimeLike) is false, throw a
        // TypeError exception.
        let mut is_partial: bool = false;
        if !Maybe_bool::To(&IsPartialTemporalObject(isolate, temporal_time_like_obj), &raw mut is_partial) {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        if !is_partial {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_55(
                            Isolate::factory(isolate),
                            kWithNoPartial.p(),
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
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        // 4. Let partialTime be ? ToTemporalTimeRecord(temporalTimeLike, partial).
        let mut partial_time = TimeRecord::new();
        if !Maybe_TimeRecord::To(
            &ToTemporalTimeRecord(
                isolate,
                Cast_JSReceiver_Object_DirectHandle(temporal_time_like_obj, SourceLocation::CurrentIfDebug()),
                JSTemporalPlainTime_With_method_name.p() as *const i8,
                kPartial,
            ),
            &raw mut partial_time,
        ) {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        let mut overflow = temporal_rs_ArithmeticOverflow::new();
        if !Maybe_ArithmeticOverflow::To(
            &ToTemporalOverflowHandleUndefined(
                isolate,
                MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
                JSTemporalPlainTime_With_method_name.p() as *const i8,
            ),
            &raw mut overflow,
        ) {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        // 19. Let result be ? RegulateTime(hour, minute, second, millisecond,
        // microsecond, nanosecond, overflow).
        // *technically* this wants to use a full TimeRecord object with
        // all None fields filled from the PlainTime. However, we don't
        // actually need to do this: RegulateTime will ignore the None
        // fields and the Rust code below will handle the rest.
        let mut result = temporal_rs_PartialTime::new();
        if !Maybe_PartialTime::To(&TimeRecord::Regulate(&raw mut partial_time, isolate, overflow), &raw mut result) {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        // 20. Return ! CreateTemporalTime(result).
        {
            rt::temp!(t_2, CppGCManaged_PlainTime_Ptr);
            rt::temp!(t_1, result_a136);
            PlainTime::with(
                t_1.p(),
                CppGCManaged_PlainTime_Ptr::op_arrow({
                    *t_2.p() = Self::wrapped_rust(temporal_time.op_arrow().op_arrow().op_arrow());
                    t_2.live()
                }),
                result,
                optional_ArithmeticOverflow::new_ArithmeticOverflow_ref_0(overflow),
            );
            ConstructRustWrappingType_JSTemporalPlainTime(isolate, t_1.live())
        }
    }
}

pub static JSTemporalPlainTime_With_method_name: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.with"));

impl JSTemporalPlainTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
    pub unsafe fn NowISO(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainTime {
        let mut zdt = unique_ptr_ZonedDateTime::new_default_delete_ZonedDateTime_0();
        let _zdt = rt::guard(&raw mut zdt);
        if !Maybe_unique_ptr_ZonedDateTime::MoveTo(
            &mut rt::scoped(GenericTemporalNowISO(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        ConstructRustWrappingType_JSTemporalPlainTime_unique_ptr_PlainTime_ref(
            isolate,
            &mut rt::scoped(ZonedDateTime::to_plain_time(zdt.op_arrow())).0,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainTime {
        let mut item = DirectHandle_JSTemporalPlainTime::new();
        if !ToTemporalTime(
            isolate,
            item_obj,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            JSTemporalPlainTime_From_method_name.p() as *const i8,
        )
        .To_JSTemporalPlainTime(&raw mut item)
        {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        MaybeDirectHandle_JSTemporalPlainTime::new_JSTemporalPlainTime(item)
    }
}

pub static JSTemporalPlainTime_From_method_name: rt::Const<[i8; 24]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.from"));

impl JSTemporalPlainTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        temporal_time: DirectHandle_JSTemporalPlainTime,
        temporal_duration_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainTime {
        let mut other_duration = DirectHandle_JSTemporalDuration::new();
        if !ToTemporalDuration(isolate, temporal_duration_like, JSTemporalPlainTime_Add_method_name.p() as *const i8)
            .To_JSTemporalDuration(&raw mut other_duration)
        {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        let mut added = rt::room!(result_a136);
        PlainTime::add(
            &raw mut added,
            CppGCManaged_PlainTime_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(temporal_time.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_Duration_Ptr::op_deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        let _added = rt::guard(&raw mut added);
        ConstructRustWrappingType_JSTemporalPlainTime(isolate, &raw mut added)
    }
}

pub static JSTemporalPlainTime_Add_method_name: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.add"));

impl JSTemporalPlainTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        temporal_time: DirectHandle_JSTemporalPlainTime,
        temporal_duration_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalPlainTime {
        let mut other_duration = DirectHandle_JSTemporalDuration::new();
        if !ToTemporalDuration(
            isolate,
            temporal_duration_like,
            JSTemporalPlainTime_Subtract_method_name.p() as *const i8,
        )
        .To_JSTemporalDuration(&raw mut other_duration)
        {
            return MaybeDirectHandle_JSTemporalPlainTime::new(kNullMaybe);
        }
        let mut subtracted = rt::room!(result_a136);
        PlainTime::subtract(
            &raw mut subtracted,
            CppGCManaged_PlainTime_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(temporal_time.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_Duration_Ptr::op_deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        let _subtracted = rt::guard(&raw mut subtracted);
        ConstructRustWrappingType_JSTemporalPlainTime(isolate, &raw mut subtracted)
    }
}

pub static JSTemporalPlainTime_Subtract_method_name: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.subtract"));

impl JSTemporalPlainTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalPlainTime,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        GenericDifferenceTemporal_JSTemporalPlainTime(
            isolate,
            rt::MemberFn::new(
                PlainTime::until
                    as unsafe fn(*mut result_c981, *const PlainTime, *const PlainTime, temporal_rs_DifferenceSettings),
            ),
            unit_group::kTime,
            temporal_rs_Unit::new(temporal_rs_Unit::Nanosecond),
            handle,
            other,
            options,
            JSTemporalPlainTime_Until_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainTime_Until_method_name: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.until"));

impl JSTemporalPlainTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalPlainTime,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        GenericDifferenceTemporal_JSTemporalPlainTime(
            isolate,
            rt::MemberFn::new(
                PlainTime::since
                    as unsafe fn(*mut result_c981, *const PlainTime, *const PlainTime, temporal_rs_DifferenceSettings),
            ),
            unit_group::kTime,
            temporal_rs_Unit::new(temporal_rs_Unit::Nanosecond),
            handle,
            other,
            options,
            JSTemporalPlainTime_Since_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainTime_Since_method_name: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.since"));

impl JSTemporalPlainTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        temporal_time: DirectHandle_JSTemporalPlainTime,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalPlainTime_ToString_method_name.p() as *const i8)
            .To_JSReceiver(&raw mut options)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut digits = temporal_rs_Precision::new();
        if !Maybe_Precision::To(
            &GetTemporalFractionalSecondDigitsOption(
                isolate,
                options,
                JSTemporalPlainTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !v8_Maybe_RoundingMode_cbc18::To(
            &GetRoundingModeOption(
                isolate,
                options,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
                JSTemporalPlainTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                options,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                default_value::kUnset,
                JSTemporalPlainTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        if ValidateTemporalUnitValue(isolate, smallest_unit, unit_group::kTime, optional_Unit::new_nullopt_t(nullopt))
            .IsEmpty()
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 8-10 performed by Rust
        let rust_options = temporal_rs_ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(rounding_mode),
        };
        GenericTemporalToString_4620(
            isolate,
            temporal_time,
            rt::MemberFn::new(
                PlainTime::to_ixdtf_string
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const PlainTime,
                        temporal_rs_ToStringRoundingOptions,
                    ),
            ),
            rust_options,
        )
    }
}

pub static JSTemporalPlainTime_ToString_method_name: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.toString"));

impl JSTemporalPlainTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tojson
    pub unsafe fn ToJSON(
        isolate: *mut Isolate,
        temporal_time: DirectHandle_JSTemporalPlainTime,
    ) -> MaybeDirectHandle_String_ {
        GenericTemporalToString_4620(
            isolate,
            temporal_time,
            rt::MemberFn::new(
                PlainTime::to_ixdtf_string
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const PlainTime,
                        temporal_rs_ToStringRoundingOptions,
                    ),
            ),
            *kToStringAuto.p(),
        )
    }

    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        temporal_time: DirectHandle_JSTemporalPlainTime,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaintime.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle_JSReceiver::new_JSTemporalPlainTime(temporal_time),
            locales,
            options,
            js_date_time_format_required_option::kTime,
            js_date_time_format_defaults_option::kTime,
            c"Temporal.PlainTime.prototype.toLocaleString".as_ptr(),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaltime
    pub unsafe fn GetEpochMillisecondsForUtc(this: *mut Self, isolate: *mut Isolate) -> Maybe_isize {
        ExtractRustResult_isize(
            isolate,
            &mut PlainTime::epoch_ms_for_utc(CppGCManaged_PlainTime_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle_JSFunction,
        new_target: DirectHandle_HeapObject,
        epoch_nanoseconds_obj: DirectHandle_Object,
        time_zone_like: DirectHandle_Object,
        calendar_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        // 1. If NewTarget is undefined, throw a TypeError exception.
        if IsUndefined_Tagged_HeapObject(new_target.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Temporal.ZonedDateTime".as_ptr(),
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
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        // 2. Set epochNanoseconds to ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = DirectHandle_BigInt::new();
        if !BigInt::FromObject_DirectHandle(isolate, epoch_nanoseconds_obj).To_BigInt(&raw mut epoch_nanoseconds) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        // 3. If IsValidEpochNanoseconds(epochNanoseconds) is false, throw a
        // RangeError exception.
        let mut ns = rt::room!(temporal_rs_I128Nanoseconds);
        if !Maybe_I128Nanoseconds::To(&GetI128FromBigInt(isolate, epoch_nanoseconds), &raw mut ns) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        // 4. If timeZone is not a String, throw a TypeError exception.
        if !IsString(time_zone_like.op_deref()) {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_25(
                            Isolate::factory(isolate),
                            c"Time zone must be string".as_ptr() as *const [i8; 25],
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
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        let tz_str = Cast_String__Object_DirectHandle(time_zone_like, SourceLocation::CurrentIfDebug());
        let mut tz_stdstr = rt::room!(string);
        String_::ToStdString(&raw mut tz_stdstr, tz_str.op_arrow().op_arrow().op_arrow());
        let _tz_stdstr = rt::guard(&raw mut tz_stdstr);
        // 5. Let timeZoneParse be ? ParseTimeZoneIdentifier(timeZone).
        // 6. If timeZoneParse.[[OffsetMinutes]] is empty, then
        //   a. Let identifierRecord be
        //   GetAvailableNamedTimeZoneIdentifier(timeZoneParse.[[Name]]). b. If
        //   identifierRecord is empty, throw a RangeError exception. c. Set timeZone
        //   to identifierRecord.[[Identifier]].
        // 7. Else,
        //   a. Set timeZone to
        //   FormatOffsetTimeZoneIdentifier(timeZoneParse.[[OffsetMinutes]]).
        let mut time_zone = rt::room!(temporal_rs_TimeZone);
        if !Maybe_TimeZone::MoveTo(
            &mut ExtractRustResult_TimeZone(
                isolate,
                &mut temporal_rs_TimeZone::try_from_identifier_str_with_provider(
                    string::to_string_view(&raw const tz_stdstr),
                    TimeZoneProvider(),
                ),
            ),
            &raw mut time_zone,
        ) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        // 8. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        // We pre-parsed "iso8601" so we can do steps 9 and 10 in a branch
        if !IsUndefined(calendar_like.op_deref()) {
            // 9. If calendar is not a String, throw a TypeError exception.
            if !IsString(calendar_like.op_deref()) {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate___3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_25(
                                Isolate::factory(isolate),
                                kCalendarMustBeString.p(),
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
                return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
            }
            if !Maybe_AnyCalendarKind::To(
                &CanonicalizeCalendar(
                    isolate,
                    Cast_String__Object_DirectHandle(calendar_like, SourceLocation::CurrentIfDebug()),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle_JSTemporalZonedDateTime::new_NullMaybeHandleType(kNullMaybeHandle);
            }
        }
        // 11. Return ? CreateTemporalZonedDateTime(epochNanoseconds, timeZone,
        // calendar, NewTarget).
        {
            rt::temp!(t_1, result_c9b7);
            ZonedDateTime::try_new_with_provider(t_1.p(), ns, calendar, time_zone, TimeZoneProvider());
            local_ConstructRustWrappingType_JSTemporalZonedDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_4787d(isolate, target, new_target, t_1.live())
        }
    }

    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hoursinday
    pub unsafe fn HoursInDay(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
    ) -> MaybeDirectHandle_Number {
        let mut hours = 0.0f64;
        if !Maybe_f64::To(
            &ExtractRustResult_f64(
                isolate,
                &mut ZonedDateTime::hours_in_day_with_provider(
                    CppGCManaged_ZonedDateTime_Ptr::op_arrow(
                        &mut rt::scoped(Self::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow())).0,
                    ),
                    TimeZoneProvider(),
                ),
            ),
            &raw mut hours,
        ) {
            return MaybeDirectHandle_Number::new(kNullMaybe);
        }
        MaybeDirectHandle_Number::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            hours,
        ))
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        ToTemporalZonedDateTime(
            isolate,
            item_obj,
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(options_obj),
            JSTemporalZonedDateTime_From_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalZonedDateTime_From_method_name: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.from"));

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle_Object,
        two_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Smi {
        let mut one = DirectHandle_JSTemporalZonedDateTime::new();
        if !ToTemporalZonedDateTime(
            isolate,
            one_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalZonedDateTime_Compare_method_name.p() as *const i8,
        )
        .To_JSTemporalZonedDateTime(&raw mut one)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        let mut two = DirectHandle_JSTemporalZonedDateTime::new();
        if !ToTemporalZonedDateTime(
            isolate,
            two_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalZonedDateTime_Compare_method_name.p() as *const i8,
        )
        .To_JSTemporalZonedDateTime(&raw mut two)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        MaybeDirectHandle_Smi::new_Smi(direct_handle_Smi(
            Smi::FromInt(ZonedDateTime::compare_instant(
                CppGCManaged_ZonedDateTime_Ptr::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().op_arrow().op_arrow())).0,
                ),
                CppGCManaged_ZonedDateTime_Ptr::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().op_arrow().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalZonedDateTime_Compare_method_name: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.compare"));

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
        other_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Oddball {
        // 3. Set other to ? ToTemporalZonedDateTime(other).
        let mut other = DirectHandle_JSTemporalZonedDateTime::new();
        if !ToTemporalZonedDateTime(
            isolate,
            other_obj,
            MaybeDirectHandle_Object::new(),
            JSTemporalZonedDateTime_Equals_method_name.p() as *const i8,
        )
        .To_JSTemporalZonedDateTime(&raw mut other)
        {
            return MaybeDirectHandle_Oddball::new(kNullMaybe);
        }
        // Rest of the steps handled in Rust.
        let mut result = ZonedDateTime::equals_with_provider(
            CppGCManaged_ZonedDateTime_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_ZonedDateTime_Ptr::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().op_arrow().op_arrow())).0,
            ),
            TimeZoneProvider(),
        );
        let mut equals = false;
        if !Maybe_bool::To(&ExtractRustResult_bool(isolate, &raw mut result), &raw mut equals) {
            return MaybeDirectHandle_Oddball::new(kNullMaybe);
        }
        MaybeDirectHandle_Oddball::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            equals,
        ))
    }
}

pub static JSTemporalZonedDateTime_Equals_method_name: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.equals"));

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
        temporal_zoned_date_time_like_obj: DirectHandle_Object,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        GenericWith_e48c(
            isolate,
            zoned_date_time,
            temporal_zoned_date_time_like_obj,
            options_obj,
            op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(
                op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(kAllDateFlags, calendar_fields_flag::kTimeFields),
                calendar_fields_flag::kOffset,
            ),
            JSTemporalZonedDateTime_With_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalZonedDateTime_With_method_name: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.with"));

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withcalendar
    pub unsafe fn WithCalendar(
        isolate: *mut Isolate,
        temporal_date: DirectHandle_JSTemporalZonedDateTime,
        calendar_id: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = temporal_rs_AnyCalendarKind::new();
        if !Maybe_AnyCalendarKind::To(&ToTemporalCalendarIdentifier(isolate, calendar_id), &raw mut calendar_kind) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        ConstructRustWrappingType_JSTemporalZonedDateTime_unique_ptr_ZonedDateTime_ref(
            isolate,
            &mut rt::scoped(ZonedDateTime::with_calendar(
                CppGCManaged_ZonedDateTime_Ptr::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(temporal_date.op_arrow().op_arrow().op_arrow())).0,
                ),
                calendar_kind,
            ))
            .0,
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withplaintime
    pub unsafe fn WithPlainTime(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
        plain_time_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        let mut plain_time_obj = DirectHandle_JSTemporalPlainTime::new();
        let mut plain_time = CppGCManaged_PlainTime_Ptr::new();
        let _plain_time = rt::guard(&raw mut plain_time);
        // 6. If plainTimeLike is undefined, then
        if !IsUndefined(plain_time_like.op_deref()) {
            if !ToTemporalTime(
                isolate,
                plain_time_like,
                MaybeDirectHandle_Object::new(),
                JSTemporalZonedDateTime_WithPlainTime_method_name.p() as *const i8,
            )
            .To_JSTemporalPlainTime(&raw mut plain_time_obj)
            {
                return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
            }
            CppGCManaged_PlainTime_Ptr::op_assign(
                &raw mut plain_time,
                &mut rt::scoped(JSTemporalPlainTime::wrapped_rust(plain_time_obj.op_arrow().op_arrow().op_arrow())).0,
            );
        }
        {
            rt::temp!(t_2, CppGCManaged_ZonedDateTime_Ptr);
            rt::temp!(t_1, result_c9b7);
            ZonedDateTime::with_plain_time_and_provider(
                t_1.p(),
                CppGCManaged_ZonedDateTime_Ptr::op_arrow({
                    *t_2.p() = Self::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow());
                    t_2.live()
                }),
                CppGCManaged_PlainTime_Ptr::raw(&raw mut plain_time),
                TimeZoneProvider(),
            );
            ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
        }
    }
}

pub static JSTemporalZonedDateTime_WithPlainTime_method_name: rt::Const<[i8; 47]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.withPlainTime"));

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withtimezone
    pub unsafe fn WithTimeZone(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
        time_zone_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(timeZoneLike).
        let mut time_zone = rt::room!(temporal_rs_TimeZone);
        if !Maybe_TimeZone::MoveTo(&mut ToTemporalTimeZoneIdentifier(isolate, time_zone_like), &raw mut time_zone) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        // 4. Return ! CreateTemporalZonedDateTime(zonedDateTime.[[EpochNanoseconds]],
        // timeZone, zonedDateTime.[[Calendar]]).
        {
            rt::temp!(t_2, CppGCManaged_ZonedDateTime_Ptr);
            rt::temp!(t_1, result_c9b7);
            ZonedDateTime::with_timezone_with_provider(
                t_1.p(),
                CppGCManaged_ZonedDateTime_Ptr::op_arrow({
                    *t_2.p() = Self::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow());
                    t_2.live()
                }),
                time_zone,
                TimeZoneProvider(),
            );
            ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
        }
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalZonedDateTime_ToString_method_name.p() as *const i8)
            .To_JSReceiver(&raw mut options)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = temporal_rs_DisplayCalendar::new();
        if !Maybe_DisplayCalendar::To(
            &GetTemporalShowCalendarNameOption(
                isolate,
                options,
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 6. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).
        let mut digits = temporal_rs_Precision::new();
        if !Maybe_Precision::To(
            &GetTemporalFractionalSecondDigitsOption(
                isolate,
                options,
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let showOffset be ? GetTemporalShowOffsetOption(resolvedOptions)..
        let mut show_offset = temporal_rs_DisplayOffset::new();
        if !Maybe_DisplayOffset::To(
            &GetTemporalShowOffsetOption(
                isolate,
                options,
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_offset,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !v8_Maybe_RoundingMode_cbc18::To(
            &GetRoundingModeOption(
                isolate,
                options,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                options,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                default_value::kUnset,
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 10. Let showTimeZone be
        // ? GetTemporalShowTimeZoneNameOption(resolvedOptions).
        let mut show_tz = temporal_rs_DisplayTimeZone::new();
        if !Maybe_DisplayTimeZone::To(
            &GetTemporalShowTimeZoneNameOption(
                isolate,
                options,
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_tz,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        if ValidateTemporalUnitValue(isolate, smallest_unit, unit_group::kTime, optional_Unit::new_nullopt_t(nullopt))
            .IsEmpty()
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 12. If smallestUnit is hour, throw a RangeError exception.
        if op_eq_Unit_Value_0(&raw const smallest_unit, &temporal_rs_Unit::Hour) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_29(
                            Isolate::factory(isolate),
                            c"smallestUnit cannot be Hour.".as_ptr() as *const [i8; 29],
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
        // Rest of the steps handled in Rust
        let rust_options = temporal_rs_ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(rounding_mode),
        };
        GenericTemporalToString_88e3(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_ixdtf_string_with_provider_plain
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const ZonedDateTime,
                        u32,
                        u32,
                        u32,
                        temporal_rs_ToStringRoundingOptions,
                        *const Provider,
                    ),
            ),
            show_offset,
            show_tz,
            show_calendar,
            rust_options,
            ref__Provider(TimeZoneProvider()),
        )
    }
}

pub static JSTemporalZonedDateTime_ToString_method_name: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.toString"));

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tojson
    pub unsafe fn ToJSON(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
    ) -> MaybeDirectHandle_String_ {
        GenericTemporalToString_e001(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_ixdtf_string_with_provider_plain
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const ZonedDateTime,
                        u32,
                        u32,
                        u32,
                        temporal_rs_ToStringRoundingOptions,
                        *const Provider,
                    ),
            ),
            temporal_rs_DisplayOffset::Auto,
            temporal_rs_DisplayTimeZone::Auto,
            temporal_rs_DisplayCalendar::Auto,
            *kToStringAuto.p(),
            ref__Provider(TimeZoneProvider()),
        )
    }

    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // https://tc39.es/proposal-temporal/#sub-temporal.zoneddatetime.prototype.tolocalestring
        JSDateTimeFormat::TemporalZonedDateTimeToLocaleString(
            isolate,
            DirectHandle_JSReceiver::new_JSTemporalZonedDateTime(zoned_date_time),
            locales,
            options,
            c"Temporal.ZonedDateTime.prototype.toLocaleString".as_ptr(),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
    pub unsafe fn NowISO(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        let mut zdt = unique_ptr_ZonedDateTime::new_default_delete_ZonedDateTime_0();
        let _zdt = rt::guard(&raw mut zdt);
        if !Maybe_unique_ptr_ZonedDateTime::MoveTo(
            &mut rt::scoped(GenericTemporalNowISO(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        ConstructRustWrappingType_JSTemporalZonedDateTime_unique_ptr_ZonedDateTime_ref(isolate, &raw mut zdt)
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.round
    pub unsafe fn Round(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
        round_to_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        // 3. If roundTo is undefined, then
        if IsUndefined(round_to_obj.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_34(
                            Isolate::factory(isolate),
                            kRoundToMissing.p(),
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
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        let mut round_to = DirectHandle_JSReceiver::new();
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        if IsString(round_to_obj.op_deref()) {
            // a. Let paramString be roundTo.
            let param_string = Cast_String__Object_DirectHandle(round_to_obj, SourceLocation::CurrentIfDebug());
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = DirectHandle_JSReceiver::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
            rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, round_to, DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(param_string), Just_ShouldThrow_148(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(round_to_obj.op_deref()) {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_27(
                                Isolate::factory(isolate),
                                kRoundToMustBeObject.p(),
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
                return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
            }
            round_to = Cast_JSReceiver_Object_DirectHandle(round_to_obj, SourceLocation::CurrentIfDebug());
        }
        let mut rounding_increment: u32 = 0;
        if !Maybe_u32::To(&GetRoundingIncrementOption(isolate, round_to), &raw mut rounding_increment) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !v8_Maybe_RoundingMode_cbc18::To(
            &GetRoundingModeOption(
                isolate,
                round_to,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::HalfExpand),
                JSTemporalZonedDateTime_Round_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                default_value::kRequired,
                JSTemporalZonedDateTime_Round_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kTime,
            optional_Unit::new_Value_0(temporal_rs_Unit::Day),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        let options = temporal_rs_RoundingOptions {
            largest_unit: optional_Unit::new_nullopt_t(nullopt),
            smallest_unit,
            rounding_mode: __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(rounding_mode),
            increment: optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(rounding_increment),
        };
        let mut rounded = rt::room!(result_c9b7);
        ZonedDateTime::round_with_provider(
            &raw mut rounded,
            CppGCManaged_ZonedDateTime_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow())).0,
            ),
            options,
            TimeZoneProvider(),
        );
        let _rounded = rt::guard(&raw mut rounded);
        ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, &raw mut rounded)
    }
}

pub static JSTemporalZonedDateTime_Round_method_name: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.round"));

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
        temporal_duration_like: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        // 3. Return ? AddDurationToZonedDateTime(add, temporalDate,
        // temporalDurationLike, options).
        AddDurationToGeneric_40bc(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::add_with_provider_plain
                    as unsafe fn(*mut result_c9b7, *const ZonedDateTime, *const Duration, usize, *const Provider),
            ),
            zoned_date_time,
            temporal_duration_like,
            options,
            JSTemporalZonedDateTime_Add_method_name.p() as *const i8,
            TimeZoneProvider(),
        )
    }
}

pub static JSTemporalZonedDateTime_Add_method_name: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.add"));

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
        temporal_duration_like: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        // 3. Return ? AddDurationToZonedDateTime(subtract, temporalDate,
        // temporalDurationLike, options).
        AddDurationToGeneric_40bc(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::subtract_with_provider_plain
                    as unsafe fn(*mut result_c9b7, *const ZonedDateTime, *const Duration, usize, *const Provider),
            ),
            zoned_date_time,
            temporal_duration_like,
            options,
            JSTemporalZonedDateTime_Subtract_method_name.p() as *const i8,
            TimeZoneProvider(),
        )
    }
}

pub static JSTemporalZonedDateTime_Subtract_method_name: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.subtract"));

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalZonedDateTime,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        GenericDifferenceTemporal_JSTemporalZonedDateTime_Provider(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::until_with_provider
                    as unsafe fn(
                        *mut result_c981,
                        *const ZonedDateTime,
                        *const ZonedDateTime,
                        temporal_rs_DifferenceSettings,
                        *const Provider,
                    ),
            ),
            unit_group::kDateTime,
            temporal_rs_Unit::new(temporal_rs_Unit::Nanosecond),
            handle,
            other,
            options,
            JSTemporalZonedDateTime_Until_method_name.p() as *const i8,
            TimeZoneProvider(),
        )
    }
}

pub static JSTemporalZonedDateTime_Until_method_name: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.since"));

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalZonedDateTime,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        GenericDifferenceTemporal_JSTemporalZonedDateTime_Provider(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::since_with_provider
                    as unsafe fn(
                        *mut result_c981,
                        *const ZonedDateTime,
                        *const ZonedDateTime,
                        temporal_rs_DifferenceSettings,
                        *const Provider,
                    ),
            ),
            unit_group::kDateTime,
            temporal_rs_Unit::new(temporal_rs_Unit::Nanosecond),
            handle,
            other,
            options,
            JSTemporalZonedDateTime_Since_method_name.p() as *const i8,
            TimeZoneProvider(),
        )
    }
}

pub static JSTemporalZonedDateTime_Since_method_name: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.since"));

impl JSTemporalInstant {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.instant
    pub unsafe fn Now(isolate: *mut Isolate) -> MaybeDirectHandle_JSTemporalInstant {
        let ns = SystemUTCEpochNanoseconds(isolate);
        {
            rt::temp!(t_1, result_unique_ptr_Instant_TemporalError);
            Instant::try_new(t_1.p(), ns);
            ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(isolate, t_1.live())
        }
    }
}

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offsetnanoseconds
    pub unsafe fn OffsetNanoseconds(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
    ) -> MaybeDirectHandle_Object {
        let offset_ns = ZonedDateTime::offset_nanoseconds(CppGCManaged_ZonedDateTime_Ptr::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow())).0,
        ));
        MaybeDirectHandle_Object::new_Number_DirectHandle_Number(FactoryBase_Factory::NewNumberFromInt64_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            offset_ns,
        ))
    }

    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochnanoseconds
    pub unsafe fn EpochNanoseconds(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
    ) -> MaybeDirectHandle_BigInt {
        I128ToBigInt(
            isolate,
            ZonedDateTime::epoch_nanoseconds(CppGCManaged_ZonedDateTime_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow())).0,
            )),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.timezoneid
    pub unsafe fn TimeZoneId(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
    ) -> MaybeDirectHandle_String_ {
        let mut id = rt::room!(string);
        string::ctor(&raw mut id);
        let _id = rt::guard(&raw mut id);
        if {
            rt::temp!(t_3, CppGCManaged_ZonedDateTime_Ptr);
            let mut t_4 = rt::room!(temporal_rs_TimeZone);
            rt::temp!(t_2, result_string_TemporalError);
            rt::temp!(t_1, Maybe_string);
            ExtractRustResult_string(t_1.p(), isolate, {
                temporal_rs_TimeZone::identifier_with_provider(
                    t_2.p(),
                    {
                        *t_3.p() = Self::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow());
                        t_4 = ZonedDateTime::timezone(CppGCManaged_ZonedDateTime_Ptr::op_arrow(t_3.live()));
                        &raw const t_4
                    },
                    TimeZoneProvider(),
                );
                t_2.live()
            });
            !Maybe_string::MoveTo(t_1.live(), &raw mut id)
        } {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut builder = rt::room!(IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(&raw mut builder, isolate);
        IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const id));
        MaybeDirectHandle_String_::new_String__DirectHandle_String_(
            IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offset
    pub unsafe fn Offset(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
    ) -> MaybeDirectHandle_String_ {
        let mut offset = rt::room!(string);
        string::ctor(&raw mut offset);
        let _offset = rt::guard(&raw mut offset);
        if {
            rt::temp!(t_3, CppGCManaged_ZonedDateTime_Ptr);
            rt::temp!(t_2, result_string_TemporalError);
            rt::temp!(t_1, Maybe_string);
            ExtractRustResult_string(t_1.p(), isolate, {
                ZonedDateTime::offset(
                    t_2.p(),
                    CppGCManaged_ZonedDateTime_Ptr::op_arrow({
                        *t_3.p() = Self::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow());
                        t_3.live()
                    }),
                );
                t_2.live()
            });
            !Maybe_string::MoveTo(t_1.live(), &raw mut offset)
        } {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut builder = rt::room!(IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(&raw mut builder, isolate);
        IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const offset));
        MaybeDirectHandle_String_::new_String__DirectHandle_String_(
            IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.startofday
    pub unsafe fn StartOfDay(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        rt::temp!(t_2, CppGCManaged_ZonedDateTime_Ptr);
        rt::temp!(t_1, result_c9b7);
        ZonedDateTime::start_of_day_with_provider(
            t_1.p(),
            CppGCManaged_ZonedDateTime_Ptr::op_arrow({
                *t_2.p() = Self::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow());
                t_2.live()
            }),
            TimeZoneProvider(),
        );
        ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.gettimezonetransition
    pub unsafe fn GetTimeZoneTransition(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
        direction_param_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_cb1e {
        // 4. If directionParam is undefined, throw a TypeError exception.
        if IsUndefined(direction_param_obj.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_36(
                            Isolate::factory(isolate),
                            c"Must specify a direction parameter.".as_ptr() as *const [i8; 36],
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
            return MaybeDirectHandle_cb1e::new(kNullMaybe);
        }
        let mut direction_param = DirectHandle_JSReceiver::new();
        let factory = Isolate::factory(isolate);
        // 5. If directionParam is a String, then
        if IsString(direction_param_obj.op_deref()) {
            // a. a. Let paramString be directionParam.
            let param_string = Cast_String__Object_DirectHandle(direction_param_obj, SourceLocation::CurrentIfDebug());
            //  b. Set directionParam to OrdinaryObjectCreate(null).
            direction_param = DirectHandle_JSReceiver::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
            rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, direction_param, DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::direction_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(param_string), Just_ShouldThrow_148(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, direction_param, factory->direction_string(), param_string, Just(kThrowOnError)) .FromJust()");
        } else {
            // a. Set directionParam to ? GetOptionsObject(directionParam).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(direction_param_obj.op_deref()) {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate___2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars_41(
                                Isolate::factory(isolate),
                                c"directionParam must be object or string.".as_ptr() as *const [i8; 41],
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
                return MaybeDirectHandle_cb1e::new(kNullMaybe);
            }
            direction_param =
                Cast_JSReceiver_Object_DirectHandle(direction_param_obj, SourceLocation::CurrentIfDebug());
        }
        // 7. Let direction be ? GetDirectionOption(directionParam).
        let mut dir = temporal_rs_TransitionDirection::new();
        if !Maybe_TransitionDirection::To(
            &GetDirectionOption(
                isolate,
                direction_param,
                JSTemporalZonedDateTime_GetTimeZoneTransition_method_name.p() as *const i8,
            ),
            &raw mut dir,
        ) {
            return MaybeDirectHandle_cb1e::new(kNullMaybe);
        }
        // Steps 8-10 handled in Rust.
        let mut zdt = unique_ptr_ZonedDateTime::new_default_delete_ZonedDateTime_0();
        let _zdt = rt::guard(&raw mut zdt);
        if {
            rt::temp!(t_2, CppGCManaged_ZonedDateTime_Ptr);
            rt::temp!(t_1, result_c9b7);
            rt::temp!(t_3, Maybe_unique_ptr_ZonedDateTime);
            ZonedDateTime::get_time_zone_transition_with_provider(
                t_1.p(),
                CppGCManaged_ZonedDateTime_Ptr::op_arrow({
                    *t_2.p() = Self::wrapped_rust(zoned_date_time.op_arrow().op_arrow().op_arrow());
                    t_2.live()
                }),
                dir,
                TimeZoneProvider(),
            );
            *t_3.p() = ExtractRustResult_unique_ptr_ZonedDateTime(isolate, t_1.live());
            !Maybe_unique_ptr_ZonedDateTime::MoveTo(t_3.live(), &raw mut zdt)
        } {
            return MaybeDirectHandle_cb1e::new(kNullMaybe);
        }
        // 11. If transition is null, return null.
        if !zdt.to_bool() {
            return MaybeDirectHandle_cb1e::new_Null(FactoryBase_Factory::null_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        MaybeDirectHandle_cb1e::new_JSTemporalZonedDateTime(
            ConstructRustWrappingType_JSTemporalZonedDateTime_unique_ptr_ZonedDateTime_ref(isolate, &raw mut zdt),
        )
    }
}

pub static JSTemporalZonedDateTime_GetTimeZoneTransition_method_name: rt::Const<[i8; 55]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.getTimeZoneTransition"));

impl JSTemporalZonedDateTime {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toinstant
    pub unsafe fn ToInstant(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
    ) -> MaybeDirectHandle_JSTemporalInstant {
        GenericToTemporalMethod_c36d(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(ZonedDateTime::to_instant as unsafe fn(*const ZonedDateTime) -> unique_ptr_Instant),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindate
    pub unsafe fn ToPlainDate(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
    ) -> MaybeDirectHandle_JSTemporalPlainDate {
        GenericToTemporalMethod_091d(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(ZonedDateTime::to_plain_date as unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainDate),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaintime
    pub unsafe fn ToPlainTime(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
    ) -> MaybeDirectHandle_JSTemporalPlainTime {
        GenericToTemporalMethod_bcbd(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(ZonedDateTime::to_plain_time as unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainTime),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindatetime
    pub unsafe fn ToPlainDateTime(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle_JSTemporalZonedDateTime,
    ) -> MaybeDirectHandle_JSTemporalPlainDateTime {
        GenericToTemporalMethod_5d70(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_plain_datetime as unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainDateTime,
            ),
        )
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-createtemporalinstant, but
// this also performs the validity check
pub unsafe fn CreateTemporalInstantWithValidityCheck_DirectHandle_JSFunction(
    isolate: *mut Isolate,
    target: DirectHandle_JSFunction,
    new_target: DirectHandle_HeapObject,
    epoch_nanoseconds: DirectHandle_BigInt,
) -> MaybeDirectHandle_JSTemporalInstant {
    let mut ns = rt::room!(temporal_rs_I128Nanoseconds);
    if !Maybe_I128Nanoseconds::To(&GetI128FromBigInt(isolate, epoch_nanoseconds), &raw mut ns) {
        return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
    }
    {
        rt::temp!(t_1, result_unique_ptr_Instant_TemporalError);
        Instant::try_new(t_1.p(), ns);
        local_ConstructRustWrappingType_JSTemporalInstant_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_36f82(
            isolate,
            target,
            new_target,
            t_1.live(),
        )
    }
}

pub unsafe fn CreateTemporalInstantWithValidityCheck(
    isolate: *mut Isolate,
    epoch_nanoseconds: DirectHandle_BigInt,
) -> MaybeDirectHandle_JSTemporalInstant {
    let ctor = JSTemporalInstant::GetConstructorTarget(isolate);
    CreateTemporalInstantWithValidityCheck_DirectHandle_JSFunction(
        isolate,
        ctor,
        DirectHandle_HeapObject::new_JSFunction(ctor),
        epoch_nanoseconds,
    )
}

impl JSTemporalInstant {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle_JSFunction,
        new_target: DirectHandle_HeapObject,
        epoch_nanoseconds_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalInstant {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Temporal.Instant".as_ptr(),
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
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        // 2. Let epochNanoseconds be ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = DirectHandle_BigInt::new();
        if !BigInt::FromObject_DirectHandle(isolate, epoch_nanoseconds_obj).To_BigInt(&raw mut epoch_nanoseconds) {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        CreateTemporalInstantWithValidityCheck_DirectHandle_JSFunction(isolate, target, new_target, epoch_nanoseconds)
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.instant.from
    pub unsafe fn From(isolate: *mut Isolate, item: DirectHandle_Object) -> MaybeDirectHandle_JSTemporalInstant {
        let mut item_instant = DirectHandle_JSTemporalInstant::new();
        if !ToTemporalInstant(isolate, item, JSTemporalInstant_From_method_name.p() as *const i8)
            .To_JSTemporalInstant(&raw mut item_instant)
        {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        MaybeDirectHandle_JSTemporalInstant::new_JSTemporalInstant(item_instant)
    }
}

pub static JSTemporalInstant_From_method_name: rt::Const<[i8; 22]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.from"));

impl JSTemporalInstant {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochmilliseconds
    pub unsafe fn FromEpochMilliseconds(
        isolate: *mut Isolate,
        epoch_milliseconds: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalInstant {
        // 1. Let number be ? ToNumber(epochMilliseconds).
        let mut number = DirectHandle_Number::new();
        if !Object::ToNumber_Object_DirectHandle(isolate, epoch_milliseconds).To_Number(&raw mut number) {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        let ms = Object::NumberValue_Tagged_Number(number.op_deref());
        // 2. Set epochMilliseconds to ?NumberToBigInt(epochMilliseconds).
        //
        // Instead of allocating a BigInt, we perform the necessary check from
        // NumberToBigInt and cast:
        //
        // (NumberToBigInt) 1. If number is not an integral Number, throw a RangeError
        // exception.
        if !isfinite_f64(ms) || !IsValueInRangeForNumericType_isize_f64(ms) || rt::math::nearbyint(ms) != ms {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_25(
                            Isolate::factory(isolate),
                            c"Expected finite integer.".as_ptr() as *const [i8; 25],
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
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        let ms_int: isize = rt::f64_to_isize(ms);
        {
            rt::temp!(t_1, result_unique_ptr_Instant_TemporalError);
            Instant::from_epoch_milliseconds(t_1.p(), ms_int);
            ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(isolate, t_1.live())
        }
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochnanoseconds
    pub unsafe fn FromEpochNanoseconds(
        isolate: *mut Isolate,
        epoch_nanoseconds_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalInstant {
        // 1. Set epochNanoseconds to ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = DirectHandle_BigInt::new();
        if !BigInt::FromObject_DirectHandle(isolate, epoch_nanoseconds_obj).To_BigInt(&raw mut epoch_nanoseconds) {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        CreateTemporalInstantWithValidityCheck(isolate, epoch_nanoseconds)
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.instant.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle_Object,
        two_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Smi {
        let mut one = DirectHandle_JSTemporalInstant::new();
        if !ToTemporalInstant(isolate, one_obj, JSTemporalInstant_Compare_method_name.p() as *const i8)
            .To_JSTemporalInstant(&raw mut one)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        let mut two = DirectHandle_JSTemporalInstant::new();
        if !ToTemporalInstant(isolate, two_obj, JSTemporalInstant_Compare_method_name.p() as *const i8)
            .To_JSTemporalInstant(&raw mut two)
        {
            return MaybeDirectHandle_Smi::new(kNullMaybe);
        }
        MaybeDirectHandle_Smi::new_Smi(direct_handle_Smi(
            Smi::FromInt(Instant::compare(
                CppGCManaged_Instant_Ptr::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().op_arrow().op_arrow())).0,
                ),
                CppGCManaged_Instant_Ptr::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().op_arrow().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalInstant_Compare_method_name: rt::Const<[i8; 25]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.compare"));

impl JSTemporalInstant {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalInstant,
        other_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_Oddball {
        let mut other = DirectHandle_JSTemporalInstant::new();
        if !ToTemporalInstant(isolate, other_obj, JSTemporalInstant_Equals_method_name.p() as *const i8)
            .To_JSTemporalInstant(&raw mut other)
        {
            return MaybeDirectHandle_Oddball::new(kNullMaybe);
        }
        let this_ns = Instant::epoch_nanoseconds(CppGCManaged_Instant_Ptr::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().op_arrow().op_arrow())).0,
        ));
        let other_ns = Instant::epoch_nanoseconds(CppGCManaged_Instant_Ptr::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(other.op_arrow().op_arrow().op_arrow())).0,
        ));
        // equals() isn't exposed over FFI, but it's easy enough to do here
        // in the future we can use https://github.com/boa-dev/temporal/pull/311
        MaybeDirectHandle_Oddball::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            this_ns.high == other_ns.high && this_ns.low == other_ns.low,
        ))
    }
}

pub static JSTemporalInstant_Equals_method_name: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.equals"));

impl JSTemporalInstant {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.round
    pub unsafe fn Round(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalInstant,
        round_to_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalInstant {
        let factory = Isolate::factory(isolate);
        // 1. Let instant be the this value.
        // 2. Perform ? RequireInternalSlot(instant, [[InitializedTemporalInstant]]).
        // 3. If roundTo is undefined, then
        if IsUndefined(round_to_obj.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_34(
                            Isolate::factory(isolate),
                            kRoundToMissing.p(),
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
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        let mut round_to = DirectHandle_JSReceiver::new();
        // 4. If Type(roundTo) is String, then
        if IsString(round_to_obj.op_deref()) {
            // TODO(415359720) This could be done more efficiently, if we had better
            // GetStringOption APIs
            // a. Let paramString be roundTo.
            let param_string = Cast_String__Object_DirectHandle(round_to_obj, SourceLocation::CurrentIfDebug());
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = DirectHandle_JSReceiver::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
            rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, round_to, DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(param_string), Just_ShouldThrow_148(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
        } else if !GetOptionsObject(isolate, round_to_obj, JSTemporalInstant_Round_method_name.p() as *const i8)
            .To_JSReceiver(&raw mut round_to)
        {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).
        let mut rounding_increment: u32 = 0;
        if !Maybe_u32::To(&GetRoundingIncrementOption(isolate, round_to), &raw mut rounding_increment) {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !v8_Maybe_RoundingMode_cbc18::To(
            &GetRoundingModeOption(
                isolate,
                round_to,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::HalfExpand),
                JSTemporalInstant_Round_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                default_value::kRequired,
                JSTemporalInstant_Round_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        if ValidateTemporalUnitValue(isolate, smallest_unit, unit_group::kTime, optional_Unit::new_nullopt_t(nullopt))
            .IsEmpty()
        {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        let options = temporal_rs_RoundingOptions {
            largest_unit: optional_Unit::new_nullopt_t(nullopt),
            smallest_unit,
            rounding_mode: __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(rounding_mode),
            increment: optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(rounding_increment),
        };
        let mut rounded = rt::room!(result_unique_ptr_Instant_TemporalError);
        Instant::round(
            &raw mut rounded,
            CppGCManaged_Instant_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().op_arrow().op_arrow())).0,
            ),
            options,
        );
        let _rounded = rt::guard(&raw mut rounded);
        ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(
            isolate,
            &raw mut rounded,
        )
    }
}

pub static JSTemporalInstant_Round_method_name: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.round"));

impl JSTemporalInstant {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.epochmilliseconds
    pub unsafe fn EpochMilliseconds(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalInstant,
    ) -> MaybeDirectHandle_Number {
        let ms = Instant::epoch_milliseconds(CppGCManaged_Instant_Ptr::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().op_arrow().op_arrow())).0,
        ));
        MaybeDirectHandle_Number::new_Number_DirectHandle_Number(FactoryBase_Factory::NewNumberFromInt64_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ms,
        ))
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.epochnanoseconds
    pub unsafe fn EpochNanoseconds(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalInstant,
    ) -> MaybeDirectHandle_BigInt {
        I128ToBigInt(
            isolate,
            Instant::epoch_nanoseconds(CppGCManaged_Instant_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().op_arrow().op_arrow())).0,
            )),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tozoneddatetime
    pub unsafe fn ToZonedDateTimeISO(
        isolate: *mut Isolate,
        instant: DirectHandle_JSTemporalInstant,
        time_zone_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalZonedDateTime {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(temporalTimeZoneLike).
        let mut time_zone = rt::room!(temporal_rs_TimeZone);
        if !Maybe_TimeZone::MoveTo(&mut ToTemporalTimeZoneIdentifier(isolate, time_zone_obj), &raw mut time_zone) {
            return MaybeDirectHandle_JSTemporalZonedDateTime::new(kNullMaybe);
        }
        {
            rt::temp!(t_2, CppGCManaged_Instant_Ptr);
            rt::temp!(t_1, result_c9b7);
            Instant::to_zoned_date_time_iso_with_provider(
                t_1.p(),
                CppGCManaged_Instant_Ptr::op_arrow({
                    *t_2.p() = Self::wrapped_rust(instant.op_arrow().op_arrow().op_arrow());
                    t_2.live()
                }),
                time_zone,
                TimeZoneProvider(),
            );
            ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
        }
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        instant: DirectHandle_JSTemporalInstant,
        options_obj: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // 3. Set options to ? GetOptionsObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalInstant_ToString_method_name.p() as *const i8)
            .To_JSReceiver(&raw mut options)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut digits = temporal_rs_Precision::new();
        if !Maybe_Precision::To(
            &GetTemporalFractionalSecondDigitsOption(
                isolate,
                options,
                JSTemporalInstant_ToString_method_name.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !v8_Maybe_RoundingMode_cbc18::To(
            &GetRoundingModeOption(
                isolate,
                options,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
                JSTemporalInstant_ToString_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional_Unit::new();
        if !Maybe_optional_Unit::To(
            &GetTemporalUnitValuedOption(
                isolate,
                options,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::smallestUnit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                default_value::kUnset,
                JSTemporalInstant_ToString_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let timeZone be ? Get(resolvedOptions, "timeZone").
        let mut time_zone = DirectHandle_Object::new();
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            options,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::timeZone_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut time_zone)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        if ValidateTemporalUnitValue(isolate, smallest_unit, unit_group::kTime, optional_Unit::new_nullopt_t(nullopt))
            .IsEmpty()
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 10. If smallestUnit is hour, throw a RangeError exception.
        if op_eq_Unit_Value_0(&raw const smallest_unit, &temporal_rs_Unit::Hour) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_InternalizedString(
                        Isolate::factory(isolate__),
                        message_template::kPropertyValueOutOfRange,
                        FactoryBase_Factory::smallestUnit_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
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
        let mut tz_for_passing = optional_TimeZone::new();
        // 11. If timeZone is not undefined, then
        if !IsUndefined(time_zone.op_deref()) {
            let mut rust_time_zone = rt::room!(temporal_rs_TimeZone);
            if !Maybe_TimeZone::MoveTo(&mut ToTemporalTimeZoneIdentifier(isolate, time_zone), &raw mut rust_time_zone) {
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            optional_TimeZone::op_assign_TimeZone_ref_0(&raw mut tz_for_passing, &raw mut rust_time_zone);
        }
        let rust_options = temporal_rs_ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: __Cr_optional_RoundingMode_e512e::new_RoundingMode_ref_0(rounding_mode),
        };
        GenericTemporalToString_409c(
            isolate,
            instant,
            rt::MemberFn::new(
                Instant::to_ixdtf_string_with_provider
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const Instant,
                        optional_TimeZone,
                        temporal_rs_ToStringRoundingOptions,
                        *const Provider,
                    ),
            ),
            tz_for_passing,
            rust_options,
            ref__Provider(TimeZoneProvider()),
        )
    }
}

pub static JSTemporalInstant_ToString_method_name: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.toString"));

impl JSTemporalInstant {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tojson
    pub unsafe fn ToJSON(isolate: *mut Isolate, instant: DirectHandle_JSTemporalInstant) -> MaybeDirectHandle_String_ {
        GenericTemporalToString_095c(
            isolate,
            instant,
            rt::MemberFn::new(
                Instant::to_ixdtf_string_with_provider
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const Instant,
                        optional_TimeZone,
                        temporal_rs_ToStringRoundingOptions,
                        *const Provider,
                    ),
            ),
            nullopt,
            *kToStringAuto.p(),
            ref__Provider(TimeZoneProvider()),
        )
    }

    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        instant: DirectHandle_JSTemporalInstant,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        // https://tc39.es/proposal-temporal/#sub-temporal.instant.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle_JSReceiver::new_JSTemporalInstant(instant),
            locales,
            options,
            js_date_time_format_required_option::kAny,
            js_date_time_format_defaults_option::kAll,
            c"Temporal.Instant.prototype.toLocaleString".as_ptr(),
        )
    }

    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalInstant,
        temporal_duration_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalInstant {
        let mut other_duration = DirectHandle_JSTemporalDuration::new();
        if !ToTemporalDuration(isolate, temporal_duration_like, JSTemporalInstant_Add_method_name.p() as *const i8)
            .To_JSTemporalDuration(&raw mut other_duration)
        {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        let mut added = rt::room!(result_unique_ptr_Instant_TemporalError);
        Instant::add(
            &raw mut added,
            CppGCManaged_Instant_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_Duration_Ptr::op_deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        let _added = rt::guard(&raw mut added);
        ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(isolate, &raw mut added)
    }
}

pub static JSTemporalInstant_Add_method_name: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.add"));

impl JSTemporalInstant {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalInstant,
        temporal_duration_like: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalInstant {
        let mut other_duration = DirectHandle_JSTemporalDuration::new();
        if !ToTemporalDuration(isolate, temporal_duration_like, JSTemporalInstant_Subtract_method_name.p() as *const i8)
            .To_JSTemporalDuration(&raw mut other_duration)
        {
            return MaybeDirectHandle_JSTemporalInstant::new(kNullMaybe);
        }
        let mut subtracted = rt::room!(result_unique_ptr_Instant_TemporalError);
        Instant::subtract(
            &raw mut subtracted,
            CppGCManaged_Instant_Ptr::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().op_arrow().op_arrow())).0,
            ),
            CppGCManaged_Duration_Ptr::op_deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        let _subtracted = rt::guard(&raw mut subtracted);
        ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(
            isolate,
            &raw mut subtracted,
        )
    }
}

pub static JSTemporalInstant_Subtract_method_name: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.subtract"));

impl JSTemporalInstant {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalInstant,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        GenericDifferenceTemporal_JSTemporalInstant(
            isolate,
            rt::MemberFn::new(
                Instant::until
                    as unsafe fn(*mut result_c981, *const Instant, *const Instant, temporal_rs_DifferenceSettings),
            ),
            unit_group::kTime,
            temporal_rs_Unit::new(temporal_rs_Unit::Nanosecond),
            handle,
            other,
            options,
            JSTemporalInstant_Until_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalInstant_Until_method_name: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.until"));

impl JSTemporalInstant {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle_JSTemporalInstant,
        other: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSTemporalDuration {
        GenericDifferenceTemporal_JSTemporalInstant(
            isolate,
            rt::MemberFn::new(
                Instant::since
                    as unsafe fn(*mut result_c981, *const Instant, *const Instant, temporal_rs_DifferenceSettings),
            ),
            unit_group::kTime,
            temporal_rs_Unit::new(temporal_rs_Unit::Nanosecond),
            handle,
            other,
            options,
            JSTemporalInstant_Since_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalInstant_Since_method_name: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.since"));

pub unsafe fn JSTemporalNowTimeZoneId(isolate: *mut Isolate) -> MaybeDirectHandle_String_ {
    let mut tz_str = rt::room!(string);
    Intl::DefaultTimeZone(&raw mut tz_str);
    let _tz_str = rt::guard(&raw mut tz_str);
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString(&raw mut builder, string::to_string_view(&raw const tz_str));
    MaybeDirectHandle_String_::new_String__DirectHandle_String_(
        IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_Instant {
    pub _empty: u8,
}

impl TypeIdForManaged_Instant {
    pub const value: ManagedTypeId = managed_type_id::kTemporalInstant;
}

pub static TypeIdForManaged_Instant_value_: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManaged_Instant::value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_Duration {
    pub _empty: u8,
}

impl TypeIdForManaged_Duration {
    pub const value: ManagedTypeId = managed_type_id::kTemporalDuration;
}

pub static TypeIdForManaged_Duration_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_Duration::value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_PlainDate {
    pub _empty: u8,
}

impl TypeIdForManaged_PlainDate {
    pub const value: ManagedTypeId = managed_type_id::kTemporalPlainDate;
}

pub static TypeIdForManaged_PlainDate_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_PlainDate::value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_PlainDateTime {
    pub _empty: u8,
}

impl TypeIdForManaged_PlainDateTime {
    pub const value: ManagedTypeId = managed_type_id::kTemporalPlainDateTime;
}

pub static TypeIdForManaged_PlainDateTime_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_PlainDateTime::value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_PlainMonthDay {
    pub _empty: u8,
}

impl TypeIdForManaged_PlainMonthDay {
    pub const value: ManagedTypeId = managed_type_id::kTemporalPlainMonthDay;
}

pub static TypeIdForManaged_PlainMonthDay_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_PlainMonthDay::value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_PlainTime {
    pub _empty: u8,
}

impl TypeIdForManaged_PlainTime {
    pub const value: ManagedTypeId = managed_type_id::kTemporalPlainTime;
}

pub static TypeIdForManaged_PlainTime_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_PlainTime::value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_PlainYearMonth {
    pub _empty: u8,
}

impl TypeIdForManaged_PlainYearMonth {
    pub const value: ManagedTypeId = managed_type_id::kTemporalPlainYearMonth;
}

pub static TypeIdForManaged_PlainYearMonth_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_PlainYearMonth::value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_ZonedDateTime {
    pub _empty: u8,
}

impl TypeIdForManaged_ZonedDateTime {
    pub const value: ManagedTypeId = managed_type_id::kTemporalZonedDateTime;
}

pub static TypeIdForManaged_ZonedDateTime_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_ZonedDateTime::value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalDuration {
    pub base: JSObject,
    pub duration_: TaggedMember_CppGCManaged_Duration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalInstant {
    pub base: JSObject,
    pub instant_: TaggedMember_CppGCManaged_Instant,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainDate {
    pub base: JSObject,
    pub date_: TaggedMember_CppGCManaged_PlainDate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainDateTime {
    pub base: JSObject,
    pub date_time_: TaggedMember_CppGCManaged_PlainDateTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainMonthDay {
    pub base: JSObject,
    pub month_day_: TaggedMember_CppGCManaged_PlainMonthDay,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainTime {
    pub base: JSObject,
    pub time_: TaggedMember_CppGCManaged_PlainTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainYearMonth {
    pub base: JSObject,
    pub year_month_: TaggedMember_CppGCManaged_PlainYearMonth,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalZonedDateTime {
    pub base: JSObject,
    pub zoned_date_time_: TaggedMember_CppGCManaged_ZonedDateTime,
}
