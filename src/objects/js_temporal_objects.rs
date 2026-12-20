// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-temporal-objects-inl.h, src/objects/js-temporal-objects.cc, src/objects/js-temporal-objects.h

use crate::include::v8_internal::{ManagedTypeId, managed_type_id};
use crate::include::v8_maybe::{
    JustVoid, Just_CombinedRecord, Just_OwnedRelativeTo, Just_Ptr, Just_RelativeTo, Just_string, Just_string_148,
    Maybe, Maybe_void, kNullMaybe, v8_Just_T_140_0fd59, v8_Just_T_140_39007, v8_Just_T_140_d378b, v8_Just_T_148_1b62d,
    v8_Just_T_148_a65d7, v8_Just_T_148_b0ff5,
};
use crate::include::v8_platform::Platform;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::clamp::clamp_f64;
use crate::lib::__algorithm::transform::transform;
use crate::lib::__functional::function::{
    __Cr_function_02e11, __Cr_function_fn_0a004, __Cr_function_fn_2711a, __Cr_function_fn_56624,
    __Cr_function_fn_6c840, __Cr_function_fn_775db, __Cr_function_fn_86e41, __Cr_function_fn_a0937,
    __Cr_function_fn_a7b04, __Cr_function_fn_b016a, __Cr_function_fn_beb4f, __Cr_function_fn_c0bde,
    __Cr_function_fn_d40d8, __Cr_function_fn_d9d6f, __Cr_function_fn_edfd8, __policy_storage,
};
use crate::lib::__functional::reference_wrapper::{ref__Provider, reference_wrapper_Provider};
use crate::lib::__math::traits::{isfinite_f64, isinf_f64, isnan_f64};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate,
    unique_ptr_ParsedDateTime, unique_ptr_ParsedZonedDateTime, unique_ptr_PlainDate, unique_ptr_PlainDateTime,
    unique_ptr_PlainMonthDay, unique_ptr_PlainTime, unique_ptr_PlainYearMonth, unique_ptr_ZonedDateTime,
};
use crate::lib::__optional::make_optional::__Cr_make_optional_T_67_66c65;
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__optional::optional::{
    __Cr___optional_copy_assign_base_754c9, __Cr___optional_copy_base_def05, __Cr___optional_destruct_base_48189,
    __Cr___optional_destruct_base_85709, __Cr___optional_move_assign_base_0df29,
    __Cr___optional_move_base_Type_1_0381d, __Cr___optional_move_base_b371d, __Cr___optional_storage_base_Type_ba89e,
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_copy_assign_base_string_view_1,
    __optional_copy_base_string_view_1, __optional_destruct_base_string_view_1,
    __optional_move_assign_base_string_view_1, __optional_move_base_CollectionType_1,
    __optional_move_base_OwnedRelativeTo_0, __optional_move_base_TimeZone_1, __optional_move_base_Value_1,
    __optional_move_base_string_0, __optional_move_base_string_view_1, __optional_move_base_u16_1,
    __optional_storage_base_CollectionType, __optional_storage_base_TimeZone, __optional_storage_base_Value,
    __optional_storage_base_string, __optional_storage_base_string_view, __optional_storage_base_u16,
    optional_string_view,
};
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::array::{
    __Cr_array_b7f31, __Cr_to_array_T_584_5f021, __Cr_to_array_T_584_b10eb, array_optional_Value_21,
    array_string_view_21,
};
use crate::lib::ctype::tolower;
use crate::lib::span::{__Cr_span_af3c9, span_const_optional_Value, span_const_string_view};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{Uint128High64, Uint128Low64, int128, uint128};
use crate::lib::third_party::abseil_cpp::absl::numeric::int128_have_intrinsic::op_mul;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::temporal_rs_AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::temporal_rs_ArithmeticOverflow;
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::temporal_rs_TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::temporal_rs_ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::temporal_rs_TransitionDirection;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::temporal_rs_Unit;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err_,
    Ok_, result, result_03af, result_6482, result_OwnedRelativeTo_TemporalError, result_TimeZone_TemporalError, result_a136, result_a482,
    result_a930, result_ad16, result_bool_TemporalError, result_c981, result_c9b7, result_d01c, result_ed68, result_f64_TemporalError,
result_i8_TemporalError, result_isize_TemporalError, result_string_TemporalError, result_unique_ptr_Instant_TemporalError};
use crate::lib::variant::{__Cr_variant_cdab3, __variant_detail___union_b582d};
use crate::src::api::api::{ToCData_fn_80, Utils};
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f, base_op_or_T_T_62dcf};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_i32_f64, IsValueInRangeForNumericType_isize_f64, IsValueInRangeForNumericType_u8_f64,
};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{ShouldThrow, allocation_type, kThrowOnError, to_primitive_hint};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__optional::comparison::{op_eq_Unit_Unit_0, op_eq_Unit_Value_0};
use crate::src::copies::lib::array::{
    to_array_const_string_view_2, to_array_const_string_view_3, to_array_const_string_view_4,
    to_array_const_string_view_9,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandle_Number, Handle, direct_handle_Smi};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeDirectHandle_Number, MaybeDirectHandle_cb1e, kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::V8;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_00f89, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_number::HeapNumber;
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
use crate::src::objects::managed::{CppGCManaged, CppGCManaged_Ptr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{IsHeapObject, IsHeapObject_Tagged_HeapObject, IsNumber};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Null, Oddball};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::option_utils::{
    GetOptionsObject, GetStringOption_ArithmeticOverflow, GetStringOption_Disambiguation,
    GetStringOption_DisplayCalendar, GetStringOption_DisplayOffset, GetStringOption_DisplayTimeZone,
    GetStringOption_OffsetDisambiguation, GetStringOption_RoundingMode, GetStringOption_TransitionDirection,
    GetStringOption_optional_Value,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_, String__FlatContent};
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
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::strings::string_builder::IncrementalStringBuilder;

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn instant(this: *const Self) -> Tagged_CppGCManaged_Instant {
        (*this).instant_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_instant(this: *mut Self, value: Tagged_CppGCManaged_Instant, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_Instant::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).instant_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn duration(this: *const Self) -> Tagged_CppGCManaged_Duration {
        (*this).duration_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_duration(this: *mut Self, value: Tagged_CppGCManaged_Duration, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_Duration::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).duration_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn date(this: *const Self) -> Tagged_CppGCManaged_PlainDate { (*this).date_.internal_load_const_2c95f() }

    #[inline]
    pub unsafe fn set_date(this: *mut Self, value: Tagged_CppGCManaged_PlainDate, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_PlainDate::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).date_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn date_time(this: *const Self) -> Tagged_CppGCManaged_PlainDateTime {
        (*this).date_time_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_date_time(this: *mut Self, value: Tagged_CppGCManaged_PlainDateTime, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_PlainDateTime::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).date_time_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn month_day(this: *const Self) -> Tagged_CppGCManaged_PlainMonthDay {
        (*this).month_day_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_month_day(this: *mut Self, value: Tagged_CppGCManaged_PlainMonthDay, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_PlainMonthDay::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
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
        TaggedMember_CppGCManaged_PlainTime::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).time_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn time(this: *const Self) -> Tagged_CppGCManaged_PlainTime { (*this).time_.internal_load_const_2c95f() }
}

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn set_year_month(this: *mut Self, value: Tagged_CppGCManaged_PlainYearMonth, mode: WriteBarrierMode) {
        TaggedMember_CppGCManaged_PlainYearMonth::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).year_month_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn year_month(this: *const Self) -> Tagged_CppGCManaged_PlainYearMonth {
        (*this).year_month_.internal_load_const_2c95f()
    }
}

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn set_zoned_date_time(
        this: *mut Self,
        value: Tagged_CppGCManaged_ZonedDateTime,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_CppGCManaged_ZonedDateTime::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).zoned_date_time_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn zoned_date_time(this: *const Self) -> Tagged_CppGCManaged_ZonedDateTime {
        (*this).zoned_date_time_.internal_load_const_2c95f()
    }
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::temporal_duration_function(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::temporal_instant_function(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::temporal_plain_date_function(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::temporal_plain_date_time_function(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::temporal_plain_month_day_function(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalPlainTime {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::temporal_plain_time_function(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::temporal_plain_year_month_function(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn GetConstructorTarget(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::temporal_zoned_date_time_function(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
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
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_Ptr<Instant> {
        CppGCManaged::<Instant>::ptr::<{ TypeIdForManaged_Instant::value }>(Self::instant(this).op_arrow())
    }
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_Duration) {
        Self::set_duration(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_Ptr<Duration> {
        CppGCManaged::<Duration>::ptr::<{ TypeIdForManaged_Duration::value }>(Self::duration(this).op_arrow())
    }
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_PlainDate) {
        Self::set_date(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_Ptr<PlainDate> {
        CppGCManaged::<PlainDate>::ptr::<{ TypeIdForManaged_PlainDate::value }>(Self::date(this).op_arrow())
    }
}

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_PlainDateTime) {
        Self::set_date_time(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_Ptr<PlainDateTime> {
        CppGCManaged::<PlainDateTime>::ptr::<{ TypeIdForManaged_PlainDateTime::value }>(
            Self::date_time(this).op_arrow(),
        )
    }
}

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_PlainMonthDay) {
        Self::set_month_day(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_Ptr<PlainMonthDay> {
        CppGCManaged::<PlainMonthDay>::ptr::<{ TypeIdForManaged_PlainMonthDay::value }>(
            Self::month_day(this).op_arrow(),
        )
    }
}

impl JSTemporalPlainTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_PlainTime) {
        Self::set_time(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_Ptr<PlainTime> {
        CppGCManaged::<PlainTime>::ptr::<{ TypeIdForManaged_PlainTime::value }>(Self::time(this).op_arrow())
    }
}

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_PlainYearMonth) {
        Self::set_year_month(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_Ptr<PlainYearMonth> {
        CppGCManaged::<PlainYearMonth>::ptr::<{ TypeIdForManaged_PlainYearMonth::value }>(
            Self::year_month(this).op_arrow(),
        )
    }
}

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged_CppGCManaged_ZonedDateTime) {
        Self::set_zoned_date_time(this, handle, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManaged_Ptr<ZonedDateTime> {
        CppGCManaged::<ZonedDateTime>::ptr::<{ TypeIdForManaged_ZonedDateTime::value }>(
            Self::zoned_date_time(this).op_arrow(),
        )
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-GetTemporalUnit
pub type UnitGroup = i32;
pub mod unit_group {
    pub const kDate: i32 = 0;
    pub const kTime: i32 = 1;
    pub const kDateTime: i32 = 2;
}

/// Default value as used by GetTemporalUnitValuedOption
pub type DefaultValue = i32;
pub mod default_value {
    pub const kUnset: i32 = 0;
    pub const kRequired: i32 = 1;
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaltimerecord
pub type Completeness = u32;
pub const kComplete: Completeness = 0;
pub const kPartial: Completeness = 1;

/// Convenience method for getting the timezone provider
pub unsafe fn TimeZoneProvider() -> *mut Provider { ZoneInfo64Provider::Provider(ZoneInfo64Provider::Singleton()) }

/// Common error strings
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

/// Helper function to split the string into its two constituent encodings
/// and call two different functions depending on the encoding
pub unsafe fn HandleStringEncodings<T: Copy>(
    ret: *mut result<
        T,
        temporal_rs_TemporalError,
        __Cr_variant_cdab3<
            T,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >,
    >,
    isolate: *mut Isolate,
    mut string: DirectHandle<String_>,
    utf8_fn: *mut __Cr_function_02e11<
        *mut result<
            T,
            temporal_rs_TemporalError,
            __Cr_variant_cdab3<
                T,
                temporal_rs_TemporalError,
                __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
            >,
        >,
        *const __policy_storage,
        *mut basic_string_view<i8, char_traits_i8>,
    >,
    utf16_fn: *mut __Cr_function_02e11<
        *mut result<
            T,
            temporal_rs_TemporalError,
            __Cr_variant_cdab3<
                T,
                temporal_rs_TemporalError,
                __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
            >,
        >,
        *const __policy_storage,
        *mut basic_string_view<u16, char_traits_u16>,
    >,
) {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(
        &raw mut flat,
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw const no_gc,
    );
    if String__FlatContent::IsOneByte(&raw const flat) {
        let content = String__FlatContent::ToOneByteVector(&raw const flat);
        // reinterpret_cast since std string types accept signed chars
        let view = basic_string_view::<i8, char_traits_i8>::new_T(content.data() as *const i8, content.size());
        __Cr_function_02e11::<
            *mut result<
                T,
                temporal_rs_TemporalError,
                __Cr_variant_cdab3<
                    T,
                    temporal_rs_TemporalError,
                    __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
                >,
            >,
            *const __policy_storage,
            *mut basic_string_view<i8, char_traits_i8>,
        >::call(ret, utf8_fn, view);
    } else {
        let content = String__FlatContent::ToUC16Vector(&raw const flat);
        let view = basic_string_view::<u16, char_traits_u16>::new_T(content.data(), content.size());
        __Cr_function_02e11::<
            *mut result<
                T,
                temporal_rs_TemporalError,
                __Cr_variant_cdab3<
                    T,
                    temporal_rs_TemporalError,
                    __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
                >,
            >,
            *const __policy_storage,
            *mut basic_string_view<u16, char_traits_u16>,
        >::call(ret, utf16_fn, view);
    }
}

/// Take a Rust Result and turn it into a Maybe, suitable for use
/// with error handling macros.
///
/// Note that a lot of the types returned by Rust code prefer
/// move semantics, try using MOVE_RETURN_ON_EXCEPTION
pub unsafe fn ExtractRustResult_bool(
    isolate: *mut Isolate,
    rust_result: *mut result_bool_TemporalError,
) -> Maybe<bool> {
    if result_bool_TemporalError::diplomat_is_err_const_ec743(rust_result) {
        let mut err = *__Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_value_7baf9(
            &mut result_bool_TemporalError::diplomat_err_215_e6d3b(rust_result),
        );
        let mut msg = Handle::<String_>::new();
        if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(&raw const err.msg.base.base.base.base.base)
        {
            let success = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::__Cr_value_8f9cf(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .internal_ToHandle_T_const_64_1503d(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars::<13>(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars::<19>(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_2),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate_4 = isolate;
                Isolate::Throw(
                    isolate_4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate_4),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                let isolate_5 = isolate;
                Isolate::Throw(
                    isolate_5,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate_5),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars::<16>(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
            }
        }
    }
    v8_Just_T_148_b0ff5::<bool>(*__Cr_optional_15d95::<bool>::__Cr_value_35947(
        &mut result_bool_TemporalError::ok_bool(rust_result),
    ))
}

pub unsafe fn ExtractRustResult_f64(isolate: *mut Isolate, rust_result: *mut result_f64_TemporalError) -> Maybe<f64> {
    if result_f64_TemporalError::diplomat_is_err_const_ec743(rust_result) {
        let mut err = *__Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_value_7baf9(
            &mut result_f64_TemporalError::diplomat_err_215_3c2a9(rust_result),
        );
        let mut msg = Handle::<String_>::new();
        if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(&raw const err.msg.base.base.base.base.base)
        {
            let success = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::__Cr_value_8f9cf(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .internal_ToHandle_T_const_64_1503d(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars::<13>(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars::<19>(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_2),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate_4 = isolate;
                Isolate::Throw(
                    isolate_4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate_4),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                let isolate_5 = isolate;
                Isolate::Throw(
                    isolate_5,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate_5),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars::<16>(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
            }
        }
    }
    v8_Just_T_148_b0ff5::<f64>(*__Cr_optional_15d95::<f64>::__Cr_value_35947(&mut result_f64_TemporalError::ok_f64(
        rust_result,
    )))
}

pub unsafe fn ExtractRustResult_isize(
    isolate: *mut Isolate,
    rust_result: *mut result_isize_TemporalError,
) -> Maybe<isize> {
    if result_isize_TemporalError::diplomat_is_err_const_ec743(rust_result) {
        let mut err = *__Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_value_7baf9(
            &mut result_isize_TemporalError::diplomat_err_215_3c2a9(rust_result),
        );
        let mut msg = Handle::<String_>::new();
        if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(&raw const err.msg.base.base.base.base.base)
        {
            let success = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::__Cr_value_8f9cf(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .internal_ToHandle_T_const_64_1503d(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars::<13>(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars::<19>(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_2),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<isize>::v8_new_NullMaybeType_4eb7b(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<isize>::v8_new_NullMaybeType_4eb7b(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate_4 = isolate;
                Isolate::Throw(
                    isolate_4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate_4),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<isize>::v8_new_NullMaybeType_4eb7b(kNullMaybe);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                let isolate_5 = isolate;
                Isolate::Throw(
                    isolate_5,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate_5),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars::<16>(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<isize>::v8_new_NullMaybeType_4eb7b(kNullMaybe);
            }
        }
    }
    v8_Just_T_148_b0ff5::<isize>(*__Cr_optional_15d95::<isize>::__Cr_value_35947(
        &mut result_isize_TemporalError::ok_isize(rust_result),
    ))
}

pub unsafe fn ExtractRustResult_i8(isolate: *mut Isolate, rust_result: *mut result_i8_TemporalError) -> Maybe<i8> {
    if result_i8_TemporalError::diplomat_is_err_const_ec743(rust_result) {
        let mut err = *__Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_value_7baf9(
            &mut result_i8_TemporalError::diplomat_err_215_e6d3b(rust_result),
        );
        let mut msg = Handle::<String_>::new();
        if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(&raw const err.msg.base.base.base.base.base)
        {
            let success = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::__Cr_value_8f9cf(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .internal_ToHandle_T_const_64_1503d(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars::<13>(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars::<19>(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_2),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<i8>::v8_new_NullMaybeType_d36b1(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<i8>::v8_new_NullMaybeType_d36b1(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate_4 = isolate;
                Isolate::Throw(
                    isolate_4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate_4),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<i8>::v8_new_NullMaybeType_d36b1(kNullMaybe);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                let isolate_5 = isolate;
                Isolate::Throw(
                    isolate_5,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate_5),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars::<16>(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<i8>::v8_new_NullMaybeType_d36b1(kNullMaybe);
            }
        }
    }
    v8_Just_T_148_b0ff5::<i8>(*__Cr_optional_15d95::<i8>::__Cr_value_35947(&mut result_i8_TemporalError::ok_i8(
        rust_result,
    )))
}

pub unsafe fn ExtractRustResult_string(
    ret: *mut Maybe<string>,
    isolate: *mut Isolate,
    rust_result: *mut result_string_TemporalError,
) {
    if result_string_TemporalError::diplomat_is_err_const_67801(rust_result) {
        let mut err = *__Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_value_7baf9(
            &mut result_string_TemporalError::err_TemporalError(rust_result),
        );
        let mut msg = Handle::<String_>::new();
        if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(&raw const err.msg.base.base.base.base.base)
        {
            let success = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::__Cr_value_8f9cf(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .internal_ToHandle_T_const_64_1503d(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars::<13>(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars::<19>(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_2),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
                return;
            }
            temporal_rs_ErrorKind::Range => {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
                return;
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate_4 = isolate;
                Isolate::Throw(
                    isolate_4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate_4),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
                return;
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                let isolate_5 = isolate;
                Isolate::Throw(
                    isolate_5,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate_5),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars::<16>(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
                return;
            }
        }
    }
    {
        rt::temp!(t_1, __Cr_optional_695cf<string, __optional_move_base_string_0>);
        result_string_TemporalError::ok_string(t_1.p(), rust_result);
        Just_string_148(
            ret,
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_afa9d(t_1.live()),
        );
    }
}

pub unsafe fn ExtractRustResult<T: Copy>(
    isolate: *mut Isolate,
    rust_result: *mut result<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        temporal_rs_TemporalError,
        __Cr_variant_cdab3<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<
                0,
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
                1,
                2,
            >,
        >,
    >,
) -> Maybe<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>
where
    __Cr_optional_695cf<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >: rt::Destroy,
{
    if result::<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        temporal_rs_TemporalError,
        __Cr_variant_cdab3<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<
                0,
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
                1,
                2,
            >,
        >,
    >::diplomat_is_err_const_8a0c7(rust_result)
    {
        let mut err = *__Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_value_7baf9(&mut result::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            temporal_rs_TemporalError,
            __Cr_variant_cdab3<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                temporal_rs_TemporalError,
                __variant_detail___union_b582d<
                    0,
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                    1,
                    2,
                >,
            >,
        >::diplomat_err_215_5c807(
            rust_result
        ));
        let mut msg = Handle::<String_>::new();
        if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(&raw const err.msg.base.base.base.base.base)
        {
            let success = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::__Cr_value_8f9cf(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .internal_ToHandle_T_const_64_1503d(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars::<13>(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars::<19>(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_2),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::v8_new_NullMaybeType_67ea3(
                    kNullMaybe,
                );
            }
            temporal_rs_ErrorKind::Range => {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::v8_new_NullMaybeType_67ea3(
                    kNullMaybe,
                );
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate_4 = isolate;
                Isolate::Throw(
                    isolate_4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate_4),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::v8_new_NullMaybeType_67ea3(
                    kNullMaybe,
                );
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                let isolate_5 = isolate;
                Isolate::Throw(
                    isolate_5,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate_5),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars::<16>(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::v8_new_NullMaybeType_67ea3(
                    kNullMaybe,
                );
            }
        }
    }
    {
        rt::temp!(
            t_1,
            __Cr_optional_695cf<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >
        );
        result::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            temporal_rs_TemporalError,
            __Cr_variant_cdab3<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                temporal_rs_TemporalError,
                __variant_detail___union_b582d<
                    0,
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                    1,
                    2,
                >,
            >,
        >::ok(t_1.p(), rust_result);
        v8_Just_T_148_1b62d::<T>(__Cr_optional_695cf::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >::__Cr_value_afa9d(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_OwnedRelativeTo(
    isolate: *mut Isolate,
    rust_result: *mut result_OwnedRelativeTo_TemporalError,
) -> Maybe<temporal_rs_OwnedRelativeTo> {
    if result_OwnedRelativeTo_TemporalError::diplomat_is_err_const_8a0c7(rust_result) {
        let mut err = *__Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_value_7baf9(
            &mut result_OwnedRelativeTo_TemporalError::diplomat_err_215_5c807(rust_result),
        );
        let mut msg = Handle::<String_>::new();
        if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(&raw const err.msg.base.base.base.base.base)
        {
            let success = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::__Cr_value_8f9cf(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .internal_ToHandle_T_const_64_1503d(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars::<13>(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars::<19>(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_2),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<temporal_rs_OwnedRelativeTo>::v8_new_NullMaybeType_9ba8c(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<temporal_rs_OwnedRelativeTo>::v8_new_NullMaybeType_9ba8c(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate_4 = isolate;
                Isolate::Throw(
                    isolate_4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate_4),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<temporal_rs_OwnedRelativeTo>::v8_new_NullMaybeType_9ba8c(kNullMaybe);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                let isolate_5 = isolate;
                Isolate::Throw(
                    isolate_5,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate_5),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars::<16>(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<temporal_rs_OwnedRelativeTo>::v8_new_NullMaybeType_9ba8c(kNullMaybe);
            }
        }
    }
    {
        rt::temp!(t_1, __Cr_optional_695cf<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>);
        result_OwnedRelativeTo_TemporalError::ok_OwnedRelativeTo(t_1.p(), rust_result);
        Just_OwnedRelativeTo(__Cr_optional_695cf::<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>::__Cr_value_afa9d(t_1.live()))
    }
}

pub unsafe fn ExtractRustResult_TimeZone(
    isolate: *mut Isolate,
    rust_result: *mut result_TimeZone_TemporalError,
) -> Maybe<temporal_rs_TimeZone> {
    if result_TimeZone_TemporalError::diplomat_is_err_const_ec743(rust_result) {
        let mut err = *__Cr_optional_15d95::<temporal_rs_TemporalError>::__Cr_value_7baf9(
            &mut result_TimeZone_TemporalError::diplomat_err_215_e6d3b(rust_result),
        );
        let mut msg = Handle::<String_>::new();
        if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(&raw const err.msg.base.base.base.base.base)
        {
            let success = Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                *optional_string_view::__Cr_value_8f9cf(&raw mut err.msg),
                allocation_type::kYoung,
            )
            .internal_ToHandle_T_const_64_1503d(&raw mut msg);
            if !success {
                msg = Factory::NewStringFromStaticChars::<13>(
                    Isolate::factory(isolate),
                    c"(utf8 error)".as_ptr() as *const [i8; 13],
                    allocation_type::kYoung,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::NewStringFromStaticChars::<19>(
                Isolate::factory(isolate),
                c"Unspecified error.".as_ptr() as *const [i8; 19],
                allocation_type::kYoung,
            );
        }
        match err.kind.to_Value() {
            temporal_rs_ErrorKind::Type => {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_2),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<temporal_rs_TimeZone>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
            }
            temporal_rs_ErrorKind::Range => {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<temporal_rs_TimeZone>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
            }
            temporal_rs_ErrorKind::Syntax => {
                let isolate_4 = isolate;
                Isolate::Throw(
                    isolate_4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewSyntaxError_Handle_String_(
                            Isolate::factory(isolate_4),
                            message_template::kTemporal,
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<temporal_rs_TimeZone>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                let isolate_5 = isolate;
                Isolate::Throw(
                    isolate_5,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_Handle_String__Handle_String_(
                            Isolate::factory(isolate_5),
                            message_template::kTemporalWithArg,
                            Factory::NewStringFromStaticChars::<16>(
                                Isolate::factory(isolate),
                                c"Internal error:".as_ptr() as *const [i8; 16],
                                allocation_type::kYoung,
                            ),
                            msg,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<temporal_rs_TimeZone>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
            }
        }
    }
    v8_Just_T_148_a65d7::<temporal_rs_TimeZone>(__Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_value_7baf9(
        &mut result_TimeZone_TemporalError::ok_TimeZone(rust_result),
    ))
}

/// Helper function to construct a JSType that wraps a RustType (infallible)
pub unsafe fn local_ConstructRustWrappingType_JSTemporalDuration_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c0e3d(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: *mut unique_ptr_Duration,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr::<Duration, *mut Duration>::new_Duration_87e5(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle::<CppGCManaged<Duration>>::internal_new_T_674_f08ef(
        CppGCManaged::<Duration>::Create_shared_ptr_Duration(
            isolate,
            0,
            shared_ptr::<Duration, *mut Duration>::__Cr_new_T_d58d3(rust_shared),
            allocation_type::kYoung,
        ),
    );
    let new_target_receiver = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSReceiver>(
        new_target,
        SourceLocation::CurrentIfDebug(),
    );
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).internal_To_T_const_85_50569(&raw mut map) {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    let object =
        DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSTemporalDuration,
        >(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
    JSTemporalDuration::initialize_with_wrapped_rust_value(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        managed.internal_op_deref_const_6bcd5(),
    );
    MaybeDirectHandle::<JSTemporalDuration>::new_T_259::<JSTemporalDuration>(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalInstant_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_e2643(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: *mut unique_ptr_Instant,
) -> MaybeDirectHandle<JSTemporalInstant> {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr::<Instant, *mut Instant>::new_Instant_default_delete_Instant_0(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle::<CppGCManaged<Instant>>::internal_new_T_674_f08ef(
        CppGCManaged::<Instant>::Create_shared_ptr_Instant(
            isolate,
            0,
            shared_ptr::<Instant, *mut Instant>::__Cr_new_T_d58d3(rust_shared),
            allocation_type::kYoung,
        ),
    );
    let new_target_receiver = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSReceiver>(
        new_target,
        SourceLocation::CurrentIfDebug(),
    );
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).internal_To_T_const_85_50569(&raw mut map) {
        return MaybeDirectHandle::<JSTemporalInstant>::new_NullMaybeType(kNullMaybe);
    }
    let object =
        DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSTemporalInstant,
        >(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
    JSTemporalInstant::initialize_with_wrapped_rust_value(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        managed.internal_op_deref_const_6bcd5(),
    );
    MaybeDirectHandle::<JSTemporalInstant>::new_T_259::<JSTemporalInstant>(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainDate_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_5c003(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: *mut unique_ptr_PlainDate,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr::<PlainDate, *mut PlainDate>::new_PlainDate_3eba(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle::<CppGCManaged<PlainDate>>::internal_new_T_674_f08ef(
        CppGCManaged::<PlainDate>::Create_shared_ptr_PlainDate(
            isolate,
            0,
            shared_ptr::<PlainDate, *mut PlainDate>::__Cr_new_T_d58d3(rust_shared),
            allocation_type::kYoung,
        ),
    );
    let new_target_receiver = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSReceiver>(
        new_target,
        SourceLocation::CurrentIfDebug(),
    );
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).internal_To_T_const_85_50569(&raw mut map) {
        return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
    }
    let object =
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSTemporalPlainDate,
        >(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
    JSTemporalPlainDate::initialize_with_wrapped_rust_value(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        managed.internal_op_deref_const_6bcd5(),
    );
    MaybeDirectHandle::<JSTemporalPlainDate>::new_T_259::<JSTemporalPlainDate>(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c35ff(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: *mut unique_ptr_PlainDateTime,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr::<PlainDateTime, *mut PlainDateTime>::new_PlainDateTime_54bc(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle::<CppGCManaged<PlainDateTime>>::internal_new_T_674_f08ef(
        CppGCManaged::<PlainDateTime>::Create_shared_ptr_PlainDateTime(
            isolate,
            0,
            shared_ptr::<PlainDateTime, *mut PlainDateTime>::__Cr_new_T_d58d3(rust_shared),
            allocation_type::kYoung,
        ),
    );
    let new_target_receiver = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSReceiver>(
        new_target,
        SourceLocation::CurrentIfDebug(),
    );
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).internal_To_T_const_85_50569(&raw mut map) {
        return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
    }
    let object =
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSTemporalPlainDateTime,
        >(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
    JSTemporalPlainDateTime::initialize_with_wrapped_rust_value(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        managed.internal_op_deref_const_6bcd5(),
    );
    MaybeDirectHandle::<JSTemporalPlainDateTime>::new_T_259::<JSTemporalPlainDateTime>(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainMonthDay_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_7332a(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: *mut unique_ptr_PlainMonthDay,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr::<PlainMonthDay, *mut PlainMonthDay>::new_PlainMonthDay_1a24(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle::<CppGCManaged<PlainMonthDay>>::internal_new_T_674_f08ef(
        CppGCManaged::<PlainMonthDay>::Create_shared_ptr_PlainMonthDay(
            isolate,
            0,
            shared_ptr::<PlainMonthDay, *mut PlainMonthDay>::__Cr_new_T_d58d3(rust_shared),
            allocation_type::kYoung,
        ),
    );
    let new_target_receiver = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSReceiver>(
        new_target,
        SourceLocation::CurrentIfDebug(),
    );
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).internal_To_T_const_85_50569(&raw mut map) {
        return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
    }
    let object =
        DirectHandle::<JSTemporalPlainMonthDay>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSTemporalPlainMonthDay,
        >(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
    JSTemporalPlainMonthDay::initialize_with_wrapped_rust_value(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        managed.internal_op_deref_const_6bcd5(),
    );
    MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_T_259::<JSTemporalPlainMonthDay>(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_9231a(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: *mut unique_ptr_PlainTime,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr::<PlainTime, *mut PlainTime>::new_PlainTime_31b3(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle::<CppGCManaged<PlainTime>>::internal_new_T_674_f08ef(
        CppGCManaged::<PlainTime>::Create_shared_ptr_PlainTime(
            isolate,
            0,
            shared_ptr::<PlainTime, *mut PlainTime>::__Cr_new_T_d58d3(rust_shared),
            allocation_type::kYoung,
        ),
    );
    let new_target_receiver = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSReceiver>(
        new_target,
        SourceLocation::CurrentIfDebug(),
    );
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).internal_To_T_const_85_50569(&raw mut map) {
        return MaybeDirectHandle::<JSTemporalPlainTime>::new_NullMaybeType(kNullMaybe);
    }
    let object =
        DirectHandle::<JSTemporalPlainTime>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSTemporalPlainTime,
        >(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
    JSTemporalPlainTime::initialize_with_wrapped_rust_value(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        managed.internal_op_deref_const_6bcd5(),
    );
    MaybeDirectHandle::<JSTemporalPlainTime>::new_T_259::<JSTemporalPlainTime>(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalPlainYearMonth_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_2678d(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: *mut unique_ptr_PlainYearMonth,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr::<PlainYearMonth, *mut PlainYearMonth>::new_PlainYearMonth_eaf8(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle::<CppGCManaged<PlainYearMonth>>::internal_new_T_674_f08ef(
        CppGCManaged::<PlainYearMonth>::Create_shared_ptr_PlainYearMonth(
            isolate,
            0,
            shared_ptr::<PlainYearMonth, *mut PlainYearMonth>::__Cr_new_T_d58d3(rust_shared),
            allocation_type::kYoung,
        ),
    );
    let new_target_receiver = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSReceiver>(
        new_target,
        SourceLocation::CurrentIfDebug(),
    );
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).internal_To_T_const_85_50569(&raw mut map) {
        return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
    }
    let object =
        DirectHandle::<JSTemporalPlainYearMonth>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSTemporalPlainYearMonth,
        >(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
    JSTemporalPlainYearMonth::initialize_with_wrapped_rust_value(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        managed.internal_op_deref_const_6bcd5(),
    );
    MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_T_259::<JSTemporalPlainYearMonth>(object)
}

pub unsafe fn local_ConstructRustWrappingType_JSTemporalZonedDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_6431a(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: *mut unique_ptr_ZonedDateTime,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // CppGCManaged requires shared ownership
    let mut rust_shared = shared_ptr::<ZonedDateTime, *mut ZonedDateTime>::new_ZonedDateTime_c8de(rust_value);
    let _rust_shared = rt::guard(&raw mut rust_shared);
    let managed = DirectHandle::<CppGCManaged<ZonedDateTime>>::internal_new_T_674_f08ef(
        CppGCManaged::<ZonedDateTime>::Create_shared_ptr_ZonedDateTime(
            isolate,
            0,
            shared_ptr::<ZonedDateTime, *mut ZonedDateTime>::__Cr_new_T_d58d3(rust_shared),
            allocation_type::kYoung,
        ),
    );
    let new_target_receiver = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSReceiver>(
        new_target,
        SourceLocation::CurrentIfDebug(),
    );
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::GetDerivedMap(isolate, target, new_target_receiver).internal_To_T_const_85_50569(&raw mut map) {
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    let object =
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSTemporalZonedDateTime,
        >(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
    JSTemporalZonedDateTime::initialize_with_wrapped_rust_value(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        managed.internal_op_deref_const_6bcd5(),
    );
    MaybeDirectHandle::<JSTemporalZonedDateTime>::new_T_259::<JSTemporalZonedDateTime>(object)
}

/// Helper function to construct a JSType that wraps a RustType (fallible)
pub unsafe fn local_ConstructRustWrappingType_JSTemporalDuration_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_62a87(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_result: *mut result_c981,
) -> MaybeDirectHandle<JSTemporalDuration> {
    let mut rust_value = unique_ptr_Duration::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe::<unique_ptr_Duration>::MoveTo_unique_ptr_Duration_ptr(
        &mut rt::scoped(ExtractRustResult::<Duration>(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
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
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_result: *mut result_unique_ptr_Instant_TemporalError,
) -> MaybeDirectHandle<JSTemporalInstant> {
    let mut rust_value = unique_ptr_Instant::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe::<unique_ptr_Instant>::MoveTo_unique_ptr_Instant_ptr(
        &mut rt::scoped(ExtractRustResult::<Instant>(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle::<JSTemporalInstant>::new_NullMaybeType(kNullMaybe);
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
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_result: *mut result_ad16,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    let mut rust_value = unique_ptr_PlainDate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe::<unique_ptr_PlainDate>::MoveTo_unique_ptr_PlainDate_ptr(
        &mut rt::scoped(ExtractRustResult::<PlainDate>(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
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
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_result: *mut result_a930,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    let mut rust_value = unique_ptr_PlainDateTime::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe::<unique_ptr_PlainDateTime>::MoveTo_unique_ptr_PlainDateTime_ptr(
        &mut rt::scoped(ExtractRustResult::<PlainDateTime>(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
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
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_result: *mut result_ed68,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    let mut rust_value = unique_ptr_PlainMonthDay::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe::<unique_ptr_PlainMonthDay>::MoveTo_unique_ptr_PlainMonthDay_ptr(
        &mut rt::scoped(ExtractRustResult::<PlainMonthDay>(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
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
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_result: *mut result_a136,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    let mut rust_value = unique_ptr_PlainTime::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe::<unique_ptr_PlainTime>::MoveTo_unique_ptr_PlainTime_ptr(
        &mut rt::scoped(ExtractRustResult::<PlainTime>(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainTime>::new_NullMaybeType(kNullMaybe);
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
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_result: *mut result_6482,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    let mut rust_value = unique_ptr_PlainYearMonth::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe::<unique_ptr_PlainYearMonth>::MoveTo_unique_ptr_PlainYearMonth_ptr(
        &mut rt::scoped(ExtractRustResult::<PlainYearMonth>(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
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
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_result: *mut result_c9b7,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    let mut rust_value = unique_ptr_ZonedDateTime::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    let _rust_value = rt::guard(&raw mut rust_value);
    if !Maybe::<unique_ptr_ZonedDateTime>::MoveTo_unique_ptr_ZonedDateTime_ptr(
        &mut rt::scoped(ExtractRustResult::<ZonedDateTime>(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    local_ConstructRustWrappingType_JSTemporalZonedDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_6431a(
        isolate,
        target,
        new_target,
        &raw mut rust_value,
    )
}

/// Most of the time you just need JSType's constructor as the target,
/// these helpers let you skip passing the argument
pub unsafe fn ConstructRustWrappingType_JSTemporalDuration_unique_ptr_Duration_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_Duration,
) -> MaybeDirectHandle<JSTemporalDuration> {
    let ctor = JSTemporalDuration::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalDuration_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c0e3d(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalInstant(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_Instant,
) -> MaybeDirectHandle<JSTemporalInstant> {
    let ctor = JSTemporalInstant::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalInstant_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_e2643(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_PlainDate,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    let ctor = JSTemporalPlainDate::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainDate_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_5c003(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainDateTime_unique_ptr_PlainDateTime_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_PlainDateTime,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    let ctor = JSTemporalPlainDateTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c35ff(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainMonthDay_unique_ptr_PlainMonthDay_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_PlainMonthDay,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    let ctor = JSTemporalPlainMonthDay::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainMonthDay_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_7332a(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainTime_unique_ptr_PlainTime_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_PlainTime,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    let ctor = JSTemporalPlainTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_9231a(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainYearMonth_unique_ptr_PlainYearMonth_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_PlainYearMonth,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    let ctor = JSTemporalPlainYearMonth::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainYearMonth_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_2678d(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalZonedDateTime_unique_ptr_ZonedDateTime_ref(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr_ZonedDateTime,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    let ctor = JSTemporalZonedDateTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalZonedDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_6431a(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_value,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalDuration(
    isolate: *mut Isolate,
    rust_result: *mut result_c981,
) -> MaybeDirectHandle<JSTemporalDuration> {
    let ctor = JSTemporalDuration::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalDuration_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_62a87(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(
    isolate: *mut Isolate,
    rust_result: *mut result_unique_ptr_Instant_TemporalError,
) -> MaybeDirectHandle<JSTemporalInstant> {
    let ctor = JSTemporalInstant::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalInstant_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_36f82(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainDate(
    isolate: *mut Isolate,
    rust_result: *mut result_ad16,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    let ctor = JSTemporalPlainDate::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainDate_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_c118a(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainDateTime(
    isolate: *mut Isolate,
    rust_result: *mut result_a930,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    let ctor = JSTemporalPlainDateTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_44312(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainMonthDay(
    isolate: *mut Isolate,
    rust_result: *mut result_ed68,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    let ctor = JSTemporalPlainMonthDay::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainMonthDay_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_553f9(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainTime(
    isolate: *mut Isolate,
    rust_result: *mut result_a136,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    let ctor = JSTemporalPlainTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_5c2ab(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalPlainYearMonth(
    isolate: *mut Isolate,
    rust_result: *mut result_6482,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    let ctor = JSTemporalPlainYearMonth::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalPlainYearMonth_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_480bf(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_result,
    )
}

pub unsafe fn ConstructRustWrappingType_JSTemporalZonedDateTime(
    isolate: *mut Isolate,
    rust_result: *mut result_c9b7,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    let ctor = JSTemporalZonedDateTime::GetConstructorTarget(isolate);
    local_ConstructRustWrappingType_JSTemporalZonedDateTime_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_4787d(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        rust_result,
    )
}

// ====== Numeric conversions ======

/// Note: All of these IntegralDouble functions MUST
/// be given an integral number, typically obtained via
/// ToIntegerIfIntegral or ToIntegerWithTruncation.
pub unsafe fn CastIntegralDouble_i32(d: f64) -> i32 { rt::f64_to_i32(d) }

pub unsafe fn CastIntegralDouble_i8(d: f64) -> i8 { rt::f64_to_i8(d) }

pub unsafe fn CastIntegralDouble_u8(d: f64) -> u8 { rt::f64_to_u8(d) }

pub unsafe fn CastIntegralDouble_u16(d: f64) -> u16 { rt::f64_to_u16(d) }

pub unsafe fn ClampIntegralDouble_i32(d: f64, min: i32, max: i32) -> i32 {
    let clamped = *clamp_f64(&raw const d, &(min as f64), &(max as f64));
    CastIntegralDouble_i32(clamped)
}

pub unsafe fn ClampIntegralDouble_i8(d: f64, min: i8, max: i8) -> i8 {
    let clamped = *clamp_f64(&raw const d, &(min as f64), &(max as f64));
    CastIntegralDouble_i8(clamped)
}

pub unsafe fn ClampIntegralDouble_u8(d: f64, min: u8, max: u8) -> u8 {
    let clamped = *clamp_f64(&raw const d, &(min as f64), &(max as f64));
    CastIntegralDouble_u8(clamped)
}

pub unsafe fn ClampIntegralDouble_u16(d: f64, min: u16, max: u16) -> u16 {
    let clamped = *clamp_f64(&raw const d, &(min as f64), &(max as f64));
    CastIntegralDouble_u16(clamped)
}

pub unsafe fn ClampIntegralDoubleToRange_i32(d: f64) -> i32 { ClampIntegralDouble_i32(d, i32::MIN, i32::MAX) }

pub unsafe fn ClampIntegralDoubleToRange_i8(d: f64) -> i8 { ClampIntegralDouble_i8(d, i8::MIN, i8::MAX) }

pub unsafe fn CheckDoubleInRange_i32(isolate: *mut Isolate, d: f64) -> Maybe<i32> {
    if !IsValueInRangeForNumericType_i32_f64(d) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<22>(
                        Isolate::factory(isolate),
                        kIntegerOutOfRange.p(),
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
        return Maybe::<i32>::v8_new_NullMaybeType_bc55d(kNullMaybe);
    }
    v8_Just_T_148_b0ff5::<i32>(CastIntegralDouble_i32(d))
}

pub unsafe fn CheckDoubleInRange_u8(isolate: *mut Isolate, d: f64) -> Maybe<u8> {
    if !IsValueInRangeForNumericType_u8_f64(d) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<22>(
                        Isolate::factory(isolate),
                        kIntegerOutOfRange.p(),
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
        return Maybe::<u8>::v8_new_NullMaybeType_ea9f7(kNullMaybe);
    }
    v8_Just_T_148_b0ff5::<u8>(CastIntegralDouble_u8(d))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-tointegerifintegral
pub unsafe fn ToIntegerIfIntegral(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<f64> {
    // 1. Let number be ? ToNumber(argument).
    let mut number = DirectHandle_Number::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, argument).internal_To_T_const_289_0bbc7(&raw mut number) {
        return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
    }
    let number_double = Object::NumberValue_Tagged_Number(number.internal_op_deref_const_8c205());
    // 2. If number is not an integral Number, throw a RangeError exception.
    if !isfinite_f64(number_double) || rt::math::nearbyint(number_double) != number_double {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<25>(
                        Isolate::factory(isolate),
                        kFiniteInteger.p(),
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
        return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
    }
    // 3. Return ℝ(number).
    v8_Just_T_140_d378b::<f64>(number_double)
}

/// temporal_rs currently accepts integer types in cases where
/// the spec uses a double (and bounds-checks later). This helper
/// allows safely converting objects to some known integer type.
///
/// TODO(manishearth) This helper should be removed when it is unnecessary.
/// Tracked in https://github.com/boa-dev/temporal/issues/334
pub unsafe fn ToIntegerTypeIfIntegral_isize(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<isize> {
    let mut d = 0.0f64;
    if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerIfIntegral(isolate, argument), &raw mut d) {
        return Maybe::<isize>::v8_new_NullMaybeType_4eb7b(kNullMaybe);
    }
    if !IsValueInRangeForNumericType_isize_f64(d) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<22>(
                        Isolate::factory(isolate),
                        kIntegerOutOfRange.p(),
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
        return Maybe::<isize>::v8_new_NullMaybeType_4eb7b(kNullMaybe);
    }
    v8_Just_T_148_b0ff5::<isize>(rt::f64_to_isize(d))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-tointegerwithtruncation
pub unsafe fn ToIntegerWithTruncation(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<f64> {
    // 1. Let number be ? ToNumber(argument).
    let mut number = DirectHandle_Number::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, argument).internal_To_T_const_289_0bbc7(&raw mut number) {
        return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
    }
    let number_double = Object::NumberValue_Tagged_Number(number.internal_op_deref_const_8c205());
    // 2. If number is NaN, +∞𝔽 or -∞𝔽, throw a RangeError exception.
    if !isfinite_f64(number_double) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<25>(
                        Isolate::factory(isolate),
                        kFiniteInteger.p(),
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
        return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
    }
    // 3. Return truncate(number).
    v8_Just_T_148_b0ff5::<f64>(rt::math::trunc(number_double))
}

pub unsafe fn ToIntegerWithTruncation_plain(p0: *mut Isolate, p1: usize) -> Maybe<f64> {
    ToIntegerWithTruncation(p0, rt::same_bytes(p1))
}

/// Same as ToIntegerWithTruncation, but returns 0 when undefined
pub unsafe fn ToIntegerWithTruncationOrZero(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<f64> {
    if IsUndefined(argument.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_148_b0ff5::<f64>(0.0);
    }
    ToIntegerWithTruncation(isolate, argument)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-topositiveintegerwithtruncation
pub unsafe fn ToPositiveIntegerWithTruncation(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<f64> {
    // 1. Let integer be ?ToIntegerWithTruncation(argument).
    let mut integer = 0.0f64;
    if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, argument), &raw mut integer) {
        return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
    }
    // 2. If integer is ≤ 0, throw a RangeError exception
    if integer <= 0.0 {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<27>(
                        Isolate::factory(isolate),
                        c"Expected positive integer.".as_ptr() as *const [i8; 27],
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
        return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
    }
    // 3. Return integer.
    v8_Just_T_140_d378b::<f64>(integer)
}

pub unsafe fn ToPositiveIntegerWithTruncation_plain(p0: *mut Isolate, p1: usize) -> Maybe<f64> {
    ToPositiveIntegerWithTruncation(p0, rt::same_bytes(p1))
}

pub const kU64HighBitMask: usize = 1 << 63;

/// Throws RangeErrors for out-of-range BigInts, checking IsValidEpochNanoseconds
pub unsafe fn GetI128FromBigInt(
    isolate: *mut Isolate,
    bigint: DirectHandle<BigInt>,
) -> Maybe<temporal_rs_I128Nanoseconds> {
    if BigInt::Words64Count(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > 2 {
        // 3. ! IsValidEpochNanoseconds(epochNanoseconds) is false, throw a
        // RangeError exception.
        //
        // This only performs part of the check, the rest of it is done below with
        // is_valid()
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<26>(
                        Isolate::factory(isolate),
                        GetI128FromBigInt_kNSOutOfRange.p(),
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
        return Maybe::<temporal_rs_I128Nanoseconds>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    let mut words: [usize; 2] = [0, 0];
    let mut word_count: u32 = 2;
    let mut sign_bit: i32 = 0;
    BigInt::ToWordsArray64(
        bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw mut sign_bit,
        &raw mut word_count,
        &raw mut words as *mut usize,
    );
    if (words[1] & kU64HighBitMask) != 0 {
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<26>(
                        Isolate::factory(isolate),
                        GetI128FromBigInt_kNSOutOfRange.p(),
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
        return Maybe::<temporal_rs_I128Nanoseconds>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    let mut high = words[1];
    if sign_bit == 1 {
        high |= kU64HighBitMask;
    }
    let mut ns = rt::room!(temporal_rs_I128Nanoseconds);
    ns.high = high;
    ns.low = words[0];
    if !ns.is_valid() {
        let isolate_4 = isolate;
        Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_4),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<26>(
                        Isolate::factory(isolate),
                        GetI128FromBigInt_kNSOutOfRange.p(),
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
        return Maybe::<temporal_rs_I128Nanoseconds>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    v8_Just_T_140_d378b::<temporal_rs_I128Nanoseconds>(ns)
}

pub static GetI128FromBigInt_kNSOutOfRange: rt::Const<[i8; 26]> =
    rt::Const::new(rt::chars(b"Nanoseconds out of range."));

pub unsafe fn I128ToBigInt(isolate: *mut Isolate, ns: temporal_rs_I128Nanoseconds) -> MaybeDirectHandle<BigInt> {
    let mut words = rt::room!([usize; 2]);
    let sign_bit: bool;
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
    // 4. If millisecond < 0 or millisecond > 999, then
    // a. Return false.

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

/// https://tc39.es/proposal-temporal/#sec-temporal-isodaysinmonth
pub unsafe fn ISODaysInMonth(year: i32, month: u8) -> i8 {
    match month {
        // 1. If month is 1, 3, 5, 7, 8, 10, or 12, return 31.
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        // 4. Return 28 + MathematicalInLeapYear(EpochTimeForYear(year)).
        2 => {
            if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) {
                29
            } else {
                28
            }
        }
        // 2. If month is 4, 6, 9, or 11, return 30.
        _ => 30,
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-isvalidisodate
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

pub unsafe fn ToMonthCode_plain(p0: *mut Maybe<string>, p1: *mut Isolate, p2: usize) {
    ToMonthCode(p0, p1, rt::same_bytes(p2))
}

// ====== Options getters ======

/// https://tc39.es/proposal-temporal/#sec-temporal-tomonthcode
pub unsafe fn ToMonthCode(ret: *mut Maybe<string>, isolate: *mut Isolate, argument: DirectHandle<Object>) {
    // 1. Let monthCode be ?ToPrimitive(argument, string).
    let mut mc_prim = DirectHandle::<Object>::new();
    if IsJSReceiver(argument.internal_op_deref_const_1a7e3()) {
        if !JSReceiver::ToPrimitive_DirectHandle(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(argument, SourceLocation::CurrentIfDebug()),
            to_primitive_hint::kString,
        )
        .internal_To_T_const_289_0bbc7(&raw mut mc_prim)
        {
            Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
            return;
        }
    } else {
        mc_prim = argument;
    }
    // 2. If monthCode is not a String, throw a TypeError exception.
    if !IsString(mc_prim.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<25>(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
        return;
    }
    rt::local!(month_code, string);
    String_::ToStdString(
        month_code,
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            mc_prim.internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
    );
    let _month_code = rt::guard(month_code);
    // 3. If the length of monthCode is not 3 or 4, throw a RangeError exception.
    if string::__Cr_size_const_a6eef(month_code) != 3 && string::__Cr_size_const_a6eef(month_code) != 4 {
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<25>(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
        return;
    }
    // 4. If the first code unit of monthCode is not 0x004D (LATIN CAPITAL LETTER
    // M), throw a RangeError exception.
    if *string::__Cr_op_index_usize_7901d(month_code, 0) as u8 != b'M' {
        let isolate_4 = isolate;
        Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_4),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<25>(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
        return;
    }
    // 5. If the second code unit of monthCode is not in the inclusive interval
    // from 0x0030 (DIGIT ZERO) to 0x0039 (DIGIT NINE), throw a RangeError
    // exception.
    if *string::__Cr_op_index_usize_7901d(month_code, 1) < b'0' as i8
        || *string::__Cr_op_index_usize_7901d(month_code, 1) > b'9' as i8
    {
        let isolate_5 = isolate;
        Isolate::Throw(
            isolate_5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_5),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<25>(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
        return;
    }
    // 6. If the third code unit of monthCode is not in the inclusive interval
    // from 0x0030 (DIGIT ZERO) to 0x0039 (DIGIT NINE), throw a RangeError
    // exception.
    if *string::__Cr_op_index_usize_7901d(month_code, 2) < b'0' as i8
        || *string::__Cr_op_index_usize_7901d(month_code, 2) > b'9' as i8
    {
        let isolate_6 = isolate;
        Isolate::Throw(
            isolate_6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_6),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<25>(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
        return;
    }
    // 7. If the length of monthCode is 4 and the fourth code unit of monthCode is
    // not 0x004C (LATIN CAPITAL LETTER L), throw a RangeError exception.
    if string::__Cr_size_const_a6eef(month_code) == 4 && *string::__Cr_op_index_usize_7901d(month_code, 3) as u8 != b'L'
    {
        let isolate_7 = isolate;
        Isolate::Throw(
            isolate_7,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_7),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<25>(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
        return;
    }
    // 8. Let monthCodeDigits be the substring of monthCode from 1 to 3.
    // 9. Let monthCodeInteger be ℝ(StringToNumber(monthCodeDigits)).
    // 10. If monthCodeInteger is 0 and the length of monthCode is not 4, throw a
    // RangeError exception.
    if *string::__Cr_op_index_usize_7901d(month_code, 1) as u8 == b'0'
        && *string::__Cr_op_index_usize_7901d(month_code, 2) as u8 == b'0'
        && string::__Cr_size_const_a6eef(month_code) != 4
    {
        let isolate_8 = isolate;
        Isolate::Throw(
            isolate_8,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_8),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<25>(
                        Isolate::factory(isolate),
                        ToMonthCode_kMonthCodeOutOfRange.p(),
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
        Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
        return;
    }
    // 11. Return monthCode.
    Just_string(ret, month_code);
}

pub static ToMonthCode_kMonthCodeOutOfRange: rt::Const<[i8; 25]> =
    rt::Const::new(rt::chars(b"Month code out of range."));

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaloverflow
/// Also handles the undefined check from GetOptionsObject
pub unsafe fn ToTemporalOverflowHandleUndefined(
    isolate: *mut Isolate,
    maybe_options: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<temporal_rs_ArithmeticOverflow> {
    let mut options = DirectHandle::<Object>::new();
    // Default is "constrain"
    if !maybe_options.internal_ToHandle_T_const_282_87837(&raw mut options)
        || IsUndefined(options.internal_op_deref_const_1a7e3())
    {
        return v8_Just_T_148_b0ff5::<temporal_rs_ArithmeticOverflow>(temporal_rs_ArithmeticOverflow::new_Value(
            temporal_rs_ArithmeticOverflow::Constrain,
        ));
    }
    let overflow_ident =
        FactoryBase::<Factory>::internal_overflow_string_55345(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
    if !IsJSReceiver(options.internal_op_deref_const_1a7e3()) {
        // (GetOptionsObject) 3. Throw a TypeError exception.
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporalWithArg,
                    Factory::NewStringFromStaticChars::<23>(
                        Isolate::factory(isolate),
                        kOptionMustBeObject.p(),
                        allocation_type::kYoung,
                    ),
                    overflow_ident,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<temporal_rs_ArithmeticOverflow>::v8_new_NullMaybeType_5d52a(kNullMaybe);
    }
    // 2. Return ? GetOption(options, "overflow", « String », « "constrain",
    // "reject" », "constrain").
    GetStringOption_ArithmeticOverflow(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(options, SourceLocation::CurrentIfDebug()),
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(overflow_ident),
        method_name,
        span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"constrain".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"reject".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ])),
        __Cr_span_af3c9::<temporal_rs_ArithmeticOverflow, *const temporal_rs_ArithmeticOverflow>::new_T_461::<2>(
            &__Cr_to_array_T_584_b10eb::<temporal_rs_ArithmeticOverflow>(&mut [
                temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Constrain),
                temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Reject),
            ]),
        ),
        __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::new_Value_ref(temporal_rs_ArithmeticOverflow::Constrain),
    )
}

// https://tc39.es/proposal-temporal/#sec-temporal-getdirectionoption

pub unsafe fn GetDirectionOption(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<temporal_rs_TransitionDirection> {
    // 1. Let stringValue be ? GetOption(options, "direction", string, « "next",
    // "previous" », required).
    let mut dir = temporal_rs_TransitionDirection::new();
    if !Maybe::<temporal_rs_TransitionDirection>::v8_To_T_const_78c1d(
        &GetStringOption_TransitionDirection(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSReceiver>(
                options,
                SourceLocation::CurrentIfDebug(),
            ),
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_direction_string_d3c21(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            method_name,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"next".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"previous".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<temporal_rs_TransitionDirection, *const temporal_rs_TransitionDirection>::new_T_461::<2>(
                &__Cr_to_array_T_584_b10eb::<temporal_rs_TransitionDirection>(&mut [
                    temporal_rs_TransitionDirection::new_Value(temporal_rs_TransitionDirection::Next),
                    temporal_rs_TransitionDirection::new_Value(temporal_rs_TransitionDirection::Previous),
                ]),
            ),
            __Cr_optional_15d95::<temporal_rs_TransitionDirection>::__Cr_new_nullopt_t_7c9c5(nullopt),
        ),
        &raw mut dir,
    ) {
        return Maybe::<temporal_rs_TransitionDirection>::v8_new_NullMaybeType_a06da(kNullMaybe);
    }
    v8_Just_T_140_d378b::<temporal_rs_TransitionDirection>(dir)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporaldisambiguationoption
/// Also handles the undefined check from GetOptionsObject
pub unsafe fn GetTemporalDisambiguationOptionHandleUndefined(
    isolate: *mut Isolate,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<temporal_rs_Disambiguation> {
    // Default is "compatible"
    if IsUndefined(options.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_148_b0ff5::<temporal_rs_Disambiguation>(temporal_rs_Disambiguation::new_Value(
            temporal_rs_Disambiguation::Compatible,
        ));
    }
    let disambiguation_ident = FactoryBase::<Factory>::internal_disambiguation_string_18351(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    );
    if !IsJSReceiver(options.internal_op_deref_const_1a7e3()) {
        // (GetOptionsObject) 3. Throw a TypeError exception.
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporalWithArg,
                    Factory::NewStringFromStaticChars::<23>(
                        Isolate::factory(isolate),
                        kOptionMustBeObject.p(),
                        allocation_type::kYoung,
                    ),
                    disambiguation_ident,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<temporal_rs_Disambiguation>::v8_new_NullMaybeType_9209a(kNullMaybe);
    }
    // 1. Let stringValue be ?GetOption(options, "disambiguation", string, «
    // "compatible", "earlier", "later", "reject" », "compatible").
    GetStringOption_Disambiguation(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(options, SourceLocation::CurrentIfDebug()),
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(disambiguation_ident),
        method_name,
        span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"compatible".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"earlier".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"later".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"reject".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ])),
        __Cr_span_af3c9::<temporal_rs_Disambiguation, *const temporal_rs_Disambiguation>::new_T_461::<4>(
            &__Cr_to_array_T_584_5f021::<temporal_rs_Disambiguation>(&mut [
                temporal_rs_Disambiguation::new_Value(temporal_rs_Disambiguation::Compatible),
                temporal_rs_Disambiguation::new_Value(temporal_rs_Disambiguation::Earlier),
                temporal_rs_Disambiguation::new_Value(temporal_rs_Disambiguation::Later),
                temporal_rs_Disambiguation::new_Value(temporal_rs_Disambiguation::Reject),
            ]),
        ),
        __Cr_optional_15d95::<temporal_rs_Disambiguation>::__Cr_new_Value_0_Value_ref_389_f910e(
            temporal_rs_Disambiguation::Compatible,
        ),
    )
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporaloffsetoption
/// Also handles the undefined check from GetOptionsObject
pub unsafe fn GetTemporalOffsetOptionHandleUndefined(
    isolate: *mut Isolate,
    options: DirectHandle<Object>,
    fallback: temporal_rs_OffsetDisambiguation,
    method_name: *const i8,
) -> Maybe<temporal_rs_OffsetDisambiguation> {
    // Default is fallback
    if IsUndefined(options.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_140_d378b::<temporal_rs_OffsetDisambiguation>(fallback);
    }
    let offset_ident =
        FactoryBase::<Factory>::internal_offset_string_8084e(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
    if !IsJSReceiver(options.internal_op_deref_const_1a7e3()) {
        // (GetOptionsObject) 3. Throw a TypeError exception.
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporalWithArg,
                    Factory::NewStringFromStaticChars::<23>(
                        Isolate::factory(isolate),
                        kOptionMustBeObject.p(),
                        allocation_type::kYoung,
                    ),
                    offset_ident,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<temporal_rs_OffsetDisambiguation>::v8_new_NullMaybeType_7c0bb(kNullMaybe);
    }
    // 5. Let stringValue be ? GetOption(options, "offset", string, « "prefer",
    // "use", "ignore", "reject" », stringFallback).
    GetStringOption_OffsetDisambiguation(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(options, SourceLocation::CurrentIfDebug()),
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(offset_ident),
        method_name,
        span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prefer".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"use".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ignore".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"reject".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ])),
        __Cr_span_af3c9::<temporal_rs_OffsetDisambiguation, *const temporal_rs_OffsetDisambiguation>::new_T_461::<4>(
            &__Cr_to_array_T_584_5f021::<temporal_rs_OffsetDisambiguation>(&mut [
                temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Prefer),
                temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Use),
                temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Ignore),
                temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Reject),
            ]),
        ),
        __Cr_optional_15d95::<temporal_rs_OffsetDisambiguation>::__Cr_new_T_389_124fd(fallback),
    )
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalfractionalseconddigitsoption
pub unsafe fn GetTemporalFractionalSecondDigitsOption(
    isolate: *mut Isolate,
    normalized_options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<temporal_rs_Precision> {
    let auto_val = temporal_rs_Precision {
        is_minute: false,
        precision: __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt),
    };
    let factory = Isolate::factory(isolate);
    // 1. Let digitsValue be ?Get(options, "fractionalSecondDigits").
    let mut digits_val = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        normalized_options,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_fractionalSecondDigits_string_d6a1e(factory as *mut FactoryBase<Factory>),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut digits_val)
    {
        return Maybe::<temporal_rs_Precision>::v8_new_NullMaybeType_4a59e(kNullMaybe);
    }
    // 2. If digitsValue is undefined, return auto.
    if IsUndefined(digits_val.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_140_d378b::<temporal_rs_Precision>(auto_val);
    }
    // 3. If digitsValue is not a Number, then
    if !IsNumber(digits_val.internal_op_deref_const_1a7e3()) {
        let mut string = DirectHandle::<String_>::new();
        if !Object::ToString_Object_DirectHandle(isolate, digits_val).internal_To_T_const_289_0bbc7(&raw mut string) {
            return Maybe::<temporal_rs_Precision>::v8_new_NullMaybeType_4a59e(kNullMaybe);
        }
        //  a. If ? ToString(digitsValue) is not "auto", throw a RangeError
        //  exception.
        if !String_::Equals_Isolate_ptr(
            isolate,
            string,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_auto_string_dedf1(factory as *mut FactoryBase<Factory>),
            ),
        ) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<InternalizedString>(
                        Isolate::factory(isolate_2),
                        message_template::kPropertyValueOutOfRange,
                        FactoryBase::<Factory>::internal_fractionalSecondDigits_string_d6a1e(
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
            return Maybe::<temporal_rs_Precision>::v8_new_NullMaybeType_4a59e(kNullMaybe);
        }
        //  b. Return auto.
        return v8_Just_T_140_d378b::<temporal_rs_Precision>(auto_val);
    }
    // 4. If digitsValue is NaN, +∞𝔽, or -∞𝔽, throw a RangeError exception.
    let digits_num = internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, HeapNumber>>(
        digits_val.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    let digits_float = Object::NumberValue_Tagged_Number(digits_num);
    if isnan_f64(digits_float) || isinf_f64(digits_float) {
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<InternalizedString>(
                    Isolate::factory(isolate_3),
                    message_template::kPropertyValueOutOfRange,
                    FactoryBase::<Factory>::internal_fractionalSecondDigits_string_d6a1e(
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
        return Maybe::<temporal_rs_Precision>::v8_new_NullMaybeType_4a59e(kNullMaybe);
    }
    // 5. Let digitCount be floor(ℝ(digitsValue)).
    let digit_count: f64 = rt::math::floor(digits_float);
    // 6. If digitCount < 0 or digitCount > 9, throw a RangeError exception.
    if digit_count < 0.0 || digit_count > 9.0 {
        let isolate_4 = isolate;
        Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<InternalizedString>(
                    Isolate::factory(isolate_4),
                    message_template::kPropertyValueOutOfRange,
                    FactoryBase::<Factory>::internal_fractionalSecondDigits_string_d6a1e(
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
        return Maybe::<temporal_rs_Precision>::v8_new_NullMaybeType_4a59e(kNullMaybe);
    }
    let clamped = CastIntegralDouble_u8(digit_count);
    v8_Just_T_148_b0ff5::<temporal_rs_Precision>(temporal_rs_Precision {
        is_minute: false,
        precision: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(clamped),
    })
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalunitvaluedoption
pub unsafe fn GetTemporalUnitValuedOption(
    isolate: *mut Isolate,
    normalized_options: DirectHandle<JSReceiver>,
    key: DirectHandle<String_>,
    default_value: DefaultValue,
    method_name: *const i8,
) -> Maybe<__Cr_optional_15d95<temporal_rs_Unit>> {
    // 1. Let allowedStrings be a List containing all values in the "Singular
    // property name" and "Plural property name" columns of Table 21, except the
    // header row.
    // 2. Append "auto" to allowedStrings.
    // 3. NOTE: For each singular Temporal unit name that is contained within
    // allowedStrings, the corresponding plural name is also contained within it.

    // 4. If default is unset, then
    // a. Let defaultValue be undefined.

    let mut wrapped_default =
        __Cr_optional_15d95::<__Cr_optional_15d95<temporal_rs_Unit>>::__Cr_new_nullopt_t_7c9c5(nullopt);
    if default_value == default_value::kUnset {
        // GetStringOption treats a null default as REQUIRED
        // however, we also wish to handle undefined/UNSET here, which we
        // represent as a None value in the inner optional
        wrapped_default =
            __Cr_make_optional_T_67_66c65::<__Cr_optional_15d95<temporal_rs_Unit>>(__Cr_optional_15d95::<
                temporal_rs_Unit,
            >::__Cr_new_nullopt_t_7c9c5(
                nullopt
            ));
    }
    // 6. Let value be ? GetOption(options, key, string, allowedStrings,
    // defaultValue).

    let mut value = __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
    if !Maybe::<__Cr_optional_15d95<u32>>::v8_To_T_const_7ef9b(
        &GetStringOption_optional_Value(
            isolate,
            normalized_options,
            key,
            method_name,
            span_const_string_view::new_T_461::<21>(GetTemporalUnitValuedOption_strs.p()),
            span_const_optional_Value::new_T_461::<21>(GetTemporalUnitValuedOption_enums.p()),
            {
                rt::local!(v_1, __Cr_optional_15d95<__Cr_optional_15d95<u32>>);
                __Cr_optional_15d95::<__Cr_optional_15d95<u32>>::ctor_optional_Unit_0(v_1, &raw const wrapped_default);
                *v_1
            },
        ),
        &raw mut value,
    ) {
        return Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_new_NullMaybeType_aa2cc(kNullMaybe);
    }
    // 7. If value is undefined, return unset.
    // 8. If value is "auto", return auto.
    // 9. Return the value in the "Value" column of Table 21 corresponding to the
    // row with value in its "Singular property name" or "Plural property name"
    // column.
    if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        v8_Just_T_148_b0ff5::<__Cr_optional_15d95<temporal_rs_Unit>>(
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_T_389_124fd(temporal_rs_Unit::new(
                *__Cr_optional_15d95::<u32>::__Cr_value_f7c19(&raw mut value),
            )),
        )
    } else {
        v8_Just_T_148_b0ff5::<__Cr_optional_15d95<temporal_rs_Unit>>(
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        )
    }
}

// 1. Let allowedStrings be a List containing all values in the "Singular
// property name" and "Plural property name" columns of Table 21, except the
// header row.
// 2. Append "auto" to allowedStrings.
// 3. NOTE: For each singular Temporal unit name that is contained within
// allowedStrings, the corresponding plural name is also contained within it.

pub static GetTemporalUnitValuedOption_strs: rt::Const<array_string_view_21> = rt::Const::new(array_string_view_21 {
    __elems_: [
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"year".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"month".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"week".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> { __data_: c"day".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"hour".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"minute".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"second".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"millisecond".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"microsecond".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"nanosecond".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"auto".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"years".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"months".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"weeks".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"days".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"hours".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"minutes".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"seconds".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"milliseconds".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"microseconds".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"nanoseconds".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
    ],
});

pub static GetTemporalUnitValuedOption_enums: rt::Const<array_optional_Value_21> =
    rt::Const::new(array_optional_Value_21 {
        __elems_: [
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Year,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Month,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Week,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Day,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Hour,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Minute,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Second,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Millisecond,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Microsecond,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Nanosecond,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Auto,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Year,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Month,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Week,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Day,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Hour,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Minute,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Second,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Millisecond,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Microsecond,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            __Cr_optional_15d95::<u32> {
                base: __Cr___optional_move_assign_base_0df29::<u32> {
                    base: __Cr___optional_copy_assign_base_754c9::<u32> {
                        base: __optional_move_base_Value_1 {
                            base: __Cr___optional_copy_base_def05::<u32> {
                                base: __optional_storage_base_Value {
                                    base: __Cr___optional_destruct_base_48189::<u32> {
                                        __val_: temporal_rs_Unit::Nanosecond,
                                        __engaged_: true,
                                    },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
        ],
    });

pub unsafe fn ValidateTemporalUnitValue(
    isolate: *mut Isolate,
    mut value_or_unset: __Cr_optional_15d95<temporal_rs_Unit>,
    unit_group: UnitGroup,
    extra_values: __Cr_optional_15d95<temporal_rs_Unit>,
) -> Maybe_void {
    // 1. If value is unset, return unused.
    if !value_or_unset.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return JustVoid();
    }
    let value = *__Cr_optional_15d95::<temporal_rs_Unit>::__Cr_value_f7c19(&raw mut value_or_unset);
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
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<27>(
                            Isolate::factory(isolate),
                            c"Auto unit not allowed here".as_ptr() as *const [i8; 27],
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
            Maybe_void::new_NullMaybeType(kNullMaybe)
        }
        temporal_rs_Unit::Year | temporal_rs_Unit::Month | temporal_rs_Unit::Week | temporal_rs_Unit::Day => {
            if unit_group == unit_group::kDate || unit_group == unit_group::kDateTime {
                JustVoid()
            } else {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<34>(
                                Isolate::factory(isolate),
                                c"Found date unit, expect time unit".as_ptr() as *const [i8; 34],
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
                Maybe_void::new_NullMaybeType(kNullMaybe)
            }
        }
        _ => {
            if unit_group == unit_group::kTime || unit_group == unit_group::kDateTime {
                return JustVoid();
            }
            let isolate_4 = isolate;
            Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_4),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<34>(
                            Isolate::factory(isolate),
                            c"Found date unit, expect time unit".as_ptr() as *const [i8; 34],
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
            Maybe_void::new_NullMaybeType(kNullMaybe)
        }
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-canonicalizecalendar
pub unsafe fn CanonicalizeCalendar(
    isolate: *mut Isolate,
    calendar: DirectHandle<String_>,
) -> Maybe<temporal_rs_AnyCalendarKind> {
    rt::local!(s, string);
    String_::ToStdString(s, calendar.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _s = rt::guard(s);
    // 2. If calendars does not contain the ASCII-lowercase of id, throw a
    // RangeError exception.
    transform(string::__Cr_begin_97e26(s), string::end(s), string::__Cr_begin_97e26(s), Some(tolower));
    let mut cal = temporal_rs_AnyCalendarKind::get_for_str(string::to_string_view(s));
    if !cal.base.base.base.base.base.__Cr_has_value_const_bef97() {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_MessageTemplate_T_T_1090::<String_, String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporalWithArg,
                    Factory::NewStringFromStaticChars::<22>(
                        Isolate::factory(isolate),
                        c"Unknown calendar type".as_ptr() as *const [i8; 22],
                        allocation_type::kYoung,
                    ),
                    calendar,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<temporal_rs_AnyCalendarKind>::v8_new_NullMaybeType_4d9e5(kNullMaybe);
    }
    // Other steps unnecessary, we're not storing these as -u- values but rather
    // as enums.
    v8_Just_T_140_d378b::<temporal_rs_AnyCalendarKind>(
        *__Cr_optional_15d95::<temporal_rs_AnyCalendarKind>::__Cr_value_f7c19(&raw mut cal),
    )
}

/// https://tc39.es/proposal-temporal/#sec-temporal-getroundingincrementoption
pub unsafe fn GetRoundingIncrementOption(
    isolate: *mut Isolate,
    normalized_options: DirectHandle<JSReceiver>,
) -> Maybe<u32> {
    let mut value = DirectHandle::<Object>::new();
    // 1. Let value be ? Get(options, "roundingIncrement").
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        normalized_options,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_roundingIncrement_string_07407(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return Maybe::<u32>::v8_new_NullMaybeType_63471(kNullMaybe);
    }
    // 2. If value is undefined, return 1𝔽.
    if IsUndefined(value.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_148_b0ff5::<u32>(1);
    }
    // 3. Let integerIncrement be ? ToIntegerWithTruncation(value).
    let mut integer_increment = 0.0f64;
    if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, value), &raw mut integer_increment) {
        return Maybe::<u32>::v8_new_NullMaybeType_63471(kNullMaybe);
    }
    // 4. If integerIncrement < 1 or integerIncrement > 10**9, throw a RangeError
    // exception.
    if integer_increment < 1.0 || integer_increment > 1e9 {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<22>(
                        Isolate::factory(isolate),
                        kIntegerOutOfRange.p(),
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
        return Maybe::<u32>::v8_new_NullMaybeType_63471(kNullMaybe);
    }
    v8_Just_T_148_b0ff5::<u32>(rt::f64_to_u32(integer_increment))
}

/// sec-temporal-getroundingmodeoption
pub unsafe fn GetRoundingModeOption(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    fallback: temporal_rs_RoundingMode,
    method_name: *const i8,
) -> Maybe<temporal_rs_RoundingMode> {
    // 1. Return ? GetOption(normalizedOptions, "roundingMode", "string", «
    // "ceil", "floor", "expand", "trunc", "halfCeil", "halfFloor", "halfExpand",
    // "halfTrunc", "halfEven" », fallback).

    GetStringOption_RoundingMode(
        isolate,
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_roundingMode_string_e1a70(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        method_name,
        span_const_string_view::new_T_461::<9>(&to_array_const_string_view_9(&[
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ceil".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"floor".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"expand".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"trunc".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"halfCeil".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"halfFloor".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"halfExpand".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"halfTrunc".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"halfEven".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ])),
        __Cr_span_af3c9::<temporal_rs_RoundingMode, *const temporal_rs_RoundingMode>::new_T_461::<9>(
            GetRoundingModeOption_values.p(),
        ),
        __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(fallback),
    )
}

// 1. Return ? GetOption(normalizedOptions, "roundingMode", "string", «
// "ceil", "floor", "expand", "trunc", "halfCeil", "halfFloor", "halfExpand",
// "halfTrunc", "halfEven" », fallback).

pub static GetRoundingModeOption_values: rt::Const<__Cr_array_b7f31<temporal_rs_RoundingMode, 9>> =
    rt::Const::new(__Cr_array_b7f31::<temporal_rs_RoundingMode, 9> {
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

/// https://tc39.es/proposal-temporal/#sec-temporal-getshowoffsetoption
pub unsafe fn GetTemporalShowOffsetOption(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<temporal_rs_DisplayOffset> {
    // 1. Let stringValue be ?GetOption(options, "offset", string, « "auto",
    // "never" », "auto").
    // 2. If stringValue is "never", return never.
    // 3. Return auto.
    GetStringOption_DisplayOffset(
        isolate,
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_offset_string_8084e(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        method_name,
        span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"auto".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"never".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ])),
        __Cr_span_af3c9::<temporal_rs_DisplayOffset, *const temporal_rs_DisplayOffset>::new_T_461::<2>(
            GetTemporalShowOffsetOption_values.p(),
        ),
        __Cr_optional_15d95::<temporal_rs_DisplayOffset>::__Cr_new_Value_0_Value_ref_389_ce728(
            temporal_rs_DisplayOffset::Auto,
        ),
    )
}

/// 1. Let stringValue be ?GetOption(options, "offset", string, « "auto",
/// "never" », "auto").
/// 2. If stringValue is "never", return never.
/// 3. Return auto.
pub static GetTemporalShowOffsetOption_values: rt::Const<__Cr_array_b7f31<temporal_rs_DisplayOffset, 2>> =
    rt::Const::new(__Cr_array_b7f31::<temporal_rs_DisplayOffset, 2> {
        __elems_: [
            temporal_rs_DisplayOffset { value: temporal_rs_DisplayOffset::Auto },
            temporal_rs_DisplayOffset { value: temporal_rs_DisplayOffset::Never },
        ],
    });

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalshowtimezonenameoption
pub unsafe fn GetTemporalShowTimeZoneNameOption(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<temporal_rs_DisplayTimeZone> {
    // 1. Let stringValue be ? GetOption(options, "timeZoneName", string, «
    // "auto", "never", "critical" », "auto").
    // 2. If stringValue is "never", return never.
    // 3. If stringValue is "critical", return critical.
    GetStringOption_DisplayTimeZone(
        isolate,
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_timeZoneName_string_dd3a8(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        method_name,
        span_const_string_view::new_T_461::<3>(&to_array_const_string_view_3(&[
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"auto".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"never".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"critical".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ])),
        __Cr_span_af3c9::<temporal_rs_DisplayTimeZone, *const temporal_rs_DisplayTimeZone>::new_T_461::<3>(
            GetTemporalShowTimeZoneNameOption_values.p(),
        ),
        __Cr_optional_15d95::<temporal_rs_DisplayTimeZone>::__Cr_new_Value_0_Value_ref_389_ab168(
            temporal_rs_DisplayTimeZone::Auto,
        ),
    )
}

/// 1. Let stringValue be ? GetOption(options, "timeZoneName", string, «
/// "auto", "never", "critical" », "auto").
/// 2. If stringValue is "never", return never.
/// 3. If stringValue is "critical", return critical.
pub static GetTemporalShowTimeZoneNameOption_values: rt::Const<__Cr_array_b7f31<temporal_rs_DisplayTimeZone, 3>> =
    rt::Const::new(__Cr_array_b7f31::<temporal_rs_DisplayTimeZone, 3> {
        __elems_: [
            temporal_rs_DisplayTimeZone { value: temporal_rs_DisplayTimeZone::Auto },
            temporal_rs_DisplayTimeZone { value: temporal_rs_DisplayTimeZone::Never },
            temporal_rs_DisplayTimeZone { value: temporal_rs_DisplayTimeZone::Critical },
        ],
    });

/// https://tc39.es/proposal-temporal/#sec-temporal-getdifferencesettings
///
/// This does not perform any validity checks, it only does the minimum needed
/// to construct a DifferenceSettings object. temporal_rs handles the rest
pub unsafe fn GetDifferenceSettingsWithoutChecks(
    isolate: *mut Isolate,
    options_obj: DirectHandle<Object>,
    unit_group: UnitGroup,
    fallback_smallest_unit: __Cr_optional_15d95<temporal_rs_Unit>,
    method_name: *const i8,
) -> Maybe<temporal_rs_DifferenceSettings> {
    let mut options = DirectHandle::<JSReceiver>::new();
    // 1. Set options to ? GetOptionsObject(options).
    if !GetOptionsObject(isolate, options_obj, method_name).internal_To_T_const_289_0bbc7(&raw mut options) {
        return Maybe::<temporal_rs_DifferenceSettings>::v8_new_NullMaybeType_540a7(kNullMaybe);
    }
    // 2. Let largestUnit be ? GetTemporalUnitValuedOption(options, "largestUnit",
    // unset).
    let mut largest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
    if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
        &GetTemporalUnitValuedOption(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_largestUnit_string_c4109(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            default_value::kUnset,
            method_name,
        ),
        &raw mut largest_unit,
    ) {
        return Maybe::<temporal_rs_DifferenceSettings>::v8_new_NullMaybeType_540a7(kNullMaybe);
    }
    // 4. Let roundingIncrement be ?GetRoundingIncrementOption(options).
    let mut rounding_increment: u32 = 0;
    if !Maybe::<u32>::v8_To_T_const_78c1d(&GetRoundingIncrementOption(isolate, options), &raw mut rounding_increment) {
        return Maybe::<temporal_rs_DifferenceSettings>::v8_new_NullMaybeType_540a7(kNullMaybe);
    }
    // 5. Let roundingMode be ?GetRoundingModeOption(options, trunc).
    let mut rounding_mode = temporal_rs_RoundingMode::new();
    if !Maybe::<temporal_rs_RoundingMode>::v8_To_T_const_78c1d(
        &GetRoundingModeOption(
            isolate,
            options,
            temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
            method_name,
        ),
        &raw mut rounding_mode,
    ) {
        return Maybe::<temporal_rs_DifferenceSettings>::v8_new_NullMaybeType_540a7(kNullMaybe);
    }
    // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(options,
    // "smallestUnit", unset).
    let mut smallest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
    if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
        &GetTemporalUnitValuedOption(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            default_value::kUnset,
            method_name,
        ),
        &raw mut smallest_unit,
    ) {
        return Maybe::<temporal_rs_DifferenceSettings>::v8_new_NullMaybeType_540a7(kNullMaybe);
    }
    // remaining steps are validation, to be performed later

    v8_Just_T_148_a65d7::<temporal_rs_DifferenceSettings>(&mut temporal_rs_DifferenceSettings {
        largest_unit,
        smallest_unit,
        rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(rounding_mode),
        increment: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(rounding_increment),
    })
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalshowcalendarnameoption
pub unsafe fn GetTemporalShowCalendarNameOption(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<temporal_rs_DisplayCalendar> {
    // 1. Return ? GetOption(normalizedOptions, "calendarName", « String », «
    // "auto", "always", "never" », "auto").
    GetStringOption_DisplayCalendar(
        isolate,
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_calendarName_string_7d624(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        method_name,
        span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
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
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"never".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"critical".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ])),
        __Cr_span_af3c9::<temporal_rs_DisplayCalendar, *const temporal_rs_DisplayCalendar>::new_T_461::<4>(
            &__Cr_to_array_T_584_5f021::<temporal_rs_DisplayCalendar>(&mut [
                temporal_rs_DisplayCalendar::new_Value(temporal_rs_DisplayCalendar::Auto),
                temporal_rs_DisplayCalendar::new_Value(temporal_rs_DisplayCalendar::Always),
                temporal_rs_DisplayCalendar::new_Value(temporal_rs_DisplayCalendar::Never),
                temporal_rs_DisplayCalendar::new_Value(temporal_rs_DisplayCalendar::Critical),
            ]),
        ),
        __Cr_optional_15d95::<temporal_rs_DisplayCalendar>::__Cr_new_Value_0_Value_ref_389_beb3d(
            temporal_rs_DisplayCalendar::Auto,
        ),
    )
}

/// convenience method for getting the "calendar" field off of a Temporal object
pub unsafe fn ExtractCalendarFrom(
    isolate: *mut Isolate,
    calendar_like: Tagged_HeapObject,
) -> __Cr_optional_15d95<temporal_rs_AnyCalendarKind> {
    let instance_type = Map::instance_type(HeapObject::map(calendar_like.op_arrow()).op_arrow());
    // a. If temporalCalendarLike has an [[InitializedTemporalDate]],
    // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
    // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    //
    // i. Return temporalCalendarLike.[[Calendar]].
    if IsJSTemporalPlainDate_InstanceType(instance_type) {
        return __Cr_optional_15d95::<temporal_rs_AnyCalendarKind>::__Cr_new_T_389_124fd(Calendar::kind(
            PlainDate::calendar(CppGCManaged_Ptr::<PlainDate>::op_arrow(
                &mut rt::scoped(JSTemporalPlainDate::wrapped_rust(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSTemporalPlainDate>(
                        calendar_like,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ))
                .0,
            )),
        ));
    } else if IsJSTemporalPlainDateTime_InstanceType(instance_type) {
        return __Cr_optional_15d95::<temporal_rs_AnyCalendarKind>::__Cr_new_T_389_124fd(Calendar::kind(
            PlainDateTime::calendar(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(
                &mut rt::scoped(JSTemporalPlainDateTime::wrapped_rust(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSTemporalPlainDateTime>(
                        calendar_like,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ))
                .0,
            )),
        ));
    } else if IsJSTemporalPlainMonthDay_InstanceType(instance_type) {
        return __Cr_optional_15d95::<temporal_rs_AnyCalendarKind>::__Cr_new_T_389_124fd(Calendar::kind(
            PlainMonthDay::calendar(CppGCManaged_Ptr::<PlainMonthDay>::op_arrow(
                &mut rt::scoped(JSTemporalPlainMonthDay::wrapped_rust(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSTemporalPlainMonthDay>(
                        calendar_like,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ))
                .0,
            )),
        ));
    } else if IsJSTemporalPlainYearMonth_InstanceType(instance_type) {
        return __Cr_optional_15d95::<temporal_rs_AnyCalendarKind>::__Cr_new_T_389_124fd(Calendar::kind(
            PlainYearMonth::calendar(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(
                &mut rt::scoped(JSTemporalPlainYearMonth::wrapped_rust(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSTemporalPlainYearMonth>(
                        calendar_like,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ))
                .0,
            )),
        ));
    } else if IsJSTemporalZonedDateTime_InstanceType(instance_type) {
        return __Cr_optional_15d95::<temporal_rs_AnyCalendarKind>::__Cr_new_T_389_124fd(Calendar::kind(
            ZonedDateTime::calendar(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(
                &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSTemporalZonedDateTime>(
                        calendar_like,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ))
                .0,
            )),
        ));
    }
    __Cr_optional_15d95::<temporal_rs_AnyCalendarKind>::__Cr_new_nullopt_t_7c9c5(nullopt)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalcalendarslotvaluewithisodefault
pub unsafe fn ToTemporalCalendarIdentifier(
    isolate: *mut Isolate,
    calendar_like: DirectHandle<Object>,
) -> Maybe<temporal_rs_AnyCalendarKind> {
    // 1. If temporalCalendarLike is an Object, then
    if IsHeapObject(calendar_like.internal_op_deref_const_1a7e3()) {
        // a. If temporalCalendarLike has an [[InitializedTemporalDate]],
        // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
        // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
        // internal slot, then
        //
        //  i. Return temporalCalendarLike.[[Calendar]].
        let mut cal_field = ExtractCalendarFrom(
            isolate,
            Cast_HeapObject_Object_Tagged(
                calendar_like.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        if cal_field.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return v8_Just_T_140_d378b::<temporal_rs_AnyCalendarKind>(*__Cr_optional_15d95::<
                temporal_rs_AnyCalendarKind,
            >::__Cr_value_f7c19(
                &raw mut cal_field
            ));
        }
    }
    // 2. If temporalCalendarLike is not a String, throw a TypeError exception.
    if !IsString(calendar_like.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<55>(
                        Isolate::factory(isolate),
                        c"Calendar must be string or calendared Temporal object.".as_ptr() as *const [i8; 55],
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
        return Maybe::<temporal_rs_AnyCalendarKind>::v8_new_NullMaybeType_4d9e5(kNullMaybe);
    }
    rt::local!(stdstr, string);
    String_::ToStdString(
        stdstr,
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(calendar_like, SourceLocation::CurrentIfDebug())
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
    );
    let _stdstr = rt::guard(stdstr);
    // 3. Let identifier be ?ParseTemporalCalendarString(temporalCalendarLike).
    // 4. Return ?CanonicalizeCalendar(identifier).
    let mut kind = temporal_rs_AnyCalendarKind::parse_temporal_calendar_string(string::to_string_view(stdstr));
    if kind.base.base.base.base.base.__Cr_has_value_const_bef97() {
        v8_Just_T_140_d378b::<temporal_rs_AnyCalendarKind>(
            *__Cr_optional_15d95::<temporal_rs_AnyCalendarKind>::__Cr_value_f7c19(&raw mut kind),
        )
    } else {
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<24>(
                        Isolate::factory(isolate),
                        c"Invalid calendar string".as_ptr() as *const [i8; 24],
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
        Maybe::<temporal_rs_AnyCalendarKind>::v8_new_NullMaybeType_4d9e5(kNullMaybe)
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalcalendarslotvaluewithisodefault
pub unsafe fn GetTemporalCalendarIdentifierWithISODefault(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
) -> Maybe<temporal_rs_AnyCalendarKind> {
    // 1. If item has an [[InitializedTemporalDate]],
    // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
    // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    //
    // a. Return item.[[Calendar]].
    if IsHeapObject_Tagged_HeapObject(options.internal_op_deref_const_6bcd5().base) {
        let mut cal_field = ExtractCalendarFrom(
            isolate,
            internal_Cast_T_SourceLocation_520_00f89::<JSReceiver>(
                options.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        if cal_field.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return v8_Just_T_140_d378b::<temporal_rs_AnyCalendarKind>(*__Cr_optional_15d95::<
                temporal_rs_AnyCalendarKind,
            >::__Cr_value_f7c19(
                &raw mut cal_field
            ));
        }
    }
    // 2. Let calendarLike be ?Get(item, "calendar").
    let mut calendar = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        options,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_calendar_string_5021e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut calendar)
    {
        return Maybe::<temporal_rs_AnyCalendarKind>::v8_new_NullMaybeType_4d9e5(kNullMaybe);
    }
    // 3. If calendarLike is undefined, then
    if IsUndefined(calendar.internal_op_deref_const_1a7e3()) {
        // a. Return "iso8601".
        return v8_Just_T_148_b0ff5::<temporal_rs_AnyCalendarKind>(temporal_rs_AnyCalendarKind::new_Value(
            temporal_rs_AnyCalendarKind::Iso,
        ));
    }
    ToTemporalCalendarIdentifier(isolate, calendar)
}

pub static kToStringAuto: rt::Const<temporal_rs_ToStringRoundingOptions> = rt::Const::new(rt::zeroed());

// ====== Stringification operations ======

/// Generic code for calling to_string()
///
/// It has two varargs since there may be some implicit conversions between
/// the args passed to this method and the args expected by Rust.
///
/// https://tc39.es/proposal-temporal/#sec-temporal-temporaldurationtostring
/// https://tc39.es/proposal-temporal/#sec-temporal-temporalinstanttostring
/// https://tc39.es/proposal-temporal/#sec-temporal-temporalplaindatetostring
/// https://tc39.es/proposal-temporal/#sec-temporal-temporaltimerecordtostring
/// https://tc39.es/proposal-temporal/#sec-temporal-temporalisodatetimetostring
/// https://tc39.es/proposal-temporal/#sec-temporal-temporalplainyearmonthtostring
/// https://tc39.es/proposal-temporal/#sec-temporal-temporalplainmonthdaytostring
/// https://tc39.es/proposal-temporal/#sec-temporal-temporalplainzoneddatetimetostring
pub unsafe fn GenericTemporalToString_1fc9(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainDate>,
    method: rt::MemberFn,
    args: temporal_rs_DisplayCalendar,
) -> MaybeDirectHandle<String_> {
    let mut rust_object = JSTemporalPlainDate::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_Ptr::<PlainDate>::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainDate, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(args),
    );
    let _output = rt::guard(&raw mut output);
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(&raw const output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_8343(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainDate>,
    method: rt::MemberFn,
    args: DisplayCalendar_Value,
) -> MaybeDirectHandle<String_> {
    let mut rust_object = JSTemporalPlainDate::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_Ptr::<PlainDate>::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainDate, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(temporal_rs_DisplayCalendar::new_Value(args)),
    );
    let _output = rt::guard(&raw mut output);
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(&raw const output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_2edc(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainMonthDay>,
    method: rt::MemberFn,
    args: temporal_rs_DisplayCalendar,
) -> MaybeDirectHandle<String_> {
    let mut rust_object =
        JSTemporalPlainMonthDay::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_Ptr::<PlainMonthDay>::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainMonthDay, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(args),
    );
    let _output = rt::guard(&raw mut output);
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(&raw const output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_6644(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainMonthDay>,
    method: rt::MemberFn,
    args: DisplayCalendar_Value,
) -> MaybeDirectHandle<String_> {
    let mut rust_object =
        JSTemporalPlainMonthDay::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_Ptr::<PlainMonthDay>::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainMonthDay, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(temporal_rs_DisplayCalendar::new_Value(args)),
    );
    let _output = rt::guard(&raw mut output);
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(&raw const output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_5ad2(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainYearMonth>,
    method: rt::MemberFn,
    args: temporal_rs_DisplayCalendar,
) -> MaybeDirectHandle<String_> {
    let mut rust_object =
        JSTemporalPlainYearMonth::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_Ptr::<PlainYearMonth>::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainYearMonth, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(args),
    );
    let _output = rt::guard(&raw mut output);
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(&raw const output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_60c8(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainYearMonth>,
    method: rt::MemberFn,
    args: DisplayCalendar_Value,
) -> MaybeDirectHandle<String_> {
    let mut rust_object =
        JSTemporalPlainYearMonth::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let this_1 = CppGCManaged_Ptr::<PlainYearMonth>::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut string, *const PlainYearMonth, u32), _>(this_1)(
        &raw mut output,
        method.adjust(this_1),
        rt::same_bytes(temporal_rs_DisplayCalendar::new_Value(args)),
    );
    let _output = rt::guard(&raw mut output);
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(&raw const output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

/// Same as the above, but bubbles out Rust errors
pub unsafe fn GenericTemporalToString_1aa5(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalDuration>,
    method: rt::MemberFn,
    args: temporal_rs_ToStringRoundingOptions,
) -> MaybeDirectHandle<String_> {
    let mut rust_object = JSTemporalDuration::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    rt::local!(output, string);
    string::ctor(output);
    let _output = rt::guard(output);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe<string>);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_Ptr::<Duration>::raw(&raw mut rust_object);
            method.get::<unsafe fn(*mut result_string_TemporalError, *const Duration, temporal_rs_ToStringRoundingOptions), _>(this_3)(t_2.p(), method.adjust(this_3), args);
            t_2.live()
        });
        !Maybe::<string>::MoveTo_string_ptr(t_1.live(), output)
    } {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_095c(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalInstant>,
    method: rt::MemberFn,
    args: nullopt_t,
    args_5: temporal_rs_ToStringRoundingOptions,
    args_6: reference_wrapper_Provider,
) -> MaybeDirectHandle<String_> {
    let mut rust_object = JSTemporalInstant::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    rt::local!(output, string);
    string::ctor(output);
    let _output = rt::guard(output);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe<string>);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_Ptr::<Instant>::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut result_string_TemporalError,
                *const Instant,
                __Cr_optional_15d95<temporal_rs_TimeZone>,
                temporal_rs_ToStringRoundingOptions,
                *const Provider,
            ), _>(this_3)(
                t_2.p(),
                method.adjust(this_3),
                __Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_new_nullopt_t_7c9c5(args),
                args_5,
                args_6.to_Provider_ref(),
            );
            t_2.live()
        });
        !Maybe::<string>::MoveTo_string_ptr(t_1.live(), output)
    } {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_409c(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalInstant>,
    method: rt::MemberFn,
    args: __Cr_optional_15d95<temporal_rs_TimeZone>,
    args_5: temporal_rs_ToStringRoundingOptions,
    args_6: reference_wrapper_Provider,
) -> MaybeDirectHandle<String_> {
    let mut rust_object = JSTemporalInstant::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    rt::local!(output, string);
    string::ctor(output);
    let _output = rt::guard(output);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe<string>);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_Ptr::<Instant>::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut result_string_TemporalError,
                *const Instant,
                __Cr_optional_15d95<temporal_rs_TimeZone>,
                temporal_rs_ToStringRoundingOptions,
                *const Provider,
            ), _>(this_3)(t_2.p(), method.adjust(this_3), args, args_5, args_6.to_Provider_ref());
            t_2.live()
        });
        !Maybe::<string>::MoveTo_string_ptr(t_1.live(), output)
    } {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_3319(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainDateTime>,
    method: rt::MemberFn,
    args: temporal_rs_ToStringRoundingOptions,
    args_5: temporal_rs_DisplayCalendar,
) -> MaybeDirectHandle<String_> {
    let mut rust_object =
        JSTemporalPlainDateTime::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    rt::local!(output, string);
    string::ctor(output);
    let _output = rt::guard(output);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe<string>);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_Ptr::<PlainDateTime>::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut result_string_TemporalError,
                *const PlainDateTime,
                temporal_rs_ToStringRoundingOptions,
                u32,
            ), _>(this_3)(t_2.p(), method.adjust(this_3), args, rt::same_bytes(args_5));
            t_2.live()
        });
        !Maybe::<string>::MoveTo_string_ptr(t_1.live(), output)
    } {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_64f6(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainDateTime>,
    method: rt::MemberFn,
    args: temporal_rs_ToStringRoundingOptions,
    args_5: DisplayCalendar_Value,
) -> MaybeDirectHandle<String_> {
    let mut rust_object =
        JSTemporalPlainDateTime::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    rt::local!(output, string);
    string::ctor(output);
    let _output = rt::guard(output);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe<string>);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_Ptr::<PlainDateTime>::raw(&raw mut rust_object);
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
        !Maybe::<string>::MoveTo_string_ptr(t_1.live(), output)
    } {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_4620(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainTime>,
    method: rt::MemberFn,
    args: temporal_rs_ToStringRoundingOptions,
) -> MaybeDirectHandle<String_> {
    let mut rust_object = JSTemporalPlainTime::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    rt::local!(output, string);
    string::ctor(output);
    let _output = rt::guard(output);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe<string>);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_Ptr::<PlainTime>::raw(&raw mut rust_object);
            method.get::<unsafe fn(*mut result_string_TemporalError, *const PlainTime, temporal_rs_ToStringRoundingOptions), _>(this_3)(t_2.p(), method.adjust(this_3), args);
            t_2.live()
        });
        !Maybe::<string>::MoveTo_string_ptr(t_1.live(), output)
    } {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_88e3(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalZonedDateTime>,
    method: rt::MemberFn,
    args: temporal_rs_DisplayOffset,
    args_5: temporal_rs_DisplayTimeZone,
    args_6: temporal_rs_DisplayCalendar,
    args_7: temporal_rs_ToStringRoundingOptions,
    args_8: reference_wrapper_Provider,
) -> MaybeDirectHandle<String_> {
    let mut rust_object =
        JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    rt::local!(output, string);
    string::ctor(output);
    let _output = rt::guard(output);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe<string>);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_Ptr::<ZonedDateTime>::raw(&raw mut rust_object);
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
        !Maybe::<string>::MoveTo_string_ptr(t_1.live(), output)
    } {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

pub unsafe fn GenericTemporalToString_e001(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalZonedDateTime>,
    method: rt::MemberFn,
    args: DisplayOffset_Value,
    args_5: DisplayTimeZone_Value,
    args_6: DisplayCalendar_Value,
    args_7: temporal_rs_ToStringRoundingOptions,
    args_8: reference_wrapper_Provider,
) -> MaybeDirectHandle<String_> {
    let mut rust_object =
        JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    rt::local!(output, string);
    string::ctor(output);
    let _output = rt::guard(output);
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t_2, result_string_TemporalError);
        rt::temp!(t_1, Maybe<string>);
        ExtractRustResult_string(t_1.p(), isolate, {
            let this_3 = CppGCManaged_Ptr::<ZonedDateTime>::raw(&raw mut rust_object);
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
        !Maybe::<string>::MoveTo_string_ptr(t_1.live(), output)
    } {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(output));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

// ====== Record operations ======

pub static kNullPartialDate: rt::Const<temporal_rs_PartialDate> = rt::Const::new(temporal_rs_PartialDate {
    year: __Cr_optional_15d95::<i32> {
        base: __Cr___optional_move_assign_base_0df29::<i32> {
            base: __Cr___optional_copy_assign_base_754c9::<i32> {
                base: __Cr___optional_move_base_Type_1_0381d {
                    base: __Cr___optional_copy_base_def05::<i32> {
                        base: __Cr___optional_storage_base_Type_ba89e {
                            base: __Cr___optional_destruct_base_48189::<i32> { __val_: 0, __engaged_: false },
                            _of: std::marker::PhantomData,
                        },
                    },
                    _of: std::marker::PhantomData,
                },
            },
        },
    },
    month: __Cr_optional_15d95::<u8> {
        base: __Cr___optional_move_assign_base_0df29::<u8> {
            base: __Cr___optional_copy_assign_base_754c9::<u8> {
                base: __optional_move_base_CollectionType_1 {
                    base: __Cr___optional_copy_base_def05::<u8> {
                        base: __optional_storage_base_CollectionType {
                            base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                            _of: std::marker::PhantomData,
                        },
                    },
                    _of: std::marker::PhantomData,
                },
            },
        },
    },
    month_code: basic_string_view::<i8, char_traits_i8> {
        __data_: rt::EMPTY.as_ptr(),
        __size_: 0,
        _of: std::marker::PhantomData,
    },
    day: __Cr_optional_15d95::<u8> {
        base: __Cr___optional_move_assign_base_0df29::<u8> {
            base: __Cr___optional_copy_assign_base_754c9::<u8> {
                base: __optional_move_base_CollectionType_1 {
                    base: __Cr___optional_copy_base_def05::<u8> {
                        base: __optional_storage_base_CollectionType {
                            base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                            _of: std::marker::PhantomData,
                        },
                    },
                    _of: std::marker::PhantomData,
                },
            },
        },
    },
    era: basic_string_view::<i8, char_traits_i8> {
        __data_: rt::EMPTY.as_ptr(),
        __size_: 0,
        _of: std::marker::PhantomData,
    },
    era_year: __Cr_optional_15d95::<i32> {
        base: __Cr___optional_move_assign_base_0df29::<i32> {
            base: __Cr___optional_copy_assign_base_754c9::<i32> {
                base: __Cr___optional_move_base_Type_1_0381d {
                    base: __Cr___optional_copy_base_def05::<i32> {
                        base: __Cr___optional_storage_base_Type_ba89e {
                            base: __Cr___optional_destruct_base_48189::<i32> { __val_: 0, __engaged_: false },
                            _of: std::marker::PhantomData,
                        },
                    },
                    _of: std::marker::PhantomData,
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
            year: __Cr_optional_15d95::<i32> {
                base: __Cr___optional_move_assign_base_0df29::<i32> {
                    base: __Cr___optional_copy_assign_base_754c9::<i32> {
                        base: __Cr___optional_move_base_Type_1_0381d {
                            base: __Cr___optional_copy_base_def05::<i32> {
                                base: __Cr___optional_storage_base_Type_ba89e {
                                    base: __Cr___optional_destruct_base_48189::<i32> { __val_: 0, __engaged_: false },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            month: __Cr_optional_15d95::<u8> {
                base: __Cr___optional_move_assign_base_0df29::<u8> {
                    base: __Cr___optional_copy_assign_base_754c9::<u8> {
                        base: __optional_move_base_CollectionType_1 {
                            base: __Cr___optional_copy_base_def05::<u8> {
                                base: __optional_storage_base_CollectionType {
                                    base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            month_code: basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            day: __Cr_optional_15d95::<u8> {
                base: __Cr___optional_move_assign_base_0df29::<u8> {
                    base: __Cr___optional_copy_assign_base_754c9::<u8> {
                        base: __optional_move_base_CollectionType_1 {
                            base: __Cr___optional_copy_base_def05::<u8> {
                                base: __optional_storage_base_CollectionType {
                                    base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            era: basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            era_year: __Cr_optional_15d95::<i32> {
                base: __Cr___optional_move_assign_base_0df29::<i32> {
                    base: __Cr___optional_copy_assign_base_754c9::<i32> {
                        base: __Cr___optional_move_base_Type_1_0381d {
                            base: __Cr___optional_copy_base_def05::<i32> {
                                base: __Cr___optional_storage_base_Type_ba89e {
                                    base: __Cr___optional_destruct_base_48189::<i32> { __val_: 0, __engaged_: false },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            calendar: temporal_rs_AnyCalendarKind { value: temporal_rs_AnyCalendarKind::Iso },
        },
        time: temporal_rs_PartialTime {
            hour: __Cr_optional_15d95::<u8> {
                base: __Cr___optional_move_assign_base_0df29::<u8> {
                    base: __Cr___optional_copy_assign_base_754c9::<u8> {
                        base: __optional_move_base_CollectionType_1 {
                            base: __Cr___optional_copy_base_def05::<u8> {
                                base: __optional_storage_base_CollectionType {
                                    base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            minute: __Cr_optional_15d95::<u8> {
                base: __Cr___optional_move_assign_base_0df29::<u8> {
                    base: __Cr___optional_copy_assign_base_754c9::<u8> {
                        base: __optional_move_base_CollectionType_1 {
                            base: __Cr___optional_copy_base_def05::<u8> {
                                base: __optional_storage_base_CollectionType {
                                    base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            second: __Cr_optional_15d95::<u8> {
                base: __Cr___optional_move_assign_base_0df29::<u8> {
                    base: __Cr___optional_copy_assign_base_754c9::<u8> {
                        base: __optional_move_base_CollectionType_1 {
                            base: __Cr___optional_copy_base_def05::<u8> {
                                base: __optional_storage_base_CollectionType {
                                    base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            millisecond: __Cr_optional_15d95::<u16> {
                base: __Cr___optional_move_assign_base_0df29::<u16> {
                    base: __Cr___optional_copy_assign_base_754c9::<u16> {
                        base: __optional_move_base_u16_1 {
                            base: __Cr___optional_copy_base_def05::<u16> {
                                base: __optional_storage_base_u16 {
                                    base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            microsecond: __Cr_optional_15d95::<u16> {
                base: __Cr___optional_move_assign_base_0df29::<u16> {
                    base: __Cr___optional_copy_assign_base_754c9::<u16> {
                        base: __optional_move_base_u16_1 {
                            base: __Cr___optional_copy_base_def05::<u16> {
                                base: __optional_storage_base_u16 {
                                    base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                },
            },
            nanosecond: __Cr_optional_15d95::<u16> {
                base: __Cr___optional_move_assign_base_0df29::<u16> {
                    base: __Cr___optional_copy_assign_base_754c9::<u16> {
                        base: __optional_move_base_u16_1 {
                            base: __Cr___optional_copy_base_def05::<u16> {
                                base: __optional_storage_base_u16 {
                                    base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                    _of: std::marker::PhantomData,
                                },
                            },
                            _of: std::marker::PhantomData,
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
                                    __val_: basic_string_view::<i8, char_traits_i8> {
                                        __data_: std::ptr::null::<i8>(),
                                        __size_: 0,
                                        _of: std::marker::PhantomData,
                                    },
                                    __engaged_: false,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        timezone: __Cr_optional_15d95::<temporal_rs_TimeZone> {
            base: __Cr___optional_move_assign_base_0df29::<temporal_rs_TimeZone> {
                base: __Cr___optional_copy_assign_base_754c9::<temporal_rs_TimeZone> {
                    base: __optional_move_base_TimeZone_1 {
                        base: __Cr___optional_copy_base_def05::<temporal_rs_TimeZone> {
                            base: __optional_storage_base_TimeZone {
                                base: __Cr___optional_destruct_base_48189::<temporal_rs_TimeZone> {
                                    __val_: temporal_rs_TimeZone {
                                        offset_minutes: 0,
                                        resolved_id: 0,
                                        normalized_id: 0,
                                        is_iana_id: false,
                                    },
                                    __engaged_: false,
                                },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
    });

pub static kNullPartialDateTime: rt::Const<temporal_rs_PartialDateTime> = rt::Const::new(temporal_rs_PartialDateTime {
    date: temporal_rs_PartialDate {
        year: __Cr_optional_15d95::<i32> {
            base: __Cr___optional_move_assign_base_0df29::<i32> {
                base: __Cr___optional_copy_assign_base_754c9::<i32> {
                    base: __Cr___optional_move_base_Type_1_0381d {
                        base: __Cr___optional_copy_base_def05::<i32> {
                            base: __Cr___optional_storage_base_Type_ba89e {
                                base: __Cr___optional_destruct_base_48189::<i32> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        month: __Cr_optional_15d95::<u8> {
            base: __Cr___optional_move_assign_base_0df29::<u8> {
                base: __Cr___optional_copy_assign_base_754c9::<u8> {
                    base: __optional_move_base_CollectionType_1 {
                        base: __Cr___optional_copy_base_def05::<u8> {
                            base: __optional_storage_base_CollectionType {
                                base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        month_code: basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        day: __Cr_optional_15d95::<u8> {
            base: __Cr___optional_move_assign_base_0df29::<u8> {
                base: __Cr___optional_copy_assign_base_754c9::<u8> {
                    base: __optional_move_base_CollectionType_1 {
                        base: __Cr___optional_copy_base_def05::<u8> {
                            base: __optional_storage_base_CollectionType {
                                base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        era: basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        era_year: __Cr_optional_15d95::<i32> {
            base: __Cr___optional_move_assign_base_0df29::<i32> {
                base: __Cr___optional_copy_assign_base_754c9::<i32> {
                    base: __Cr___optional_move_base_Type_1_0381d {
                        base: __Cr___optional_copy_base_def05::<i32> {
                            base: __Cr___optional_storage_base_Type_ba89e {
                                base: __Cr___optional_destruct_base_48189::<i32> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        calendar: temporal_rs_AnyCalendarKind { value: temporal_rs_AnyCalendarKind::Iso },
    },
    time: temporal_rs_PartialTime {
        hour: __Cr_optional_15d95::<u8> {
            base: __Cr___optional_move_assign_base_0df29::<u8> {
                base: __Cr___optional_copy_assign_base_754c9::<u8> {
                    base: __optional_move_base_CollectionType_1 {
                        base: __Cr___optional_copy_base_def05::<u8> {
                            base: __optional_storage_base_CollectionType {
                                base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        minute: __Cr_optional_15d95::<u8> {
            base: __Cr___optional_move_assign_base_0df29::<u8> {
                base: __Cr___optional_copy_assign_base_754c9::<u8> {
                    base: __optional_move_base_CollectionType_1 {
                        base: __Cr___optional_copy_base_def05::<u8> {
                            base: __optional_storage_base_CollectionType {
                                base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        second: __Cr_optional_15d95::<u8> {
            base: __Cr___optional_move_assign_base_0df29::<u8> {
                base: __Cr___optional_copy_assign_base_754c9::<u8> {
                    base: __optional_move_base_CollectionType_1 {
                        base: __Cr___optional_copy_base_def05::<u8> {
                            base: __optional_storage_base_CollectionType {
                                base: __Cr___optional_destruct_base_48189::<u8> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        millisecond: __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        microsecond: __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        nanosecond: __Cr_optional_15d95::<u16> {
            base: __Cr___optional_move_assign_base_0df29::<u16> {
                base: __Cr___optional_copy_assign_base_754c9::<u16> {
                    base: __optional_move_base_u16_1 {
                        base: __Cr___optional_copy_base_def05::<u16> {
                            base: __optional_storage_base_u16 {
                                base: __Cr___optional_destruct_base_48189::<u16> { __val_: 0, __engaged_: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
    },
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeRecord {
    pub hour: __Cr_optional_15d95<f64>,
    pub minute: __Cr_optional_15d95<f64>,
    pub second: __Cr_optional_15d95<f64>,
    pub millisecond: __Cr_optional_15d95<f64>,
    pub microsecond: __Cr_optional_15d95<f64>,
    pub nanosecond: __Cr_optional_15d95<f64>,
}

impl TimeRecord {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hour: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
            minute: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
            second: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
            millisecond: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
            microsecond: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
            nanosecond: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-regulatetime
    ///
    /// N.B. The spec implicitly assumes all fields are set; however
    /// we plan to call this in contexts where they are not (e.g. during
    /// .with(). Fortunately, )
    pub unsafe fn Regulate(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe<temporal_rs_PartialTime> {
        let mut partial = *kNullPartialTime.p();
        // 1. If overflow is constrain, then
        if overflow.to_Value() == temporal_rs_ArithmeticOverflow::Constrain {
            // a. Set hour to the result of clamping hour between 0 and 23.
            if (*this).hour.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.hour = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(ClampIntegralDouble_u8(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).hour),
                    0,
                    23,
                ));
            }
            // b. Set minute to the result of clamping minute between 0 and 59.
            if (*this).minute.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.minute = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(ClampIntegralDouble_u8(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).minute),
                    0,
                    59,
                ));
            }
            // c. Set second to the result of clamping second between 0 and 59.
            if (*this).second.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.second = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(ClampIntegralDouble_u8(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).second),
                    0,
                    59,
                ));
            }
            // d. Set millisecond to the result of clamping millisecond between 0 and
            // 999.
            if (*this).millisecond.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.millisecond = __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(ClampIntegralDouble_u16(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).millisecond),
                    0,
                    999,
                ));
            }
            // e. Set microsecond to the result of clamping microsecond between 0 and
            // 999.
            if (*this).microsecond.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.microsecond = __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(ClampIntegralDouble_u16(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).microsecond),
                    0,
                    999,
                ));
            }
            // f. Set nanosecond to the result of clamping nanosecond between 0 and 999.
            if (*this).nanosecond.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.nanosecond = __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(ClampIntegralDouble_u16(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).nanosecond),
                    0,
                    999,
                ));
            }
        } else {
            // b. If IsValidTime(hour, minute, second, millisecond, microsecond,
            // nanosecond) is false, throw a RangeError exception.
            if !IsValidTime(
                __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const (*this).hour, &mut 0),
                __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const (*this).minute, &mut 0),
                __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const (*this).second, &mut 0),
                __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const (*this).millisecond, &mut 0),
                __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const (*this).microsecond, &mut 0),
                __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const (*this).nanosecond, &mut 0),
            ) {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                            Isolate::factory(isolate_2),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<22>(
                                Isolate::factory(isolate),
                                c"Invalid time provided".as_ptr() as *const [i8; 22],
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
                return Maybe::<temporal_rs_PartialTime>::v8_new_NullMaybeType_acc24(kNullMaybe);
            }
            if (*this).hour.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.hour = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(CastIntegralDouble_u8(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).hour),
                ));
            }
            if (*this).minute.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.minute = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(CastIntegralDouble_u8(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).minute),
                ));
            }
            if (*this).second.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.second = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(CastIntegralDouble_u8(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).second),
                ));
            }
            if (*this).millisecond.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.millisecond = __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(CastIntegralDouble_u16(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).millisecond),
                ));
            }
            if (*this).microsecond.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.microsecond = __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(CastIntegralDouble_u16(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).microsecond),
                ));
            }
            if (*this).nanosecond.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.nanosecond = __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(CastIntegralDouble_u16(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).nanosecond),
                ));
            }
        }
        v8_Just_T_140_39007::<temporal_rs_PartialTime>(&raw const partial)
    }
}

pub unsafe fn temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_c8fd7(
    rust_object: *mut CppGCManaged_Ptr<PlainDateTime>,
) -> temporal_rs_PartialTime {
    temporal_rs_PartialTime {
        hour: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(PlainDateTime::hour(
            CppGCManaged_Ptr::<PlainDateTime>::op_arrow(rust_object),
        )),
        minute: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(PlainDateTime::minute(
            CppGCManaged_Ptr::<PlainDateTime>::op_arrow(rust_object),
        )),
        second: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(PlainDateTime::second(
            CppGCManaged_Ptr::<PlainDateTime>::op_arrow(rust_object),
        )),
        millisecond: __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(PlainDateTime::millisecond(CppGCManaged_Ptr::<
            PlainDateTime,
        >::op_arrow(
            rust_object
        ))),
        microsecond: __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(PlainDateTime::microsecond(CppGCManaged_Ptr::<
            PlainDateTime,
        >::op_arrow(
            rust_object
        ))),
        nanosecond: __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(PlainDateTime::nanosecond(CppGCManaged_Ptr::<
            PlainDateTime,
        >::op_arrow(
            rust_object
        ))),
    }
}

pub unsafe fn temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_fc14e(
    rust_object: *mut CppGCManaged_Ptr<PlainTime>,
) -> temporal_rs_PartialTime {
    temporal_rs_PartialTime {
        hour: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(PlainTime::hour(
            CppGCManaged_Ptr::<PlainTime>::op_arrow(rust_object),
        )),
        minute: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(PlainTime::minute(
            CppGCManaged_Ptr::<PlainTime>::op_arrow(rust_object),
        )),
        second: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(PlainTime::second(
            CppGCManaged_Ptr::<PlainTime>::op_arrow(rust_object),
        )),
        millisecond: __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(PlainTime::millisecond(CppGCManaged_Ptr::<
            PlainTime,
        >::op_arrow(
            rust_object
        ))),
        microsecond: __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(PlainTime::microsecond(CppGCManaged_Ptr::<
            PlainTime,
        >::op_arrow(
            rust_object
        ))),
        nanosecond: __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(PlainTime::nanosecond(CppGCManaged_Ptr::<
            PlainTime,
        >::op_arrow(
            rust_object
        ))),
    }
}

pub unsafe fn temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_d3ec0(
    rust_object: *mut CppGCManaged_Ptr<ZonedDateTime>,
) -> temporal_rs_PartialTime {
    temporal_rs_PartialTime {
        hour: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(ZonedDateTime::hour(
            CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(rust_object),
        )),
        minute: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(ZonedDateTime::minute(
            CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(rust_object),
        )),
        second: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(ZonedDateTime::second(
            CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(rust_object),
        )),
        millisecond: __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(ZonedDateTime::millisecond(CppGCManaged_Ptr::<
            ZonedDateTime,
        >::op_arrow(
            rust_object
        ))),
        microsecond: __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(ZonedDateTime::microsecond(CppGCManaged_Ptr::<
            ZonedDateTime,
        >::op_arrow(
            rust_object
        ))),
        nanosecond: __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(ZonedDateTime::nanosecond(CppGCManaged_Ptr::<
            ZonedDateTime,
        >::op_arrow(
            rust_object
        ))),
    }
}

/// These can eventually be replaced with methods upstream
pub unsafe fn GetPartialTime(plain_time: DirectHandle<JSTemporalPlainTime>) -> temporal_rs_PartialTime {
    let mut rust_object =
        JSTemporalPlainTime::wrapped_rust(plain_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_fc14e(&raw mut rust_object)
}

pub unsafe fn GetPartialTime_DirectHandle_JSTemporalPlainDateTime(
    date_time: DirectHandle<JSTemporalPlainDateTime>,
) -> temporal_rs_PartialTime {
    let mut rust_object =
        JSTemporalPlainDateTime::wrapped_rust(date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_c8fd7(&raw mut rust_object)
}

pub unsafe fn GetPartialTime_DirectHandle_JSTemporalZonedDateTime(
    zoned_date_time: DirectHandle<JSTemporalZonedDateTime>,
) -> temporal_rs_PartialTime {
    let mut rust_object =
        JSTemporalZonedDateTime::wrapped_rust(zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_d3ec0(&raw mut rust_object)
}

pub unsafe fn temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_e99a9(
    rust_object: *mut CppGCManaged_Ptr<PlainDate>,
) -> temporal_rs_PartialDate {
    temporal_rs_PartialDate {
        year: __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(PlainDate::year(
            CppGCManaged_Ptr::<PlainDate>::op_arrow(rust_object),
        )),
        month: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(PlainDate::month(
            CppGCManaged_Ptr::<PlainDate>::op_arrow(rust_object),
        )),
        month_code: basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        day: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(PlainDate::day(CppGCManaged_Ptr::<PlainDate>::op_arrow(
            rust_object,
        ))),
        era: basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        era_year: __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
        calendar: Calendar::kind(PlainDate::calendar(CppGCManaged_Ptr::<PlainDate>::op_arrow(rust_object))),
    }
}

pub unsafe fn temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_59eb2(
    rust_object: *mut CppGCManaged_Ptr<PlainDateTime>,
) -> temporal_rs_PartialDate {
    temporal_rs_PartialDate {
        year: __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(PlainDateTime::year(
            CppGCManaged_Ptr::<PlainDateTime>::op_arrow(rust_object),
        )),
        month: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(PlainDateTime::month(
            CppGCManaged_Ptr::<PlainDateTime>::op_arrow(rust_object),
        )),
        month_code: basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        day: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(PlainDateTime::day(
            CppGCManaged_Ptr::<PlainDateTime>::op_arrow(rust_object),
        )),
        era: basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        era_year: __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
        calendar: Calendar::kind(PlainDateTime::calendar(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(rust_object))),
    }
}

pub unsafe fn temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_a45db(
    rust_object: *mut CppGCManaged_Ptr<ZonedDateTime>,
) -> temporal_rs_PartialDate {
    temporal_rs_PartialDate {
        year: __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(ZonedDateTime::year(
            CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(rust_object),
        )),
        month: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(ZonedDateTime::month(
            CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(rust_object),
        )),
        month_code: basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        day: __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(ZonedDateTime::day(
            CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(rust_object),
        )),
        era: basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        era_year: __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
        calendar: Calendar::kind(ZonedDateTime::calendar(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(rust_object))),
    }
}

pub unsafe fn GetPartialDate(plain_date: DirectHandle<JSTemporalPlainDate>) -> temporal_rs_PartialDate {
    let mut rust_object =
        JSTemporalPlainDate::wrapped_rust(plain_date.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_e99a9(&raw mut rust_object)
}

pub unsafe fn GetPartialDate_DirectHandle_JSTemporalPlainDateTime(
    date_time: DirectHandle<JSTemporalPlainDateTime>,
) -> temporal_rs_PartialDate {
    let mut rust_object =
        JSTemporalPlainDateTime::wrapped_rust(date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_59eb2(&raw mut rust_object)
}

pub unsafe fn GetPartialDate_DirectHandle_JSTemporalZonedDateTime(
    zoned_date_time: DirectHandle<JSTemporalZonedDateTime>,
) -> temporal_rs_PartialDate {
    let mut rust_object =
        JSTemporalZonedDateTime::wrapped_rust(zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_a45db(&raw mut rust_object)
}

pub unsafe fn GetPartialDateTime(plain_date: DirectHandle<JSTemporalPlainDate>) -> temporal_rs_PartialDateTime {
    let mut rust_object =
        JSTemporalPlainDate::wrapped_rust(plain_date.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_rs_PartialDateTime {
        date: temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_e99a9(&raw mut rust_object),
        time: *kNullPartialTime.p(),
    }
}

pub unsafe fn GetPartialDateTime_DirectHandle_JSTemporalPlainDateTime(
    date_time: DirectHandle<JSTemporalPlainDateTime>,
) -> temporal_rs_PartialDateTime {
    let mut rust_object =
        JSTemporalPlainDateTime::wrapped_rust(date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_rs_PartialDateTime {
        date: temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_59eb2(&raw mut rust_object),
        time: temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_c8fd7(&raw mut rust_object),
    }
}

pub unsafe fn GetPartialDateTime_DirectHandle_JSTemporalZonedDateTime(
    zoned_date_time: DirectHandle<JSTemporalZonedDateTime>,
) -> temporal_rs_PartialDateTime {
    let mut rust_object =
        JSTemporalZonedDateTime::wrapped_rust(zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    temporal_rs_PartialDateTime {
        date: temporal_GetPartialDateFromRust_Ptr_Ptr_ref_1341_a45db(&raw mut rust_object),
        time: temporal_GetPartialTimeFromRust_Ptr_Ptr_ref_1313_d3ec0(&raw mut rust_object),
    }
}

/// Helper for ToTemporalPartialDurationRecord
/// Maybe<std::optional> since the Maybe handles errors and the optional handles
/// missing fields
pub unsafe fn GetSingleDurationField(
    isolate: *mut Isolate,
    duration_like: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String_>,
) -> Maybe<__Cr_optional_15d95<f64>> {
    let mut val = DirectHandle::<Object>::new();
    //  Let val be ? Get(temporalDurationLike, fieldName).
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        duration_like,
        DirectHandle::<Name>::new_T_669::<String_>(field_name),
    )
    .internal_To_T_const_85_50569(&raw mut val)
    {
        return Maybe::<__Cr_optional_15d95<f64>>::v8_new_NullMaybeType_308a4(kNullMaybe);
    }
    // c. If val is not undefined, then
    if IsUndefined(val.internal_op_deref_const_1a7e3()) {
        v8_Just_T_148_b0ff5::<__Cr_optional_15d95<f64>>(__Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt))
    } else {
        let mut field = 0.0f64;
        // 5. If val is not undefined, set result.[[val]] to
        // ?ToIntegerIfIntegral(val).
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerIfIntegral(isolate, val), &raw mut field) {
            return Maybe::<__Cr_optional_15d95<f64>>::v8_new_NullMaybeType_308a4(kNullMaybe);
        }
        v8_Just_T_148_b0ff5::<__Cr_optional_15d95<f64>>(__Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(field))
    }
}

/// GetSingleDurationField, but also casts into an integer, erroring if out of
/// range.
///
/// Can be removed once https://github.com/boa-dev/temporal/issues/189 has been
/// fixed.
pub unsafe fn GetSingleDurationFieldInteger(
    isolate: *mut Isolate,
    duration_like: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String_>,
) -> Maybe<__Cr_optional_15d95<isize>> {
    let mut ret_opt = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    if !Maybe::<__Cr_optional_15d95<f64>>::v8_To_T_const_44cf5(
        &GetSingleDurationField(isolate, duration_like, field_name),
        &raw mut ret_opt,
    ) {
        return Maybe::<__Cr_optional_15d95<isize>>::v8_new_NullMaybeType_60807(kNullMaybe);
    }
    if ret_opt.base.base.base.base.base.__Cr_has_value_const_bef97() {
        let ret_ = *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut ret_opt);
        if !IsValueInRangeForNumericType_isize_f64(ret_) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<29>(
                            Isolate::factory(isolate),
                            c"Duration field out of range.".as_ptr() as *const [i8; 29],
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
            return Maybe::<__Cr_optional_15d95<isize>>::v8_new_NullMaybeType_60807(kNullMaybe);
        }
        v8_Just_T_148_b0ff5::<__Cr_optional_15d95<isize>>(__Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(
            rt::f64_to_isize(ret_),
        ))
    } else {
        v8_Just_T_148_b0ff5::<__Cr_optional_15d95<isize>>(__Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(
            nullopt,
        ))
    }
}

pub unsafe fn ToOffsetString_plain(p0: *mut Maybe<string>, p1: *mut Isolate, p2: usize) {
    ToOffsetString(p0, p1, rt::same_bytes(p2))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-tooffsetstring
pub unsafe fn ToOffsetString(ret: *mut Maybe<string>, isolate: *mut Isolate, argument: DirectHandle<Object>) {
    // 1. Let offset be ?ToPrimitive(argument, string).
    let mut offset_prim = DirectHandle::<Object>::new();
    if IsJSReceiver(argument.internal_op_deref_const_1a7e3()) {
        if !JSReceiver::ToPrimitive_DirectHandle(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(argument, SourceLocation::CurrentIfDebug()),
            to_primitive_hint::kString,
        )
        .internal_To_T_const_289_0bbc7(&raw mut offset_prim)
        {
            Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
            return;
        }
    } else {
        offset_prim = argument;
    }
    // 2. If offset is not a String, throw a TypeError exception.
    if !IsString(offset_prim.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<23>(
                        Isolate::factory(isolate),
                        c"Offset must be string.".as_ptr() as *const [i8; 23],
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
        Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
        return;
    }
    // 3. Perform ?ParseDateTimeUTCOffset(offset).
    let offset_str =
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(offset_prim, SourceLocation::CurrentIfDebug());
    rt::local!(offset, string);
    String_::ToStdString(offset, offset_str.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _offset = rt::guard(offset);
    // TODO(manishearth) this has a minor unnecessary cost of allocating a
    // TimeZone, but it can be obviated once
    // https://github.com/boa-dev/temporal/issues/330 is fixed.
    if Maybe::<temporal_rs_TimeZone>::v8_IsEmpty_const_0dcf9(&ExtractRustResult_TimeZone(
        isolate,
        &mut temporal_rs_TimeZone::try_from_offset_str(string::to_string_view(offset)),
    )) {
        Maybe::<string>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
        return;
    }
    Just_string_148(ret, offset);
}

pub unsafe fn ToTemporalTimeZoneIdentifier(
    isolate: *mut Isolate,
    tz_like: DirectHandle<Object>,
) -> Maybe<temporal_rs_TimeZone> {
    // 1. If temporalTimeZoneLike is an Object, then
    // a. If temporalTimeZoneLike has an [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    if IsJSTemporalZonedDateTime(tz_like.internal_op_deref_const_1a7e3()) {
        // i. Return temporalTimeZoneLike.[[TimeZone]].
        return v8_Just_T_148_a65d7::<temporal_rs_TimeZone>(&mut ZonedDateTime::timezone(CppGCManaged_Ptr::<
            ZonedDateTime,
        >::op_arrow(
            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalZonedDateTime>(
                    tz_like,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            ))
            .0,
        )));
    }
    // 2. If temporalTimeZoneLike is not a String, throw a TypeError exception.
    if !IsString(tz_like.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<50>(
                        Isolate::factory(isolate),
                        c"Time zone must be string or ZonedDateTime object.".as_ptr() as *const [i8; 50],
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
        return Maybe::<temporal_rs_TimeZone>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    let str_ = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(tz_like, SourceLocation::CurrentIfDebug());
    rt::local!(std_str, string);
    String_::ToStdString(std_str, str_.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _std_str = rt::guard(std_str);
    ExtractRustResult_TimeZone(
        isolate,
        &mut temporal_rs_TimeZone::try_from_str_with_provider(string::to_string_view(std_str), TimeZoneProvider()),
    )
}

pub unsafe fn ToTemporalTimeZoneIdentifier_plain(p0: *mut Isolate, p1: usize) -> Maybe<temporal_rs_TimeZone> {
    ToTemporalTimeZoneIdentifier(p0, rt::same_bytes(p1))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalpartialdurationrecord
pub unsafe fn ToTemporalPartialDurationRecord(
    isolate: *mut Isolate,
    duration_like_obj: DirectHandle<Object>,
) -> Maybe<temporal_rs_PartialDuration> {
    let factory = Isolate::factory(isolate);
    // 1. If temporalDurationLike is not an Object, then
    if !IsJSReceiver(duration_like_obj.internal_op_deref_const_1a7e3()) {
        // a. Throw a TypeError exception.
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<25>(
                        Isolate::factory(isolate),
                        c"Must provide a duration.".as_ptr() as *const [i8; 25],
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
        return {
            rt::local!(v_1, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_1, kNullMaybe);
            *v_1
        };
    }
    let duration_like = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
        duration_like_obj,
        SourceLocation::CurrentIfDebug(),
    );
    // 2. Let result be a new partial Duration Record with each field set to
    // undefined.
    let mut result = temporal_rs_PartialDuration {
        years: __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt),
        months: __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt),
        weeks: __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt),
        days: __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt),
        hours: __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt),
        minutes: __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt),
        seconds: __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt),
        milliseconds: __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt),
        microseconds: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
        nanoseconds: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
    };
    // Steps 3-14: get each field in alphabetical order

    if !Maybe::<__Cr_optional_15d95<isize>>::v8_To_T_const_44cf5(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_days_string_df867(factory as *mut FactoryBase<Factory>),
            ),
        ),
        &raw mut result.days,
    ) {
        return {
            rt::local!(v_2, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_2, kNullMaybe);
            *v_2
        };
    }
    if !Maybe::<__Cr_optional_15d95<isize>>::v8_To_T_const_44cf5(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_hours_string_be513(factory as *mut FactoryBase<Factory>),
            ),
        ),
        &raw mut result.hours,
    ) {
        return {
            rt::local!(v_3, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_3, kNullMaybe);
            *v_3
        };
    }
    if !Maybe::<__Cr_optional_15d95<f64>>::v8_To_T_const_44cf5(
        &GetSingleDurationField(
            isolate,
            duration_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_microseconds_string_d94e2(factory as *mut FactoryBase<Factory>),
            ),
        ),
        &raw mut result.microseconds,
    ) {
        return {
            rt::local!(v_4, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_4, kNullMaybe);
            *v_4
        };
    }
    if !Maybe::<__Cr_optional_15d95<isize>>::v8_To_T_const_44cf5(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_milliseconds_string_ad944(factory as *mut FactoryBase<Factory>),
            ),
        ),
        &raw mut result.milliseconds,
    ) {
        return {
            rt::local!(v_5, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_5, kNullMaybe);
            *v_5
        };
    }
    if !Maybe::<__Cr_optional_15d95<isize>>::v8_To_T_const_44cf5(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_minutes_string_76c04(factory as *mut FactoryBase<Factory>),
            ),
        ),
        &raw mut result.minutes,
    ) {
        return {
            rt::local!(v_6, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_6, kNullMaybe);
            *v_6
        };
    }
    if !Maybe::<__Cr_optional_15d95<isize>>::v8_To_T_const_44cf5(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_months_string_69e10(factory as *mut FactoryBase<Factory>),
            ),
        ),
        &raw mut result.months,
    ) {
        return {
            rt::local!(v_7, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_7, kNullMaybe);
            *v_7
        };
    }
    if !Maybe::<__Cr_optional_15d95<f64>>::v8_To_T_const_44cf5(
        &GetSingleDurationField(
            isolate,
            duration_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_nanoseconds_string_a0ec9(factory as *mut FactoryBase<Factory>),
            ),
        ),
        &raw mut result.nanoseconds,
    ) {
        return {
            rt::local!(v_8, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_8, kNullMaybe);
            *v_8
        };
    }
    if !Maybe::<__Cr_optional_15d95<isize>>::v8_To_T_const_44cf5(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_seconds_string_f6e82(factory as *mut FactoryBase<Factory>),
            ),
        ),
        &raw mut result.seconds,
    ) {
        return {
            rt::local!(v_9, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_9, kNullMaybe);
            *v_9
        };
    }
    if !Maybe::<__Cr_optional_15d95<isize>>::v8_To_T_const_44cf5(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_weeks_string_f341a(factory as *mut FactoryBase<Factory>),
            ),
        ),
        &raw mut result.weeks,
    ) {
        return {
            rt::local!(v_10, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_10, kNullMaybe);
            *v_10
        };
    }
    if !Maybe::<__Cr_optional_15d95<isize>>::v8_To_T_const_44cf5(
        &GetSingleDurationFieldInteger(
            isolate,
            duration_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_years_string_9a6de(factory as *mut FactoryBase<Factory>),
            ),
        ),
        &raw mut result.years,
    ) {
        return {
            rt::local!(v_11, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_11, kNullMaybe);
            *v_11
        };
    }
    // 24. If years is undefined, and months is undefined, and weeks is undefined,
    // and days is undefined, and hours is undefined, and minutes is undefined,
    // and seconds is undefined, and milliseconds is undefined, and microseconds
    // is undefined, and nanoseconds is undefined, throw a TypeError exception.

    if !result.years.base.base.base.base.base.__Cr_has_value_const_bef97()
        && !result.months.base.base.base.base.base.__Cr_has_value_const_bef97()
        && !result.weeks.base.base.base.base.base.__Cr_has_value_const_bef97()
        && !result.days.base.base.base.base.base.__Cr_has_value_const_bef97()
        && !result.hours.base.base.base.base.base.__Cr_has_value_const_bef97()
        && !result.minutes.base.base.base.base.base.__Cr_has_value_const_bef97()
        && !result.seconds.base.base.base.base.base.__Cr_has_value_const_bef97()
        && !result.milliseconds.base.base.base.base.base.__Cr_has_value_const_bef97()
        && !result.microseconds.base.base.base.base.base.__Cr_has_value_const_bef97()
        && !result.nanoseconds.base.base.base.base.base.__Cr_has_value_const_bef97()
    {
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<43>(
                        Isolate::factory(isolate),
                        c"Did not provide any valid Duration fields.".as_ptr() as *const [i8; 43],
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
        return {
            rt::local!(v_12, Maybe<temporal_rs_PartialDuration>);
            Maybe::<temporal_rs_PartialDuration>::v8_ctor_NullMaybeType_5e596(v_12, kNullMaybe);
            *v_12
        };
    }
    v8_Just_T_140_0fd59::<temporal_rs_PartialDuration>(&raw const result)
}

/// Helper for ToTemporalTimeRecord
/// Maybe<std::optional> since the Maybe handles errors and the optional handles
/// missing fields
pub unsafe fn GetSingleTimeRecordField(
    isolate: *mut Isolate,
    time_like: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String_>,
    any: *mut bool,
) -> Maybe<__Cr_optional_15d95<f64>> {
    let mut val = DirectHandle::<Object>::new();
    //  Let v be ?Get(temporalTimeLike, field_name).
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        time_like,
        DirectHandle::<Name>::new_T_669::<String_>(field_name),
    )
    .internal_To_T_const_85_50569(&raw mut val)
    {
        return Maybe::<__Cr_optional_15d95<f64>>::v8_new_NullMaybeType_308a4(kNullMaybe);
    }
    // If val is not undefined, then
    if !IsUndefined(val.internal_op_deref_const_1a7e3()) {
        let mut field = 0.0f64;
        // 5. a. Set result.[[Hour]] to ?ToIntegerWithTruncation(hour).
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, val), &raw mut field) {
            return Maybe::<__Cr_optional_15d95<f64>>::v8_new_NullMaybeType_308a4(kNullMaybe);
        }
        // b. Set any to true.
        *any = true;
        v8_Just_T_148_b0ff5::<__Cr_optional_15d95<f64>>(__Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(field))
    } else {
        v8_Just_T_148_b0ff5::<__Cr_optional_15d95<f64>>(__Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt))
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-ispartialtemporalobject
pub unsafe fn IsPartialTemporalObject(isolate: *mut Isolate, value: DirectHandle<Object>) -> Maybe<bool> {
    // 1. If value is not an Object, return false.
    if !IsHeapObject(value.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(
            Cast_HeapObject_Object_Tagged(value.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
        .op_arrow(),
    );
    if !IsJSReceiver_InstanceType(instance_type) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    let value_recvr =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(value, SourceLocation::CurrentIfDebug());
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
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    // 3. Let calendarProperty be ? Get(value, "calendar").
    let mut cal = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        value_recvr,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_calendar_string_5021e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut cal)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    // 4. If calendarProperty is not undefined, return false.
    if !IsUndefined(cal.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    // 5. Let timeZoneProperty be ? Get(value, "timeZone").
    let mut tz = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        value_recvr,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_timeZone_string_6e79c(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut tz)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    // 6. If timeZoneProperty is not undefined, return false.
    if !IsUndefined(tz.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    // 7. return true
    v8_Just_T_148_b0ff5::<bool>(true)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaltimerecord
pub unsafe fn ToTemporalTimeRecord(
    isolate: *mut Isolate,
    time_like: DirectHandle<JSReceiver>,
    method_name: *const i8,
    completeness: Completeness,
) -> Maybe<TimeRecord> {
    let factory = Isolate::factory(isolate);
    // 2. If completeness is complete, then
    // a. Let result be a new TemporalTimeLike Record with each field set to 0.
    // 3. Else,
    // a. Let result be a new TemporalTimeLike Record with each field set to
    // unset.
    let mut result: TimeRecord = if completeness == kPartial {
        TimeRecord {
            hour: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
            minute: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
            second: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
            millisecond: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
            microsecond: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
            nanosecond: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
        }
    } else {
        TimeRecord {
            hour: __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(0),
            minute: __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(0),
            second: __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(0),
            millisecond: __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(0),
            microsecond: __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(0),
            nanosecond: __Cr_optional_15d95::<f64>::__Cr_new_i32_0_i32_ref_389_6a983(0),
        }
    };
    let mut any = false;
    // Steps 3-14: get each field in alphabetical order

    if !Maybe::<__Cr_optional_15d95<f64>>::v8_To_T_const_44cf5(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_hour_string_6be09(factory as *mut FactoryBase<Factory>),
            ),
            &raw mut any,
        ),
        &raw mut result.hour,
    ) {
        return Maybe::<TimeRecord>::v8_new_NullMaybeType_15414(kNullMaybe);
    }
    if !Maybe::<__Cr_optional_15d95<f64>>::v8_To_T_const_44cf5(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_microsecond_string_15577(factory as *mut FactoryBase<Factory>),
            ),
            &raw mut any,
        ),
        &raw mut result.microsecond,
    ) {
        return Maybe::<TimeRecord>::v8_new_NullMaybeType_15414(kNullMaybe);
    }
    if !Maybe::<__Cr_optional_15d95<f64>>::v8_To_T_const_44cf5(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_millisecond_string_c8b1f(factory as *mut FactoryBase<Factory>),
            ),
            &raw mut any,
        ),
        &raw mut result.millisecond,
    ) {
        return Maybe::<TimeRecord>::v8_new_NullMaybeType_15414(kNullMaybe);
    }
    if !Maybe::<__Cr_optional_15d95<f64>>::v8_To_T_const_44cf5(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_minute_string_4bf42(factory as *mut FactoryBase<Factory>),
            ),
            &raw mut any,
        ),
        &raw mut result.minute,
    ) {
        return Maybe::<TimeRecord>::v8_new_NullMaybeType_15414(kNullMaybe);
    }
    if !Maybe::<__Cr_optional_15d95<f64>>::v8_To_T_const_44cf5(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_nanosecond_string_65a72(factory as *mut FactoryBase<Factory>),
            ),
            &raw mut any,
        ),
        &raw mut result.nanosecond,
    ) {
        return Maybe::<TimeRecord>::v8_new_NullMaybeType_15414(kNullMaybe);
    }
    if !Maybe::<__Cr_optional_15d95<f64>>::v8_To_T_const_44cf5(
        &GetSingleTimeRecordField(
            isolate,
            time_like,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_second_string_a125c(factory as *mut FactoryBase<Factory>),
            ),
            &raw mut any,
        ),
        &raw mut result.second,
    ) {
        return Maybe::<TimeRecord>::v8_new_NullMaybeType_15414(kNullMaybe);
    }
    if !any {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<38>(
                        Isolate::factory(isolate),
                        c"Must specify at least one time field.".as_ptr() as *const [i8; 38],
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
        return Maybe::<TimeRecord>::v8_new_NullMaybeType_15414(kNullMaybe);
    }
    v8_Just_T_140_39007::<TimeRecord>(&raw const result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateRecord {
    pub year: __Cr_optional_15d95<f64>,
    pub month: __Cr_optional_15d95<f64>,
    pub month_code: __Cr_optional_695cf<string, __optional_move_base_string_0>,
    pub day: __Cr_optional_15d95<f64>,
    pub era: __Cr_optional_695cf<string, __optional_move_base_string_0>,
    pub era_year: __Cr_optional_15d95<f64>,
    pub calendar: temporal_rs_AnyCalendarKind,
}

impl DateRecord {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).year = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
        (*this).month = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
        (*this).month_code = __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_5e35f();
        (*this).day = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
        (*this).era = __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_5e35f();
        (*this).era_year = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
        (*this).calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
    }

    #[inline]
    pub unsafe fn ctor_DateRecord_ref(this: *mut Self, p1: *mut Self) {
        (*this).year = (*p1).year;
        (*this).month = (*p1).month;
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
            &raw mut (*this).month_code,
            &raw mut (*p1).month_code,
        );
        (*this).day = (*p1).day;
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
            &raw mut (*this).era,
            &raw mut (*p1).era,
        );
        (*this).era_year = (*p1).era_year;
        (*this).calendar = (*p1).calendar;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).year = (*p1).year;
        (*this).month = (*p1).month;
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_optional_string_ref_da719(
            &raw mut (*this).month_code,
            &raw mut (*p1).month_code,
        );
        (*this).day = (*p1).day;
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_optional_string_ref_da719(
            &raw mut (*this).era,
            &raw mut (*p1).era,
        );
        (*this).era_year = (*p1).era_year;
        (*this).calendar = (*p1).calendar;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(&raw mut (*this).era);
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(&raw mut (*this).month_code);
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-regulatetime
    ///
    /// N.B. The spec implicitly assumes all fields are set; however
    /// we plan to call this in contexts where they are not (e.g. during
    /// .with(). Fortunately, )
    pub unsafe fn Regulate(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe<temporal_rs_PartialDate> {
        let mut partial = *kNullPartialDate.p();
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(
            &raw const (*this).month_code.base.base.base.base.base,
        ) {
            partial.month_code =
                string::to_string_view(__Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(
                    &raw mut (*this).month_code,
                ));
        }
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*this).era.base.base.base.base.base) {
            partial.era = string::to_string_view(
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(&raw mut (*this).era),
            );
        }
        partial.calendar = (*this).calendar;
        // 1. If overflow is constrain, then
        if overflow.to_Value() == temporal_rs_ArithmeticOverflow::Constrain {
            if (*this).year.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.year = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(ClampIntegralDoubleToRange_i32(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).year),
                ));
            }
            if (*this).month.base.base.base.base.base.__Cr_has_value_const_bef97() {
                __Cr_optional_15d95::<u8>::op_assign_i8_0(
                    &raw mut partial.month,
                    ClampIntegralDoubleToRange_i8(*__Cr_optional_15d95::<f64>::__Cr_value_f7c19(
                        &raw mut (*this).month,
                    )),
                );
            }
            if (*this).day.base.base.base.base.base.__Cr_has_value_const_bef97() {
                __Cr_optional_15d95::<u8>::op_assign_i8_0(
                    &raw mut partial.day,
                    ClampIntegralDoubleToRange_i8(*__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).day)),
                );
            }
            if (*this).era_year.base.base.base.base.base.__Cr_has_value_const_bef97() {
                partial.era_year = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(ClampIntegralDoubleToRange_i32(
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).era_year),
                ));
            }
        } else {
            if (*this).year.base.base.base.base.base.__Cr_has_value_const_bef97() {
                let mut result: i32 = 0;
                if !Maybe::<i32>::v8_To_T_const_78c1d(
                    &CheckDoubleInRange_i32(
                        isolate,
                        *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).year),
                    ),
                    &raw mut result,
                ) {
                    return Maybe::<temporal_rs_PartialDate>::v8_new_NullMaybeType_0d475(kNullMaybe);
                }
                partial.year = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(result);
            }
            if (*this).month.base.base.base.base.base.__Cr_has_value_const_bef97() {
                let mut result: u8 = 0;
                if !Maybe::<u8>::v8_To_T_const_78c1d(
                    &CheckDoubleInRange_u8(
                        isolate,
                        *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).month),
                    ),
                    &raw mut result,
                ) {
                    return Maybe::<temporal_rs_PartialDate>::v8_new_NullMaybeType_0d475(kNullMaybe);
                }
                partial.month = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(result);
            }
            if (*this).day.base.base.base.base.base.__Cr_has_value_const_bef97() {
                let mut result: u8 = 0;
                if !Maybe::<u8>::v8_To_T_const_78c1d(
                    &CheckDoubleInRange_u8(
                        isolate,
                        *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).day),
                    ),
                    &raw mut result,
                ) {
                    return Maybe::<temporal_rs_PartialDate>::v8_new_NullMaybeType_0d475(kNullMaybe);
                }
                partial.day = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(result);
            }
            if (*this).era_year.base.base.base.base.base.__Cr_has_value_const_bef97() {
                let mut result: i32 = 0;
                if !Maybe::<i32>::v8_To_T_const_78c1d(
                    &CheckDoubleInRange_i32(
                        isolate,
                        *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut (*this).era_year),
                    ),
                    &raw mut result,
                ) {
                    return Maybe::<temporal_rs_PartialDate>::v8_new_NullMaybeType_0d475(kNullMaybe);
                }
                partial.era_year = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(result);
            }
        }
        v8_Just_T_140_39007::<temporal_rs_PartialDate>(&raw const partial)
    }
}

/// Returned by PrepareCalendarFields
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombinedRecord {
    pub date: DateRecord,
    pub time: TimeRecord,
    pub offset: __Cr_optional_695cf<string, __optional_move_base_string_0>,
    pub time_zone: __Cr_optional_15d95<temporal_rs_TimeZone>,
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
        (*this).offset = __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_5e35f();
        (*this).time_zone = __Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_new_0c043();
    }

    #[inline]
    pub unsafe fn ctor_CombinedRecord_ref(this: *mut Self, p1: *mut Self) {
        DateRecord::ctor_DateRecord_ref(&raw mut (*this).date, &raw mut (*p1).date);
        (*this).time = (*p1).time;
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
            &raw mut (*this).offset,
            &raw mut (*p1).offset,
        );
        (*this).time_zone = (*p1).time_zone;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        DateRecord::op_assign(&raw mut (*this).date, &raw mut (*p1).date);
        (*this).time = (*p1).time;
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_optional_string_ref_da719(
            &raw mut (*this).offset,
            &raw mut (*p1).offset,
        );
        (*this).time_zone = (*p1).time_zone;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(&raw mut (*this).offset);
        DateRecord::dtor(&raw mut (*this).date);
    }

    pub unsafe fn Regulate_PartialDate(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe<temporal_rs_PartialDate> {
        DateRecord::Regulate(&raw mut (*this).date, isolate, overflow)
    }

    pub unsafe fn Regulate_PartialTime(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe<temporal_rs_PartialTime> {
        TimeRecord::Regulate(&raw mut (*this).time, isolate, overflow)
    }

    pub unsafe fn Regulate_PartialDateTime(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe<temporal_rs_PartialDateTime> {
        let mut regulated_date = *kNullPartialDate.p();
        if !Maybe::<temporal_rs_PartialDate>::To_PartialDate_ptr(
            &DateRecord::Regulate(&raw mut (*this).date, isolate, overflow),
            &raw mut regulated_date,
        ) {
            return Maybe::<temporal_rs_PartialDateTime>::v8_new_NullMaybeType_7e5f9(kNullMaybe);
        }
        let mut regulated_time = *kNullPartialTime.p();
        if !Maybe::<temporal_rs_PartialTime>::v8_To_T_const_14235(
            &TimeRecord::Regulate(&raw mut (*this).time, isolate, overflow),
            &raw mut regulated_time,
        ) {
            return Maybe::<temporal_rs_PartialDateTime>::v8_new_NullMaybeType_7e5f9(kNullMaybe);
        }
        v8_Just_T_148_a65d7::<temporal_rs_PartialDateTime>(&mut temporal_rs_PartialDateTime {
            date: regulated_date,
            time: regulated_time,
        })
    }

    pub unsafe fn Regulate_PartialZonedDateTime(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: temporal_rs_ArithmeticOverflow,
    ) -> Maybe<temporal_rs_PartialZonedDateTime> {
        let mut regulated_date = *kNullPartialDate.p();
        if !Maybe::<temporal_rs_PartialDate>::To_PartialDate_ptr(
            &DateRecord::Regulate(&raw mut (*this).date, isolate, overflow),
            &raw mut regulated_date,
        ) {
            return {
                rt::local!(v_1, Maybe<temporal_rs_PartialZonedDateTime>);
                Maybe::<temporal_rs_PartialZonedDateTime>::v8_ctor_NullMaybeType_92be3(v_1, kNullMaybe);
                *v_1
            };
        }
        let mut regulated_time = *kNullPartialTime.p();
        if !Maybe::<temporal_rs_PartialTime>::v8_To_T_const_14235(
            &TimeRecord::Regulate(&raw mut (*this).time, isolate, overflow),
            &raw mut regulated_time,
        ) {
            return {
                rt::local!(v_2, Maybe<temporal_rs_PartialZonedDateTime>);
                Maybe::<temporal_rs_PartialZonedDateTime>::v8_ctor_NullMaybeType_92be3(v_2, kNullMaybe);
                *v_2
            };
        }
        let mut record = temporal_rs_PartialZonedDateTime {
            date: regulated_date,
            time: regulated_time,
            offset: optional_string_view::__Cr_new_nullopt_t_7c9c5(nullopt),
            timezone: __Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_new_nullopt_t_7c9c5(nullopt),
        };
        if __optional_storage_base_TimeZone::__Cr_has_value_const_8f61d(
            &raw const (*this).time_zone.base.base.base.base.base,
        ) {
            __Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_op_assign_T_444_0ee33(
                &raw mut record.timezone,
                __Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_value_8f9cf(&raw mut (*this).time_zone),
            );
        }
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(
            &raw const (*this).offset.base.base.base.base.base,
        ) {
            optional_string_view::__Cr_op_assign_string_ref_0_string_ref_444_5effc(
                &raw mut record.offset,
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(&raw mut (*this).offset),
            );
        }
        v8_Just_T_140_0fd59::<temporal_rs_PartialZonedDateTime>(&raw const record)
    }
}

pub type CalendarFieldsFlag = u8;
pub mod calendar_fields_flag {
    pub const kDay: u8 = 1 << 0;
    /// Month and MonthCode
    pub const kMonthFields: u8 = 1 << 1;
    /// year, era, eraYear
    pub const kYearFields: u8 = 1 << 2;
    /// hour, minute, second, millisecond, microsecont, nanosecond
    pub const kTimeFields: u8 = 1 << 3;
    pub const kOffset: u8 = 1 << 4;
    pub const kTimeZone: u8 = 1 << 5;
}

#[inline]
pub unsafe fn op_or(lhs: CalendarFieldsFlag, rhs: CalendarFieldsFlag) -> Flags<u8, u8> {
    base_op_or_T_T_62dcf(Flags::<u8, u8>::base_new_T_a7beb(lhs), rhs)
}

pub const kAllDateFlags: Flags<u8, u8> = Flags::<u8, u8> { mask_: 7, _of: std::marker::PhantomData };

pub type RequiredFields = i32;
pub mod required_fields {
    pub const kNone: i32 = 0;
    pub const kPartial: i32 = 1;
    pub const kTimeZone: i32 = 2;
}

/// A single run of the PrepareCalendarFields iteration (Step 9, substeps a-c,
/// NOT d) Returns whether or not the field was found. Does not handle the case
/// when the field is not found.
pub unsafe fn GetSingleCalendarField_f64(
    isolate: *mut Isolate,
    fields: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String_>,
    any: *mut bool,
    output: *mut f64,
    conversion_func: Option<unsafe fn(*mut Isolate, usize) -> Maybe<f64>>,
) -> Maybe<bool> {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        fields,
        DirectHandle::<Name>::new_T_669::<String_>(field_name),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    // c. If value is not undefined, then
    if !IsUndefined(value.internal_op_deref_const_1a7e3()) {
        // i. Set any to true.
        *any = true;
        // ii. Let Conversion be the Conversion value of the same row.
        // (perform conversion)
        // ix. Set result's field whose name is given in the Field Name column of
        // the same row to value.
        if !Maybe::<f64>::MoveTo(&mut rt::known(conversion_func)(isolate, rt::same_bytes(value)), output) {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        return v8_Just_T_148_b0ff5::<bool>(true);
    }
    v8_Just_T_148_b0ff5::<bool>(false)
}

pub unsafe fn GetSingleCalendarField_string(
    isolate: *mut Isolate,
    fields: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String_>,
    any: *mut bool,
    output: *mut string,
    conversion_func: Option<unsafe fn(*mut Maybe<string>, *mut Isolate, usize)>,
) -> Maybe<bool> {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        fields,
        DirectHandle::<Name>::new_T_669::<String_>(field_name),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    // c. If value is not undefined, then
    if !IsUndefined(value.internal_op_deref_const_1a7e3()) {
        // i. Set any to true.
        *any = true;
        // ii. Let Conversion be the Conversion value of the same row.
        // (perform conversion)
        // ix. Set result's field whose name is given in the Field Name column of
        // the same row to value.
        if {
            rt::temp!(t_1, Maybe<string>);
            rt::known(conversion_func)(t_1.p(), isolate, rt::same_bytes(value));
            !Maybe::<string>::MoveTo_string_ptr(t_1.live(), output)
        } {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        return v8_Just_T_148_b0ff5::<bool>(true);
    }
    v8_Just_T_148_b0ff5::<bool>(false)
}

pub unsafe fn GetSingleCalendarField_TimeZone(
    isolate: *mut Isolate,
    fields: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String_>,
    any: *mut bool,
    output: *mut temporal_rs_TimeZone,
    conversion_func: Option<unsafe fn(*mut Isolate, usize) -> Maybe<temporal_rs_TimeZone>>,
) -> Maybe<bool> {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        fields,
        DirectHandle::<Name>::new_T_669::<String_>(field_name),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    // c. If value is not undefined, then
    if !IsUndefined(value.internal_op_deref_const_1a7e3()) {
        // i. Set any to true.
        *any = true;
        // ii. Let Conversion be the Conversion value of the same row.
        // (perform conversion)
        // ix. Set result's field whose name is given in the Field Name column of
        // the same row to value.
        if !Maybe::<temporal_rs_TimeZone>::MoveTo_TimeZone_ptr(
            &mut rt::known(conversion_func)(isolate, rt::same_bytes(value)),
            output,
        ) {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        return v8_Just_T_148_b0ff5::<bool>(true);
    }
    v8_Just_T_148_b0ff5::<bool>(false)
}

/// Same as above but for DirectHandles
pub unsafe fn GetSingleCalendarField_String_(
    isolate: *mut Isolate,
    fields: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String_>,
    any: *mut bool,
    output: *mut DirectHandle<String_>,
    conversion_func: Option<unsafe fn(*mut Isolate, usize) -> MaybeDirectHandle<String_>>,
) -> Maybe<bool> {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        fields,
        DirectHandle::<Name>::new_T_669::<String_>(field_name),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    // c. If value is not undefined, then
    if !IsUndefined(value.internal_op_deref_const_1a7e3()) {
        // i. Set any to true.
        *any = true;
        // ii. Let Conversion be the Conversion value of the same row.
        // (perform conversion)
        // ix. Set result's field whose name is given in the Field Name column of
        // the same row to value.
        if !rt::known(conversion_func)(isolate, rt::same_bytes(value)).internal_To_T_const_289_0bbc7(output) {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        return v8_Just_T_148_b0ff5::<bool>(true);
    }
    v8_Just_T_148_b0ff5::<bool>(false)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-preparecalendarfields
pub unsafe fn PrepareCalendarFields(
    ret: *mut Maybe<CombinedRecord>,
    isolate: *mut Isolate,
    kind: temporal_rs_AnyCalendarKind,
    fields: DirectHandle<JSReceiver>,
    which_fields: Flags<u8, u8>,
    required_fields: RequiredFields,
) {
    // 1. Assert: If requiredFieldNames is a List, requiredFieldNames contains
    // zero or one of each of the elements of calendarFieldNames and
    // nonCalendarFieldNames.
    // 2. Let fieldNames be the list-concatenation of calendarFieldNames and
    // nonCalendarFieldNames.
    // 3. Let extraFieldNames be CalendarExtraFields(calendar,
    // calendarFieldNames).
    // Currently al
    // 4. Set fieldNames to the list-concatenation of fieldNames and
    // extraFieldNames.
    // 5. Assert: fieldNames contains no duplicate elements.

    // All steps handled by RequiredFields/CalendarFieldsFlag being enums, and
    // CalendarExtraFields is handled by calendarUsesEras below.

    // Currently all calendars except for iso, chinese, and dangi support eras.
    // This may change, but is unlikely to.
    //
    // https://tc39.es/proposal-intl-era-monthcode/#sec-temporal-calendarsupportsera
    let calendarUsesEras = kind.to_Value() != temporal_rs_AnyCalendarKind::Iso
        && kind.to_Value() != temporal_rs_AnyCalendarKind::Chinese
        && kind.to_Value() != temporal_rs_AnyCalendarKind::Dangi;
    // 6. Let result be a Calendar Fields Record with all fields equal to unset.
    rt::local!(result, CombinedRecord);
    CombinedRecord::ctor(result);
    let _result = rt::guard(result);
    // This is not explicitly specced, but CombinedRecord contains the calendar
    // kind unlike the spec, and no caller of PrepareCalendarFields does anything
    // other than pair `fields` with `calendar` when passing to subsequent
    // algorithms.
    (*result).date.calendar = kind;
    // 7. Let any be false.
    let mut any = false;
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kDay).base_to_u8_const_a53a3() != 0 {
        let mut day = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_day_string_54940(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut day,
                Some(ToPositiveIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).date.day = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(day);
        }
    }
    if calendarUsesEras
        && base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kYearFields).base_to_u8_const_a53a3() != 0
    {
        let mut era = DirectHandle::<String_>::new();
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_String_(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_era_string_cc8dc(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut era,
                Some(Object::ToString_Object_DirectHandle_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            {
                rt::temp!(t_1, string);
                String_::ToStdString(t_1.p(), era.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_string_0_string_ref_444_a15a3(&raw mut (*result).date.era, t_1.live());
            }
        }
    }
    if calendarUsesEras
        && base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kYearFields).base_to_u8_const_a53a3() != 0
    {
        let mut eraYear = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_eraYear_string_17ba0(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut eraYear,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).date.era_year = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(eraYear);
        }
    }
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kTimeFields).base_to_u8_const_a53a3() != 0 {
        let mut hour = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_hour_string_6be09(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut hour,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.hour = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(hour);
        }
    }
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kTimeFields).base_to_u8_const_a53a3() != 0 {
        let mut microsecond = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_microsecond_string_15577(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut microsecond,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.microsecond = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(microsecond);
        }
    }
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kTimeFields).base_to_u8_const_a53a3() != 0 {
        let mut millisecond = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_millisecond_string_c8b1f(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut millisecond,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.millisecond = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(millisecond);
        }
    }
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kTimeFields).base_to_u8_const_a53a3() != 0 {
        let mut minute = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_minute_string_4bf42(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut minute,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.minute = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(minute);
        }
    }
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kMonthFields).base_to_u8_const_a53a3() != 0 {
        let mut month = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_month_string_0cbf7(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut month,
                Some(ToPositiveIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).date.month = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(month);
        }
    }
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kMonthFields).base_to_u8_const_a53a3() != 0 {
        rt::local!(monthCode, string);
        string::ctor(monthCode);
        let _monthCode = rt::guard(monthCode);
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_string(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_monthCode_string_a8c1a(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                monthCode,
                Some(ToMonthCode_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_string_0_string_ref_444_a15a3(
                &raw mut (*result).date.month_code,
                monthCode,
            );
        }
    }
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kTimeFields).base_to_u8_const_a53a3() != 0 {
        let mut nanosecond = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_nanosecond_string_65a72(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut nanosecond,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.nanosecond = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(nanosecond);
        }
    }
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kOffset).base_to_u8_const_a53a3() != 0 {
        rt::local!(offset, string);
        string::ctor(offset);
        let _offset = rt::guard(offset);
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_string(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_offset_string_8084e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                offset,
                Some(ToOffsetString_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_string_0_string_ref_444_a15a3(
                &raw mut (*result).offset,
                offset,
            );
        }
    }
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kTimeFields).base_to_u8_const_a53a3() != 0 {
        let mut second = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_second_string_a125c(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut second,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).time.second = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(second);
        }
    }
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kTimeZone).base_to_u8_const_a53a3() != 0 {
        let mut timeZone = rt::room!(temporal_rs_TimeZone);
        let mut found = false;
        if !Maybe::<bool>::MoveTo(
            &mut GetSingleCalendarField_TimeZone(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_timeZone_string_6e79c(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut timeZone,
                Some(ToTemporalTimeZoneIdentifier_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            __Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_op_assign_T_444_0ee33(
                &raw mut (*result).time_zone,
                &raw mut timeZone,
            );
        }
        if !found && required_fields == required_fields::kTimeZone {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<24>(
                            Isolate::factory(isolate),
                            kTimeZoneMissing.p(),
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
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
    }
    if base_op_and_T_T_da37f(which_fields, calendar_fields_flag::kYearFields).base_to_u8_const_a53a3() != 0 {
        let mut year = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &GetSingleCalendarField_f64(
                isolate,
                fields,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_year_string_1c3df(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut year,
                Some(ToIntegerWithTruncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
            return;
        }
        if found {
            (*result).date.year = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(year);
        }
    }
    // 10. If requiredFieldNames is partial and any is false, then
    if required_fields == required_fields::kPartial && !any {
        // a. Throw a TypeError exception.
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<42>(
                        Isolate::factory(isolate),
                        c"Must specify at least one calendar field.".as_ptr() as *const [i8; 42],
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
        Maybe::<CombinedRecord>::v8_ctor_NullMaybeType_4443c(ret, kNullMaybe);
        return;
    }
    Just_CombinedRecord(ret, result);
}

// ====== System time ======

/// https://tc39.es/proposal-temporal/#sec-systemtimezoneidentifier
pub unsafe fn UTCTimeZoneInner() -> temporal_rs_TimeZone {
    let mut result = temporal_rs_TimeZone::utc_with_provider(TimeZoneProvider());
    if result_TimeZone_TemporalError::diplomat_is_ok_const_2bf19(&raw const result) {
        return *__Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_value_7baf9(
            &mut result_TimeZone_TemporalError::ok_TimeZone(&raw mut result),
        );
    }
    // TODO(Manishearth) use https://github.com/boa-dev/temporal/pull/554 instead
    // when we can
    temporal_rs_TimeZone::zero()
}

/// https://tc39.es/proposal-temporal/#sec-systemtimezoneidentifier
pub unsafe fn UTCTimeZone() -> temporal_rs_TimeZone {
    if UTCTimeZone_UTC_TZ_guard.begin() {
        *UTCTimeZone_UTC_TZ.p() = UTCTimeZoneInner();
        UTCTimeZone_UTC_TZ_guard.end();
    }
    *UTCTimeZone_UTC_TZ.p()
}

pub static UTCTimeZone_UTC_TZ: rt::Global<temporal_rs_TimeZone> = rt::Global::zeroed();

pub static UTCTimeZone_UTC_TZ_guard: rt::StaticGuard = rt::StaticGuard::new();

// https://tc39.es/proposal-temporal/#sec-systemtimezoneidentifier

pub unsafe fn SystemTimeZoneIdentifier() -> temporal_rs_TimeZone {
    rt::local!(tz_str, string);
    Intl::DefaultTimeZone(tz_str);
    let _tz_str = rt::guard(tz_str);
    let mut tz =
        result_TimeZone_TemporalError::ok_TimeZone(&mut temporal_rs_TimeZone::try_from_identifier_str_with_provider(
            string::to_string_view(tz_str),
            TimeZoneProvider(),
        ));
    if __optional_storage_base_TimeZone::__Cr_has_value_const_8f61d(&raw const tz.base.base.base.base.base) {
        return *__Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_value_7baf9(&raw mut tz);
    }
    UTCTimeZone()
}

/// https://tc39.es/proposal-temporal/#sec-temporal-systemutcepochnanoseconds
pub unsafe fn SystemUTCEpochNanoseconds(isolate: *mut Isolate) -> temporal_rs_I128Nanoseconds {
    let context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    if !IsUndefined(Context::temporal_get_epoch_nanoseconds_callback(
        context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
    )) {
        let callback = ToCData_fn_80(
            isolate,
            Context::temporal_get_epoch_nanoseconds_callback(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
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

/// Gets a ZonedDateTime in the ISO calendar representing system time, using
/// either a passed in timezone or the system timezone.
///
/// Primarily patterned off of Now.zonedDateTimeISO(), all other callers can
/// convert to specific types.
///
/// https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
/// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
/// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
/// https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
pub unsafe fn GenericTemporalNowISO(
    isolate: *mut Isolate,
    temporal_time_zone_like: DirectHandle<Object>,
) -> Maybe<unique_ptr_ZonedDateTime> {
    let mut time_zone = rt::room!(temporal_rs_TimeZone);
    // 1. If temporalTimeZoneLike is undefined, then
    if IsUndefined(temporal_time_zone_like.internal_op_deref_const_1a7e3()) {
        // a. Let timeZone be SystemTimeZoneIdentifier().
        time_zone = SystemTimeZoneIdentifier();
        // 2. Else,
    } else {
        // a. Let timeZone be ? ToTemporalTimeZoneIdentifier(temporalTimeZoneLike).
        if !Maybe::<temporal_rs_TimeZone>::MoveTo_TimeZone_ptr(
            &mut ToTemporalTimeZoneIdentifier(isolate, temporal_time_zone_like),
            &raw mut time_zone,
        ) {
            return Maybe::<unique_ptr_ZonedDateTime>::v8_new_NullMaybeType_67ea3(kNullMaybe);
        }
    }
    // 3. Let ns be SystemUTCEpochNanoseconds().
    let ns = SystemUTCEpochNanoseconds(isolate);
    // 4. Return ! CreateTemporalZonedDateTime(ns, timeZone, "iso8601").
    // TODO(manishearth) we can avoid the multiple layers of allocation here
    // once https://github.com/boa-dev/temporal/pull/359 lands.
    let mut instant = unique_ptr_Instant::new_157();
    let _instant = rt::guard(&raw mut instant);
    if {
        rt::temp!(t_1, result_unique_ptr_Instant_TemporalError);
        rt::temp!(t_2, Maybe<unique_ptr_Instant>);
        Instant::try_new(t_1.p(), ns);
        *t_2.p() = ExtractRustResult::<Instant>(isolate, t_1.live());
        !Maybe::<unique_ptr_Instant>::MoveTo_unique_ptr_Instant_ptr(t_2.live(), &raw mut instant)
    } {
        return Maybe::<unique_ptr_ZonedDateTime>::v8_new_NullMaybeType_67ea3(kNullMaybe);
    }
    let mut zdt = unique_ptr_ZonedDateTime::new_157();
    let _zdt = rt::guard(&raw mut zdt);
    if {
        rt::temp!(t_3, result_c9b7);
        rt::temp!(t_4, Maybe<unique_ptr_ZonedDateTime>);
        Instant::to_zoned_date_time_iso_with_provider(t_3.p(), instant.op_arrow(), time_zone, TimeZoneProvider());
        *t_4.p() = ExtractRustResult::<ZonedDateTime>(isolate, t_3.live());
        !Maybe::<unique_ptr_ZonedDateTime>::MoveTo_unique_ptr_ZonedDateTime_ptr(t_4.live(), &raw mut zdt)
    } {
        return Maybe::<unique_ptr_ZonedDateTime>::v8_new_NullMaybeType_67ea3(kNullMaybe);
    }
    v8_Just_T_148_1b62d::<ZonedDateTime>(&raw mut zdt)
}

// ====== Construction operations ======

/// Implementing val.toFoo() for different Temporal types Foo
/// (this is distinct from the ToTemporalFoo abstract operations below)
pub unsafe fn GenericToTemporalMethod_b938(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainDate>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    rt::temp!(t_3, CppGCManaged_Ptr<PlainDate>);
    rt::temp!(t_1, result_ed68);
    *t_3.p() = JSTemporalPlainDate::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let this_2 = CppGCManaged_Ptr::<PlainDate>::raw(t_3.live());
    method.get::<unsafe fn(*mut result_ed68, *const PlainDate), _>(this_2)(t_1.p(), method.adjust(this_2));
    ConstructRustWrappingType_JSTemporalPlainMonthDay(isolate, t_1.live())
}

pub unsafe fn GenericToTemporalMethod_b01c(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainDate>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    rt::temp!(t_3, CppGCManaged_Ptr<PlainDate>);
    rt::temp!(t_1, result_6482);
    *t_3.p() = JSTemporalPlainDate::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let this_2 = CppGCManaged_Ptr::<PlainDate>::raw(t_3.live());
    method.get::<unsafe fn(*mut result_6482, *const PlainDate), _>(this_2)(t_1.p(), method.adjust(this_2));
    ConstructRustWrappingType_JSTemporalPlainYearMonth(isolate, t_1.live())
}

/// Same as above, but for infallible conversions
pub unsafe fn GenericToTemporalMethod_c36d(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalZonedDateTime>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<JSTemporalInstant> {
    rt::temp!(t_2, CppGCManaged_Ptr<ZonedDateTime>);
    rt::temp!(t_3, unique_ptr_Instant);
    *t_2.p() = JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let this_1 = CppGCManaged_Ptr::<ZonedDateTime>::raw(t_2.live());
    *t_3.p() = method.get::<unsafe fn(*const ZonedDateTime) -> unique_ptr_Instant, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalInstant(isolate, t_3.live())
}

pub unsafe fn GenericToTemporalMethod_9b0b(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainDateTime>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    rt::temp!(t_2, CppGCManaged_Ptr<PlainDateTime>);
    rt::temp!(t_3, unique_ptr_PlainDate);
    *t_2.p() = JSTemporalPlainDateTime::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let this_1 = CppGCManaged_Ptr::<PlainDateTime>::raw(t_2.live());
    *t_3.p() = method.get::<unsafe fn(*const PlainDateTime) -> unique_ptr_PlainDate, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(isolate, t_3.live())
}

pub unsafe fn GenericToTemporalMethod_091d(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalZonedDateTime>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    rt::temp!(t_2, CppGCManaged_Ptr<ZonedDateTime>);
    rt::temp!(t_3, unique_ptr_PlainDate);
    *t_2.p() = JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let this_1 = CppGCManaged_Ptr::<ZonedDateTime>::raw(t_2.live());
    *t_3.p() = method.get::<unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainDate, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(isolate, t_3.live())
}

pub unsafe fn GenericToTemporalMethod_5d70(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalZonedDateTime>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    rt::temp!(t_2, CppGCManaged_Ptr<ZonedDateTime>);
    rt::temp!(t_3, unique_ptr_PlainDateTime);
    *t_2.p() = JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let this_1 = CppGCManaged_Ptr::<ZonedDateTime>::raw(t_2.live());
    *t_3.p() =
        method.get::<unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainDateTime, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalPlainDateTime_unique_ptr_PlainDateTime_ref(isolate, t_3.live())
}

pub unsafe fn GenericToTemporalMethod_1af7(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainDateTime>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    rt::temp!(t_2, CppGCManaged_Ptr<PlainDateTime>);
    rt::temp!(t_3, unique_ptr_PlainTime);
    *t_2.p() = JSTemporalPlainDateTime::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let this_1 = CppGCManaged_Ptr::<PlainDateTime>::raw(t_2.live());
    *t_3.p() = method.get::<unsafe fn(*const PlainDateTime) -> unique_ptr_PlainTime, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalPlainTime_unique_ptr_PlainTime_ref(isolate, t_3.live())
}

pub unsafe fn GenericToTemporalMethod_bcbd(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalZonedDateTime>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    rt::temp!(t_2, CppGCManaged_Ptr<ZonedDateTime>);
    rt::temp!(t_3, unique_ptr_PlainTime);
    *t_2.p() = JSTemporalZonedDateTime::wrapped_rust(val.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let this_1 = CppGCManaged_Ptr::<ZonedDateTime>::raw(t_2.live());
    *t_3.p() = method.get::<unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainTime, _>(this_1)(method.adjust(this_1));
    ConstructRustWrappingType_JSTemporalPlainTime_unique_ptr_PlainTime_ref(isolate, t_3.live())
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
///
/// We split this out since Temporal is lazy-initialized; so we do not wish
/// to call ConstructRustWrappingType in a context where Temporal has not yet
/// been initialized (e.g. DurationFormat)
pub unsafe fn ToTemporalDurationRust(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<unique_ptr_Duration> {
    // 1. If item is an Object and item has an [[InitializedTemporalDuration]]
    // internal slot, then a. a. Return ! CreateTemporalDuration(item.[[Years]],
    // item.[[Months]], item.[[Weeks]], item.[[Days]], item.[[Hours]],
    // item.[[Minutes]], item.[[Seconds]], item.[[Milliseconds]],
    // item.[[Microseconds]], item.[[Nanoseconds]]).
    if IsJSTemporalDuration(item.internal_op_deref_const_1a7e3()) {
        let duration = internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalDuration>(
            item,
            SourceLocation::CurrentIfDebug(),
        );
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return v8_Just_T_148_1b62d::<Duration>(
            &mut rt::scoped(Duration::clone(CppGCManaged_Ptr::<Duration>::op_arrow(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(
                    duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            )))
            .0,
        );
    }
    // 2. If item is not an Object, then
    if !IsJSReceiver(item.internal_op_deref_const_1a7e3()) {
        // a. If item is not a String, throw a TypeError exception.
        if !IsString(item.internal_op_deref_const_1a7e3()) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<46>(
                            Isolate::factory(isolate),
                            c"Duration argument must be Duration or string.".as_ptr() as *const [i8; 46],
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
            return Maybe::<unique_ptr_Duration>::v8_new_NullMaybeType_67ea3(kNullMaybe);
        }
        let str_ = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(item, SourceLocation::CurrentIfDebug());
        // b. Let result be ? ParseTemporalDurationString(string).
        let mut rust_result = rt::room!(result_c981);
        {
            rt::temp!(t_1, __Cr_function_fn_0a004);
            rt::temp!(t_2, __Cr_function_fn_2711a);
            __Cr_function_fn_0a004::__Cr_ctor_Lambda_void_Lambda_647_36b14(
                t_1.p(),
                ToTemporalDurationRust_Lambda_2305 { _empty: 0 },
            );
            HandleStringEncodings::<unique_ptr_Duration>(&raw mut rust_result, isolate, str_, t_1.live(), {
                __Cr_function_fn_2711a::__Cr_ctor_Lambda_void_Lambda_647_68ab0(
                    t_2.p(),
                    ToTemporalDurationRust_Lambda_2309 { _empty: 0 },
                );
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        return ExtractRustResult::<Duration>(isolate, &raw mut rust_result);
    }
    rt::local!(partial, temporal_rs_PartialDuration);
    temporal_rs_PartialDuration::ctor(partial);
    if !Maybe::<temporal_rs_PartialDuration>::v8_To_T_const_14235(
        &ToTemporalPartialDurationRecord(isolate, item),
        partial,
    ) {
        return Maybe::<unique_ptr_Duration>::v8_new_NullMaybeType_67ea3(kNullMaybe);
    }
    {
        rt::temp!(t_3, result_c981);
        Duration::from_partial_duration(t_3.p(), *partial);
        ExtractRustResult::<Duration>(isolate, t_3.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDurationRust_Lambda_2305 {
    pub _empty: u8,
}

impl ToTemporalDurationRust_Lambda_2305 {
    #[inline]
    pub unsafe fn call(ret: *mut result_c981, this: *const Self, view: basic_string_view<i8, char_traits_i8>) {
        Duration::from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDurationRust_Lambda_2309 {
    pub _empty: u8,
}

impl ToTemporalDurationRust_Lambda_2309 {
    #[inline]
    pub unsafe fn call(ret: *mut result_c981, this: *const Self, view: basic_string_view<u16, char_traits_u16>) {
        Duration::from_utf16(ret, view);
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
pub unsafe fn ToTemporalDuration(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalDuration> {
    let mut duration = unique_ptr_Duration::new_157();
    let _duration = rt::guard(&raw mut duration);
    if !Maybe::<unique_ptr_Duration>::MoveTo_unique_ptr_Duration_ptr(
        &mut rt::scoped(ToTemporalDurationRust(isolate, item, method_name)).0,
        &raw mut duration,
    ) {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    ConstructRustWrappingType_JSTemporalDuration_unique_ptr_Duration_ref(isolate, &raw mut duration)
}

/// Used in DurationFormat
/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
///
/// Used by DurationFormat
pub unsafe fn ToTemporalDurationAsRecord(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<DurationRecord> {
    let mut duration = unique_ptr_Duration::new_157();
    let _duration = rt::guard(&raw mut duration);
    if !Maybe::<unique_ptr_Duration>::MoveTo_unique_ptr_Duration_ptr(
        &mut rt::scoped(ToTemporalDurationRust(isolate, item, method_name)).0,
        &raw mut duration,
    ) {
        return Maybe::<DurationRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    v8_Just_T_148_a65d7::<DurationRecord>(&mut DurationRecord {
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

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalinstant
pub unsafe fn ToTemporalInstant(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalInstant> {
    // 1. If item is an Object, then
    // a. If item has an [[InitializedTemporalInstant]] or
    //    [[InitializedTemporalZonedDateTime]] internal slot, then
    if IsJSTemporalInstant(item.internal_op_deref_const_1a7e3()) {
        let instant = internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalInstant>(
            item,
            SourceLocation::CurrentIfDebug(),
        );
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return ConstructRustWrappingType_JSTemporalInstant(
            isolate,
            &mut rt::scoped(Instant::clone(CppGCManaged_Ptr::<Instant>::op_arrow(
                &mut rt::scoped(JSTemporalInstant::wrapped_rust(
                    instant.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            )))
            .0,
        );
    } else if IsJSTemporalZonedDateTime(item.internal_op_deref_const_1a7e3()) {
        let zdt = internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalZonedDateTime>(
            item,
            SourceLocation::CurrentIfDebug(),
        );
        let ns = ZonedDateTime::epoch_nanoseconds(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(
            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                zdt.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
            .0,
        ));
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return {
            rt::temp!(t_1, result_unique_ptr_Instant_TemporalError);
            Instant::try_new(t_1.p(), ns);
            ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(isolate, t_1.live())
        };
    }
    // c. Set item to ?ToPrimitive(item, STRING).
    let mut item_prim = DirectHandle::<Object>::new();
    if IsJSReceiver(item.internal_op_deref_const_1a7e3()) {
        if !JSReceiver::ToPrimitive_DirectHandle(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(item, SourceLocation::CurrentIfDebug()),
            to_primitive_hint::kString,
        )
        .internal_To_T_const_289_0bbc7(&raw mut item_prim)
        {
            return MaybeDirectHandle::<JSTemporalInstant>::new_NullMaybeType(kNullMaybe);
        }
    } else {
        item_prim = item;
    }
    if !IsString(item_prim.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<44>(
                        Isolate::factory(isolate),
                        c"Instant argument must be Instant or string.".as_ptr() as *const [i8; 44],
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
        return MaybeDirectHandle::<JSTemporalInstant>::new_NullMaybeType(kNullMaybe);
    }
    let item_string =
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(item_prim, SourceLocation::CurrentIfDebug());
    let mut rust_result = rt::room!(result_unique_ptr_Instant_TemporalError);
    {
        rt::temp!(t_2, __Cr_function_fn_775db);
        rt::temp!(t_3, __Cr_function_fn_6c840);
        __Cr_function_fn_775db::__Cr_ctor_Lambda_void_Lambda_647_aa8f6(
            t_2.p(),
            ToTemporalInstant_Lambda_2402 { _empty: 0 },
        );
        HandleStringEncodings::<unique_ptr_Instant>(&raw mut rust_result, isolate, item_string, t_2.live(), {
            __Cr_function_fn_6c840::__Cr_ctor_Lambda_void_Lambda_647_479f6(
                t_3.p(),
                ToTemporalInstant_Lambda_2406 { _empty: 0 },
            );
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
    pub unsafe fn call(
        ret: *mut result_unique_ptr_Instant_TemporalError,
        this: *const Self,
        view: basic_string_view<i8, char_traits_i8>,
    ) {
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
    pub unsafe fn call(
        ret: *mut result_unique_ptr_Instant_TemporalError,
        this: *const Self,
        view: basic_string_view<u16, char_traits_u16>,
    ) {
        Instant::from_utf16(ret, view);
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaltime
pub unsafe fn ToTemporalTime(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<44>(
                        Isolate::factory(isolate),
                        c"Time-like argument must be object or string".as_ptr() as *const [i8; 44],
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
        return MaybeDirectHandle::<JSTemporalPlainTime>::new_NullMaybeType(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(
            Cast_HeapObject_Object_Tagged(item.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
        .op_arrow(),
    );
    // 2. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        let mut partial = *kNullPartialTime.p();
        // a. If item has an [[InitializedTemporalTime]] internal slot, then
        if IsJSTemporalPlainTime_InstanceType(instance_type) {
            let cast = internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainTime>(
                item,
                SourceLocation::CurrentIfDebug(),
            );
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<JSTemporalPlainTime>::new_NullMaybeType(kNullMaybe);
            }
            // iii. Return !CreateTemporalTime(item.[[Time]]).
            return ConstructRustWrappingType_JSTemporalPlainTime_unique_ptr_PlainTime_ref(
                isolate,
                &mut rt::scoped(PlainTime::clone(CppGCManaged_Ptr::<PlainTime>::op_arrow(
                    &mut rt::scoped(JSTemporalPlainTime::wrapped_rust(
                        cast.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0,
                )))
                .0,
            );
        } else if IsJSTemporalPlainDateTime_InstanceType(instance_type) {
            // iii. Return ! CreateTemporalTime(item.[[ISODateTime]].[[Time]]).
            partial = GetPartialTime_DirectHandle_JSTemporalPlainDateTime(internal_Cast_T_SourceLocation_520_cef79::<
                Object,
                JSTemporalPlainDateTime,
            >(
                item, SourceLocation::CurrentIfDebug()
            ));
            // c. If item has an [[InitializedTemporalZonedDateTime]] internal slot,
            // then
        } else if IsJSTemporalZonedDateTime_InstanceType(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[EpochNanoseconds]]).
            partial = GetPartialTime_DirectHandle_JSTemporalZonedDateTime(internal_Cast_T_SourceLocation_520_cef79::<
                Object,
                JSTemporalZonedDateTime,
            >(
                item, SourceLocation::CurrentIfDebug()
            ));
            // iv. Return !CreateTemporalTime(isoDateTime.[[Time]]).
        } else {
            // d. Let result be ?ToTemporalTimeRecord(item).
            let item_recvr =
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(item, SourceLocation::CurrentIfDebug());
            let mut record = TimeRecord::new();
            if !Maybe::<TimeRecord>::v8_To_T_const_14235(
                &ToTemporalTimeRecord(isolate, item_recvr, method_name, kComplete),
                &raw mut record,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainTime>::new_NullMaybeType(kNullMaybe);
            }
            // e. Let resolvedOptions be ? GetOptionsObject(options).
            // f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            let mut overflow = temporal_rs_ArithmeticOverflow::new();
            if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
                &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainTime>::new_NullMaybeType(kNullMaybe);
            }
            // g. Set result to ? RegulateTime(result.[[Hour]], result.[[Minute]],
            // result.[[Second]], result.[[Millisecond]], result.[[Microsecond]],
            // result.[[Nanosecond]], overflow).
            if !Maybe::<temporal_rs_PartialTime>::v8_To_T_const_14235(
                &TimeRecord::Regulate(&raw mut record, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainTime>::new_NullMaybeType(kNullMaybe);
            }
            return {
                rt::temp!(t_1, result_a136);
                PlainTime::from_partial(
                    t_1.p(),
                    partial,
                    __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
                );
                ConstructRustWrappingType_JSTemporalPlainTime(isolate, t_1.live())
            };
        }
        // (found in each branch above)
        let mut overflow = temporal_rs_ArithmeticOverflow::new();
        // e. Let resolvedOptions be ?GetOptionsObject(options).
        // f. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
        if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
            &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
            &raw mut overflow,
        ) {
            return MaybeDirectHandle::<JSTemporalPlainTime>::new_NullMaybeType(kNullMaybe);
        }
        {
            rt::temp!(t_2, result_a136);
            PlainTime::from_partial(
                t_2.p(),
                partial,
                __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
            );
            ConstructRustWrappingType_JSTemporalPlainTime(isolate, t_2.live())
        }
    } else {
        // a. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<44>(
                            Isolate::factory(isolate),
                            c"Time-like argument must be object or string".as_ptr() as *const [i8; 44],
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
            return MaybeDirectHandle::<JSTemporalPlainTime>::new_NullMaybeType(kNullMaybe);
        }
        let str_ = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(item, SourceLocation::CurrentIfDebug());
        let mut rust_result = rt::room!(result_a136);
        {
            rt::temp!(t_3, __Cr_function_fn_a7b04);
            rt::temp!(t_4, __Cr_function_fn_86e41);
            __Cr_function_fn_a7b04::__Cr_ctor_Lambda_void_Lambda_647_5678b(
                t_3.p(),
                ToTemporalTime_Lambda_2508 { _empty: 0 },
            );
            HandleStringEncodings::<unique_ptr_PlainTime>(&raw mut rust_result, isolate, str_, t_3.live(), {
                __Cr_function_fn_86e41::__Cr_ctor_Lambda_void_Lambda_647_72f4c(
                    t_4.p(),
                    ToTemporalTime_Lambda_2512 { _empty: 0 },
                );
                t_4.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        let mut time = unique_ptr_PlainTime::new_157();
        let _time = rt::guard(&raw mut time);
        if !Maybe::<unique_ptr_PlainTime>::MoveTo_unique_ptr_PlainTime_ptr(
            &mut rt::scoped(ExtractRustResult::<PlainTime>(isolate, &raw mut rust_result)).0,
            &raw mut time,
        ) {
            return MaybeDirectHandle::<JSTemporalPlainTime>::new_NullMaybeType(kNullMaybe);
        }
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<JSTemporalPlainTime>::new_NullMaybeType(kNullMaybe);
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
    pub unsafe fn call(ret: *mut result_a136, this: *const Self, view: basic_string_view<i8, char_traits_i8>) {
        PlainTime::from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalTime_Lambda_2512 {
    pub _empty: u8,
}

impl ToTemporalTime_Lambda_2512 {
    #[inline]
    pub unsafe fn call(ret: *mut result_a136, this: *const Self, view: basic_string_view<u16, char_traits_u16>) {
        PlainTime::from_utf16(ret, view);
    }
}

/// Instead of returning Midnight, just returns null, since temporal_rs
/// handles the midnight-setting
///
/// https://tc39.es/proposal-temporal/#sec-temporal-totimerecordormidnight
pub unsafe fn ToTimeRecordOrMidnight(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    output_time: *mut DirectHandle<JSTemporalPlainTime>,
    method_name: *const i8,
) -> Maybe<CppGCManaged_Ptr<PlainTime>> {
    // 1. If item is undefined, return MidnightTimeRecord().
    if IsUndefined(item.internal_op_deref_const_1a7e3()) {
        return Just_Ptr(&mut rt::scoped(CppGCManaged_Ptr::<PlainTime>::new()).0);
    }
    // 2. Let plainTime be ? ToTemporalTime(item).
    if !ToTemporalTime(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
        .internal_To_T_const_289_0bbc7(output_time)
    {
        return Maybe::<CppGCManaged_Ptr<PlainTime>>::v8_new_NullMaybeType_75b03(kNullMaybe);
    }
    // 3. Return plainTime.[[Time]].
    let mut empty =
        JSTemporalPlainTime::wrapped_rust((*output_time).op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _empty = rt::guard(&raw mut empty);
    Just_Ptr(&raw mut empty)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaldate
pub unsafe fn ToTemporalDate(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3a; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<40>(
                        Isolate::factory(isolate),
                        c"Date argument must be object or string.".as_ptr() as *const [i8; 40],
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
        return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(
            Cast_HeapObject_Object_Tagged(item.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
        .op_arrow(),
    );
    // 2. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        let mut partial = *kNullPartialDate.p();
        // a. If item has an [[InitializedTemporalDate]] internal slot, then
        if IsJSTemporalPlainDate_InstanceType(instance_type) {
            let cast = internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainDate>(
                item,
                SourceLocation::CurrentIfDebug(),
            );
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
            }
            // iii. Return !CreateTemporalDate(item.[[Date]], item.[[Calendar]]).
            return ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(
                isolate,
                &mut rt::scoped(PlainDate::clone(CppGCManaged_Ptr::<PlainDate>::op_arrow(
                    &mut rt::scoped(JSTemporalPlainDate::wrapped_rust(
                        cast.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0,
                )))
                .0,
            );
        } else if IsJSTemporalZonedDateTime_InstanceType(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[EpochNanoseconds]]).
            //
            // iv. Return !CreateTemporalDate(isoDateTime.[[ISODate]],
            // item.[[Calendar]]).
            partial = GetPartialDate_DirectHandle_JSTemporalZonedDateTime(internal_Cast_T_SourceLocation_520_cef79::<
                Object,
                JSTemporalZonedDateTime,
            >(
                item, SourceLocation::CurrentIfDebug()
            ));
            // c. If item has an [[InitializedTemporalDateTime]] internal slot, then
        } else if IsJSTemporalPlainDateTime_InstanceType(instance_type) {
            // iii. Return !CreateTemporalDate(item.[[ISODateTime]].[[ISODate]],
            // item.[[Calendar]]).
            partial = GetPartialDate_DirectHandle_JSTemporalPlainDateTime(internal_Cast_T_SourceLocation_520_cef79::<
                Object,
                JSTemporalPlainDateTime,
            >(
                item, SourceLocation::CurrentIfDebug()
            ));
        } else {
            // d. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
            let item_recvr =
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(item, SourceLocation::CurrentIfDebug());
            if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
                &GetTemporalCalendarIdentifierWithISODefault(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
            }
            // e. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», «», «»).
            rt::local!(fields, CombinedRecord);
            CombinedRecord::ctor(fields);
            let _fields = rt::guard(fields);
            if {
                rt::temp!(t_1, Maybe<CombinedRecord>);
                PrepareCalendarFields(t_1.p(), isolate, kind, item_recvr, kAllDateFlags, required_fields::kNone);
                !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
            } {
                return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
            }
            let mut overflow = temporal_rs_ArithmeticOverflow::new();
            // f. Let resolvedOptions be ?GetOptionsObject(options).
            // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
                &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
            }
            if !Maybe::<temporal_rs_PartialDate>::To_PartialDate_ptr(
                &CombinedRecord::Regulate_PartialDate(fields, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
            }
            return {
                rt::temp!(t_2, result_ad16);
                PlainDate::from_partial(
                    t_2.p(),
                    partial,
                    __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
                );
                ConstructRustWrappingType_JSTemporalPlainDate(isolate, t_2.live())
            };
        }
        // (from each branch above)
        // i. Let resolvedOptions be ? GetOptionsObject(options).
        // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
        }
        {
            rt::temp!(t_3, result_ad16);
            PlainDate::from_partial(
                t_3.p(),
                partial,
                __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_nullopt_t_7c9c5(nullopt),
            );
            ConstructRustWrappingType_JSTemporalPlainDate(isolate, t_3.live())
        }
    } else {
        // a. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<40>(
                            Isolate::factory(isolate),
                            c"Date argument must be object or string.".as_ptr() as *const [i8; 40],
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
            return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
        }
        let str_ = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(item, SourceLocation::CurrentIfDebug());
        // Rest of the steps handled in Rust.

        let mut date = unique_ptr_ParsedDate::new_157();
        let _date = rt::guard(&raw mut date);
        let mut rust_result = rt::room!(result_d01c);
        {
            rt::temp!(t_4, __Cr_function_fn_56624);
            rt::temp!(t_5, __Cr_function_fn_beb4f);
            __Cr_function_fn_56624::__Cr_ctor_Lambda_void_Lambda_647_3483d(
                t_4.p(),
                ToTemporalDate_Lambda_2640 { _empty: 0 },
            );
            HandleStringEncodings::<unique_ptr_ParsedDate>(&raw mut rust_result, isolate, str_, t_4.live(), {
                __Cr_function_fn_beb4f::__Cr_ctor_Lambda_void_Lambda_647_70ad9(
                    t_5.p(),
                    ToTemporalDate_Lambda_2644 { _empty: 0 },
                );
                t_5.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<unique_ptr_ParsedDate>::MoveTo_unique_ptr_ParsedDate_ptr(
            &mut rt::scoped(ExtractRustResult::<ParsedDate>(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
        }
        {
            rt::temp!(t_6, result_ad16);
            PlainDate::from_parsed(t_6.p(), date.op_deref());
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
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: basic_string_view<i8, char_traits_i8>) {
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
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: basic_string_view<u16, char_traits_u16>) {
        ParsedDate::from_utf16(ret, view);
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaldatetime
pub unsafe fn ToTemporalDateTime(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<44>(
                        Isolate::factory(isolate),
                        c"DateTime argument must be object or string.".as_ptr() as *const [i8; 44],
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
        return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(
            Cast_HeapObject_Object_Tagged(item.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
        .op_arrow(),
    );
    // 2. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        let mut partial = *kNullPartialDateTime.p();
        // a. If item has an [[InitializedTemporalDateTime]] internal slot, then
        if IsJSTemporalPlainDateTime_InstanceType(instance_type) {
            let cast = internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainDateTime>(
                item,
                SourceLocation::CurrentIfDebug(),
            );
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
            }
            // iii. Return !CreateTemporalDate(item.[[Date]], item.[[Calendar]]).
            return ConstructRustWrappingType_JSTemporalPlainDateTime_unique_ptr_PlainDateTime_ref(
                isolate,
                &mut rt::scoped(PlainDateTime::clone(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(
                    &mut rt::scoped(JSTemporalPlainDateTime::wrapped_rust(
                        cast.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0,
                )))
                .0,
            );
        } else if IsJSTemporalZonedDateTime_InstanceType(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[EpochNanoseconds]]).
            //
            // iv. Return !CreateTemporalDateTime(isoDateTime, item.[[Calendar]]).
            partial =
                GetPartialDateTime_DirectHandle_JSTemporalZonedDateTime(internal_Cast_T_SourceLocation_520_cef79::<
                    Object,
                    JSTemporalZonedDateTime,
                >(
                    item, SourceLocation::CurrentIfDebug()
                ));
            // c. If item has an [[InitializedTemporalDate]] internal slot, then
        } else if IsJSTemporalPlainDate_InstanceType(instance_type) {
            // iii. Return !CreateTemporalDate(item.[[ISODateTime]].[[ISODate]],
            // item.[[Calendar]]).
            partial = GetPartialDateTime(internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainDate>(
                item,
                SourceLocation::CurrentIfDebug(),
            ));
        } else {
            // d. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
            let item_recvr =
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(item, SourceLocation::CurrentIfDebug());
            if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
                &GetTemporalCalendarIdentifierWithISODefault(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
            }
            // e. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», « hour, minute, second, millisecond, microsecond,
            // nanosecond», «»).
            rt::local!(fields, CombinedRecord);
            CombinedRecord::ctor(fields);
            let _fields = rt::guard(fields);
            if {
                rt::temp!(t_1, Maybe<CombinedRecord>);
                PrepareCalendarFields(
                    t_1.p(),
                    isolate,
                    kind,
                    item_recvr,
                    base_op_or_T_T_62dcf(kAllDateFlags, calendar_fields_flag::kTimeFields),
                    required_fields::kNone,
                );
                !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
            } {
                return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
            }
            let mut overflow = temporal_rs_ArithmeticOverflow::new();
            // f. Let resolvedOptions be ?GetOptionsObject(options).
            // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
                &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
            }
            if !Maybe::<temporal_rs_PartialDateTime>::To_PartialDateTime_ptr(
                &CombinedRecord::Regulate_PartialDateTime(fields, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
            }
            return {
                rt::temp!(t_2, result_a930);
                PlainDateTime::from_partial(
                    t_2.p(),
                    partial,
                    __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
                );
                ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, t_2.live())
            };
        }
        let mut overflow = temporal_rs_ArithmeticOverflow::new();
        // f. Let resolvedOptions be ?GetOptionsObject(options).
        // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
        if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
            &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
            &raw mut overflow,
        ) {
            return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
        }
        {
            rt::temp!(t_3, result_a930);
            PlainDateTime::from_partial(
                t_3.p(),
                partial,
                __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
            );
            ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, t_3.live())
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<44>(
                            Isolate::factory(isolate),
                            c"DateTime argument must be object or string.".as_ptr() as *const [i8; 44],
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
            return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
        }
        let str_ = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(item, SourceLocation::CurrentIfDebug());
        // Rest of the steps handled in Rust

        let mut date = unique_ptr_ParsedDateTime::new_157();
        let _date = rt::guard(&raw mut date);
        let mut rust_result = rt::room!(result_a482);
        {
            rt::temp!(t_4, __Cr_function_fn_edfd8);
            rt::temp!(t_5, __Cr_function_fn_a0937);
            __Cr_function_fn_edfd8::__Cr_ctor_Lambda_void_Lambda_647_8302f(
                t_4.p(),
                ToTemporalDateTime_Lambda_2760 { _empty: 0 },
            );
            HandleStringEncodings::<unique_ptr_ParsedDateTime>(&raw mut rust_result, isolate, str_, t_4.live(), {
                __Cr_function_fn_a0937::__Cr_ctor_Lambda_void_Lambda_647_f5188(
                    t_5.p(),
                    ToTemporalDateTime_Lambda_2764 { _empty: 0 },
                );
                t_5.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<unique_ptr_ParsedDateTime>::MoveTo_unique_ptr_ParsedDateTime_ptr(
            &mut rt::scoped(ExtractRustResult::<ParsedDateTime>(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
        }
        {
            rt::temp!(t_6, result_a930);
            PlainDateTime::from_parsed(t_6.p(), date.op_deref());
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
    pub unsafe fn call(ret: *mut result_a482, this: *const Self, view: basic_string_view<i8, char_traits_i8>) {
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
    pub unsafe fn call(ret: *mut result_a482, this: *const Self, view: basic_string_view<u16, char_traits_u16>) {
        ParsedDateTime::from_utf16(ret, view);
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalyearmonth
pub unsafe fn ToTemporalYearMonth(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<45>(
                        Isolate::factory(isolate),
                        c"YearMonth argument must be object or string.".as_ptr() as *const [i8; 45],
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
        return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(
            Cast_HeapObject_Object_Tagged(item.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
        .op_arrow(),
    );
    // 2. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        // a. If item has an [[InitializedTemporalYearMonth]] internal slot, then
        if IsJSTemporalPlainYearMonth_InstanceType(instance_type) {
            let cast = internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainYearMonth>(
                item,
                SourceLocation::CurrentIfDebug(),
            );
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
            }
            // iii. Return ! CreateTemporalYearMonth(item.[[ISODate]],
            // item.[[Calendar]]).
            ConstructRustWrappingType_JSTemporalPlainYearMonth_unique_ptr_PlainYearMonth_ref(
                isolate,
                &mut rt::scoped(PlainYearMonth::clone(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(
                    &mut rt::scoped(JSTemporalPlainYearMonth::wrapped_rust(
                        cast.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let item_recvr =
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(item, SourceLocation::CurrentIfDebug());
            let mut kind = temporal_rs_AnyCalendarKind::new();
            if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
                &GetTemporalCalendarIdentifierWithISODefault(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
            }
            // c. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code», «», «»).
            rt::local!(fields, CombinedRecord);
            CombinedRecord::ctor(fields);
            let _fields = rt::guard(fields);
            if {
                rt::temp!(t_1, Maybe<CombinedRecord>);
                PrepareCalendarFields(
                    t_1.p(),
                    isolate,
                    kind,
                    item_recvr,
                    op_or(calendar_fields_flag::kYearFields, calendar_fields_flag::kMonthFields),
                    required_fields::kNone,
                );
                !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
            } {
                return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
            }
            // e. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).

            let mut overflow = temporal_rs_ArithmeticOverflow::new();
            if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
                &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
            }
            let mut partial = *kNullPartialDate.p();
            if !Maybe::<temporal_rs_PartialDate>::To_PartialDate_ptr(
                &CombinedRecord::Regulate_PartialDate(fields, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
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
                    __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
                );
                ConstructRustWrappingType_JSTemporalPlainYearMonth(isolate, t_2.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<45>(
                            Isolate::factory(isolate),
                            c"YearMonth argument must be object or string.".as_ptr() as *const [i8; 45],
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
            return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
        }
        let str_ = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(item, SourceLocation::CurrentIfDebug());
        // Rest of the steps handled in Rust

        let mut date = unique_ptr_ParsedDate::new_157();
        let _date = rt::guard(&raw mut date);
        let mut rust_result = rt::room!(result_d01c);
        {
            rt::temp!(t_3, __Cr_function_fn_56624);
            rt::temp!(t_4, __Cr_function_fn_beb4f);
            __Cr_function_fn_56624::__Cr_ctor_Lambda_void_Lambda_647_a5718(
                t_3.p(),
                ToTemporalYearMonth_Lambda_2861 { _empty: 0 },
            );
            HandleStringEncodings::<unique_ptr_ParsedDate>(&raw mut rust_result, isolate, str_, t_3.live(), {
                __Cr_function_fn_beb4f::__Cr_ctor_Lambda_void_Lambda_647_f5f2c(
                    t_4.p(),
                    ToTemporalYearMonth_Lambda_2865 { _empty: 0 },
                );
                t_4.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<unique_ptr_ParsedDate>::MoveTo_unique_ptr_ParsedDate_ptr(
            &mut rt::scoped(ExtractRustResult::<ParsedDate>(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
        }
        {
            rt::temp!(t_5, result_6482);
            PlainYearMonth::from_parsed(t_5.p(), date.op_deref());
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
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: basic_string_view<i8, char_traits_i8>) {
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
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: basic_string_view<u16, char_traits_u16>) {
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
    maybe_options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<ZDTOptions> {
    let mut options = ZDTOptions {
        disambiguation: temporal_rs_Disambiguation::new_Value(temporal_rs_Disambiguation::Compatible),
        offset_option: temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Reject),
        overflow: temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Constrain),
    };
    let mut options_obj = DirectHandle::<Object>::new();
    if !maybe_options_obj.internal_ToHandle_T_const_282_87837(&raw mut options_obj) {
        return v8_Just_T_140_d378b::<ZDTOptions>(options);
    }
    // (ToTemporalZonedDateTime) g. Let resolvedOptions be
    // ?GetOptionsObject(options).
    //
    // (ToTemporalZonedDateTime) h. Let disambiguation be
    // ?GetTemporalDisambiguationOption(resolvedOptions).
    if !Maybe::<temporal_rs_Disambiguation>::v8_To_T_const_78c1d(
        &GetTemporalDisambiguationOptionHandleUndefined(isolate, options_obj, method_name),
        &raw mut options.disambiguation,
    ) {
        return Maybe::<ZDTOptions>::v8_new_NullMaybeType_e4a82(kNullMaybe);
    }
    // (ToTemporalZonedDateTime) i. Let offsetOption be
    // ?GetTemporalOffsetOption(resolvedOptions, reject).
    if !Maybe::<temporal_rs_OffsetDisambiguation>::v8_To_T_const_78c1d(
        &GetTemporalOffsetOptionHandleUndefined(
            isolate,
            options_obj,
            temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Reject),
            method_name,
        ),
        &raw mut options.offset_option,
    ) {
        return Maybe::<ZDTOptions>::v8_new_NullMaybeType_e4a82(kNullMaybe);
    }
    // (ToTemporalZonedDateTime) ii. Perform
    // ?GetTemporalOverflowOption(resolvedOptions).
    if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            method_name,
        ),
        &raw mut options.overflow,
    ) {
        return Maybe::<ZDTOptions>::v8_new_NullMaybeType_e4a82(kNullMaybe);
    }
    v8_Just_T_140_d378b::<ZDTOptions>(options)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalzoneddatetime
/// Note this skips the options-parsing steps and instead asks the caller to pass
/// it in
pub unsafe fn ToTemporalZonedDateTime(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<49>(
                        Isolate::factory(isolate),
                        c"ZonedDateTime argument must be object or string.".as_ptr() as *const [i8; 49],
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
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(
            Cast_HeapObject_Object_Tagged(item.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
        .op_arrow(),
    );
    // 2. Let offsetBehaviour be option.
    // 3. Let matchBehaviour be match-exactly.
    // (handled in Rust)

    // 4. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        // a. If item has an [[InitializedTemporalZonedDateTime]] internal slot,
        // then
        if IsJSTemporalZonedDateTime_InstanceType(instance_type) {
            let cast = internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalZonedDateTime>(
                item,
                SourceLocation::CurrentIfDebug(),
            );
            // iii. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
            // iv. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
            // v. Perform ? GetTemporalOverflowOption(resolvedOptions).
            let mut options = ZDTOptions::new();
            if !Maybe::<ZDTOptions>::v8_To_T_const_78c1d(
                &GetZDTOptions(isolate, options_obj, method_name),
                &raw mut options,
            ) {
                return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
            }
            // vi. Return !CreateTemporalZonedDateTime(item.[[EpochNanoseconds]],
            // item.[[TimeZone]], item.[[Calendar]]).
            ConstructRustWrappingType_JSTemporalZonedDateTime_unique_ptr_ZonedDateTime_ref(
                isolate,
                &mut rt::scoped(ZonedDateTime::clone(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(
                    &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                        cast.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
            let item_recvr =
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(item, SourceLocation::CurrentIfDebug());
            if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
                &GetTemporalCalendarIdentifierWithISODefault(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
            }
            // c. Let fields be ? PrepareCalendarFields(calendar, item, « year,
            // month, month-code, day», « hour, minute, second, millisecond,
            // microsecond, nanosecond, offset, time-zone», « time-zone»).
            rt::local!(fields, CombinedRecord);
            CombinedRecord::ctor(fields);
            let _fields = rt::guard(fields);
            if {
                rt::temp!(t_1, Maybe<CombinedRecord>);
                PrepareCalendarFields(
                    t_1.p(),
                    isolate,
                    kind,
                    item_recvr,
                    base_op_or_T_T_62dcf(
                        base_op_or_T_T_62dcf(
                            base_op_or_T_T_62dcf(kAllDateFlags, calendar_fields_flag::kTimeFields),
                            calendar_fields_flag::kOffset,
                        ),
                        calendar_fields_flag::kTimeZone,
                    ),
                    required_fields::kTimeZone,
                );
                !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
            } {
                return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
            }
            // h. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
            // i. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
            // j. Perform ? GetTemporalOverflowOption(resolvedOptions).
            let mut options = ZDTOptions::new();
            if !Maybe::<ZDTOptions>::v8_To_T_const_78c1d(
                &GetZDTOptions(isolate, options_obj, method_name),
                &raw mut options,
            ) {
                return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
            }
            let mut partial = *kNullPartialZonedDateTime.p();
            if !Maybe::<temporal_rs_PartialZonedDateTime>::v8_To_T_const_14235(
                &CombinedRecord::Regulate_PartialZonedDateTime(fields, isolate, options.overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
            }
            {
                rt::temp!(t_2, result_c9b7);
                ZonedDateTime::from_partial_with_provider(
                    t_2.p(),
                    partial,
                    __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(options.overflow),
                    __Cr_optional_15d95::<temporal_rs_Disambiguation>::__Cr_new_T_389_124fd(options.disambiguation),
                    __Cr_optional_15d95::<temporal_rs_OffsetDisambiguation>::__Cr_new_T_389_124fd(
                        options.offset_option,
                    ),
                    TimeZoneProvider(),
                );
                ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_2.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<49>(
                            Isolate::factory(isolate),
                            c"ZonedDateTime argument must be object or string.".as_ptr() as *const [i8; 49],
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
            return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
        }
        let str_ = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(item, SourceLocation::CurrentIfDebug());
        // b. Let result be ? ParseISODateTime(item, «
        // TemporalDateTimeString[+Zoned] »).
        //
        // Steps b-l handled in Rust
        let mut parsed = unique_ptr_ParsedZonedDateTime::new_157();
        let _parsed = rt::guard(&raw mut parsed);
        let mut rust_result = rt::room!(result_03af);
        {
            rt::temp!(t_3, __Cr_function_fn_d9d6f);
            rt::temp!(t_4, __Cr_function_fn_d40d8);
            __Cr_function_fn_d9d6f::__Cr_ctor_Lambda_void_Lambda_647_155ed(
                t_3.p(),
                ToTemporalZonedDateTime_Lambda_3024 { _empty: 0 },
            );
            HandleStringEncodings::<unique_ptr_ParsedZonedDateTime>(&raw mut rust_result, isolate, str_, t_3.live(), {
                __Cr_function_fn_d40d8::__Cr_ctor_Lambda_void_Lambda_647_929c4(
                    t_4.p(),
                    ToTemporalZonedDateTime_Lambda_3029 { _empty: 0 },
                );
                t_4.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<unique_ptr_ParsedZonedDateTime>::MoveTo_unique_ptr_ParsedZonedDateTime_ptr(
            &mut rt::scoped(ExtractRustResult::<ParsedZonedDateTime>(isolate, &raw mut rust_result)).0,
            &raw mut parsed,
        ) {
            return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
        }
        // o. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
        // p. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
        // q. Perform ? GetTemporalOverflowOption(resolvedOptions).
        let mut options = ZDTOptions::new();
        if !Maybe::<ZDTOptions>::v8_To_T_const_78c1d(
            &GetZDTOptions(isolate, options_obj, method_name),
            &raw mut options,
        ) {
            return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        {
            rt::temp!(t_5, result_c9b7);
            ZonedDateTime::from_parsed_with_provider(
                t_5.p(),
                parsed.op_deref(),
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
    pub unsafe fn call(ret: *mut result_03af, this: *const Self, view: basic_string_view<i8, char_traits_i8>) {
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
    pub unsafe fn call(ret: *mut result_03af, this: *const Self, view: basic_string_view<u16, char_traits_u16>) {
        ParsedZonedDateTime::from_utf16_with_provider(ret, view, TimeZoneProvider());
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalmonthday
pub unsafe fn ToTemporalMonthDay(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !IsHeapObject(item.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<44>(
                        Isolate::factory(isolate),
                        c"MonthDay argument must be object or string.".as_ptr() as *const [i8; 44],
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
        return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(
            Cast_HeapObject_Object_Tagged(item.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
        .op_arrow(),
    );
    // 2. If item is an Object, then
    if IsJSReceiver_InstanceType(instance_type) {
        // a. If item has an [[InitializedTemporalMonthDay]] internal slot, then
        if IsJSTemporalPlainMonthDay_InstanceType(instance_type) {
            let cast = internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainMonthDay>(
                item,
                SourceLocation::CurrentIfDebug(),
            );
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
            }
            // iii. Return ! CreateTemporalMonthDay(item.[[ISODate]],
            // item.[[Calendar]]).
            ConstructRustWrappingType_JSTemporalPlainMonthDay_unique_ptr_PlainMonthDay_ref(
                isolate,
                &mut rt::scoped(PlainMonthDay::clone(CppGCManaged_Ptr::<PlainMonthDay>::op_arrow(
                    &mut rt::scoped(JSTemporalPlainMonthDay::wrapped_rust(
                        cast.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let item_recvr =
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(item, SourceLocation::CurrentIfDebug());
            let mut kind = temporal_rs_AnyCalendarKind::new();
            if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
                &GetTemporalCalendarIdentifierWithISODefault(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
            }
            // c. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», «», «»).
            rt::local!(fields, CombinedRecord);
            CombinedRecord::ctor(fields);
            let _fields = rt::guard(fields);
            if {
                rt::temp!(t_1, Maybe<CombinedRecord>);
                PrepareCalendarFields(
                    t_1.p(),
                    isolate,
                    kind,
                    item_recvr,
                    base_op_or_T_T_62dcf(
                        op_or(calendar_fields_flag::kYearFields, calendar_fields_flag::kMonthFields),
                        calendar_fields_flag::kDay,
                    ),
                    required_fields::kNone,
                );
                !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
            } {
                return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
            }
            // Remaining steps handled in Rust

            // e. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).

            let mut overflow = temporal_rs_ArithmeticOverflow::new();
            if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
                &ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
            }
            // f. Let isoDate be ? CalendarMonthDayFromFields(calendar, fields,
            //    overflow).
            //
            // g. Return ! CreateTemporalMonthDay(isoDate, calendar).
            let mut partial = *kNullPartialDate.p();
            if !Maybe::<temporal_rs_PartialDate>::To_PartialDate_ptr(
                &CombinedRecord::Regulate_PartialDate(fields, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
            }
            {
                rt::temp!(t_2, result_ed68);
                PlainMonthDay::from_partial(
                    t_2.p(),
                    partial,
                    __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
                );
                ConstructRustWrappingType_JSTemporalPlainMonthDay(isolate, t_2.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<44>(
                            Isolate::factory(isolate),
                            c"MonthDay argument must be object or string.".as_ptr() as *const [i8; 44],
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
            return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
        }
        let str_ = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(item, SourceLocation::CurrentIfDebug());
        // Rest of the steps handled in Rust

        let mut date = unique_ptr_ParsedDate::new_157();
        let _date = rt::guard(&raw mut date);
        let mut rust_result = rt::room!(result_d01c);
        {
            rt::temp!(t_3, __Cr_function_fn_56624);
            rt::temp!(t_4, __Cr_function_fn_beb4f);
            __Cr_function_fn_56624::__Cr_ctor_Lambda_void_Lambda_647_6c4af(
                t_3.p(),
                ToTemporalMonthDay_Lambda_3138 { _empty: 0 },
            );
            HandleStringEncodings::<unique_ptr_ParsedDate>(&raw mut rust_result, isolate, str_, t_3.live(), {
                __Cr_function_fn_beb4f::__Cr_ctor_Lambda_void_Lambda_647_244b7(
                    t_4.p(),
                    ToTemporalMonthDay_Lambda_3142 { _empty: 0 },
                );
                t_4.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<unique_ptr_ParsedDate>::MoveTo_unique_ptr_ParsedDate_ptr(
            &mut rt::scoped(ExtractRustResult::<ParsedDate>(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        if ToTemporalOverflowHandleUndefined(isolate, options_obj, method_name).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
        }
        {
            rt::temp!(t_5, result_ed68);
            PlainMonthDay::from_parsed(t_5.p(), date.op_deref());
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
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: basic_string_view<i8, char_traits_i8>) {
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
    pub unsafe fn call(ret: *mut result_d01c, this: *const Self, view: basic_string_view<u16, char_traits_u16>) {
        ParsedDate::month_day_from_utf16(ret, view);
    }
}

pub unsafe fn ToTemporalGeneric_JSTemporalPlainTime(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    ToTemporalTime(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
}

pub unsafe fn ToTemporalGeneric_JSTemporalPlainDate(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    ToTemporalDate(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
}

pub unsafe fn ToTemporalGeneric_JSTemporalPlainDateTime(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    ToTemporalDateTime(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
}

pub unsafe fn ToTemporalGeneric_JSTemporalPlainYearMonth(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    ToTemporalYearMonth(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
}

pub unsafe fn ToTemporalGeneric_JSTemporalPlainMonthDay(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    ToTemporalMonthDay(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
}

/// These two have a different number of arguments
pub unsafe fn ToTemporalGeneric_JSTemporalInstant(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalInstant> {
    ToTemporalInstant(isolate, item, method_name)
}

pub unsafe fn ToTemporalGeneric_JSTemporalZonedDateTime(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    ToTemporalZonedDateTime(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
}

/// A class that wraps a PlainDate or a ZonedDateTime that allows
/// them to be either owned in a unique_ptr or borrowed.
///
/// Setters should only be called once (this is not a safety
/// invariant, but the spec should not be setting things multiple
/// times)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelativeTo {
    pub date_: shared_ptr<PlainDate, *const PlainDate>,
    pub zoned_: shared_ptr<ZonedDateTime, *const ZonedDateTime>,
}

impl rt::Destroy for RelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut RelativeTo) { RelativeTo::dtor(this) }
}

impl RelativeTo {
    #[inline]
    pub unsafe fn new_RelativeTo_ref(p1: *mut Self) -> Self {
        Self {
            date_: shared_ptr::<PlainDate, *const PlainDate>::__Cr_new_T_9d0fb(&raw mut (*p1).date_),
            zoned_: shared_ptr::<ZonedDateTime, *const ZonedDateTime>::__Cr_new_T_9d0fb(&raw mut (*p1).zoned_),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        shared_ptr::<PlainDate, *const PlainDate>::__Cr_op_assign_T_31d8b(&raw mut (*this).date_, &raw mut (*p1).date_);
        shared_ptr::<ZonedDateTime, *const ZonedDateTime>::__Cr_op_assign_T_31d8b(
            &raw mut (*this).zoned_,
            &raw mut (*p1).zoned_,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<ZonedDateTime, *const ZonedDateTime>::dtor(&raw mut (*this).zoned_);
        shared_ptr::<PlainDate, *const PlainDate>::dtor(&raw mut (*this).date_);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            date_: shared_ptr::<PlainDate, *const PlainDate>::__Cr_new_f978d(),
            zoned_: shared_ptr::<ZonedDateTime, *const ZonedDateTime>::__Cr_new_f978d(),
        }
    }

    #[inline]
    pub unsafe fn new_shared_ptr_const_PlainDate(mut val: shared_ptr<PlainDate, *const PlainDate>) -> Self {
        let _val = rt::guard(&raw mut val);
        Self {
            date_: shared_ptr::<PlainDate, *const PlainDate>::__Cr_new_T_9d0fb(&raw mut val),
            zoned_: shared_ptr::<ZonedDateTime, *const ZonedDateTime>::__Cr_new_f978d(),
        }
    }

    #[inline]
    pub unsafe fn new_shared_ptr_const_ZonedDateTime(mut val: shared_ptr<ZonedDateTime, *const ZonedDateTime>) -> Self {
        let _val = rt::guard(&raw mut val);
        Self {
            date_: shared_ptr::<PlainDate, *const PlainDate>::__Cr_new_f978d(),
            zoned_: shared_ptr::<ZonedDateTime, *const ZonedDateTime>::__Cr_new_T_9d0fb(&raw mut val),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, owned: *mut temporal_rs_OwnedRelativeTo) {
        (*this).date_ = shared_ptr::<PlainDate, *const PlainDate>::__Cr_new_f978d();
        (*this).zoned_ = shared_ptr::<ZonedDateTime, *const ZonedDateTime>::__Cr_new_f978d();
        shared_ptr::<PlainDate, *const PlainDate>::op_assign_PlainDate_39d3(
            &raw mut (*this).date_,
            &raw mut (*owned).date,
        );
        shared_ptr::<ZonedDateTime, *const ZonedDateTime>::op_assign_ZonedDateTime_f263(
            &raw mut (*this).zoned_,
            &raw mut (*owned).zoned,
        );
    }

    #[inline]
    pub unsafe fn ToRust(this: *const Self) -> temporal_rs_RelativeTo {
        temporal_rs_RelativeTo { date: (*this).date_.get(), zoned: (*this).zoned_.get() }
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalrelativetooption
/// Also handles the undefined case from GetOptionsObject
pub unsafe fn GetTemporalRelativeToOptionHandleUndefined(
    isolate: *mut Isolate,
    options: DirectHandle<Object>,
) -> Maybe<RelativeTo> {
    let _ret_ = rt::scoped(RelativeTo::new());
    // Default is empty
    if IsUndefined(options.internal_op_deref_const_1a7e3()) {
        return Just_RelativeTo(&mut rt::scoped(RelativeTo::new()).0);
    }
    let relativeto_ident = FactoryBase::<Factory>::internal_relativeTo_string_13f1d(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    );
    if !IsJSReceiver(options.internal_op_deref_const_1a7e3()) {
        // (GetOptionsObject) 3. Throw a TypeError exception.
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporalWithArg,
                    Factory::NewStringFromStaticChars::<23>(
                        Isolate::factory(isolate),
                        kOptionMustBeObject.p(),
                        allocation_type::kYoung,
                    ),
                    relativeto_ident,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<RelativeTo>::v8_new_NullMaybeType_09097(kNullMaybe);
    }
    // 1. Let value be ?Get(options, "relativeTo").
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(options, SourceLocation::CurrentIfDebug()),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(relativeto_ident),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return Maybe::<RelativeTo>::v8_new_NullMaybeType_09097(kNullMaybe);
    }
    // 2. If value is undefined, return the Record { [[PlainRelativeTo]]:
    // undefined, [[ZonedRelativeTo]]: undefined }.
    if IsUndefined(value.internal_op_deref_const_1a7e3()) {
        return Just_RelativeTo(&mut rt::scoped(RelativeTo::new()).0);
    }
    // 3. Let offsetBehaviour be option.
    // 4. Let matchBehaviour be match-exactly.

    // This error is eventually thrown by step 6a; we perform a check early
    // so that we can optimize with InstanceType. Step 5-6 are unobservable
    // in this case.
    if !IsHeapObject(value.internal_op_deref_const_1a7e3()) {
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<37>(
                        Isolate::factory(isolate),
                        c"relativeTo must be object or string.".as_ptr() as *const [i8; 37],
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
        return Maybe::<RelativeTo>::v8_new_NullMaybeType_09097(kNullMaybe);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(
            Cast_HeapObject_Object_Tagged(value.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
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
                &mut rt::scoped(RelativeTo::new_shared_ptr_const_ZonedDateTime(shared_ptr::<
                    ZonedDateTime,
                    *const ZonedDateTime,
                >::__Cr_new_T_418_96f2b(
                    &mut rt::scoped(CppGCManaged_Ptr::<ZonedDateTime>::internal_as_shared_ptr_8cdcb(
                        &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                            internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalZonedDateTime>(
                                value,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                        ))
                        .0,
                    ))
                    .0,
                )))
                .0,
            );
        }
        // b. If value has an [[InitializedTemporalDate]] internal slot, then
        if IsJSTemporalPlainDate_InstanceType(instance_type) {
            // i. Return the Record { [[PlainRelativeTo]]: value, [[ZonedRelativeTo]]:
            // undefined }.
            return Just_RelativeTo(
                &mut rt::scoped(RelativeTo::new_shared_ptr_const_PlainDate(
                    shared_ptr::<PlainDate, *const PlainDate>::__Cr_new_T_418_96f2b(
                        &mut rt::scoped(CppGCManaged_Ptr::<PlainDate>::internal_as_shared_ptr_8cdcb(
                            &mut rt::scoped(JSTemporalPlainDate::wrapped_rust(
                                internal_Cast_T_SourceLocation_520_cef79::<Object, JSTemporalPlainDate>(
                                    value,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow()
                                .internal_op_arrow_const_e867b()
                                .op_arrow(),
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
                GetPartialDate_DirectHandle_JSTemporalPlainDateTime(internal_Cast_T_SourceLocation_520_cef79::<
                    Object,
                    JSTemporalPlainDateTime,
                >(
                    value, SourceLocation::CurrentIfDebug()
                ));
            let mut plain_date = unique_ptr_PlainDate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            let _plain_date = rt::guard(&raw mut plain_date);
            if {
                rt::temp!(t_1, result_ad16);
                rt::temp!(t_2, Maybe<unique_ptr_PlainDate>);
                PlainDate::from_partial(
                    t_1.p(),
                    date_record,
                    __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_nullopt_t_7c9c5(nullopt),
                );
                *t_2.p() = ExtractRustResult::<PlainDate>(isolate, t_1.live());
                !Maybe::<unique_ptr_PlainDate>::MoveTo_unique_ptr_PlainDate_ptr(t_2.live(), &raw mut plain_date)
            } {
                return Maybe::<RelativeTo>::v8_new_NullMaybeType_09097(kNullMaybe);
            }
            // ii. Return the Record { [[PlainRelativeTo]]: plainDate,
            // [[ZonedRelativeTo]]: undefined }.
            return Just_RelativeTo(
                &mut rt::scoped(RelativeTo::new_shared_ptr_const_PlainDate(
                    shared_ptr::<PlainDate, *const PlainDate>::new_PlainDate_b078(&raw mut plain_date),
                ))
                .0,
            );
        }
        // d. Let calendar be ? GetTemporalCalendarIdentifierWithISODefault(value).
        let mut kind = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        let value_recvr =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(value, SourceLocation::CurrentIfDebug());
        if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
            &GetTemporalCalendarIdentifierWithISODefault(isolate, value_recvr),
            &raw mut kind,
        ) {
            return Maybe::<RelativeTo>::v8_new_NullMaybeType_09097(kNullMaybe);
        }
        // e. Let fields be ? PrepareCalendarFields(calendar, value, « year, month,
        // month-code, day », « hour, minute, second, millisecond, microsecond,
        // nanosecond, offset, time-zone », «»).
        rt::local!(fields, CombinedRecord);
        CombinedRecord::ctor(fields);
        let _fields = rt::guard(fields);
        if {
            rt::temp!(t_3, Maybe<CombinedRecord>);
            PrepareCalendarFields(
                t_3.p(),
                isolate,
                kind,
                value_recvr,
                base_op_or_T_T_62dcf(
                    base_op_or_T_T_62dcf(
                        base_op_or_T_T_62dcf(kAllDateFlags, calendar_fields_flag::kTimeFields),
                        calendar_fields_flag::kOffset,
                    ),
                    calendar_fields_flag::kTimeZone,
                ),
                required_fields::kNone,
            );
            !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_3.live(), fields)
        } {
            return Maybe::<RelativeTo>::v8_new_NullMaybeType_09097(kNullMaybe);
        }
        let mut partial = *kNullPartialZonedDateTime.p();
        // f. Let result be ? InterpretTemporalDateTimeFields(calendar, fields,
        // constrain).
        // g. Let timeZone be fields.[[TimeZone]].
        // h. Let offsetString be fields.[[OffsetString]].
        // j. Let isoDate be result.[[ISODate]].
        // k. Let time be result.[[Time]].
        let overflow = temporal_rs_ArithmeticOverflow::Constrain;
        if !Maybe::<temporal_rs_PartialZonedDateTime>::v8_To_T_const_14235(
            &CombinedRecord::Regulate_PartialZonedDateTime(
                fields,
                isolate,
                temporal_rs_ArithmeticOverflow::new_Value(overflow),
            ),
            &raw mut partial,
        ) {
            return Maybe::<RelativeTo>::v8_new_NullMaybeType_09097(kNullMaybe);
        }
        // We use different construction methods for ZonedDateTime in these two
        // branches, so we've pulled steps 7-12 into this branch

        // 7. If timeZone is unset, then
        if !__Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_to_bool_const_7821f(&raw const partial.timezone) {
            // a. Let plainDate be ? CreateTemporalDate(isoDate, calendar).
            let mut plain_relative_to = unique_ptr_PlainDate::new_157();
            let _plain_relative_to = rt::guard(&raw mut plain_relative_to);
            if {
                rt::temp!(t_4, result_ad16);
                rt::temp!(t_5, Maybe<unique_ptr_PlainDate>);
                PlainDate::from_partial(
                    t_4.p(),
                    partial.date,
                    __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::new_Value_ref(overflow),
                );
                *t_5.p() = ExtractRustResult::<PlainDate>(isolate, t_4.live());
                !Maybe::<unique_ptr_PlainDate>::MoveTo_unique_ptr_PlainDate_ptr(t_5.live(), &raw mut plain_relative_to)
            } {
                return Maybe::<RelativeTo>::v8_new_NullMaybeType_09097(kNullMaybe);
            }
            // b. Return the Record { [[PlainRelativeTo]]: plainDate,
            // [[ZonedRelativeTo]]: undefined }.
            return Just_RelativeTo(
                &mut rt::scoped(RelativeTo::new_shared_ptr_const_PlainDate(
                    shared_ptr::<PlainDate, *const PlainDate>::new_PlainDate_b078(&raw mut plain_relative_to),
                ))
                .0,
            );
        }
        // 8. If offsetBehaviour is option, then
        // a. Let offsetNs be ! ParseDateTimeUTCOffset(offsetString).
        // 9. Else,
        // a. Let offsetNs be 0.
        // 10. Let epochNanoseconds be ? InterpretISODateTimeOffset(isoDate, time,
        // offsetBehaviour, offsetNs, timeZone, compatible, reject, matchBehaviour).

        // 11. Let zonedRelativeTo be !
        // CreateTemporalZonedDateTime(epochNanoseconds, timeZone, calendar).

        // (All these steps handled in Rust)

        let mut zoned_relative_to = unique_ptr_ZonedDateTime::new_157();
        let _zoned_relative_to = rt::guard(&raw mut zoned_relative_to);
        if {
            rt::temp!(t_6, result_c9b7);
            rt::temp!(t_7, Maybe<unique_ptr_ZonedDateTime>);
            ZonedDateTime::from_partial_with_provider(
                t_6.p(),
                partial,
                __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::new_Value_ref(overflow),
                __Cr_optional_15d95::<temporal_rs_Disambiguation>::__Cr_new_Value_0_Value_ref_389_f910e(
                    temporal_rs_Disambiguation::Compatible,
                ),
                __Cr_optional_15d95::<temporal_rs_OffsetDisambiguation>::__Cr_new_Value_0_Value_ref_389_05384(
                    temporal_rs_OffsetDisambiguation::Reject,
                ),
                TimeZoneProvider(),
            );
            *t_7.p() = ExtractRustResult::<ZonedDateTime>(isolate, t_6.live());
            !Maybe::<unique_ptr_ZonedDateTime>::MoveTo_unique_ptr_ZonedDateTime_ptr(
                t_7.live(),
                &raw mut zoned_relative_to,
            )
        } {
            return Maybe::<RelativeTo>::v8_new_NullMaybeType_09097(kNullMaybe);
        }
        // 12. Return the Record { [[PlainRelativeTo]]: undefined,
        // [[ZonedRelativeTo]]: zonedRelativeTo }.
        Just_RelativeTo(
            &mut rt::scoped(RelativeTo::new_shared_ptr_const_ZonedDateTime(shared_ptr::<
                ZonedDateTime,
                *const ZonedDateTime,
            >::new_ZonedDateTime_39e0(
                &raw mut zoned_relative_to
            )))
            .0,
        )
    } else {
        // a. If value is not a String, throw a TypeError exception.
        if !IsString_InstanceType(instance_type) {
            let isolate_4 = isolate;
            Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_4),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<37>(
                            Isolate::factory(isolate),
                            c"relativeTo must be object or string.".as_ptr() as *const [i8; 37],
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
            return Maybe::<RelativeTo>::v8_new_NullMaybeType_09097(kNullMaybe);
        }
        let str_ = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(value, SourceLocation::CurrentIfDebug());
        // b. Let result be ? ParseISODateTime(value, «
        // TemporalDateTimeString[+Zoned], TemporalDateTimeString[~Zoned] »). Rest
        // of the steps handled in Rust
        let mut relative_to = temporal_rs_OwnedRelativeTo::new();
        let _relative_to = rt::guard(&raw mut relative_to);
        let mut rust_result = rt::room!(result_OwnedRelativeTo_TemporalError);
        {
            rt::temp!(t_8, __Cr_function_fn_b016a);
            rt::temp!(t_9, __Cr_function_fn_c0bde);
            __Cr_function_fn_b016a::__Cr_ctor_Lambda_void_Lambda_647_8871f(
                t_8.p(),
                GetTemporalRelativeToOptionHandleUndefined_Lambda_3399 { _empty: 0 },
            );
            HandleStringEncodings::<temporal_rs_OwnedRelativeTo>(&raw mut rust_result, isolate, str_, t_8.live(), {
                __Cr_function_fn_c0bde::__Cr_ctor_Lambda_void_Lambda_647_b5023(
                    t_9.p(),
                    GetTemporalRelativeToOptionHandleUndefined_Lambda_3404 { _empty: 0 },
                );
                t_9.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<temporal_rs_OwnedRelativeTo>::MoveTo_OwnedRelativeTo_ptr(
            &mut rt::scoped(ExtractRustResult_OwnedRelativeTo(isolate, &raw mut rust_result)).0,
            &raw mut relative_to,
        ) {
            return Maybe::<RelativeTo>::v8_new_NullMaybeType_09097(kNullMaybe);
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
    pub unsafe fn call(
        ret: *mut result_OwnedRelativeTo_TemporalError,
        this: *const Self,
        view: basic_string_view<i8, char_traits_i8>,
    ) {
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
    pub unsafe fn call(
        ret: *mut result_OwnedRelativeTo_TemporalError,
        this: *const Self,
        view: basic_string_view<u16, char_traits_u16>,
    ) {
        temporal_rs_OwnedRelativeTo::from_utf16_with_provider(ret, view, TimeZoneProvider());
    }
}

/// Generic function for all DifferenceTemporalFoo operations
///
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalinstant
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplaindate
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplaindatetime
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplainyearmonth
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalzoneddatetime
pub unsafe fn GenericDifferenceTemporal_JSTemporalInstant(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: temporal_rs_Unit,
    handle: DirectHandle<JSTemporalInstant>,
    other_obj: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle::<JSTemporalInstant>::new();
    if !ToTemporalGeneric_JSTemporalInstant(isolate, other_obj, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut other)
    {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        smallest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_nullopt_t_7c9c5(nullopt),
        increment: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
    };
    let mut this_rust = JSTemporalInstant::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust = JSTemporalInstant::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    if !Maybe::<temporal_rs_DifferenceSettings>::v8_To_T_const_14235(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_T_389_124fd(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_Ptr::<Instant>::raw(&raw mut this_rust);
    operation
        .get::<unsafe fn(*mut result_c981, *const Instant, *const Instant, temporal_rs_DifferenceSettings), _>(this_1)(
        &raw mut diff,
        operation.adjust(this_1),
        CppGCManaged_Ptr::<Instant>::op_deref(&raw mut other_rust),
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
    handle: DirectHandle<JSTemporalPlainDate>,
    other_obj: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle::<JSTemporalPlainDate>::new();
    if !ToTemporalGeneric_JSTemporalPlainDate(isolate, other_obj, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut other)
    {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        smallest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_nullopt_t_7c9c5(nullopt),
        increment: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
    };
    let mut this_rust = JSTemporalPlainDate::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust = JSTemporalPlainDate::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a RangeError exception.
    if Calendar::kind(PlainDate::calendar(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut this_rust))).to_Value()
        != Calendar::kind(PlainDate::calendar(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut other_rust))).to_Value()
    {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate_2), message_template::kMismatchedCalendars)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    if !Maybe::<temporal_rs_DifferenceSettings>::v8_To_T_const_14235(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_T_389_124fd(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_Ptr::<PlainDate>::raw(&raw mut this_rust);
    operation
        .get::<unsafe fn(*mut result_c981, *const PlainDate, *const PlainDate, temporal_rs_DifferenceSettings), _>(
            this_1,
        )(
        &raw mut diff,
        operation.adjust(this_1),
        CppGCManaged_Ptr::<PlainDate>::op_deref(&raw mut other_rust),
        settings,
    );
    let _diff = rt::guard(&raw mut diff);
    ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut diff)
}

pub unsafe fn GenericDifferenceTemporal_JSTemporalPlainDateTime(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: temporal_rs_Unit,
    handle: DirectHandle<JSTemporalPlainDateTime>,
    other_obj: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !ToTemporalGeneric_JSTemporalPlainDateTime(isolate, other_obj, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut other)
    {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        smallest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_nullopt_t_7c9c5(nullopt),
        increment: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
    };
    let mut this_rust =
        JSTemporalPlainDateTime::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust =
        JSTemporalPlainDateTime::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a RangeError exception.
    if Calendar::kind(PlainDateTime::calendar(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut this_rust)))
        .to_Value()
        != Calendar::kind(PlainDateTime::calendar(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut other_rust)))
            .to_Value()
    {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate_2), message_template::kMismatchedCalendars)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    if !Maybe::<temporal_rs_DifferenceSettings>::v8_To_T_const_14235(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_T_389_124fd(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_Ptr::<PlainDateTime>::raw(&raw mut this_rust);
    operation.get::<unsafe fn(*mut result_c981, *const PlainDateTime, *const PlainDateTime, temporal_rs_DifferenceSettings), _>(this_1)(&raw mut diff, operation.adjust(this_1), CppGCManaged_Ptr::<PlainDateTime>::op_deref(&raw mut other_rust), settings);
    let _diff = rt::guard(&raw mut diff);
    ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut diff)
}

pub unsafe fn GenericDifferenceTemporal_JSTemporalPlainTime(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: temporal_rs_Unit,
    handle: DirectHandle<JSTemporalPlainTime>,
    other_obj: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle::<JSTemporalPlainTime>::new();
    if !ToTemporalGeneric_JSTemporalPlainTime(isolate, other_obj, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut other)
    {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        smallest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_nullopt_t_7c9c5(nullopt),
        increment: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
    };
    let mut this_rust = JSTemporalPlainTime::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust = JSTemporalPlainTime::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    if !Maybe::<temporal_rs_DifferenceSettings>::v8_To_T_const_14235(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_T_389_124fd(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_Ptr::<PlainTime>::raw(&raw mut this_rust);
    operation
        .get::<unsafe fn(*mut result_c981, *const PlainTime, *const PlainTime, temporal_rs_DifferenceSettings), _>(
            this_1,
        )(
        &raw mut diff,
        operation.adjust(this_1),
        CppGCManaged_Ptr::<PlainTime>::op_deref(&raw mut other_rust),
        settings,
    );
    let _diff = rt::guard(&raw mut diff);
    ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut diff)
}

pub unsafe fn GenericDifferenceTemporal_JSTemporalPlainYearMonth(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: temporal_rs_Unit,
    handle: DirectHandle<JSTemporalPlainYearMonth>,
    other_obj: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle::<JSTemporalPlainYearMonth>::new();
    if !ToTemporalGeneric_JSTemporalPlainYearMonth(isolate, other_obj, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut other)
    {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        smallest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_nullopt_t_7c9c5(nullopt),
        increment: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
    };
    let mut this_rust =
        JSTemporalPlainYearMonth::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust =
        JSTemporalPlainYearMonth::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a RangeError exception.
    if Calendar::kind(PlainYearMonth::calendar(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut this_rust)))
        .to_Value()
        != Calendar::kind(PlainYearMonth::calendar(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut other_rust)))
            .to_Value()
    {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate_2), message_template::kMismatchedCalendars)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    if !Maybe::<temporal_rs_DifferenceSettings>::v8_To_T_const_14235(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_T_389_124fd(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_Ptr::<PlainYearMonth>::raw(&raw mut this_rust);
    operation.get::<unsafe fn(*mut result_c981, *const PlainYearMonth, *const PlainYearMonth, temporal_rs_DifferenceSettings), _>(this_1)(&raw mut diff, operation.adjust(this_1), CppGCManaged_Ptr::<PlainYearMonth>::op_deref(&raw mut other_rust), settings);
    let _diff = rt::guard(&raw mut diff);
    ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut diff)
}

pub unsafe fn GenericDifferenceTemporal_JSTemporalZonedDateTime_Provider(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: temporal_rs_Unit,
    handle: DirectHandle<JSTemporalZonedDateTime>,
    other_obj: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
    provider: *const Provider,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !ToTemporalGeneric_JSTemporalZonedDateTime(isolate, other_obj, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut other)
    {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    let mut settings = temporal_rs_DifferenceSettings {
        largest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        smallest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_nullopt_t_7c9c5(nullopt),
        increment: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
    };
    let mut this_rust =
        JSTemporalZonedDateTime::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _this_rust = rt::guard(&raw mut this_rust);
    let mut other_rust =
        JSTemporalZonedDateTime::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _other_rust = rt::guard(&raw mut other_rust);
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a RangeError exception.
    if Calendar::kind(ZonedDateTime::calendar(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut this_rust)))
        .to_Value()
        != Calendar::kind(ZonedDateTime::calendar(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut other_rust)))
            .to_Value()
    {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate_2), message_template::kMismatchedCalendars)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    if !Maybe::<temporal_rs_DifferenceSettings>::v8_To_T_const_14235(
        &GetDifferenceSettingsWithoutChecks(
            isolate,
            options,
            group,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_T_389_124fd(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle::<JSTemporalDuration>::new_NullMaybeType(kNullMaybe);
    }
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(result_c981);
    let this_1 = CppGCManaged_Ptr::<ZonedDateTime>::raw(&raw mut this_rust);
    operation.get::<unsafe fn(
        *mut result_c981,
        *const ZonedDateTime,
        *const ZonedDateTime,
        temporal_rs_DifferenceSettings,
        *const Provider,
    ), _>(this_1)(
        &raw mut diff,
        operation.adjust(this_1),
        CppGCManaged_Ptr::<ZonedDateTime>::op_deref(&raw mut other_rust),
        settings,
        provider,
    );
    let _diff = rt::guard(&raw mut diff);
    ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut diff)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtodate
/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtodatetime
/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtoyearmonth
/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtozoneddatetime
pub unsafe fn AddDurationToGeneric_b092(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle<JSTemporalPlainDate>,
    temporal_duration_like: DirectHandle<Object>,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
    if !ToTemporalDuration(isolate, temporal_duration_like, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut other_duration)
    {
        return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
    }
    // 2. If operation is subtract, set duration to
    // CreateNegatedTemporalDuration(duration).

    // (handled by Rust, we should not double-negate)

    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
    }
    let mut rust_object =
        JSTemporalPlainDate::wrapped_rust(temporal_js_type.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // Remaining steps handled in Rust.
    let mut added = rt::room!(result_ad16);
    let this_1 = CppGCManaged_Ptr::<PlainDate>::raw(&raw mut rust_object);
    operation.get::<unsafe fn(*mut result_ad16, *const PlainDate, *const Duration, usize), _>(this_1)(
        &raw mut added,
        operation.adjust(this_1),
        CppGCManaged_Ptr::<Duration>::op_deref(
            &mut rt::scoped(JSTemporalDuration::wrapped_rust(
                other_duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
            .0,
        ),
        rt::same_bytes(__Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow)),
    );
    let _added = rt::guard(&raw mut added);
    ConstructRustWrappingType_JSTemporalPlainDate(isolate, &raw mut added)
}

pub unsafe fn AddDurationToGeneric_62c2(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle<JSTemporalPlainDateTime>,
    temporal_duration_like: DirectHandle<Object>,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
    if !ToTemporalDuration(isolate, temporal_duration_like, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut other_duration)
    {
        return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
    }
    // 2. If operation is subtract, set duration to
    // CreateNegatedTemporalDuration(duration).

    // (handled by Rust, we should not double-negate)

    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
    }
    let mut rust_object =
        JSTemporalPlainDateTime::wrapped_rust(temporal_js_type.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // Remaining steps handled in Rust.
    let mut added = rt::room!(result_a930);
    let this_1 = CppGCManaged_Ptr::<PlainDateTime>::raw(&raw mut rust_object);
    operation.get::<unsafe fn(*mut result_a930, *const PlainDateTime, *const Duration, usize), _>(this_1)(
        &raw mut added,
        operation.adjust(this_1),
        CppGCManaged_Ptr::<Duration>::op_deref(
            &mut rt::scoped(JSTemporalDuration::wrapped_rust(
                other_duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
            .0,
        ),
        rt::same_bytes(__Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow)),
    );
    let _added = rt::guard(&raw mut added);
    ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, &raw mut added)
}

pub unsafe fn AddDurationToGeneric_6877(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle<JSTemporalPlainYearMonth>,
    temporal_duration_like: DirectHandle<Object>,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
    if !ToTemporalDuration(isolate, temporal_duration_like, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut other_duration)
    {
        return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
    }
    // 2. If operation is subtract, set duration to
    // CreateNegatedTemporalDuration(duration).

    // (handled by Rust, we should not double-negate)

    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
    }
    let mut rust_object =
        JSTemporalPlainYearMonth::wrapped_rust(temporal_js_type.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // Remaining steps handled in Rust.
    let mut added = rt::room!(result_6482);
    let this_1 = CppGCManaged_Ptr::<PlainYearMonth>::raw(&raw mut rust_object);
    operation.get::<unsafe fn(*mut result_6482, *const PlainYearMonth, *const Duration, u32), _>(this_1)(
        &raw mut added,
        operation.adjust(this_1),
        CppGCManaged_Ptr::<Duration>::op_deref(
            &mut rt::scoped(JSTemporalDuration::wrapped_rust(
                other_duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
            .0,
        ),
        rt::same_bytes(overflow),
    );
    let _added = rt::guard(&raw mut added);
    ConstructRustWrappingType_JSTemporalPlainYearMonth(isolate, &raw mut added)
}

pub unsafe fn AddDurationToGeneric_40bc(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle<JSTemporalZonedDateTime>,
    temporal_duration_like: DirectHandle<Object>,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
    provider: *const Provider,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
    if !ToTemporalDuration(isolate, temporal_duration_like, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut other_duration)
    {
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    // 2. If operation is subtract, set duration to
    // CreateNegatedTemporalDuration(duration).

    // (handled by Rust, we should not double-negate)

    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    let mut rust_object =
        JSTemporalZonedDateTime::wrapped_rust(temporal_js_type.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // Remaining steps handled in Rust.
    let mut added = rt::room!(result_c9b7);
    let this_1 = CppGCManaged_Ptr::<ZonedDateTime>::raw(&raw mut rust_object);
    operation
        .get::<unsafe fn(*mut result_c9b7, *const ZonedDateTime, *const Duration, usize, *const Provider), _>(this_1)(
        &raw mut added,
        operation.adjust(this_1),
        CppGCManaged_Ptr::<Duration>::op_deref(
            &mut rt::scoped(JSTemporalDuration::wrapped_rust(
                other_duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
            .0,
        ),
        rt::same_bytes(__Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow)),
        provider,
    );
    let _added = rt::guard(&raw mut added);
    ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, &raw mut added)
}

// ====== .with() methods ======

/// Helper for GenericWith: extract relevant options from options_obj, call
/// .with() on Rust type.
///
/// Steps 8 and later from
/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
pub unsafe fn GenericWithHelper_JSTemporalPlainDate_PartialDate(
    isolate: *mut Isolate,
    rust_object: *const CppGCManaged_Ptr<PlainDate>,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
    }
    let mut partial = temporal_rs_PartialDate::new();
    if !Maybe::<temporal_rs_PartialDate>::To_PartialDate_ptr(
        &CombinedRecord::Regulate_PartialDate(fields, isolate, overflow),
        &raw mut partial,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t_1, result_ad16);
        PlainDate::with(
            t_1.p(),
            (*rust_object).op_arrow_const(),
            partial,
            __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
        );
        ConstructRustWrappingType_JSTemporalPlainDate(isolate, t_1.live())
    }
}

pub unsafe fn GenericWithHelper_8dd1(
    isolate: *mut Isolate,
    rust_object: *const CppGCManaged_Ptr<PlainDateTime>,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
    }
    let mut partial = temporal_rs_PartialDateTime::new();
    if !Maybe::<temporal_rs_PartialDateTime>::To_PartialDateTime_ptr(
        &CombinedRecord::Regulate_PartialDateTime(fields, isolate, overflow),
        &raw mut partial,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t_1, result_a930);
        PlainDateTime::with(
            t_1.p(),
            (*rust_object).op_arrow_const(),
            partial,
            __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
        );
        ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, t_1.live())
    }
}

pub unsafe fn GenericWithHelper_8f34(
    isolate: *mut Isolate,
    rust_object: *const CppGCManaged_Ptr<PlainMonthDay>,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
    }
    let mut partial = temporal_rs_PartialDate::new();
    if !Maybe::<temporal_rs_PartialDate>::To_PartialDate_ptr(
        &CombinedRecord::Regulate_PartialDate(fields, isolate, overflow),
        &raw mut partial,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t_1, result_ed68);
        PlainMonthDay::with(
            t_1.p(),
            (*rust_object).op_arrow_const(),
            partial,
            __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
        );
        ConstructRustWrappingType_JSTemporalPlainMonthDay(isolate, t_1.live())
    }
}

pub unsafe fn GenericWithHelper_7620(
    isolate: *mut Isolate,
    rust_object: *const CppGCManaged_Ptr<PlainYearMonth>,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
    }
    let mut partial = temporal_rs_PartialDate::new();
    if !Maybe::<temporal_rs_PartialDate>::To_PartialDate_ptr(
        &CombinedRecord::Regulate_PartialDate(fields, isolate, overflow),
        &raw mut partial,
    ) {
        return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t_1, result_6482);
        PlainYearMonth::with(
            t_1.p(),
            (*rust_object).op_arrow_const(),
            partial,
            __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
        );
        ConstructRustWrappingType_JSTemporalPlainYearMonth(isolate, t_1.live())
    }
}

/// ZonedDateTime needs to extract extra options
///
/// Steps 19 and later in
/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
pub unsafe fn GenericWithHelper_ccba(
    isolate: *mut Isolate,
    rust_object: *const CppGCManaged_Ptr<ZonedDateTime>,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // 19. Let resolvedOptions be ? GetOptionsObject(options).

    // (Not explicitly needed since we use HandleUndefined methods)

    let mut disambiguation = temporal_rs_Disambiguation::new();
    let mut offset_option = temporal_rs_OffsetDisambiguation::new();
    let mut overflow = temporal_rs_ArithmeticOverflow::new();
    // 20. Let disambiguation be
    // ? GetTemporalDisambiguationOption(resolvedOptions).
    if !Maybe::<temporal_rs_Disambiguation>::v8_To_T_const_78c1d(
        &GetTemporalDisambiguationOptionHandleUndefined(isolate, options_obj, method_name),
        &raw mut disambiguation,
    ) {
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    // 21. Let offset be ? GetTemporalOffsetOption(resolvedOptions, prefer).
    if !Maybe::<temporal_rs_OffsetDisambiguation>::v8_To_T_const_78c1d(
        &GetTemporalOffsetOptionHandleUndefined(
            isolate,
            options_obj,
            temporal_rs_OffsetDisambiguation::new_Value(temporal_rs_OffsetDisambiguation::Prefer),
            method_name,
        ),
        &raw mut offset_option,
    ) {
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    // 22. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
        &ToTemporalOverflowHandleUndefined(
            isolate,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    let mut partial = *kNullPartialZonedDateTime.p();
    if !Maybe::<temporal_rs_PartialZonedDateTime>::v8_To_T_const_14235(
        &CombinedRecord::Regulate_PartialZonedDateTime(fields, isolate, overflow),
        &raw mut partial,
    ) {
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t_1, result_c9b7);
        ZonedDateTime::with_with_provider(
            t_1.p(),
            (*rust_object).op_arrow_const(),
            partial,
            __Cr_optional_15d95::<temporal_rs_Disambiguation>::__Cr_new_T_389_124fd(disambiguation),
            __Cr_optional_15d95::<temporal_rs_OffsetDisambiguation>::__Cr_new_T_389_124fd(offset_option),
            __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
            TimeZoneProvider(),
        );
        ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
///
/// The function has comments for PlainDate, but the non-Rust-side code for the
/// others is identical.
pub unsafe fn GenericWith_JSTemporalPlainDate_PartialDate(
    isolate: *mut Isolate,
    this_obj: DirectHandle<JSTemporalPlainDate>,
    temporal_like_obj: DirectHandle<Object>,
    options_obj: DirectHandle<Object>,
    flags: Flags<u8, u8>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    // 1. Let temporalDate be the this value.
    // 2. Perform ? RequireInternalSlot(temporalDate,
    // [[InitializedTemporalDate]]).

    // (handled by type system)

    // 3. If ? IsPartialTemporalObject(temporalDateLike) is false, throw a
    // TypeError exception.

    let mut is_partial = false;
    if !Maybe::<bool>::v8_To_T_const_78c1d(&IsPartialTemporalObject(isolate, temporal_like_obj), &raw mut is_partial) {
        return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
    }
    if !is_partial {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<55>(
                        Isolate::factory(isolate),
                        kWithNoPartial.p(),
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
        return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
    }
    // IsPartialTemporalObject only returns true for valid JSReceivers.
    let options_recvr = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
        temporal_like_obj,
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust_object =
        JSTemporalPlainDate::wrapped_rust(this_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind = Calendar::kind(PlainDate::calendar(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust_object)));
    // 5. Let fields be ISODateToFields(calendar, temporalDate.[[ISODate]], date).

    // (handled in Rust code, not observable)

    // 6. Let partialDate be ? PrepareCalendarFields(calendar, temporalDateLike, «
    // year, month, month-code, day », « », partial).

    rt::local!(fields, CombinedRecord);
    CombinedRecord::ctor(fields);
    let _fields = rt::guard(fields);
    if {
        rt::temp!(t_1, Maybe<CombinedRecord>);
        PrepareCalendarFields(t_1.p(), isolate, kind, options_recvr, flags, required_fields::kPartial);
        !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
    } {
        return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
    }
    // 7. Set fields to CalendarMergeFields(calendar, fields, partialDate).

    // (handled in Rust code, not observable)

    // Fetching options handled by GenericWithHelper.
    // Remaining steps handled by Rust code called by GenericWithHelper.

    GenericWithHelper_JSTemporalPlainDate_PartialDate(isolate, &raw const rust_object, fields, options_obj, method_name)
}

pub unsafe fn GenericWith_ede6(
    isolate: *mut Isolate,
    this_obj: DirectHandle<JSTemporalPlainDateTime>,
    temporal_like_obj: DirectHandle<Object>,
    options_obj: DirectHandle<Object>,
    flags: Flags<u8, u8>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    // 1. Let temporalDate be the this value.
    // 2. Perform ? RequireInternalSlot(temporalDate,
    // [[InitializedTemporalDate]]).

    // (handled by type system)

    // 3. If ? IsPartialTemporalObject(temporalDateLike) is false, throw a
    // TypeError exception.

    let mut is_partial = false;
    if !Maybe::<bool>::v8_To_T_const_78c1d(&IsPartialTemporalObject(isolate, temporal_like_obj), &raw mut is_partial) {
        return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
    }
    if !is_partial {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<55>(
                        Isolate::factory(isolate),
                        kWithNoPartial.p(),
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
        return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
    }
    // IsPartialTemporalObject only returns true for valid JSReceivers.
    let options_recvr = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
        temporal_like_obj,
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust_object =
        JSTemporalPlainDateTime::wrapped_rust(this_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind =
        Calendar::kind(PlainDateTime::calendar(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust_object)));
    // 5. Let fields be ISODateToFields(calendar, temporalDate.[[ISODate]], date).

    // (handled in Rust code, not observable)

    // 6. Let partialDate be ? PrepareCalendarFields(calendar, temporalDateLike, «
    // year, month, month-code, day », « », partial).

    rt::local!(fields, CombinedRecord);
    CombinedRecord::ctor(fields);
    let _fields = rt::guard(fields);
    if {
        rt::temp!(t_1, Maybe<CombinedRecord>);
        PrepareCalendarFields(t_1.p(), isolate, kind, options_recvr, flags, required_fields::kPartial);
        !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
    } {
        return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
    }
    // 7. Set fields to CalendarMergeFields(calendar, fields, partialDate).

    // (handled in Rust code, not observable)

    // Fetching options handled by GenericWithHelper.
    // Remaining steps handled by Rust code called by GenericWithHelper.

    GenericWithHelper_8dd1(isolate, &raw const rust_object, fields, options_obj, method_name)
}

pub unsafe fn GenericWith_99f6(
    isolate: *mut Isolate,
    this_obj: DirectHandle<JSTemporalPlainMonthDay>,
    temporal_like_obj: DirectHandle<Object>,
    options_obj: DirectHandle<Object>,
    flags: Flags<u8, u8>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    // 1. Let temporalDate be the this value.
    // 2. Perform ? RequireInternalSlot(temporalDate,
    // [[InitializedTemporalDate]]).

    // (handled by type system)

    // 3. If ? IsPartialTemporalObject(temporalDateLike) is false, throw a
    // TypeError exception.

    let mut is_partial = false;
    if !Maybe::<bool>::v8_To_T_const_78c1d(&IsPartialTemporalObject(isolate, temporal_like_obj), &raw mut is_partial) {
        return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
    }
    if !is_partial {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<55>(
                        Isolate::factory(isolate),
                        kWithNoPartial.p(),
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
        return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
    }
    // IsPartialTemporalObject only returns true for valid JSReceivers.
    let options_recvr = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
        temporal_like_obj,
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust_object =
        JSTemporalPlainMonthDay::wrapped_rust(this_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind =
        Calendar::kind(PlainMonthDay::calendar(CppGCManaged_Ptr::<PlainMonthDay>::op_arrow(&raw mut rust_object)));
    // 5. Let fields be ISODateToFields(calendar, temporalDate.[[ISODate]], date).

    // (handled in Rust code, not observable)

    // 6. Let partialDate be ? PrepareCalendarFields(calendar, temporalDateLike, «
    // year, month, month-code, day », « », partial).

    rt::local!(fields, CombinedRecord);
    CombinedRecord::ctor(fields);
    let _fields = rt::guard(fields);
    if {
        rt::temp!(t_1, Maybe<CombinedRecord>);
        PrepareCalendarFields(t_1.p(), isolate, kind, options_recvr, flags, required_fields::kPartial);
        !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
    } {
        return MaybeDirectHandle::<JSTemporalPlainMonthDay>::new_NullMaybeType(kNullMaybe);
    }
    // 7. Set fields to CalendarMergeFields(calendar, fields, partialDate).

    // (handled in Rust code, not observable)

    // Fetching options handled by GenericWithHelper.
    // Remaining steps handled by Rust code called by GenericWithHelper.

    GenericWithHelper_8f34(isolate, &raw const rust_object, fields, options_obj, method_name)
}

pub unsafe fn GenericWith_54ce(
    isolate: *mut Isolate,
    this_obj: DirectHandle<JSTemporalPlainYearMonth>,
    temporal_like_obj: DirectHandle<Object>,
    options_obj: DirectHandle<Object>,
    flags: Flags<u8, u8>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // 1. Let temporalDate be the this value.
    // 2. Perform ? RequireInternalSlot(temporalDate,
    // [[InitializedTemporalDate]]).

    // (handled by type system)

    // 3. If ? IsPartialTemporalObject(temporalDateLike) is false, throw a
    // TypeError exception.

    let mut is_partial = false;
    if !Maybe::<bool>::v8_To_T_const_78c1d(&IsPartialTemporalObject(isolate, temporal_like_obj), &raw mut is_partial) {
        return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
    }
    if !is_partial {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<55>(
                        Isolate::factory(isolate),
                        kWithNoPartial.p(),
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
        return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
    }
    // IsPartialTemporalObject only returns true for valid JSReceivers.
    let options_recvr = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
        temporal_like_obj,
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust_object =
        JSTemporalPlainYearMonth::wrapped_rust(this_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind =
        Calendar::kind(PlainYearMonth::calendar(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut rust_object)));
    // 5. Let fields be ISODateToFields(calendar, temporalDate.[[ISODate]], date).

    // (handled in Rust code, not observable)

    // 6. Let partialDate be ? PrepareCalendarFields(calendar, temporalDateLike, «
    // year, month, month-code, day », « », partial).

    rt::local!(fields, CombinedRecord);
    CombinedRecord::ctor(fields);
    let _fields = rt::guard(fields);
    if {
        rt::temp!(t_1, Maybe<CombinedRecord>);
        PrepareCalendarFields(t_1.p(), isolate, kind, options_recvr, flags, required_fields::kPartial);
        !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
    } {
        return MaybeDirectHandle::<JSTemporalPlainYearMonth>::new_NullMaybeType(kNullMaybe);
    }
    // 7. Set fields to CalendarMergeFields(calendar, fields, partialDate).

    // (handled in Rust code, not observable)

    // Fetching options handled by GenericWithHelper.
    // Remaining steps handled by Rust code called by GenericWithHelper.

    GenericWithHelper_7620(isolate, &raw const rust_object, fields, options_obj, method_name)
}

pub unsafe fn GenericWith_e48c(
    isolate: *mut Isolate,
    this_obj: DirectHandle<JSTemporalZonedDateTime>,
    temporal_like_obj: DirectHandle<Object>,
    options_obj: DirectHandle<Object>,
    flags: Flags<u8, u8>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // 1. Let temporalDate be the this value.
    // 2. Perform ? RequireInternalSlot(temporalDate,
    // [[InitializedTemporalDate]]).

    // (handled by type system)

    // 3. If ? IsPartialTemporalObject(temporalDateLike) is false, throw a
    // TypeError exception.

    let mut is_partial = false;
    if !Maybe::<bool>::v8_To_T_const_78c1d(&IsPartialTemporalObject(isolate, temporal_like_obj), &raw mut is_partial) {
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    if !is_partial {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<55>(
                        Isolate::factory(isolate),
                        kWithNoPartial.p(),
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
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    // IsPartialTemporalObject only returns true for valid JSReceivers.
    let options_recvr = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
        temporal_like_obj,
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust_object =
        JSTemporalZonedDateTime::wrapped_rust(this_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _rust_object = rt::guard(&raw mut rust_object);
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind =
        Calendar::kind(ZonedDateTime::calendar(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust_object)));
    // 5. Let fields be ISODateToFields(calendar, temporalDate.[[ISODate]], date).

    // (handled in Rust code, not observable)

    // 6. Let partialDate be ? PrepareCalendarFields(calendar, temporalDateLike, «
    // year, month, month-code, day », « », partial).

    rt::local!(fields, CombinedRecord);
    CombinedRecord::ctor(fields);
    let _fields = rt::guard(fields);
    if {
        rt::temp!(t_1, Maybe<CombinedRecord>);
        PrepareCalendarFields(t_1.p(), isolate, kind, options_recvr, flags, required_fields::kPartial);
        !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
    } {
        return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
    }
    // 7. Set fields to CalendarMergeFields(calendar, fields, partialDate).

    // (handled in Rust code, not observable)

    // Fetching options handled by GenericWithHelper.
    // Remaining steps handled by Rust code called by GenericWithHelper.

    GenericWithHelper_ccba(isolate, &raw const rust_object, fields, options_obj, method_name)
}

// ====== Misc ======

pub unsafe fn ToRustTimeZone(
    isolate: *mut Isolate,
    tz: basic_string_view<i8, char_traits_i8>,
) -> Maybe<temporal_rs_TimeZone> {
    ExtractRustResult_TimeZone(isolate, &mut temporal_rs_TimeZone::try_from_str_with_provider(tz, TimeZoneProvider()))
}

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        years: DirectHandle<Object>,
        months: DirectHandle<Object>,
        weeks: DirectHandle<Object>,
        days: DirectHandle<Object>,
        hours: DirectHandle<Object>,
        minutes: DirectHandle<Object>,
        seconds: DirectHandle<Object>,
        milliseconds: DirectHandle<Object>,
        microseconds: DirectHandle<Object>,
        nanoseconds: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.internal_op_deref_const_e170f()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.Duration".as_ptr(),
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
        // 2. If years is undefined, let y be 0; else let y be
        // ? ToIntegerIfIntegral(years).
        let mut y: isize = 0;
        if !IsUndefined(years.internal_op_deref_const_1a7e3()) {
            if !Maybe::<isize>::v8_To_T_const_78c1d(&ToIntegerTypeIfIntegral_isize(isolate, years), &raw mut y) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 3. If months is undefined, let mo be 0; else let mo be
        // ? ToIntegerIfIntegral(months).
        let mut mo: isize = 0;
        if !IsUndefined(months.internal_op_deref_const_1a7e3()) {
            if !Maybe::<isize>::v8_To_T_const_78c1d(&ToIntegerTypeIfIntegral_isize(isolate, months), &raw mut mo) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 4. If weeks is undefined, let w be 0; else let w be
        // ? ToIntegerIfIntegral(weeks).
        let mut w: isize = 0;
        if !IsUndefined(weeks.internal_op_deref_const_1a7e3()) {
            if !Maybe::<isize>::v8_To_T_const_78c1d(&ToIntegerTypeIfIntegral_isize(isolate, weeks), &raw mut w) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 5. If days is undefined, let d be 0; else let d be
        // ? ToIntegerIfIntegral(days).
        let mut d: isize = 0;
        if !IsUndefined(days.internal_op_deref_const_1a7e3()) {
            if !Maybe::<isize>::v8_To_T_const_78c1d(&ToIntegerTypeIfIntegral_isize(isolate, days), &raw mut d) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 6. If hours is undefined, let h be 0; else let h be
        // ? ToIntegerIfIntegral(hours).
        let mut h: isize = 0;
        if !IsUndefined(hours.internal_op_deref_const_1a7e3()) {
            if !Maybe::<isize>::v8_To_T_const_78c1d(&ToIntegerTypeIfIntegral_isize(isolate, hours), &raw mut h) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 7. If minutes is undefined, let m be 0; else let m be
        // ? ToIntegerIfIntegral(minutes).
        let mut m: isize = 0;
        if !IsUndefined(minutes.internal_op_deref_const_1a7e3()) {
            if !Maybe::<isize>::v8_To_T_const_78c1d(&ToIntegerTypeIfIntegral_isize(isolate, minutes), &raw mut m) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 8. If seconds is undefined, let s be 0; else let s be
        // ? ToIntegerIfIntegral(seconds).
        let mut s: isize = 0;
        if !IsUndefined(seconds.internal_op_deref_const_1a7e3()) {
            if !Maybe::<isize>::v8_To_T_const_78c1d(&ToIntegerTypeIfIntegral_isize(isolate, seconds), &raw mut s) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 9. If milliseconds is undefined, let ms be 0; else let ms be
        // ? ToIntegerIfIntegral(milliseconds).
        let mut ms: isize = 0;
        if !IsUndefined(milliseconds.internal_op_deref_const_1a7e3()) {
            if !Maybe::<isize>::v8_To_T_const_78c1d(&ToIntegerTypeIfIntegral_isize(isolate, milliseconds), &raw mut ms)
            {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 10. If microseconds is undefined, let mis be 0; else let mis be
        // ? ToIntegerIfIntegral(microseconds).
        let mut mis: f64 = 0.0;
        if !IsUndefined(microseconds.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerIfIntegral(isolate, microseconds), &raw mut mis) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 11. If nanoseconds is undefined, let ns be 0; else let ns be
        // ? ToIntegerIfIntegral(nanoseconds).
        let mut ns: f64 = 0.0;
        if !IsUndefined(nanoseconds.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerIfIntegral(isolate, nanoseconds), &raw mut ns) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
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

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !ToTemporalDuration(isolate, one_obj, JSTemporalDuration_Compare_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut one)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        let mut two = DirectHandle::<Self>::new();
        if !ToTemporalDuration(isolate, two_obj, JSTemporalDuration_Compare_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut two)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        let mut relative_to = RelativeTo::new();
        let _relative_to = rt::guard(&raw mut relative_to);
        if !Maybe::<RelativeTo>::MoveTo_RelativeTo_ptr(
            &mut rt::scoped(GetTemporalRelativeToOptionHandleUndefined(isolate, options_obj)).0,
            &raw mut relative_to,
        ) {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        let mut comparison: i8 = 0;
        if !Maybe::<i8>::v8_To_T_const_78c1d(
            &ExtractRustResult_i8(
                isolate,
                &mut Duration::compare_with_provider(
                    CppGCManaged_Ptr::<Duration>::op_arrow(
                        &mut rt::scoped(Self::wrapped_rust(one.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                            .0,
                    ),
                    CppGCManaged_Ptr::<Duration>::op_deref(
                        &mut rt::scoped(Self::wrapped_rust(two.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                            .0,
                    ),
                    RelativeTo::ToRust(&raw const relative_to),
                    TimeZoneProvider(),
                ),
            ),
            &raw mut comparison,
        ) {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Smi>::new_T_259::<Smi>(direct_handle_Smi(Smi::FromInt(comparison as i32), isolate))
    }
}

pub static JSTemporalDuration_Compare_method_name: rt::Const<[i8; 26]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.compare"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.from
    pub unsafe fn From(isolate: *mut Isolate, item: DirectHandle<Object>) -> MaybeDirectHandle<Self> {
        ToTemporalDuration(isolate, item, JSTemporalDuration_From_method_name.p() as *const i8)
    }
}

pub static JSTemporalDuration_From_method_name: rt::Const<[i8; 23]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.from"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.round
    pub unsafe fn Round(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let duration be the this value.
        // 2. Perform ? RequireInternalSlot(duration,
        // [[InitializedTemporalDuration]]).

        // (handled by type system)
        // 3. If roundTo is undefined, then
        if IsUndefined(round_to_obj.internal_op_deref_const_1a7e3()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<34>(
                            Isolate::factory(isolate),
                            kRoundToMissing.p(),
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
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if IsString(round_to_obj.internal_op_deref_const_1a7e3()) {
            // a. Let paramString be roundTo.
            let param_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                round_to_obj,
                SourceLocation::CurrentIfDebug(),
            );
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(
                Factory::NewJSObjectWithNullProto(factory),
            );
            // TODO(manishearth) Ideally we don't have to perform this allocation
            // c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, round_to, DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(param_string), v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(round_to_obj.internal_op_deref_const_1a7e3()) {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<27>(
                                Isolate::factory(isolate),
                                kRoundToMustBeObject.p(),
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
            round_to = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                round_to_obj,
                SourceLocation::CurrentIfDebug(),
            );
        }
        // 6. Let smallestUnitPresent be true.
        // 7. Let largestUnitPresent be true.

        // (handled by Rust)

        // 8. NOTE: (...)

        // 9. Let largestUnit be ? GetTemporalUnitValuedOption(roundTo, "largestUnit",
        // unset).
        let mut largest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_largestUnit_string_c4109(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                default_value::kUnset,
                JSTemporalDuration_Round_method_name.p() as *const i8,
            ),
            &raw mut largest_unit,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 10. Let relativeToRecord be ? GetTemporalRelativeToOption(roundTo).
        // 11. Let zonedRelativeTo be relativeToRecord.[[ZonedRelativeTo]].
        // 12. Let plainRelativeTo be relativeToRecord.[[PlainRelativeTo]].

        let mut relative_to = RelativeTo::new();
        let _relative_to = rt::guard(&raw mut relative_to);
        if !Maybe::<RelativeTo>::MoveTo_RelativeTo_ptr(
            &mut rt::scoped(GetTemporalRelativeToOptionHandleUndefined(
                isolate,
                DirectHandle::<Object>::new_T_669::<JSReceiver>(round_to),
            ))
            .0,
            &raw mut relative_to,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 13. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(
            &GetRoundingIncrementOption(isolate, round_to),
            &raw mut rounding_increment,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 14. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !Maybe::<temporal_rs_RoundingMode>::v8_To_T_const_78c1d(
            &GetRoundingModeOption(
                isolate,
                round_to,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::HalfExpand),
                JSTemporalDuration_Round_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 15. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", unset).
        let mut smallest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                default_value::kUnset,
                JSTemporalDuration_Round_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 16. Perform ? ValidateTemporalUnitValue(smallestUnit, datetime).
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kDateTime,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust

        let options = temporal_rs_RoundingOptions {
            largest_unit,
            smallest_unit,
            rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(rounding_mode),
            increment: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(rounding_increment),
        };
        let mut rounded = rt::room!(result_c981);
        Duration::round_with_provider(
            &raw mut rounded,
            CppGCManaged_Ptr::<Duration>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    pub unsafe fn Total(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        total_of_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle_Number {
        // 1. Let duration be the this value.
        // 2. Perform ? RequireInternalSlot(duration,
        // [[InitializedTemporalDuration]]).

        // (handled by type system)

        // 3. If totalOf is undefined, throw a TypeError exception.
        if IsUndefined(total_of_obj.internal_op_deref_const_1a7e3()) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<33>(
                            Isolate::factory(isolate),
                            c"Must specify a totalOf parameter".as_ptr() as *const [i8; 33],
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
            return MaybeDirectHandle_Number::new_NullMaybeType(kNullMaybe);
        }
        let factory = Isolate::factory(isolate);
        // 4. If totalOf is a String, then
        let total_of: DirectHandle<JSReceiver>;
        if IsString(total_of_obj.internal_op_deref_const_1a7e3()) {
            // a. Let paramString be totalOf.
            let param_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                total_of_obj,
                SourceLocation::CurrentIfDebug(),
            );
            // b. Set totalOf to ! OrdinaryObjectCreate(null).
            total_of = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(
                Factory::NewJSObjectWithNullProto(factory),
            );
            // c. Perform ! CreateDataPropertyOrThrow(total_of, "unit", paramString).
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, total_of, DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_unit_string_039e9(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(param_string), v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, total_of, factory->unit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set totalOf to ? GetOptionsObject(totalOf).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(total_of_obj.internal_op_deref_const_1a7e3()) {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<27>(
                                Isolate::factory(isolate),
                                c"totalOf must be an object.".as_ptr() as *const [i8; 27],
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
                return MaybeDirectHandle_Number::new_NullMaybeType(kNullMaybe);
            }
            total_of = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                total_of_obj,
                SourceLocation::CurrentIfDebug(),
            );
        }
        // 6. NOTE (...)

        // 7. Let relativeToRecord be ? GetTemporalRelativeToOption(totalOf).
        // 8. Let zonedRelativeTo be relativeToRecord.[[ZonedRelativeTo]].
        // 9. Let plainRelativeTo be relativeToRecord.[[PlainRelativeTo]].

        let mut relative_to = RelativeTo::new();
        let _relative_to = rt::guard(&raw mut relative_to);
        if !Maybe::<RelativeTo>::MoveTo_RelativeTo_ptr(
            &mut rt::scoped(GetTemporalRelativeToOptionHandleUndefined(
                isolate,
                DirectHandle::<Object>::new_T_669::<JSReceiver>(total_of),
            ))
            .0,
            &raw mut relative_to,
        ) {
            return MaybeDirectHandle_Number::new_NullMaybeType(kNullMaybe);
        }
        // 10. Let unit be ? GetTemporalUnitValuedOption(totalOf, "unit", required).
        let mut unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                total_of,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_unit_string_039e9(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                default_value::kRequired,
                JSTemporalDuration_Total_method_name.p() as *const i8,
            ),
            &raw mut unit,
        ) {
            return MaybeDirectHandle_Number::new_NullMaybeType(kNullMaybe);
        }
        // 11. Perform ? ValidateTemporalUnitValue(unit, datetime).
        if ValidateTemporalUnitValue(
            isolate,
            unit,
            unit_group::kDateTime,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_Number::new_NullMaybeType(kNullMaybe);
        }
        // We set required to true.
        // Remaining steps handled in Rust
        let mut ret_ = 0.0f64;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &ExtractRustResult_f64(
                isolate,
                &mut Duration::total_with_provider(
                    CppGCManaged_Ptr::<Duration>::op_arrow(
                        &mut rt::scoped(Self::wrapped_rust(
                            duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ))
                        .0,
                    ),
                    *__Cr_optional_15d95::<temporal_rs_Unit>::__Cr_value_f7c19(&raw mut unit),
                    RelativeTo::ToRust(&raw const relative_to),
                    TimeZoneProvider(),
                ),
            ),
            &raw mut ret_,
        ) {
            return MaybeDirectHandle_Number::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Number::new_T_263::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, ret_),
        )
    }
}

pub static JSTemporalDuration_Total_method_name: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.total"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        rt::local!(partial, temporal_rs_PartialDuration);
        temporal_rs_PartialDuration::ctor(partial);
        if !Maybe::<temporal_rs_PartialDuration>::v8_To_T_const_14235(
            &ToTemporalPartialDurationRecord(isolate, temporal_duration_like),
            partial,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        if !(*partial).years.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*partial).years = __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(Duration::years(CppGCManaged_Ptr::<
                Duration,
            >::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            )));
        }
        if !(*partial).months.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*partial).months = __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(Duration::months(
                CppGCManaged_Ptr::<Duration>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                        .0,
                ),
            ));
        }
        if !(*partial).months.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*partial).months = __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(Duration::months(
                CppGCManaged_Ptr::<Duration>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                        .0,
                ),
            ));
        }
        if !(*partial).weeks.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*partial).weeks = __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(Duration::weeks(CppGCManaged_Ptr::<
                Duration,
            >::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            )));
        }
        if !(*partial).days.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*partial).days = __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(Duration::days(CppGCManaged_Ptr::<
                Duration,
            >::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            )));
        }
        if !(*partial).hours.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*partial).hours = __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(Duration::hours(CppGCManaged_Ptr::<
                Duration,
            >::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            )));
        }
        if !(*partial).minutes.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*partial).minutes = __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(Duration::minutes(
                CppGCManaged_Ptr::<Duration>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                        .0,
                ),
            ));
        }
        if !(*partial).seconds.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*partial).seconds = __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(Duration::seconds(
                CppGCManaged_Ptr::<Duration>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                        .0,
                ),
            ));
        }
        if !(*partial).milliseconds.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*partial).milliseconds = __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(Duration::milliseconds(
                CppGCManaged_Ptr::<Duration>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                        .0,
                ),
            ));
        }
        if !(*partial).microseconds.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*partial).microseconds = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Duration::microseconds(
                CppGCManaged_Ptr::<Duration>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                        .0,
                ),
            ));
        }
        if !(*partial).nanoseconds.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*partial).nanoseconds = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Duration::nanoseconds(
                CppGCManaged_Ptr::<Duration>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                        .0,
                ),
            ));
        }
        {
            rt::temp!(t_1, result_c981);
            Duration::from_partial_duration(t_1.p(), *partial);
            ConstructRustWrappingType_JSTemporalDuration(isolate, t_1.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.sign
    pub unsafe fn Sign(isolate: *mut Isolate, duration: DirectHandle<Self>) -> MaybeDirectHandle<Smi> {
        let sign = Duration::sign(CppGCManaged_Ptr::<Duration>::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
        ));
        MaybeDirectHandle::<Smi>::new_T_259::<Smi>(direct_handle_Smi(Smi::FromInt(sign.to_Value()), isolate))
    }

    /// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.blank
    pub unsafe fn Blank(isolate: *mut Isolate, duration: DirectHandle<Self>) -> MaybeDirectHandle<Oddball> {
        MaybeDirectHandle::<Oddball>::new_T_263::<Boolean>(FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Duration::sign(CppGCManaged_Ptr::<Duration>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ))
            .to_Value()
                == temporal_rs_Sign::Zero,
        ))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.negated
    pub unsafe fn Negated(isolate: *mut Isolate, duration: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        ConstructRustWrappingType_JSTemporalDuration_unique_ptr_Duration_ref(
            isolate,
            &mut rt::scoped(Duration::negated(CppGCManaged_Ptr::<Duration>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            )))
            .0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.abs
    pub unsafe fn Abs(isolate: *mut Isolate, duration: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        ConstructRustWrappingType_JSTemporalDuration_unique_ptr_Duration_ref(
            isolate,
            &mut rt::scoped(Duration::abs(CppGCManaged_Ptr::<Duration>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            )))
            .0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<Self>::new();
        if !ToTemporalDuration(isolate, other, JSTemporalDuration_Add_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut other_duration)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let mut result = rt::room!(result_c981);
        Duration::add(
            &raw mut result,
            CppGCManaged_Ptr::<Duration>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
            CppGCManaged_Ptr::<Duration>::op_deref(
                &mut rt::scoped(Self::wrapped_rust(
                    other_duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            ),
        );
        let _result = rt::guard(&raw mut result);
        ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut result)
    }
}

pub static JSTemporalDuration_Add_method_name: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.add"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<Self>::new();
        if !ToTemporalDuration(isolate, other, JSTemporalDuration_Subtract_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut other_duration)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let mut result = rt::room!(result_c981);
        Duration::subtract(
            &raw mut result,
            CppGCManaged_Ptr::<Duration>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
            CppGCManaged_Ptr::<Duration>::op_deref(
                &mut rt::scoped(Self::wrapped_rust(
                    other_duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            ),
        );
        let _result = rt::guard(&raw mut result);
        ConstructRustWrappingType_JSTemporalDuration(isolate, &raw mut result)
    }
}

pub static JSTemporalDuration_Subtract_method_name: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.subtract"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalDuration_ToString_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut options)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).

        let mut digits = temporal_rs_Precision::new();
        if !Maybe::<temporal_rs_Precision>::v8_To_T_const_78c1d(
            &GetTemporalFractionalSecondDigitsOption(
                isolate,
                options,
                JSTemporalDuration_ToString_method_name.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 6. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).

        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !Maybe::<temporal_rs_RoundingMode>::v8_To_T_const_78c1d(
            &GetRoundingModeOption(
                isolate,
                options,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
                JSTemporalDuration_ToString_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                options,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                default_value::kUnset,
                JSTemporalDuration_ToString_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 8. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kTime,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 8-17 performed by Rust
        let rust_options = temporal_rs_ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(rounding_mode),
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tojson
    pub unsafe fn ToJSON(isolate: *mut Isolate, duration: DirectHandle<Self>) -> MaybeDirectHandle<String_> {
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

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tolocalestring
    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // https://tc39.es/proposal-temporal/#sup-temporal.duration.prototype.tolocalestring
        JSDurationFormat::TemporalToLocaleString(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<Self>(duration),
            locales,
            options,
        )
    }
}

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal-createtemporaldate
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        iso_year_obj: DirectHandle<Object>,
        iso_month_obj: DirectHandle<Object>,
        iso_day_obj: DirectHandle<Object>,
        calendar_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.internal_op_deref_const_e170f()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.PlainDate".as_ptr(),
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
        // 2. Let y be ? ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, iso_year_obj), &raw mut y) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 3. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let d be ? ToIntegerWithTruncation(isoDay).
        let mut d: f64 = 0.0;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, iso_day_obj), &raw mut d) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        if !IsUndefined(calendar_like.internal_op_deref_const_1a7e3()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !IsString(calendar_like.internal_op_deref_const_1a7e3()) {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<25>(
                                Isolate::factory(isolate),
                                kCalendarMustBeString.p(),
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
            // 7. Set calendar to ?CanonicalizeCalendar(calendar).
            if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
                &CanonicalizeCalendar(
                    isolate,
                    internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                        calendar_like,
                        SourceLocation::CurrentIfDebug(),
                    ),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 8. If IsValidISODate(y, m, d) is false, throw a RangeError exception.
        if !IsValidIsoDate(y, m, d) {
            let isolate_4 = isolate;
            Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_4),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<18>(
                            Isolate::factory(isolate),
                            kInvalidIsoDate.p(),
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
        // Rest of the steps handled in Rust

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

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !ToTemporalDate(
            isolate,
            one_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainDate_Compare_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut one)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        let mut two = DirectHandle::<Self>::new();
        if !ToTemporalDate(
            isolate,
            two_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainDate_Compare_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut two)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Smi>::new_T_259::<Smi>(direct_handle_Smi(
            Smi::FromInt(PlainDate::compare(
                CppGCManaged_Ptr::<PlainDate>::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
                CppGCManaged_Ptr::<PlainDate>::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalPlainDate_Compare_method_name: rt::Const<[i8; 27]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.compare"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = DirectHandle::<Self>::new();
        if !ToTemporalDate(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainDate_Equals_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut other)
        {
            return MaybeDirectHandle::<Oddball>::new_NullMaybeType(kNullMaybe);
        }
        let equals = PlainDate::equals(
            CppGCManaged_Ptr::<PlainDate>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(
                    temporal_date.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            ),
            CppGCManaged_Ptr::<PlainDate>::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
        );
        MaybeDirectHandle::<Oddball>::new_T_263::<Boolean>(FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static JSTemporalPlainDate_Equals_method_name: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.equals"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainyearmonth
    pub unsafe fn ToPlainYearMonth(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
        GenericToTemporalMethod_b01c(
            isolate,
            temporal_date,
            rt::MemberFn::new(PlainDate::to_plain_year_month as unsafe fn(*mut result_6482, *const PlainDate)),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainmonthday
    pub unsafe fn ToPlainMonthDay(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
        GenericToTemporalMethod_b938(
            isolate,
            temporal_date,
            rt::MemberFn::new(PlainDate::to_plain_month_day as unsafe fn(*mut result_ed68, *const PlainDate)),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplaindatetime
    pub unsafe fn ToPlainDateTime(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        temporal_time_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
        // 3. Let time be ? ToTimeRecordOrMidnight(temporalTime).
        let mut maybe_time = CppGCManaged_Ptr::<PlainTime>::new();
        let _maybe_time = rt::guard(&raw mut maybe_time);
        let mut time_output = DirectHandle::<JSTemporalPlainTime>::new();
        if !Maybe::<CppGCManaged_Ptr<PlainTime>>::MoveTo_Ptr_ptr(
            &mut rt::scoped(ToTimeRecordOrMidnight(
                isolate,
                temporal_time_obj,
                &raw mut time_output,
                JSTemporalPlainDate_ToPlainDateTime_method_name.p() as *const i8,
            ))
            .0,
            &raw mut maybe_time,
        ) {
            return MaybeDirectHandle::<JSTemporalPlainDateTime>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust.
        {
            rt::temp!(t_2, CppGCManaged_Ptr<PlainDate>);
            rt::temp!(t_1, result_a930);
            PlainDate::to_plain_date_time(
                t_1.p(),
                CppGCManaged_Ptr::<PlainDate>::op_arrow({
                    *t_2.p() = Self::wrapped_rust(temporal_date.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    t_2.live()
                }),
                CppGCManaged_Ptr::<PlainTime>::raw(&raw mut maybe_time),
            );
            ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, t_1.live())
        }
    }
}

pub static JSTemporalPlainDate_ToPlainDateTime_method_name: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.toPlainDateTime"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        temporal_date_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.withcalendar
    pub unsafe fn WithCalendar(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        calendar_id: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = temporal_rs_AnyCalendarKind::new();
        if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
            &ToTemporalCalendarIdentifier(isolate, calendar_id),
            &raw mut calendar_kind,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(
            isolate,
            &mut rt::scoped(PlainDate::with_calendar(
                CppGCManaged_Ptr::<PlainDate>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(
                        temporal_date.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0,
                ),
                calendar_kind,
            ))
            .0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tozoneddatetime
    pub unsafe fn ToZonedDateTime(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        item_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
        // 1. Let temporalDate be the this value.
        // 2. Perform ? RequireInternalSlot(temporalDate,
        // [[InitializedTemporalDate]]).

        let mut time_zone = rt::room!(temporal_rs_TimeZone);
        let mut temporal_time_obj = DirectHandle::<Object>::new();
        // 3. If item is an Object, then
        if IsJSReceiver(item_obj.internal_op_deref_const_1a7e3()) {
            let item = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                item_obj,
                SourceLocation::CurrentIfDebug(),
            );
            // a. Let timeZoneLike be ? Get(item, "timeZone").
            let mut time_zone_like = DirectHandle::<Object>::new();
            if !JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                item,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_timeZone_string_6e79c(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            )
            .internal_To_T_const_85_50569(&raw mut time_zone_like)
            {
                return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
            }
            // b. If timeZoneLike is undefined, then
            if IsUndefined(time_zone_like.internal_op_deref_const_1a7e3()) {
                // i. Let timeZone be ? ToTemporalTimeZoneIdentifier(item).
                if !Maybe::<temporal_rs_TimeZone>::MoveTo_TimeZone_ptr(
                    &mut ToTemporalTimeZoneIdentifier(isolate, DirectHandle::<Object>::new_T_669::<JSReceiver>(item)),
                    &raw mut time_zone,
                ) {
                    return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
                }
                // ii. Let temporalTime be undefined.

                // c. Else,
            } else {
                // i. Let timeZone be ? ToTemporalTimeZoneIdentifier(timeZoneLike).
                if !Maybe::<temporal_rs_TimeZone>::MoveTo_TimeZone_ptr(
                    &mut ToTemporalTimeZoneIdentifier(isolate, time_zone_like),
                    &raw mut time_zone,
                ) {
                    return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
                }
                // ii. Let temporalTime be ? Get(item, "plainTime").
                if !JSReceiver::GetProperty_DirectHandle_Name(
                    isolate,
                    item,
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_plainTime_string_e74bb(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                )
                .internal_To_T_const_85_50569(&raw mut temporal_time_obj)
                {
                    return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
                }
            }
            // 4. Else,
        } else {
            // a. Let timeZone be ? ToTemporalTimeZoneIdentifier(item).
            if !Maybe::<temporal_rs_TimeZone>::MoveTo_TimeZone_ptr(
                &mut ToTemporalTimeZoneIdentifier(isolate, item_obj),
                &raw mut time_zone,
            ) {
                return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
            }
            // b. Let temporalTime be undefined.
        }
        let mut temporal_time = DirectHandle::<JSTemporalPlainTime>::new();
        let mut temporal_time_rust = CppGCManaged_Ptr::<PlainTime>::new();
        let _temporal_time_rust = rt::guard(&raw mut temporal_time_rust);
        // 5. If temporalTime is undefined, then
        if temporal_time_obj.is_null() || IsUndefined(temporal_time_obj.internal_op_deref_const_1a7e3()) {
            // a. Let epochNs be ? GetStartOfDay(timeZone, temporalDate.[[ISODate]]).
            // (handled in Rust by temporal_time_rust being a null pointer)

            // 6. Else,
        } else {
            // a. Set temporalTime to ? ToTemporalTime(temporalTime).
            if !ToTemporalTime(
                isolate,
                temporal_time_obj,
                MaybeDirectHandle::<Object>::new(),
                JSTemporalPlainDate_ToZonedDateTime_method_name.p() as *const i8,
            )
            .internal_To_T_const_289_0bbc7(&raw mut temporal_time)
            {
                return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
            }
            CppGCManaged_Ptr::<PlainTime>::op_assign(
                &raw mut temporal_time_rust,
                &mut rt::scoped(JSTemporalPlainTime::wrapped_rust(
                    temporal_time.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            );
            // (Rest of the steps handled in Rust)
        }
        {
            rt::temp!(t_2, CppGCManaged_Ptr<PlainDate>);
            rt::temp!(t_1, result_c9b7);
            PlainDate::to_zoned_date_time_with_provider(
                t_1.p(),
                CppGCManaged_Ptr::<PlainDate>::op_arrow({
                    *t_2.p() = Self::wrapped_rust(temporal_date.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    t_2.live()
                }),
                time_zone,
                CppGCManaged_Ptr::<PlainTime>::raw(&raw mut temporal_time_rust),
                TimeZoneProvider(),
            );
            ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
        }
    }
}

pub static JSTemporalPlainDate_ToZonedDateTime_method_name: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.toZonedDateTime"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
    pub unsafe fn NowISO(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut zdt = unique_ptr_ZonedDateTime::new_157();
        let _zdt = rt::guard(&raw mut zdt);
        if !Maybe::<unique_ptr_ZonedDateTime>::MoveTo_unique_ptr_ZonedDateTime_ptr(
            &mut rt::scoped(GenericTemporalNowISO(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        ConstructRustWrappingType_JSTemporalPlainDate_unique_ptr_PlainDate_ref(
            isolate,
            &mut rt::scoped(ZonedDateTime::to_plain_date(zdt.op_arrow())).0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        ToTemporalDate(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            JSTemporalPlainDate_From_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDate_From_method_name: rt::Const<[i8; 24]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.from"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalPlainDate_ToString_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut options)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = temporal_rs_DisplayCalendar::new();
        if !Maybe::<temporal_rs_DisplayCalendar>::v8_To_T_const_78c1d(
            &GetTemporalShowCalendarNameOption(
                isolate,
                options,
                JSTemporalPlainDate_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tojson
    pub unsafe fn ToJSON(isolate: *mut Isolate, temporal_date: DirectHandle<Self>) -> MaybeDirectHandle<String_> {
        GenericTemporalToString_8343(
            isolate,
            temporal_date,
            rt::MemberFn::new(PlainDate::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainDate, u32)),
            temporal_rs_DisplayCalendar::Auto,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tolocalestring
    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaindate.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<Self>(temporal_date),
            locales,
            options,
            js_date_time_format_required_option::kDate,
            js_date_time_format_defaults_option::kDate,
            c"Temporal.PlainDate.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    pub unsafe fn GetEpochMillisecondsForUtc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        ExtractRustResult_isize(
            isolate,
            &mut PlainDate::epoch_ms_for_utc(CppGCManaged_Ptr::<PlainDate>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal-createtemporaldatetime
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        iso_year_obj: DirectHandle<Object>,
        iso_month_obj: DirectHandle<Object>,
        iso_day_obj: DirectHandle<Object>,
        hour_obj: DirectHandle<Object>,
        minute_obj: DirectHandle<Object>,
        second_obj: DirectHandle<Object>,
        millisecond_obj: DirectHandle<Object>,
        microsecond_obj: DirectHandle<Object>,
        nanosecond_obj: DirectHandle<Object>,
        calendar_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.internal_op_deref_const_e170f()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.PlainDateTime".as_ptr(),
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
        // 2. Set isoYear to ?ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, iso_year_obj), &raw mut y) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 3. Set isoMonth to ?ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Set isoDay to ?ToIntegerWithTruncation(isoDay).
        let mut d: f64 = 0.0;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, iso_day_obj), &raw mut d) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 5. If hour is undefined, set hour to 0; else set hour to ?
        // ToIntegerWithTruncation(hour).
        let mut hour: f64 = 0.0;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncationOrZero(isolate, hour_obj), &raw mut hour) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 6. If minute is undefined, set minute to 0; else set minute to ?
        // ToIntegerWithTruncation(minute).
        let mut minute: f64 = 0.0;
        if !IsUndefined(minute_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncationOrZero(isolate, minute_obj), &raw mut minute)
            {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 7. If second is undefined, set second to 0; else set second to ?
        // ToIntegerWithTruncation(second).
        let mut second: f64 = 0.0;
        if !IsUndefined(second_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncationOrZero(isolate, second_obj), &raw mut second)
            {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 8. If millisecond is undefined, set millisecond to 0; else set millisecond
        // to ? ToIntegerWithTruncation(millisecond).
        let mut millisecond: f64 = 0.0;
        if !IsUndefined(millisecond_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(
                &ToIntegerWithTruncationOrZero(isolate, millisecond_obj),
                &raw mut millisecond,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 9. If microsecond is undefined, set microsecond to 0; else set microsecond
        // to ? ToIntegerWithTruncation(microsecond).

        let mut microsecond: f64 = 0.0;
        if !IsUndefined(microsecond_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(
                &ToIntegerWithTruncationOrZero(isolate, microsecond_obj),
                &raw mut microsecond,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 10. If nanosecond is undefined, set nanosecond to 0; else set nanosecond to
        // ? ToIntegerWithTruncation(nanosecond).
        let mut nanosecond: f64 = 0.0;
        if !IsUndefined(nanosecond_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(
                &ToIntegerWithTruncationOrZero(isolate, nanosecond_obj),
                &raw mut nanosecond,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 11. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        if !IsUndefined(calendar_like.internal_op_deref_const_1a7e3()) {
            // 12. If calendar is not a String, throw a TypeError exception.
            if !IsString(calendar_like.internal_op_deref_const_1a7e3()) {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<25>(
                                Isolate::factory(isolate),
                                kCalendarMustBeString.p(),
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
            // 13. Set calendar to ?CanonicalizeCalendar(calendar).
            if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
                &CanonicalizeCalendar(
                    isolate,
                    internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                        calendar_like,
                        SourceLocation::CurrentIfDebug(),
                    ),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 14. If IsValidISODate(isoYear, isoMonth, isoDay) is false, throw a
        // RangeError exception.
        if !IsValidIsoDate(y, m, d) {
            let isolate_4 = isolate;
            Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_4),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<18>(
                            Isolate::factory(isolate),
                            kInvalidIsoDate.p(),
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
        // 16. If IsValidTime(hour, minute, second, millisecond, microsecond,
        // nanosecond) is false, throw a RangeError exception.
        if !IsValidTime(hour, minute, second, millisecond, microsecond, nanosecond) {
            let isolate_5 = isolate;
            Isolate::Throw(
                isolate_5,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_5),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<13>(
                            Isolate::factory(isolate),
                            kInvalidTime.p(),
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
        // Rest of the steps handled in Rust.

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

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        ToTemporalDateTime(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            JSTemporalPlainDateTime_From_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDateTime_From_method_name: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.from"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !ToTemporalDateTime(
            isolate,
            one_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainDateTime_Compare_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut one)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        let mut two = DirectHandle::<Self>::new();
        if !ToTemporalDateTime(
            isolate,
            two_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainDateTime_Compare_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut two)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Smi>::new_T_259::<Smi>(direct_handle_Smi(
            Smi::FromInt(PlainDateTime::compare(
                CppGCManaged_Ptr::<PlainDateTime>::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
                CppGCManaged_Ptr::<PlainDateTime>::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalPlainDateTime_Compare_method_name: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.compare"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = DirectHandle::<Self>::new();
        if !ToTemporalDateTime(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainDateTime_Equals_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut other)
        {
            return MaybeDirectHandle::<Oddball>::new_NullMaybeType(kNullMaybe);
        }
        let equals = PlainDateTime::equals(
            CppGCManaged_Ptr::<PlainDateTime>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
            CppGCManaged_Ptr::<PlainDateTime>::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
        );
        MaybeDirectHandle::<Oddball>::new_T_263::<Boolean>(FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static JSTemporalPlainDateTime_Equals_method_name: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.equals"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        temporal_date_time_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        GenericWith_ede6(
            isolate,
            date_time,
            temporal_date_time_like_obj,
            options_obj,
            base_op_or_T_T_62dcf(kAllDateFlags, calendar_fields_flag::kTimeFields),
            JSTemporalPlainDateTime_With_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainDateTime_With_method_name: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.with"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withcalendar
    pub unsafe fn WithCalendar(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        calendar_id: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = temporal_rs_AnyCalendarKind::new();
        if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
            &ToTemporalCalendarIdentifier(isolate, calendar_id),
            &raw mut calendar_kind,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        ConstructRustWrappingType_JSTemporalPlainDateTime_unique_ptr_PlainDateTime_ref(
            isolate,
            &mut rt::scoped(PlainDateTime::with_calendar(
                CppGCManaged_Ptr::<PlainDateTime>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(
                        temporal_date.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0,
                ),
                calendar_kind,
            ))
            .0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withplaintime
    pub unsafe fn WithPlainTime(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        plain_time_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let time be ? ToTimeRecordOrMidnight(plainTimeLike).
        let mut maybe_time = CppGCManaged_Ptr::<PlainTime>::new();
        let _maybe_time = rt::guard(&raw mut maybe_time);
        let mut time_output = DirectHandle::<JSTemporalPlainTime>::new();
        if !Maybe::<CppGCManaged_Ptr<PlainTime>>::MoveTo_Ptr_ptr(
            &mut rt::scoped(ToTimeRecordOrMidnight(
                isolate,
                plain_time_like,
                &raw mut time_output,
                JSTemporalPlainDateTime_WithPlainTime_method_name.p() as *const i8,
            ))
            .0,
            &raw mut maybe_time,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust.
        {
            rt::temp!(t_2, CppGCManaged_Ptr<PlainDateTime>);
            rt::temp!(t_1, result_a930);
            PlainDateTime::with_time(
                t_1.p(),
                CppGCManaged_Ptr::<PlainDateTime>::op_arrow({
                    *t_2.p() = Self::wrapped_rust(date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    t_2.live()
                }),
                CppGCManaged_Ptr::<PlainTime>::raw(&raw mut maybe_time),
            );
            ConstructRustWrappingType_JSTemporalPlainDateTime(isolate, t_1.live())
        }
    }
}

pub static JSTemporalPlainDateTime_WithPlainTime_method_name: rt::Const<[i8; 47]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.withPlainTime"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tozoneddatetime
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tozoneddatetime
    pub unsafe fn ToZonedDateTime(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        temporal_time_zone_like: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(temporalTimeZoneLike).
        let mut time_zone = rt::room!(temporal_rs_TimeZone);
        if !Maybe::<temporal_rs_TimeZone>::MoveTo_TimeZone_ptr(
            &mut ToTemporalTimeZoneIdentifier(isolate, temporal_time_zone_like),
            &raw mut time_zone,
        ) {
            return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let resolvedOptions be ? GetOptionsObject(options).
        // 5. Let disambiguation be ?
        // GetTemporalDisambiguationOption(resolvedOptions).

        let mut disambiguation = temporal_rs_Disambiguation::new();
        if !Maybe::<temporal_rs_Disambiguation>::v8_To_T_const_78c1d(
            &GetTemporalDisambiguationOptionHandleUndefined(
                isolate,
                options_obj,
                JSTemporalPlainDateTime_ToZonedDateTime_method_name.p() as *const i8,
            ),
            &raw mut disambiguation,
        ) {
            return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust.

        {
            rt::temp!(t_2, CppGCManaged_Ptr<PlainDateTime>);
            rt::temp!(t_1, result_c9b7);
            PlainDateTime::to_zoned_date_time_with_provider(
                t_1.p(),
                CppGCManaged_Ptr::<PlainDateTime>::op_arrow({
                    *t_2.p() = Self::wrapped_rust(date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalPlainDateTime_ToString_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut options)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = temporal_rs_DisplayCalendar::new();
        if !Maybe::<temporal_rs_DisplayCalendar>::v8_To_T_const_78c1d(
            &GetTemporalShowCalendarNameOption(
                isolate,
                options,
                JSTemporalPlainDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 6. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).
        let mut digits = temporal_rs_Precision::new();
        if !Maybe::<temporal_rs_Precision>::v8_To_T_const_78c1d(
            &GetTemporalFractionalSecondDigitsOption(
                isolate,
                options,
                JSTemporalPlainDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !Maybe::<temporal_rs_RoundingMode>::v8_To_T_const_78c1d(
            &GetRoundingModeOption(
                isolate,
                options,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
                JSTemporalPlainDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).

        let mut smallest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                options,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                default_value::kUnset,
                JSTemporalPlainDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kTime,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        let rust_options = temporal_rs_ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(rounding_mode),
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tojson
    pub unsafe fn ToJSON(isolate: *mut Isolate, date_time: DirectHandle<Self>) -> MaybeDirectHandle<String_> {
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

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tolocalestring
    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaindatetime.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<Self>(date_time),
            locales,
            options,
            js_date_time_format_required_option::kAny,
            js_date_time_format_defaults_option::kAll,
            c"Temporal.PlainDateTime.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
    pub unsafe fn NowISO(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut zdt = unique_ptr_ZonedDateTime::new_157();
        let _zdt = rt::guard(&raw mut zdt);
        if !Maybe::<unique_ptr_ZonedDateTime>::MoveTo_unique_ptr_ZonedDateTime_ptr(
            &mut rt::scoped(GenericTemporalNowISO(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        ConstructRustWrappingType_JSTemporalPlainDateTime_unique_ptr_PlainDateTime_ref(
            isolate,
            &mut rt::scoped(ZonedDateTime::to_plain_datetime(zdt.op_arrow())).0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.round
    pub unsafe fn Round(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let dateTime be the this value.
        // 2. Perform ? RequireInternalSlot(dateTime,
        // [[InitializedTemporalDateTime]]).

        // (handled by type system)

        // 3. If roundTo is undefined, then
        if IsUndefined(round_to_obj.internal_op_deref_const_1a7e3()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<34>(
                            Isolate::factory(isolate),
                            kRoundToMissing.p(),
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
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if IsString(round_to_obj.internal_op_deref_const_1a7e3()) {
            // a. Let paramString be roundTo.
            let param_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                round_to_obj,
                SourceLocation::CurrentIfDebug(),
            );
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(
                Factory::NewJSObjectWithNullProto(factory),
            );
            // c. c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, round_to, DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(param_string), v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(round_to_obj.internal_op_deref_const_1a7e3()) {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<27>(
                                Isolate::factory(isolate),
                                kRoundToMustBeObject.p(),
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
            round_to = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                round_to_obj,
                SourceLocation::CurrentIfDebug(),
            );
        }
        // 6. NOTE: (...)

        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(
            &GetRoundingIncrementOption(isolate, round_to),
            &raw mut rounding_increment,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !Maybe::<temporal_rs_RoundingMode>::v8_To_T_const_78c1d(
            &GetRoundingModeOption(
                isolate,
                round_to,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::HalfExpand),
                JSTemporalPlainDateTime_Round_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                default_value::kRequired,
                JSTemporalPlainDateTime_Round_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time, « day »).
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kTime,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_Value_0_Value_ref_389_9cbf1(temporal_rs_Unit::Day),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust

        let options = temporal_rs_RoundingOptions {
            largest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
            smallest_unit,
            rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(rounding_mode),
            increment: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(rounding_increment),
        };
        let mut rounded = rt::room!(result_a930);
        PlainDateTime::round(
            &raw mut rounded,
            CppGCManaged_Ptr::<PlainDateTime>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaindate
    pub unsafe fn ToPlainDate(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        GenericToTemporalMethod_9b0b(
            isolate,
            date_time,
            rt::MemberFn::new(PlainDateTime::to_plain_date as unsafe fn(*const PlainDateTime) -> unique_ptr_PlainDate),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaintime
    pub unsafe fn ToPlainTime(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainTime> {
        GenericToTemporalMethod_1af7(
            isolate,
            date_time,
            rt::MemberFn::new(PlainDateTime::to_plain_time as unsafe fn(*const PlainDateTime) -> unique_ptr_PlainTime),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    pub unsafe fn GetEpochMillisecondsForUtc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        ExtractRustResult_isize(
            isolate,
            &mut PlainDateTime::epoch_ms_for_utc(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl JSTemporalPlainMonthDay {
    /// ##sec-temporal.plainmonthday
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        iso_month_obj: DirectHandle<Object>,
        iso_day_obj: DirectHandle<Object>,
        calendar_like: DirectHandle<Object>,
        reference_iso_year_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.internal_op_deref_const_e170f()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.PlainYearMonth".as_ptr(),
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
        // 2. If referenceISOYear is undefined, then
        // a. Set referenceISOYear to 1𝔽.
        let mut reference_iso_year: f64 = 1972.0;
        // 3. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let d be ? ToIntegerWithTruncation(isoYear).
        let mut d: f64 = 0.0;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, iso_day_obj), &raw mut d) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        if !IsUndefined(calendar_like.internal_op_deref_const_1a7e3()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !IsString(calendar_like.internal_op_deref_const_1a7e3()) {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<25>(
                                Isolate::factory(isolate),
                                kCalendarMustBeString.p(),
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
            // 7. Set calendar to ?CanonicalizeCalendar(calendar).
            if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
                &CanonicalizeCalendar(
                    isolate,
                    internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                        calendar_like,
                        SourceLocation::CurrentIfDebug(),
                    ),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        if !IsUndefined(reference_iso_year_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(
                &ToIntegerWithTruncation(isolate, reference_iso_year_obj),
                &raw mut reference_iso_year,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 9. If IsValidISODate(ref, m, d) is false, throw a RangeError exception.
        if !IsValidIsoDate(reference_iso_year, m, d) {
            let isolate_4 = isolate;
            Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_4),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<18>(
                            Isolate::factory(isolate),
                            kInvalidIsoDate.p(),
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
        // Rest of the steps handled in Rust.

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
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(rt::f64_to_i32(reference_iso_year)),
        );
        let _rust_object = rt::guard(&raw mut rust_object);
        local_ConstructRustWrappingType_JSTemporalPlainMonthDay_Isolate_ptr_DirectHandle_JSFunction_DirectHandl_553f9(
            isolate,
            target,
            new_target,
            &raw mut rust_object,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        ToTemporalMonthDay(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            JSTemporalPlainMonthDay_From_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainMonthDay_From_method_name: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.PlainMonthDay.from"));

impl JSTemporalPlainMonthDay {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.equals
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        month_day: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = DirectHandle::<Self>::new();
        if !ToTemporalMonthDay(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainMonthDay_Equals_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut other)
        {
            return MaybeDirectHandle::<Oddball>::new_NullMaybeType(kNullMaybe);
        }
        let equals = PlainMonthDay::equals(
            CppGCManaged_Ptr::<PlainMonthDay>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(month_day.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
            CppGCManaged_Ptr::<PlainMonthDay>::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
        );
        MaybeDirectHandle::<Oddball>::new_T_263::<Boolean>(FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static JSTemporalPlainMonthDay_Equals_method_name: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainMonthDay.prototype.equals"));

impl JSTemporalPlainMonthDay {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        temporal_month_day: DirectHandle<Self>,
        temporal_month_day_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 6. Let partialMonthDay be ? PrepareCalendarFields(calendar,
        // temporalMonthDayLike, « year, month, month-code, day », « », partial).
        GenericWith_99f6(
            isolate,
            temporal_month_day,
            temporal_month_day_like_obj,
            options_obj,
            base_op_or_T_T_62dcf(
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.toplaindate
    pub unsafe fn ToPlainDate(
        isolate: *mut Isolate,
        month_day: DirectHandle<Self>,
        item_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        // 1. Let monthDay be the this value.
        // 2. Perform ? RequireInternalSlot(monthDay,
        // [[InitializedTemporalMonthDay]]).

        // (handled by type system)

        // 3. If item is not an Object, then
        if !IsJSReceiver(item_obj.internal_op_deref_const_1a7e3()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<33>(
                            Isolate::factory(isolate),
                            kYearMustBeObject.p(),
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
            return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
        }
        let item =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(item_obj, SourceLocation::CurrentIfDebug());
        // 4. Let calendar be monthDay.[[Calendar]].
        let calendar = Calendar::kind(PlainMonthDay::calendar(CppGCManaged_Ptr::<PlainMonthDay>::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(month_day.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
        )));
        // 5. Let fields be ISODateToFields(calendar, monthDay.[[ISODate]],
        // month-day).

        // (handled in Rust)

        // 6. Let inputFields be ? PrepareCalendarFields(calendar, item, « year », «
        // », « »).

        rt::local!(fields, CombinedRecord);
        CombinedRecord::ctor(fields);
        let _fields = rt::guard(fields);
        if {
            rt::temp!(t_1, Maybe<CombinedRecord>);
            PrepareCalendarFields(
                t_1.p(),
                isolate,
                calendar,
                item,
                Flags::<u8, u8>::base_new_T_a7beb(calendar_fields_flag::kYearFields),
                required_fields::kNone,
            );
            !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
        } {
            return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
        }
        let mut partial_date = *kNullPartialDate.p();
        if !Maybe::<temporal_rs_PartialDate>::To_PartialDate_ptr(
            &CombinedRecord::Regulate_PartialDate(
                fields,
                isolate,
                temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Constrain),
            ),
            &raw mut partial_date,
        ) {
            return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
        }
        {
            rt::temp!(t_3, CppGCManaged_Ptr<PlainMonthDay>);
            rt::temp!(t_2, result_ad16);
            PlainMonthDay::to_plain_date(
                t_2.p(),
                CppGCManaged_Ptr::<PlainMonthDay>::op_arrow({
                    *t_3.p() = Self::wrapped_rust(month_day.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    t_3.live()
                }),
                __Cr_optional_15d95::<temporal_rs_PartialDate>::__Cr_new_T_389_566ab(&raw mut partial_date),
            );
            ConstructRustWrappingType_JSTemporalPlainDate(isolate, t_2.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        month_day: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalPlainMonthDay_ToString_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut options)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = temporal_rs_DisplayCalendar::new();
        if !Maybe::<temporal_rs_DisplayCalendar>::v8_To_T_const_78c1d(
            &GetTemporalShowCalendarNameOption(
                isolate,
                options,
                JSTemporalPlainMonthDay_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tojson
    pub unsafe fn ToJSON(isolate: *mut Isolate, month_day: DirectHandle<Self>) -> MaybeDirectHandle<String_> {
        GenericTemporalToString_6644(
            isolate,
            month_day,
            rt::MemberFn::new(
                PlainMonthDay::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainMonthDay, u32),
            ),
            temporal_rs_DisplayCalendar::Auto,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tolocalestring
    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        month_day: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plainmonthday.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<Self>(month_day),
            locales,
            options,
            js_date_time_format_required_option::kDate,
            js_date_time_format_defaults_option::kDate,
            c"Temporal.PlainMonthDay.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporalmonthday
    pub unsafe fn GetEpochMillisecondsForUtc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        ExtractRustResult_isize(
            isolate,
            &mut PlainMonthDay::epoch_ms_for_utc(CppGCManaged_Ptr::<PlainMonthDay>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl JSTemporalPlainYearMonth {
    /// ##sec-temporal.plainyearmonth
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        iso_year_obj: DirectHandle<Object>,
        iso_month_obj: DirectHandle<Object>,
        calendar_like: DirectHandle<Object>,
        reference_iso_day_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.internal_op_deref_const_e170f()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.PlainYearMonth".as_ptr(),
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
        // 2. If referenceISODay is undefined, then
        // a. Set referenceISODay to 1𝔽.
        let mut reference_iso_day: f64 = 1.0;
        // 3. Let y be ? ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, iso_year_obj), &raw mut y) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        if !IsUndefined(calendar_like.internal_op_deref_const_1a7e3()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !IsString(calendar_like.internal_op_deref_const_1a7e3()) {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<25>(
                                Isolate::factory(isolate),
                                kCalendarMustBeString.p(),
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
            // 7. Set calendar to ?CanonicalizeCalendar(calendar).
            if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
                &CanonicalizeCalendar(
                    isolate,
                    internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                        calendar_like,
                        SourceLocation::CurrentIfDebug(),
                    ),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        if !IsUndefined(reference_iso_day_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(
                &ToIntegerWithTruncation(isolate, reference_iso_day_obj),
                &raw mut reference_iso_day,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 9. If IsValidISODate(y, m, ref) is false, throw a RangeError exception.
        if !IsValidIsoDate(y, m, reference_iso_day) {
            let isolate_4 = isolate;
            Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_4),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<18>(
                            Isolate::factory(isolate),
                            kInvalidIsoDate.p(),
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
        // Rest of the steps handled in Rust.

        // These static_casts are fine to perform since IsValid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        let mut rust_object = rt::room!(result_6482);
        PlainYearMonth::try_new_with_overflow(
            &raw mut rust_object,
            rt::f64_to_i32(y),
            rt::f64_to_u8(m),
            __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(rt::f64_to_u8(reference_iso_day)),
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

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        ToTemporalYearMonth(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            JSTemporalPlainYearMonth_From_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalPlainYearMonth_From_method_name: rt::Const<[i8; 29]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.from"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !ToTemporalYearMonth(
            isolate,
            one_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainYearMonth_Compare_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut one)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        let mut two = DirectHandle::<Self>::new();
        if !ToTemporalYearMonth(
            isolate,
            two_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainYearMonth_Compare_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut two)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Smi>::new_T_259::<Smi>(direct_handle_Smi(
            Smi::FromInt(PlainYearMonth::compare(
                CppGCManaged_Ptr::<PlainYearMonth>::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
                CppGCManaged_Ptr::<PlainYearMonth>::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalPlainYearMonth_Compare_method_name: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.compare"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = DirectHandle::<Self>::new();
        if !ToTemporalYearMonth(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainYearMonth_Equals_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut other)
        {
            return MaybeDirectHandle::<Oddball>::new_NullMaybeType(kNullMaybe);
        }
        let equals = PlainYearMonth::equals(
            CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(year_month.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
            CppGCManaged_Ptr::<PlainYearMonth>::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
        );
        MaybeDirectHandle::<Oddball>::new_T_263::<Boolean>(FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static JSTemporalPlainYearMonth_Equals_method_name: rt::Const<[i8; 41]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.equals"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindyearmonth.prototype.since
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        temporal_year_month: DirectHandle<Self>,
        temporal_year_month_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.toplaindate
    pub unsafe fn ToPlainDate(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        item_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        // 1. Let yearMonth be the this value.
        // 2. Perform ? RequireInternalSlot(yearMonth,
        // [[InitializedTemporalYearMonth]]).

        // (handled by type system)

        // 3. If item is not an Object, then
        if !IsJSReceiver(item_obj.internal_op_deref_const_1a7e3()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<33>(
                            Isolate::factory(isolate),
                            kYearMustBeObject.p(),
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
            return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
        }
        let item =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(item_obj, SourceLocation::CurrentIfDebug());
        // 4. Let calendar be yearMonth.[[Calendar]].
        let calendar = Calendar::kind(PlainYearMonth::calendar(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(year_month.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
        )));
        // 5. Let fields be ISODateToFields(calendar, yearMonth.[[ISODate]],
        // year-month).

        // (handled in Rust)

        // 6. Let inputFields be ? PrepareCalendarFields(calendar, item, « day », « »,
        // « »).

        rt::local!(fields, CombinedRecord);
        CombinedRecord::ctor(fields);
        let _fields = rt::guard(fields);
        if {
            rt::temp!(t_1, Maybe<CombinedRecord>);
            PrepareCalendarFields(
                t_1.p(),
                isolate,
                calendar,
                item,
                Flags::<u8, u8>::base_new_T_a7beb(calendar_fields_flag::kDay),
                required_fields::kNone,
            );
            !Maybe::<CombinedRecord>::MoveTo_CombinedRecord_ptr(t_1.live(), fields)
        } {
            return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
        }
        let mut partial_date = *kNullPartialDate.p();
        if !Maybe::<temporal_rs_PartialDate>::To_PartialDate_ptr(
            &CombinedRecord::Regulate_PartialDate(
                fields,
                isolate,
                temporal_rs_ArithmeticOverflow::new_Value(temporal_rs_ArithmeticOverflow::Constrain),
            ),
            &raw mut partial_date,
        ) {
            return MaybeDirectHandle::<JSTemporalPlainDate>::new_NullMaybeType(kNullMaybe);
        }
        {
            rt::temp!(t_3, CppGCManaged_Ptr<PlainYearMonth>);
            rt::temp!(t_2, result_ad16);
            PlainYearMonth::to_plain_date(
                t_2.p(),
                CppGCManaged_Ptr::<PlainYearMonth>::op_arrow({
                    *t_3.p() = Self::wrapped_rust(year_month.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    t_3.live()
                }),
                __Cr_optional_15d95::<temporal_rs_PartialDate>::__Cr_new_T_389_566ab(&raw mut partial_date),
            );
            ConstructRustWrappingType_JSTemporalPlainDate(isolate, t_2.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalPlainYearMonth_ToString_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut options)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = temporal_rs_DisplayCalendar::new();
        if !Maybe::<temporal_rs_DisplayCalendar>::v8_To_T_const_78c1d(
            &GetTemporalShowCalendarNameOption(
                isolate,
                options,
                JSTemporalPlainYearMonth_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tolocalestring
    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plainyearmonth.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<Self>(year_month),
            locales,
            options,
            js_date_time_format_required_option::kDate,
            js_date_time_format_defaults_option::kDate,
            c"Temporal.PlainYearMonth.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporalyearmonth
    pub unsafe fn GetEpochMillisecondsForUtc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        ExtractRustResult_isize(
            isolate,
            &mut PlainYearMonth::epoch_ms_for_utc(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tojson
    pub unsafe fn ToJSON(isolate: *mut Isolate, year_month: DirectHandle<Self>) -> MaybeDirectHandle<String_> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal-plaintime-constructor
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        hour_obj: DirectHandle<Object>,
        minute_obj: DirectHandle<Object>,
        second_obj: DirectHandle<Object>,
        millisecond_obj: DirectHandle<Object>,
        microsecond_obj: DirectHandle<Object>,
        nanosecond_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.internal_op_deref_const_e170f()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.PlainTime".as_ptr(),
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
        // 2. If hour is undefined, set hour to 0; else set hour to ?
        // ToIntegerWithTruncation(hour).
        let mut hour: f64 = 0.0;
        if !IsUndefined(hour_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncationOrZero(isolate, hour_obj), &raw mut hour) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 3. If minute is undefined, set minute to 0; else set minute to ?
        // ToIntegerWithTruncation(minute).
        let mut minute: f64 = 0.0;
        if !IsUndefined(minute_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncationOrZero(isolate, minute_obj), &raw mut minute)
            {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 4. If second is undefined, set second to 0; else set second to ?
        // ToIntegerWithTruncation(second).
        let mut second: f64 = 0.0;
        if !IsUndefined(second_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithTruncationOrZero(isolate, second_obj), &raw mut second)
            {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 5. If millisecond is undefined, set millisecond to 0; else set millisecond
        // to ? ToIntegerWithTruncation(millisecond).
        let mut millisecond: f64 = 0.0;
        if !IsUndefined(millisecond_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(
                &ToIntegerWithTruncationOrZero(isolate, millisecond_obj),
                &raw mut millisecond,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 6. If microsecond is undefined, set microsecond to 0; else set microsecond
        // to ? ToIntegerWithTruncation(microsecond).

        let mut microsecond: f64 = 0.0;
        if !IsUndefined(microsecond_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(
                &ToIntegerWithTruncationOrZero(isolate, microsecond_obj),
                &raw mut microsecond,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 7. If nanosecond is undefined, set nanosecond to 0; else set nanosecond to
        // ? ToIntegerWithTruncation(nanosecond).

        let mut nanosecond: f64 = 0.0;
        if !IsUndefined(nanosecond_obj.internal_op_deref_const_1a7e3()) {
            if !Maybe::<f64>::v8_To_T_const_78c1d(
                &ToIntegerWithTruncationOrZero(isolate, nanosecond_obj),
                &raw mut nanosecond,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 8. If IsValidTime(hour, minute, second, millisecond, microsecond,
        // nanosecond) is false, throw a RangeError exception.
        if !IsValidTime(hour, minute, second, millisecond, microsecond, nanosecond) {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<13>(
                            Isolate::factory(isolate),
                            kInvalidTime.p(),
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
        // Rest of the steps handled in Rust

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

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !ToTemporalTime(
            isolate,
            one_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainTime_Compare_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut one)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        let mut two = DirectHandle::<Self>::new();
        if !ToTemporalTime(
            isolate,
            two_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainTime_Compare_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut two)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Smi>::new_T_259::<Smi>(direct_handle_Smi(
            Smi::FromInt(PlainTime::compare(
                CppGCManaged_Ptr::<PlainTime>::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
                CppGCManaged_Ptr::<PlainTime>::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalPlainTime_Compare_method_name: rt::Const<[i8; 27]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.compare"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        // 3. Set other to ? ToTemporalTime(other).
        let mut other = DirectHandle::<Self>::new();
        if !ToTemporalTime(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalPlainTime_Equals_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut other)
        {
            return MaybeDirectHandle::<Oddball>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        let equals = PlainTime::equals(
            CppGCManaged_Ptr::<PlainTime>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(
                    temporal_time.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            ),
            CppGCManaged_Ptr::<PlainTime>::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
        );
        MaybeDirectHandle::<Oddball>::new_T_263::<Boolean>(FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static JSTemporalPlainTime_Equals_method_name: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.equals"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.round
    pub unsafe fn Round(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let temporalTime be the this value.
        // 2. Perform ? RequireInternalSlot(dateTime, [[InitializedTemporalTime]]).

        // (handled by type system)

        // 3. If roundTo is undefined, then
        if IsUndefined(round_to_obj.internal_op_deref_const_1a7e3()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<34>(
                            Isolate::factory(isolate),
                            kRoundToMissing.p(),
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
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if IsString(round_to_obj.internal_op_deref_const_1a7e3()) {
            // a. Let paramString be roundTo.
            let param_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                round_to_obj,
                SourceLocation::CurrentIfDebug(),
            );
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(
                Factory::NewJSObjectWithNullProto(factory),
            );
            // TODO(manishearth) Ideally we don't have to perform this allocation
            // c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, round_to, DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(param_string), v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(round_to_obj.internal_op_deref_const_1a7e3()) {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<27>(
                                Isolate::factory(isolate),
                                kRoundToMustBeObject.p(),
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
            round_to = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                round_to_obj,
                SourceLocation::CurrentIfDebug(),
            );
        }
        // 6. NOTE: (...)

        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(
            &GetRoundingIncrementOption(isolate, round_to),
            &raw mut rounding_increment,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !Maybe::<temporal_rs_RoundingMode>::v8_To_T_const_78c1d(
            &GetRoundingModeOption(
                isolate,
                round_to,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::HalfExpand),
                JSTemporalPlainTime_Round_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(factory as *mut FactoryBase<Factory>),
                ),
                default_value::kRequired,
                JSTemporalPlainTime_Round_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kTime,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        let options = temporal_rs_RoundingOptions {
            largest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
            smallest_unit,
            rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(rounding_mode),
            increment: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(rounding_increment),
        };
        let mut rounded = rt::room!(result_a136);
        PlainTime::round(
            &raw mut rounded,
            CppGCManaged_Ptr::<PlainTime>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(
                    temporal_time.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        temporal_time_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. If ? IsPartialTemporalObject(temporalTimeLike) is false, throw a
        // TypeError exception.
        let mut is_partial = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &IsPartialTemporalObject(isolate, temporal_time_like_obj),
            &raw mut is_partial,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        if !is_partial {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<55>(
                            Isolate::factory(isolate),
                            kWithNoPartial.p(),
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
        // 4. Let partialTime be ? ToTemporalTimeRecord(temporalTimeLike, partial).
        let mut partial_time = TimeRecord::new();
        if !Maybe::<TimeRecord>::v8_To_T_const_14235(
            &ToTemporalTimeRecord(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                    temporal_time_like_obj,
                    SourceLocation::CurrentIfDebug(),
                ),
                JSTemporalPlainTime_With_method_name.p() as *const i8,
                kPartial,
            ),
            &raw mut partial_time,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Intervening steps handled by Rust, but are not externally observable

        // 17. Let resolvedOptions be ? GetOptionsObject(options).
        // 18. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).

        let mut overflow = temporal_rs_ArithmeticOverflow::new();
        if !Maybe::<temporal_rs_ArithmeticOverflow>::v8_To_T_const_78c1d(
            &ToTemporalOverflowHandleUndefined(
                isolate,
                MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
                JSTemporalPlainTime_With_method_name.p() as *const i8,
            ),
            &raw mut overflow,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 19. Let result be ? RegulateTime(hour, minute, second, millisecond,
        // microsecond, nanosecond, overflow).
        // *technically* this wants to use a full TimeRecord object with
        // all None fields filled from the PlainTime. However, we don't
        // actually need to do this: RegulateTime will ignore the None
        // fields and the Rust code below will handle the rest.
        let mut result = temporal_rs_PartialTime::new();
        if !Maybe::<temporal_rs_PartialTime>::v8_To_T_const_14235(
            &TimeRecord::Regulate(&raw mut partial_time, isolate, overflow),
            &raw mut result,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 20. Return ! CreateTemporalTime(result).
        {
            rt::temp!(t_2, CppGCManaged_Ptr<PlainTime>);
            rt::temp!(t_1, result_a136);
            PlainTime::with(
                t_1.p(),
                CppGCManaged_Ptr::<PlainTime>::op_arrow({
                    *t_2.p() = Self::wrapped_rust(temporal_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    t_2.live()
                }),
                result,
                __Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_new_T_389_124fd(overflow),
            );
            ConstructRustWrappingType_JSTemporalPlainTime(isolate, t_1.live())
        }
    }
}

pub static JSTemporalPlainTime_With_method_name: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.with"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
    pub unsafe fn NowISO(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut zdt = unique_ptr_ZonedDateTime::new_157();
        let _zdt = rt::guard(&raw mut zdt);
        if !Maybe::<unique_ptr_ZonedDateTime>::MoveTo_unique_ptr_ZonedDateTime_ptr(
            &mut rt::scoped(GenericTemporalNowISO(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        ConstructRustWrappingType_JSTemporalPlainTime_unique_ptr_PlainTime_ref(
            isolate,
            &mut rt::scoped(ZonedDateTime::to_plain_time(zdt.op_arrow())).0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut item = DirectHandle::<Self>::new();
        if !ToTemporalTime(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            JSTemporalPlainTime_From_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut item)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Self>::new_T_259::<Self>(item)
    }
}

pub static JSTemporalPlainTime_From_method_name: rt::Const<[i8; 24]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.from"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
        if !ToTemporalDuration(isolate, temporal_duration_like, JSTemporalPlainTime_Add_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut other_duration)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let mut added = rt::room!(result_a136);
        PlainTime::add(
            &raw mut added,
            CppGCManaged_Ptr::<PlainTime>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(
                    temporal_time.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            ),
            CppGCManaged_Ptr::<Duration>::op_deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(
                    other_duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            ),
        );
        let _added = rt::guard(&raw mut added);
        ConstructRustWrappingType_JSTemporalPlainTime(isolate, &raw mut added)
    }
}

pub static JSTemporalPlainTime_Add_method_name: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.add"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
        if !ToTemporalDuration(
            isolate,
            temporal_duration_like,
            JSTemporalPlainTime_Subtract_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut other_duration)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let mut subtracted = rt::room!(result_a136);
        PlainTime::subtract(
            &raw mut subtracted,
            CppGCManaged_Ptr::<PlainTime>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(
                    temporal_time.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            ),
            CppGCManaged_Ptr::<Duration>::op_deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(
                    other_duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            ),
        );
        let _subtracted = rt::guard(&raw mut subtracted);
        ConstructRustWrappingType_JSTemporalPlainTime(isolate, &raw mut subtracted)
    }
}

pub static JSTemporalPlainTime_Subtract_method_name: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.subtract"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalPlainTime_ToString_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut options)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).

        let mut digits = temporal_rs_Precision::new();
        if !Maybe::<temporal_rs_Precision>::v8_To_T_const_78c1d(
            &GetTemporalFractionalSecondDigitsOption(
                isolate,
                options,
                JSTemporalPlainTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 6. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).

        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !Maybe::<temporal_rs_RoundingMode>::v8_To_T_const_78c1d(
            &GetRoundingModeOption(
                isolate,
                options,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
                JSTemporalPlainTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                options,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                default_value::kUnset,
                JSTemporalPlainTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kTime,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 8-10 performed by Rust
        let rust_options = temporal_rs_ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(rounding_mode),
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tojson
    pub unsafe fn ToJSON(isolate: *mut Isolate, temporal_time: DirectHandle<Self>) -> MaybeDirectHandle<String_> {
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

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tolocalestring
    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaintime.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<Self>(temporal_time),
            locales,
            options,
            js_date_time_format_required_option::kTime,
            js_date_time_format_defaults_option::kTime,
            c"Temporal.PlainTime.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaltime
    pub unsafe fn GetEpochMillisecondsForUtc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        ExtractRustResult_isize(
            isolate,
            &mut PlainTime::epoch_ms_for_utc(CppGCManaged_Ptr::<PlainTime>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        epoch_nanoseconds_obj: DirectHandle<Object>,
        time_zone_like: DirectHandle<Object>,
        calendar_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, throw a TypeError exception.
        if IsUndefined_Tagged_HeapObject(new_target.internal_op_deref_const_e170f()) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.ZonedDateTime".as_ptr(),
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
        // 2. Set epochNanoseconds to ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = DirectHandle::<BigInt>::new();
        if !BigInt::FromObject_DirectHandle(isolate, epoch_nanoseconds_obj)
            .internal_To_T_const_289_0bbc7(&raw mut epoch_nanoseconds)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 3. If IsValidEpochNanoseconds(epochNanoseconds) is false, throw a
        // RangeError exception.
        let mut ns = rt::room!(temporal_rs_I128Nanoseconds);
        if !Maybe::<temporal_rs_I128Nanoseconds>::v8_To_T_const_14235(
            &GetI128FromBigInt(isolate, epoch_nanoseconds),
            &raw mut ns,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 4. If timeZone is not a String, throw a TypeError exception.
        if !IsString(time_zone_like.internal_op_deref_const_1a7e3()) {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_3),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<25>(
                            Isolate::factory(isolate),
                            c"Time zone must be string".as_ptr() as *const [i8; 25],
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
        let tz_str = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
            time_zone_like,
            SourceLocation::CurrentIfDebug(),
        );
        rt::local!(tz_stdstr, string);
        String_::ToStdString(tz_stdstr, tz_str.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _tz_stdstr = rt::guard(tz_stdstr);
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
        if !Maybe::<temporal_rs_TimeZone>::MoveTo_TimeZone_ptr(
            &mut ExtractRustResult_TimeZone(
                isolate,
                &mut temporal_rs_TimeZone::try_from_identifier_str_with_provider(
                    string::to_string_view(tz_stdstr),
                    TimeZoneProvider(),
                ),
            ),
            &raw mut time_zone,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 8. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = temporal_rs_AnyCalendarKind::new_Value(temporal_rs_AnyCalendarKind::Iso);
        // We pre-parsed "iso8601" so we can do steps 9 and 10 in a branch
        if !IsUndefined(calendar_like.internal_op_deref_const_1a7e3()) {
            // 9. If calendar is not a String, throw a TypeError exception.
            if !IsString(calendar_like.internal_op_deref_const_1a7e3()) {
                let isolate_4 = isolate;
                Isolate::Throw(
                    isolate_4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_4),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<25>(
                                Isolate::factory(isolate),
                                kCalendarMustBeString.p(),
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
            // 10. Set calendar to ? CanonicalizeCalendar(calendar).
            if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
                &CanonicalizeCalendar(
                    isolate,
                    internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                        calendar_like,
                        SourceLocation::CurrentIfDebug(),
                    ),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle::<Self>::new_NullMaybeHandleType(kNullMaybeHandle);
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

    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hoursinday
    pub unsafe fn HoursInDay(isolate: *mut Isolate, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandle_Number {
        let mut hours = 0.0f64;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &ExtractRustResult_f64(
                isolate,
                &mut ZonedDateTime::hours_in_day_with_provider(
                    CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(
                        &mut rt::scoped(Self::wrapped_rust(
                            zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ))
                        .0,
                    ),
                    TimeZoneProvider(),
                ),
            ),
            &raw mut hours,
        ) {
            return MaybeDirectHandle_Number::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Number::new_T_263::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, hours),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.from
    pub unsafe fn From(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        ToTemporalZonedDateTime(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::new_T_259::<Object>(options_obj),
            JSTemporalZonedDateTime_From_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalZonedDateTime_From_method_name: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.from"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !ToTemporalZonedDateTime(
            isolate,
            one_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalZonedDateTime_Compare_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut one)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        let mut two = DirectHandle::<Self>::new();
        if !ToTemporalZonedDateTime(
            isolate,
            two_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalZonedDateTime_Compare_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut two)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Smi>::new_T_259::<Smi>(direct_handle_Smi(
            Smi::FromInt(ZonedDateTime::compare_instant(
                CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
                CppGCManaged_Ptr::<ZonedDateTime>::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalZonedDateTime_Compare_method_name: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.compare"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        // 3. Set other to ? ToTemporalZonedDateTime(other).
        let mut other = DirectHandle::<Self>::new();
        if !ToTemporalZonedDateTime(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            JSTemporalZonedDateTime_Equals_method_name.p() as *const i8,
        )
        .internal_To_T_const_289_0bbc7(&raw mut other)
        {
            return MaybeDirectHandle::<Oddball>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust.
        let mut result = ZonedDateTime::equals_with_provider(
            CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(
                    zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            ),
            CppGCManaged_Ptr::<ZonedDateTime>::op_deref(
                &mut rt::scoped(Self::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
            TimeZoneProvider(),
        );
        let mut equals = false;
        if !Maybe::<bool>::v8_To_T_const_78c1d(&ExtractRustResult_bool(isolate, &raw mut result), &raw mut equals) {
            return MaybeDirectHandle::<Oddball>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Oddball>::new_T_263::<Boolean>(FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static JSTemporalZonedDateTime_Equals_method_name: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.equals"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
    pub unsafe fn With(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        temporal_zoned_date_time_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        GenericWith_e48c(
            isolate,
            zoned_date_time,
            temporal_zoned_date_time_like_obj,
            options_obj,
            base_op_or_T_T_62dcf(
                base_op_or_T_T_62dcf(kAllDateFlags, calendar_fields_flag::kTimeFields),
                calendar_fields_flag::kOffset,
            ),
            JSTemporalZonedDateTime_With_method_name.p() as *const i8,
        )
    }
}

pub static JSTemporalZonedDateTime_With_method_name: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.with"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withcalendar
    pub unsafe fn WithCalendar(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        calendar_id: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = temporal_rs_AnyCalendarKind::new();
        if !Maybe::<temporal_rs_AnyCalendarKind>::v8_To_T_const_78c1d(
            &ToTemporalCalendarIdentifier(isolate, calendar_id),
            &raw mut calendar_kind,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        ConstructRustWrappingType_JSTemporalZonedDateTime_unique_ptr_ZonedDateTime_ref(
            isolate,
            &mut rt::scoped(ZonedDateTime::with_calendar(
                CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(
                        temporal_date.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0,
                ),
                calendar_kind,
            ))
            .0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withplaintime
    pub unsafe fn WithPlainTime(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        plain_time_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let zonedDateTime be the this value.
        //
        // 2. Perform ? RequireInternalSlot(zonedDateTime,
        // [[InitializedTemporalZonedDateTime]]).
        //
        // 3. Let timeZone be zonedDateTime.[[TimeZone]].
        //
        // 4. Let calendar be zonedDateTime.[[Calendar]].

        // (handled by type system)

        // 5. Let isoDateTime be GetISODateTimeFor(timeZone,
        // zonedDateTime.[[EpochNanoseconds]]).

        // (handled later in Rust, idempotent)

        let mut plain_time_obj = DirectHandle::<JSTemporalPlainTime>::new();
        let mut plain_time = CppGCManaged_Ptr::<PlainTime>::new();
        let _plain_time = rt::guard(&raw mut plain_time);
        // 6. If plainTimeLike is undefined, then
        if IsUndefined(plain_time_like.internal_op_deref_const_1a7e3()) {
            // a. Let epochNs be ? GetStartOfDay(timeZone, isoDateTime.[[ISODate]]).

            // (handled later in Rust, there are no steps between this and the Rust
            // call. Rust handles this by detecting a null time argument)

            // 7. Else,
        } else {
            // a. Let plainTime be ? ToTemporalTime(plainTimeLike).

            if !ToTemporalTime(
                isolate,
                plain_time_like,
                MaybeDirectHandle::<Object>::new(),
                JSTemporalZonedDateTime_WithPlainTime_method_name.p() as *const i8,
            )
            .internal_To_T_const_289_0bbc7(&raw mut plain_time_obj)
            {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
            CppGCManaged_Ptr::<PlainTime>::op_assign(
                &raw mut plain_time,
                &mut rt::scoped(JSTemporalPlainTime::wrapped_rust(
                    plain_time_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            );
            // b. Let resultISODateTime be
            // CombineISODateAndTimeRecord(isoDateTime.[[ISODate]], plainTime.[[Time]]).
            // c. Let epochNs be ? GetEpochNanosecondsFor(timeZone, resultISODateTime,
            // compatible).

            // (handled later in Rust, there are no steps between this and the Rust
            // call)
        }
        // Rest of the steps handled in Rust.

        {
            rt::temp!(t_2, CppGCManaged_Ptr<ZonedDateTime>);
            rt::temp!(t_1, result_c9b7);
            ZonedDateTime::with_plain_time_and_provider(
                t_1.p(),
                CppGCManaged_Ptr::<ZonedDateTime>::op_arrow({
                    *t_2.p() =
                        Self::wrapped_rust(zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    t_2.live()
                }),
                CppGCManaged_Ptr::<PlainTime>::raw(&raw mut plain_time),
                TimeZoneProvider(),
            );
            ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
        }
    }
}

pub static JSTemporalZonedDateTime_WithPlainTime_method_name: rt::Const<[i8; 47]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.withPlainTime"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withtimezone
    pub unsafe fn WithTimeZone(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        time_zone_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(timeZoneLike).
        let mut time_zone = rt::room!(temporal_rs_TimeZone);
        if !Maybe::<temporal_rs_TimeZone>::MoveTo_TimeZone_ptr(
            &mut ToTemporalTimeZoneIdentifier(isolate, time_zone_like),
            &raw mut time_zone,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Return ! CreateTemporalZonedDateTime(zonedDateTime.[[EpochNanoseconds]],
        // timeZone, zonedDateTime.[[Calendar]]).
        {
            rt::temp!(t_2, CppGCManaged_Ptr<ZonedDateTime>);
            rt::temp!(t_1, result_c9b7);
            ZonedDateTime::with_timezone_with_provider(
                t_1.p(),
                CppGCManaged_Ptr::<ZonedDateTime>::op_arrow({
                    *t_2.p() =
                        Self::wrapped_rust(zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    t_2.live()
                }),
                time_zone,
                TimeZoneProvider(),
            );
            ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalZonedDateTime_ToString_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut options)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = temporal_rs_DisplayCalendar::new();
        if !Maybe::<temporal_rs_DisplayCalendar>::v8_To_T_const_78c1d(
            &GetTemporalShowCalendarNameOption(
                isolate,
                options,
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 6. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).
        let mut digits = temporal_rs_Precision::new();
        if !Maybe::<temporal_rs_Precision>::v8_To_T_const_78c1d(
            &GetTemporalFractionalSecondDigitsOption(
                isolate,
                options,
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let showOffset be ? GetTemporalShowOffsetOption(resolvedOptions)..
        let mut show_offset = temporal_rs_DisplayOffset::new();
        if !Maybe::<temporal_rs_DisplayOffset>::v8_To_T_const_78c1d(
            &GetTemporalShowOffsetOption(
                isolate,
                options,
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_offset,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !Maybe::<temporal_rs_RoundingMode>::v8_To_T_const_78c1d(
            &GetRoundingModeOption(
                isolate,
                options,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                options,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                default_value::kUnset,
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 10. Let showTimeZone be
        // ? GetTemporalShowTimeZoneNameOption(resolvedOptions).
        let mut show_tz = temporal_rs_DisplayTimeZone::new();
        if !Maybe::<temporal_rs_DisplayTimeZone>::v8_To_T_const_78c1d(
            &GetTemporalShowTimeZoneNameOption(
                isolate,
                options,
                JSTemporalZonedDateTime_ToString_method_name.p() as *const i8,
            ),
            &raw mut show_tz,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 11. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kTime,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 12. If smallestUnit is hour, throw a RangeError exception.
        if op_eq_Unit_Value_0(&raw const smallest_unit, &temporal_rs_Unit::Hour) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<29>(
                            Isolate::factory(isolate),
                            c"smallestUnit cannot be Hour.".as_ptr() as *const [i8; 29],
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
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust
        let rust_options = temporal_rs_ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(rounding_mode),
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tojson
    pub unsafe fn ToJSON(isolate: *mut Isolate, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandle<String_> {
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

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tolocalestring
    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // https://tc39.es/proposal-temporal/#sub-temporal.zoneddatetime.prototype.tolocalestring
        JSDateTimeFormat::TemporalZonedDateTimeToLocaleString(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<Self>(zoned_date_time),
            locales,
            options,
            c"Temporal.ZonedDateTime.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
    pub unsafe fn NowISO(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut zdt = unique_ptr_ZonedDateTime::new_157();
        let _zdt = rt::guard(&raw mut zdt);
        if !Maybe::<unique_ptr_ZonedDateTime>::MoveTo_unique_ptr_ZonedDateTime_ptr(
            &mut rt::scoped(GenericTemporalNowISO(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        ConstructRustWrappingType_JSTemporalZonedDateTime_unique_ptr_ZonedDateTime_ref(isolate, &raw mut zdt)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.round
    pub unsafe fn Round(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let zonedDateTime be the this value.
        // 2. Perform ? RequireInternalSlot(zonedDateTime,
        // [[InitializedTemporalZonedDateTime]]).

        // (handled by type system)

        // 3. If roundTo is undefined, then
        if IsUndefined(round_to_obj.internal_op_deref_const_1a7e3()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<34>(
                            Isolate::factory(isolate),
                            kRoundToMissing.p(),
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
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if IsString(round_to_obj.internal_op_deref_const_1a7e3()) {
            // a. Let paramString be roundTo.
            let param_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                round_to_obj,
                SourceLocation::CurrentIfDebug(),
            );
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(
                Factory::NewJSObjectWithNullProto(factory),
            );
            // c. c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, round_to, DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(param_string), v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(round_to_obj.internal_op_deref_const_1a7e3()) {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<27>(
                                Isolate::factory(isolate),
                                kRoundToMustBeObject.p(),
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
            round_to = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                round_to_obj,
                SourceLocation::CurrentIfDebug(),
            );
        }
        // 6. NOTE: (...)

        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(
            &GetRoundingIncrementOption(isolate, round_to),
            &raw mut rounding_increment,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !Maybe::<temporal_rs_RoundingMode>::v8_To_T_const_78c1d(
            &GetRoundingModeOption(
                isolate,
                round_to,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::HalfExpand),
                JSTemporalZonedDateTime_Round_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                default_value::kRequired,
                JSTemporalZonedDateTime_Round_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time, « day »).
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kTime,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_Value_0_Value_ref_389_9cbf1(temporal_rs_Unit::Day),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled in Rust

        let options = temporal_rs_RoundingOptions {
            largest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
            smallest_unit,
            rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(rounding_mode),
            increment: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(rounding_increment),
        };
        let mut rounded = rt::room!(result_c9b7);
        ZonedDateTime::round_with_provider(
            &raw mut rounded,
            CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(
                    zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.now.instant
    pub unsafe fn Now(isolate: *mut Isolate) -> MaybeDirectHandle<Self> {
        let ns = SystemUTCEpochNanoseconds(isolate);
        {
            rt::temp!(t_1, result_unique_ptr_Instant_TemporalError);
            Instant::try_new(t_1.p(), ns);
            ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(isolate, t_1.live())
        }
    }
}

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.offsetnanoseconds
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offsetnanoseconds
    pub unsafe fn OffsetNanoseconds(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Object> {
        let offset_ns = ZonedDateTime::offset_nanoseconds(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                .0,
        ));
        MaybeDirectHandle::<Object>::new_T_259::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt64_0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                offset_ns,
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.epochnanoseconds
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochnanoseconds
    pub unsafe fn EpochNanoseconds(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<BigInt> {
        I128ToBigInt(
            isolate,
            ZonedDateTime::epoch_nanoseconds(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(
                    zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            )),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.timezoneid
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.timezoneid
    pub unsafe fn TimeZoneId(isolate: *mut Isolate, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandle<String_> {
        rt::local!(id, string);
        string::ctor(id);
        let _id = rt::guard(id);
        if {
            rt::temp!(t_3, CppGCManaged_Ptr<ZonedDateTime>);
            let mut t_4 = rt::room!(temporal_rs_TimeZone);
            rt::temp!(t_2, result_string_TemporalError);
            rt::temp!(t_1, Maybe<string>);
            ExtractRustResult_string(t_1.p(), isolate, {
                temporal_rs_TimeZone::identifier_with_provider(
                    t_2.p(),
                    {
                        *t_3.p() =
                            Self::wrapped_rust(zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                        t_4 = ZonedDateTime::timezone(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(t_3.live()));
                        &raw const t_4
                    },
                    TimeZoneProvider(),
                );
                t_2.live()
            });
            !Maybe::<string>::MoveTo_string_ptr(t_1.live(), id)
        } {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        rt::local!(builder, IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(builder, isolate);
        IncrementalStringBuilder::AppendString(builder, string::to_string_view(id));
        MaybeDirectHandle::<String_>::new_T_259::<String_>(
            IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.offset
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offset
    pub unsafe fn Offset(isolate: *mut Isolate, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandle<String_> {
        rt::local!(offset, string);
        string::ctor(offset);
        let _offset = rt::guard(offset);
        if {
            rt::temp!(t_3, CppGCManaged_Ptr<ZonedDateTime>);
            rt::temp!(t_2, result_string_TemporalError);
            rt::temp!(t_1, Maybe<string>);
            ExtractRustResult_string(t_1.p(), isolate, {
                ZonedDateTime::offset(
                    t_2.p(),
                    CppGCManaged_Ptr::<ZonedDateTime>::op_arrow({
                        *t_3.p() =
                            Self::wrapped_rust(zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                        t_3.live()
                    }),
                );
                t_2.live()
            });
            !Maybe::<string>::MoveTo_string_ptr(t_1.live(), offset)
        } {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        rt::local!(builder, IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(builder, isolate);
        IncrementalStringBuilder::AppendString(builder, string::to_string_view(offset));
        MaybeDirectHandle::<String_>::new_T_259::<String_>(
            IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.startofday
    pub unsafe fn StartOfDay(isolate: *mut Isolate, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        rt::temp!(t_2, CppGCManaged_Ptr<ZonedDateTime>);
        rt::temp!(t_1, result_c9b7);
        ZonedDateTime::start_of_day_with_provider(
            t_1.p(),
            CppGCManaged_Ptr::<ZonedDateTime>::op_arrow({
                *t_2.p() = Self::wrapped_rust(zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                t_2.live()
            }),
            TimeZoneProvider(),
        );
        ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.gettimezonetransition
    pub unsafe fn GetTimeZoneTransition(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        direction_param_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle_cb1e {
        // 4. If directionParam is undefined, throw a TypeError exception.
        if IsUndefined(direction_param_obj.internal_op_deref_const_1a7e3()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<36>(
                            Isolate::factory(isolate),
                            c"Must specify a direction parameter.".as_ptr() as *const [i8; 36],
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
            return MaybeDirectHandle_cb1e::new_NullMaybeType(kNullMaybe);
        }
        // 3. If roundTo is undefined, then

        let factory = Isolate::factory(isolate);
        // 5. If directionParam is a String, then
        let direction_param: DirectHandle<JSReceiver>;
        if IsString(direction_param_obj.internal_op_deref_const_1a7e3()) {
            // a. a. Let paramString be directionParam.
            let param_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                direction_param_obj,
                SourceLocation::CurrentIfDebug(),
            );
            //  b. Set directionParam to OrdinaryObjectCreate(null).
            direction_param = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(
                Factory::NewJSObjectWithNullProto(factory),
            );
            // TODO(manishearth) Ideally we don't have to perform this allocation
            // c. Perform ! CreateDataPropertyOrThrow(directionParam, "direction",
            // paramString).
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, direction_param, DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_direction_string_d3c21(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(param_string), v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, direction_param, factory->direction_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 6. Else,
        } else {
            // a. Set directionParam to ? GetOptionsObject(directionParam).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !IsJSReceiver(direction_param_obj.internal_op_deref_const_1a7e3()) {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate_3),
                            message_template::kTemporal,
                            Factory::NewStringFromStaticChars::<41>(
                                Isolate::factory(isolate),
                                c"directionParam must be object or string.".as_ptr() as *const [i8; 41],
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
                return MaybeDirectHandle_cb1e::new_NullMaybeType(kNullMaybe);
            }
            direction_param = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                direction_param_obj,
                SourceLocation::CurrentIfDebug(),
            );
        }
        // 7. Let direction be ? GetDirectionOption(directionParam).
        let mut dir = temporal_rs_TransitionDirection::new();
        if !Maybe::<temporal_rs_TransitionDirection>::v8_To_T_const_78c1d(
            &GetDirectionOption(
                isolate,
                direction_param,
                JSTemporalZonedDateTime_GetTimeZoneTransition_method_name.p() as *const i8,
            ),
            &raw mut dir,
        ) {
            return MaybeDirectHandle_cb1e::new_NullMaybeType(kNullMaybe);
        }
        // Steps 8-10 handled in Rust.
        let mut zdt = unique_ptr_ZonedDateTime::new_157();
        let _zdt = rt::guard(&raw mut zdt);
        if {
            rt::temp!(t_2, CppGCManaged_Ptr<ZonedDateTime>);
            rt::temp!(t_1, result_c9b7);
            rt::temp!(t_3, Maybe<unique_ptr_ZonedDateTime>);
            ZonedDateTime::get_time_zone_transition_with_provider(
                t_1.p(),
                CppGCManaged_Ptr::<ZonedDateTime>::op_arrow({
                    *t_2.p() =
                        Self::wrapped_rust(zoned_date_time.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    t_2.live()
                }),
                dir,
                TimeZoneProvider(),
            );
            *t_3.p() = ExtractRustResult::<ZonedDateTime>(isolate, t_1.live());
            !Maybe::<unique_ptr_ZonedDateTime>::MoveTo_unique_ptr_ZonedDateTime_ptr(t_3.live(), &raw mut zdt)
        } {
            return MaybeDirectHandle_cb1e::new_NullMaybeType(kNullMaybe);
        }
        // 11. If transition is null, return null.
        if !zdt.to_bool() {
            return MaybeDirectHandle_cb1e::new_T_263::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        MaybeDirectHandle_cb1e::new_T_267::<Self>(
            ConstructRustWrappingType_JSTemporalZonedDateTime_unique_ptr_ZonedDateTime_ref(isolate, &raw mut zdt),
        )
    }
}

pub static JSTemporalZonedDateTime_GetTimeZoneTransition_method_name: rt::Const<[i8; 55]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.getTimeZoneTransition"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toinstant
    pub unsafe fn ToInstant(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalInstant> {
        GenericToTemporalMethod_c36d(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(ZonedDateTime::to_instant as unsafe fn(*const ZonedDateTime) -> unique_ptr_Instant),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindate
    pub unsafe fn ToPlainDate(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        GenericToTemporalMethod_091d(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(ZonedDateTime::to_plain_date as unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainDate),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaintime
    pub unsafe fn ToPlainTime(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainTime> {
        GenericToTemporalMethod_bcbd(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(ZonedDateTime::to_plain_time as unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainTime),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindatetime
    pub unsafe fn ToPlainDateTime(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
        GenericToTemporalMethod_5d70(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_plain_datetime as unsafe fn(*const ZonedDateTime) -> unique_ptr_PlainDateTime,
            ),
        )
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-createtemporalinstant
/// https://tc39.es/proposal-temporal/#sec-temporal-createtemporalinstant, but
/// this also performs the validity check
pub unsafe fn CreateTemporalInstantWithValidityCheck_DirectHandle_JSFunction(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    epoch_nanoseconds: DirectHandle<BigInt>,
) -> MaybeDirectHandle<JSTemporalInstant> {
    let mut ns = rt::room!(temporal_rs_I128Nanoseconds);
    if !Maybe::<temporal_rs_I128Nanoseconds>::v8_To_T_const_14235(
        &GetI128FromBigInt(isolate, epoch_nanoseconds),
        &raw mut ns,
    ) {
        return MaybeDirectHandle::<JSTemporalInstant>::new_NullMaybeType(kNullMaybe);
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
    epoch_nanoseconds: DirectHandle<BigInt>,
) -> MaybeDirectHandle<JSTemporalInstant> {
    let ctor = JSTemporalInstant::GetConstructorTarget(isolate);
    CreateTemporalInstantWithValidityCheck_DirectHandle_JSFunction(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::new_T_669::<JSFunction>(ctor),
        epoch_nanoseconds,
    )
}

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal-instant-constructor
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant
    pub unsafe fn Constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        epoch_nanoseconds_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if IsUndefined_Tagged_HeapObject(new_target.internal_op_deref_const_e170f()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kMethodInvokedOnWrongType,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.Instant".as_ptr(),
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
        // 2. Let epochNanoseconds be ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = DirectHandle::<BigInt>::new();
        if !BigInt::FromObject_DirectHandle(isolate, epoch_nanoseconds_obj)
            .internal_To_T_const_289_0bbc7(&raw mut epoch_nanoseconds)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        CreateTemporalInstantWithValidityCheck_DirectHandle_JSFunction(isolate, target, new_target, epoch_nanoseconds)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.from
    pub unsafe fn From(isolate: *mut Isolate, item: DirectHandle<Object>) -> MaybeDirectHandle<Self> {
        let mut item_instant = DirectHandle::<Self>::new();
        if !ToTemporalInstant(isolate, item, JSTemporalInstant_From_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut item_instant)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Self>::new_T_259::<Self>(item_instant)
    }
}

pub static JSTemporalInstant_From_method_name: rt::Const<[i8; 22]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.from"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochmilliseconds
    pub unsafe fn FromEpochMilliseconds(
        isolate: *mut Isolate,
        epoch_milliseconds: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let number be ? ToNumber(epochMilliseconds).
        let mut number = DirectHandle_Number::new();
        if !Object::ToNumber_Object_DirectHandle(isolate, epoch_milliseconds)
            .internal_To_T_const_289_0bbc7(&raw mut number)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let ms = Object::NumberValue_Tagged_Number(number.internal_op_deref_const_8c205());
        // 2. Set epochMilliseconds to ?NumberToBigInt(epochMilliseconds).
        //
        // Instead of allocating a BigInt, we perform the necessary check from
        // NumberToBigInt and cast:
        //
        // (NumberToBigInt) 1. If number is not an integral Number, throw a RangeError
        // exception.
        if !isfinite_f64(ms) || !IsValueInRangeForNumericType_isize_f64(ms) || rt::math::nearbyint(ms) != ms {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<25>(
                            Isolate::factory(isolate),
                            c"Expected finite integer.".as_ptr() as *const [i8; 25],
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
        let ms_int: isize = rt::f64_to_isize(ms);
        // 3. Let epochNanoseconds be epochMilliseconds × ℤ(10**6).
        // 4. If IsValidEpochNanoseconds(epochNanoseconds) is false, throw a
        // RangeError exception.
        //
        // (Rest of the steps handled by Rust)

        {
            rt::temp!(t_1, result_unique_ptr_Instant_TemporalError);
            Instant::from_epoch_milliseconds(t_1.p(), ms_int);
            ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(isolate, t_1.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochnanoseconds
    pub unsafe fn FromEpochNanoseconds(
        isolate: *mut Isolate,
        epoch_nanoseconds_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Set epochNanoseconds to ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = DirectHandle::<BigInt>::new();
        if !BigInt::FromObject_DirectHandle(isolate, epoch_nanoseconds_obj)
            .internal_To_T_const_289_0bbc7(&raw mut epoch_nanoseconds)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Rest of the steps handled by CreateTemporalInstantWithValidityCheck

        CreateTemporalInstantWithValidityCheck(isolate, epoch_nanoseconds)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.compare
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !ToTemporalInstant(isolate, one_obj, JSTemporalInstant_Compare_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut one)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        let mut two = DirectHandle::<Self>::new();
        if !ToTemporalInstant(isolate, two_obj, JSTemporalInstant_Compare_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut two)
        {
            return MaybeDirectHandle::<Smi>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Smi>::new_T_259::<Smi>(direct_handle_Smi(
            Smi::FromInt(Instant::compare(
                CppGCManaged_Ptr::<Instant>::op_arrow(
                    &mut rt::scoped(Self::wrapped_rust(one.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
                CppGCManaged_Ptr::<Instant>::op_deref(
                    &mut rt::scoped(Self::wrapped_rust(two.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JSTemporalInstant_Compare_method_name: rt::Const<[i8; 25]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.compare"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.equals
    pub unsafe fn Equals(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = DirectHandle::<Self>::new();
        if !ToTemporalInstant(isolate, other_obj, JSTemporalInstant_Equals_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut other)
        {
            return MaybeDirectHandle::<Oddball>::new_NullMaybeType(kNullMaybe);
        }
        let this_ns = Instant::epoch_nanoseconds(CppGCManaged_Ptr::<Instant>::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
        ));
        let other_ns = Instant::epoch_nanoseconds(CppGCManaged_Ptr::<Instant>::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(other.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
        ));
        // equals() isn't exposed over FFI, but it's easy enough to do here
        // in the future we can use https://github.com/boa-dev/temporal/pull/311
        MaybeDirectHandle::<Oddball>::new_T_263::<Boolean>(FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            this_ns.high == other_ns.high && this_ns.low == other_ns.low,
        ))
    }
}

pub static JSTemporalInstant_Equals_method_name: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.equals"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.round
    pub unsafe fn Round(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        // 1. Let instant be the this value.
        // 2. Perform ? RequireInternalSlot(instant, [[InitializedTemporalInstant]]).
        // 3. If roundTo is undefined, then
        if IsUndefined(round_to_obj.internal_op_deref_const_1a7e3()) {
            // a. Throw a TypeError exception.
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<34>(
                            Isolate::factory(isolate),
                            kRoundToMissing.p(),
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
        let mut round_to = DirectHandle::<JSReceiver>::new();
        // 4. If Type(roundTo) is String, then
        if IsString(round_to_obj.internal_op_deref_const_1a7e3()) {
            // TODO(415359720) This could be done more efficiently, if we had better
            // GetStringOption APIs
            // a. Let paramString be roundTo.
            let param_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                round_to_obj,
                SourceLocation::CurrentIfDebug(),
            );
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(
                Factory::NewJSObjectWithNullProto(factory),
            );
            // c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, round_to, DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(param_string), v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            if !GetOptionsObject(isolate, round_to_obj, JSTemporalInstant_Round_method_name.p() as *const i8)
                .internal_To_T_const_289_0bbc7(&raw mut round_to)
            {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).
        let mut rounding_increment: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(
            &GetRoundingIncrementOption(isolate, round_to),
            &raw mut rounding_increment,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !Maybe::<temporal_rs_RoundingMode>::v8_To_T_const_78c1d(
            &GetRoundingModeOption(
                isolate,
                round_to,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::HalfExpand),
                JSTemporalInstant_Round_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                round_to,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                default_value::kRequired,
                JSTemporalInstant_Round_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kTime,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let options = temporal_rs_RoundingOptions {
            largest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
            smallest_unit,
            rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(rounding_mode),
            increment: __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(rounding_increment),
        };
        let mut rounded = rt::room!(result_unique_ptr_Instant_TemporalError);
        Instant::round(
            &raw mut rounded,
            CppGCManaged_Ptr::<Instant>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.epochmilliseconds
    pub unsafe fn EpochMilliseconds(isolate: *mut Isolate, handle: DirectHandle<Self>) -> MaybeDirectHandle_Number {
        let ms = Instant::epoch_milliseconds(CppGCManaged_Ptr::<Instant>::op_arrow(
            &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
        ));
        MaybeDirectHandle_Number::new_T_259::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, ms),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.epochnanoseconds
    pub unsafe fn EpochNanoseconds(isolate: *mut Isolate, handle: DirectHandle<Self>) -> MaybeDirectHandle<BigInt> {
        I128ToBigInt(
            isolate,
            Instant::epoch_nanoseconds(CppGCManaged_Ptr::<Instant>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            )),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tozoneddatetimeiso
    pub unsafe fn ToZonedDateTimeISO(
        isolate: *mut Isolate,
        instant: DirectHandle<Self>,
        time_zone_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(temporalTimeZoneLike).
        let mut time_zone = rt::room!(temporal_rs_TimeZone);
        if !Maybe::<temporal_rs_TimeZone>::MoveTo_TimeZone_ptr(
            &mut ToTemporalTimeZoneIdentifier(isolate, time_zone_obj),
            &raw mut time_zone,
        ) {
            return MaybeDirectHandle::<JSTemporalZonedDateTime>::new_NullMaybeType(kNullMaybe);
        }
        {
            rt::temp!(t_2, CppGCManaged_Ptr<Instant>);
            rt::temp!(t_1, result_c9b7);
            Instant::to_zoned_date_time_iso_with_provider(
                t_1.p(),
                CppGCManaged_Ptr::<Instant>::op_arrow({
                    *t_2.p() = Self::wrapped_rust(instant.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    t_2.live()
                }),
                time_zone,
                TimeZoneProvider(),
            );
            ConstructRustWrappingType_JSTemporalZonedDateTime(isolate, t_1.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tostring
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        instant: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // 3. Set options to ? GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !GetOptionsObject(isolate, options_obj, JSTemporalInstant_ToString_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut options)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let digits be ?
        // GetTemporalFractionalSecondDigitsOption(resolvedOptions).

        let mut digits = temporal_rs_Precision::new();
        if !Maybe::<temporal_rs_Precision>::v8_To_T_const_78c1d(
            &GetTemporalFractionalSecondDigitsOption(
                isolate,
                options,
                JSTemporalInstant_ToString_method_name.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 6. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).

        let mut rounding_mode = temporal_rs_RoundingMode::new();
        if !Maybe::<temporal_rs_RoundingMode>::v8_To_T_const_78c1d(
            &GetRoundingModeOption(
                isolate,
                options,
                temporal_rs_RoundingMode::new_Value(temporal_rs_RoundingMode::Trunc),
                JSTemporalInstant_ToString_method_name.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043();
        if !Maybe::<__Cr_optional_15d95<temporal_rs_Unit>>::v8_To_T_const_7ef9b(
            &GetTemporalUnitValuedOption(
                isolate,
                options,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                default_value::kUnset,
                JSTemporalInstant_ToString_method_name.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let timeZone be ? Get(resolvedOptions, "timeZone").
        let mut time_zone = DirectHandle::<Object>::new();
        //  Let val be ? Get(temporalDurationLike, fieldName).
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            options,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_timeZone_string_6e79c(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_To_T_const_85_50569(&raw mut time_zone)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 9. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if ValidateTemporalUnitValue(
            isolate,
            smallest_unit,
            unit_group::kTime,
            __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_nullopt_t_7c9c5(nullopt),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 10. If smallestUnit is hour, throw a RangeError exception.
        if op_eq_Unit_Value_0(&raw const smallest_unit, &temporal_rs_Unit::Hour) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<InternalizedString>(
                        Isolate::factory(isolate_2),
                        message_template::kPropertyValueOutOfRange,
                        FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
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
        let mut tz_for_passing = __Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_new_0c043();
        // 11. If timeZone is not undefined, then
        if !IsUndefined(time_zone.internal_op_deref_const_1a7e3()) {
            let mut rust_time_zone = rt::room!(temporal_rs_TimeZone);
            // a. Set timeZone to ? ToTemporalTimeZoneIdentifier(timeZone).
            if !Maybe::<temporal_rs_TimeZone>::MoveTo_TimeZone_ptr(
                &mut ToTemporalTimeZoneIdentifier(isolate, time_zone),
                &raw mut rust_time_zone,
            ) {
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            __Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_op_assign_T_444_0ee33(
                &raw mut tz_for_passing,
                &raw mut rust_time_zone,
            );
        }
        let rust_options = temporal_rs_ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_T_389_124fd(rounding_mode),
        };
        GenericTemporalToString_409c(
            isolate,
            instant,
            rt::MemberFn::new(
                Instant::to_ixdtf_string_with_provider
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const Instant,
                        __Cr_optional_15d95<temporal_rs_TimeZone>,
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tojson
    pub unsafe fn ToJSON(isolate: *mut Isolate, instant: DirectHandle<Self>) -> MaybeDirectHandle<String_> {
        GenericTemporalToString_095c(
            isolate,
            instant,
            rt::MemberFn::new(
                Instant::to_ixdtf_string_with_provider
                    as unsafe fn(
                        *mut result_string_TemporalError,
                        *const Instant,
                        __Cr_optional_15d95<temporal_rs_TimeZone>,
                        temporal_rs_ToStringRoundingOptions,
                        *const Provider,
                    ),
            ),
            nullopt,
            *kToStringAuto.p(),
            ref__Provider(TimeZoneProvider()),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tolocalestring
    pub unsafe fn ToLocaleString(
        isolate: *mut Isolate,
        instant: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // https://tc39.es/proposal-temporal/#sub-temporal.instant.prototype.tolocalestring
        JSDateTimeFormat::TemporalToLocaleString(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<Self>(instant),
            locales,
            options,
            js_date_time_format_required_option::kAny,
            js_date_time_format_defaults_option::kAll,
            c"Temporal.Instant.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.add
    pub unsafe fn Add(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
        if !ToTemporalDuration(isolate, temporal_duration_like, JSTemporalInstant_Add_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut other_duration)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let mut added = rt::room!(result_unique_ptr_Instant_TemporalError);
        Instant::add(
            &raw mut added,
            CppGCManaged_Ptr::<Instant>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
            CppGCManaged_Ptr::<Duration>::op_deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(
                    other_duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            ),
        );
        let _added = rt::guard(&raw mut added);
        ConstructRustWrappingType_JSTemporalInstant_result_unique_ptr_Instant_TemporalError_ref(isolate, &raw mut added)
    }
}

pub static JSTemporalInstant_Add_method_name: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.add"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.subtract
    pub unsafe fn Subtract(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
        if !ToTemporalDuration(isolate, temporal_duration_like, JSTemporalInstant_Subtract_method_name.p() as *const i8)
            .internal_To_T_const_289_0bbc7(&raw mut other_duration)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let mut subtracted = rt::room!(result_unique_ptr_Instant_TemporalError);
        Instant::subtract(
            &raw mut subtracted,
            CppGCManaged_Ptr::<Instant>::op_arrow(
                &mut rt::scoped(Self::wrapped_rust(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
            ),
            CppGCManaged_Ptr::<Duration>::op_deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(
                    other_duration.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.until
    pub unsafe fn Until(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.since
    pub unsafe fn Since(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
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

/// https://tc39.es/proposal-temporal/#sec-temporal.now.timezoneid
pub unsafe fn JSTemporalNowTimeZoneId(isolate: *mut Isolate) -> MaybeDirectHandle<String_> {
    // 1. Return SystemTimeZoneIdentifier().

    rt::local!(tz_str, string);
    Intl::DefaultTimeZone(tz_str);
    let _tz_str = rt::guard(tz_str);
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString(builder, string::to_string_view(tz_str));
    MaybeDirectHandle::<String_>::new_T_259::<String_>(
        IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked(),
    )
}

/// When populating this list, consider also adding the field to
/// js-temporal-objects.tq, adding DEFINE_ACCESSORS_FOR_RUST_WRAPPER
/// to js-temporal-objects.cc, and adding an ACCESSORS entry to
/// js-temporal-objects-inl.h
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
